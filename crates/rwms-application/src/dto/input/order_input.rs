use serde::{Deserialize, Serialize}; // 引入模块 serde::
use rust_decimal::Decimal; // 引入模块 rust_decimal::Decimal

/// 订单明细项（入库/出库通用）
#[derive(Debug, Deserialize, Serialize)] // 派生常用特征实现
pub struct OrderItemRequest { // 定义结构体 OrderItemRequest
    pub material_id: String, // 字段/参数 material_id
    pub num: i32, // 字段/参数 num
    pub purchase_price: Decimal, // 字段/参数 purchase_price
    pub sell_price: Decimal, // 字段/参数 sell_price
} // 结束代码块

/// 审核订单请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct AuditOrderRequest { // 定义结构体 AuditOrderRequest
    pub order_id: String, // 字段/参数 order_id
    pub order_status: String, // 字段/参数 order_status
} // 结束代码块
