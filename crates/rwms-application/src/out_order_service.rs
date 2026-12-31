// ============================================
// 出库单应用服务
// 使用领域实体 approve/reject、OutOrderDomainService
// ============================================

use std::sync::Arc; // 引入模块 std::sync::Arc
use rwms_domain::aggregate::out_order::OutOrder; // 引入模块 rwms_domain::aggregate::out_order::Ou...
use rwms_domain::aggregate::out_order_item::OutOrderItem; // 引入模块 rwms_domain::aggregate::out_order_ite...
use rwms_domain::aggregate::order_status::OrderStatus; // 引入模块 rwms_domain::aggregate::order_status:...
use rwms_domain::aggregate::contact::Contact; // 引入模块 rwms_domain::aggregate::contact::Contact
use rwms_domain::aggregate::phone::Phone; // 引入模块 rwms_domain::aggregate::phone::Phone
use rwms_domain::domain_service::out_order_domain_service::OutOrderDomainService; // 引入模块 rwms_domain::domain_service::out_orde...
use rwms_domain::repository::{ // 引入模块 rwms_domain::repository::
    out_order_repo::OutOrderRepository, out_order_item_repo::OutOrderItemRepository, // 字段/参数 out_order_repo
    stock_repo::StockRepository, customer_repo::CustomerRepository, // 字段/参数 stock_repo
    warehouse_repo::WarehouseRepository, user_repo::UserRepository, // 字段/参数 warehouse_repo
    material_repo::MaterialRepository, TransactionFactory, // 字段/参数 material_repo
}; // 结束代码块
use crate::error::ServiceError; // 引入模块 crate::error::ServiceError
use crate::dto::input::order_input::AuditOrderRequest; // 引入模块 crate::dto::input::order_input::Audit...
use crate::dto::input::out_order_input::CreateOutOrderRequest; // 引入模块 crate::dto::input::out_order_input::C...
use crate::dto::output::out_order_output::{OutOrderListItem, OutOrderDetailItem, OutOrderItemWithMaterial}; // 引入模块 crate::dto::output::out_order_output::

/// 出库单应用服务（事务编排 + 名称关联查询）
#[derive(Clone)] // 派生常用特征实现
pub struct OutOrderApplicationService { // 定义结构体 OutOrderApplicationService
    transaction_factory: Arc<dyn TransactionFactory>,      // 事务工厂（Domain 层抽象）
    out_order_repo: Arc<dyn OutOrderRepository>,          // 出库单仓储
    out_order_item_repo: Arc<dyn OutOrderItemRepository>,  // 出库单明细仓储
    stock_repo: Arc<dyn StockRepository>,                  // 库存仓储
    customer_repo: Arc<dyn CustomerRepository>,            // 客户仓储（名称关联）
    warehouse_repo: Arc<dyn WarehouseRepository>,          // 仓库仓储（名称关联）
    user_repo: Arc<dyn UserRepository>,                    // 用户仓储（名称关联）
    material_repo: Arc<dyn MaterialRepository>,            // 物资仓储（名称关联）
} // 结束代码块

impl OutOrderApplicationService { // 实现方法或特征
    /// 构造函数：接受仓储和事务工厂 trait object（由组合根注入）
    pub fn new( // 定义公开函数 new
        transaction_factory: Arc<dyn TransactionFactory>, // 字段/参数 transaction_factory
        out_order_repo: Arc<dyn OutOrderRepository>, // 字段/参数 out_order_repo
        out_order_item_repo: Arc<dyn OutOrderItemRepository>, // 字段/参数 out_order_item_repo
        stock_repo: Arc<dyn StockRepository>, // 字段/参数 stock_repo
        customer_repo: Arc<dyn CustomerRepository>, // 字段/参数 customer_repo
        warehouse_repo: Arc<dyn WarehouseRepository>, // 字段/参数 warehouse_repo
        user_repo: Arc<dyn UserRepository>, // 字段/参数 user_repo
        material_repo: Arc<dyn MaterialRepository>, // 字段/参数 material_repo
    ) -> Self { // 执行语句
        Self { transaction_factory, out_order_repo, out_order_item_repo, stock_repo, customer_repo, warehouse_repo, user_repo, material_repo } // 构造或分支 Self
    } // 结束代码块

