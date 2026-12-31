use crate::dto::error::ServiceError; // 引入模块 crate::dto::error::ServiceError
use rwms_application::jwt_utils::Claims; // 引入模块 rwms_application::jwt_utils::Claims
// ============================================
// 出库单处理器模块
// 对应 Java 的 OutOrderController
// ============================================

use axum::{extract::{State, Query, Extension, Path}, Json}; // State=应用状态, Query=URL查询参数, Extension=中间件注入的Claims, Path=路径参数, Json=请求体/响应
use crate::{ // 引入模块 crate::
    dto::common::{ApiResponse, PageQuery}, // 字段/参数 dto
    dto::input::order_input::AuditOrderRequest, // 字段/参数 dto
    dto::input::out_order_input::CreateOutOrderRequest, // 字段/参数 dto
    dto::output::out_order_output::{OutOrderDetailItem, OutOrderListItem, OutOrderItemResponse}, // 字段/参数 dto
    state::AppState, // 字段/参数 state
}; // 结束代码块

/// 获取出库单列表（分页）
pub async fn list_out_orders( // 定义公开异步函数 list_out_orders
    State(state): State<AppState>, // 从路由状态提取 AppState
    Query(query): Query<PageQuery>, // 从 URL 查询参数提取分页信息
) -> Result<Json<ApiResponse<Vec<OutOrderListItem>>>, crate::dto::error::ApiError> { // 返回出库单列表（含客户/仓库名称）或错误
    query.validate()?; // 校验分页参数
    let items = state.out_order_service.list_out_orders_with_names(query.page_index as u64 - 1, query.page_size as u64).await?; // 调用出库单服务查询列表，含关联名称
    Ok(Json(ApiResponse::success(items))) // 返回成功响应
} // 结束代码块

/// 获取出库单详情
pub async fn get_out_order( // 定义公开异步函数 get_out_order
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(order_id): Path<String>, // 从 URL 路径提取出库单编号（如 /api/out-orders/CK202401010001）
) -> Result<Json<ApiResponse<OutOrderDetailItem>>, crate::dto::error::ApiError> { // 返回出库单详情（含明细列表）或错误
    match state.out_order_service.get_out_order_detail(&order_id).await? { // 根据订单编号查询详情
        Some(detail) => Ok(Json(ApiResponse::success(detail))), // 找到出库单，返回详情
        None => Err(crate::dto::error::ApiError(ServiceError::NotFound("出库单不存在".to_string()))), // 未找到，返回 404
    } // 结束代码块
} // 结束代码块

/// 创建出库单
pub async fn create_out_order( // 定义公开异步函数 create_out_order
    State(state): State<AppState>, // 从路由状态提取 AppState
    Extension(claims): Extension<Claims>, // 从请求扩展提取 JWT Claims，获取当前操作员 user_id
    Json(payload): Json<CreateOutOrderRequest>, // 从请求体提取出库单创建参数（订单号、仓库、客户、明细等）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    state.out_order_service.create_out_order(&claims.user_id, &payload).await?; // 调用出库单服务创建出库单，传入操作员 ID 和请求参数
    Ok(Json(ApiResponse::success(()))) // 返回成功响应
} // 结束代码块

/// 审核出库单
pub async fn audit_out_order( // 定义公开异步函数 audit_out_order
    State(state): State<AppState>, // 从路由状态提取 AppState
    Extension(_claims): Extension<Claims>, // 从请求扩展提取 JWT Claims（当前未使用，预留权限校验）
    Json(payload): Json<AuditOrderRequest>, // 从请求体提取审核参数（order_id, order_status）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    state.out_order_service.audit_out_order(&payload).await?; // 调用出库单服务审核，审核通过时自动减少库存
    Ok(Json(ApiResponse::success(()))) // 返回成功响应
} // 结束代码块

/// 删除出库单
pub async fn delete_out_order( // 定义公开异步函数 delete_out_order
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(order_id): Path<String>, // 从 URL 路径提取出库单编号
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    state.out_order_service.delete_out_order_with_items(&order_id).await?; // 调用出库单服务级联删除订单及其明细
    Ok(Json(ApiResponse::success(()))) // 返回成功响应
} // 结束代码块

/// 获取出库单明细列表
pub async fn list_out_order_items( // 定义公开异步函数 list_out_order_items
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(order_id): Path<String>, // 从 URL 路径提取出库单编号（如 /api/out-orders/CK202401010001/items）
) -> Result<Json<ApiResponse<Vec<OutOrderItemResponse>>>, crate::dto::error::ApiError> { // 执行语句
    let items = state.out_order_service.list_out_order_items(&order_id).await?; // 绑定变量 items
    Ok(Json(ApiResponse::success(items.into_iter().map(OutOrderItemResponse::from).collect()))) // 返回成功结果
} // 结束代码块
