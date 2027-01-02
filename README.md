<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Rust 仓库管理系统</h1>

  <p><b>本地化 · 单二进制 · 零外部数据库依赖的仓库管理系统（WMS）</b><br />
  基于 Rust + Axum + SeaORM + SQLite 构建，内置 10 页 Web 管理界面与 JWT 认证，开箱即用。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/rwms/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/rwms/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/rwms/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/rwms/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/rwms/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/rwms?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Docker-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#-核心亮点"><b>核心亮点</b></a> ·
    <a href="#-架构设计"><b>架构设计</b></a> ·
    <a href="#-快速开始"><b>快速开始</b></a> ·
    <a href="#-配置与-api"><b>配置与 API</b></a> ·
    <a href="#-常见问题"><b>FAQ</b></a> ·
    <a href="#-参与贡献与反馈"><b>反馈</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 下载最新版</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="DEPLOYMENT.md">📖 部署说明</a> ·
    <a href="CHANGELOG.md">📜 更新日志</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目录导航 / Table of Contents</kbd></summary>
  <ul>
  <li><a href="#-核心亮点">核心亮点</a></li>
  <li><a href="#-架构设计">架构设计</a></li>
  <li><a href="#-快速开始">快速开始</a></li>
  <li><a href="#-配置与-api">配置与 API</a></li>
  <li><a href="#-常见问题">FAQ</a></li>
  <li><a href="#-参与贡献与反馈">反馈</a></li>
  <li><a href="#contributors-trends">贡献者与趋势</a></li>
  </ul>
</details>

---

> [!TIP]
> **本地优先 · 零外部中间件**  
> 数据存于本机 SQLite（`wms.db`），无需安装 MySQL / PostgreSQL，无需云端账号，首次启动自动建表与迁移。

---

## ✨ 核心亮点

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 单二进制 + 内嵌 SQLite</h3>
      <p>零外部数据库依赖，<code>cargo build --release</code> 后一个可执行文件即可启动；跨平台支持 Windows / macOS / Linux 与 GHCR 容器镜像。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ 内置 10 页完整 Web UI</h3>
      <p><code>static/</code> 开箱提供登录、仪表盘、物资、分类、仓库、供应商、客户、入库单、出库单与库存查询页面（原生 HTML/CSS/JS）。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 5-Crate DDD 四层架构</h3>
      <p>通过 <code>Arc&lt;dyn *Repository&gt;</code> 解耦，使 Web 线（<code>axum</code>）与 ORM 线（<code>sea-orm</code>）零交叉依赖，100% 双轨并行编译。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 JWT 认证 + 健康探针</h3>
      <p>公开路由与受保护路由严格分离，Bearer Token 中间件校验；提供 <code>GET /health</code> 便于容器与 K8s 探活。</p>
    </td>
  </tr>
</table>

---

## 🏗️ 架构设计

**5-Crate 并行 Cargo Workspace & DDD 双轨并行**

```mermaid
flowchart BT
    subgraph L0["L0: 纯领域层（零 SeaORM / Axum / Tokio）"]
        rwms_domain["rwms-domain (聚合 + 12 Repository Trait)"]
    end

    subgraph L1["L1: Web 与 ORM 双轨并行"]
        subgraph WebTrack["轨道 A: 应用与 Axum HTTP（零 SeaORM）"]
            rwms_application["rwms-application (Service + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 控制器 + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["轨道 B: SeaORM 与持久化（零 Axum）"]
            rwms_infrastructure["rwms-infrastructure (11 SeaORM 模型 + SQLx)"]
        end
    end

    subgraph L2["L2: 薄 DI 启动壳"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### 技术栈总览

| 层 | 技术 / 说明 |
|---|---|
| Web 框架 | `axum 0.7`（路由、提取器、中间件） |
| 异步运行时 | `tokio 1`（full） |
| ORM / 数据库 | `sea-orm 0.12` + SQLite（`sqlx-sqlite`，纯本地） |
| 认证 / 配置 / 日志 | `jsonwebtoken` + `auth_middleware`；`application.yml` + `dotenvy`；`tracing` 滚动日志 |
| 前端与打包 | 原生 HTML5 / CSS3 / JS（`static/`）；Inno Setup（Windows 可选）；`Dockerfile` |

<details>
<summary><b>🧩 展开查看目录结构与内置前端页面清单</b></summary>

```text
crates/
  rwms-domain/             领域层：aggregate、repository trait、domain_service
  rwms-application/        应用层：auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     基础设施层：SeaORM 实体与仓储实现、app_config、数据库初始化与迁移
  rwms-interfaces/         接口层：HTTP 路由、控制器、JWT 中间件、AppState
  rwms-server/             启动入口（main.rs）：组合根装配、日志与数据库连接、Axum 服务
