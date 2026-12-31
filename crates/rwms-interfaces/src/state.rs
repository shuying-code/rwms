use rwms_application::{
    auth_service::AuthApplicationService,
    category_service::CategoryApplicationService,
    customer_service::CustomerApplicationService,
    in_order_service::InOrderApplicationService,
    material_service::MaterialApplicationService,
    out_order_service::OutOrderApplicationService,
    stock_service::StockApplicationService,
    supplier_service::SupplierApplicationService,
    warehouse_service::WarehouseApplicationService,
};

/// 应用共享状态（仅持有 Application 层服务，彻底与 SeaORM 解耦）
#[derive(Clone)]
pub struct AppState {
    pub auth_service: AuthApplicationService,
    pub category_service: CategoryApplicationService,
    pub customer_service: CustomerApplicationService,
    pub supplier_service: SupplierApplicationService,
    pub warehouse_service: WarehouseApplicationService,
    pub material_service: MaterialApplicationService,
    pub stock_service: StockApplicationService,
    pub in_order_service: InOrderApplicationService,
    pub out_order_service: OutOrderApplicationService,
}
