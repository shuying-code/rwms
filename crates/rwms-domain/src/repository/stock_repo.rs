// ============================================
// 库存仓储接口
// 支持事务内操作和条件过滤分页
// ============================================

use async_trait::async_trait; // 引入模块 async_trait::async_trait
use chrono::{DateTime, Utc}; // 引入模块 chrono::
use super::{RepositoryResult, TransactionContext}; // 引入模块 super::
use crate::aggregate::stock::Stock; // 引入模块 crate::aggregate::stock::Stock

/// 库存仓储 trait（Domain 层接口，Infrastructure 层实现）
#[async_trait] // 启用异步特征支持
pub trait StockRepository: Send + Sync { // 定义特征 StockRepository
    async fn find_by_material_and_warehouse(&self, material_id: &str, warehouse_id: &str) -> RepositoryResult<Option<Stock>>; // 定义异步函数 find_by_material_and_warehouse
    async fn find_by_material_and_warehouse_in_txn(&self, txn: &TransactionContext, material_id: &str, warehouse_id: &str) -> RepositoryResult<Option<Stock>>; // 定义异步函数 find_by_material_and_warehouse_in_txn
    async fn create_in_txn(&self, txn: &TransactionContext, stock: Stock) -> RepositoryResult<Stock>; // 定义异步函数 create_in_txn
    async fn update_in_txn(&self, txn: &TransactionContext, stock: Stock) -> RepositoryResult<Stock>; // 定义异步函数 update_in_txn
    async fn list_filtered_paginated( // 定义异步函数 list_filtered_paginated
        &self, // 执行语句
        material_code: Option<&str>, // 字段/参数 material_code
        warehouse_id: Option<&str>, // 字段/参数 warehouse_id
        start_date: Option<&DateTime<Utc>>, // 字段/参数 start_date
        end_date: Option<&DateTime<Utc>>, // 字段/参数 end_date
        page: u64, // 字段/参数 page
        page_size: u64, // 字段/参数 page_size
    ) -> RepositoryResult<Vec<Stock>>; // 执行语句
} // 结束代码块
