use chrono::{DateTime, Utc}; // 引入模块 chrono::
use serde::Serialize; // 引入模块 serde::Serialize
use rwms_domain::aggregate::warehouse::Warehouse; // 引入模块 rwms_domain::aggregate::warehouse::Wa...

/// 仓库响应 DTO
#[derive(Debug, Serialize)] // 派生常用特征实现
pub struct WarehouseResponse { // 定义结构体 WarehouseResponse
    pub warehouse_id: String, // 字段/参数 warehouse_id
    pub warehouse_code: String, // 字段/参数 warehouse_code
    pub manager: Option<String>, // 字段/参数 manager
    pub max_space: i32, // 字段/参数 max_space
    pub remain_space: i32, // 字段/参数 remain_space
    pub create_time: Option<DateTime<Utc>>, // 字段/参数 create_time
} // 结束代码块

impl From<Warehouse> for WarehouseResponse { // 实现方法或特征
    fn from(w: Warehouse) -> Self { // 定义函数 from
        let max_space = w.max_space(); // 绑定变量 max_space
        let remain_space = w.remain_space(); // 绑定变量 remain_space
        Self { // 构造或分支 Self
            warehouse_id: w.warehouse_id().to_string(), // 字段/参数 warehouse_id
            warehouse_code: w.warehouse_code().to_string(), // 字段/参数 warehouse_code
            manager: w.manager().clone(), // 字段/参数 manager
            max_space, // 传入或列举 max_space
            remain_space, // 传入或列举 remain_space
            create_time: w.create_time().clone(), // 字段/参数 create_time
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
