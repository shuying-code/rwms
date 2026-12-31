// ============================================
// 事务工厂 trait（Domain 层抽象）
// Application 层依赖此 trait 开启事务
// Infrastructure 层提供 SeaORM 具体实现
// ============================================

use async_trait::async_trait; // 引入模块 async_trait::async_trait
use super::TransactionContext; // 引入模块 super::TransactionContext

/// 事务工厂接口
/// Application 层通过此接口创建事务，无需知道底层数据库实现
#[async_trait] // 启用异步特征支持
pub trait TransactionFactory: Send + Sync { // 定义特征 TransactionFactory
    /// 开启一个新的事务
    async fn begin_transaction(&self) -> Result<TransactionContext, String>; // 定义异步函数 begin_transaction
} // 结束代码块
