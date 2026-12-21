//! JMESPath 查询实现（复用 jmespath crate）。

use crate::error::{Error, Result};
use serde_json::Value;

/// 对 JSON 值执行 JMESPath 查询，返回结果的 JSON 字符串。
///
/// # Errors
///
/// 表达式非法或查询失败时返回错误。
pub fn jmespath_query(value: &Value, expression: &str) -> Result<String> {
    let jmes_expression = jmespath::compile(expression).map_err(|e| {
        Error::Query(format!("JMESPath 编译失败: {e}"))
    })?;
    // jmespath 0.3 的 search 返回 Result<Rcvar, JmespathError>，Rcvar = Rc<Variable>
    let variable = jmes_expression.search(value).map_err(|e| {
        Error::Query(format!("JMESPath 查询失败: {e}"))
    })?;
    // Variable 实现 serde::Serialize，直接序列化为 JSON 字符串
    serde_json::to_string(&*variable).map_err(|e| {
        Error::Query(format!("JMESPath 结果序列化失败: {e}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_nested_object() {
        let value = serde_json::from_str::<Value>(r#"{"store":{"book":[{"id":1}]}}"#).unwrap();
        let out = jmespath_query(&value, "store.book[0].id").unwrap();
        assert_eq!(out, "1");
    }

    #[test]
    fn wildcard_projection() {
        let value = serde_json::from_str::<Value>(r#"{"a":[{"id":1},{"id":2}]}"#).unwrap();
        let out = jmespath_query(&value, "a[*].id").unwrap();
        assert_eq!(out, "[1,2]");
    }
}
