// ============================================
// 仓库仓储 SeaORM 实现
// ============================================

use async_trait::async_trait;  // 异步 trait 宏
use sea_orm::{EntityTrait, QueryFilter, ColumnTrait, ActiveModelTrait, QueryOrder, PaginatorTrait, DatabaseConnection, Set}; // 引入模块 sea_orm::
// EntityTrait: 提供 find / find_by_id 等查询方法
// QueryFilter: WHERE 条件过滤
// ColumnTrait: 列级操作（is_in 等）
// ActiveModelTrait: insert / update / delete 等写操作
// QueryOrder: ORDER BY 排序
// PaginatorTrait: 分页查询
// DatabaseConnection: SeaORM 数据库连接
// Set: ActiveModel 字段赋值包装器

use rwms_domain::aggregate::warehouse::Warehouse;                          // 领域实体：仓库
use rwms_domain::aggregate::warehouse_code::WarehouseCode;                 // 领域值对象：仓库编码
use rwms_domain::repository::warehouse_repo::WarehouseRepository;       // 领域 trait：仓库仓储接口
use rwms_domain::repository::RepositoryResult;       // 仓储层错误类型与 Result 别名

use super::super::model::warehouse as sea_warehouse;  // SeaORM 自动生成的仓库表 Model 模块

/// 基于 SeaORM 的仓库仓储实现
/// 持有数据库连接，实现 WarehouseRepository trait
pub struct SeaOrmWarehouseRepository { // 定义结构体 SeaOrmWarehouseRepository
    db: DatabaseConnection,  // SeaORM 数据库连接实例
} // 结束代码块