    /// 分页查询出库单列表（关联客户/仓库/操作员名称）
    pub async fn list_out_orders_with_names(&self, page: u64, page_size: u64) -> Result<Vec<OutOrderListItem>, ServiceError> { // 定义公开异步函数 list_out_orders_with_names
        let orders = self.out_order_repo.list_paginated(page, page_size).await.map_err(ServiceError::from)?; // 绑定变量 orders

        let customer_ids: Vec<i32> = orders.iter().map(|o| o.customer_id()).collect(); // 绑定变量 customer_ids
        let warehouse_ids: Vec<String> = orders.iter().map(|o| o.warehouse_id().to_string()).collect(); // 绑定变量 warehouse_ids
        let operator_ids: Vec<String> = orders.iter().map(|o| o.operator_id().to_string()).collect(); // 绑定变量 operator_ids

        let customers = self.get_customer_names_by_ids(&customer_ids).await?; // 绑定变量 customers
        let warehouses = self.get_warehouse_names_by_ids(&warehouse_ids).await?; // 绑定变量 warehouses
        let operators = self.get_operator_names_by_ids(&operator_ids).await?; // 绑定变量 operators

        let items: Vec<OutOrderListItem> = orders.into_iter().map(|o| { // 绑定变量 items
            let order_status = o.order_status().to_string(); // 绑定变量 order_status
            let complete_time = o.complete_time().clone(); // 绑定变量 complete_time
            OutOrderListItem { // 构造或分支 OutOrderListItem
            warehouse_name: warehouses.get(o.warehouse_id()).cloned().unwrap_or_default(), // 字段/参数 warehouse_name
            customer_name: customers.get(&o.customer_id()).cloned().unwrap_or_default(), // 字段/参数 customer_name
            operator: operators.get(o.operator_id()).cloned().unwrap_or_default(), // 字段/参数 operator
            order_id: o.order_id().to_string(), // 字段/参数 order_id
            warehouse_id: o.warehouse_id().to_string(), // 字段/参数 warehouse_id
            customer_id: o.customer_id(), // 字段/参数 customer_id
            operator_id: o.operator_id().to_string(), // 字段/参数 operator_id
            contact: o.contact().as_ref().map(|c| c.as_str().to_string()), // 字段/参数 contact
            phone: o.phone().as_ref().map(|p| p.as_str().to_string()), // 字段/参数 phone
            order_status, // 传入或列举 order_status
            order_type: Some(o.order_type().as_str().to_string()), // 字段/参数 order_type
            out_time: o.out_time().clone(), // 字段/参数 out_time
            complete_time, // 传入或列举 complete_time
            remark: o.remark().clone(), // 字段/参数 remark
            } // 结束代码块
        }).collect(); // 执行语句

        Ok(items) // 返回成功结果
    } // 结束代码块

