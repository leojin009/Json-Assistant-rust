//! Json Assistant 的 Rust 实现。
//!
//! 该项目移植了 IntelliJ 插件 [Json-Assistant](https://github.com/MemoryZy/Json-Assistant)
//! 中与 IDE 无关的核心能力：JSON 处理、格式互转、查询以及序列化转换。
//! 所有能力均以库函数暴露，并通过 `json-assistant` 命令行工具调用。

pub mod error;
pub mod json;
pub mod processor;
pub mod query;

pub use error::{Error, Result};
pub use json::{parse, parse_json5, parse_lenient};
pub use serde_json::Value;