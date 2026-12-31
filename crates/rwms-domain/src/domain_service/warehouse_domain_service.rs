// ============================================
// 仓库领域服务
// 封装仓库容量管理（入库占用/出库释放）的跨实体业务规则
// 纯领域逻辑，不依赖仓储，由 Application 层在事务中调用
// ============================================

use crate::aggregate::warehouse::Warehouse; // 引入模块 crate::aggregate::warehouse::Warehouse
use crate::{DomainError, DomainResult}; // 引入模块 crate::

/// 仓库领域服务（无状态，所有方法为关联函数）
#[allow(dead_code)] // 忽略指定编译警告
pub struct WarehouseDomainService; // 定义结构体 WarehouseDomainService

#[allow(dead_code)] // 忽略指定编译警告
impl WarehouseDomainService { // 实现方法或特征
    /// 校验仓库是否有足够剩余空间
    pub fn can_accommodate(warehouse: &Warehouse, additional_quantity: i32) -> DomainResult<()> { // 定义公开函数 can_accommodate
        if additional_quantity <= 0 {           // 校验：占用数量必须为正数
            return Err(DomainError::InvalidOperation( // 返回结果
                "入库数量必须大于0".to_string(), // 执行语句
            )); // 执行语句
        } // 结束代码块
        if warehouse.remain_space() < additional_quantity {  // 校验：剩余空间是否充足
            return Err(DomainError::BusinessRuleViolation(format!( // 返回结果
                "仓库 {} 剩余空间不足：剩余 {}，需要 {}", // 执行语句
                warehouse.warehouse_id(), warehouse.remain_space(), additional_quantity // 执行语句
            ))); // 执行语句
        } // 结束代码块
        Ok(())                                 // 空间充足，允许入库
    } // 结束代码块

    /// 入库时占用仓库空间
    ///
    /// 校验容量充足后调用 Warehouse 实体的 allocate_space 方法
    pub fn allocate_space(warehouse: &mut Warehouse, quantity: i32) -> DomainResult<()> { // 定义公开函数 allocate_space
        Self::can_accommodate(warehouse, quantity)?;  // 先校验容量是否充足
        warehouse.allocate_space(quantity)?;          // 委托实体方法执行占用
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 出库时释放仓库空间
    ///
    /// 调用 Warehouse 实体的 release_space 方法
    pub fn release_space(warehouse: &mut Warehouse, quantity: i32) -> DomainResult<()> { // 定义公开函数 release_space
        if quantity <= 0 {                     // 校验：释放数量必须为正数
            return Err(DomainError::InvalidOperation( // 返回结果
                "释放数量必须大于0".to_string(), // 执行语句
            )); // 执行语句
        } // 结束代码块
        warehouse.release_space(quantity)?;    // 委托实体方法执行释放
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块
