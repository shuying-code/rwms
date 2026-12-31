use chrono::{DateTime, Utc}; // 引入模块 chrono::
type DateTimeUtc = DateTime<Utc>; // 定义类型别名 DateTimeUtc

/// 库存列表项（含物资名称、仓库名称）
#[derive(Debug, serde::Serialize)] // 派生常用特征实现
pub struct StockListItem { // 定义结构体 StockListItem
    pub stock_id: i32, // 字段/参数 stock_id
    pub material_id: String, // 字段/参数 material_id
    pub material_name: String, // 字段/参数 material_name
    pub warehouse_id: String, // 字段/参数 warehouse_id
    pub warehouse_name: String, // 字段/参数 warehouse_name
    pub stock_num: i32, // 字段/参数 stock_num
    pub in_time: Option<DateTimeUtc>, // 字段/参数 in_time
    pub update_time: Option<DateTimeUtc>, // 字段/参数 update_time
} // 结束代码块
