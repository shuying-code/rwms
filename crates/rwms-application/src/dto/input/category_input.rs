use serde::Deserialize; // 引入模块 serde::Deserialize

/// 创建分类请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct CreateCategoryRequest { // 定义结构体 CreateCategoryRequest
    pub category_name: String, // 字段/参数 category_name
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

/// 更新分类请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct UpdateCategoryRequest { // 定义结构体 UpdateCategoryRequest
    pub category_id: i32, // 字段/参数 category_id
    pub category_name: String, // 字段/参数 category_name
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块
