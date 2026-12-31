// Windows 子系统设置：release 模式下不弹控制台黑窗，纯后台运行
#![cfg_attr(all(windows, not(debug_assertions), target_env = "msvc"), windows_subsystem = "windows")] // 包级条件属性设置

use std::env; // 引入模块 std::env
use std::sync::Arc; // 引入模块 std::sync::Arc
use sea_orm::DatabaseConnection; // 引入模块 sea_orm::DatabaseConnection
use tower_http::cors::{Any, CorsLayer}; // 引入模块 tower_http::cors::
use tower_http::trace::TraceLayer; // 引入模块 tower_http::trace::TraceLayer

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
use rwms_infrastructure::{ // 引入模块 rwms_infrastructure::
    config::{app_config::AppConfig, database, database_init}, // 字段/参数 config
    repository::{ // 字段/参数 repository
        SeaOrmTransactionFactory, // 构造或分支 SeaOrmTransactionFactory
        category_repo_impl::SeaOrmCategoryRepository, // 字段/参数 category_repo_impl
        customer_repo_impl::SeaOrmCustomerRepository, // 字段/参数 customer_repo_impl
        in_order_item_repo_impl::SeaOrmInOrderItemRepository, // 字段/参数 in_order_item_repo_impl
        in_order_repo_impl::SeaOrmInOrderRepository, // 字段/参数 in_order_repo_impl
        material_repo_impl::SeaOrmMaterialRepository, // 字段/参数 material_repo_impl
        out_order_item_repo_impl::SeaOrmOutOrderItemRepository, // 字段/参数 out_order_item_repo_impl
        out_order_repo_impl::SeaOrmOutOrderRepository, // 字段/参数 out_order_repo_impl
        stock_repo_impl::SeaOrmStockRepository, // 字段/参数 stock_repo_impl
        supplier_repo_impl::SeaOrmSupplierRepository, // 字段/参数 supplier_repo_impl
        user_repo_impl::SeaOrmUserRepository, // 字段/参数 user_repo_impl
        warehouse_repo_impl::SeaOrmWarehouseRepository, // 字段/参数 warehouse_repo_impl
    }, // 结束代码块
}; // 结束代码块
use rwms_interfaces::{routes, state::AppState}; // 引入模块 rwms_interfaces::

/// 组合根：创建所有 Infrastructure 实例并注入到 Application 服务
fn build_app_state(db: DatabaseConnection, jwt_secret: String) -> AppState { // 定义函数 build_app_state
    let transaction_factory = Arc::new(SeaOrmTransactionFactory::new(db.clone())); // 绑定变量 transaction_factory

    let user_repo           = Arc::new(SeaOrmUserRepository::new(db.clone())); // 绑定变量 user_repo
    let category_repo       = Arc::new(SeaOrmCategoryRepository::new(db.clone())); // 绑定变量 category_repo
    let customer_repo       = Arc::new(SeaOrmCustomerRepository::new(db.clone())); // 绑定变量 customer_repo
    let supplier_repo       = Arc::new(SeaOrmSupplierRepository::new(db.clone())); // 绑定变量 supplier_repo
    let warehouse_repo      = Arc::new(SeaOrmWarehouseRepository::new(db.clone())); // 绑定变量 warehouse_repo
    let material_repo       = Arc::new(SeaOrmMaterialRepository::new(db.clone())); // 绑定变量 material_repo
    let stock_repo          = Arc::new(SeaOrmStockRepository::new(db.clone())); // 绑定变量 stock_repo
    let in_order_repo       = Arc::new(SeaOrmInOrderRepository::new(db.clone())); // 绑定变量 in_order_repo
    let in_order_item_repo  = Arc::new(SeaOrmInOrderItemRepository::new(db.clone())); // 绑定变量 in_order_item_repo
    let out_order_repo      = Arc::new(SeaOrmOutOrderRepository::new(db.clone())); // 绑定变量 out_order_repo
    let out_order_item_repo = Arc::new(SeaOrmOutOrderItemRepository::new(db.clone())); // 绑定变量 out_order_item_repo

    AppState { // 构造或分支 AppState
        auth_service: AuthApplicationService::new(user_repo.clone(), jwt_secret), // 字段/参数 auth_service
        category_service: CategoryApplicationService::new(category_repo.clone()), // 字段/参数 category_service
        customer_service: CustomerApplicationService::new(customer_repo.clone()), // 字段/参数 customer_service
        supplier_service: SupplierApplicationService::new(supplier_repo.clone()), // 字段/参数 supplier_service
        warehouse_service: WarehouseApplicationService::new(warehouse_repo.clone()), // 字段/参数 warehouse_service
        material_service: MaterialApplicationService::new(material_repo.clone(), category_repo), // 字段/参数 material_service
        stock_service: StockApplicationService::new(stock_repo.clone(), material_repo.clone(), warehouse_repo.clone()), // 字段/参数 stock_service
        in_order_service: InOrderApplicationService::new( // 字段/参数 in_order_service
            transaction_factory.clone(), // 执行语句
            in_order_repo, // 传入或列举 in_order_repo
            in_order_item_repo, // 传入或列举 in_order_item_repo
            stock_repo.clone(), // 执行语句
            supplier_repo, // 传入或列举 supplier_repo
            warehouse_repo.clone(), // 执行语句
            user_repo.clone(), // 执行语句
            material_repo.clone(), // 执行语句
        ), // 结束代码块
        out_order_service: OutOrderApplicationService::new( // 字段/参数 out_order_service
            transaction_factory, // 传入或列举 transaction_factory
            out_order_repo, // 传入或列举 out_order_repo
            out_order_item_repo, // 传入或列举 out_order_item_repo
            stock_repo, // 传入或列举 stock_repo
            customer_repo, // 传入或列举 customer_repo
            warehouse_repo, // 传入或列举 warehouse_repo
            user_repo, // 传入或列举 user_repo
            material_repo, // 传入或列举 material_repo
        ), // 结束代码块
    } // 结束代码块
} // 结束代码块

