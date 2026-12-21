//! 关键词搜索：在 JSON 文本中查找关键词，返回所有出现位置，用于高亮与跳转。
//!
//! 与 JMESPath/JSONPath 表达式查询不同，关键词搜索是在原始 JSON 文本中做子串匹配，
//! 类似 IDE 的“查找”功能：输入关键词、显示匹配计数（如 1/3）、上下跳转、高亮匹配项。

use crate::error::Result;

/// 单个匹配跨度：在原始文本中的字节索引范围。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchSpan {
    /// 匹配开始的字节索引
    pub byte_start: usize,
    /// 匹配结束的字节索引（不含）
    pub byte_end: usize,
}

/// 搜索结果。
#[derive(Debug, Clone, Default)]
pub struct SearchResult {
    /// 所有匹配的跨度，按位置升序排列
    pub spans: Vec<MatchSpan>,
    /// 当前选中的匹配索引（0-based）
    pub current: usize,
}

impl SearchResult {
    /// 匹配总数。
    pub fn total(&self) -> usize {
        self.spans.len()
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// 当前选中的跨度（若无匹配则返回 None）。
    pub fn current_span(&self) -> Option<&MatchSpan> {
        self.spans.get(self.current)
    }
}

/// 文本片段，用于富文本高亮渲染。
#[derive(Debug, Clone)]
pub struct TextSegment {
    /// 片段文本
    pub text: String,
    /// 是否为高亮（命中关键词）片段
    pub highlighted: bool,
    /// 是否为当前选中的匹配片段
    pub current: bool,
}

/// 在文本中搜索关键词，返回所有匹配跨度。
///
/// `case_sensitive` 控制是否区分大小写。关键词为空时返回空结果。
///
/// # Errors
///
/// 目前不会返回错误，保留 `Result` 以便未来扩展（如支持正则等）。
pub fn search(text: &str, keyword: &str, case_sensitive: bool) -> Result<SearchResult> {
    if keyword.is_empty() {
        return Ok(SearchResult::default());
    }

    let (search_text, search_keyword) = if case_sensitive {
        (text.to_string(), keyword.to_string())
    } else {
        (text.to_lowercase(), keyword.to_lowercase())
    };

    let mut spans = Vec::new();
    let mut search_start = 0usize;

    while let Some(pos) = search_text[search_start..].find(&search_keyword) {
        let abs_start = search_start + pos;
        let abs_end = abs_start + keyword.len();
        spans.push(MatchSpan {
            byte_start: abs_start,
            byte_end: abs_end,
        });
        search_start = abs_end;
    }

    Ok(SearchResult {
        spans,
        current: 0,
    })
}

/// 将文本按匹配跨度分割为文本片段，用于富文本渲染。
///
/// 片段按在文本中的出现顺序排列，高亮片段与普通片段交替出现。
pub fn segment_text(text: &str, result: &SearchResult) -> Vec<TextSegment> {
    if result.spans.is_empty() {
        return vec![TextSegment {
            text: text.to_string(),
            highlighted: false,
            current: false,
        }];
    }

    let mut segments = Vec::new();
    let mut byte_pos = 0usize;

    for (idx, span) in result.spans.iter().enumerate() {
        if span.byte_start > byte_pos {
            segments.push(TextSegment {
                text: text[byte_pos..span.byte_start].to_string(),
                highlighted: false,
                current: false,
            });
        }
        segments.push(TextSegment {
            text: text[span.byte_start..span.byte_end].to_string(),
            highlighted: true,
            current: idx == result.current,
        });
        byte_pos = span.byte_end;
    }

    if byte_pos < text.len() {
        segments.push(TextSegment {
            text: text[byte_pos..].to_string(),
            highlighted: false,
            current: false,
        });
    }

    segments
}

/// 将美化后的 JSON 按行分割，并在行内按匹配跨度做高亮分段。
///
/// 返回每一行的片段列表，便于在 egui 中按行渲染（每行内部可水平排列片段，
/// 行与行之间自动换行）。
pub fn segment_lines(pretty_json: &str, result: &SearchResult) -> Vec<Vec<TextSegment>> {
    let mut lines_segments = Vec::new();
    let mut byte_pos = 0usize;

    for line in pretty_json.lines() {
        let line_bytes = line.len();
        let line_end = byte_pos + line_bytes;

        // 收集属于这一行的 spans，并将字节位置映射为行内位置
        let line_spans: Vec<MatchSpan> = result
            .spans
            .iter()
            .filter(|s| s.byte_start >= byte_pos && s.byte_start < line_end)
            .map(|s| MatchSpan {
                byte_start: s.byte_start - byte_pos,
                byte_end: s.byte_end.min(line_end) - byte_pos,
            })
            .collect();

        let line_result = SearchResult {
            spans: line_spans,
            current: result.current,
        };

        let segments = segment_text(line, &line_result);
        lines_segments.push(segments);

        byte_pos = line_end + 1; // +1 for '\n'
    }

    lines_segments
}

/// 将当前索引向前/向后移动，循环（到达末尾后回到开头，反之亦然）。
pub fn move_current(result: &mut SearchResult, delta: isize) {
    if result.spans.is_empty() {
        return;
    }
    let n = result.spans.len() as isize;
    let new_cur = ((result.current as isize) + delta).rem_euclid(n);
    result.current = new_cur as usize;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_keyword() {
        let result = search(r#"{"name":"accWaveZCH3"}"#, "accWaveZCH3", true).unwrap();
        assert_eq!(result.total(), 1);
        // "accWaveZCH3" 在 {"name":"..."} 中从第 9 字节开始，长度 11，结束于第 20 字节（不含）
        assert_eq!(result.current_span().unwrap().byte_start, 9);
        assert_eq!(result.current_span().unwrap().byte_end, 20);
    }

    #[test]
    fn case_insensitive() {
        let result = search(r#"{"name":"AccWaveZCH3"}"#, "accwavezch3", false).unwrap();
        assert_eq!(result.total(), 1);
    }

    #[test]
    fn case_sensitive_no_match() {
        let result = search(r#"{"name":"AccWaveZCH3"}"#, "accwavezch3", true).unwrap();
        assert_eq!(result.total(), 0);
    }

    #[test]
    fn multiple_matches() {
        let result = search(r#"{"a":"x","b":"x"}"#, "x", true).unwrap();
        assert_eq!(result.total(), 2);
    }

    #[test]
    fn empty_keyword_returns_empty() {
        let result = search(r#"{"a":"x"}"#, "", true).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn move_current_wraps() {
        let mut result = SearchResult {
            spans: vec![
                MatchSpan {
                    byte_start: 0,
                    byte_end: 1,
                },
                MatchSpan {
                    byte_start: 2,
                    byte_end: 3,
                },
                MatchSpan {
                    byte_start: 4,
                    byte_end: 5,
                },
            ],
            current: 0,
        };
        move_current(&mut result, 1);
        assert_eq!(result.current, 1);
        move_current(&mut result, 1);
        assert_eq!(result.current, 2);
        move_current(&mut result, 1);
        assert_eq!(result.current, 0);
        move_current(&mut result, -1);
        assert_eq!(result.current, 2);
    }

    #[test]
    fn segment_text_splits_correctly() {
        let result = search(r#"{"a":"x","b":"x"}"#, "x", true).unwrap();
        let segs = segment_text(r#"{"a":"x","b":"x"}"#, &result);
        assert_eq!(segs.len(), 5);
        assert_eq!(segs[0].text, r#"{"a":""#);
        assert!(!segs[0].highlighted);
        assert_eq!(segs[1].text, "x");
        assert!(segs[1].highlighted);
        assert!(segs[1].current); // 第一个匹配，current=0
        assert_eq!(segs[3].text, "x");
        assert!(segs[3].highlighted);
        assert!(!segs[3].current); // 第二个匹配，不是 current
    }

    #[test]
    fn segment_lines_marks_current() {
        let result = search(r#"{"a":"x"}"#, "x", true).unwrap();
        let lines = segment_lines(r#"{"a":"x"}"#, &result);
        assert_eq!(lines.len(), 1);
        let highlight = &lines[0][1];
        assert!(highlight.highlighted);
        assert!(highlight.current);
    }
}
