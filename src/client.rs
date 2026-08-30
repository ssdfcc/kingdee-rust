//! 客户端：金蝶云星空业务方法封装
//!
//! 一般通过 [`crate::new`] 创建，不要直接构造。

use serde::Serialize;
use serde_json::json;

use crate::consts as api;
use crate::core::CoreRef;
use crate::error::Result;

/// 客户端
#[derive(Debug, Clone)]
pub struct Client {
    /// 核心，暴露出来以方便直接按服务名调用
    pub core: CoreRef,
}

impl Client {
    /// 创建客户端（注意：ctox 通过 [`crate::new`] 创建，此处供自定义场景使用）
    pub fn new(core: CoreRef) -> Self {
        Self { core }
    }

    /// 关闭：停止 session 定时刷新任务
    pub fn close(&self) {
        self.core.close();
    }

    // ---------- 公共辅助 ----------

    /// 构造 `{"formId": form_id, "data": data}` 并调用
    async fn call_with_form(
        &self,
        service_name: &str,
        form_id: &str,
        data: impl Serialize,
    ) -> Result<Vec<u8>> {
        let data = serde_json::to_value(data)?;
        self.core.call(service_name, json!({"formId": form_id, "data": data})).await
    }

    /// 构造 `{"data": data}` 并调用
    async fn call_with_data(&self, service_name: &str, data: impl Serialize) -> Result<Vec<u8>> {
        let data = serde_json::to_value(data)?;
        self.core.call(service_name, json!({"data": data})).await
    }

    // ---------- 基础方法 ----------

    /// 获取账套列表(获取数据中心列表)
    pub async fn get_data_center_list(&self) -> Result<Vec<u8>> {
        self.core.call(api::GET_DATA_CENTER_LIST_API, json!({})).await
    }

    /// 查看
    pub async fn view(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::VIEW_API, form_id, data).await
    }

    /// 保存
    pub async fn save(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::SAVE_API, form_id, data).await
    }

    /// 批量保存
    pub async fn batch_save(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::BATCH_SAVE_API, form_id, data).await
    }

    /// 弹性域保存
    pub async fn flex_save(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::FLEX_SAVE_API, form_id, data).await
    }

    /// 暂存
    pub async fn draft(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::DRAFT_API, form_id, data).await
    }

    /// 删除
    pub async fn delete(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::DELETE_API, form_id, data).await
    }

    /// 提交
    pub async fn submit(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::SUBMIT_API, form_id, data).await
    }

    /// 审核
    pub async fn audit(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::AUDIT_API, form_id, data).await
    }

    /// 反审核
    pub async fn un_audit(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::UN_AUDIT_API, form_id, data).await
    }

    /// 下推
    pub async fn push(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::PUSH_API, form_id, data).await
    }

    /// 撤销(撤销服务)
    pub async fn cancel_assign(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::CANCEL_ASSIGN_API, form_id, data).await
    }

    /// 单据查询
    pub async fn execute_bill_query(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::EXECUTE_BILL_QUERY_API, data).await
    }

    /// 单据查询(json)
    pub async fn bill_query(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::BILL_QUERY_API, data).await
    }

    /// 操作
    ///
    /// `operate_number` 常用取值：
    /// - `Cancel` 作废
    /// - `UnCancel` 反作废
    /// - `BillClose` 整单关闭
    /// - `BillUnClose` 整单反关闭
    /// - `ReqToRefundBill` 申请单退款
    /// - `StatusConvert` 开票结束
    /// - `PayableClose` 应付关闭
    /// - `PayableUnClose` 应付反关闭
    /// - `BackServiceUnAudit` 后台反审核
    /// - `Freeze` 业务冻结
    /// - `UnFreeze` 反业务冻结
    /// - `Terminate` 业务终止
    /// - `UnTerminate` 反业务终止
    /// - `Confirm` 确认
    /// - `UnComfirm` 反确认
    /// - `StatusEnable` 状态启用
    /// - `StatusDisable` 状态停用
    /// - `Forbid` 禁用
    /// - `Enable` 反禁用
    pub async fn execute_operation(
        &self,
        form_id: &str,
        operate_number: &str,
        data: impl Serialize,
    ) -> Result<Vec<u8>> {
        let data = serde_json::to_value(data)?;
        self.core
            .call(
                api::EXECUTE_OPERATION_API,
                json!({"formId": form_id, "opNumber": operate_number, "data": data}),
            )
            .await
    }

    /// 元数据查询(查询单据信息)
    ///
    /// `data` 示例：`json!({"FormId": "PUR_PurchaseOrder"})`
    pub async fn query_business_info(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::QUERY_BUSINESS_INFO_API, data).await
    }

    /// 工作流审批
    pub async fn workflow_audit(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::WORKFLOW_AUDIT_API, data).await
    }

    /// 切换组织
    pub async fn switch_org(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::SWITCH_ORG_API, data).await
    }

    /// 上传附件
    pub async fn attachment_up_load(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::ATTACHMENT_UPLOAD_API, data).await
    }

    /// 下载附件
    pub async fn attachment_down_load(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::ATTACHMENT_DOWNLOAD_API, data).await
    }

    /// 分配
    pub async fn allocate(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::ALLOCATE_API, form_id, data).await
    }

    /// 取消分配
    pub async fn cancel_allocate(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::CANCEL_ALLOCATE_API, form_id, data).await
    }

    /// 拆单
    pub async fn disassembly(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::DISASSEMBLY_API, form_id, data).await
    }

    /// 分组保存
    pub async fn group_save(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::GROUP_SAVE_API, form_id, data).await
    }

    /// 分组信息查询
    pub async fn query_group_info(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::QUERY_GROUP_INFO_API, form_id, data).await
    }

    /// 分组删除
    pub async fn group_delete(&self, form_id: &str, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_form(api::GROUP_DELETE_API, form_id, data).await
    }

    /// 查询报表数据
    pub async fn get_sys_report_data(
        &self,
        form_id: &str,
        data: impl Serialize,
    ) -> Result<Vec<u8>> {
        self.call_with_form(api::GET_SYS_REPORT_DATA_API, form_id, data).await
    }

    /// 发送消息
    pub async fn send_msg(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::SEND_MSG_API, data).await
    }

    /// 获取即时库存(官方自定义版本)
    ///
    /// 支持版本：补丁号 PT-146848(即 2020 年 8 月 13 号之后的补丁)。
    /// 位置在 API 文档的 供应量 -> 库存管理 -> 自定义API -> 即时库存。
    pub async fn get_inventory_data(&self, data: impl Serialize) -> Result<Vec<u8>> {
        self.call_with_data(api::GET_INVENTORY_DATA_API, data).await
    }

    // 直接根据服务名调用：
    // 如果内置方法无法满足需求，可以直接通过服务名请求结果，例如：
    //
    // ```no_run
    // # async fn demo(client: kingdee::Client) {
    // client.core.call(
    //     "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.CancelAllocate.common.kdsvc",
    //     serde_json::json!({"data": {}}),
    // ).await.unwrap();
    // # }
    // ```
}