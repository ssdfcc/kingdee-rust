//! 上层封装方法
//!
//! 在 Client 基础方法之上提供翻页、轮询等更便捷的封装。

use std::sync::Arc;

use base64::Engine;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::utils::iterate_query;

/// 上层封装
#[derive(Debug, Clone)]
pub struct Methods {
    /// 底层客户端
    pub client: Arc<Client>,
}

impl Methods {
    /// 基于客户端创建上层封装
    pub fn new(client: Arc<Client>) -> Self {
        Self { client }
    }

    /// 判断是否已登录（根据是否拿到了 kdsvc session id）
    pub async fn is_login(&self) -> bool {
        self.client
            .core
            .get_kdsvc_session_id()
            .await
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    }

    // ---------- 单据查询 ----------

    /// 通用单据列表查询，内部封装了翻页逻辑
    pub async fn bill_query(
        &self,
        form_id: &str,
        opt: BillQueryOptions,
    ) -> Result<Value> {
        if form_id.is_empty() {
            return Err(Error::Msg("formId 未定义".to_string()));
        }
        let limit = if opt.limit == 0 { 10_000 } else { opt.limit };
        let form_id = form_id.to_string();

        let list = iterate_query(limit, {
            let me = self.clone();
            move |start_row, page| {
                let me = me.clone();
                let opt = opt.clone();
                let form_id = form_id.clone();
                async move {
                    if let Some(hook) = &opt.query_before_hook {
                        hook(&opt, start_row, page, &[]);
                    }
                    let b = me
                        .client
                        .bill_query(build_bill_query_params(
                            &form_id,
                            &opt.field_keys,
                            &opt.filter_string,
                            limit,
                            start_row,
                        ))
                        .await?;
                    let current = parse_bill_query_rows(&b)?;
                    if let Some(hook) = &opt.query_after_hook {
                        hook(&opt, start_row, page, &current);
                    }
                    Ok(current)
                }
            }
        })
        .await?;

        Ok(Value::Array(list))
    }

    /// 通用单据列表查询（可自定义返回列表的元素类型）
    pub async fn bill_query_typed<T: DeserializeOwned>(
        &self,
        form_id: &str,
        opt: BillQueryOptions,
    ) -> Result<Vec<T>> {
        let b = self.bill_query(form_id, opt).await?;
        serde_json::from_value(b).map_err(Into::into)
    }

    // ---------- 分组信息查询 ----------

    /// 通用分组信息查询
    pub async fn query_group_info(
        &self,
        form_id: &str,
        opt: QueryGroupInfoOptions,
    ) -> Result<Value> {
        let mut params = serde_json::Map::new();
        params.insert("FormId".to_string(), json!(form_id));
        if !opt.group_field_key.is_empty() {
            params.insert("GroupFieldKey".to_string(), json!(opt.group_field_key));
        }
        if !opt.group_pk_ids.is_empty() {
            params.insert("GroupPkIds".to_string(), json!(opt.group_pk_ids.join(",")));
        }
        if !opt.ids.is_empty() {
            params.insert("Ids".to_string(), json!(opt.ids.join(",")));
        }
        let b = self.client.query_group_info(form_id, Value::Object(params)).await?;
        let v: Value = serde_json::from_slice(&b)?;
        let is_success = v
            .pointer("/Result/ResponseStatus/IsSuccess")
            .and_then(|x| x.as_bool())
            .unwrap_or(false);
        if !is_success {
            return Err(Error::Msg(response_status_error(&v)));
        }
        let data = v
            .pointer("/Result/NeedReturnData")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        if data.is_empty() {
            return Err(Error::Msg("获取到的数据为空".to_string()));
        }
        let parsed: Value = serde_json::from_str(data)?;
        Ok(parsed)
    }

    /// 通用分组信息查询（可自定义返回列表的元素类型）
    pub async fn query_group_info_typed<T: DeserializeOwned>(
        &self,
        form_id: &str,
        opt: QueryGroupInfoOptions,
    ) -> Result<Vec<T>> {
        let v = self.query_group_info(form_id, opt).await?;
        serde_json::from_value(v).map_err(Into::into)
    }

    // ---------- 附件下载 ----------

