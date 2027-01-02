<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Rust 倉庫管理系統</h1>

  <p><b>本地化 · 單二進位 · 零外部資料庫依賴的倉庫管理系統（WMS）</b><br />
  基於 Rust + Axum + SeaORM + SQLite 建構，內建 10 頁 Web 管理介面與 JWT 驗證，開箱即用。</p>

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
    <a href="#highlights"><b>核心亮點</b></a> ·
    <a href="#architecture"><b>架構設計</b></a> ·
    <a href="#quick-start"><b>快速開始</b></a> ·
    <a href="#config-api"><b>設定與 API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>意見回饋</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 下載最新版</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="DEPLOYMENT.md">📖 部署說明</a> ·
    <a href="CHANGELOG.md">📜 更新日誌</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目錄導覽</kbd></summary>
  <ul>
  <li><a href="#highlights">核心亮點</a></li>
  <li><a href="#architecture">架構設計</a></li>
  <li><a href="#quick-start">快速開始</a></li>
  <li><a href="#config-api">設定與 API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">意見回饋</a></li>
  <li><a href="#contributors-trends">貢獻者與趨勢</a></li>
  </ul>
</details>

---

> [!TIP]
> **本地優先 · 零外部中介軟體**  
> 資料儲存於本機 SQLite（`wms.db`），無需安裝 MySQL / PostgreSQL，無需雲端帳號，首次啟動自動建表與遷移。

---

<a id="highlights"></a>
## ✨ 核心亮點

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 單二進位 + 內嵌 SQLite</h3>
      <p>零外部資料庫依賴，<code>cargo build --release</code> 後只需一個執行檔即可啟動；跨平台支援 Windows / macOS / Linux 與 GHCR 容器映像。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ 內建 10 頁完整 Web UI</h3>
      <p><code>static/</code> 開箱提供登入、儀表板、物資、分類、倉庫、供應商、客戶、入庫單、出庫單與庫存查詢頁面（原生 HTML/CSS/JS）。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 5-Crate DDD 四層架構</h3>
      <p>透過 <code>Arc&lt;dyn *Repository&gt;</code> 解耦，使 Web 線（<code>axum</code>）與 ORM 線（<code>sea-orm</code>）零交叉依賴，100% 雙軌並行編譯。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 JWT 驗證 + 健康探針</h3>
      <p>公開路由與受保護路由嚴格分離，以 Bearer Token 中介層進行校驗；提供 <code>GET /health</code> 便於容器與 K8s 存活探測。</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ 架構設計

**5-Crate 並行 Cargo Workspace & DDD 雙軌並行**

```mermaid
flowchart BT
    subgraph L0["L0: 純領域層（零 SeaORM / Axum / Tokio）"]
        rwms_domain["rwms-domain (聚合 + 12 Repository Trait)"]
    end

    subgraph L1["L1: Web 與 ORM 雙軌並行"]
        subgraph WebTrack["軌道 A: 應用與 Axum HTTP（零 SeaORM）"]
            rwms_application["rwms-application (Service + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 控制器 + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["軌道 B: SeaORM 與持久化（零 Axum）"]
            rwms_infrastructure["rwms-infrastructure (11 SeaORM 模型 + SQLx)"]
        end
    end

    subgraph L2["L2: 薄 DI 啟動殼"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### 技術堆疊總覽

| 層級 | 技術 / 說明 |
|---|---|
| Web 框架 | `axum 0.7`（路由、提取器、中介層） |
| 非同步執行時期 | `tokio 1`（full） |
| ORM / 資料庫 | `sea-orm 0.12` + SQLite（`sqlx-sqlite`，純本地） |
| 驗證 / 設定 / 日誌 | `jsonwebtoken` + `auth_middleware`；`application.yml` + `dotenvy`；`tracing` 輪替日誌 |
| 前端與打包 | 原生 HTML5 / CSS3 / JS（`static/`）；Inno Setup（Windows 可選）；`Dockerfile` |

<details>
<summary><b>🧩 展開檢視目錄結構與內建前端頁面清單</b></summary>

```text
crates/
  rwms-domain/             領域層：aggregate、repository trait、domain_service
  rwms-application/        應用層：auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     基礎設施層：SeaORM 實體與倉儲實作、app_config、資料庫初始化與遷移
  rwms-interfaces/         介面層：HTTP 路由、控制器、JWT 中介層、AppState
  rwms-server/             啟動進入點（main.rs）：組合根裝配、日誌與資料庫連線、Axum 服務
