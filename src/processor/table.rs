//! JSON 表格化：将 JSON 转换为表格文本表示。
//!
//! 对象数组会被展开为行，每个键为一列；单个对象会被展开为键值对两列。

use crate::error::Result;
use crate::json::parse_lenient;

/// 将 JSON 文本转换为表格文本。
///
/// # Errors
///
/// 当输入不是合法 JSON 或 JSON5 时返回错误。
pub fn to_table(text: &str) -> Result<String> {
    let value = parse_lenient(text)?;
    match value {
        serde_json::Value::Array(arr) => {
            if arr.is_empty() {
                return Ok("[]".to_string());
            }
            // 检查是否全是对象
            if arr.iter().all(|v| v.is_object()) {
                object_array_to_table(&arr)
            } else {
                // 原始值数组，每行一个值
                let mut lines: Vec<String> = Vec::new();
                lines.push("┌─────────────┐".to_string());
                lines.push("│     值      │".to_string());
                lines.push("├─────────────┤".to_string());
                for item in &arr {
                    lines.push(format!("│ {:<11} │", item));
                }
                lines.push("└─────────────┘".to_string());
                Ok(lines.join("\n"))
            }
        }
        serde_json::Value::Object(map) => {
            if map.is_empty() {
                return Ok("{}".to_string());
            }
            let mut lines: Vec<String> = Vec::new();
            let key_width = map.keys().map(|k| k.len()).max().unwrap_or(0).max(4);
            let val_width = 20;
            let total = key_width + val_width + 7;
            lines.push(format!("┌{}┐", "─".repeat(total)));
            lines.push(format!(
                "│ {:<key_width$} │ {:<val_width$} │",
                "键", "值", key_width = key_width, val_width = val_width
            ));
            lines.push(format!("├{}┤", "─".repeat(total)));
            for (k, v) in &map {
                lines.push(format!(
                    "│ {:<key_width$} │ {:<val_width$} │",
                    k, v, key_width = key_width, val_width = val_width
                ));
            }
            lines.push(format!("└{}┘", "─".repeat(total)));
            Ok(lines.join("\n"))
        }
        _ => Ok(value.to_string()),
    }
}

/// 将对象数组转换为表格。
fn object_array_to_table(arr: &[serde_json::Value]) -> Result<String> {
    // 收集所有键
    let mut keys: Vec<String> = Vec::new();
    for obj in arr {
        if let serde_json::Value::Object(map) = obj {
            for k in map.keys() {
                if !keys.contains(k) {
                    keys.push(k.clone());
                }
            }
        }
    }

    if keys.is_empty() {
        return Ok("[]".to_string());
    }

    // 计算每列宽度
    let mut col_widths: Vec<usize> = keys.iter().map(|k| k.len()).collect();
    for obj in arr {
        if let serde_json::Value::Object(map) = obj {
            for (i, k) in keys.iter().enumerate() {
                if let Some(v) = map.get(k) {
                    let w = v.to_string().len();
                    if w > col_widths[i] {
                        col_widths[i] = w;
                    }
                }
            }
        }
    }

    let total_width: usize = col_widths.iter().sum::<usize>() + keys.len() * 3 + 1;

    let mut lines: Vec<String> = Vec::new();

    // 顶边框
    lines.push(format!("┌{}┐", "─".repeat(total_width)));

    // 表头
    let mut header = String::from("│");
    for (i, k) in keys.iter().enumerate() {
        header.push_str(&format!(" {:<w$} │", k, w = col_widths[i]));
    }
    lines.push(header);

    // 分隔行
    let mut sep = String::from("├");
    for (i, w) in col_widths.iter().enumerate() {
        if i > 0 {
            sep.push_str("┼");
        }
        sep.push_str(&"─".repeat(w + 2));
    }
    sep.push_str("┤");
    lines.push(sep);

    // 数据行
    for obj in arr {
        if let serde_json::Value::Object(map) = obj {
            let mut row = String::from("│");
            for (i, k) in keys.iter().enumerate() {
                let v = map.get(k).unwrap_or(&serde_json::Value::Null);
                row.push_str(&format!(" {:<w$} │", v, w = col_widths[i]));
            }
            lines.push(row);
        }
    }

    // 底边框
    lines.push(format!("└{}┘", "─".repeat(total_width)));

    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_of_object_array() {
        let out = to_table(r#"[{"name":"Json","age":1},{"name":"Rust","age":2}]"#).unwrap();
        assert!(out.contains("name"));
        assert!(out.contains("age"));
        assert!(out.contains("Json"));
        assert!(out.contains("Rust"));
    }

    #[test]
    fn table_of_single_object() {
        let out = to_table(r#"{"name":"Json","age":1}"#).unwrap();
        assert!(out.contains("name"));
        assert!(out.contains("Json"));
    }
}