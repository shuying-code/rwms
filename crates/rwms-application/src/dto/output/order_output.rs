use serde::Serialize; // 引入模块 serde::Serialize
use rust_decimal::Decimal; // 引入模块 rust_decimal::Decimal

/// 订单详情响应（含嵌入的明细列表，入库/出库通用）
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct OrderDetail<T, I> { // 定义结构体 OrderDetail
    #[serde(flatten)] // 序列化/反序列化属性
    pub order: T, // 字段/参数 order
    pub items: Vec<I>, // 字段/参数 items
} // 结束代码块

/// 订单明细（带物资名称，入库/出库通用）
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct OrderItemWithMaterial { // 定义结构体 OrderItemWithMaterial
    pub item_id: i32, // 字段/参数 item_id
    pub order_id: String, // 字段/参数 order_id
    pub material_id: String, // 字段/参数 material_id
    pub material_name: String, // 字段/参数 material_name
    pub num: i32, // 字段/参数 num
    pub purchase_price: Decimal, // 字段/参数 purchase_price
    pub sell_price: Decimal, // 字段/参数 sell_price
    pub total_amount: Option<Decimal>, // 字段/参数 total_amount
} // 结束代码块