static/                    10 個頁面：login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      操作手冊、回饋指南與文件索引
.github/workflows/         統一發布工作流程（release.yml）
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 快速開始

### Docker（推薦）

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### 二進位檔或原始碼執行（Rust 1.85+，Edition 2024）

```bash
# 從原始碼建置
cargo build --release

# 啟動服務（預設 0.0.0.0:8080）
rwms
```

- **存取位址**：<http://localhost:8080/login.html>
- **健康檢查**：<http://localhost:8080/health>（回傳 `{"status":"UP","service":"WMS"}`）
- **預設帳號**：`admin` / `admin`（**正式環境請務必修改密碼與 `JWT_SECRET`**）

> 預編譯產物下載（Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`）：[Releases](https://github.com/shuying-code/rwms/releases)。

---

<a id="config-api"></a>
## ⚙️ 設定與 API

### 環境變數與資料目錄

| 變數 | 說明 |
|---|---|
| `PORT` | 監聽埠號（預設取 `application.yml` 的 `server.port`，即 `8080`） |
| `JWT_SECRET` | JWT 密鑰（覆蓋 `jwt.secret`，**正式環境必須設定**） |
| `APP_ENV` | 執行環境識別（`dev` / `test` / `prod`） |
| `RUST_LOG` | 日誌層級過濾（如 `info`、`debug`） |

SQLite 資料庫 `wms.db` 與按日輪替日誌 `wms.log` 位置：Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/`（Docker 建議掛載磁碟區至 `/wms`）。

### REST API 概覽

- **公開路由**：`GET /` · `GET /health` · `POST /api/login`
- **受保護路由**（需 `Authorization: Bearer <token>`）：

| 資源 | 端點 |
|---|---|
| 登出 | `POST /api/logout` |
| 物資 / 分類 / 倉庫 / 供應商 / 客戶 | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update`（`materials` / `categories` / `warehouses` / `suppliers` / `customers`） |
| 入庫單 / 出庫單 | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| 庫存查詢 | `GET /api/stocks`（多條件篩選 + 分頁） |

---

<a id="faq"></a>
## ❓ 常見問題

<details>
<summary><b>需要安裝外部資料庫嗎？預設帳號是什麼？</b></summary>
不需要。內嵌 SQLite 首次啟動會自動建立 `wms.db` 並建表。預設帳號為 `admin` / `admin`，正式使用前請修改密碼與 `JWT_SECRET`。
</details>

<details>
<summary><b>埠號被佔用怎麼辦？資料目錄在哪裡？</b></summary>
使用 `PORT=9090` 或修改 `application.yml` 中的 `server.port` 啟動。Windows 資料位於 `C:\ProgramData\wms`，Linux / macOS 位於 `/wms`。
</details>

---

<a id="community"></a>
## 📚 文件與回饋

- 📖 [使用者操作手冊（簡體中文）](docs/用户操作手册.md) · [部署說明](DEPLOYMENT.md) · [回饋指南](docs/FEEDBACK.md) · [文件索引](docs/README.md)
- 🐛 [提交 Issue](https://github.com/shuying-code/rwms/issues/new/choose)（維護者通常每週集中處理一次）
- 📜 [更新日誌](CHANGELOG.md) · 🤝 [貢獻指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行為準則](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 貢獻者與趨勢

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
  <p>⭐ 如果 <b>rwms</b> 對你有幫助，歡迎點一顆 Star 支持開源開發！</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多開源專案 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回頂部</a>)</p>
