use crate::dto::error::ServiceError; // 引入模块 crate::dto::error::ServiceError
// ============================================
// 物资分类处理器模块
// 对应 Java 的 MaterialCategoryController
// ============================================

use axum::{extract::{State, Query, Path}, Json}; // State=应用状态, Query=URL查询参数, Path=路径参数, Json=请求体/响应
use crate::{ // 引入模块 crate::
    dto::common::{ApiResponse, PageQuery}, // 字段/参数 dto
    dto::input::category_input::{CreateCategoryRequest, UpdateCategoryRequest}, // 字段/参数 dto
    dto::output::category_output::CategoryResponse, // 字段/参数 dto
    state::AppState, // 字段/参数 state
}; // 结束代码块

/// 获取分类列表（分页）
pub async fn list_categories( // 定义公开异步函数 list_categories
    State(state): State<AppState>, // 从路由状态提取 AppState
    Query(query): Query<PageQuery>, // 从 URL 查询参数提取分页信息（page_index, page_size）
) -> Result<Json<ApiResponse<Vec<CategoryResponse>>>, crate::dto::error::ApiError> { // 执行语句
    query.validate()?; // 错误向上传播
    let categories = state.category_service.list_categories_paginated(query.page_index as u64 - 1, query.page_size as u64).await?; // 绑定变量 categories
    Ok(Json(ApiResponse::success(categories.into_iter().map(CategoryResponse::from).collect()))) // 返回成功结果
} // 结束代码块

/// 获取分类详情
pub async fn get_category( // 定义公开异步函数 get_category
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(category_id): Path<i32>, // 从 URL 路径提取分类 ID（如 /api/categories/5）
) -> Result<Json<ApiResponse<CategoryResponse>>, crate::dto::error::ApiError> { // 执行语句
    match state.category_service.get_category_by_id(category_id).await? { // 模式匹配分支
        Some(c) => Ok(Json(ApiResponse::success(CategoryResponse::from(c)))), // 构造有值选项
        None => Err(crate::dto::error::ApiError(ServiceError::NotFound("分类不存在".to_string()))), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 创建分类
pub async fn create_category( // 定义公开异步函数 create_category
    State(state): State<AppState>, // 从路由状态提取 AppState
    Json(payload): Json<CreateCategoryRequest>, // 从请求体提取创建参数（category_name, remark）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    if payload.category_name.trim().is_empty() { // 校验分类名称不能为空或纯空格
        return Err(crate::dto::error::ApiError(ServiceError::Validation("分类名称不能为空".to_string()))); // 返回参数校验错误
    } // 结束代码块
    state.category_service.save_category(payload.category_name, payload.remark).await?; // 调用分类服务保存新分类
    Ok(Json(ApiResponse::success(()))) // 返回成功响应，无数据
} // 结束代码块

/// 更新分类
pub async fn update_category( // 定义公开异步函数 update_category
    State(state): State<AppState>, // 从路由状态提取 AppState
    Json(payload): Json<UpdateCategoryRequest>, // 从请求体提取更新参数（category_id, category_name, remark）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    if payload.category_name.trim().is_empty() { // 校验分类名称不能为空或纯空格
        return Err(crate::dto::error::ApiError(ServiceError::Validation("分类名称不能为空".to_string()))); // 返回参数校验错误
    } // 结束代码块
    state.category_service.update_category(payload.category_id, payload.category_name, payload.remark).await?; // 调用分类服务更新分类信息
    Ok(Json(ApiResponse::success(()))) // 返回成功响应，无数据
} // 结束代码块

/// 删除分类
pub async fn delete_category( // 定义公开异步函数 delete_category
    State(state): State<AppState>, // 从路由状态提取 AppState
    Path(category_id): Path<i32>, // 从 URL 路径提取分类 ID（如 /api/categories/5）
) -> Result<Json<ApiResponse<()>>, crate::dto::error::ApiError> { // 返回空成功响应或错误
    state.category_service.delete_category(category_id).await?; // 调用分类服务删除指定分类
    Ok(Json(ApiResponse::success(()))) // 返回成功响应，无数据
} // 结束代码块