    /// 下载附件
    ///
    /// 不同于 Client 的原始方法，此方法封装了分片轮询的下载逻辑，可直接得到完整文件。
    pub async fn attachment_download(&self, file_id: &str) -> Result<AttachmentInfo> {
        let mut buf: Vec<u8> = Vec::new();
        let mut start_index: i64 = 0;
        loop {
            let b = self
                .client
                .attachment_down_load(json!({"FileId": file_id, "StartIndex": start_index}))
                .await?;
            let v: Value = serde_json::from_slice(&b)?;
            let is_success = v
                .pointer("/Result/ResponseStatus/IsSuccess")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
            if !is_success {
                return Err(Error::Msg(response_status_error(&v)));
            }
            let is_last = v
                .pointer("/Result/IsLast")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
            let file_part = v.pointer("/Result/FilePart").and_then(|x| x.as_str()).unwrap_or("");
            let file_size = v
                .pointer("/Result/FileSize")
                .and_then(|x| x.as_i64())
                .unwrap_or(0);
            let file_name = v
                .pointer("/Result/FileName")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let decoded = base64::engine::general_purpose::STANDARD.decode(file_part)?;
            buf.extend_from_slice(&decoded);
            if is_last {
                return Ok(AttachmentInfo {
                    size: file_size,
                    name: file_name,
                    bytes: buf,
                });
            }
            start_index = v
                .pointer("/Result/StartIndex")
                .and_then(|x| x.as_i64())
                .unwrap_or(0);
        }
    }
}

/// 截断过长的文本，避免错误信息无限膨胀
fn truncate_for_error(s: &str) -> String {
    const MAX_CHARS: usize = 512;
    if s.chars().count() <= MAX_CHARS {
        s.to_string()
    } else {
        let head: String = s.chars().take(MAX_CHARS).collect();
        format!("{head}...(已截断)")
    }
}

/// 从包装式响应(`{"Result": {"ResponseStatus": ..., "Result": ...}}`)中提取错误信息
///
/// 金蝶的 `ResponseStatus.Errors` 在不同接口中形态不一致：多数接口是对象数组
/// （每项含 `Message` 字段），少数接口是字符串。此处做兼容；都取不到时回退为整个响应体。
fn response_status_error(v: &Value) -> String {
    let Some(status) = v.pointer("/Result/ResponseStatus") else {
        return truncate_for_error(&v.to_string());
    };
    let mut parts: Vec<String> = Vec::new();
    match status.get("Errors") {
        Some(Value::Array(arr)) => {
            for item in arr {
                if let Some(msg) = item.get("Message").and_then(|m| m.as_str())
                    && !msg.is_empty()
                {
                    parts.push(msg.to_string());
                }
            }
        }
        Some(Value::String(s)) => {
            if !s.is_empty() {
                parts.push(s.clone());
            }
        }
        _ => {}
    }
    if let Some(msg) = status.get("Message").and_then(|m| m.as_str())
        && !msg.is_empty()
    {
        parts.push(msg.to_string());
    }
    if parts.is_empty() {
        truncate_for_error(&v.to_string())
    } else {
        parts.join("; ")
    }
}

/// 解析单据查询响应，归一化为行数组
///
/// 金蝶各版本/各服务返回的形态不一致，此处兼容三种：
/// - 裸数组：`[["FID", ...], ...]`（如 `ExecuteBillQuery`）
/// - 标准包装：`{"Result": {"ResponseStatus": {...}, "Result": [...]}}`（如 `BillQuery`）
/// - 仅 Result 包裹：`{"Result": [...]}`
fn parse_bill_query_rows(body: &[u8]) -> Result<Vec<Value>> {
    let v: Value = serde_json::from_slice(body)?;
    // 形态一：裸数组
    if let Value::Array(arr) = v {
        return Ok(arr);
    }
    if v.is_object() {
        // 形态二：标准包装，含 ResponseStatus
        if v.pointer("/Result/ResponseStatus").is_some() {
            let is_success = v
                .pointer("/Result/ResponseStatus/IsSuccess")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
            if !is_success {
                return Err(Error::Msg(response_status_error(&v)));
            }
            return match v.pointer("/Result/Result") {
                Some(Value::Array(arr)) => Ok(arr.clone()),
                // 查询成功但无数据
                Some(Value::Null) | None => Ok(Vec::new()),
                Some(other) => Err(Error::Msg(format!(
                    "单据查询返回的数据格式异常: {}",
                    truncate_for_error(&other.to_string())
                ))),
            };
        }
        // 形态三：仅 Result 包裹，无 ResponseStatus
        if let Some(Value::Array(arr)) = v.get("Result") {
            return Ok(arr.clone());
        }
    }
    Err(Error::Msg(format!(
        "单据查询响应格式无法识别，期望数组或含 Result 的对象，实际: {}",
        truncate_for_error(&v.to_string())
    )))
}

