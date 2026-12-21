//! JSON 值解析、序列化与路径访问的基础工具。
//!
//! 使用 `serde_json::Value` 作为统一的数据模型，并借助 `preserve_order` 特性
//! 保持对象键的插入顺序，从而让排序、整理等转换保持可预测的输出。

use crate::error::{Error, Result};
use serde::Serialize;
use serde_json::ser::PrettyFormatter;
use serde_json::{Map, Serializer};
use std::io::Write;

pub use serde_json::Value;

/// 解析严格 JSON 文本。
///
/// # Errors
///
/// 当文本不是合法 JSON 时返回 [`Error::InvalidJson`]。
pub fn parse(text: &str) -> Result<Value> {
    Ok(serde_json::from_str(text)?)
}

/// 解析 JSON5 文本（允许注释、尾随逗号、单引号、无引号键等）。
///
/// # Errors
///
/// 当文本不是合法 JSON5 时返回 [`Error::InvalidJson5`]。
pub fn parse_json5(text: &str) -> Result<Value> {
    json5::from_str::<Value>(text).map_err(|e| Error::InvalidJson5(e.to_string()))
}

/// 宽松解析：先按标准 JSON 解析，失败后回退到 JSON5。
///
/// # Errors
///
/// 当两种解析方式都失败时返回 JSON5 的解析错误。
pub fn parse_lenient(text: &str) -> Result<Value> {
    parse(text).or_else(|_| parse_json5(text))
}

/// 序列化为紧凑的 JSON 字符串。
pub fn to_string(value: &Value) -> String {
    value.to_string()
}

/// 序列化为带缩进的 JSON 字符串。
///
/// `indent` 可以是空格、制表符或任意字符串；传入空字符串时退化为紧凑输出。
pub fn to_string_pretty(value: &Value, indent: &str) -> String {
    if indent.is_empty() {
        return to_string(value);
    }
    let mut buffer = Vec::new();
    {
        let formatter = PrettyFormatter::with_indent(indent.as_bytes());
        let mut serializer = Serializer::with_formatter(&mut buffer, formatter);
        value.serialize(&mut serializer).expect("serialize Value cannot fail");
    }
    String::from_utf8(buffer).expect("JSON output is always UTF-8")
}

/// 将任意可序列化的数据写出为带缩进的 JSON 文本。
pub fn write_pretty<T: Serialize, W: Write>(writer: W, value: &T, indent: &str) -> Result<()> {
    let formatter = PrettyFormatter::with_indent(indent.as_bytes());
    let mut serializer = Serializer::with_formatter(writer, formatter);
    value.serialize(&mut serializer)?;
    Ok(())
}

/// 判断值是否属于“空值”：null、空字符串、空数组或空对象。
pub fn is_empty_value(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}

/// 判断值是否为数字零。
pub fn is_zero_value(value: &Value) -> bool {
    value.as_number().is_some_and(|n| n.as_f64().is_some_and(|v| v == 0.0))
}

/// 深度优先地就地转换所有值（包括对象键对应的值与数组元素）。
pub fn transform_values<F>(value: &mut Value, transform: &mut F)
where
    F: FnMut(&mut Value),
{
    match value {
        Value::Object(map) => {
            for child in map.values_mut() {
                transform_values(child, transform);
            }
        }
        Value::Array(array) => {
            for child in array.iter_mut() {
                transform_values(child, transform);
            }
        }
        _ => {}
    }
    transform(value);
}

/// 创建一个空对象。
pub fn empty_object() -> Value {
    Value::Object(Map::new())
}

/// 将路径片段表示为 JSONPath 的组成部分。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathSegment {
    /// 对象键，例如 `.name` 或 `["name"]`。
    Key(String),
    /// 数组下标，例如 `[0]`。
    Index(usize),
    /// 通配符 `*`，展开当前节点的所有子元素。
    Wildcard,
}

