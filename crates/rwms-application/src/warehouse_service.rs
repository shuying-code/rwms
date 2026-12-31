// ============================================
// 仓库应用服务
// 标准 CRUD，无复杂业务逻辑
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use rwms_domain::aggregate::warehouse::Warehouse; // 引入模块 rwms_domain::aggregate::warehouse::Wa...
use rwms_domain::aggregate::warehouse_code::WarehouseCode; // 引入模块 rwms_domain::aggregate::warehouse_cod...
use rwms_domain::repository::warehouse_repo::WarehouseRepository; // 引入模块 rwms_domain::repository::warehouse_re...
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError

/// 仓库应用服务
#[derive(Clone)] // 派生常用特征实现
pub struct WarehouseApplicationService { // 定义结构体 WarehouseApplicationService
    repo: Arc<dyn WarehouseRepository>,        // 仓库仓储（trait object）
} // 结束代码块

impl WarehouseApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储 trait object（由组合根注入）
    pub fn new(repo: Arc<dyn WarehouseRepository>) -> Self { // 定义公开函数 new
        Self { repo } // 构造或分支 Self
    } // 结束代码块

    /// 分页查询仓库列表
    pub async fn list_warehouses_paginated(&self, page: u64, page_size: u64) -> Result<Vec<Warehouse>, ServiceError> { // 定义公开异步函数 list_warehouses_paginated
        self.repo.list_paginated(page, page_size).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 根据ID查询单条仓库
    pub async fn get_warehouse_by_id(&self, warehouse_id: &str) -> Result<Option<Warehouse>, ServiceError> { // 定义公开异步函数 get_warehouse_by_id
        self.repo.find_by_id(warehouse_id).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 新建仓库
    pub async fn save_warehouse(&self, warehouse_id: String, warehouse_code: String, manager: Option<String>, max_space: i32, _remain_space: i32) -> Result<(), ServiceError> { // 定义公开异步函数 save_warehouse
        let warehouse_code_vo = WarehouseCode::new(warehouse_code).map_err(|e| ServiceError::Validation(e))?; // 绑定变量 warehouse_code_vo
        // Warehouse::new 自动设置 remain_space = max_space, create_time = now
        let warehouse = Warehouse::new(warehouse_id, warehouse_code_vo, manager, max_space)?; // 绑定变量 warehouse
        self.repo.create(warehouse).await.map_err(ServiceError::from)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 更新仓库
    pub async fn update_warehouse(&self, warehouse_id: &str, warehouse_code: String, manager: Option<String>, max_space: i32) -> Result<(), ServiceError> { // 定义公开异步函数 update_warehouse
        let existing = self.get_warehouse_by_id(warehouse_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(mut w) => { // 构造有值选项
                let warehouse_code_vo = WarehouseCode::new(warehouse_code).map_err(|e| ServiceError::Validation(e))?; // 绑定变量 warehouse_code_vo
                w.update_info(warehouse_code_vo, manager)?; // 错误向上传播
                w.adjust_capacity(max_space)?; // 错误向上传播
                self.repo.update(w).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("仓库不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 删除仓库
    pub async fn delete_warehouse(&self, warehouse_id: &str) -> Result<(), ServiceError> { // 定义公开异步函数 delete_warehouse
        let existing = self.get_warehouse_by_id(warehouse_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(_) => { // 构造有值选项
                self.repo.delete_by_id(warehouse_id).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("仓库不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 统计仓库总数
    #[allow(dead_code)] // 忽略指定编译警告
    pub async fn get_total_count(&self) -> Result<u64, ServiceError> { // 定义公开异步函数 get_total_count
        self.repo.count().await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块
} // 结束代码块