impl SeaOrmWarehouseRepository { // 实现方法或特征
    /// 构造函数，接收数据库连接创建仓储实例
    pub fn new(db: DatabaseConnection) -> Self { // 定义公开函数 new
        Self { db } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

// === ORM Model → 领域实体 转换 ===
impl From<sea_warehouse::Model> for Warehouse { // 实现方法或特征
    fn from(m: sea_warehouse::Model) -> Self { // 定义函数 from
        Warehouse::reconstitute( // 执行语句
            m.warehouse_id,                                      // 仓库ID，主键（字符串格式）
            WarehouseCode::new(m.warehouse_code).unwrap(),       // 仓库编码（String → WarehouseCode）
            m.manager,                                           // 仓库管理员
            m.max_space,                                         // 最大容量
            m.remain_space,                                      // 剩余容量
            m.create_time,                                       // 创建时间
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

// === 领域实体 → ORM ActiveModel 转换 ===
impl From<Warehouse> for sea_warehouse::ActiveModel { // 实现方法或特征
    fn from(w: Warehouse) -> Self { // 定义函数 from
        let remain_space = w.remain_space();             // 在部分移动前提取 remain_space
        let max_space = w.max_space();                   // 在部分移动前提取 max_space
        let create_time = w.create_time().clone();       // 在部分移动前提取 create_time
        sea_warehouse::ActiveModel { // 字段/参数 sea_warehouse
            warehouse_id: Set(w.warehouse_id().to_string()),                   // Set 包装表示该字段已被显式赋值
            warehouse_code: Set(w.warehouse_code().as_str().to_string()),      // 仓库编码（WarehouseCode → String）
            manager: Set(w.manager().clone()),                                 // 仓库管理员
            max_space: Set(max_space),                                         // 最大容量
            remain_space: Set(remain_space),                                   // 剩余容量
            create_time: Set(create_time),                                     // 创建时间
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl WarehouseRepository for SeaOrmWarehouseRepository { // 实现方法或特征
    /// 根据仓库ID查询单条仓库记录
    /// 返回 Option<Warehouse>，不存在则返回 None
    async fn find_by_id(&self, warehouse_id: &str) -> RepositoryResult<Option<Warehouse>> { // 定义异步函数 find_by_id
        sea_warehouse::Entity::find_by_id(warehouse_id)   // SELECT * FROM warehouse WHERE warehouse_id = ?（字段/参数 sea_warehouse）
            .one(&self.db).await                           // 取至多一条记录
            .map(|opt| opt.map(Warehouse::from))           // 若存在则转换为领域实体
            .map_err(crate::repository::map_db_err)                // SeaORM 错误 → 仓储层错误
    } // 结束代码块

    /// 根据多个仓库ID批量查询
    /// 对应 SQL: SELECT * FROM warehouse WHERE warehouse_id IN (...)
    async fn find_by_ids(&self, ids: &[String]) -> RepositoryResult<Vec<Warehouse>> { // 定义异步函数 find_by_ids
        if ids.is_empty() { return Ok(vec![]); }  // 空ID列表直接返回空结果，避免无效 SQL
        sea_warehouse::Entity::find() // 字段/参数 sea_warehouse
            .filter(sea_warehouse::Column::WarehouseId.is_in(ids.to_vec()))  // WHERE warehouse_id IN (...)（按条件过滤）
            .all(&self.db).await // 调用方法 all
            .map(|list| list.into_iter().map(Warehouse::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 分页查询仓库记录，按仓库ID降序排列（最新记录在前）
    /// page: 页码（从0开始），page_size: 每页条数
    async fn list_paginated(&self, page: u64, page_size: u64) -> RepositoryResult<Vec<Warehouse>> { // 定义异步函数 list_paginated
        sea_warehouse::Entity::find() // 字段/参数 sea_warehouse
            .order_by_desc(sea_warehouse::Column::WarehouseId)   // ORDER BY warehouse_id DESC（调用方法 order_by_desc）
            .paginate(&self.db, page_size)                         // 设置每页大小
            .fetch_page(page).await                                // 获取指定页的数据
            .map(|list| list.into_iter().map(Warehouse::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 统计仓库总数
    /// 对应 SQL: SELECT COUNT(*) FROM warehouse
    async fn count(&self) -> RepositoryResult<u64> { // 定义异步函数 count
        sea_warehouse::Entity::find() // 字段/参数 sea_warehouse
            .count(&self.db).await // 调用方法 count
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 创建新的仓库记录
    /// 将领域实体转换为 ActiveModel 后插入数据库，返回插入后的完整实体
    async fn create(&self, warehouse: Warehouse) -> RepositoryResult<Warehouse> { // 定义异步函数 create
        sea_warehouse::ActiveModel::from(warehouse)   // 领域实体 → ActiveModel
            .insert(&self.db).await                    // INSERT INTO warehouse (...)（插入键值元素）
            .map(Warehouse::from)                      // 插入结果 → 领域实体
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 更新仓库记录
    /// 根据主键更新，需确保 warehouse_id 已存在
    async fn update(&self, warehouse: Warehouse) -> RepositoryResult<Warehouse> { // 定义异步函数 update
        sea_warehouse::ActiveModel::from(warehouse) // 字段/参数 sea_warehouse
            .update(&self.db).await                    // UPDATE warehouse SET ... WHERE warehouse_id = ?（调用方法 update）
            .map(Warehouse::from) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 根据仓库ID删除记录
    /// 先查询确认存在，再执行删除操作；若不存在则静默跳过
    async fn delete_by_id(&self, warehouse_id: &str) -> RepositoryResult<()> { // 定义异步函数 delete_by_id
        if let Some(w) = sea_warehouse::Entity::find_by_id(warehouse_id).one(&self.db).await.map_err(crate::repository::map_db_err)? { // 模式匹配条件分支
            // 找到记录，转换为 ActiveModel 后删除
            let active: sea_warehouse::ActiveModel = w.into();  // Model → ActiveModel（绑定变量 active）
            active.delete(&self.db).await.map_err(crate::repository::map_db_err)?;  // DELETE FROM warehouse WHERE warehouse_id = ?（错误向上传播）
        } // 结束代码块
        // 若未找到记录则不执行删除，直接返回 Ok(())
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
