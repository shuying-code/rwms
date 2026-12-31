// ============================================
// 出库单仓储 SeaORM 实现
// ============================================

use async_trait::async_trait;  // 异步 trait 宏
use sea_orm::{EntityTrait, QueryOrder, PaginatorTrait, ActiveModelTrait, DatabaseConnection, DatabaseTransaction, Set}; // 引入模块 sea_orm::
// EntityTrait: 提供 find / find_by_id 等查询方法
// QueryOrder: ORDER BY 排序
// PaginatorTrait: 分页查询
// ActiveModelTrait: insert / update / delete 等写操作
// DatabaseConnection: SeaORM 数据库连接
// DatabaseTransaction: SeaORM 数据库事务
// Set: ActiveModel 字段赋值包装器

use rwms_domain::aggregate::out_order::OutOrder;                          // 领域实体：出库单
use rwms_domain::aggregate::order_status::OrderStatus;                    // 领域枚举：订单状态
use rwms_domain::aggregate::order_type::OrderType;                        // 领域枚举：订单类型
use rwms_domain::aggregate::contact::Contact;                             // 领域值对象：联系人
use rwms_domain::aggregate::phone::Phone;                                 // 领域值对象：电话
use rwms_domain::repository::out_order_repo::OutOrderRepository;       // 领域 trait：出库单仓储接口
use rwms_domain::repository::{RepositoryResult, TransactionContext};      // 仓储层错误类型与 Result 别名

use super::super::model::out_order as sea_out_order;  // SeaORM 自动生成的出库单表 Model 模块

/// 基于 SeaORM 的出库单仓储实现
/// 持有数据库连接，实现 OutOrderRepository trait
pub struct SeaOrmOutOrderRepository { // 定义结构体 SeaOrmOutOrderRepository
    db: DatabaseConnection,  // SeaORM 数据库连接实例
} // 结束代码块

