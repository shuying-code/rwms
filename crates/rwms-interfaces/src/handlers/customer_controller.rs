use crate::dto::error::ServiceError; // 引入模块 crate::dto::error::ServiceError
// ============================================
// 客户处理器模块
// 对应 Java 的 CustomerController
// ============================================

use axum::{extract::{State, Query, Path}, Json}; // State=应用状态, Query=URL查询参数, Path=路径参数, Json=请求体/响应
use crate::{ // 引入模块 crate::
    dto::common::{ApiResponse, PageQuery}, // 字段/参数 dto
    dto::input::customer_input::{CreateCustomerRequest, UpdateCustomerRequest}, // 字段/参数 dto
    dto::output::customer_output::CustomerResponse, // 字段/参数 dto
    state::AppState, // 字段/参数 state
}; // 结束代码块

/// 获取客户列表
pub async fn list_customers( // 定义公开异步函数 list_customers
    State(state): State<AppState>, // 从路由状态提取 AppState
    Query(query): Query<PageQuery>, // 从 URL 查询参数提取分页信息（page_index, page_size）
) -> Result<Json<ApiResponse<Vec<CustomerResponse>>>, crate::dto::error::ApiError> { // 执行语句
    query.validate()?; // 错误向上传播
    let customers = state.customer_service.list_customers_paginated(query.page_index as u64 - 1, query.page_size as u64).await?; // 绑定变量 customers
    Ok(Json(ApiResponse::success(customers.into_iter().map(CustomerResponse::from).collect()))) // 返回成功结果
} // 结束代码块

/// 获取客户详情
pub async fn get_customer( // 定义公开异步函数 get_customer
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(id): Path<i32>, // 从 URL 路径提取客户 ID（如 /api/customers/3）
) -> Result<Json<ApiResponse<CustomerResponse>>, crate::dto::error::ApiError> { // 执行语句
    match state.customer_service.get_customer_by_id(id).await? { // 模式匹配分支
        Some(c) => Ok(Json(ApiResponse::success(CustomerResponse::from(c)))), // 构造有值选项
        None => Err(crate::dto::error::ApiError(ServiceError::NotFound("客户不存在".to_string()))), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 创建客户
pub async fn create_customer( // 定义公开异步函数 create_customer
    State(state): State<AppState>, // 从路由状态提取 AppState
    Json(payload): Json<CreateCustomerRequest>, // 从请求体提取创建参数（customer_name, contact, phone, remark）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    if payload.customer_name.trim().is_empty() { // 校验客户名称不能为空或纯空格
        return Err(crate::dto::error::ApiError(ServiceError::Validation("客户名称不能为空".to_string()))); // 返回参数校验错误
    } // 结束代码块
    state.customer_service.save_customer(payload.customer_name, payload.contact, payload.phone, payload.remark).await?; // 调用客户服务保存新客户
    Ok(Json(ApiResponse::success(()))) // 返回成功响应，无数据
} // 结束代码块

/// 删除客户
pub async fn delete_customer( // 定义公开异步函数 delete_customer
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(id): Path<i32>, // 从 URL 路径提取客户 ID（如 /api/customers/3）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    state.customer_service.delete_customer(id).await?; // 调用客户服务删除指定客户
    Ok(Json(ApiResponse::success(()))) // 返回成功响应，无数据
} // 结束代码块

/// 更新客户
pub async fn update_customer( // 定义公开异步函数 update_customer
    State(state): State<AppState>, // 从路由状态提取 AppState
    Json(payload): Json<UpdateCustomerRequest>, // 从请求体提取更新参数（customer_id, customer_name, contact, phone, remark）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    if payload.customer_name.trim().is_empty() { // 校验客户名称不能为空或纯空格
        return Err(crate::dto::error::ApiError(ServiceError::Validation("客户名称不能为空".to_string()))); // 返回参数校验错误
    } // 结束代码块
    state.customer_service.update_customer(payload.customer_id, payload.customer_name, payload.contact, payload.phone, payload.remark).await?; // 调用客户服务更新客户信息
    Ok(Json(ApiResponse::success(()))) // 返回成功响应，无数据
} // 结束代码块
