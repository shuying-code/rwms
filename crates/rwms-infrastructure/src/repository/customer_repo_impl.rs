// ============================================
// 客户仓储 SeaORM 实现
// ============================================

use async_trait::async_trait;  // 异步 trait 宏
use sea_orm::{EntityTrait, QueryFilter, ColumnTrait, ActiveModelTrait, QueryOrder, PaginatorTrait, DatabaseConnection, Set}; // 引入模块 sea_orm::
// EntityTrait: 提供 find / find_by_id 等查询方法
// QueryFilter: WHERE 条件过滤
// ColumnTrait: 列级操作（eq, is_in 等）
// ActiveModelTrait: insert / update / delete 等写操作
// QueryOrder: ORDER BY 排序
// PaginatorTrait: 分页查询
// DatabaseConnection: SeaORM 数据库连接
// Set: ActiveModel 字段赋值包装器

use rwms_domain::aggregate::customer::Customer;          // 领域实体：客户
use rwms_domain::aggregate::contact::Contact;            // 领域值对象：联系人
use rwms_domain::aggregate::phone::Phone;                // 领域值对象：电话
use rwms_domain::repository::customer_repo::CustomerRepository;  // 领域 trait：客户仓储接口
use rwms_domain::repository::RepositoryResult;  // 仓储层错误类型与 Result 别名

use super::super::model::customer as sea_customer;  // SeaORM 自动生成的客户表 Model 模块

/// 基于 SeaORM 的客户仓储实现
/// 持有数据库连接，实现 CustomerRepository trait
pub struct SeaOrmCustomerRepository { // 定义结构体 SeaOrmCustomerRepository
    db: DatabaseConnection,  // SeaORM 数据库连接实例
} // 结束代码块

impl SeaOrmCustomerRepository { // 实现方法或特征
    /// 构造函数，接收数据库连接创建仓储实例
    pub fn new(db: DatabaseConnection) -> Self { // 定义公开函数 new
        Self { db } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

// === ORM Model → 领域实体 转换 ===
impl From<sea_customer::Model> for Customer { // 实现方法或特征
    fn from(m: sea_customer::Model) -> Self { // 定义函数 from
        Customer::reconstitute( // 执行语句
            m.customer_id,                                                          // 客户ID，主键
            m.customer_name,                                                        // 客户名称
            m.contact.map(|s| Contact::new(s).unwrap()),                            // 联系人（String → Contact）
            m.phone.map(|s| Phone::new(s).unwrap()),                                // 联系电话（String → Phone）
            m.remark,                                                               // 备注信息
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

// === 领域实体 → ORM ActiveModel 转换 ===
impl From<Customer> for sea_customer::ActiveModel { // 实现方法或特征
    fn from(c: Customer) -> Self { // 定义函数 from
        sea_customer::ActiveModel { // 字段/参数 sea_customer
            customer_id: Set(c.customer_id()),                                    // Set 包装表示该字段已被显式赋值
            customer_name: Set(c.customer_name().to_string()),                     // 客户名称
            contact: Set(c.contact().clone().map(|ct| ct.as_str().to_string())),  // Option<Contact> → Option<String>（字段/参数 contact）
            phone: Set(c.phone().clone().map(|p| p.as_str().to_string())),        // Option<Phone> → Option<String>（字段/参数 phone）
            remark: Set(c.remark().clone()),                                       // 备注信息
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl CustomerRepository for SeaOrmCustomerRepository { // 实现方法或特征
    /// 根据客户ID查询单条客户记录
    /// 返回 Option<Customer>，不存在则返回 None
    async fn find_by_id(&self, customer_id: i32) -> RepositoryResult<Option<Customer>> { // 定义异步函数 find_by_id
        sea_customer::Entity::find_by_id(customer_id)  // SELECT * FROM customer WHERE customer_id = ?（字段/参数 sea_customer）
            .one(&self.db).await                       // 取至多一条记录
            .map(|opt| opt.map(Customer::from))        // 若存在则转换为领域实体
            .map_err(crate::repository::map_db_err)            // SeaORM 错误 → 仓储层错误
    } // 结束代码块

    /// 根据多个客户ID批量查询
    /// 对应 SQL: SELECT * FROM customer WHERE customer_id IN (...)
    async fn find_by_ids(&self, ids: &[i32]) -> RepositoryResult<Vec<Customer>> { // 定义异步函数 find_by_ids
        if ids.is_empty() { return Ok(vec![]); }  // 空ID列表直接返回空结果，避免无效 SQL
        sea_customer::Entity::find() // 字段/参数 sea_customer
            .filter(sea_customer::Column::CustomerId.is_in(ids.to_vec()))  // WHERE customer_id IN (...)（按条件过滤）
            .all(&self.db).await // 调用方法 all
            .map(|list| list.into_iter().map(Customer::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 分页查询客户记录，按客户ID降序排列（最新记录在前）
    /// page: 页码（从0开始），page_size: 每页条数
    async fn list_paginated(&self, page: u64, page_size: u64) -> RepositoryResult<Vec<Customer>> { // 定义异步函数 list_paginated
        sea_customer::Entity::find() // 字段/参数 sea_customer
            .order_by_desc(sea_customer::Column::CustomerId)   // ORDER BY customer_id DESC（调用方法 order_by_desc）
            .paginate(&self.db, page_size)                      // 设置每页大小
            .fetch_page(page).await                             // 获取指定页的数据
            .map(|list| list.into_iter().map(Customer::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 统计客户总数
    /// 对应 SQL: SELECT COUNT(*) FROM customer
    async fn count(&self) -> RepositoryResult<u64> { // 定义异步函数 count
        sea_customer::Entity::find() // 字段/参数 sea_customer
            .count(&self.db).await // 调用方法 count
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 创建新的客户记录
    /// 将领域实体转换为 ActiveModel 后插入数据库，返回插入后的完整实体
    async fn create(&self, customer: Customer) -> RepositoryResult<Customer> { // 定义异步函数 create
        sea_customer::ActiveModel::from(customer)   // 领域实体 → ActiveModel
            .insert(&self.db).await                  // INSERT INTO customer (...)（插入键值元素）
            .map(Customer::from)                     // 插入结果 → 领域实体
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 更新客户记录
    /// 根据主键更新，需确保 customer_id 已存在
    async fn update(&self, customer: Customer) -> RepositoryResult<Customer> { // 定义异步函数 update
        sea_customer::ActiveModel::from(customer) // 字段/参数 sea_customer
            .update(&self.db).await                  // UPDATE customer SET ... WHERE customer_id = ?（调用方法 update）
            .map(Customer::from) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 根据客户ID删除记录
    /// 先查询确认存在，再执行删除操作；若不存在则静默跳过
    async fn delete_by_id(&self, customer_id: i32) -> RepositoryResult<()> { // 定义异步函数 delete_by_id
        if let Some(c) = sea_customer::Entity::find_by_id(customer_id).one(&self.db).await.map_err(crate::repository::map_db_err)? { // 模式匹配条件分支
            // 找到记录，转换为 ActiveModel 后删除
            let active: sea_customer::ActiveModel = c.into();  // Model → ActiveModel（绑定变量 active）
            active.delete(&self.db).await.map_err(crate::repository::map_db_err)?;  // DELETE FROM customer WHERE customer_id = ?（错误向上传播）
        } // 结束代码块
        // 若未找到记录则不执行删除，直接返回 Ok(())
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
