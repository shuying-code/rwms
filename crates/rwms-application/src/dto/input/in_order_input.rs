use serde::Deserialize; // 引入模块 serde::Deserialize
use chrono::{DateTime, Utc}; // 引入模块 chrono::

use super::order_input::OrderItemRequest; // 引入模块 super::order_input::OrderItemRequest

/// 入库单明细项（类型别名）
pub type InOrderItemRequest = OrderItemRequest; // 定义类型别名 InOrderItemRequest

/// 创建入库单请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct CreateInOrderRequest { // 定义结构体 CreateInOrderRequest
    pub order_id: String, // 字段/参数 order_id
    pub warehouse_id: String, // 字段/参数 warehouse_id
    pub supplier_id: i32, // 字段/参数 supplier_id
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub purchase_time: DateTime<Utc>, // 字段/参数 purchase_time
    pub remark: Option<String>, // 字段/参数 remark
    pub items: Vec<InOrderItemRequest>, // 字段/参数 items
} // 结束代码块
