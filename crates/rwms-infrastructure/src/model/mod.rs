// ============================================
// 持久化模型模块（Persistence Model / PO）
// SeaORM DeriveEntityModel 宏生成的数据库表映射
// 与领域聚合解耦，仅 Infrastructure 层使用
// ============================================

// 系统用户数据模型子模块
pub mod sys_user; // 声明子模块 sys_user
// 仓库数据模型子模块
pub mod warehouse; // 声明子模块 warehouse
// 物资分类数据模型子模块
pub mod material_category; // 声明子模块 material_category
// 物资数据模型子模块
pub mod material; // 声明子模块 material
// 供应商数据模型子模块
pub mod supplier; // 声明子模块 supplier
// 客户数据模型子模块
pub mod customer; // 声明子模块 customer
// 入库单数据模型子模块
pub mod in_order; // 声明子模块 in_order
// 入库单明细数据模型子模块
pub mod in_order_item; // 声明子模块 in_order_item
// 出库单数据模型子模块
pub mod out_order; // 声明子模块 out_order
// 出库单明细数据模型子模块
pub mod out_order_item; // 声明子模块 out_order_item
// 库存数据模型子模块
pub mod stock; // 声明子模块 stock