/// 解析类似 `$.store.book[0].title` 的 JSONPath 子集。
///
/// 支持 `.key`、`['key']`、`["key"]`、`[0]` 和 `[*]`，不支持过滤器等高级语法。
///
/// # Errors
///
/// 当路径语法无法识别时返回 [`Error::Query`]。
pub fn parse_path(path: &str) -> Result<Vec<PathSegment>> {
    let mut rest = path.trim();
    if let Some(stripped) = rest.strip_prefix('$') {
        rest = stripped;
    }
    let mut segments = Vec::new();
    while !rest.is_empty() {
        if let Some(next) = rest.strip_prefix('.') {
            let end = next
                .find(|c: char| c == '.' || c == '[' || c == ']')
                .unwrap_or(next.len());
            let key = &next[..end];
            if key.is_empty() {
                return Err(Error::Query(format!("路径中包含空的键: {path}")));
            }
            segments.push(PathSegment::Key(key.to_string()));
            rest = &next[end..];
        } else if let Some(next) = rest.strip_prefix('[') {
            let end = next.find(']').ok_or_else(|| Error::Query(format!("路径括号未闭合: {path}")))?;
            let token = next[..end].trim();
            if token == "*" {
                segments.push(PathSegment::Wildcard);
            } else if let Ok(index) = token.parse::<usize>() {
                segments.push(PathSegment::Index(index));
            } else {
                let key = token.trim_matches(|c| c == '\'' || c == '"');
                if key.is_empty() {
                    return Err(Error::Query(format!("无法识别的路径片段: [{token}]")));
                }
                segments.push(PathSegment::Key(key.to_string()));
            }
            rest = &next[end + 1..];
        } else {
            return Err(Error::Query(format!("无法识别的路径片段: {rest}")));
        }
    }
    Ok(segments)
}

/// 按路径片段取得所有匹配的值（通配符会返回多个结果）。
pub fn get_path<'a>(value: &'a Value, segments: &[PathSegment]) -> Vec<&'a Value> {
    let mut current = vec![value];
    for segment in segments {
        let mut next = Vec::new();
        for node in current {
            match segment {
                PathSegment::Key(key) => {
                    if let Some(found) = node.get(key) {
                        next.push(found);
                    }
                }
                PathSegment::Index(index) => {
                    if let Some(found) = node.get(index) {
                        next.push(found);
                    }
                }
                PathSegment::Wildcard => match node {
                    Value::Object(map) => next.extend(map.values()),
                    Value::Array(array) => next.extend(array.iter()),
                    _ => {}
                },
            }
        }
        current = next;
        if current.is_empty() {
            break;
        }
    }
    current
}

/// 按路径取得单个值；存在多个匹配时返回第一个。
pub fn get_path_single<'a>(value: &'a Value, segments: &[PathSegment]) -> Option<&'a Value> {
    get_path(value, segments).into_iter().next()
}

/// 将路径片段重新格式化为规范 JSONPath 字符串。
pub fn render_path(segments: &[PathSegment]) -> String {
    let mut result = String::from("$");
    for segment in segments {
        match segment {
            PathSegment::Key(key) => {
                if key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    result.push('.');
                    result.push_str(key);
                } else {
                    result.push_str("[\"");
                    result.push_str(&key.replace('\\', "\\\\").replace('"', "\\\""));
                    result.push_str("\"]");
                }
            }
            PathSegment::Index(index) => result.push_str(&format!("[{index}]")),
            PathSegment::Wildcard => result.push_str("[*]"),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json5_and_lenient() {
        let text = "{ /* comment */ name: 'Json', done: true, }";
        let value = parse_json5(text).unwrap();
        assert_eq!(value["name"], "Json");
        assert_eq!(parse_lenient(text).unwrap(), value);
        assert_eq!(parse_lenient("{\"a\":1}").unwrap()["a"], 1);
    }

    #[test]
    fn pretty_uses_requested_indent() {
        let value = parse("{\"a\":1}").unwrap();
        assert_eq!(to_string_pretty(&value, "  "), "{\n  \"a\": 1\n}");
        assert_eq!(to_string_pretty(&value, ""), "{\"a\":1}");
    }

    #[test]
    fn path_access_supports_wildcards() {
        let value = parse("{\"items\":[{\"id\":1},{\"id\":2}]}").unwrap();
        let segments = parse_path("$.items[*].id").unwrap();
        let values = get_path(&value, &segments);
        assert_eq!(values.len(), 2);
        assert_eq!(values[0], &Value::from(1));
        assert_eq!(render_path(&segments), "$.items[*].id");
    }

    #[test]
    fn empty_and_zero_detection() {
        assert!(is_empty_value(&Value::Null));
        assert!(is_empty_value(&Value::String(String::new())));
        assert!(is_empty_value(&Value::Array(vec![])));
        assert!(!is_empty_value(&Value::from(1)));
        assert!(is_zero_value(&Value::from(0)));
        assert!(!is_zero_value(&Value::from(0.1)));
    }
}