static/                    10 个页面：login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      操作手册、反馈指南与文档索引
.github/workflows/         统一发布工作流（release.yml）
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

## 🚀 快速开始

### Docker（推荐）

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### 二进制或源码运行（Rust 1.85+，Edition 2024）

```bash
# 源码构建
cargo build --release

# 启动服务（默认 0.0.0.0:8080）
rwms
```

- **访问地址**：<http://localhost:8080/login.html>
- **健康检查**：<http://localhost:8080/health>（返回 `{"status":"UP","service":"WMS"}`）
- **默认账号**：`admin` / `admin`（**生产环境请务必修改密码与 `JWT_SECRET`**）

> 预编译产物下载（Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`）：[Releases](https://github.com/shuying-code/rwms/releases)。

---

## ⚙️ 配置与 API

### 环境变量与数据目录

| 变量 | 说明 |
|---|---|
| `PORT` | 监听端口（默认取 `application.yml` 的 `server.port`，即 `8080`） |
| `JWT_SECRET` | JWT 密钥（覆盖 `jwt.secret`，**生产必须设置**） |
| `APP_ENV` | 运行环境标识（`dev` / `test` / `prod`） |
| `RUST_LOG` | 日志级别过滤（如 `info`、`debug`） |

SQLite 数据库 `wms.db` 与按天滚动日志 `wms.log` 位置：Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/`（Docker 建议挂载卷至 `/wms`）。

### REST API 概览

- **公开路由**：`GET /` · `GET /health` · `POST /api/login`
- **受保护路由**（需 `Authorization: Bearer <token>`）：

| 资源 | 端点 |
|---|---|
| 登出 | `POST /api/logout` |
| 物资 / 分类 / 仓库 / 供应商 / 客户 | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update`（`materials` / `categories` / `warehouses` / `suppliers` / `customers`） |
| 入库单 / 出库单 | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| 库存查询 | `GET /api/stocks`（多条件过滤 + 分页） |

---

## ❓ 常见问题

<details>
<summary><b>需要安装外部数据库吗？默认账号是什么？</b></summary>
不需要。内嵌 SQLite 首次启动自动创建 `wms.db` 并建表。默认账号 `admin` / `admin`，正式使用前请修改密码与 `JWT_SECRET`。
</details>

<details>
<summary><b>端口被占用怎么办？数据目录在哪里？</b></summary>
使用 `PORT=9090` 或修改 `application.yml` 中的 `server.port` 启动。Windows 数据位于 `C:\ProgramData\wms`，Linux / macOS 位于 `/wms`。
</details>

---

## 📚 文档与反馈

- 📖 [用户操作手册](docs/用户操作手册.md) · [部署说明](DEPLOYMENT.md) · [反馈指南](docs/FEEDBACK.md) · [文档索引](docs/README.md)
- 🐛 [提交 Issue](https://github.com/shuying-code/rwms/issues/new/choose)（维护者通常每周集中处理一次）
- 📜 [更新日志](CHANGELOG.md) · 🤝 [贡献指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行为准则](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 贡献者与趋势

<a href="https://github.com/shuying-code/rwms/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/rwms" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/rwms&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/rwms&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/rwms&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/rwms&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ 如果 <b>rwms</b> 对你有帮助，欢迎点一颗 Star 支持开源开发！</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回顶部</a>)</p>
