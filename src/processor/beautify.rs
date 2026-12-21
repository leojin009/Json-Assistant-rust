//! JSON 美化（格式化）。
//!
//! 将紧凑或任意缩进的 JSON 转换为统一风格的多行输出，保留键的插入顺序。

use crate::error::Result;
use crate::json::{parse_lenient, to_string_pretty};

/// 美化 JSON 文本。
///
/// `indent` 为缩进字符串，常用 `"  "`（两空格）或 `"\t"`。
///
/// # Errors
///
/// 当输入不是合法 JSON 或 JSON5 时返回错误。
pub fn beautify(text: &str, indent: &str) -> Result<String> {
    let value = parse_lenient(text)?;
    Ok(to_string_pretty(&value, indent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beautifies_compact_json() {
        let out = beautify("{\"a\":1,\"b\":[1,2]}", "  ").unwrap();
        assert_eq!(out, "{\n  \"a\": 1,\n  \"b\": [\n    1,\n    2\n  ]\n}");
    }

    #[test]
    fn beautifies_json5() {
        let out = beautify("{a:1}", "\t").unwrap();
        assert_eq!(out, "{\n\t\"a\": 1\n}");
    }
}
