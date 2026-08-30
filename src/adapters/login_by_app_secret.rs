//! 通过 appSecret 登录

use std::sync::RwLock;

use async_trait::async_trait;
use serde_json::json;

use super::login_common;
use crate::consts::LOGIN_BY_APP_SECRET_API;
use crate::error::{Error, Result};
use crate::fetcher::FetcherRef;
use crate::session::{Session, SessionData};

/// 通过 appSecret 登录
#[derive(Debug)]
pub struct LoginByAppSecret {
    /// 账套ID
    pub account_id: String,
    /// 用户名
    pub username: String,
    /// 应用ID
    pub app_id: String,
    /// 应用秘钥
    pub app_secret: String,
    /// 语言ID
    pub language_id: String,

    session: RwLock<Option<SessionData>>,
}

impl LoginByAppSecret {
    /// 创建登录适配器
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        account_id: impl Into<String>,
        username: impl Into<String>,
        app_id: impl Into<String>,
        app_secret: impl Into<String>,
        language_id: impl Into<String>,
    ) -> Self {
        Self {
            account_id: account_id.into(),
            username: username.into(),
            app_id: app_id.into(),
            app_secret: app_secret.into(),
            language_id: language_id.into(),
            session: RwLock::new(None),
        }
    }
}

#[async_trait]
impl Session for LoginByAppSecret {
    async fn refresh_session(&self, fetcher: &FetcherRef) -> Result<()> {
        let params = json!({
            "parameters": [
                self.account_id,
                self.username,
                self.app_id,
                self.app_secret,
                self.language_id,
            ]
        });
        let resp_body = fetcher.run(LOGIN_BY_APP_SECRET_API, "", params).await?;
        let data = login_common::parse_login_response(&resp_body)?;
        *self.session.write().unwrap() = Some(data);
        Ok(())
    }

    async fn get_session(&self) -> Result<SessionData> {
        self.session
            .read()
            .unwrap()
            .clone()
            .ok_or(Error::SessionUndefined)
    }
}