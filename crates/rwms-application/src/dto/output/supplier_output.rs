use serde::Serialize; // 引入模块 serde::Serialize
use rwms_domain::aggregate::supplier::Supplier; // 引入模块 rwms_domain::aggregate::supplier::Sup...

/// 供应商响应 DTO
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct SupplierResponse { // 定义结构体 SupplierResponse
    pub supplier_id: i32, // 字段/参数 supplier_id
    pub supplier_name: String, // 字段/参数 supplier_name
    pub contact: Option<String>, // 字段/参数 contact
    pub phone: Option<String>, // 字段/参数 phone
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

impl From<Supplier> for SupplierResponse { // 实现方法或特征
    fn from(s: Supplier) -> Self { // 定义函数 from
        Self { // 构造或分支 Self
            supplier_id: s.supplier_id(), // 字段/参数 supplier_id
            supplier_name: s.supplier_name().to_string(), // 字段/参数 supplier_name
            contact: s.contact().as_ref().map(|v| v.as_str().to_string()), // 字段/参数 contact
            phone: s.phone().as_ref().map(|v| v.as_str().to_string()), // 字段/参数 phone
            remark: s.remark().clone(), // 字段/参数 remark
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