#[tokio::main] // 异步运行时主入口
async fn main() { // 定义异步函数 main
    let config = AppConfig::load_with_env() // 绑定变量 config
        .expect("配置文件加载失败，请检查 application.yml 是否存在且格式正确"); // 提取结果值

    let log_dir = database::get_db_directory(); // 绑定变量 log_dir
    std::fs::create_dir_all(&log_dir).ok(); // 字段/参数 std

    if cfg!(debug_assertions) { // 条件判断
        tracing_subscriber::fmt() // 字段/参数 tracing_subscriber
            .with_max_level(config.log_level()) // 调用方法 with_max_level
            .with_target(true) // 调用方法 with_target
            .with_file(true) // 调用方法 with_file
            .with_line_number(true) // 调用方法 with_line_number
            .init(); // 调用方法 init
    } else { // 否则分支
        let file_appender = tracing_appender::rolling::daily(&log_dir, "wms.log"); // 绑定变量 file_appender
        tracing_subscriber::fmt() // 字段/参数 tracing_subscriber
            .with_writer(file_appender) // 调用方法 with_writer
            .with_max_level(config.log_level()) // 调用方法 with_max_level
            .with_ansi(false) // 调用方法 with_ansi
            .with_target(true) // 调用方法 with_target
            .init(); // 调用方法 init
    } // 结束代码块

    tracing::info!("Starting {} v{}", config.app.name, config.app.version); // 记录运行日志
    tracing::info!("Environment: {}", env::var("APP_ENV").unwrap_or_else(|_| "dev".to_string())); // 记录运行日志

    let db = database::connect_db_with_config(&config.database) // 绑定变量 db
        .await // 等待异步操作完成
        .expect("数据库连接失败，请确认 wms.db 文件可访问"); // 提取结果值

    database_init::init_tables(&db) // 字段/参数 database_init
        .await // 等待异步操作完成
        .expect("数据库表初始化失败"); // 提取结果值

    let jwt_secret = env::var("JWT_SECRET") // 绑定变量 jwt_secret
        .unwrap_or_else(|_| config.jwt.secret.clone()); // 调用方法 unwrap_or_else

    let state = build_app_state(db, jwt_secret); // 绑定变量 state

    let cors = if config.cors.allow_origins == "*" { // 绑定变量 cors
        CorsLayer::new() // 执行语句
            .allow_origin(Any) // 调用方法 allow_origin
            .allow_methods(Any) // 调用方法 allow_methods
            .allow_headers(Any) // 调用方法 allow_headers
    } else { // 否则分支
        CorsLayer::new() // 执行语句
            .allow_origin(Any) // 调用方法 allow_origin
            .allow_methods(Any) // 调用方法 allow_methods
            .allow_headers(Any) // 调用方法 allow_headers
    }; // 结束代码块

    let app = routes::create_router(state) // 绑定变量 app
        .layer(cors) // 调用方法 layer
        .layer(TraceLayer::new_for_http()); // 调用方法 layer

    let port = env::var("PORT") // 绑定变量 port
        .ok() // 调用方法 ok
        .and_then(|p| p.parse().ok()) // 映射转换值
        .unwrap_or(config.server.port); // 调用方法 unwrap_or

    let addr = format!("{}:{}", config.server.host, port); // 绑定变量 addr
    tracing::info!("Server will start on {}", addr); // 记录运行日志

    let listener = tokio::net::TcpListener::bind(&addr) // 绑定变量 listener
        .await // 等待异步操作完成
        .expect("端口被占用或无权限，请检查 8080 端口是否已被使用"); // 提取结果值

    tracing::info!("🚀 {} is running on {}", config.app.name, addr); // 记录运行日志
    tracing::info!("📝 Description: {}", config.app.description); // 记录运行日志
    tracing::info!("🌐 Access URL: http://localhost:{}/login.html", port); // 记录运行日志

    open_browser(&format!("http://localhost:{}/login.html", port)); // 调用 open_browser

    let svc = app.into_make_service(); // 绑定变量 svc
    axum::serve(listener, svc) // 字段/参数 axum
        .await // 等待异步操作完成
        .expect("HTTP 服务器异常退出"); // 提取结果值
} // 结束代码块

fn open_browser(url: &str) { // 定义函数 open_browser
    use std::process::Command; // 引入模块 std::process::Command
    let (cmd, args): (&str, Vec<&str>) = if cfg!(target_os = "windows") { // 解构绑定变量
        ("cmd", vec!["/C", "start", url]) // 执行语句
    } else if cfg!(target_os = "macos") { // 否则若满足条件
        ("open", vec![url]) // 执行语句
    } else { // 否则分支
        ("xdg-open", vec![url]) // 执行语句
    }; // 结束代码块
    if Command::new(cmd).args(&args).spawn().is_ok() { // 条件判断
        tracing::info!("已自动打开浏览器访问登录页面"); // 记录运行日志
    } else { // 否则分支
        tracing::warn!("自动打开浏览器失败，请手动访问: {}", url); // 记录运行日志
    } // 结束代码块
} // 结束代码块
