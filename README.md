<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
# rwms（Rust Warehouse Management System）

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

一个用 **Rust + Axum + SeaORM** 编写的**本地化、单文件、零外部数据库依赖**的仓库管理系统（WMS）。
内嵌 **SQLite**，内置完整 Web 前端（HTML/CSS/JS）与 JWT 认证，**开箱即用、单二进制部署**，支持 Windows / macOS / Linux。

<p>
  <a href="https://github.com/shuying-code/rwms/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/rwms/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/rwms/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/rwms?display_name=tag">
</p>

> 本地优先：数据存于本机 SQLite，无需安装 MySQL/PostgreSQL，无需云端账号；启动即用。

---

## 为什么选择 rwms

- **单二进制 + 内嵌 SQLite**：无外部数据库、无中间件，`cargo build --release` 后一个 exe 即可运行。
- **完整 Web UI**：登录、首页仪表盘、物资 / 分类 / 仓库 / 供应商 / 客户 / 入库 / 出库 / 库存等页面开箱即用。
- **DDD 四层架构**：接口层 → 应用层 → 领域层 ← 基础设施层，边界清晰、易维护、易扩展。
- **JWT 认证 + 中间件**：公开路由与受保护路由分离，Bearer Token 校验。

---

## 功能

- **认证**：`POST /api/login` 获取 JWT；`POST /api/logout` 登出；受保护接口统一 JWT 中间件校验。
- **物资管理**：物资列表 / 详情 / 新增 / 更新 / 删除（分页）。
- **分类管理**：物资分类的增删改查。
- **仓库管理**：多仓库信息维护。
- **供应商管理**：供应商信息维护。
- **客户管理**：客户信息维护。
- **入库单**：入库单创建（含明细）、列表、详情、审核（通过/拒绝）、删除、明细查询。
- **出库单**：出库单创建（含明细）、列表、详情、审核（通过/拒绝）、删除、明细查询。
- **库存查询**：按多条件过滤 + 分页查询库存。
- **健康检查**：`GET /health` 返回 `{"status":"UP"}`，便于容器/K8s 探活。

## 技术栈与架构

| 层 | 技术 / 说明 |
|---|---|
| Web 框架 | `axum 0.7`（路由、提取器、中间件） |
| 异步运行时 | `tokio 1`（full） |
| ORM / 数据库 | `sea-orm 0.12` + SQLite（`sqlx-sqlite`，纯本地） |
| 序列化 | `serde` / `serde_json` |
| 认证 | `jsonwebtoken`（JWT）+ `auth_middleware` |
| 配置 | `application.yml` + `dotenvy` |
| 日志 | `tracing` / `tracing-subscriber` / `tracing-appender`（滚动文件日志） |
| 前端 | 原生 HTML5 + CSS3 + JavaScript（`static/`，由 `ServeDir` 托管） |
| 安装包 | Inno Setup（Windows，可选） |

**DDD 四层架构**

```
interfaces (HTTP/Router/DTO/Handlers)
      │
      ▼
application (Service 用例编排)
      │
      ▼
domain (Aggregate / Repository trait / Domain Service)
      ▲
      │
infrastructure (SeaORM Repo 实现 / 配置 / 数据库)
```

### 为什么按 Crate（包）划分 —— Cargo Workspace 多 Crate 并行

Cargo 的并发调度与增量缓存粒度是 **Crate**（而非单个 `.rs` 文件）。在单 Crate 结构下，过程宏展开（`DeriveEntityModel` / `DeriveActiveModel`）、泛型单态化（`axum::Router`）与类型检查会被串行挤在同一编译单元中，改动任意文件都会让整个 Crate 缓存失效。采用宽而扁平的 DAG 划分后，上游 Crate 一旦产出 `.rmeta` 元数据（无需等待 LLVM 代码生成），下游独立分支即可并行编译；再配合 `default-members = ["crates/rwms-server"]` 与分级编译配置（`[profile.dev]` 使用 `debug = "line-tables-only"` + 依赖 `opt-level = 1`、`[profile.release-fast]`、以及 `[profile.release]` 使用 `thin LTO` / `lto = "thin"`），这是 Rust 项目最通用、ROI 最高的编译加速方式。

