//! HTTP 请求抓取器
//!
//! 复用 `reqwest::Client` 连接池。

use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde_json::Value;

use crate::error::{Error, Result};
use crate::fetcher::Fetcher;

/// 错误诊断信息中响应体的最大字符数，避免错误日志过长
const MAX_ERROR_BODY_CHARS: usize = 512;

/// 基于 HTTP 的请求抓取器
#[derive(Debug, Clone)]
pub struct FetcherHTTP {
    base_url: String,
    user_agent: Option<String>,
    api_client_identity: Option<String>,
    request_headers: HashMap<String, String>,
    client: reqwest::Client,
}

impl FetcherHTTP {
    /// 创建抓取器，`base_url` 为 api 请求基地址
    ///
    /// 示例：`http://127.0.0.1:9010/K3Cloud/`
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            user_agent: None,
            api_client_identity: None,
            request_headers: HashMap::new(),
            client: reqwest::Client::new(),
        }
    }

    /// 设置 api 请求的 UserAgent
    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// 设置客户端标识(如果系统设置了验证标识，则需要填写)
    pub fn with_api_client_identity(mut self, identity: impl Into<String>) -> Self {
        self.api_client_identity = Some(identity.into());
        self
    }

    /// 添加额外的 api 请求头
    pub fn with_request_headers(mut self, headers: HashMap<String, String>) -> Self {
        self.request_headers.extend(headers);
        self
    }

    fn get_request_url(&self, service_name: &str) -> String {
        let mut base_url = self.base_url.clone();
        if !base_url.ends_with('/') {
            base_url.push('/');
        }
        base_url + service_name
    }

    /// 组装请求头：默认头 + 用户额外头 + 本次会话头(会话头优先)
    fn get_request_headers(&self, more: &HashMap<String, String>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        // 注意：HeaderName::from_static 遇到含大写字母的名称会 panic，统一用 from_bytes 解析
        for (key, value) in [
            ("Content-Type", Some("application/json".to_string())),
            ("User-Agent", self.user_agent.clone()),
            ("api-client-identity", self.api_client_identity.clone()),
        ] {
            if let Some(v) = value
                && let Ok(name) = HeaderName::from_bytes(key.as_bytes())
                && let Ok(value) = HeaderValue::from_str(&v)
            {
                headers.insert(name, value);
            }
        }
        for (k, v) in &self.request_headers {
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(v),
            ) {
                headers.insert(name, value);
            }
        }
        for (k, v) in more {
            if !v.is_empty()
                && let (Ok(name), Ok(value)) = (
                    HeaderName::from_bytes(k.as_bytes()),
                    HeaderValue::from_str(v),
                )
            {
                headers.insert(name, value);
            }
        }
        headers
    }

    async fn request(
        &self,
        service_name: &str,
        headers: HeaderMap,
        body: Vec<u8>,
    ) -> Result<Vec<u8>> {
        let url = self.get_request_url(service_name);
        let resp = self
            .client
            .post(&url)
            .headers(headers)
            .body(body)
            .send()
            .await?;

        // reqwest 对 4xx/5xx 不返回 Err，必须自行判断；状态码需在消费 body 前取出
        let status = resp.status();
        let bytes = resp.bytes().await?.to_vec();

        if !status.is_success() {
            let body: String = String::from_utf8_lossy(&bytes)
                .chars()
                .take(MAX_ERROR_BODY_CHARS)
                .collect();
            return Err(Error::HttpStatus { status, url, body });
        }
        // 2xx 但无内容同样视为异常，避免下游出现难以定位的 json EOF 错误
        if bytes.iter().all(|b| b.is_ascii_whitespace()) {
            return Err(Error::EmptyBody { status, url });
        }
        Ok(bytes)
    }
}

#[async_trait]
impl Fetcher for FetcherHTTP {
    async fn run(
        &self,
        service_name: &str,
        kdsvc_session_id: &str,
        params: Value,
    ) -> Result<Vec<u8>> {
        let mut more = HashMap::new();
        if !kdsvc_session_id.is_empty() {
            more.insert("kdservice-sessionid".to_string(), kdsvc_session_id.to_string());
        }
        let headers = self.get_request_headers(&more);
        let body = serde_json::to_vec(&params)?;
        self.request(service_name, headers, body).await
    }

    async fn run_buf(
        &self,
        service_name: &str,
        kdsvc_session_id: &str,
        buf: &[u8],
    ) -> Result<Vec<u8>> {
        let mut more = HashMap::new();
        if !kdsvc_session_id.is_empty() {
            more.insert("kdservice-sessionid".to_string(), kdsvc_session_id.to_string());
        }
        let headers = self.get_request_headers(&more);
        self.request(service_name, headers, buf.to_vec()).await
    }
}