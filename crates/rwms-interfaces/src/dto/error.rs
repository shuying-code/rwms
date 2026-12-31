pub use rwms_application::error::ServiceError;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use rwms_application::dto::common::ApiResponse;

/// HTTP 层错误包装（遵守 Rust 孤儿规则，避免 rwms-application 依赖 axum）
#[derive(Debug)]
pub struct ApiError(pub ServiceError);

impl From<ServiceError> for ApiError {
    fn from(err: ServiceError) -> Self {
        Self(err)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let code = self.0.error_code();
        let status = match code {
            401 => StatusCode::UNAUTHORIZED,
            404 => StatusCode::NOT_FOUND,
            409 => StatusCode::CONFLICT,
            400 => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = ApiResponse::<()>::error(code, self.0.message().to_string());
        (status, axum::Json(body)).into_response()
    }
}
