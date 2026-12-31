// ============================================
// 入库单明细仓储接口
// 支持事务内操作
// ============================================

use async_trait::async_trait; // 引入模块 async_trait::async_trait
use super::{RepositoryResult, TransactionContext}; // 引入模块 super::
use crate::aggregate::in_order_item::InOrderItem; // 引入模块 crate::aggregate::in_order_item::InOr...

/// 入库单明细仓储 trait（Domain 层接口，Infrastructure 层实现）
#[async_trait] // 启用异步特征支持
#[allow(dead_code)] // 忽略指定编译警告
pub trait InOrderItemRepository: Send + Sync { // 定义特征 InOrderItemRepository
    async fn find_by_order_id(&self, order_id: &str) -> RepositoryResult<Vec<InOrderItem>>; // 定义异步函数 find_by_order_id
    async fn find_by_order_id_in_txn(&self, txn: &TransactionContext, order_id: &str) -> RepositoryResult<Vec<InOrderItem>>; // 定义异步函数 find_by_order_id_in_txn
    async fn create_in_txn(&self, txn: &TransactionContext, item: InOrderItem) -> RepositoryResult<InOrderItem>; // 定义异步函数 create_in_txn
    async fn delete_by_order_id(&self, order_id: &str) -> RepositoryResult<()>; // 定义异步函数 delete_by_order_id
    async fn delete_by_order_id_in_txn(&self, txn: &TransactionContext, order_id: &str) -> RepositoryResult<()>; // 定义异步函数 delete_by_order_id_in_txn
} // 结束代码块
