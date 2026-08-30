//! 错误类型定义

/// SDK 统一错误类型
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// 会话(session)未定义
    #[error("session interface undefined")]
    SessionUndefined,

    /// 登录失败
    #[error("login failed: {0}")]
    Login(String),

    /// 业务错误(如接口返回 IsSuccess=false)
    #[error("{0}")]
    Msg(String),

    /// HTTP 请求失败
    #[error("http request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// HTTP 状态码异常(非 2xx)
    #[error("http status error: status={status}, url={url}, body={body}")]
    HttpStatus {
        /// 响应状态码
        status: reqwest::StatusCode,
        /// 请求的完整地址
        url: String,
        /// 响应体(最多 512 字符，便于排查)
        body: String,
    },

    /// 响应体为空(状态码为 2xx，但没有任何内容)
    #[error("empty response body: status={status}, url={url}")]
    EmptyBody {
        /// 响应状态码
        status: reqwest::StatusCode,
        /// 请求的完整地址
        url: String,
    },

    /// JSON 序列化/反序列化失败
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// Base64 解码失败
    #[error("base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),

    /// 系统时间错误
    #[error("system time error: {0}")]
    Time(#[from] std::time::SystemTimeError),
}

pub type Result<T> = std::result::Result<T, Error>;