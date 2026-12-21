//! 错误类型定义。
//!
//! 所有公开 API 统一返回 [`Result`]，便于库调用者与 CLI 以相同方式处理错误。

use std::fmt;

/// Json Assistant 的错误类型。
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// JSON 文本无法解析。
    #[error("JSON 解析失败: {0}")]
    InvalidJson(#[from] serde_json::Error),

    /// JSON5 文本无法解析。
    #[error("JSON5 解析失败: {0}")]
    InvalidJson5(String),

    /// 不支持的格式或选项。
    #[error("不支持的格式: {0}")]
    UnsupportedFormat(String),

    /// 查询表达式错误或查询未命中。
    #[error("查询失败: {0}")]
    Query(String),

    /// 文件系统或标准输入输出错误。
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    /// 其它带有上下文的错误。
    #[error("{0}")]
    Other(String),
}

/// 统一的结果类型别名。
pub type Result<T> = std::result::Result<T, Error>;

/// 将任意消息转换为 [`Error::Other`] 的便捷函数。
pub fn other<S: Into<String>>(message: S) -> Error {
    Error::Other(message.into())
}

/// 用显示信息构造错误，便于在不暴露内部类型时使用。
pub fn display_error<E: fmt::Display>(message: &str, source: E) -> Error {
    Error::Other(format!("{message}: {source}"))
}
