//! JSON 删除：按 JSONPath 路径删除指定的键或数组元素。

use crate::error::{Error, Result};
use crate::json::{parse_lenient, parse_path, to_string_pretty};

/// 从 JSON 中删除指定路径的键或元素。
///
/// `paths` 是 JSONPath 表达式，用逗号分隔，例如 `$.a.b,$.c[0]`。
///
/// # Errors
///
/// 当输入不是合法 JSON 或路径表达式无效时返回错误。
pub fn delete(text: &str, paths: &str) -> Result<String> {
    let mut value = parse_lenient(text)?;
    let path_list: Vec<&str> = paths
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    for path in &path_list {
        let segments = parse_path(path)?;
        remove_path(&mut value, &segments)?;
    }

    Ok(to_string_pretty(&value, "  "))
}

/// 递归地移除路径指向的值。
fn remove_path(value: &mut serde_json::Value, segments: &[crate::json::PathSegment]) -> Result<()> {
    if segments.is_empty() {
        return Ok(());
    }

    match value {
        serde_json::Value::Object(map) => {
            let seg = &segments[0];
            match seg {
                crate::json::PathSegment::Key(key) => {
                    if segments.len() == 1 {
                        map.remove(key);
                    } else {
                        if let Some(child) = map.get_mut(key) {
                            remove_path(child, &segments[1..])?;
                        }
                    }
                }
                _ => {
                    return Err(Error::Query(format!(
                        "对象路径不支持索引/通配符: {}",
                        seg_to_string(seg)
                    )));
                }
            }
        }
        serde_json::Value::Array(arr) => {
            let seg = &segments[0];
            match seg {
                crate::json::PathSegment::Index(idx) => {
                    if segments.len() == 1 {
                        if *idx < arr.len() {
                            arr.remove(*idx);
                        }
                    } else {
                        if *idx < arr.len() {
                            remove_path(&mut arr[*idx], &segments[1..])?;
                        }
                    }
                }
                crate::json::PathSegment::Wildcard => {
                    // 通配符删除：对所有子元素应用剩余路径
                    let remaining = &segments[1..];
                    for item in arr.iter_mut() {
                        remove_path(item, remaining)?;
                    }
                }
                crate::json::PathSegment::Key(_) => {
                    return Err(Error::Query(
                        "数组路径不支持键名".to_string(),
                    ));
                }
            }
        }
        _ => {
            return Err(Error::Query("无法在原始值上继续路径".to_string()));
        }
    }

    Ok(())
}

fn seg_to_string(seg: &crate::json::PathSegment) -> String {
    match seg {
        crate::json::PathSegment::Key(k) => k.clone(),
        crate::json::PathSegment::Index(i) => i.to_string(),
        crate::json::PathSegment::Wildcard => "*".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_key() {
        let out = delete(r#"{"a":1,"b":2}"#, "$.a").unwrap();
        assert!(!out.contains("\"a\""));
        assert!(out.contains("\"b\""));
    }

    #[test]
    fn delete_nested() {
        let out = delete(r#"{"a":{"b":1}}"#, "$.a.b").unwrap();
        assert!(!out.contains("\"b\""));
    }

    #[test]
    fn delete_array_index() {
        let out = delete(r#"{"a":[1,2,3]}"#, "$.a[1]").unwrap();
        assert!(out.contains("1"));
        assert!(out.contains("3"));
        assert!(!out.contains("2"));
    }

    #[test]
    fn delete_multiple() {
        let out = delete(r#"{"a":1,"b":2,"c":3}"#, "$.a,$.c").unwrap();
        assert!(!out.contains("\"a\""));
        assert!(!out.contains("\"c\""));
        assert!(out.contains("\"b\""));
    }
}