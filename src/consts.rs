//! 金蝶云星空 WebAPI 服务名常量

/// 获取账套列表(获取数据中心列表)
pub const GET_DATA_CENTER_LIST_API: &str =
    "Kingdee.BOS.ServiceFacade.ServicesStub.Account.AccountService.GetDataCenterList.common.kdsvc";
/// 通过 appSecret 登录
pub const LOGIN_BY_APP_SECRET_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.AuthService.LoginByAppSecret.common.kdsvc";
/// 通过签名登录
pub const LOGIN_BY_SIGN_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.AuthService.LoginBySign.common.kdsvc";
/// 通过用户名密码登录
pub const LOGIN_BY_VALIDATE_USER_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.AuthService.ValidateUser.common.kdsvc";
/// 查看
pub const VIEW_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.View.common.kdsvc";
/// 保存
pub const SAVE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.save.common.kdsvc";
/// 批量保存
pub const BATCH_SAVE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.batchSave.common.kdsvc";
/// 弹性域保存
pub const FLEX_SAVE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.FlexSave.common.kdsvc";
/// 暂存
pub const DRAFT_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.draft.common.kdsvc";
/// 删除
pub const DELETE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.delete.common.kdsvc";
/// 提交
pub const SUBMIT_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.Submit.common.kdsvc";
/// 审核
pub const AUDIT_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.Audit.common.kdsvc";
/// 反审核
pub const UN_AUDIT_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.UnAudit.common.kdsvc";
/// 下推
pub const PUSH_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.Push.common.kdsvc";
/// 撤销(撤销服务)
pub const CANCEL_ASSIGN_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.CancelAssign.common.kdsvc";
/// 单据查询
pub const EXECUTE_BILL_QUERY_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.ExecuteBillQuery.common.kdsvc";
/// 单据查询(json)
pub const BILL_QUERY_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.BillQuery.common.kdsvc";
/// 操作
pub const EXECUTE_OPERATION_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.ExecuteOperation.common.kdsvc";
/// 元数据查询(查询单据信息)
pub const QUERY_BUSINESS_INFO_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.QueryBusinessInfo.common.kdsvc";
/// 工作流审批
pub const WORKFLOW_AUDIT_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.WorkflowAudit.common.kdsvc";
/// 切换组织
pub const SWITCH_ORG_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.SwitchOrg.common.kdsvc";
/// 上传附件
pub const ATTACHMENT_UPLOAD_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.AttachmentUpLoad.common.kdsvc";
/// 下载附件
pub const ATTACHMENT_DOWNLOAD_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.AttachmentDownLoad.common.kdsvc";
/// 分配
pub const ALLOCATE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.Allocate.common.kdsvc";
/// 取消分配
pub const CANCEL_ALLOCATE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.CancelAllocate.common.kdsvc";
/// 拆单
pub const DISASSEMBLY_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.Disassembly.common.kdsvc";
/// 分组保存
pub const GROUP_SAVE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.GroupSave.common.kdsvc";
/// 分组信息查询
pub const QUERY_GROUP_INFO_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.QueryGroupInfo.common.kdsvc";
/// 分组删除
pub const GROUP_DELETE_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.GroupDelete.common.kdsvc";
/// 查询报表数据
pub const GET_SYS_REPORT_DATA_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.GetSysReportData.common.kdsvc";
/// 发送消息
pub const SEND_MSG_API: &str =
    "Kingdee.BOS.WebApi.ServicesStub.DynamicFormService.SendMsg.common.kdsvc";
/// 获取即时库存(官方自定义版本)
pub const GET_INVENTORY_DATA_API: &str =
    "Kingdee.K3.SCM.WebApi.ServicesStub.InventoryQueryService.GetInventoryData.common.kdsvc";