/// 构造单据查询请求体
///
/// 关键点：`FilterString` 为 null 或空时必须**省略该字段**。
/// 若显式传 `"FilterString": null`，金蝶服务端会报
/// "参数FilterString，第1行格式错误!"，导致不做任何过滤也会失败。
fn build_bill_query_params(
    form_id: &str,
    field_keys: &[String],
    filter_string: &Value,
    limit: usize,
    start_row: usize,
) -> Value {
    let mut params = serde_json::Map::new();
    params.insert("FormId".to_string(), Value::String(form_id.to_string()));
    params.insert(
        "FieldKeys".to_string(),
        Value::String(field_keys.join(",")),
    );
    let skip_filter = match filter_string {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        Value::Array(arr) => arr.is_empty(),
        _ => false,
    };
    if !skip_filter {
        params.insert("FilterString".to_string(), filter_string.clone());
    }
    params.insert("Limit".to_string(), json!(limit));
    params.insert("StartRow".to_string(), json!(start_row));
    Value::Object(params)
}

/// 单据查询配置
pub struct BillQueryOptions {
    /// 需查询的字段 key 集合
    pub field_keys: Vec<String>,
    /// 过滤条件
    ///
    /// 支持两种格式：
    /// - 字符串(SQL 表达式)，如 `FNumber = 'A' AND FName LIKE '%DN400%'`，8.0 起支持
    /// - 数组(条件对象)，见 [`crate::model::FilterItem`]，例如：
    ///
    /// ```rust
    /// use kingdee::model::{FilterCompare, FilterItem, FilterLogic};
    /// # use serde_json::json;
    /// let filter = json!([
    ///     FilterItem::new("FNumber", FilterCompare::Equal, "A").with_logic(FilterLogic::Or),
    ///     FilterItem::new("FName", FilterCompare::Like, "%DN400%"),
    /// ]);
    /// ```
    ///
    /// 注意：数组格式中的 `Compare` 数字编码(如 `67`)仅 8.2 及以上支持，
    /// [`FilterItem`] 默认使用符号写法以兼容 8.0。
    ///
    /// 为 `Null` / 空串 / 空数组时，该字段会被**省略**不发送——
    /// 若显式传 null，服务端会报 "参数FilterString，第1行格式错误!"。
    pub filter_string: Value,
    /// 每轮查询的最大行数，最大 10000
    pub limit: usize,
    /// 查询前置钩子
    pub query_before_hook: Option<BillQueryHook>,
    /// 查询后置钩子
    pub query_after_hook: Option<BillQueryHook>,
}

impl std::fmt::Debug for BillQueryOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BillQueryOptions")
            .field("field_keys", &self.field_keys)
            .field("filter_string", &self.filter_string)
            .field("limit", &self.limit)
            .field("has_query_before_hook", &self.query_before_hook.is_some())
            .field("has_query_after_hook", &self.query_after_hook.is_some())
            .finish()
    }
}

impl Clone for BillQueryOptions {
    fn clone(&self) -> Self {
        Self {
            field_keys: self.field_keys.clone(),
            filter_string: self.filter_string.clone(),
            limit: self.limit,
            query_before_hook: self.query_before_hook.clone(),
            query_after_hook: self.query_after_hook.clone(),
        }
    }
}

impl Default for BillQueryOptions {
    fn default() -> Self {
        Self {
            field_keys: Vec::new(),
            filter_string: Value::Null,
            limit: 0,
            query_before_hook: None,
            query_after_hook: None,
        }
    }
}

/// 单据查询钩子
pub type BillQueryHook =
    Arc<dyn Fn(&BillQueryOptions, usize, usize, &[Value]) + Send + Sync>;

/// 分组信息查询配置
#[derive(Debug, Clone, Default)]
pub struct QueryGroupInfoOptions {
    /// 分组字段 Key，字符串类型(必录)（不填时取默认，无默认，取第一个分组）
    pub group_field_key: String,
    /// 分组内码（使用分组内码时必录，分组内码和单据内码同时录时，分组内码优先）
    pub group_pk_ids: Vec<String>,
    /// 单据内码集合
    pub ids: Vec<String>,
}

/// 附件信息
#[derive(Debug, Clone)]
pub struct AttachmentInfo {
    /// 文件大小
    pub size: i64,
    /// 文件名
    pub name: String,
    /// 文件内容
    pub bytes: Vec<u8>,
}