`rwms` 原先将 120 个 `.rs` 文件（11 个带过程宏的 `SeaORM` 实体模型、11 个 SQLx 仓储实现、10 个 `Axum` 泛型控制器）耦合在同一 Crate 中。借助 `Arc<dyn *Repository>` 动态分发，并将 `jwt_utils` 留在 `rwms-application`、`AppState` 放在 `rwms-interfaces`，**Web 线（`rwms-application` → `rwms-interfaces`）与 ORM 线（`rwms-infrastructure`）零交叉依赖，可 100% 并行编译**：

```mermaid
flowchart BT
    subgraph L0["L0: 纯领域层（零 SeaORM / Axum / Tokio，1–2s .rmeta）"]
        rwms_domain["rwms-domain<br/>聚合 + 12 Repository Trait"]
    end

    subgraph L1["L1: Web 与 ORM 100% 双轨并行"]
        subgraph WebTrack["轨道 A: 应用与 Axum HTTP（零 SeaORM）"]
            rwms_application["rwms-application<br/>Service + jwt_utils"]
            rwms_interfaces["rwms-interfaces<br/>10 控制器 + AppState + axum"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["轨道 B: SeaORM 过程宏与持久化（零 Axum）"]
            rwms_infrastructure["rwms-infrastructure<br/>11 SeaORM 模型 + SQLx + app_config"]
        end
    end

    subgraph L2["L2: 薄 DI 启动壳（default-members）"]
        rwms_server["rwms-server<br/>bin: rwms, build_app_state()"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

| 层级 / Crate | 隔离的重型依赖与解耦边界 | 直接收益 |
|---|---|---|
| `crates/rwms-domain` | 聚合、值对象、领域服务、`#[async_trait]` 仓储 trait；**零 `sea-orm` / 零 `axum` / 零 `tokio`** | 最先编译，约 1–2s 产出 `.rmeta`，解锁下游全线并行 |
| `crates/rwms-application` | 9 个应用服务、`ServiceError`、`jwt_utils`；仅依赖 `rwms-domain` 与轻量 crate | 隔离用例编排，不引入 Web 或数据库依赖 |
| `crates/rwms-interfaces` | DTO、10 个 `axum` 控制器、`auth_middleware`、`routes.rs`、`AppState`；隔离 `axum` / `axum-extra` / `tower` / `tower-http`（**零 `sea-orm`**） | 构成 Web 线，与 `rwms-infrastructure` 完全并行 |
| `crates/rwms-infrastructure` | 11 个 `SeaORM` 实体模型（过程宏）、11 个 `SeaOrm*Repository` 实现、`database.rs`、`database_init.rs`、`app_config.rs`；隔离 `sea-orm` / `sqlx-sqlite` / `serde_yaml` / `dotenvy` | 构成 ORM 线，宏展开与 SQLx 编译不影响 Web 层 |
| `crates/rwms-server`（`bin: rwms`） | 仅作薄组合根：`main.rs` + `build_app_state()` 依赖注入装配 | 保持 `Dockerfile` 与跨平台 CI 零改动，保留运行时 `application.yml` / `static/` 路径 |

**增量构建收益：**
- 修改 HTTP 路由、DTO 或控制器时，**不会**重新编译 `SeaORM` 过程宏与实体模型。
- 修改 SQL、数据库表结构或配置逻辑时，**不会**重新编译 `Axum` 泛型控制器与中间件。
- 仅改动入口装配时，精简的 `rwms-server` 约 **1s** 即可完成重链接。

## 前端页面

`static/` 内置页面：`login.html`（登录）、`index.html`（首页）、`material.html`（物资）、`category.html`（分类）、`warehouse.html`（仓库）、`supplier.html`（供应商）、`customer.html`（客户）、`inorder.html`（入库单）、`outorder.html`（出库单）、`stock.html`（库存）。