impl SeaOrmOutOrderRepository { // 实现方法或特征
    /// 构造函数，接收数据库连接创建仓储实例
    pub fn new(db: DatabaseConnection) -> Self { // 定义公开函数 new
        Self { db } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

// === ORM Model → 领域实体 转换 ===
impl From<sea_out_order::Model> for OutOrder { // 实现方法或特征
    fn from(m: sea_out_order::Model) -> Self { // 定义函数 from
        OutOrder::reconstitute( // 执行语句
            m.order_id, // 执行语句
            m.warehouse_id, // 执行语句
            m.customer_id, // 执行语句
            m.operator_id, // 执行语句
            m.contact.map(|s| Contact::new(s).unwrap()),                                 // Option<String> → Option<Contact>（执行语句）
            m.phone.map(|s| Phone::new(s).unwrap()),                                     // Option<String> → Option<Phone>（执行语句）
            OrderStatus::from_str(&m.order_status).unwrap_or(OrderStatus::Pending), // 执行语句
            m.order_type.as_deref().and_then(OrderType::from_str).unwrap_or(OrderType::Outbound), // Option<String> → OrderType（执行语句）
            m.out_time, // 执行语句
            m.complete_time, // 执行语句
            m.remark, // 执行语句
            Vec::new(),   // items 需单独查询后通过 set_items 设置
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

// === 领域实体 → ORM ActiveModel 转换 ===
impl From<OutOrder> for sea_out_order::ActiveModel { // 实现方法或特征
    fn from(o: OutOrder) -> Self { // 定义函数 from
        let order_status = o.order_status().to_string();       // 在部分移动前提取订单状态
        let complete_time = o.complete_time().clone();         // 在部分移动前提取完成时间
        sea_out_order::ActiveModel { // 字段/参数 sea_out_order
            order_id: Set(o.order_id().to_string()),           // Set 包装表示该字段已被显式赋值
            warehouse_id: Set(o.warehouse_id().to_string()),   // 仓库ID
            customer_id: Set(o.customer_id()),                 // 客户ID
            operator_id: Set(o.operator_id().to_string()),     // 操作员ID
            contact: Set(o.contact().clone().map(|c| c.as_str().to_string())),   // Option<Contact> → Option<String>（字段/参数 contact）
            phone: Set(o.phone().clone().map(|p| p.as_str().to_string())),         // Option<Phone> → Option<String>（字段/参数 phone）
            order_status: Set(order_status),                   // 订单状态转回字符串存入数据库
            order_type: Set(Some(o.order_type().as_str().to_string())),           // OrderType → Option<String>（字段/参数 order_type）
            out_time: Set(o.out_time().clone()),               // 出库时间
            complete_time: Set(complete_time),                 // 完成时间
            remark: Set(o.remark().clone()),                   // 备注信息
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl OutOrderRepository for SeaOrmOutOrderRepository { // 实现方法或特征
    /// 根据出库单ID查询单条出库单记录
    /// 返回 Option<OutOrder>，不存在则返回 None
    async fn find_by_id(&self, order_id: &str) -> RepositoryResult<Option<OutOrder>> { // 定义异步函数 find_by_id
        sea_out_order::Entity::find_by_id(order_id)   // SELECT * FROM out_order WHERE order_id = ?（字段/参数 sea_out_order）
            .one(&self.db).await                       // 取至多一条记录
            .map(|opt| opt.map(OutOrder::from))        // 若存在则转换为领域实体
            .map_err(crate::repository::map_db_err)            // SeaORM 错误 → 仓储层错误
    } // 结束代码块

    /// 分页查询出库单记录，按出库时间降序排列（最新记录在前）
    /// page: 页码（从0开始），page_size: 每页条数
    async fn list_paginated(&self, page: u64, page_size: u64) -> RepositoryResult<Vec<OutOrder>> { // 定义异步函数 list_paginated
        sea_out_order::Entity::find() // 字段/参数 sea_out_order
            .order_by_desc(sea_out_order::Column::OutTime)   // ORDER BY out_time DESC（调用方法 order_by_desc）
            .paginate(&self.db, page_size)                    // 设置每页大小
            .fetch_page(page).await                           // 获取指定页的数据
            .map(|list| list.into_iter().map(OutOrder::from).collect()) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 在事务中创建出库单
    /// 将领域实体转换为 ActiveModel 后在事务内插入
    /// 通常与出库明细的创建在同一个事务中执行，保证出库单与明细的原子性
    async fn create_in_txn(&self, txn: &TransactionContext, order: OutOrder) -> RepositoryResult<OutOrder> { // 定义异步函数 create_in_txn
        let txn = txn.downcast_ref::<DatabaseTransaction>().unwrap(); // 绑定变量 txn
        sea_out_order::ActiveModel::from(order)   // 领域实体 → ActiveModel
            .insert(txn).await                     // INSERT INTO out_order (...) 在事务内执行
            .map(OutOrder::from)                   // 插入结果 → 领域实体
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 更新出库单记录（非事务版本）
    /// 根据主键更新，需确保 order_id 已存在
    async fn update(&self, order: OutOrder) -> RepositoryResult<OutOrder> { // 定义异步函数 update
        sea_out_order::ActiveModel::from(order) // 字段/参数 sea_out_order
            .update(&self.db).await                 // UPDATE out_order SET ... WHERE order_id = ?（调用方法 update）
            .map(OutOrder::from) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 在事务中更新出库单记录
    /// 与 update 逻辑相同，但使用事务连接执行
    /// 用于出库单与明细、库存等需要在同一事务中更新的场景
    async fn update_in_txn(&self, txn: &TransactionContext, order: OutOrder) -> RepositoryResult<OutOrder> { // 定义异步函数 update_in_txn
        let txn = txn.downcast_ref::<DatabaseTransaction>().unwrap(); // 绑定变量 txn
        sea_out_order::ActiveModel::from(order) // 字段/参数 sea_out_order
            .update(txn).await                      // 在事务内执行 UPDATE
            .map(OutOrder::from) // 映射转换值
            .map_err(crate::repository::map_db_err) // 错误处理与转换
    } // 结束代码块

    /// 根据出库单ID删除记录（非事务版本）
    /// 先查询确认存在，再执行删除操作；若不存在则静默跳过
    async fn delete_by_id(&self, order_id: &str) -> RepositoryResult<()> { // 定义异步函数 delete_by_id
        if let Some(o) = sea_out_order::Entity::find_by_id(order_id).one(&self.db).await.map_err(crate::repository::map_db_err)? { // 模式匹配条件分支
            // 找到记录，转换为 ActiveModel 后删除
            let active: sea_out_order::ActiveModel = o.into();  // Model → ActiveModel（绑定变量 active）
            active.delete(&self.db).await.map_err(crate::repository::map_db_err)?;  // DELETE FROM out_order WHERE order_id = ?（错误向上传播）
        } // 结束代码块
        // 若未找到记录则不执行删除，直接返回 Ok(())
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 在事务中根据出库单ID删除记录
    /// 与 delete_by_id 逻辑相同，但使用事务连接执行
    /// 用于出库单与明细、库存等需要在同一事务中删除的场景
    async fn delete_by_id_in_txn(&self, txn: &TransactionContext, order_id: &str) -> RepositoryResult<()> { // 定义异步函数 delete_by_id_in_txn
        let txn = txn.downcast_ref::<DatabaseTransaction>().unwrap(); // 绑定变量 txn
        if let Some(o) = sea_out_order::Entity::find_by_id(order_id).one(txn).await.map_err(crate::repository::map_db_err)? { // 模式匹配条件分支
            let active: sea_out_order::ActiveModel = o.into(); // 绑定变量 active
            active.delete(txn).await.map_err(crate::repository::map_db_err)?;  // 在事务内执行 DELETE
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
