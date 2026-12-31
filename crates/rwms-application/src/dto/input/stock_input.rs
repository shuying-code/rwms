use serde::Deserialize; // 引入模块 serde::Deserialize
use chrono::{DateTime, Utc}; // 引入模块 chrono::

use crate::dto::common::{default_page_index, default_page_size}; // 引入模块 crate::dto::common::

/// 库存查询参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct StockQuery { // 定义结构体 StockQuery
    pub material_code: Option<String>, // 字段/参数 material_code
    #[allow(dead_code)] // 忽略指定编译警告
    pub material_name: Option<String>, // 字段/参数 material_name
    #[allow(dead_code)] // 忽略指定编译警告
    pub category_id: Option<i32>, // 字段/参数 category_id
    pub warehouse_id: Option<String>, // 字段/参数 warehouse_id
    pub start_date: Option<DateTime<Utc>>, // 字段/参数 start_date
    pub end_date: Option<DateTime<Utc>>, // 字段/参数 end_date
    #[serde(default = "default_page_index")] // 序列化/反序列化属性
    pub page_index: i32, // 字段/参数 page_index
    #[serde(default = "default_page_size")] // 序列化/反序列化属性
    pub page_size: i32, // 字段/参数 page_size
} // 结束代码块