## 支持的平台

| 平台 | 状态 | 说明 |
|---|---|---|
| Windows x64 | ✅ | 推荐；亦提供 Inno Setup 安装包脚本 |
| macOS（Intel / Apple Silicon） | ✅ CI 构建 | 通用二进制由 `release.yml` 产出 |
| Linux x64 | ✅ CI 构建 | 数据库目录默认 `/wms`（可用挂载卷） |

## 构建

需要 Rust **1.85+**（`edition = "2024"`）。

```bash
cargo build --release
```

### Windows（MSVC）

```powershell
# 需 Visual Studio Build Tools（含 C++ 与 Windows SDK）
cargo build --release
```

### macOS / Linux

```bash
cargo build --release
```

## 预编译 / 跨平台产物

- **Releases**：<https://github.com/shuying-code/rwms/releases>（Windows / macOS universal / Linux x64）。
- **统一发布工作流**：`.github/workflows/release.yml`（`Release Build`）支持手动触发及 `vXX.XX.XX` 标签触发，并行构建 Windows / macOS universal / Linux x64 产物与 GHCR 镜像，自动生成 `SHA256SUMS.txt` 并附加到 Release。
- **容器镜像（GHCR）**：

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
# 浏览器访问 http://localhost:8080/login.html
```

## 使用

```bash
rwms                 # 启动服务（默认 0.0.0.0:8080）
```

- 访问地址：<http://localhost:8080/login.html>
- 默认账号：`admin` / `admin`（**生产环境请务必修改**）
- 健康检查：<http://localhost:8080/health>

启动时会在数据库目录创建 `wms.db` 并自动建表（首次启动自动完成建表与迁移）。

## 配置

配置来自 `application.yml`（可用 `APP_ENV` 切换），常用环境变量：

| 变量 | 说明 |
|---|---|
| `PORT` | 监听端口（默认取 `application.yml` 的 `server.port`，即 8080） |
| `JWT_SECRET` | JWT 密钥（覆盖配置中的 `jwt.secret`，**生产必须设置**） |
| `APP_ENV` | 运行环境标识（dev / test / prod） |
| `RUST_LOG` | 日志级别过滤（如 `info`、`debug`） |

## 数据库与数据目录

SQLite 文件 `wms.db` 的位置由代码按平台决定：

| 平台 | 路径 |
|---|---|
| Windows | `C:\ProgramData\wms\wms.db` |
| Linux / macOS | `/wms/wms.db`（Docker 建议挂载卷到 `/wms`） |

日志文件与数据库同目录（`wms.log`，按天滚动）。

## API 概览

**公开路由（无需认证）**：`GET /`、`GET /health`、`POST /api/login`。

**受保护路由（需 `Authorization: Bearer <token>`）**：

| 资源 | 端点 |
|---|---|
| 登出 | `POST /api/logout` |
| 物资 | `GET/POST /api/materials`、`GET/DELETE /api/materials/:id`、`POST /api/materials/update` |
| 分类 | `GET/POST /api/categories`、`GET/DELETE /api/categories/:id`、`POST /api/categories/update` |
| 仓库 | `GET/POST /api/warehouses`、`GET/DELETE /api/warehouses/:id`、`POST /api/warehouses/update` |
| 供应商 | `GET/POST /api/suppliers`、`GET/DELETE /api/suppliers/:id`、`POST /api/suppliers/update` |
| 客户 | `GET/POST /api/customers`、`GET/DELETE /api/customers/:id`、`POST /api/customers/update` |
| 入库单 | `GET/POST /api/in-orders`、`GET/DELETE /api/in-orders/:id`、`POST /api/in-orders/audit`、`GET /api/in-orders/:id/items` |
| 出库单 | `GET/POST /api/out-orders`、`GET/DELETE /api/out-orders/:id`、`POST /api/out-orders/audit`、`GET /api/out-orders/:id/items` |
| 库存 | `GET /api/stocks` |

## 项目结构

仓库已拆分为 **5-crate 并行 Cargo Workspace**（DDD 四层架构 + 独立启动入口）：

```
crates/
  rwms-domain/             领域层：aggregate（值对象/实体/聚合）、repository trait、domain_service
  rwms-application/        应用层：auth/material/category/warehouse/supplier/customer/in_order/out_order/stock 用例服务与 DTO
  rwms-infrastructure/     基础设施层：SeaORM 实体与仓储实现、配置加载（app_config）、数据库初始化与迁移
  rwms-interfaces/         接口层：HTTP 路由（routes）、控制器（controllers）、JWT 中间件、AppState
  rwms-server/             启动入口（main.rs）：组合根装配、日志与数据库连接、启动 Axum HTTP 服务
