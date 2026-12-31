pub mod aggregate;
pub mod repository;
pub mod domain_service;

use thiserror::Error;

/// 领域错误（领域层抛出，应用层转换为 ServiceError）
#[derive(Debug, Error)]
pub enum DomainError {
    /// 无效操作（状态转换不合法等）
    #[error("{0}")]
    InvalidOperation(String),
    /// 库存不足
    #[error("{0}")]
    InsufficientStock(String),
    /// 业务规则违反
    #[error("{0}")]
    BusinessRuleViolation(String),
}

/// 领域操作结果类型
pub type DomainResult<T> = Result<T, DomainError>;
