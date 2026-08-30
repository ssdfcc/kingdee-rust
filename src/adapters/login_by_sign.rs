//! 通过 sign 签名登录
//!
//! 官方推荐此方式，更安全。

use std::sync::RwLock;

use async_trait::async_trait;
use serde_json::json;

use super::login_common;
use crate::consts::LOGIN_BY_SIGN_API;
use crate::error::{Error, Result};
use crate::fetcher::FetcherRef;
use crate::session::{Session, SessionData};

/// 通过签名登录
#[derive(Debug)]
pub struct LoginBySign {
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

impl LoginBySign {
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

    /// 计算签名：对 [账套ID, 用户名, 应用ID, 应用秘钥, 时间戳] 排序后拼接，再做 SHA256
    fn get_sign(&self, timestamp: &str) -> String {
        calc_sign(
            &self.account_id,
            &self.username,
            &self.app_id,
            &self.app_secret,
            timestamp,
        )
    }
}

/// 计算 sign 登录的签名
///
/// 规则：将五个参数字符串字典序排序后直接拼接，再计算 SHA256 的十六进制小写串。
pub fn calc_sign(
    account_id: &str,
    username: &str,
    app_id: &str,
    app_secret: &str,
    timestamp: &str,
) -> String {
    let mut arr = vec![
        account_id.to_string(),
        username.to_string(),
        app_id.to_string(),
        app_secret.to_string(),
        timestamp.to_string(),
    ];
    arr.sort();
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for part in arr {
        hasher.update(part.as_bytes());
    }
    hex_encode(&hasher.finalize())
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

#[async_trait]
impl Session for LoginBySign {
    async fn refresh_session(&self, fetcher: &FetcherRef) -> Result<()> {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs()
            .to_string();
        let params = json!({
            "parameters": [
                self.account_id,
                self.username,
                self.app_id,
                timestamp,
                self.get_sign(&timestamp),
                self.language_id,
            ]
        });
        let resp_body = fetcher.run(LOGIN_BY_SIGN_API, "", params).await?;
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