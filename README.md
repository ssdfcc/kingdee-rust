# Kingdee Rust SDK

金蝶云星空企业版 Rust SDK，通过 webapi 实现，兼容金蝶云星空企业版 8.x。

## 项目亮点 / Features

+ 内置 30+ 操作方法
+ 可直接根据服务名请求
+ 支持三种登录方式
+ 支持定时刷新 session
+ 支持被动刷新 session
+ 可后置登录接口
+ 可使用池并发执行

## 使用 / Usage

```toml
[dependencies]
kingdee = "0.1"
tokio = { version = "1", features = ["full"] } # 或运行所需的最小特性集
```

```rust
use std::sync::Arc;
use kingdee::adapters::LoginBySign;
use kingdee::session::Session;

#[tokio::main]
async fn main() -> kingdee::error::Result<()> {
    // 1. 创建登录适配器(推荐 sign 登录，更安全)
    let login = Arc::new(LoginBySign::new(
        "ACCOUNT_ID",
        "USER_NAME",
        "APP_ID",
        "APP_SECRET",
        "LANGUAGE_ID",
    ));
    let session: Arc<dyn Session> = login;

    // 2. 创建客户端(自动登录并启动 session 定时刷新)
    let client = kingdee::new("http://127.0.0.1:9010/K3Cloud/", Some(session)).await?;

    // 3. 调用接口
    let raw = client
        .view("STK_InStock", serde_json::json!({"Number": "CGRK00019"}))
        .await?;
    println!("{}", String::from_utf8_lossy(&raw));
    Ok(())
}
```

### 内置方法

> 基本覆盖了常用方法，如有缺失或新需求可提 PR。
> 也可以看下面的「直接根据服务名称调用」。

#### 默认基础方法（`Client`）

```rust
// 获取账套列表(获取数据中心列表)
client.get_data_center_list().await?;
// 查看
client.view(form_id, data).await?;
// 保存
client.save(form_id, data).await?;
// 批量保存
client.batch_save(form_id, data).await?;
// 弹性域保存
client.flex_save(form_id, data).await?;
// 暂存
client.draft(form_id, data).await?;
// 删除
client.delete(form_id, data).await?;
// 提交
client.submit(form_id, data).await?;
// 审核
client.audit(form_id, data).await?;
// 反审核
client.un_audit(form_id, data).await?;
// 下推
client.push(form_id, data).await?;
// 撤销
client.cancel_assign(form_id, data).await?;
// 单据查询
client.execute_bill_query(data).await?;
// 单据查询(json)
client.bill_query(data).await?;
// 操作
client.execute_operation(form_id, operate_number, data).await?;
// 元数据查询(查询单据信息)
client.query_business_info(data).await?;
// 工作流审批
client.workflow_audit(data).await?;
// 切换组织
client.switch_org(data).await?;
// 上传附件
client.attachment_up_load(data).await?;
// 下载附件
client.attachment_down_load(data).await?;
// 分配
client.allocate(form_id, data).await?;
// 取消分配
client.cancel_allocate(form_id, data).await?;
// 拆单
client.disassembly(form_id, data).await?;
// 分组保存
client.group_save(form_id, data).await?;
// 分组信息查询
client.query_group_info(form_id, data).await?;
// 分组删除
client.group_delete(form_id, data).await?;
// 查询报表数据
client.get_sys_report_data(form_id, data).await?;
// 发送消息
client.send_msg(data).await?;
// 获取即时库存(官方自定义版本，需补丁号 PT-146848 及之后)
client.get_inventory_data(data).await?;
```

所有 `data` 参数接受任意 `Serialize` 类型（`serde_json::json!` 宏、结构体均可），
也可使用内置的 [`ViewParams`](src/model.rs) 等模型。

#### 上层封装方法（`Methods`）

```rust
use serde_json::{json, Value};
use kingdee::methods::{BillQueryOptions, Methods};
use kingdee::model::{FilterCompare, FilterItem, FilterLogic};

let m = Methods::new(Arc::new(client));

// 通用单据列表查询(内部实现翻页逻辑)
// 注意: 基础资料(如 BD_MATERIAL)主键是 FMATERIALID,单据(如 STK_InStock)主键才是 FID
let rows = m.bill_query("BD_MATERIAL", BillQueryOptions {
    field_keys: vec!["FMATERIALID".into(), "FNumber".into(), "FName".into()],
    filter_string: Value::Null, // 不过滤;留空时该字段会被省略,不要传 null 字符串
    limit: 1000, // 每轮最大行数，最大 10000
    ..Default::default()
}).await?;

// 使用过滤条件(数组格式, (编码=A 或 名称含 DN400) 且 未禁用)
let filter = json!([
    FilterItem::new("FNumber", FilterCompare::Equal, "A")
        .with_left("(")
        .with_logic(FilterLogic::Or),
    FilterItem::new("FName", FilterCompare::Like, "%DN400%").with_right(")"),
    FilterItem::new("FForbidStatus", FilterCompare::Equal, "A"),
]);
let rows = m.bill_query("BD_MATERIAL", BillQueryOptions {
    field_keys: vec!["FMATERIALID".into(), "FNumber".into(), "FName".into()],
    filter_string: filter,
    ..Default::default()
}).await?;

// 也可直接用字符串(SQL 表达式),8.0 起支持
let rows = m.bill_query("BD_MATERIAL", BillQueryOptions {
    field_keys: vec!["FNumber".into()],
    filter_string: json!("FNumber = 'A' AND FName LIKE '%DN400%'"),
    ..Default::default()
}).await?;

// 泛型版本：自定义返回列表的元素类型
let rows: Vec<Value> = m.bill_query_typed("BD_MATERIAL", opt).await?;

// 分组信息查询
m.query_group_info("BD_MATERIAL", QueryGroupInfoOptions {
    group_field_key: "FCategoryID".into(),
    ..Default::default()
}).await?;

// 根据附件 ID 下载附件(内部实现了分片轮询逻辑)
let info = m.attachment_download(file_id).await?;
// info.name / info.size / info.bytes
```

