use serde::Deserialize; // 引入模块 serde::Deserialize
use chrono::{DateTime, Utc}; // 引入模块 chrono::

use super::order_input::OrderItemRequest; // 引入模块 super::order_input::OrderItemRequest

/// 出库单明细项（类型别名）
pub type OutOrderItemRequest = OrderItemRequest; // 定义类型别名 OutOrderItemRequest

/// 创建出库单请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct CreateOutOrderRequest { // 定义结构体 CreateOutOrderRequest
    pub order_id: String, // 字段/参数 order_id
    pub warehouse_id: String, // 字段/参数 warehouse_id
    pub customer_id: i32, // 字段/参数 customer_id
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub out_time: DateTime<Utc>, // 字段/参数 out_time
    pub remark: Option<String>, // 字段/参数 remark
    pub items: Vec<OutOrderItemRequest>, // 字段/参数 items
} // 结束代码块
