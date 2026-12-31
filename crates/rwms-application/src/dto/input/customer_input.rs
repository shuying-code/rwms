use serde::Deserialize; // 引入模块 serde::Deserialize

/// 创建客户请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct CreateCustomerRequest { // 定义结构体 CreateCustomerRequest
    pub customer_name: String, // 字段/参数 customer_name
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

/// 更新客户请求参数
#[derive(Debug, Deserialize)] // 派生常用特征实现
pub struct UpdateCustomerRequest { // 定义结构体 UpdateCustomerRequest
    pub customer_id: i32, // 字段/参数 customer_id
    pub customer_name: String, // 字段/参数 customer_name
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块
