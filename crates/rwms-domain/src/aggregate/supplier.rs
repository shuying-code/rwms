// ============================================
// 供应商领域实体
// DDD 聚合根（Aggregate Root）
// 简单 CRUD 实体，包含名称非空验证
// ============================================

use serde::ser::{Serialize, Serializer, SerializeStruct}; // 序列化支持
use crate::{DomainError, DomainResult}; // 领域错误类型
use super::contact::Contact; // 联系人值对象
use super::phone::Phone; // 电话号码值对象

/// DDD 聚合根 - 供应商领域实体
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct Supplier { // 定义结构体 Supplier
    supplier_id: i32,          // 供应商编号（数据库自增主键）
    supplier_name: String,     // 供应商名称（业务标识）
    contact: Option<Contact>,  // 联系人（值对象，可选）
    phone: Option<Phone>,      // 联系电话（值对象，可选）
    remark: Option<String>,    // 备注（可选，自由文本）
} // 结束代码块

impl Supplier { // 实现方法或特征
    /// 工厂方法：创建新供应商
    /// supplier_id 设为 0（由数据库自增生成）
    pub fn new( // 定义公开函数 new
        supplier_name: String,    // 供应商名称
        contact: Option<Contact>, // 联系人（值对象）
        phone: Option<Phone>,     // 联系电话（值对象）
        remark: Option<String>,   // 备注
    ) -> Self { // 执行语句
        Self { // 构造或分支 Self
            supplier_id: 0,       // 新记录 ID 由数据库生成
            supplier_name,        // 供应商名称
            contact,              // 联系人
            phone,                // 联系电话
            remark,               // 备注
        } // 结束代码块
    } // 结束代码块

    /// 从仓储重建供应商（已有数据，不做额外校验）
    pub fn reconstitute( // 定义公开函数 reconstitute
        supplier_id: i32,         // 供应商编号
        supplier_name: String,    // 供应商名称
        contact: Option<Contact>, // 联系人
        phone: Option<Phone>,     // 联系电话
        remark: Option<String>,   // 备注
    ) -> Self { // 执行语句
        Self { // 构造或分支 Self
            supplier_id,          // 已有 ID
            supplier_name,        // 供应商名称
            contact,              // 联系人
            phone,                // 联系电话
            remark,               // 备注
        } // 结束代码块
    } // 结束代码块

    // === Getter 方法（只读访问，保持封装） ===

    /// 获取供应商编号（只读）
    pub fn supplier_id(&self) -> i32 { // 定义公开函数 supplier_id
        self.supplier_id           // 自增主键
    } // 结束代码块

    /// 获取供应商名称（只读）
    pub fn supplier_name(&self) -> &str { // 定义公开函数 supplier_name
        &self.supplier_name        // 供应商名称
    } // 结束代码块

    /// 获取联系人（只读）
    pub fn contact(&self) -> &Option<Contact> { // 定义公开函数 contact
        &self.contact              // 联系人值对象（可能为空）
    } // 结束代码块

    /// 获取联系电话（只读）
    pub fn phone(&self) -> &Option<Phone> { // 定义公开函数 phone
        &self.phone                // 电话号码值对象（可能为空）
    } // 结束代码块

    /// 获取备注（只读）
    pub fn remark(&self) -> &Option<String> { // 定义公开函数 remark
        &self.remark               // 备注文本（可能为空）
    } // 结束代码块

    /// 更新供应商信息（领域行为）
    /// 校验名称非空
    pub fn update( // 定义公开函数 update
        &mut self, // 执行语句
        supplier_name: String,    // 新供应商名称
        contact: Option<Contact>, // 新联系人
        phone: Option<Phone>,     // 新联系电话
        remark: Option<String>,   // 新备注
    ) -> DomainResult<()> { // 执行语句
        if supplier_name.trim().is_empty() { // 名称不能为空
            return Err(DomainError::InvalidOperation("供应商名称不能为空".to_string())); // 返回结果
        } // 结束代码块
        self.supplier_name = supplier_name; // 更新名称
        self.contact = contact;             // 更新联系人
        self.phone = phone;                 // 更新电话
        self.remark = remark;               // 更新备注
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

impl Serialize for Supplier { // 实现方法或特征
    /// JSON 序列化：领域实体 → API 响应
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { // 定义函数 serialize
        let mut s = serializer.serialize_struct("Supplier", 5)?; // 5 个字段
        s.serialize_field("supplier_id", &self.supplier_id)?;   // 供应商编号
        s.serialize_field("supplier_name", &self.supplier_name)?; // 供应商名称
        s.serialize_field("contact", &self.contact)?;           // 联系人
        s.serialize_field("phone", &self.phone)?;               // 联系电话
        s.serialize_field("remark", &self.remark)?;             // 备注
        s.end() // 执行语句
    } // 结束代码块
} // 结束代码块
