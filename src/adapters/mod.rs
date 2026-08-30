//! 适配器
//!
//! 提供默认的 HTTP 抓取器与三种登录方式。

mod fetcher_http;
mod login_by_app_secret;
mod login_by_sign;
mod login_by_validate_user;
mod login_common;

pub use fetcher_http::FetcherHTTP;
pub use login_by_app_secret::LoginByAppSecret;
pub use login_by_sign::{calc_sign, LoginBySign};
pub use login_by_validate_user::LoginByValidateUser;