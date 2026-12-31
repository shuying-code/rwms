use rwms_domain::{DomainError, repository::RepositoryError}; // 引入模块 rwms_domain::

/// 业务错误枚举（纯业务层，不依赖 Axum / SeaORM）
#[derive(Debug)] // 派生常用特征实现
pub enum ServiceError { // 定义枚举 ServiceError
    NotFound(String), // 调用 NotFound
    AlreadyExists(String), // 调用 AlreadyExists
    Validation(String), // 调用 Validation
    InsufficientStock(String), // 调用 InsufficientStock
    Database(String), // 调用 Database
    Unauthorized(String), // 调用 Unauthorized
} // 结束代码块

impl ServiceError { // 实现方法或特征
    pub fn message(&self) -> &str { // 定义公开函数 message
        match self { // 模式匹配分支
            Self::NotFound(msg) => msg, // 匹配分支处理
            Self::AlreadyExists(msg) => msg, // 匹配分支处理
            Self::Validation(msg) => msg, // 匹配分支处理
            Self::InsufficientStock(msg) => msg, // 匹配分支处理
            Self::Database(msg) => msg, // 匹配分支处理
            Self::Unauthorized(msg) => msg, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn error_code(&self) -> i32 { // 定义公开函数 error_code
        match self { // 模式匹配分支
            Self::NotFound(_) => 404, // 匹配分支处理
            Self::AlreadyExists(_) => 409, // 匹配分支处理
            Self::Validation(_) => 400, // 匹配分支处理
            Self::InsufficientStock(_) => 400, // 匹配分支处理
            Self::Database(_) => 500, // 匹配分支处理
            Self::Unauthorized(_) => 401, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl From<DomainError> for ServiceError { // 实现方法或特征
    fn from(err: DomainError) -> Self { // 定义函数 from
        match err { // 模式匹配分支
            DomainError::InvalidOperation(msg) => ServiceError::Validation(msg), // 匹配分支处理
            DomainError::InsufficientStock(msg) => ServiceError::InsufficientStock(msg), // 匹配分支处理
            DomainError::BusinessRuleViolation(msg) => ServiceError::Validation(msg), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl From<RepositoryError> for ServiceError { // 实现方法或特征
    fn from(err: RepositoryError) -> Self { // 定义函数 from
        match err { // 模式匹配分支
            RepositoryError::NotFound(msg) => ServiceError::NotFound(msg), // 匹配分支处理
            RepositoryError::PersistenceError(msg) => ServiceError::Database(msg), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
