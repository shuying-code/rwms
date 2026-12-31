use serde::Serialize; // 引入模块 serde::Serialize
use rwms_domain::aggregate::customer::Customer; // 引入模块 rwms_domain::aggregate::customer::Cus...

/// 客户响应 DTO
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct CustomerResponse { // 定义结构体 CustomerResponse
    pub customer_id: i32, // 字段/参数 customer_id
    pub customer_name: String, // 字段/参数 customer_name
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

impl From<Customer> for CustomerResponse { // 实现方法或特征
    fn from(c: Customer) -> Self { // 定义函数 from
        Self { // 构造或分支 Self
            customer_id: c.customer_id(), // 字段/参数 customer_id
            customer_name: c.customer_name().to_string(), // 字段/参数 customer_name
            contact: c.contact().as_ref().map(|v| v.as_str().to_string()), // 字段/参数 contact
            phone: c.phone().as_ref().map(|v| v.as_str().to_string()), // 字段/参数 phone
            remark: c.remark().clone(), // 字段/参数 remark
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
