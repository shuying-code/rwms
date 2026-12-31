// ============================================
// 物资分类仓储 SeaORM 实现
// ============================================

use async_trait::async_trait;  // 异步 trait 宏，支持 async fn 在 trait 中使用
use sea_orm::{EntityTrait, QueryFilter, ColumnTrait, ActiveModelTrait, QueryOrder, PaginatorTrait, DatabaseConnection, Set}; // 引入模块 sea_orm::
// EntityTrait: 提供 find / find_by_id 等查询方法
// QueryFilter: WHERE 条件过滤
// ColumnTrait: 列级操作（eq, is_in 等）
// ActiveModelTrait: insert / update / delete 等写操作
// QueryOrder: ORDER BY 排序
// PaginatorTrait: 分页查询
// DatabaseConnection: SeaORM 数据库连接
// Set: 为 ActiveModel 字段赋值包装器

use rwms_domain::aggregate::material_category::MaterialCategory;       // 领域实体：物资分类
use rwms_domain::repository::category_repo::CategoryRepository;     // 领域 trait：分类仓储接口
use rwms_domain::repository::RepositoryResult;   // 仓储层错误类型与 Result 别名

use super::super::model::material_category as sea_category;  // SeaORM 自动生成的数据库 Model 模块

/// 基于 SeaORM 的物资分类仓储实现
/// 持有数据库连接，实现 CategoryRepository trait
pub struct SeaOrmCategoryRepository { // 定义结构体 SeaOrmCategoryRepository
    db: DatabaseConnection,  // SeaORM 数据库连接实例
} // 结束代码块

impl SeaOrmCategoryRepository { // 实现方法或特征
    /// 构造函数，接收数据库连接创建仓储实例
    pub fn new(db: DatabaseConnection) -> Self { // 定义公开函数 new
        Self { db } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

// === ORM Model → 领域实体 转换 ===
impl From<sea_category::Model> for MaterialCategory { // 实现方法或特征
    fn from(m: sea_category::Model) -> Self { // 定义函数 from
        MaterialCategory::reconstitute( // 执行语句
            m.category_id,       // 分类ID，主键
            m.category_name,     // 分类名称
            m.remark,            // 备注信息
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

// === 领域实体 → ORM ActiveModel 转换 ===
impl From<MaterialCategory> for sea_category::ActiveModel { // 实现方法或特征
    fn from(c: MaterialCategory) -> Self { // 定义函数 from
        sea_category::ActiveModel { // 字段/参数 sea_category
            category_id: Set(c.category_id()),       // Set 包装表示该字段已被显式赋值
            category_name: Set(c.category_name().to_string()),   // 分类名称
            remark: Set(c.remark().clone()),                 // 备注信息
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl CategoryRepository for SeaOrmCategoryRepository { // 实现方法或特征
    /// 根据分类ID查询单条分类记录
    /// 返回 Option<MaterialCategory>，不存在则返回 None
    async fn find_by_id(&self, category_id: i32) -> RepositoryResult<Option<MaterialCategory>> { // 定义异步函数 find_by_id
        sea_category::Entity::find_by_id(category_id)  // 根据主键查询：SELECT * FROM material_category WHERE category_id = ?
            .one(&self.db).await                       // 取至多一条记录
            .map(|opt| opt.map(MaterialCategory::from))  // 若存在则转换为领域实体
            .map_err(crate::repository::map_db_err)            // 将 SeaORM 错误转换为仓储层错误
    } // 结束代码块

    /// 查询所有分类记录，按分类ID升序排列
    async fn find_all(&self) -> RepositoryResult<Vec<MaterialCategory>> { // 定义异步函数 find_all
        sea_category::Entity::find()                              // SELECT * FROM material_category（字段/参数 sea_category）
            .order_by_asc(sea_category::Column::CategoryId)       // ORDER BY category_id ASC（调用方法 order_by_asc）
            .all(&self.db).await                                  // 获取全部结果
            .map(|list| list.into_iter().map(MaterialCategory::from).collect())  // 逐条转换为领域实体
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 分页查询分类记录，按分类ID升序排列
    /// page: 页码（从0开始），page_size: 每页条数
    async fn list_paginated(&self, page: u64, page_size: u64) -> RepositoryResult<Vec<MaterialCategory>> { // 定义异步函数 list_paginated
        sea_category::Entity::find() // 字段/参数 sea_category
            .order_by_asc(sea_category::Column::CategoryId)       // ORDER BY category_id ASC（调用方法 order_by_asc）
            .paginate(&self.db, page_size)                        // 设置每页大小
            .fetch_page(page).await                               // 获取指定页的数据
            .map(|list| list.into_iter().map(MaterialCategory::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 根据多个分类ID批量查询
    /// 对应 SQL: SELECT * FROM material_category WHERE category_id IN (...)
    async fn find_by_ids(&self, ids: &[i32]) -> RepositoryResult<Vec<MaterialCategory>> { // 定义异步函数 find_by_ids
        if ids.is_empty() { return Ok(vec![]); }  // 空ID列表直接返回空结果，避免生成无效 SQL
        sea_category::Entity::find() // 字段/参数 sea_category
            .filter(sea_category::Column::CategoryId.is_in(ids.to_vec()))  // WHERE category_id IN (...)（按条件过滤）
            .all(&self.db).await // 调用方法 all
            .map(|list| list.into_iter().map(MaterialCategory::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 创建新的分类记录
    /// 将领域实体转换为 ActiveModel 后插入数据库，返回插入后的完整实体
    async fn create(&self, category: MaterialCategory) -> RepositoryResult<MaterialCategory> { // 定义异步函数 create
        sea_category::ActiveModel::from(category)   // 领域实体 → ActiveModel
            .insert(&self.db).await                  // INSERT INTO material_category (...)（插入键值元素）
            .map(MaterialCategory::from)             // 插入结果（含自增ID等）→ 领域实体
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 更新分类记录
    /// 根据主键更新，需确保 category_id 已存在
    async fn update(&self, category: MaterialCategory) -> RepositoryResult<MaterialCategory> { // 定义异步函数 update
        sea_category::ActiveModel::from(category) // 字段/参数 sea_category
            .update(&self.db).await                  // UPDATE material_category SET ... WHERE category_id = ?（调用方法 update）
            .map(MaterialCategory::from) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 根据分类ID删除记录
    /// 先查询确认存在，再执行删除操作；若不存在则静默跳过
    async fn delete_by_id(&self, category_id: i32) -> RepositoryResult<()> { // 定义异步函数 delete_by_id
        if let Some(c) = sea_category::Entity::find_by_id(category_id).one(&self.db).await.map_err(crate::repository::map_db_err)? { // 模式匹配条件分支
            // 找到记录，转换为 ActiveModel 后删除
            let active: sea_category::ActiveModel = c.into();  // Model → ActiveModel（绑定变量 active）
            active.delete(&self.db).await.map_err(crate::repository::map_db_err)?;  // DELETE FROM material_category WHERE category_id = ?（错误向上传播）
        } // 结束代码块
        // 若未找到记录则不执行删除，直接返回 Ok(())
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 统计分类总数
    /// 对应 SQL: SELECT COUNT(*) FROM material_category
    async fn count(&self) -> RepositoryResult<u64> { // 定义异步函数 count
        sea_category::Entity::find() // 字段/参数 sea_category
            .count(&self.db).await // 调用方法 count
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块
} // 结束代码块
