// ============================================
// 供应商应用服务
// 标准 CRUD，无复杂业务逻辑
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use rwms_domain::aggregate::supplier::Supplier; // 引入模块 rwms_domain::aggregate::supplier::Sup...
use rwms_domain::aggregate::contact::Contact; // 引入模块 rwms_domain::aggregate::contact::Contact
use rwms_domain::aggregate::phone::Phone; // 引入模块 rwms_domain::aggregate::phone::Phone
use rwms_domain::repository::supplier_repo::SupplierRepository; // 引入模块 rwms_domain::repository::supplier_rep...
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError

/// 供应商应用服务
#[derive(Clone)] // 派生常用特征实现
pub struct SupplierApplicationService { // 定义结构体 SupplierApplicationService
    repo: Arc<dyn SupplierRepository>,         // 供应商仓储（trait object）
} // 结束代码块

impl SupplierApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储 trait object（由组合根注入）
    pub fn new(repo: Arc<dyn SupplierRepository>) -> Self { // 定义公开函数 new
        Self { repo } // 构造或分支 Self
    } // 结束代码块

    /// 分页查询供应商列表
    pub async fn list_suppliers_paginated(&self, page: u64, page_size: u64) -> Result<Vec<Supplier>, ServiceError> { // 定义公开异步函数 list_suppliers_paginated
        self.repo.list_paginated(page, page_size).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 根据ID查询单条供应商
    pub async fn get_supplier_by_id(&self, supplier_id: i32) -> Result<Option<Supplier>, ServiceError> { // 定义公开异步函数 get_supplier_by_id
        self.repo.find_by_id(supplier_id).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 新建供应商
    pub async fn save_supplier(&self, supplier_name: String, contact: Option<String>, phone: Option<String>, remark: Option<String>) -> Result<(), ServiceError> { // 定义公开异步函数 save_supplier
        let contact_vo = contact.map(|s| Contact::new(s).unwrap()); // 绑定变量 contact_vo
        let phone_vo = phone.map(|s| Phone::new(s).unwrap()); // 绑定变量 phone_vo
        let supplier = Supplier::new(supplier_name, contact_vo, phone_vo, remark); // 绑定变量 supplier
        self.repo.create(supplier).await.map_err(ServiceError::from)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 更新供应商
    pub async fn update_supplier(&self, supplier_id: i32, supplier_name: String, contact: Option<String>, phone: Option<String>, remark: Option<String>) -> Result<(), ServiceError> { // 定义公开异步函数 update_supplier
        let existing = self.get_supplier_by_id(supplier_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(mut s) => { // 构造有值选项
                let contact_vo = contact.map(|s| Contact::new(s).unwrap()); // 绑定变量 contact_vo
                let phone_vo = phone.map(|s| Phone::new(s).unwrap()); // 绑定变量 phone_vo
                s.update(supplier_name, contact_vo, phone_vo, remark)?; // 错误向上传播
                self.repo.update(s).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("供应商不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 删除供应商
    pub async fn delete_supplier(&self, supplier_id: i32) -> Result<(), ServiceError> { // 定义公开异步函数 delete_supplier
        let existing = self.get_supplier_by_id(supplier_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(_) => { // 构造有值选项
                self.repo.delete_by_id(supplier_id).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("供应商不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 统计供应商总数
    #[allow(dead_code)] // 忽略指定编译警告
    pub async fn get_total_count(&self) -> Result<u64, ServiceError> { // 定义公开异步函数 get_total_count
        self.repo.count().await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块
} // 结束代码块
