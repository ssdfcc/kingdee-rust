//! 数据模型

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 响应状态
///
/// 对应金蝶接口返回的 `Result.ResponseStatus`。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResponseStatus {
    /// 错误码
    #[serde(default)]
    pub error_code: i64,
    /// 是否成功
    #[serde(default)]
    pub is_success: bool,
    /// 错误信息列表
    #[serde(default)]
    pub errors: Vec<ResponseStatusError>,
    /// 成功实体列表
    #[serde(default)]
    pub success_entitys: Vec<ResponseStatusSuccessEntity>,
    /// 成功消息列表
    #[serde(default)]
    pub success_messages: Vec<ResponseStatusSuccessMessage>,

    /// MsgCode 的含义
    /// 0：默认 1：上下文丢失 2：没有权限 3：操作标识为空 4：异常 5：单据标识为空
    /// 6：数据库操作失败 7：许可错误 8：参数错误 9：指定字段/值不存在 10：未找到对应数据
    /// 11：验证失败 12：不可操作 13：网控冲突 14：调用限制 15：禁止管理员登录
    #[serde(default)]
    pub msg_code: i64,
}

/// 响应状态错误信息
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResponseStatusError {
    /// 字段名
    #[serde(default)]
    pub field_name: String,
    /// 错误信息
    #[serde(default)]
    pub message: String,
    /// 数据索引
    #[serde(default)]
    pub d_index: i64,
}

/// 响应状态成功实体信息
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResponseStatusSuccessEntity {
    /// 实体内码
    #[serde(default)]
    pub id: i64,
    /// 实体编码
    #[serde(default)]
    pub number: String,
    /// 数据索引
    #[serde(default)]
    pub d_index: i64,
}

/// 响应状态成功消息
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResponseStatusSuccessMessage {
    /// 字段名
    #[serde(default)]
    pub field_name: String,
    /// 消息
    #[serde(default)]
    pub message: String,
    /// 数据索引
    #[serde(default)]
    pub d_index: i64,
}

/// 查看(View)接口的入参
///
/// 与原库 `client.ViewParams` 对应。字段全部可选，可配合
/// [`crate::utils::struct_with_extra_params`] 展开 `ExtraParams`。
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ViewParams {
    /// 创建者组织内码(非必录)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_org_id: Option<String>,
    /// 单据编码，字符串类型(使用编码时必录)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// 表单内码(使用内码时必录)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// 单据体是否按序号排序，默认 false
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_sort_by_seq: Option<bool>,
    /// 额外参数，用来补充未来新增查询条件(非必录)
    #[serde(rename = "ExtraParams", skip_serializing_if = "hash_map_is_empty")]
    pub extra_params: std::collections::HashMap<String, Value>,
}

fn hash_map_is_empty(m: &std::collections::HashMap<String, Value>) -> bool {
    m.is_empty()
}

// ---------- 单据查询过滤条件(FilterString) ----------

/// 过滤条件的比较符
///
/// 金蝶对比较符有**两套写法**，且版本支持情况不同：
/// - 符号写法（`=`、`LIKE` 等）：8.0 起支持，8.2 同样支持
/// - 数字编码写法（`67`、`76` 等）：仅 8.2 及以上支持
///
/// 因此默认使用符号写法（兼容性更好），若确认服务端为 8.2+ 可使用
/// [`FilterItem::with_compare_code`] 切换为数字编码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterCompare {
    /// 等于
    Equal,
    /// 不等于
    NotEqual,
    /// 大于
    Greater,
    /// 小于
    Less,
    /// 大于等于
    GreaterOrEqual,
    /// 小于等于
    LessOrEqual,
    /// 包含(模糊匹配)
    Like,
    /// 不包含
    NotLike,
}

impl FilterCompare {
    /// 数字编码写法(仅 8.2 及以上支持)
    pub fn code(self) -> &'static str {
        match self {
            Self::Equal => "67",
            Self::NotEqual => "68",
            Self::Greater => "69",
            Self::Less => "70",
            Self::GreaterOrEqual => "71",
            Self::LessOrEqual => "72",
            Self::Like => "76",
            Self::NotLike => "77",
        }
    }

    /// 符号写法(8.0 起支持，8.2 同样支持)
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Equal => "=",
            Self::NotEqual => "<>",
            Self::Greater => ">",
            Self::Less => "<",
            Self::GreaterOrEqual => ">=",
            Self::LessOrEqual => "<=",
            Self::Like => "LIKE",
            Self::NotLike => "NOT LIKE",
        }
    }
}

/// 过滤条件之间的逻辑关系
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FilterLogic {
    /// 并且(AND)，编码 `0`
    #[default]
    And,
    /// 或者(OR)，编码 `1`
    Or,
}

impl FilterLogic {
    /// 金蝶约定的编码
    pub fn code(self) -> &'static str {
        match self {
            Self::And => "0",
            Self::Or => "1",
        }
    }
}

