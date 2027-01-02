<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Rust Warehouse Management System</h1>

  <p><b>Local-first · Single-binary · Zero external database Warehouse Management System (WMS)</b><br />
  Built with Rust + Axum + SeaORM + SQLite, featuring a built-in 10-page Web UI and JWT authentication, ready out of the box.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/rwms/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/rwms/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/rwms/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/rwms/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/rwms/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/rwms?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Docker-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>Highlights</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#quick-start"><b>Quick Start</b></a> ·
    <a href="#config-api"><b>Config &amp; API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 Download Latest</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Report an Issue</a> ·
    <a href="DEPLOYMENT.md">📖 Deployment Guide</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Table of Contents</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#quick-start">Quick Start</a></li>
  <li><a href="#config-api">Config &amp; API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contributors & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-first · Zero external middleware**  
> Data is stored locally in SQLite (`wms.db`). No MySQL / PostgreSQL installation or cloud account is required; tables and migrations are initialized automatically on first launch.

---

<a id="highlights"></a>
## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 Single Binary + Embedded SQLite</h3>
      <p>Zero external database dependencies. Run <code>cargo build --release</code> and launch from a single executable; cross-platform support for Windows / macOS / Linux and GHCR container images.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ Built-in 10-Page Web UI</h3>
      <p><code>static/</code> ships out of the box with Login, Dashboard, Materials, Categories, Warehouses, Suppliers, Customers, Inbound Orders, Outbound Orders, and Inventory Query pages (vanilla HTML/CSS/JS).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 5-Crate DDD 4-Layer Architecture</h3>
      <p>Decoupled via <code>Arc&lt;dyn *Repository&gt;</code>, keeping the Web track (<code>axum</code>) and ORM track (<code>sea-orm</code>) at zero cross-dependency for 100% parallel dual-track compilation.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 JWT Auth + Health Probe</h3>
      <p>Strict separation between public and protected routes with Bearer Token middleware verification. Includes <code>GET /health</code> for container and Kubernetes liveness probes.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Architecture

**5-Crate Parallel Cargo Workspace & DDD Dual-Track Design**

```mermaid
flowchart BT
    subgraph L0["L0: Pure Domain Layer (Zero SeaORM / Axum / Tokio)"]
        rwms_domain["rwms-domain (Aggregates + 12 Repository Traits)"]
    end

    subgraph L1["L1: Parallel Web & ORM Tracks"]
        subgraph WebTrack["Track A: Application & Axum HTTP (Zero SeaORM)"]
            rwms_application["rwms-application (Services + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 Controllers + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Track B: SeaORM & Persistence (Zero Axum)"]
            rwms_infrastructure["rwms-infrastructure (11 SeaORM Models + SQLx)"]
        end
    end

    subgraph L2["L2: Thin DI Bootstrap Shell"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### Tech Stack Overview

| Layer | Technology / Notes |
|---|---|
| Web Framework | `axum 0.7` (routing, extractors, middleware) |
| Async Runtime | `tokio 1` (full) |
| ORM / Database | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, fully local) |
| Auth / Config / Logging | `jsonwebtoken` + `auth_middleware`; `application.yml` + `dotenvy`; `tracing` rolling logs |
| Frontend & Packaging | Vanilla HTML5 / CSS3 / JS (`static/`); Inno Setup (optional for Windows); `Dockerfile` |

<details>
<summary><b>🧩 Expand to view directory structure and built-in frontend pages</b></summary>

```text
crates/
  rwms-domain/             Domain layer: aggregates, repository traits, domain_service
  rwms-application/        Application layer: auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     Infrastructure layer: SeaORM entities & repository impls, app_config, DB init & migrations
  rwms-interfaces/         Interface layer: HTTP routes, controllers, JWT middleware, AppState
  rwms-server/             Entrypoint (main.rs): composition root, logging & DB connection, Axum server
static/                    10 pages: login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      User manual, feedback guide, and documentation index
.github/workflows/         Unified release workflow (release.yml)
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 Quick Start

### Docker (Recommended)

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### Binary or Source (Rust 1.85+, Edition 2024)

```bash
# Build from source
cargo build --release

# Start the server (default 0.0.0.0:8080)
rwms
```

- **Web UI URL**: <http://localhost:8080/login.html>
- **Health Check**: <http://localhost:8080/health> (returns `{"status":"UP","service":"WMS"}`)
- **Default Credentials**: `admin` / `admin` (**Be sure to change the password and `JWT_SECRET` in production**)

> Prebuilt binaries (Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`): [Releases](https://github.com/shuying-code/rwms/releases).

---

<a id="config-api"></a>
## ⚙️ Configuration & API

### Environment Variables & Data Directory

| Variable | Description |
|---|---|
| `PORT` | Listening port (defaults to `server.port` in `application.yml`, i.e. `8080`) |
| `JWT_SECRET` | JWT signing secret (overrides `jwt.secret`, **required in production**) |
| `APP_ENV` | Runtime environment (`dev` / `test` / `prod`) |
| `RUST_LOG` | Log level filter (e.g. `info`, `debug`) |

Location of the SQLite database `wms.db` and daily rolling log `wms.log`: Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/` (for Docker, mount a volume to `/wms`).

### REST API Overview

- **Public routes**: `GET /` · `GET /health` · `POST /api/login`
- **Protected routes** (require `Authorization: Bearer <token>`):

| Resource | Endpoints |
|---|---|
| Logout | `POST /api/logout` |
| Materials / Categories / Warehouses / Suppliers / Customers | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update` (`materials` / `categories` / `warehouses` / `suppliers` / `customers`) |
| Inbound / Outbound Orders | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| Inventory Query | `GET /api/stocks` (multi-condition filtering + pagination) |

---

<a id="faq"></a>
## ❓ FAQ

<details>
<summary><b>Do I need to install an external database? What are the default credentials?</b></summary>
No. The embedded SQLite database automatically creates `wms.db` and its tables on first startup. The default account is `admin` / `admin`; please change the password and `JWT_SECRET` before production use.
</details>

<details>
<summary><b>What if the port is already in use? Where is the data directory?</b></summary>
Set `PORT=9090` or update `server.port` in `application.yml`. Data is stored in `C:\ProgramData\wms` on Windows and `/wms` on Linux / macOS.
</details>

---

<a id="community"></a>
## 📚 Docs & Feedback

- 📖 [User Manual (Chinese)](docs/用户操作手册.md) · [Deployment Guide](DEPLOYMENT.md) · [Feedback Guide](docs/FEEDBACK.md) · [Docs Index](docs/README.md)
- 🐛 [Open an Issue](https://github.com/shuying-code/rwms/issues/new/choose) (maintainers typically triage issues once a week)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contributing](CONTRIBUTING.md) · 🔐 [Security Policy](SECURITY.md) · ⚖️ [Code of Conduct](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributors & Trends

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
  <p>⭐ If <b>rwms</b> helps you, please give it a Star to support open-source development!</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More Open-Source Projects (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Back to top</a>)</p>
