//! 核心：会话管理与请求调用
//!
//! 职责：
//! - 组合 [`Fetcher`] 与 [`Session`]，发起带 kdsvc session id 的请求
//! - 定时刷新 session（默认 15 分钟，因为金蝶服务端默认 20 分钟过期）
//! - 被动刷新：请求返回 session 过期（MsgCode=1）时，刷新后重试

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::error::{Error, Result};
use crate::fetcher::FetcherRef;
use crate::session::{SessionData, SessionRef};

/// 判断响应是否为 session 过期
pub fn is_session_expired(body: &[u8]) -> bool {
    let Ok(v) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    let is_success = v
        .pointer("/Result/ResponseStatus/IsSuccess")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let msg_code = v
        .pointer("/Result/ResponseStatus/MsgCode")
        .and_then(|x| x.as_i64())
        .unwrap_or(0);
    !is_success && msg_code == 1
}

/// 核心，持有抓取器与会话
pub struct Core {
    fetcher: FetcherRef,
    session: Arc<RwLock<Option<SessionRef>>>,
    refresh_interval: Arc<RwLock<Duration>>,
    expired_retry_count: Arc<RwLock<usize>>,
    /// 定时刷新任务的取消信号
    cancel_tx: Mutex<Option<watch::Sender<bool>>>,
    refresh_job: Mutex<Option<JoinHandle<()>>>,
}

impl std::fmt::Debug for Core {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Core")
            .field("refresh_interval", &*self.refresh_interval.read().unwrap())
            .field("expired_retry_count", &*self.expired_retry_count.read().unwrap())
            .field("session_set", &self.session.read().unwrap().is_some())
            .finish()
    }
}

impl Core {
    /// 创建核心
    ///
    /// 若提供了 session 则会立即刷新（登录），并启动定时刷新任务。
    /// session 为 `None` 时（如仅调用免登录的 [`crate::client::Client::get_data_center_list`]），
    /// 不会启动定时任务，直到通过 [`Core::set_session`] 设置。
    pub async fn new(fetcher: FetcherRef, session: Option<SessionRef>) -> Result<Arc<Self>> {
        let core = Arc::new(Self {
            fetcher,
            session: Arc::new(RwLock::new(session)),
            refresh_interval: Arc::new(RwLock::new(Duration::from_secs(15 * 60))),
            expired_retry_count: Arc::new(RwLock::new(1)),
            cancel_tx: Mutex::new(None),
            refresh_job: Mutex::new(None),
        });
        if core.session.read().unwrap().is_some() {
            core.refresh_session().await?;
            core.run_refresh_job();
        }
        Ok(core)
    }

    /// 获取抓取器
    pub fn fetcher(&self) -> &FetcherRef {
        &self.fetcher
    }

    /// 设置 session 接口
    pub fn set_session(&self, val: SessionRef) -> &Self {
        *self.session.write().unwrap() = Some(val);
        self.run_refresh_job();
        self
    }

    /// 设置刷新 session 间隔时间（并重启定时任务）
    pub fn set_refresh_interval(&self, val: Duration) -> &Self {
        *self.refresh_interval.write().unwrap() = val;
        self.run_refresh_job();
        self
    }

    /// 设置 session 过期重试次数
    pub fn set_session_expired_retry_count(&self, val: usize) -> &Self {
        *self.expired_retry_count.write().unwrap() = val;
        self
    }

    /// 设置 session 接口并刷新
    pub async fn set_session_and_refresh(&self, login: SessionRef) -> Result<()> {
        self.set_session(login);
        self.refresh_session().await
    }

    /// 获取 session 数据
    pub async fn get_session_data(&self) -> Result<SessionData> {
        let s = self
            .session
            .read()
            .unwrap()
            .clone()
            .ok_or(Error::SessionUndefined)?;
        s.get_session().await
    }

    /// 获取 KDSVCSessionId
    pub async fn get_kdsvc_session_id(&self) -> Result<String> {
        Ok(self.get_session_data().await?.kdsvc_session_id)
    }

    /// 刷新 session
    pub async fn refresh_session(&self) -> Result<()> {
        let session = self
            .session
            .read()
            .unwrap()
            .clone()
            .ok_or(Error::SessionUndefined)?;
        let fetcher = Arc::clone(&self.fetcher);
        session.refresh_session(&fetcher).await
    }

