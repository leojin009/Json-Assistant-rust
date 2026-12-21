//! JSONPath 子集查询实现（$.a.b[0] 形式）。
//!
//! 复用 `crate::json::parse_path` / `get_path`，结果格式化为 JSON。

use crate::error::{Error, Result};
use crate::json::{get_path, parse_path};
use serde_json::Value;

/// 对 JSON 值执行 JSONPath 查询，返回单个结果值。
///
/// 命中多个节点时返回数组；命中单个节点时返回该节点；未命中返回错误。
pub fn jsonpath_query(value: &Value, expression: &str) -> Result<String> {
    let segments = parse_path(expression)?;
    let matches = get_path(value, &segments);
    let result = match matches.len() {
        0 => return Err(Error::Query(format!("JSONPath 未命中任何节点: {expression}"))),
        1 => matches.into_iter().next().unwrap().clone(),
        _ => Value::Array(matches.into_iter().cloned().collect()),
    };
    Ok(crate::json::to_string(&result))
}

/// 判断表达式是否为 JSONPath（以 `$` 开头）。
#[allow(dead_code)]
pub fn is_jsonpath(expression: &str) -> bool {
    expression.trim().starts_with('$')
}

/// 将 JSONPath 风格路径规范化为 `.key[index]` 形式（去掉前导 `$`）。
#[allow(dead_code)]
pub fn normalize_path(expression: &str) -> String {
    let trimmed = expression.trim();
    let rest = trimmed.strip_prefix('$').unwrap_or(trimmed);
    let segments = parse_path(rest).unwrap_or_default();
    crate::json::render_path(&segments)
        .strip_prefix('$')
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_nested_object() {
        let value = serde_json::from_str::<Value>(r#"{"store":{"book":[{"id":1}]}}"#).unwrap();
        let out = jsonpath_query(&value, "$.store.book[0].id").unwrap();
        assert_eq!(out, "1");
    }

    #[test]
    fn wildcard_returns_array() {
        let value = serde_json::from_str::<Value>(r#"{"a":[1,2,3]}"#).unwrap();
        let out = jsonpath_query(&value, "$.a[*]").unwrap();
        assert_eq!(out, "[1,2,3]");
    }

    #[test]
    fn normalize_strips_dollar() {
        assert_eq!(normalize_path("$.a.b[0]"), ".a.b[0]");
    }
}
