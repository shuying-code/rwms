// ============================================
// 库存应用服务
// 查询 + 名称关联，不直接修改库存（库存变动由入库/出库审核触发）
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use chrono::{DateTime, Utc}; // 引入模块 chrono::
use rwms_domain::aggregate::stock::Stock; // 引入模块 rwms_domain::aggregate::stock::Stock
use rwms_domain::repository::{stock_repo::StockRepository, material_repo::MaterialRepository, warehouse_repo::WarehouseRepository}; // 引入模块 rwms_domain::repository::
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError
use crate::dto::output::stock_output::StockListItem; // 引入模块 crate::dto::output::stock_output::Sto...

/// 库存应用服务
#[derive(Clone)] // 派生常用特征实现
pub struct StockApplicationService { // 定义结构体 StockApplicationService
    stock_repo: Arc<dyn StockRepository>,      // 库存仓储（trait object）
    material_repo: Arc<dyn MaterialRepository>, // 物资仓储（用于名称关联）
    warehouse_repo: Arc<dyn WarehouseRepository>, // 仓库仓储（用于名称关联）
} // 结束代码块

impl StockApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储 trait object（由组合根注入）
    pub fn new(stock_repo: Arc<dyn StockRepository>, material_repo: Arc<dyn MaterialRepository>, warehouse_repo: Arc<dyn WarehouseRepository>) -> Self { // 定义公开函数 new
        Self { stock_repo, material_repo, warehouse_repo } // 构造或分支 Self
    } // 结束代码块

    /// 条件过滤 + 分页查询库存列表（关联物资名称和仓库名称）
    pub async fn list_stocks_with_names( // 定义公开异步函数 list_stocks_with_names
        &self, // 执行语句
        material_code: Option<&str>, // 字段/参数 material_code
        warehouse_id: Option<&str>, // 字段/参数 warehouse_id
        start_date: Option<DateTime<Utc>>, // 字段/参数 start_date
        end_date: Option<DateTime<Utc>>, // 字段/参数 end_date
        page: u64, // 字段/参数 page
        page_size: u64, // 字段/参数 page_size
    ) -> Result<Vec<StockListItem>, ServiceError> { // 执行语句
        let stocks = self.stock_repo.list_filtered_paginated( // 绑定变量 stocks
            material_code, warehouse_id, // 执行语句
            start_date.as_ref(), end_date.as_ref(), // 执行语句
            page, page_size, // 执行语句
        ).await.map_err(ServiceError::from)?; // 错误向上传播

        let material_ids: Vec<String> = stocks.iter().map(|s| s.material_id().to_string()).collect(); // 绑定变量 material_ids
        let materials = self.get_material_names_by_ids(&material_ids).await?; // 绑定变量 materials

        let warehouse_ids: Vec<String> = stocks.iter().map(|s| s.warehouse_id().to_string()).collect(); // 绑定变量 warehouse_ids
        let warehouses = self.get_warehouse_names_by_ids(&warehouse_ids).await?; // 绑定变量 warehouses

        let items: Vec<StockListItem> = stocks.into_iter().map(|s| { // 绑定变量 items
            let stock_num = s.stock_num(); // 绑定变量 stock_num
            let update_time = s.update_time().clone(); // 绑定变量 update_time
            let in_time = s.in_time().clone(); // 绑定变量 in_time
            StockListItem { // 构造或分支 StockListItem
            stock_id: s.stock_id(), // 字段/参数 stock_id
            material_id: s.material_id().to_string(), // 字段/参数 material_id
            material_name: materials.get(s.material_id()).cloned().unwrap_or_default(), // 字段/参数 material_name
            warehouse_id: s.warehouse_id().to_string(), // 字段/参数 warehouse_id
            warehouse_name: warehouses.get(s.warehouse_id()).cloned().unwrap_or_default(), // 字段/参数 warehouse_name
            stock_num, // 传入或列举 stock_num
            in_time, // 传入或列举 in_time
            update_time, // 传入或列举 update_time
            } // 结束代码块
        }).collect(); // 执行语句

        Ok(items) // 返回成功结果
    } // 结束代码块

    /// 根据物资+仓库查询库存
    #[allow(dead_code)] // 忽略指定编译警告
    pub async fn get_stock_by_material_and_warehouse(&self, material_id: &str, warehouse_id: &str) -> Result<Option<Stock>, ServiceError> { // 定义公开异步函数 get_stock_by_material_and_warehouse
        self.stock_repo.find_by_material_and_warehouse(material_id, warehouse_id).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 批量查询物资名称（用于列表关联显示）
    pub(crate) async fn get_material_names_by_ids(&self, ids: &[String]) -> Result<std::collections::HashMap<String, String>, ServiceError> { // 定义公开异步函数 get_material_names_by_ids
        let materials = self.material_repo.find_by_ids(ids).await.map_err(ServiceError::from)?; // 绑定变量 materials
        Ok(materials.into_iter().map(|m| (m.material_id().to_string(), m.material_name().to_string())).collect()) // 返回成功结果
    } // 结束代码块

    /// 批量查询仓库名称（用于列表关联显示）
    pub(crate) async fn get_warehouse_names_by_ids(&self, ids: &[String]) -> Result<std::collections::HashMap<String, String>, ServiceError> { // 定义公开异步函数 get_warehouse_names_by_ids
        let warehouses = self.warehouse_repo.find_by_ids(ids).await.map_err(ServiceError::from)?; // 绑定变量 warehouses
        Ok(warehouses.into_iter().map(|w| (w.warehouse_id().to_string(), w.warehouse_code().to_string())).collect()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