    /// 查询出库单详情（关联所有名称）
    pub async fn get_out_order_detail(&self, order_id: &str) -> Result<Option<OutOrderDetailItem>, ServiceError> { // 定义公开异步函数 get_out_order_detail
        let order = self.out_order_repo.find_by_id(order_id).await.map_err(ServiceError::from)?; // 绑定变量 order
        match order { // 模式匹配分支
            Some(o) => { // 构造有值选项
                let items = self.out_order_item_repo.find_by_order_id(order_id).await.map_err(ServiceError::from)?; // 绑定变量 items
                let material_ids: Vec<String> = items.iter().map(|i| i.material_id().to_string()).collect(); // 绑定变量 material_ids
                let materials = self.get_material_names_by_ids(&material_ids).await?; // 绑定变量 materials

                let enriched_items: Vec<OutOrderItemWithMaterial> = items.into_iter().map(|i| OutOrderItemWithMaterial { // 绑定变量 enriched_items
                    material_name: materials.get(i.material_id()).cloned().unwrap_or_default(), // 字段/参数 material_name
                    item_id: i.item_id(), // 字段/参数 item_id
                    order_id: i.order_id().to_string(), // 字段/参数 order_id
                    material_id: i.material_id().to_string(), // 字段/参数 material_id
                    num: i.num(), // 字段/参数 num
                    purchase_price: i.purchase_price(), // 字段/参数 purchase_price
                    sell_price: i.sell_price(), // 字段/参数 sell_price
                    total_amount: i.total_amount(), // 字段/参数 total_amount
                }).collect(); // 执行语句

                let customer_name = self.customer_repo.find_by_id(o.customer_id()).await.map_err(ServiceError::from)?.map(|c| c.customer_name().to_string()); // 绑定变量 customer_name
                let warehouse_name = self.warehouse_repo.find_by_id(o.warehouse_id()).await.map_err(ServiceError::from)?.map(|w| w.warehouse_code().to_string()); // 绑定变量 warehouse_name
                let operator_name = self.user_repo.find_by_id(o.operator_id()).await.map_err(ServiceError::from)?.map(|u| u.username().to_string()); // 绑定变量 operator_name

                let order_status = o.order_status().to_string(); // 绑定变量 order_status
                let complete_time = o.complete_time().clone(); // 绑定变量 complete_time
                let order_info = OutOrderListItem { // 绑定变量 order_info
                    order_id: o.order_id().to_string(), // 字段/参数 order_id
                    warehouse_id: o.warehouse_id().to_string(), // 字段/参数 warehouse_id
                    warehouse_name: warehouse_name.unwrap_or_default(), // 字段/参数 warehouse_name
                    customer_id: o.customer_id(), // 字段/参数 customer_id
                    customer_name: customer_name.unwrap_or_default(), // 字段/参数 customer_name
                    operator_id: o.operator_id().to_string(), // 字段/参数 operator_id
                    operator: operator_name.unwrap_or_default(), // 字段/参数 operator
                    contact: o.contact().as_ref().map(|c| c.as_str().to_string()), // 字段/参数 contact
                    phone: o.phone().as_ref().map(|p| p.as_str().to_string()), // 字段/参数 phone
                    order_status, // 传入或列举 order_status
                    order_type: Some(o.order_type().as_str().to_string()), // 字段/参数 order_type
                    out_time: o.out_time().clone(), // 字段/参数 out_time
                    complete_time, // 传入或列举 complete_time
                    remark: o.remark().clone(), // 字段/参数 remark
                }; // 结束代码块

                Ok(Some(OutOrderDetailItem { order: order_info, items: enriched_items })) // 返回成功结果
            } // 结束代码块
            None => Ok(None), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 创建出库单（事务：创建订单 + 创建明细）
    pub async fn create_out_order(&self, operator_id: &str, payload: &CreateOutOrderRequest) -> Result<(), ServiceError> { // 定义公开异步函数 create_out_order
        let existing = self.out_order_repo.find_by_id(&payload.order_id).await.map_err(ServiceError::from)?; // 绑定变量 existing
        if existing.is_some() { // 条件判断
            return Err(ServiceError::AlreadyExists(format!("出库单号【{}】已存在", payload.order_id))); // 返回结果
        } // 结束代码块

        let contact_vo = payload.contact.clone().map(|s| Contact::new(s).unwrap()); // 绑定变量 contact_vo
        let phone_vo = payload.phone.clone().map(|s| Phone::new(s).unwrap()); // 绑定变量 phone_vo
        let mut order = OutOrder::new( // 声明可变变量 order
            payload.order_id.clone(), // 执行语句
            payload.warehouse_id.clone(), // 执行语句
            payload.customer_id, // 执行语句
            operator_id.to_string(), // 执行语句
            contact_vo, // 传入或列举 contact_vo
            phone_vo, // 传入或列举 phone_vo
            Some(payload.out_time), // 构造有值选项
            payload.remark.clone(), // 执行语句
        ); // 执行语句

        for item in &payload.items { // 遍历循环
            let order_item = OutOrderItem::new( // 绑定变量 order_item
                item.material_id.clone(), // 执行语句
                item.num, // 执行语句
                item.purchase_price, // 执行语句
                item.sell_price, // 执行语句
            )?; // 错误向上传播
            order.add_item(order_item).map_err(|e| ServiceError::Validation(e.to_string()))?; // 错误向上传播
        } // 结束代码块

        OutOrderDomainService::validate_out_order_items(order.get_items()).map_err(ServiceError::from)?; // 错误向上传播

        let txn = self.transaction_factory.begin_transaction().await.map_err(|e| ServiceError::Database(e))?; // 绑定变量 txn

        self.out_order_repo.create_in_txn(&txn, order.clone()).await.map_err(ServiceError::from)?; // 错误向上传播

        for item in order.get_items() { // 遍历循环
            self.out_order_item_repo.create_in_txn(&txn, item.clone()).await.map_err(ServiceError::from)?; // 错误向上传播
        } // 结束代码块

        txn.commit().await.map_err(|e| ServiceError::Database(e))?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 审核出库单（使用 OutOrderDomainService 编排跨实体业务规则）
    pub async fn audit_out_order(&self, payload: &AuditOrderRequest) -> Result<(), ServiceError> { // 定义公开异步函数 audit_out_order
        let mut order = self.out_order_repo.find_by_id(&payload.order_id).await.map_err(ServiceError::from)? // 声明可变变量 order
            .ok_or(ServiceError::NotFound("出库单不存在".to_string()))?; // 错误处理与转换

        if OrderStatus::from_str(&payload.order_status) == Some(OrderStatus::Approved) { // 条件判断
            let txn = self.transaction_factory.begin_transaction().await.map_err(|e| ServiceError::Database(e))?; // 绑定变量 txn

            let items = self.out_order_item_repo.find_by_order_id_in_txn(&txn, &payload.order_id).await.map_err(ServiceError::from)?; // 绑定变量 items

            let mut existing_stocks = Vec::with_capacity(items.len()); // 声明可变变量 existing_stocks
            for item in &items { // 遍历循环
                let stock = self.stock_repo.find_by_material_and_warehouse_in_txn(&txn, item.material_id(), order.warehouse_id()).await.map_err(ServiceError::from)?; // 绑定变量 stock
                existing_stocks.push(stock); // 执行语句
            } // 结束代码块

            let changes = OutOrderDomainService::process_outbound_approval(&mut order, &items, existing_stocks) // 绑定变量 changes
                .map_err(ServiceError::from)?; // 错误处理与转换

            for change in changes { // 遍历循环
                self.stock_repo.update_in_txn(&txn, change.stock).await.map_err(ServiceError::from)?; // 错误向上传播
            } // 结束代码块

            self.out_order_repo.update_in_txn(&txn, order).await.map_err(ServiceError::from)?; // 错误向上传播
            txn.commit().await.map_err(|e| ServiceError::Database(e))?; // 错误向上传播
        } else { // 否则分支
            order.reject().map_err(|e| ServiceError::Validation(e.to_string()))?; // 错误向上传播
            self.out_order_repo.update(order).await.map_err(ServiceError::from)?; // 错误向上传播
        } // 结束代码块

        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 删除出库单及其明细（事务：先删明细再删订单）
    pub async fn delete_out_order_with_items(&self, order_id: &str) -> Result<(), ServiceError> { // 定义公开异步函数 delete_out_order_with_items
        let order = self.out_order_repo.find_by_id(order_id).await.map_err(ServiceError::from)?; // 绑定变量 order
        match order { // 模式匹配分支
            Some(_) => { // 构造有值选项
                let txn = self.transaction_factory.begin_transaction().await.map_err(|e| ServiceError::Database(e))?; // 绑定变量 txn
                self.out_order_item_repo.delete_by_order_id_in_txn(&txn, order_id).await.map_err(ServiceError::from)?; // 错误向上传播
                self.out_order_repo.delete_by_id_in_txn(&txn, order_id).await.map_err(ServiceError::from)?; // 错误向上传播
                txn.commit().await.map_err(|e| ServiceError::Database(e))?; // 错误向上传播
                Ok(()) // 返回成功结果
            } // 结束代码块
            None => Err(ServiceError::NotFound("出库单不存在".to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 查询出库单的所有明细
    pub async fn list_out_order_items(&self, order_id: &str) -> Result<Vec<OutOrderItem>, ServiceError> { // 定义公开异步函数 list_out_order_items
        self.out_order_item_repo.find_by_order_id(order_id).await.map_err(ServiceError::from) // 执行语句
    } // 结束代码块

    // --- 批量名称查询辅助方法 ---
    async fn get_customer_names_by_ids(&self, ids: &[i32]) -> Result<std::collections::HashMap<i32, String>, ServiceError> { // 定义异步函数 get_customer_names_by_ids
        let list = self.customer_repo.find_by_ids(ids).await.map_err(ServiceError::from)?; // 绑定变量 list
        Ok(list.into_iter().map(|c| (c.customer_id(), c.customer_name().to_string())).collect()) // 返回成功结果
    } // 结束代码块
    async fn get_warehouse_names_by_ids(&self, ids: &[String]) -> Result<std::collections::HashMap<String, String>, ServiceError> { // 定义异步函数 get_warehouse_names_by_ids
        let list = self.warehouse_repo.find_by_ids(ids).await.map_err(ServiceError::from)?; // 绑定变量 list
        Ok(list.into_iter().map(|w| (w.warehouse_id().to_string(), w.warehouse_code().to_string())).collect()) // 返回成功结果
    } // 结束代码块
    async fn get_operator_names_by_ids(&self, ids: &[String]) -> Result<std::collections::HashMap<String, String>, ServiceError> { // 定义异步函数 get_operator_names_by_ids
        let list = self.user_repo.find_by_ids(ids).await.map_err(ServiceError::from)?; // 绑定变量 list
        Ok(list.into_iter().map(|u| (u.user_id().to_string(), u.username().to_string())).collect()) // 返回成功结果
    } // 结束代码块
    async fn get_material_names_by_ids(&self, ids: &[String]) -> Result<std::collections::HashMap<String, String>, ServiceError> { // 定义异步函数 get_material_names_by_ids
        let list = self.material_repo.find_by_ids(ids).await.map_err(ServiceError::from)?; // 绑定变量 list
        Ok(list.into_iter().map(|m| (m.material_id().to_string(), m.material_name().to_string())).collect()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