/// FilterString 的单条过滤条件
///
/// 对应金蝶数组格式：
/// `{"Left":"(","FieldName":"FNumber","Compare":"67","Value":"A","Right":")","Logic":"0"}`
///
/// 多个条件按顺序拼接；`left`/`right` 用于构造括号优先级，例如
/// `(A 或 B) 且 C` 对应：A(left="(", logic=Or)、B(right=")", logic=And)、C。
///
/// 也可以直接用符串写法，见 [`crate::methods::BillQueryOptions::filter_string`]。
#[derive(Debug, Clone)]
pub struct FilterItem {
    /// 左括号，不需要时留空
    pub left: String,
    /// 字段名，必须是表单上的合法字段标识
    pub field_name: String,
    /// 比较符
    pub compare: FilterCompare,
    /// 比较值，可以是字符串或数字
    pub value: Value,
    /// 右括号，不需要时留空
    pub right: String,
    /// 与**下一条**条件的逻辑关系；最后一条会被忽略
    pub logic: FilterLogic,
    /// true 时 Compare 用数字编码(8.2+)，false 时用符号(8.0 起支持)
    use_compare_code: bool,
}

impl FilterItem {
    /// 创建一条过滤条件，默认使用符号写法（兼容 8.0 与 8.2）
    pub fn new(field_name: impl Into<String>, compare: FilterCompare, value: impl Into<Value>) -> Self {
        Self {
            left: String::new(),
            field_name: field_name.into(),
            compare,
            value: value.into(),
            right: String::new(),
            logic: FilterLogic::And,
            use_compare_code: false,
        }
    }

    /// 切换为数字编码写法(需服务端 8.2 及以上)
    pub fn with_compare_code(mut self) -> Self {
        self.use_compare_code = true;
        self
    }

    /// 设置左括号，如 `"("`
    pub fn with_left(mut self, left: impl Into<String>) -> Self {
        self.left = left.into();
        self
    }

    /// 设置右括号，如 `")"`
    pub fn with_right(mut self, right: impl Into<String>) -> Self {
        self.right = right.into();
        self
    }

    /// 设置与下一条条件的逻辑关系
    pub fn with_logic(mut self, logic: FilterLogic) -> Self {
        self.logic = logic;
        self
    }

    /// 实际写入 `Compare` 字段的值
    fn compare_repr(&self) -> &'static str {
        if self.use_compare_code {
            self.compare.code()
        } else {
            self.compare.symbol()
        }
    }
}

impl Serialize for FilterItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        // 字段全部输出，与金蝶示例保持一致(不省略空串)
        let mut map = serializer.serialize_map(Some(6))?;
        map.serialize_entry("Left", &self.left)?;
        map.serialize_entry("FieldName", &self.field_name)?;
        map.serialize_entry("Compare", &self.compare_repr())?;
        map.serialize_entry("Value", &self.value)?;
        map.serialize_entry("Right", &self.right)?;
        map.serialize_entry("Logic", &self.logic.code())?;
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_filter_item_symbol_compare() {
        let item = FilterItem::new("FNumber", FilterCompare::Equal, "A");
        assert_eq!(
            serde_json::to_value(&item).unwrap(),
            json!({
                "Left": "", "FieldName": "FNumber", "Compare": "=",
                "Value": "A", "Right": "", "Logic": "0"
            })
        );
    }

    #[test]
    fn test_filter_item_compare_code() {
        let item = FilterItem::new("FName", FilterCompare::Like, "%DN400%").with_compare_code();
        assert_eq!(serde_json::to_value(&item).unwrap()["Compare"], json!("76"));
    }

    /// `(编码=A 或 名称=B) 且 仓库=C`
    #[test]
    fn test_filter_items_with_parentheses() {
        let items = vec![
            FilterItem::new("FNumber", FilterCompare::Equal, "A")
                .with_left("(")
                .with_logic(FilterLogic::Or),
            FilterItem::new("FName", FilterCompare::Equal, "B")
                .with_right(")")
                .with_logic(FilterLogic::And),
            FilterItem::new("FStockName", FilterCompare::Equal, "C"),
        ];
        let v = serde_json::to_value(&items).unwrap();
        assert_eq!(v[0]["Left"], json!("("));
        assert_eq!(v[0]["Logic"], json!("1")); // Or
        assert_eq!(v[1]["Right"], json!(")"));
        assert_eq!(v[1]["Logic"], json!("0")); // And
        assert_eq!(v[2]["FieldName"], json!("FStockName"));
    }

    #[test]
    fn test_filter_compare_symbols() {
        assert_eq!(FilterCompare::NotEqual.symbol(), "<>");
        assert_eq!(FilterCompare::GreaterOrEqual.symbol(), ">=");
        assert_eq!(FilterCompare::NotLike.symbol(), "NOT LIKE");
    }
}