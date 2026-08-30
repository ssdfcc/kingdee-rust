//! 登录适配器公共逻辑

use crate::error::{Error, Result};
use crate::session::SessionData;

/// 解析登录接口响应
///
/// `LoginResultType == 1` 表示成功，响应体即为 `SessionData`。
pub(crate) fn parse_login_response(resp_body: &[u8]) -> Result<SessionData> {
    let value: serde_json::Value = serde_json::from_slice(resp_body)?;
    let result_type = value.get("LoginResultType")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if result_type != 1 {
        let message = value
            .get("Message")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&String::from_utf8_lossy(resp_body))
            .to_string();
        return Err(Error::Login(message));
    }
    let data: SessionData = serde_json::from_value(value)?;
    Ok(data)
}