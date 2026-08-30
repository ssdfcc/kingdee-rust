//! 工具函数

use serde::Serialize;
use serde_json::{Map, Value};

use crate::error::Result;

/// 泛型翻页查询迭代器
///
/// 反复调用 `f(start_row, page)` 直到某一次返回的行数不足 `limit` 为止。
pub async fn iterate_query<T, F, Fut>(limit: usize, f: F) -> Result<Vec<T>>
where
    F: Fn(usize, usize) -> Fut,
    Fut: std::future::Future<Output = Result<Vec<T>>>,
{
    let mut all: Vec<T> = Vec::new();
    let mut page = 0usize;
    loop {
        page += 1;
        let start_row = (page - 1) * limit;
        let list = f(start_row, page).await?;
        let len = list.len();
        all.extend(list);
        if len < limit {
            break; // 最后一批
        }
    }
    Ok(all)
}

/// 将结构体的 `ExtraParams` 字段展开到根级
///
/// 用于处理入参的结构体模型：序列化后若存在 `ExtraParams` 键，
/// 则将其内容平铺合并到根级同名键(与根级键冲突时后者覆盖)，并删除 `ExtraParams`。
pub fn struct_with_extra_params(input: impl Serialize) -> Result<Map<String, Value>> {
    let value = serde_json::to_value(input)?;
    let mut map = match value {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    if let Some(Value::Object(extra)) = map.remove("ExtraParams") {
        for (k, v) in extra {
            map.insert(k, v);
        }
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;

    #[derive(Serialize)]
    struct DemoParams {
        number: String,
        #[serde(rename = "ExtraParams")]
        extra: Map<String, Value>,
    }

    #[test]
    fn test_struct_with_extra_params() {
        let mut extra = Map::new();
        extra.insert("NewField".to_string(), Value::from(1));
        let params = DemoParams {
            number: "ABC001".to_string(),
            extra,
        };
        let map = struct_with_extra_params(params).unwrap();
        assert_eq!(map.get("number").unwrap(), &Value::from("ABC001"));
        assert_eq!(map.get("NewField").unwrap(), &Value::from(1));
        assert!(!map.contains_key("ExtraParams"));
    }

    #[tokio::test]
    async fn test_iterate_query() {
        // limit=10，第三轮只返回 3 条，应停止
        let round = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let result = {
            let round = std::sync::Arc::clone(&round);
            iterate_query(10, move |_start_row, _page| {
                let round = std::sync::Arc::clone(&round);
                async move {
                    let r = round.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                    let n = if r <= 2 { 10 } else { 3 };
                    Ok(vec![r; n])
                }
            })
            .await
            .unwrap()
        };
        assert_eq!(result.len(), 23);
        assert_eq!(round.load(std::sync::atomic::Ordering::SeqCst), 3);
    }
}