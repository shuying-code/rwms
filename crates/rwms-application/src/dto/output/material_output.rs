use serde::Serialize; // 引入模块 serde::Serialize
use rust_decimal::Decimal; // 引入模块 rust_decimal::Decimal
use chrono::{DateTime, Utc}; // 引入模块 chrono::
type DateTimeUtc = DateTime<Utc>; // 定义类型别名 DateTimeUtc

/// 物资列表项（含分类名称）
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct MaterialListItem { // 定义结构体 MaterialListItem
    pub material_id: String, // 字段/参数 material_id
    pub material_name: String, // 字段/参数 material_name
    pub category_id: i32, // 字段/参数 category_id
    pub category_name: String, // 字段/参数 category_name
    pub unit: String, // 字段/参数 unit
    pub purchase_price: Decimal, // 字段/参数 purchase_price
    pub sell_price: Decimal, // 字段/参数 sell_price
    pub total_stock: Option<i32>, // 字段/参数 total_stock
    pub create_time: Option<DateTimeUtc>, // 字段/参数 create_time
    pub update_time: Option<DateTimeUtc>, // 字段/参数 update_time
} // 结束代码块
