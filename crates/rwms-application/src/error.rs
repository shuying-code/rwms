use rwms_domain::{DomainError, repository::RepositoryError};

/// 业务错误枚举（纯业务层，不依赖 Axum / SeaORM）
#[derive(Debug)]
pub enum ServiceError {
    NotFound(String),
    AlreadyExists(String),
    Validation(String),
    InsufficientStock(String),
    Database(String),
    Unauthorized(String),
}

impl ServiceError {
    pub fn message(&self) -> &str {
        match self {
            Self::NotFound(msg) => msg,
            Self::AlreadyExists(msg) => msg,
            Self::Validation(msg) => msg,
            Self::InsufficientStock(msg) => msg,
            Self::Database(msg) => msg,
            Self::Unauthorized(msg) => msg,
        }
    }

    pub fn error_code(&self) -> i32 {
        match self {
            Self::NotFound(_) => 404,
            Self::AlreadyExists(_) => 409,
            Self::Validation(_) => 400,
            Self::InsufficientStock(_) => 400,
            Self::Database(_) => 500,
            Self::Unauthorized(_) => 401,
        }
    }
}

impl From<DomainError> for ServiceError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::InvalidOperation(msg) => ServiceError::Validation(msg),
            DomainError::InsufficientStock(msg) => ServiceError::InsufficientStock(msg),
            DomainError::BusinessRuleViolation(msg) => ServiceError::Validation(msg),
        }
    }
}

impl From<RepositoryError> for ServiceError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::NotFound(msg) => ServiceError::NotFound(msg),
            RepositoryError::PersistenceError(msg) => ServiceError::Database(msg),
        }
    }
}
