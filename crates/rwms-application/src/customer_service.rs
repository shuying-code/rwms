// ============================================
// 客户应用服务
// 标准 CRUD，无复杂业务逻辑
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use rwms_domain::aggregate::customer::Customer; // 引入模块 rwms_domain::aggregate::customer::Cus...
use rwms_domain::aggregate::contact::Contact; // 引入模块 rwms_domain::aggregate::contact::Contact
use rwms_domain::aggregate::phone::Phone; // 引入模块 rwms_domain::aggregate::phone::Phone
use rwms_domain::repository::customer_repo::CustomerRepository; // 引入模块 rwms_domain::repository::customer_rep...
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError

/// 客户应用服务
#[derive(Clone)] // 派生常用特征实现
pub struct CustomerApplicationService { // 定义结构体 CustomerApplicationService
    repo: Arc<dyn CustomerRepository>,         // 客户仓储（trait object）
} // 结束代码块

impl CustomerApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储 trait object（由组合根注入）
    pub fn new(repo: Arc<dyn CustomerRepository>) -> Self { // 定义公开函数 new
        Self { repo } // 构造或分支 Self
    } // 结束代码块

    /// 分页查询客户列表
    pub async fn list_customers_paginated(&self, page: u64, page_size: u64) -> Result<Vec<Customer>, ServiceError> { // 定义公开异步函数 list_customers_paginated
        self.repo.list_paginated(page, page_size).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 根据ID查询单条客户
    pub async fn get_customer_by_id(&self, customer_id: i32) -> Result<Option<Customer>, ServiceError> { // 定义公开异步函数 get_customer_by_id
        self.repo.find_by_id(customer_id).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 新建客户
    pub async fn save_customer(&self, customer_name: String, contact: Option<String>, phone: Option<String>, remark: Option<String>) -> Result<(), ServiceError> { // 定义公开异步函数 save_customer
        let contact_vo = contact.map(|s| Contact::new(s).unwrap()); // 绑定变量 contact_vo
        let phone_vo = phone.map(|s| Phone::new(s).unwrap()); // 绑定变量 phone_vo
        let customer = Customer::new(customer_name, contact_vo, phone_vo, remark); // 绑定变量 customer
        self.repo.create(customer).await.map_err(ServiceError::from)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 更新客户
    pub async fn update_customer(&self, customer_id: i32, customer_name: String, contact: Option<String>, phone: Option<String>, remark: Option<String>) -> Result<(), ServiceError> { // 定义公开异步函数 update_customer
        let existing = self.get_customer_by_id(customer_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(mut c) => { // 构造有值选项
                let contact_vo = contact.map(|s| Contact::new(s).unwrap()); // 绑定变量 contact_vo
                let phone_vo = phone.map(|s| Phone::new(s).unwrap()); // 绑定变量 phone_vo
                c.update(customer_name, contact_vo, phone_vo, remark)?; // 错误向上传播
                self.repo.update(c).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("客户不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 删除客户
    pub async fn delete_customer(&self, customer_id: i32) -> Result<(), ServiceError> { // 定义公开异步函数 delete_customer
        let existing = self.get_customer_by_id(customer_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(_) => { // 构造有值选项
                self.repo.delete_by_id(customer_id).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("客户不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 统计客户总数
    #[allow(dead_code)] // 忽略指定编译警告
    pub async fn get_total_count(&self) -> Result<u64, ServiceError> { // 定义公开异步函数 get_total_count
        self.repo.count().await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块
} // 结束代码块
