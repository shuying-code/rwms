use serde::Serialize; // 引入模块 serde::Serialize
use rwms_domain::aggregate::material_category::MaterialCategory; // 引入模块 rwms_domain::aggregate::material_cate...

/// 物资分类响应 DTO
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct CategoryResponse { // 定义结构体 CategoryResponse
    pub category_id: i32, // 字段/参数 category_id
    pub category_name: String, // 字段/参数 category_name
    pub remark: Option<String>, // 字段/参数 remark
} // 结束代码块

impl From<MaterialCategory> for CategoryResponse { // 实现方法或特征
    fn from(c: MaterialCategory) -> Self { // 定义函数 from
        Self { // 构造或分支 Self
            category_id: c.category_id(), // 字段/参数 category_id
            category_name: c.category_name().to_string(), // 字段/参数 category_name
            remark: c.remark().clone(), // 字段/参数 remark
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
