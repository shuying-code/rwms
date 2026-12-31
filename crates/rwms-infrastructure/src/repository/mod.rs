// ============================================
// 仓储实现模块（Infrastructure 层 Repository Impl）
// SeaORM 实现 Domain 层定义的 Repository trait
// 包含持久化模型 ↔ 领域聚合的双向转换
// ============================================

pub mod user_repo_impl;       // 用户仓储实现模块
pub mod category_repo_impl;   // 物资分类仓储实现模块
pub mod customer_repo_impl;   // 客户仓储实现模块
pub mod supplier_repo_impl;   // 供应商仓储实现模块
pub mod warehouse_repo_impl;  // 仓库仓储实现模块
pub mod material_repo_impl;   // 物资仓储实现模块
pub mod stock_repo_impl;      // 库存仓储实现模块
pub mod in_order_repo_impl;   // 入库单仓储实现模块
pub mod in_order_item_repo_impl;  // 入库单明细仓储实现模块
pub mod out_order_repo_impl;      // 出库单仓储实现模块
pub mod out_order_item_repo_impl; // 出库单明细仓储实现模块

use sea_orm::{DatabaseConnection, DatabaseTransaction, TransactionTrait, DbErr}; // 引入模块 sea_orm::
use rwms_domain::repository::{RepositoryError, TransactionContext, TransactionInner}; // 引入模块 rwms_domain::repository::

pub(crate) fn map_db_err(err: DbErr) -> RepositoryError { // 定义公开函数 map_db_err
    RepositoryError::PersistenceError(err.to_string()) // 执行语句
} // 结束代码块

/// SeaORM 事务内部实现
pub struct SeaOrmTransactionInner { // 定义结构体 SeaOrmTransactionInner
    txn: DatabaseTransaction, // 字段/参数 txn
} // 结束代码块

impl SeaOrmTransactionInner { // 实现方法或特征
    pub fn new(txn: DatabaseTransaction) -> Self { // 定义公开函数 new
        Self { txn } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

#[async_trait::async_trait] // 启用异步特征支持
impl TransactionInner for SeaOrmTransactionInner { // 实现方法或特征
    fn as_any(&self) -> &dyn std::any::Any { // 定义函数 as_any
        &self.txn // 执行语句
    } // 结束代码块

    async fn commit(self: Box<Self>) -> Result<(), String> { // 定义异步函数 commit
        self.txn.commit().await.map_err(|e| e.to_string()) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 创建事务上下文（由 TransactionFactory 内部调用）
pub(crate) fn create_transaction_context(db: &DatabaseConnection) -> impl std::future::Future<Output = Result<TransactionContext, String>> + Send { // 定义公开函数 create_transaction_context
    async move { // 异步代码块
        let txn = db.begin().await.map_err(|e| format!("开启事务失败: {}", e))?; // 绑定变量 txn
        Ok(TransactionContext::new(SeaOrmTransactionInner::new(txn))) // 返回成功结果
    } // 结束代码块
} // 结束代码块

/// SeaORM 事务工厂（实现 Domain 层的 TransactionFactory trait）
pub struct SeaOrmTransactionFactory { // 定义结构体 SeaOrmTransactionFactory
    db: DatabaseConnection, // 字段/参数 db
} // 结束代码块

impl SeaOrmTransactionFactory { // 实现方法或特征
    pub fn new(db: DatabaseConnection) -> Self { // 定义公开函数 new
        Self { db } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

#[async_trait::async_trait] // 启用异步特征支持
impl rwms_domain::repository::TransactionFactory for SeaOrmTransactionFactory { // 实现方法或特征
    async fn begin_transaction(&self) -> Result<TransactionContext, String> { // 定义异步函数 begin_transaction
        create_transaction_context(&self.db).await // 调用 create_transaction_context
    } // 结束代码块
} // 结束代码块
