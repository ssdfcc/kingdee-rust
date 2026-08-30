//! 请求抓取器抽象
//!
//! 默认实现为 [`crate::adapters::FetcherHTTP`]，可自行实现以自定义请求协议(如测试用 Mock)。

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;

use crate::error::Result;

/// 请求抓取器
#[async_trait]
pub trait Fetcher: Send + Sync {
    /// 发送请求，`params` 会被序列化为 JSON 请求体
    async fn run(
        &self,
        service_name: &str,
        kdsvc_session_id: &str,
        params: Value,
    ) -> Result<Vec<u8>>;

    /// 发送请求，直接使用给定的 JSON 字节作为请求体
    async fn run_buf(&self, service_name: &str, kdsvc_session_id: &str, buf: &[u8])
        -> Result<Vec<u8>>;
}

/// 便捷别名：线程安全、可共享的抓取器
pub type FetcherRef = Arc<dyn Fetcher>;