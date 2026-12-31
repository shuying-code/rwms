// ============================================
// 物资分类应用服务
// 标准 CRUD，无复杂业务逻辑
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use rwms_domain::aggregate::material_category::MaterialCategory; // 引入模块 rwms_domain::aggregate::material_cate...
use rwms_domain::repository::category_repo::CategoryRepository; // 引入模块 rwms_domain::repository::category_rep...
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError

/// 物资分类应用服务
#[derive(Clone)] // 派生常用特征实现
pub struct CategoryApplicationService { // 定义结构体 CategoryApplicationService
    repo: Arc<dyn CategoryRepository>,         // 分类仓储（trait object）
} // 结束代码块

impl CategoryApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储 trait object（由组合根注入）
    pub fn new(repo: Arc<dyn CategoryRepository>) -> Self { // 定义公开函数 new
        Self { repo } // 构造或分支 Self
    } // 结束代码块

    /// 分页查询分类列表
    pub async fn list_categories_paginated(&self, page: u64, page_size: u64) -> Result<Vec<MaterialCategory>, ServiceError> { // 定义公开异步函数 list_categories_paginated
        self.repo.list_paginated(page, page_size).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 根据ID查询单条分类
    pub async fn get_category_by_id(&self, category_id: i32) -> Result<Option<MaterialCategory>, ServiceError> { // 定义公开异步函数 get_category_by_id
        self.repo.find_by_id(category_id).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    /// 新建分类
    pub async fn save_category(&self, category_name: String, remark: Option<String>) -> Result<(), ServiceError> { // 定义公开异步函数 save_category
        let category = MaterialCategory::new(category_name, remark); // 绑定变量 category
        self.repo.create(category).await.map_err(ServiceError::from)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 更新分类
    pub async fn update_category(&self, category_id: i32, category_name: String, remark: Option<String>) -> Result<(), ServiceError> { // 定义公开异步函数 update_category
        let existing = self.get_category_by_id(category_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(mut c) => { // 构造有值选项
                c.update(category_name, remark)?; // 错误向上传播
                self.repo.update(c).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("分类不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 删除分类
    pub async fn delete_category(&self, category_id: i32) -> Result<(), ServiceError> { // 定义公开异步函数 delete_category
        let existing = self.get_category_by_id(category_id).await?; // 绑定变量 existing
        match existing { // 模式匹配分支
            Some(_) => { // 构造有值选项
                self.repo.delete_by_id(category_id).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("分类不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 统计分类总数
    #[allow(dead_code)] // 忽略指定编译警告
    pub async fn get_total_count(&self) -> Result<u64, ServiceError> { // 定义公开异步函数 get_total_count
        self.repo.count().await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块
} // 结束代码块
