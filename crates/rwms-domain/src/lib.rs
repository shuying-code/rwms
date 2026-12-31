pub mod aggregate; // 声明子模块 aggregate
pub mod repository; // 声明子模块 repository
pub mod domain_service; // 声明子模块 domain_service

use thiserror::Error; // 引入模块 thiserror::Error

/// 领域错误（领域层抛出，应用层转换为 ServiceError）
#[derive(Debug, Error)] // 派生常用特征实现
pub enum DomainError { // 定义枚举 DomainError
    /// 无效操作（状态转换不合法等）
    #[error("{0}")] // 错误提示信息定义
    InvalidOperation(String), // 调用 InvalidOperation
    /// 库存不足
    #[error("{0}")] // 错误提示信息定义
    InsufficientStock(String), // 调用 InsufficientStock
    /// 业务规则违反
    #[error("{0}")] // 错误提示信息定义
    BusinessRuleViolation(String), // 调用 BusinessRuleViolation
} // 结束代码块

/// 领域操作结果类型
pub type DomainResult<T> = Result<T, DomainError>; // 定义类型别名 DomainResult
