use rwms_application::{ // 引入模块 rwms_application::
    auth_service::AuthApplicationService, // 字段/参数 auth_service
    category_service::CategoryApplicationService, // 字段/参数 category_service
    customer_service::CustomerApplicationService, // 字段/参数 customer_service
    in_order_service::InOrderApplicationService, // 字段/参数 in_order_service
    material_service::MaterialApplicationService, // 字段/参数 material_service
    out_order_service::OutOrderApplicationService, // 字段/参数 out_order_service
    stock_service::StockApplicationService, // 字段/参数 stock_service
    supplier_service::SupplierApplicationService, // 字段/参数 supplier_service
    warehouse_service::WarehouseApplicationService, // 字段/参数 warehouse_service
}; // 结束代码块

/// 应用共享状态（仅持有 Application 层服务，彻底与 SeaORM 解耦）
#[derive(Clone)] // 派生常用特征实现
pub struct AppState { // 定义结构体 AppState
    pub auth_service: AuthApplicationService, // 字段/参数 auth_service
    pub category_service: CategoryApplicationService, // 字段/参数 category_service
    pub customer_service: CustomerApplicationService, // 字段/参数 customer_service
    pub supplier_service: SupplierApplicationService, // 字段/参数 supplier_service
    pub warehouse_service: WarehouseApplicationService, // 字段/参数 warehouse_service
    pub material_service: MaterialApplicationService, // 字段/参数 material_service
    pub stock_service: StockApplicationService, // 字段/参数 stock_service
    pub in_order_service: InOrderApplicationService, // 字段/参数 in_order_service
    pub out_order_service: OutOrderApplicationService, // 字段/参数 out_order_service
} // 结束代码块
