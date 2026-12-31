// ============================================
// 出库单仓储接口
// 支持事务内操作
// ============================================

use async_trait::async_trait; // 引入模块 async_trait::async_trait
use super::{RepositoryResult, TransactionContext}; // 引入模块 super::
use crate::aggregate::out_order::OutOrder; // 引入模块 crate::aggregate::out_order::OutOrder

/// 出库单仓储 trait（Domain 层接口，Infrastructure 层实现）
#[async_trait] // 启用异步特征支持
#[allow(dead_code)] // 忽略指定编译警告
pub trait OutOrderRepository: Send + Sync { // 定义特征 OutOrderRepository
    async fn find_by_id(&self, order_id: &str) -> RepositoryResult<Option<OutOrder>>; // 定义异步函数 find_by_id
    async fn list_paginated(&self, page: u64, page_size: u64) -> RepositoryResult<Vec<OutOrder>>; // 定义异步函数 list_paginated
    async fn create_in_txn(&self, txn: &TransactionContext, order: OutOrder) -> RepositoryResult<OutOrder>; // 定义异步函数 create_in_txn
    async fn update(&self, order: OutOrder) -> RepositoryResult<OutOrder>; // 定义异步函数 update
    async fn update_in_txn(&self, txn: &TransactionContext, order: OutOrder) -> RepositoryResult<OutOrder>; // 定义异步函数 update_in_txn
    async fn delete_by_id(&self, order_id: &str) -> RepositoryResult<()>; // 定义异步函数 delete_by_id
    async fn delete_by_id_in_txn(&self, txn: &TransactionContext, order_id: &str) -> RepositoryResult<()>; // 定义异步函数 delete_by_id_in_txn
} // 结束代码块
