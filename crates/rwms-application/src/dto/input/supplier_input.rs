use serde::Deserialize; // 引入模块 serde::Deserialize

/// 创建供应商请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct CreateSupplierRequest { // 定义结构体 CreateSupplierRequest
    pub supplier_name: String, // 字段/参数 supplier_name
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

/// 更新供应商请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct UpdateSupplierRequest { // 定义结构体 UpdateSupplierRequest
    pub supplier_id: i32, // 字段/参数 supplier_id
    pub supplier_name: String, // 字段/参数 supplier_name
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块
