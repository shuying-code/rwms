// ============================================
// 出库单实体
// 对应数据库表: out_order
// 描述: 记录物资出库的订单信息
// ============================================

// 导入 SeaORM 框架核心类型，包含 EntityTrait、DeriveEntityModel、ActiveModelBehavior、DateTimeUtc 等
use sea_orm::entity::prelude::*; // 引入模块 sea_orm::entity::prelude::*
// 导入 serde 序列化/反序列化 trait，用于 JSON 交互
use serde::{Deserialize, Serialize}; // 引入模块 serde::

/// 出库单实体模型
///
/// # 字段说明
/// * `order_id` - 出库单号（主键，业务生成）
/// * `warehouse_id` - 仓库编号（关联仓库表）
/// * `customer_id` - 客户ID（关联客户表）
/// * `operator_id` - 操作人ID（关联用户表）
/// * `contact` - 联系人
/// * `phone` - 联系电话
/// * `order_status` - 订单状态（待审核/审核通过/审核不通过）
/// * `order_type` - 订单类型（出库）
/// * `out_time` - 出库时间
/// * `complete_time` - 完成时间（审核时间）
/// * `remark` - 备注
// Clone - 支持克隆，便于在多处使用同一出库单数据
// Debug - 支持调试输出，方便日志打印
// PartialEq - 支持相等比较，用于测试断言
// DeriveEntityModel - SeaORM 宏，自动生成 Entity、Column、PrimaryKey 等关联类型
// Serialize - 支持 serde 序列化，可将结构体转为 JSON 等格式
// Deserialize - 支持 serde 反序列化，可将 JSON 等格式解析为结构体
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)] // 派生常用特征实现
// 指定该实体映射到数据库中的 "out_order" 表
#[sea_orm(table_name = "out_order")] // ORM 实体映射属性
pub struct Model { // 定义结构体 Model
    /// 出库单号（主键，业务生成，如：OUT202401010001）
    // primary_key - 标记此字段为主键
    // auto_increment = false - 主键不由数据库自增，而是由业务层生成（如按规则拼接单号）
    #[sea_orm(primary_key, auto_increment = false)] // ORM 实体映射属性
    // String 类型对应数据库中的 VARCHAR，存储出库单号（业务主键）
    pub order_id: String, // 字段/参数 order_id
    /// 仓库编号（关联仓库表）
    // String 类型，存储来源仓库的编号，逻辑外键关联 warehouse 表的 warehouse_id
    pub warehouse_id: String, // 字段/参数 warehouse_id
    /// 客户ID（关联客户表）
    // i32 类型，存储客户ID，逻辑外键关联 customer 表的 customer_id
    // 出库单面向客户，与入库单面向供应商形成对照
    pub customer_id: i32, // 字段/参数 customer_id
    /// 操作人ID（关联用户表）
    // String 类型，存储操作人ID，逻辑外键关联 sys_user 表的 user_id
    pub operator_id: String, // 字段/参数 operator_id
    /// 联系人
    // Option<String> 对应数据库中的 VARCHAR NULLABLE，联系人可为空
    pub contact: Option<String>, // 字段/参数 contact
    /// 联系电话
    // Option<String> 对应数据库中的 VARCHAR NULLABLE，联系电话可为空
    pub phone: Option<String>, // 字段/参数 phone
    /// 订单状态（待审核/审核通过/审核不通过）
    // String 类型，存储订单当前审核状态，必填字段
    // 典型值："待审核"、"审核通过"、"审核不通过"
    pub order_status: String, // 字段/参数 order_status
    /// 订单类型（出库）
    // Option<String> 对应数据库中的 VARCHAR NULLABLE，订单类型可为空
    // 典型值："出库"，预留字段便于扩展其他出库类型
    pub order_type: Option<String>, // 字段/参数 order_type
    /// 出库时间
    // Option<DateTimeUtc> 对应数据库中的 TIMESTAMP NULLABLE，存储出库发生的时间
    // DateTimeUtc 是 SeaORM 提供的 UTC 时区日期时间类型
    pub out_time: Option<DateTimeUtc>, // 字段/参数 out_time
    /// 完成时间（审核时间）
    // Option<DateTimeUtc> 对应数据库中的 TIMESTAMP NULLABLE，存储审核完成的时间
    // 出库单审核通过或拒绝时记录该时间
    pub complete_time: Option<DateTimeUtc>, // 字段/参数 complete_time
    /// 备注
    // Option<String> 对应数据库中的 VARCHAR NULLABLE，备注信息可为空
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

/// 实体关系定义（当前无关联关系）
// Copy - 支持按位复制（枚举体型）
// Clone - 支持克隆
// Debug - 支持调试输出
// EnumIter - SeaORM 宏，生成枚举迭代器
// DeriveRelation - SeaORM 宏，自动生成 RelationTrait 实现
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)] // 派生常用特征实现
// 空枚举表示该实体当前没有定义与其他实体的关联关系
// 虽然逻辑上关联了 warehouse、customer、sys_user 等表，但 SeaORM 层面未声明外键关系
pub enum Relation {} // 定义枚举 Relation

/// ActiveModel 行为实现
// ActiveModelBehavior 是 SeaORM 的 trait，为空实现（默认行为）
// 提供 insert()、update()、delete() 等数据库操作方法的基础支持
impl ActiveModelBehavior for ActiveModel {} // 实现方法或特征
