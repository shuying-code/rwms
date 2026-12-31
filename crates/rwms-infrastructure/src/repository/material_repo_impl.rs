// ============================================
// 物资仓储 SeaORM 实现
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

use rwms_domain::aggregate::material::Material;                          // 领域实体：物资
use rwms_domain::aggregate::unit::Unit;                                  // 领域值对象：计量单位
use rwms_domain::repository::material_repo::MaterialRepository;       // 领域 trait：物资仓储接口
use rwms_domain::repository::RepositoryResult;     // 仓储层错误类型与 Result 别名

use super::super::model::material as sea_material;  // SeaORM 自动生成的物资表 Model 模块

/// 基于 SeaORM 的物资仓储实现
/// 持有数据库连接，实现 MaterialRepository trait
pub struct SeaOrmMaterialRepository { // 定义结构体 SeaOrmMaterialRepository
    db: DatabaseConnection,  // SeaORM 数据库连接实例
} // 结束代码块

impl SeaOrmMaterialRepository { // 实现方法或特征
    /// 构造函数，接收数据库连接创建仓储实例
    pub fn new(db: DatabaseConnection) -> Self { // 定义公开函数 new
        Self { db } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

// === ORM Model → 领域实体 转换 ===
impl From<sea_material::Model> for Material { // 实现方法或特征
    fn from(m: sea_material::Model) -> Self { // 定义函数 from
        Material::reconstitute( // 执行语句
            m.material_id,               // 物资ID，主键（字符串格式）
            m.material_name,             // 物资名称
            m.category_id,               // 分类ID，外键关联物资分类表
            Unit::new(m.unit).unwrap(),  // 计量单位（String → Unit 值对象）
            m.purchase_price,            // 采购单价
            m.sell_price,                // 销售单价
            m.total_stock,               // 总库存数量
            m.create_time,               // 创建时间
            m.update_time,               // 最后更新时间
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

// === 领域实体 → ORM ActiveModel 转换 ===
impl From<Material> for sea_material::ActiveModel { // 实现方法或特征
    fn from(m: Material) -> Self { // 定义函数 from
        sea_material::ActiveModel { // 字段/参数 sea_material
            material_id: Set(m.material_id().to_string()),               // Set 包装表示该字段已被显式赋值
            material_name: Set(m.material_name().to_string()),           // 物资名称
            category_id: Set(m.category_id()),                           // 分类ID
            unit: Set(m.unit().as_str().to_string()),                    // 计量单位（Unit → String）
            purchase_price: Set(m.purchase_price()),                     // 采购单价
            sell_price: Set(m.sell_price()),                             // 销售单价
            total_stock: Set(m.total_stock()),                           // 总库存数量
            create_time: Set(m.create_time().clone()),                   // 创建时间
            update_time: Set(m.update_time().clone()),                   // 最后更新时间
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl MaterialRepository for SeaOrmMaterialRepository { // 实现方法或特征
    /// 根据物资ID查询单条物资记录
    /// 返回 Option<Material>，不存在则返回 None
    async fn find_by_id(&self, material_id: &str) -> RepositoryResult<Option<Material>> { // 定义异步函数 find_by_id
        sea_material::Entity::find_by_id(material_id)   // SELECT * FROM material WHERE material_id = ?（字段/参数 sea_material）
            .one(&self.db).await                         // 取至多一条记录
            .map(|opt| opt.map(Material::from))          // 若存在则转换为领域实体
            .map_err(crate::repository::map_db_err)              // SeaORM 错误 → 仓储层错误
    } // 结束代码块

    /// 根据多个物资ID批量查询
    /// 对应 SQL: SELECT * FROM material WHERE material_id IN (...)
    async fn find_by_ids(&self, ids: &[String]) -> RepositoryResult<Vec<Material>> { // 定义异步函数 find_by_ids
        if ids.is_empty() { return Ok(vec![]); }  // 空ID列表直接返回空结果，避免无效 SQL
        sea_material::Entity::find() // 字段/参数 sea_material
            .filter(sea_material::Column::MaterialId.is_in(ids.to_vec()))  // WHERE material_id IN (...)（按条件过滤）
            .all(&self.db).await // 调用方法 all
            .map(|list| list.into_iter().map(Material::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 分页查询物资记录，按创建时间降序排列（最新记录在前）
    /// page: 页码（从0开始），page_size: 每页条数
    async fn list_paginated(&self, page: u64, page_size: u64) -> RepositoryResult<Vec<Material>> { // 定义异步函数 list_paginated
        sea_material::Entity::find() // 字段/参数 sea_material
            .order_by_desc(sea_material::Column::CreateTime)   // ORDER BY create_time DESC（调用方法 order_by_desc）
            .paginate(&self.db, page_size)                      // 设置每页大小
            .fetch_page(page).await                             // 获取指定页的数据
            .map(|list| list.into_iter().map(Material::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 创建新的物资记录
    /// 将领域实体转换为 ActiveModel 后插入数据库，返回插入后的完整实体
    async fn create(&self, material: Material) -> RepositoryResult<Material> { // 定义异步函数 create
        sea_material::ActiveModel::from(material)   // 领域实体 → ActiveModel
            .insert(&self.db).await                  // INSERT INTO material (...)（插入键值元素）
            .map(Material::from)                     // 插入结果 → 领域实体
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 更新物资记录
    /// 根据主键更新，需确保 material_id 已存在
    async fn update(&self, material: Material) -> RepositoryResult<Material> { // 定义异步函数 update
        sea_material::ActiveModel::from(material) // 字段/参数 sea_material
            .update(&self.db).await                  // UPDATE material SET ... WHERE material_id = ?（调用方法 update）
            .map(Material::from) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 根据物资ID删除记录
    /// 先查询确认存在，再执行删除操作；若不存在则静默跳过
    async fn delete_by_id(&self, material_id: &str) -> RepositoryResult<()> { // 定义异步函数 delete_by_id
        if let Some(m) = sea_material::Entity::find_by_id(material_id).one(&self.db).await.map_err(crate::repository::map_db_err)? { // 模式匹配条件分支
            // 找到记录，转换为 ActiveModel 后删除
            let active: sea_material::ActiveModel = m.into();  // Model → ActiveModel（绑定变量 active）
            active.delete(&self.db).await.map_err(crate::repository::map_db_err)?;  // DELETE FROM material WHERE material_id = ?（错误向上传播）
        } // 结束代码块
        // 若未找到记录则不执行删除，直接返回 Ok(())
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
