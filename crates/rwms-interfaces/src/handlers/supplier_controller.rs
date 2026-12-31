use crate::dto::error::ServiceError; // 引入模块 crate::dto::error::ServiceError
// ============================================
// 供应商处理器模块
// 对应 Java 的 SupplierController
// ============================================

use axum::{extract::{State, Query, Path}, Json}; // State=应用状态, Query=URL查询参数, Path=路径参数, Json=请求体/响应
use crate::{ // 引入模块 crate::
    dto::common::{ApiResponse, PageQuery}, // 字段/参数 dto
    dto::input::supplier_input::{CreateSupplierRequest, UpdateSupplierRequest}, // 字段/参数 dto
    dto::output::supplier_output::SupplierResponse, // 字段/参数 dto
    state::AppState, // 字段/参数 state
}; // 结束代码块

/// 获取供应商列表
pub async fn list_suppliers( // 定义公开异步函数 list_suppliers
    State(state): State<AppState>, // 从路由状态提取 AppState
    Query(query): Query<PageQuery>, // 从 URL 查询参数提取分页信息
) -> Result<Json<ApiResponse<Vec<SupplierResponse>>>, crate::dto::error::ApiError> { // 执行语句
    query.validate()?; // 错误向上传播
    let suppliers = state.supplier_service.list_suppliers_paginated(query.page_index as u64 - 1, query.page_size as u64).await?; // 绑定变量 suppliers
    Ok(Json(ApiResponse::success(suppliers.into_iter().map(SupplierResponse::from).collect()))) // 返回成功结果
} // 结束代码块

/// 获取供应商详情
pub async fn get_supplier( // 定义公开异步函数 get_supplier
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(id): Path<i32>, // 从 URL 路径提取供应商 ID（如 /api/suppliers/3）
) -> Result<Json<ApiResponse<SupplierResponse>>, crate::dto::error::ApiError> { // 执行语句
    match state.supplier_service.get_supplier_by_id(id).await? { // 模式匹配分支
        Some(s) => Ok(Json(ApiResponse::success(SupplierResponse::from(s)))), // 构造有值选项
        None => Err(crate::dto::error::ApiError(ServiceError::NotFound("供应商不存在".to_string()))), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 创建供应商
pub async fn create_supplier( // 定义公开异步函数 create_supplier
    State(state): State<AppState>, // 从路由状态提取 AppState
    Json(payload): Json<CreateSupplierRequest>, // 从请求体提取创建参数（supplier_name, contact, phone, remark）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    if payload.supplier_name.trim().is_empty() { // 校验供应商名称不能为空或纯空格
        return Err(crate::dto::error::ApiError(ServiceError::Validation("供应商名称不能为空".to_string()))); // 返回参数校验错误
    } // 结束代码块
    state.supplier_service.save_supplier(payload.supplier_name, payload.contact, payload.phone, payload.remark).await?; // 调用供应商服务保存新供应商
    Ok(Json(ApiResponse::success(()))) // 返回成功响应
} // 结束代码块

/// 删除供应商
pub async fn delete_supplier( // 定义公开异步函数 delete_supplier
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(id): Path<i32>, // 从 URL 路径提取供应商 ID
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    state.supplier_service.delete_supplier(id).await?; // 调用供应商服务删除指定供应商
    Ok(Json(ApiResponse::success(()))) // 返回成功响应
} // 结束代码块

/// 更新供应商
pub async fn update_supplier( // 定义公开异步函数 update_supplier
    State(state): State<AppState>, // 从路由状态提取 AppState
    Json(payload): Json<UpdateSupplierRequest>, // 从请求体提取更新参数（supplier_id, supplier_name, contact, phone, remark）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    if payload.supplier_name.trim().is_empty() { // 校验供应商名称不能为空或纯空格
        return Err(crate::dto::error::ApiError(ServiceError::Validation("供应商名称不能为空".to_string()))); // 返回参数校验错误
    } // 结束代码块
    state.supplier_service.update_supplier(payload.supplier_id, payload.supplier_name, payload.contact, payload.phone, payload.remark).await?; // 调用供应商服务更新供应商信息
    Ok(Json(ApiResponse::success(()))) // 返回成功响应
} // 结束代码块
