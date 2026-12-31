use serde::Serialize; // 引入模块 serde::Serialize
use chrono::{DateTime, Utc}; // 引入模块 chrono::
type DateTimeUtc = DateTime<Utc>; // 定义类型别名 DateTimeUtc
use rust_decimal::Decimal; // 引入模块 rust_decimal::Decimal

use super::order_output::{OrderDetail, OrderItemWithMaterial}; // 引入模块 super::order_output::

/// 出库单明细（带物资名称，类型别名）
pub type OutOrderItemWithMaterial = OrderItemWithMaterial; // 定义类型别名 OutOrderItemWithMaterial

/// 出库单列表项（含客户名称、仓库名称、操作人用户名）
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct OutOrderListItem { // 定义结构体 OutOrderListItem
    pub order_id: String, // 字段/参数 order_id
    pub warehouse_id: String, // 字段/参数 warehouse_id
    pub warehouse_name: String, // 字段/参数 warehouse_name
    pub customer_id: i32, // 字段/参数 customer_id
    pub customer_name: String, // 字段/参数 customer_name
    pub operator_id: String, // 字段/参数 operator_id
    pub operator: String, // 字段/参数 operator
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub order_status: String, // 字段/参数 order_status
    pub order_type: Option<String>, // 字段/参数 order_type
    pub out_time: Option<DateTimeUtc>, // 字段/参数 out_time
    pub complete_time: Option<DateTimeUtc>, // 字段/参数 complete_time
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

/// 出库单详情项（含明细及关联名称）
pub type OutOrderDetailItem = OrderDetail<OutOrderListItem, OutOrderItemWithMaterial>; // 定义类型别名 OutOrderDetailItem

/// 出库单明细响应 DTO
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct OutOrderItemResponse { // 定义结构体 OutOrderItemResponse
    pub item_id: i32, // 字段/参数 item_id
    pub order_id: String, // 字段/参数 order_id
    pub material_id: String, // 字段/参数 material_id
    pub num: i32, // 字段/参数 num
    pub purchase_price: Decimal, // 字段/参数 purchase_price
    pub sell_price: Decimal, // 字段/参数 sell_price
    pub total_amount: Option<Decimal>, // 字段/参数 total_amount
} // 结束代码块

impl From<rwms_domain::aggregate::out_order_item::OutOrderItem> for OutOrderItemResponse { // 实现方法或特征
    fn from(i: rwms_domain::aggregate::out_order_item::OutOrderItem) -> Self { // 定义函数 from
        Self { // 构造或分支 Self
            item_id: i.item_id(), // 字段/参数 item_id
            order_id: i.order_id().to_string(), // 字段/参数 order_id
            material_id: i.material_id().to_string(), // 字段/参数 material_id
            num: i.num(), // 字段/参数 num
            purchase_price: i.purchase_price(), // 字段/参数 purchase_price
            sell_price: i.sell_price(), // 字段/参数 sell_price
            total_amount: i.total_amount(), // 字段/参数 total_amount
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
