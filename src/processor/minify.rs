//! JSON 压缩（紧凑化）。
//!
//! 移除所有不必要的空白字符，输出单行紧凑 JSON，保留键顺序。

use crate::error::Result;
use crate::json::{parse_lenient, to_string};

/// 压缩 JSON 文本为单行紧凑输出。
///
/// # Errors
///
/// 当输入不是合法 JSON 或 JSON5 时返回错误。
pub fn minify(text: &str) -> Result<String> {
    let value = parse_lenient(text)?;
    Ok(to_string(&value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minifies_pretty_json() {
        let out = minify("{\n  \"a\": 1,\n  \"b\": [\n    1,\n    2\n  ]\n}").unwrap();
        assert_eq!(out, "{\"a\":1,\"b\":[1,2]}");
    }

    #[test]
    fn minifies_json5() {
        let out = minify("{/* c */a:1}").unwrap();
        assert_eq!(out, "{\"a\":1}");
    }
}
