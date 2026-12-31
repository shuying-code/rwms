use serde::Deserialize; // 引入模块 serde::Deserialize
use rust_decimal::Decimal; // 引入模块 rust_decimal::Decimal

/// 创建物资请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct CreateMaterialRequest { // 定义结构体 CreateMaterialRequest
    pub material_id: String, // 字段/参数 material_id
    pub material_name: String, // 字段/参数 material_name
    pub category_id: i32, // 字段/参数 category_id
    pub unit: String, // 字段/参数 unit
    pub purchase_price: Decimal, // 字段/参数 purchase_price
    pub sell_price: Decimal, // 字段/参数 sell_price
} // 结束代码块

/// 更新物资请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct UpdateMaterialRequest { // 定义结构体 UpdateMaterialRequest
    pub material_id: String, // 字段/参数 material_id
    pub material_name: String, // 字段/参数 material_name
    pub category_id: i32, // 字段/参数 category_id
    pub unit: String, // 字段/参数 unit
    pub purchase_price: Decimal, // 字段/参数 purchase_price
    pub sell_price: Decimal, // 字段/参数 sell_price
} // 结束代码块
