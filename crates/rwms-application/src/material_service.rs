// ============================================
// 物资应用服务
// CRUD + 分类名称关联查询
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use rwms_domain::aggregate::material::Material; // 引入模块 rwms_domain::aggregate::material::Mat...
use rwms_domain::aggregate::unit::Unit; // 引入模块 rwms_domain::aggregate::unit::Unit
use rwms_domain::repository::{material_repo::MaterialRepository, category_repo::CategoryRepository}; // 引入模块 rwms_domain::repository::
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError
use crate::dto::input::material_input::{CreateMaterialRequest, UpdateMaterialRequest}; // 引入模块 crate::dto::input::material_input::
use crate::dto::output::material_output::MaterialListItem; // 引入模块 crate::dto::output::material_output::...

/// 物资应用服务
#[derive(Clone)] // 派生常用特征实现
pub struct MaterialApplicationService { // 定义结构体 MaterialApplicationService
    material_repo: Arc<dyn MaterialRepository>,  // 物资仓储（trait object）
    category_repo: Arc<dyn CategoryRepository>,  // 分类仓储（用于名称关联查询）
} // 结束代码块

impl MaterialApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储 trait object（由组合根注入）
    pub fn new(material_repo: Arc<dyn MaterialRepository>, category_repo: Arc<dyn CategoryRepository>) -> Self { // 定义公开函数 new
        Self { material_repo, category_repo } // 构造或分支 Self
    } // 结束代码块

    /// 分页查询物资列表（关联分类名称）
    pub async fn list_materials_with_category(&self, page: u64, page_size: u64) -> Result<Vec<MaterialListItem>, ServiceError> { // 定义公开异步函数 list_materials_with_category
        let materials = self.material_repo.list_paginated(page, page_size).await.map_err(ServiceError::from)?; // 绑定变量 materials
        let category_ids: Vec<i32> = materials.iter().map(|m| m.category_id()).collect(); // 绑定变量 category_ids
        let categories = self.get_category_names_by_ids(&category_ids).await?; // 绑定变量 categories

        let items: Vec<MaterialListItem> = materials.into_iter().map(|m| MaterialListItem { // 绑定变量 items
            material_id: m.material_id().to_string(), // 字段/参数 material_id
            material_name: m.material_name().to_string(), // 字段/参数 material_name
            category_id: m.category_id(), // 字段/参数 category_id
            category_name: categories.get(&m.category_id()).cloned().unwrap_or_default(), // 字段/参数 category_name
            unit: m.unit().to_string(), // 字段/参数 unit
            purchase_price: m.purchase_price(), // 字段/参数 purchase_price
            sell_price: m.sell_price(), // 字段/参数 sell_price
            total_stock: m.total_stock(), // 字段/参数 total_stock
            create_time: m.create_time().clone(), // 字段/参数 create_time
            update_time: m.update_time().clone(), // 字段/参数 update_time
        }).collect(); // 执行语句

        Ok(items) // 返回成功结果
    } // 结束代码块

    /// 根据ID查询单条物资（关联分类名称）
    pub async fn get_material_with_category(&self, material_id: &str) -> Result<Option<MaterialListItem>, ServiceError> { // 定义公开异步函数 get_material_with_category
        let m = self.material_repo.find_by_id(material_id).await.map_err(ServiceError::from)?; // 绑定变量 m
        match m { // 模式匹配分支
            Some(m) => { // 构造有值选项
                let category = self.category_repo.find_by_id(m.category_id()).await.map_err(ServiceError::from)?; // 绑定变量 category
                let category_name = category.map(|c| c.category_name().to_string()).unwrap_or_default(); // 绑定变量 category_name
                Ok(Some(MaterialListItem { // 返回成功结果
                    material_id: m.material_id().to_string(), // 字段/参数 material_id
                    material_name: m.material_name().to_string(), // 字段/参数 material_name
                    category_id: m.category_id(), // 字段/参数 category_id
                    category_name, // 传入或列举 category_name
                    unit: m.unit().to_string(), // 字段/参数 unit
                    purchase_price: m.purchase_price(), // 字段/参数 purchase_price
                    sell_price: m.sell_price(), // 字段/参数 sell_price
                    total_stock: m.total_stock(), // 字段/参数 total_stock
                    create_time: m.create_time().clone(), // 字段/参数 create_time
                    update_time: m.update_time().clone(), // 字段/参数 update_time
                })) // 执行语句
            } // 结束代码块
            None => Ok(None), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 新建物资
    pub async fn save_material(&self, payload: &CreateMaterialRequest) -> Result<(), ServiceError> { // 定义公开异步函数 save_material
        let unit = Unit::new(payload.unit.clone()).map_err(|e| ServiceError::Validation(e))?; // 绑定变量 unit
        let material = Material::new( // 绑定变量 material
            payload.material_id.clone(), // 执行语句
            payload.material_name.clone(), // 执行语句
            payload.category_id, // 执行语句
            unit, // 传入或列举 unit
            payload.purchase_price, // 执行语句
            payload.sell_price, // 执行语句
        ); // 执行语句
        self.material_repo.create(material).await.map_err(ServiceError::from)?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 更新物资
    pub async fn update_material(&self, payload: &UpdateMaterialRequest) -> Result<(), ServiceError> { // 定义公开异步函数 update_material
        let material = self.material_repo.find_by_id(&payload.material_id).await.map_err(ServiceError::from)?; // 绑定变量 material
        match material { // 模式匹配分支
            Some(mut m) => { // 构造有值选项
                let unit = Unit::new(payload.unit.clone()).map_err(|e| ServiceError::Validation(e))?; // 绑定变量 unit
                m.update( // 执行语句
                    payload.material_name.clone(), // 执行语句
                    payload.category_id, // 执行语句
                    unit, // 传入或列举 unit
                    payload.purchase_price, // 执行语句
                    payload.sell_price, // 执行语句
                )?; // 错误向上传播
                self.material_repo.update(m).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("物资不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 删除物资
    pub async fn delete_material(&self, material_id: &str) -> Result<(), ServiceError> { // 定义公开异步函数 delete_material
        let material = self.material_repo.find_by_id(material_id).await.map_err(ServiceError::from)?; // 绑定变量 material
        match material { // 模式匹配分支
            Some(_) => { // 构造有值选项
                self.material_repo.delete_by_id(material_id).await.map_err(ServiceError::from)?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("物资不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 批量查询分类名称（用于列表关联显示）
    pub(crate) async fn get_category_names_by_ids(&self, ids: &[i32]) -> Result<std::collections::HashMap<i32, String>, ServiceError> { // 定义公开异步函数 get_category_names_by_ids
        let categories = self.category_repo.find_by_ids(ids).await.map_err(ServiceError::from)?; // 绑定变量 categories
        Ok(categories.into_iter().map(|c| (c.category_id(), c.category_name().to_string())).collect()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
