//! JSON 树化：将 JSON 值转换为带缩进的树形文本表示。
//!
//! 对象按键展开，数组按索引展开，原始值直接显示。

use crate::error::Result;
use crate::json::parse_lenient;
use serde_json::Map;

/// 将 JSON 文本转换为树形文本表示。
///
/// # Errors
///
/// 当输入不是合法 JSON 或 JSON5 时返回错误。
pub fn to_tree(text: &str) -> Result<String> {
    let value = parse_lenient(text)?;
    let mut lines: Vec<String> = Vec::new();
    write_value(&value, "", &mut lines);
    Ok(lines.join("\n"))
}

/// 递归地将 JSON 值写入树形行。
/// `prefix` 是当前行的缩进前缀。
fn write_value(value: &serde_json::Value, prefix: &str, lines: &mut Vec<String>) {
    match value {
        serde_json::Value::Null => lines.push(format!("{prefix}null")),
        serde_json::Value::Bool(b) => lines.push(format!("{prefix}{b}")),
        serde_json::Value::Number(n) => lines.push(format!("{prefix}{n}")),
        serde_json::Value::String(s) => lines.push(format!("{prefix}\"{s}\"")),
        serde_json::Value::Array(arr) => write_array(arr, prefix, lines),
        serde_json::Value::Object(map) => write_object(map, prefix, lines),
    }
}

fn write_object(map: &Map<String, serde_json::Value>, prefix: &str, lines: &mut Vec<String>) {
    if map.is_empty() {
        lines.push(format!("{prefix}{{}}"));
        return;
    }
    let keys: Vec<&String> = map.keys().collect();
    let last = keys.len() - 1;
    for (i, key) in keys.iter().enumerate() {
        let is_last = i == last;
        let connector = if is_last { "└─ " } else { "├─ " };
        let child_prefix = format!("{prefix}{}", if is_last { "   " } else { "│  " });
        let val = &map[*key];
        if is_primitive(val) {
            lines.push(format!("{prefix}{connector}{key}: {val}"));
        } else {
            lines.push(format!("{prefix}{connector}{key}:"));
            write_value(val, &child_prefix, lines);
        }
    }
}

fn write_array(arr: &[serde_json::Value], prefix: &str, lines: &mut Vec<String>) {
    if arr.is_empty() {
        lines.push(format!("{prefix}[]"));
        return;
    }
    let last = arr.len() - 1;
    for (i, item) in arr.iter().enumerate() {
        let is_last = i == last;
        let connector = if is_last { "└─ " } else { "├─ " };
        let child_prefix = format!("{prefix}{}", if is_last { "   " } else { "│  " });
        if is_primitive(item) {
            lines.push(format!("{prefix}{connector}[{}]: {item}", i));
        } else {
            lines.push(format!("{prefix}{connector}[{}]:", i));
            write_value(item, &child_prefix, lines);
        }
    }
}

fn is_primitive(value: &serde_json::Value) -> bool {
    matches!(
        value,
        serde_json::Value::Null
            | serde_json::Value::Bool(_)
            | serde_json::Value::Number(_)
            | serde_json::Value::String(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_of_simple_object() {
        let out = to_tree(r#"{"a":1,"b":"x"}"#).unwrap();
        assert!(out.contains("a: 1"));
        assert!(out.contains("b: \"x\""));
    }

    #[test]
    fn tree_of_nested() {
        let out = to_tree(r#"{"a":{"b":[1,2]}}"#).unwrap();
        assert!(out.contains("a:"));
        assert!(out.contains("b:"));
        assert!(out.contains("1"));
        assert!(out.contains("2"));
    }
}