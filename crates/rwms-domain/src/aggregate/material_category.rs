// ============================================
// 物资分类领域实体
// DDD 聚合根（Aggregate Root）
// 简单 CRUD 实体，包含分类名称非空验证
// ============================================

use serde::ser::{Serialize, Serializer, SerializeStruct}; // 序列化支持
use crate::{DomainError, DomainResult}; // 领域错误类型

/// DDD 聚合根 - 物资分类领域实体
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct MaterialCategory { // 定义结构体 MaterialCategory
    category_id: i32,          // 分类编号（数据库自增主键）
    category_name: String,     // 分类名称（业务标识，唯一）
    remark: Option<String>,    // 备注（可选，自由文本）
} // 结束代码块

impl MaterialCategory { // 实现方法或特征
    /// 工厂方法：创建新分类
    /// category_id 设为 0（由数据库自增生成）
    pub fn new( // 定义公开函数 new
        category_name: String,   // 分类名称
        remark: Option<String>,  // 备注
    ) -> Self { // 执行语句
        Self { // 构造或分支 Self
            category_id: 0,      // 新记录 ID 由数据库生成
            category_name,       // 分类名称
            remark,              // 备注
        } // 结束代码块
    } // 结束代码块

    /// 从仓储重建分类（已有数据，不做额外校验）
    pub fn reconstitute( // 定义公开函数 reconstitute
        category_id: i32,        // 分类编号
        category_name: String,   // 分类名称
        remark: Option<String>,  // 备注
    ) -> Self { // 执行语句
        Self { // 构造或分支 Self
            category_id,         // 已有 ID
            category_name,       // 分类名称
            remark,              // 备注
        } // 结束代码块
    } // 结束代码块

    // === Getter 方法（只读访问，保持封装） ===

    /// 获取分类编号（只读）
    pub fn category_id(&self) -> i32 { // 定义公开函数 category_id
        self.category_id          // 自增主键
    } // 结束代码块

    /// 获取分类名称（只读）
    pub fn category_name(&self) -> &str { // 定义公开函数 category_name
        &self.category_name       // 分类名称
    } // 结束代码块

    /// 获取备注（只读）
    pub fn remark(&self) -> &Option<String> { // 定义公开函数 remark
        &self.remark              // 备注文本
    } // 结束代码块

    /// 更新分类信息（领域行为）
    /// 校验分类名称非空
    pub fn update( // 定义公开函数 update
        &mut self, // 执行语句
        category_name: String,   // 新分类名称
        remark: Option<String>,  // 新备注
    ) -> DomainResult<()> { // 执行语句
        if category_name.trim().is_empty() { // 分类名称不能为空
            return Err(DomainError::InvalidOperation("分类名称不能为空".to_string())); // 返回结果
        } // 结束代码块
        self.category_name = category_name; // 更新名称
        self.remark = remark;               // 更新备注
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

impl Serialize for MaterialCategory { // 实现方法或特征
    /// JSON 序列化：领域实体 → API 响应
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { // 定义函数 serialize
        let mut s = serializer.serialize_struct("MaterialCategory", 3)?; // 3 个字段
        s.serialize_field("category_id", &self.category_id)?;   // 分类编号
        s.serialize_field("category_name", &self.category_name)?; // 分类名称
        s.serialize_field("remark", &self.remark)?;             // 备注
        s.end() // 执行语句
    } // 结束代码块
} // 结束代码块
