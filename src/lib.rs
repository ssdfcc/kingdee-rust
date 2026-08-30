//! # 金蝶云星空 K3Cloud WebAPI Rust SDK
//!
//! 通过 webapi 实现金蝶云星空企业版接口调用（在 8.x 版本测试通过）。
//!
//! ## 特性
//!
//! - 内置 30+ 操作方法，可直接根据服务名请求
//! - 支持三种登录方式：签名登录 / AppSecret 登录 / 账号密码登录
//! - 支持定时刷新 session（默认 15 分钟）
//! - 支持被动刷新 session（过期自动重试）
//! - 可后置登录接口（先免登录获取账套列表，再设置登录）
//! - 可使用池并发执行
//!
//! ## 快速上手
//!
//! ```no_run
//! use std::sync::Arc;
//! use kingdee::adapters::LoginBySign;
//! use kingdee::session::Session;
//!
//! #[tokio::main]
//! async fn main() -> kingdee::error::Result<()> {
//!     // 1. 创建登录适配器(推荐 sign 登录，更安全)
//!     let login = Arc::new(LoginBySign::new(
//!         "ACCOUNT_ID",
//!         "USER_NAME",
//!         "APP_ID",
//!         "APP_SECRET",
//!         "LANGUAGE_ID",
//!     ));
//!     let session: Arc<dyn Session> = login;
//!
//!     // 2. 创建客户端(自动登录)
//!     let client = kingdee::new("http://127.0.0.1:9010/K3Cloud/", Some(session)).await?;
//!
//!     // 3. 调用接口
//!     let raw = client
//!         .view("STK_InStock", serde_json::json!({"Number": "CGRK00019"}))
//!         .await?;
//!     println!("{}", String::from_utf8_lossy(&raw));
//!     Ok(())
//! }
//! ```

pub mod adapters;
pub mod client;
pub mod consts;
pub mod core;
pub mod error;
pub mod fetcher;
pub mod methods;
pub mod model;
pub mod pool;
pub mod session;
pub mod utils;

use std::sync::Arc;

pub use client::Client;
pub use core::Core;
pub use error::{Error, Result};
pub use fetcher::{Fetcher, FetcherRef};
pub use model::{
    FilterCompare, FilterItem, FilterLogic, ResponseStatus, ViewParams,
};
pub use session::{Session, SessionData, SessionRef};

/// 创建客户端
///
/// - `base_url`：api 请求基地址，如 `http://127.0.0.1:9010/K3Cloud/`
/// - `session`：登录适配器。传 `None` 时仅可调用免登录接口
///   （如 [`Client::get_data_center_list`]），之后可通过 `set_session` 后置登录。
///
/// 提供 session 时会立即登录并启动定时刷新任务；登录失败则返回错误。
pub async fn new(base_url: &str, session: Option<SessionRef>) -> Result<Client> {
    let fetcher: FetcherRef = Arc::new(adapters::FetcherHTTP::new(base_url));
    let core = Core::new(fetcher, session).await?;
    Ok(Client::new(core))
}

/// 使用自定义抓取器创建客户端
pub async fn new_by_fetcher(fetcher: FetcherRef, session: Option<SessionRef>) -> Result<Client> {
    let core = Core::new(fetcher, session).await?;
    Ok(Client::new(core))
}

/// 使用自定义核心创建客户端
pub fn new_by_core(core: Arc<Core>) -> Client {
    Client::new(core)
}