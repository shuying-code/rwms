// Windows 子系统设置：release 模式下不弹控制台黑窗，纯后台运行
#![cfg_attr(all(windows, not(debug_assertions), target_env = "msvc"), windows_subsystem = "windows")]

use std::env;
use std::sync::Arc;
use sea_orm::DatabaseConnection;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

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
use rwms_infrastructure::{
    config::{app_config::AppConfig, database, database_init},
    repository::{
        SeaOrmTransactionFactory,
        category_repo_impl::SeaOrmCategoryRepository,
        customer_repo_impl::SeaOrmCustomerRepository,
        in_order_item_repo_impl::SeaOrmInOrderItemRepository,
        in_order_repo_impl::SeaOrmInOrderRepository,
        material_repo_impl::SeaOrmMaterialRepository,
        out_order_item_repo_impl::SeaOrmOutOrderItemRepository,
        out_order_repo_impl::SeaOrmOutOrderRepository,
        stock_repo_impl::SeaOrmStockRepository,
        supplier_repo_impl::SeaOrmSupplierRepository,
        user_repo_impl::SeaOrmUserRepository,
        warehouse_repo_impl::SeaOrmWarehouseRepository,
    },
};
use rwms_interfaces::{routes, state::AppState};

/// 组合根：创建所有 Infrastructure 实例并注入到 Application 服务
fn build_app_state(db: DatabaseConnection, jwt_secret: String) -> AppState {
    let transaction_factory = Arc::new(SeaOrmTransactionFactory::new(db.clone()));

    let user_repo           = Arc::new(SeaOrmUserRepository::new(db.clone()));
    let category_repo       = Arc::new(SeaOrmCategoryRepository::new(db.clone()));
    let customer_repo       = Arc::new(SeaOrmCustomerRepository::new(db.clone()));
    let supplier_repo       = Arc::new(SeaOrmSupplierRepository::new(db.clone()));
    let warehouse_repo      = Arc::new(SeaOrmWarehouseRepository::new(db.clone()));
    let material_repo       = Arc::new(SeaOrmMaterialRepository::new(db.clone()));
    let stock_repo          = Arc::new(SeaOrmStockRepository::new(db.clone()));
    let in_order_repo       = Arc::new(SeaOrmInOrderRepository::new(db.clone()));
    let in_order_item_repo  = Arc::new(SeaOrmInOrderItemRepository::new(db.clone()));
    let out_order_repo      = Arc::new(SeaOrmOutOrderRepository::new(db.clone()));
    let out_order_item_repo = Arc::new(SeaOrmOutOrderItemRepository::new(db.clone()));

    AppState {
        auth_service: AuthApplicationService::new(user_repo.clone(), jwt_secret),
        category_service: CategoryApplicationService::new(category_repo.clone()),
        customer_service: CustomerApplicationService::new(customer_repo.clone()),
        supplier_service: SupplierApplicationService::new(supplier_repo.clone()),
        warehouse_service: WarehouseApplicationService::new(warehouse_repo.clone()),
        material_service: MaterialApplicationService::new(material_repo.clone(), category_repo),
        stock_service: StockApplicationService::new(stock_repo.clone(), material_repo.clone(), warehouse_repo.clone()),
        in_order_service: InOrderApplicationService::new(
            transaction_factory.clone(),
            in_order_repo,
            in_order_item_repo,
            stock_repo.clone(),
            supplier_repo,
            warehouse_repo.clone(),
            user_repo.clone(),
            material_repo.clone(),
        ),
        out_order_service: OutOrderApplicationService::new(
            transaction_factory,
            out_order_repo,
            out_order_item_repo,
            stock_repo,
            customer_repo,
            warehouse_repo,
            user_repo,
            material_repo,
        ),
    }
}

#[tokio::main]
async fn main() {
    let config = AppConfig::load_with_env()
        .expect("配置文件加载失败，请检查 application.yml 是否存在且格式正确");

    let log_dir = database::get_db_directory();
    std::fs::create_dir_all(&log_dir).ok();

    if cfg!(debug_assertions) {
        tracing_subscriber::fmt()
            .with_max_level(config.log_level())
            .with_target(true)
            .with_file(true)
            .with_line_number(true)
            .init();
    } else {
        let file_appender = tracing_appender::rolling::daily(&log_dir, "wms.log");
        tracing_subscriber::fmt()
            .with_writer(file_appender)
            .with_max_level(config.log_level())
            .with_ansi(false)
            .with_target(true)
            .init();
    }

    tracing::info!("Starting {} v{}", config.app.name, config.app.version);
    tracing::info!("Environment: {}", env::var("APP_ENV").unwrap_or_else(|_| "dev".to_string()));

    let db = database::connect_db_with_config(&config.database)
        .await
        .expect("数据库连接失败，请确认 wms.db 文件可访问");

    database_init::init_tables(&db)
        .await
        .expect("数据库表初始化失败");

    let jwt_secret = env::var("JWT_SECRET")
        .unwrap_or_else(|_| config.jwt.secret.clone());

    let state = build_app_state(db, jwt_secret);

    let cors = if config.cors.allow_origins == "*" {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    } else {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    };

    let app = routes::create_router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let port = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(config.server.port);

    let addr = format!("{}:{}", config.server.host, port);
    tracing::info!("Server will start on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("端口被占用或无权限，请检查 8080 端口是否已被使用");

    tracing::info!("🚀 {} is running on {}", config.app.name, addr);
    tracing::info!("📝 Description: {}", config.app.description);
    tracing::info!("🌐 Access URL: http://localhost:{}/login.html", port);

    open_browser(&format!("http://localhost:{}/login.html", port));

    let svc = app.into_make_service();
    axum::serve(listener, svc)
        .await
        .expect("HTTP 服务器异常退出");
}

fn open_browser(url: &str) {
    use std::process::Command;
    let (cmd, args): (&str, Vec<&str>) = if cfg!(target_os = "windows") {
        ("cmd", vec!["/C", "start", url])
    } else if cfg!(target_os = "macos") {
        ("open", vec![url])
    } else {
        ("xdg-open", vec![url])
    };
    if Command::new(cmd).args(&args).spawn().is_ok() {
        tracing::info!("已自动打开浏览器访问登录页面");
    } else {
        tracing::warn!("自动打开浏览器失败，请手动访问: {}", url);
    }
}