static/                    前端页面（HTML/CSS/JS，10 个页面）
docs/                      操作手册、反馈指南与文档索引
.github/workflows/         统一发布工作流（release.yml）
application.yml            应用配置
Dockerfile                 容器镜像构建
installer.iss / setup.iss  Inno Setup 安装包脚本（Windows）
build.ps1                  Windows 本地打包脚本
```

## 验收

- 健康检查 `GET /health` 返回 `{"status":"UP","service":"WMS"}`。
- `GET /` 返回启动成功信息。
- CI 三平台（Windows / macOS / Ubuntu）构建通过。

## 常见问题（FAQ）

**Q：需要安装数据库吗？**
不需要。内嵌 SQLite，首次启动自动创建 `wms.db` 并建表。

**Q：默认账号是什么？**
`admin` / `admin`。正式使用前请修改密码与 `JWT_SECRET`。

**Q：端口被占用怎么办？**
用 `PORT=9090`（或修改 `application.yml` 的 `server.port`）启动。

**Q：数据目录在哪？**
见「数据库与数据目录」；Windows 为 `C:\ProgramData\wms`，Linux/macOS 为 `/wms`。

## 问题反馈（Issues）

遇到问题或有建议？欢迎通过 GitHub Issues 反馈：<https://github.com/shuying-code/rwms/issues/new/choose>。提交前请先阅读 **[使用反馈指南](docs/FEEDBACK.md)**。

- **🐞 Bug / 问题反馈**：可复现的功能异常、崩溃、报错
- **💡 功能建议**：新功能或改进
- **❓ 使用咨询 / 反馈**：用法、配置与一般性反馈

> 维护者通常**每周集中处理一次** issue。反馈越具体（版本、系统、复现步骤、报错、最小样例），修复越快。

## 更新摘要

- **多 Crate 并行架构**：拆分为 `rwms-domain`、`rwms-application`、`rwms-infrastructure`、`rwms-interfaces`、`rwms-server` 5 个独立 Crate，编译并行度更高、DDD 边界更清晰。
- **统一发布流程**：GitHub Actions 统一为单个 `.github/workflows/release.yml`（`Release Build`），自动递增 `vXX.XX.XX` 标签并生成 `SHA256SUMS.txt` 与 GHCR 镜像。
- **源码逐行中文注释**：全部 Rust / HTML / PowerShell 源码均补充中文注释，方便阅读与二次开发。
- **首个公开版本**：完整 WMS 后端 API + 内置 Web 前端 + JWT 认证 + 跨平台构建（Windows / macOS / Linux）。
- 详见 `CHANGELOG.md` 与 `DEPLOYMENT.md`。

## 文档

| 文件 | 内容 |
|---|---|
| `docs/用户操作手册.md` | 面向用户的操作手册（启动 / 登录 / 业务模块流程 / API / 数据与配置 / FAQ） |
| `DEPLOYMENT.md` | 部署与打包说明 |
| `docs/FEEDBACK.md` | 使用反馈指南 |
| `docs/README.md` | 文档索引 |

## 许可

[MIT](LICENSE)

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ 返回顶部</a> ·
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>
