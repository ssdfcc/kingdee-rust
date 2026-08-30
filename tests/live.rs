//! 真实服务器集成测试
//!
//! 不依赖 Mock，直接连接金蝶云星空 WebAPI。
//! 需要先在项目根目录创建 `.env`（可参考 [`.env.example`]），然后运行：
//!
//! ```bash
//! cargo test --test live -- --ignored --nocapture
//! ```
//!
//! 环境变量或 `.env` 缺失时测试会打印提示并跳过（不失败），
//! 因此默认的 `cargo test` 不受影响。

use std::collections::HashSet;
use std::env;
use std::sync::Arc;
use std::time::Duration;

use kingdee::adapters::{LoginByAppSecret, LoginBySign, LoginByValidateUser};
use kingdee::{FilterCompare, FilterItem};
use kingdee::methods::{BillQueryOptions, Methods};
use kingdee::pool::Pool;
use kingdee::session::SessionRef;

/// 加载 .env(不存在时忽略)，并断言登录必需的环境变量齐备。
/// 缺失时打印提示并返回 None，测试据此跳过。
fn login_env() -> Option<LoginEnv> {
    dotenvy::dotenv().ok();
    let get = |key: &str| env::var(key).ok();
    // 登录必需的变量
    let account_id = get("ACCOUNT_ID");
    let username = get("USER_NAME");
    let app_id = get("APP_ID");
    let app_secret = get("APP_SECRET");
    let language_id = get("LANGUAGE_ID");
    if account_id.is_none()
        || username.is_none()
        || app_id.is_none()
        || app_secret.is_none()
        || language_id.is_none()
    {
        eprintln!(
            "跳过: 缺少登录配置。请复制 .env.example 为 .env 并填写 ACCOUNT_ID/USER_NAME/APP_ID/APP_SECRET/LANGUAGE_ID"
        );
        return None;
    }
    let base_url = get("BASE_URL");
    if base_url.is_none() {
        eprintln!("跳过: 缺少 BASE_URL 配置。请填写 .env 中的 BASE_URL");
        return None;
    }
    Some(LoginEnv {
        base_url: base_url.unwrap(),
        account_id: account_id.unwrap(),
        username: username.unwrap(),
        app_id: app_id.unwrap(),
        app_secret: app_secret.unwrap(),
        user_password: get("USER_PASSWORD"),
        language_id: language_id.unwrap(),
    })
}

#[derive(Clone)]
struct LoginEnv {
    base_url: String,
    account_id: String,
    username: String,
    app_id: String,
    app_secret: String,
    user_password: Option<String>,
    language_id: String,
}

impl LoginEnv {
    /// 创建 sign 登录适配器
    fn sign_session(&self) -> SessionRef {
        Arc::new(LoginBySign::new(
            &self.account_id,
            &self.username,
            &self.app_id,
            &self.app_secret,
            &self.language_id,
        ))
    }
}

/// 三种登录方式逐一测试登录并打印 KDSVCSessionId

#[tokio::test]
#[ignore = "需要真实金蝶服务器,运行: cargo test --test live -- --ignored"]
async fn test_login_by_sign() {
    let Some(e) = login_env() else { return };
    let client = kingdee::new(&e.base_url, Some(e.sign_session()))
        .await
        .expect("登录失败");
    let sid = client
        .core
        .get_kdsvc_session_id()
        .await
        .expect("获取 session id 失败");
    println!("sign 登录成功, KDSVCSessionId: {sid}");
    assert!(!sid.is_empty(), "session id 不应为空");
}

#[tokio::test]
#[ignore = "需要真实金蝶服务器,运行: cargo test --test live -- --ignored"]
async fn test_login_by_app_secret() {
    let Some(e) = login_env() else { return };
    let login = Arc::new(LoginByAppSecret::new(
        &e.account_id,
        &e.username,
        &e.app_id,
        &e.app_secret,
        &e.language_id,
    ));
    let client = kingdee::new(&e.base_url, Some(login)).await.expect("登录失败");
    let sid = client
        .core
        .get_kdsvc_session_id()
        .await
        .expect("获取 session id 失败");
    println!("appSecret 登录成功, KDSVCSessionId: {sid}");
    assert!(!sid.is_empty(), "session id 不应为空");
}

#[tokio::test]
#[ignore = "需要真实金蝶服务器,运行: cargo test --test live -- --ignored"]
async fn test_login_by_validate_user() {
    let Some(e) = login_env() else { return };
    let Some(password) = e.user_password else {
        eprintln!("跳过: 未配置 USER_PASSWORD");
        return;
    };
    let login = Arc::new(LoginByValidateUser::new(
        &e.account_id,
        &e.username,
        &password,
        &e.language_id,
    ));
    let client = kingdee::new(&e.base_url, Some(login)).await.expect("登录失败");
    let sid = client
        .core
        .get_kdsvc_session_id()
        .await
        .expect("获取 session id 失败");
    println!("账号密码登录成功, KDSVCSessionId: {sid}");
    assert!(!sid.is_empty(), "session id 不应为空");
}