    /// 请求（不经过 session 过期重试）
    pub async fn request(
        &self,
        service_name: &str,
        kdsvc_session_id: &str,
        params: Value,
    ) -> Result<Vec<u8>> {
        self.fetcher
            .run(service_name, kdsvc_session_id, params)
            .await
    }

    /// 请求（不经过 session 过期重试），直接传递 JSON 字节
    pub async fn request_buf(
        &self,
        service_name: &str,
        kdsvc_session_id: &str,
        buf: &[u8],
    ) -> Result<Vec<u8>> {
        self.fetcher.run_buf(service_name, kdsvc_session_id, buf).await
    }

    /// 按服务名调用（自动携带 session，过期自动刷新重试）
    pub async fn call(&self, service_name: &str, params: Value) -> Result<Vec<u8>> {
        self.call_inner(service_name, params, 0).await
    }

    /// 按服务名调用（自动携带 session，过期自动刷新重试），直接传递 JSON 字节
    pub async fn call_buf(&self, service_name: &str, buf: &[u8]) -> Result<Vec<u8>> {
        self.call_buf_inner(service_name, buf, 0).await
    }

    /// 关闭：停止定时刷新任务
    pub fn close(&self) {
        self.cancel_refresh_job();
    }

    fn call_inner<'a>(
        &'a self,
        service_name: &'a str,
        params: Value,
        count: usize,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<u8>>> + Send + 'a>> {
        Box::pin(async move {
            let session_id = self.current_session_id().await;
            let res = self
                .fetcher
                .run(service_name, &session_id, params.clone())
                .await?;
            let retry_count = *self.expired_retry_count.read().unwrap();
            if retry_count > 0 {
                if count >= retry_count {
                    return Ok(res);
                }
                if is_session_expired(&res) {
                    self.refresh_session().await?;
                    return self.call_inner(service_name, params, count + 1).await;
                }
            }
            Ok(res)
        })
    }

    fn call_buf_inner<'a>(
        &'a self,
        service_name: &'a str,
        buf: &'a [u8],
        count: usize,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<u8>>> + Send + 'a>> {
        Box::pin(async move {
            let session_id = self.current_session_id().await;
            let res = self
                .fetcher
                .run_buf(service_name, &session_id, buf)
                .await?;
            let retry_count = *self.expired_retry_count.read().unwrap();
            if retry_count > 0 {
                if count >= retry_count {
                    return Ok(res);
                }
                if is_session_expired(&res) {
                    self.refresh_session().await?;
                    return self.call_buf_inner(service_name, buf, count + 1).await;
                }
            }
            Ok(res)
        })
    }

    /// 获取当前 kdsvc session id；session 未设置时返回空串
    ///
    /// 空 session 用于免登录接口（如获取账套列表），
    /// 设置的 session 尚未登录成功时同样以空串请求（服务端会返回未登录错误）。
    async fn current_session_id(&self) -> String {
        let s = self.session.read().unwrap().clone();
        match s {
            Some(s) => s.get_session().await.map(|d| d.kdsvc_session_id).unwrap_or_default(),
            None => String::new(),
        }
    }

    /// 启动定时刷新任务；若存在旧的定时任务，会先取消并覆盖
    fn run_refresh_job(&self) {
        let mut cancel_guard = self.cancel_tx.lock().unwrap();
        if let Some(tx) = cancel_guard.take() {
            let _ = tx.send(true); // 取消旧任务
        }
        let interval = *self.refresh_interval.read().unwrap();
        if interval.is_zero() {
            return;
        }
        let (tx, mut rx) = watch::channel(false);
        *cancel_guard = Some(tx);
        drop(cancel_guard);

        let fetcher = Arc::clone(&self.fetcher);
        let session = Arc::clone(&self.session);
        let handle = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = tokio::time::sleep(interval) => {
                        // session 未设置时跳过（等 set_session 后再重启任务）
                        let s = session.read().unwrap().clone();
                        if let Some(s) = s {
                            let _ = s.refresh_session(&fetcher).await;
                        }
                    }
                    _ = rx.changed() => break,
                }
            }
        });
        *self.refresh_job.lock().unwrap() = Some(handle);
    }

    /// 取消定时刷新任务
    fn cancel_refresh_job(&self) {
        if let Some(tx) = self.cancel_tx.lock().unwrap().take() {
            let _ = tx.send(true);
        }
    }
}

/// 便捷别名：线程安全、可共享的核心
pub type CoreRef = Arc<Core>;