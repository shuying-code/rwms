pub use rwms_application::error::ServiceError; // 引入模块 rwms_application::error::ServiceError

use axum::http::StatusCode; // 引入模块 axum::http::StatusCode
use axum::response::{IntoResponse, Response}; // 引入模块 axum::response::
use rwms_application::dto::common::ApiResponse; // 引入模块 rwms_application::dto::common::ApiRes...

/// HTTP 层错误包装（遵守 Rust 孤儿规则，避免 rwms-application 依赖 axum）
#[derive(Debug)] // 派生常用特征实现
pub struct ApiError(pub ServiceError); // 定义结构体 ApiError

impl From<ServiceError> for ApiError { // 实现方法或特征
    fn from(err: ServiceError) -> Self { // 定义函数 from
        Self(err) // 调用 Self
    } // 结束代码块
} // 结束代码块

impl IntoResponse for ApiError { // 实现方法或特征
    fn into_response(self) -> Response { // 定义函数 into_response
        let code = self.0.error_code(); // 绑定变量 code
        let status = match code { // 绑定变量 status
            401 => StatusCode::UNAUTHORIZED, // 匹配分支处理
            404 => StatusCode::NOT_FOUND, // 匹配分支处理
            409 => StatusCode::CONFLICT, // 匹配分支处理
            400 => StatusCode::BAD_REQUEST, // 匹配分支处理
            _ => StatusCode::INTERNAL_SERVER_ERROR, // 匹配分支处理
        }; // 结束代码块
        let body = ApiResponse::<()>::error(code, self.0.message().to_string()); // 绑定变量 body
        (status, axum::Json(body)).into_response() // 执行语句
    } // 结束代码块
} // 结束代码块