/// 免登录获取账套列表(数据中心列表)
#[tokio::test]
#[ignore = "需要真实金蝶服务器,运行: cargo test --test live -- --ignored"]
async fn test_get_data_center_list() {
    let Some(e) = login_env() else { return };
    let client = kingdee::new(&e.base_url, None)
        .await
        .expect("创建客户端失败");
    let raw = client
        .get_data_center_list()
        .await
        .expect("获取账套列表失败");
    let text = String::from_utf8_lossy(&raw);
    assert!(
        text.contains("Id") || text.contains("Name"),
        "响应不像账套列表: {text}"
    );
    println!("账套列表: {text}");
}

/// 查看单据(使用 .env 中 VIEW_NUMBER，默认 CGRK00019)
#[tokio::test]
#[ignore = "需要真实金蝶服务器,运行: cargo test --test live -- --ignored"]
async fn test_view() {
    let Some(e) = login_env() else { return };
    let number = env::var("VIEW_NUMBER").unwrap_or_else(|_| "CGRK00019".to_string());
    let client = kingdee::new(&e.base_url, Some(e.sign_session()))
        .await
        .expect("登录失败");

    let raw = client
        .view("STK_InStock", serde_json::json!({"Number": number}))
        .await
        .expect("view 调用失败");
    let text = String::from_utf8_lossy(&raw);
    let v: serde_json::Value = serde_json::from_str(&text).expect("响应不是合法 JSON");
    let is_success = v
        .pointer("/Result/ResponseStatus/IsSuccess")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    assert!(is_success, "view 返回失败: {text}");
    println!(
        "view 结果: {}",
        v.pointer("/Result/Result").unwrap_or(&serde_json::Value::Null)
    );
}

/// 通用单据列表翻页查询(methods.BillQuery，内部自动翻页)
#[tokio::test]
#[ignore = "需要真实金蝶服务器,运行: cargo test --test live -- --ignored"]
async fn test_bill_query_pagination() {
    let Some(e) = login_env() else { return };
    let form_id = env::var("QUERY_FORM_ID").unwrap_or_else(|_| "BD_MATERIAL".to_string());
    // 注意: 基础资料(如 BD_MATERIAL)主键是 FMATERIALID,单据(如 STK_InStock)主键才是 FID
    let field_keys: Vec<String> = env::var("QUERY_FIELD_KEYS")
        .unwrap_or_else(|_| "FMATERIALID,FNumber,FName".to_string())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let client = kingdee::new(&e.base_url, Some(e.sign_session()))
        .await
        .expect("登录失败");
    let m = Methods::new(Arc::new(client));
    let filter = serde_json::json!([
    FilterItem::new("FNumber", FilterCompare::Equal, "030409000010")
]);
    let rows = m
        .bill_query(
            &form_id,
            BillQueryOptions {
                field_keys,
                // filter_string: serde_json::json!("FNumber='030409000010'"),
                filter_string: filter,
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .expect("bill_query 失败");
    let arr = rows
        .as_array()
        .expect("bill_query 应返回数组，请检查 QUERY_FORM_ID/QUERY_FIELD_KEYS 配置是否有效");
    assert!(!arr.is_empty(), "查询结果为空，请检查 QUERY_FORM_ID/QUERY_FIELD_KEYS 配置");
    println!(
        "{form_id} 共查询到 {} 行, 前 3 行: {:#?}",
        arr.len(),
        &arr[..arr.len().min(3)]
    );
}

/// 客户端池并发执行
#[tokio::test]
#[ignore = "需要真实金蝶服务器,运行: cargo test --test live -- --ignored"]
async fn test_pool_concurrency() {
    let Some(e) = login_env() else { return };

    // 金蝶建议的并发是 3-5 个
    let pool = Arc::new(
        Pool::new_by_size(5, {
            let e = e.clone();
            move |_i| {
                let e = e.clone();
                async move {
                    let session = e.sign_session();
                    Ok(Arc::new(kingdee::new(&e.base_url, Some(session)).await?))
                }
            }
        })
        .await
        .expect("创建客户端池失败"),
    );

    // 20 个并发任务轮流取用 5 个客户端
    let mut tasks = Vec::new();
    for _ in 0..20 {
        let pool = Arc::clone(&pool);
        tasks.push(tokio::spawn(async move {
            // 守卫 drop 时自动归还客户端
            let client = pool.get().await;
            let sid = client
                .core
                .get_kdsvc_session_id()
                .await
                .expect("获取 session id 失败");
            assert!(!sid.is_empty());
            // 短暂占用，模拟业务处理
            tokio::time::sleep(Duration::from_millis(50)).await;
            sid
        }));
    }
    let mut sids = Vec::with_capacity(tasks.len());
    for t in tasks {
        sids.push(t.await.expect("任务 panic"));
    }
    let unique: HashSet<&String> = sids.iter().collect();
    println!(
        "{} 个任务共使用 {} 个不同 session 的客户端",
        sids.len(),
        unique.len()
    );
    assert_eq!(unique.len(), 5, "应恰好使用 5 个不同会话的客户端");

    pool.close();
}