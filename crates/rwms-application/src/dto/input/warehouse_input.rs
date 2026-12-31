use serde::Deserialize; // 引入模块 serde::Deserialize

/// 创建仓库请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct CreateWarehouseRequest { // 定义结构体 CreateWarehouseRequest
    pub warehouse_code: String, // 字段/参数 warehouse_code
    pub manager: Option<String>, // 字段/参数 manager
    pub max_space: i32, // 字段/参数 max_space
    pub remain_space: i32, // 字段/参数 remain_space
} // 结束代码块

/// 更新仓库请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct UpdateWarehouseRequest { // 定义结构体 UpdateWarehouseRequest
    pub warehouse_id: String, // 字段/参数 warehouse_id
    pub warehouse_code: String, // 字段/参数 warehouse_code
    pub manager: Option<String>, // 字段/参数 manager
    pub max_space: i32, // 字段/参数 max_space
} // 结束代码块
