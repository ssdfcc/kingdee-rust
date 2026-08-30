//! 会话(session)抽象

use std::sync::Arc;

use async_trait::async_trait;
use serde::Deserialize;

use crate::error::Result;
use crate::fetcher::FetcherRef;

/// 会话
///
/// 实现该 trait 即可自定义登录方式。
/// 内置实现见 [`crate::adapters`] 下的三种登录方式。
#[async_trait]
pub trait Session: Send + Sync {
    /// 刷新 session(登录)
    ///
    /// `fetcher` 用于调用登录接口，登录请求不需要携带 kdsvc session id。
    async fn refresh_session(&self, fetcher: &FetcherRef) -> Result<()>;

    /// 获取当前 session 数据
    async fn get_session(&self) -> Result<SessionData>;
}

/// session 数据，即登录接口的响应体
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SessionData {
    /// kdsvc session id
    #[serde(rename = "KDSVCSessionId", default)]
    pub kdsvc_session_id: String,
    /// 会话上下文
    #[serde(default)]
    pub context: SessionContext,
}

/// 会话上下文
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct SessionContext {
    /// 用户语言，如 zh-CN
    pub user_locale: String,
    /// sessionid
    pub session_id: String,
    /// 用户内码
    pub user_id: i64,
    /// 用户名
    pub user_name: String,
    /// 自定义名称
    pub custom_name: String,
    /// 账套名称
    pub data_center_name: String,
    /// 用户令牌
    pub user_token: String,
}

/// 便捷别名：线程安全、可共享的会话
pub type SessionRef = Arc<dyn Session>;