### 直接根据服务名称调用

如果内置方法无法满足需求，可以直接通过服务名请求：

```rust
client.core.call(
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.CancelAllocate.common.kdsvc",
    serde_json::json!({"data": {}}),
).await?;

// 也可以直接传递 JSON 字节
client.core.call_buf("...kdsvc", buf).await?;
```

### 支持三种登录方式

官方推荐 sign 登录方式，更安全。

```rust
// 1. 通过 sign 登录
Arc::new(LoginBySign::new(account_id, username, app_id, app_secret, language_id));

// 2. 通过 appSecret 登录
Arc::new(LoginByAppSecret::new(account_id, username, app_id, app_secret, language_id));

// 3. 通过账号密码登录
Arc::new(LoginByValidateUser::new(account_id, username, password, language_id));
```

### 支持定时刷新 session

> 可设置每隔多久刷新一次 session，防止过期。默认 15 分钟（因为金蝶服务端默认
> 20 分钟过期），可以在配置设置。根据金蝶内部规则，如果 20 分钟内请求不闲置的
> 话，session 是会自动续期的。但以防万一，启用定时刷新更保险一些。

```rust
// 每 30 分钟刷新一次 session
client.core.set_refresh_interval(Duration::from_secs(30 * 60));
```

### 支持被动刷新 session

> 如果访问接口发现已经过期，则刷新 session 再次请求。默认重试 1 次，可配置。

```rust
// 过期时重试 3 次
client.core.set_session_expired_retry_count(3);
```

### 可后置登录接口

> 如果初始需要通过免登录的 `get_data_center_list()` 获取账套列表，
> 可以先不设置登录接口，拿到账套信息后再设置。

```rust
// 1. 不设置登录接口创建客户端
let client = kingdee::new("http://127.0.0.1:9010/K3Cloud/", None).await?;

// 2. 先获取账套信息
let account_info = client.get_data_center_list().await?;

// 3. 再用完善的信息设置登录接口
let login: Arc<dyn Session> = Arc::new(LoginByValidateUser::new(
    "ACCOUNT_ID", "USER_NAME", "USER_PASSWORD", "LANGUAGE_ID",
));
client.core.set_session(login);

// 4. 进行其他操作
client.view("STK_InStock", serde_json::json!({"Number": "CGRK00019"})).await?;
```

### 使用池并发执行

> 因为金蝶云星空的请求默认是同步模式，一个 session 多次访问是同步请求，
> 所以要实现并发执行，就要创建多个携带不同 session 的 client 去请求。
> 金蝶建议的并发是 3-5 个。

```rust
let base_url = "http://127.0.0.1:9010/K3Cloud/";
let mut clients = Vec::new();
for _ in 0..5 {
    let session: Arc<dyn Session> = Arc::new(LoginBySign::new(
        "ACCOUNT_ID", "USER_NAME", "APP_ID", "APP_SECRET", "LANGUAGE_ID",
    ));
    let client = kingdee::new(base_url, Some(session)).await?;
    clients.push(Arc::new(client));
}
let pool = Pool::new(clients);

// 或者通过工厂批量创建
let pool = Pool::new_by_size(5, |i| async move {
    let session: Arc<dyn Session> = Arc::new(LoginBySign::new(
        "ACCOUNT_ID", "USER_NAME", "APP_ID", "APP_SECRET", "LANGUAGE_ID",
    ));
    kingdee::new(base_url, Some(session)).await
}).await?;

// 并发获取客户端：只有存在空闲 client 时才会被取到，否则挂起等待
// 池守卫 drop 时自动归还，不会出现忘记归还导致资源耗尽的问题
let mut tasks = Vec::new();
for _ in 0..100 {
    let pool = &pool;
    tasks.push(tokio::spawn(async move {
        let client = pool.get().await; // 用完自动归还
        let _ = client.view("STK_InStock", serde_json::json!({"Number": "CGRK00019"})).await;
    }));
}
for t in tasks { t.await.unwrap(); }
```

## 依赖 / Dependencies

+ [reqwest](https://github.com/seanmonstar/reqwest)（rustls，无需 OpenSSL）
+ [tokio](https://github.com/tokio-rs/tokio)
+ [serde / serde_json](https://github.com/serde-rs/serde)