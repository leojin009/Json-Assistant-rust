//! JSON 查询：JMESPath 与 JSONPath 子集，以及关键词搜索。

mod jmespath;
mod jsonpath;
mod search;

pub use jmespath::jmespath_query;
pub use jsonpath::jsonpath_query;
pub use search::{
    move_current, search, segment_lines, segment_text, MatchSpan, SearchResult, TextSegment,
};

use crate::error::Result;

/// 查询语言。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QueryLanguage {
    /// JSONPath 子集（$.a.b[0] 形式）。
    #[default]
    JsonPath,
    /// JMESPath（a.b[0] 形式）。
    JmesPath,
}

/// 对 JSON 文本执行查询，返回匹配结果的 JSON 表示。
///
/// # Errors
///
/// 输入不是合法 JSON 或查询失败时返回错误。
pub fn query(text: &str, expression: &str, language: QueryLanguage) -> Result<String> {
    let value = crate::json::parse_lenient(text)?;
    match language {
        QueryLanguage::JsonPath => jsonpath_query(&value, expression),
        QueryLanguage::JmesPath => jmespath_query(&value, expression),
    }
}
