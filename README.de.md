<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Rust Lagerverwaltungssystem</h1>

  <p><b>Local-first · Einzelne Binärdatei · Lagerverwaltungssystem (WMS) ohne externe Datenbank</b><br />
  Entwickelt mit Rust + Axum + SeaORM + SQLite, mit integrierter 10-seitiger Web-Oberfläche und JWT-Authentifizierung – sofort einsatzbereit.</p>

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
    <a href="#architecture"><b>Architektur</b></a> ·
    <a href="#quick-start"><b>Schnellstart</b></a> ·
    <a href="#config-api"><b>Konfiguration &amp; API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 Neueste Version herunterladen</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Issue erstellen</a> ·
    <a href="DEPLOYMENT.md">📖 Deployment-Anleitung</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Inhaltsverzeichnis</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#architecture">Architektur</a></li>
  <li><a href="#quick-start">Schnellstart</a></li>
  <li><a href="#config-api">Konfiguration &amp; API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Mitwirkende & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-first · Keine externe Middleware**  
> Die Daten liegen lokal in SQLite (`wms.db`). Weder MySQL / PostgreSQL noch ein Cloud-Konto sind nötig – Tabellen und Migrationen werden beim ersten Start automatisch erstellt.

---

<a id="highlights"></a>
## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 Einzelne Binärdatei + eingebettetes SQLite</h3>
      <p>Keine externen Datenbankabhängigkeiten. Nach <code>cargo build --release</code> genügt eine einzige ausführbare Datei; plattformübergreifend für Windows / macOS / Linux und GHCR-Container-Images.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ Integrierte 10-seitige Web-UI</h3>
      <p><code>static/</code> enthält ab Werk Login, Dashboard, Materialien, Kategorien, Lager, Lieferanten, Kunden, Wareneingang, Warenausgang und Bestandsabfrage (natives HTML/CSS/JS).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 5-Crate-DDD-4-Schichten-Architektur</h3>
      <p>Entkopplung über <code>Arc&lt;dyn *Repository&gt;</code>: Web-Schiene (<code>axum</code>) und ORM-Schiene (<code>sea-orm</code>) haben null Querabhängigkeiten und kompilieren zu 100 % parallel.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 JWT-Auth + Health Probe</h3>
      <p>Strikte Trennung von öffentlichen und geschützten Routen mit Bearer-Token-Middleware. Bietet <code>GET /health</code> für Container- und Kubernetes-Liveness-Probes.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Architektur

**Paralleler 5-Crate Cargo Workspace & DDD-Doppelgleis**

```mermaid
flowchart BT
    subgraph L0["L0: Reine Domänenschicht (ohne SeaORM / Axum / Tokio)"]
        rwms_domain["rwms-domain (Aggregate + 12 Repository Traits)"]
    end

    subgraph L1["L1: Parallele Web- und ORM-Schienen"]
        subgraph WebTrack["Schiene A: Anwendung & Axum HTTP (ohne SeaORM)"]
            rwms_application["rwms-application (Services + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 Controller + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Schiene B: SeaORM & Persistenz (ohne Axum)"]
            rwms_infrastructure["rwms-infrastructure (11 SeaORM-Modelle + SQLx)"]
        end
    end

    subgraph L2["L2: Dünne DI-Startschicht"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### Tech-Stack-Überblick

| Schicht | Technologie / Beschreibung |
|---|---|
| Web-Framework | `axum 0.7` (Routing, Extraktoren, Middleware) |
| Async-Runtime | `tokio 1` (full) |
| ORM / Datenbank | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, rein lokal) |
| Auth / Config / Logging | `jsonwebtoken` + `auth_middleware`; `application.yml` + `dotenvy`; rotierende `tracing`-Logs |
| Frontend & Paketierung | Natives HTML5 / CSS3 / JS (`static/`); Inno Setup (optional für Windows); `Dockerfile` |

<details>
<summary><b>🧩 Verzeichnisstruktur und integrierte Frontend-Seiten anzeigen</b></summary>

```text
crates/
  rwms-domain/             Domänenschicht: Aggregate, Repository-Traits, domain_service
  rwms-application/        Anwendungsschicht: auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     Infrastruktur: SeaORM-Entitäten & -Repositories, app_config, DB-Init & Migrationen
  rwms-interfaces/         Schnittstellenschicht: HTTP-Routen, Controller, JWT-Middleware, AppState
  rwms-server/             Einstiegspunkt (main.rs): Composition Root, Logging & DB-Verbindung, Axum-Server
static/                    10 Seiten: login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      Benutzerhandbuch, Feedback-Leitfaden und Dokumentationsindex
.github/workflows/         Einheitlicher Release-Workflow (release.yml)
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 Schnellstart

### Docker (empfohlen)

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### Binärdatei oder aus dem Quellcode (Rust 1.85+, Edition 2024)

```bash
# Aus dem Quellcode bauen
cargo build --release

# Server starten (Standard 0.0.0.0:8080)
rwms
```

- **Weboberfläche**: <http://localhost:8080/login.html>
- **Health Check**: <http://localhost:8080/health> (liefert `{"status":"UP","service":"WMS"}`)
- **Standard-Zugangsdaten**: `admin` / `admin` (**Passwort und `JWT_SECRET` im Produktivbetrieb unbedingt ändern**)

> Vorkompilierte Binaries (Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`): [Releases](https://github.com/shuying-code/rwms/releases).

---

<a id="config-api"></a>
## ⚙️ Konfiguration & API

### Umgebungsvariablen und Datenverzeichnis

| Variable | Beschreibung |
|---|---|
| `PORT` | Lauschender Port (Standard aus `server.port` in `application.yml`, d. h. `8080`) |
| `JWT_SECRET` | JWT-Signaturschlüssel (überschreibt `jwt.secret`, **im Produktivbetrieb erforderlich**) |
| `APP_ENV` | Umgebungskennung (`dev` / `test` / `prod`) |
| `RUST_LOG` | Log-Level-Filter (z. B. `info`, `debug`) |

Speicherort der SQLite-Datenbank `wms.db` und der täglich rotierenden Logs `wms.log`: Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/` (bei Docker wird ein Volume-Mount nach `/wms` empfohlen).

### REST-API-Überblick

- **Öffentliche Routen**: `GET /` · `GET /health` · `POST /api/login`
- **Geschützte Routen** (`Authorization: Bearer <token>` erforderlich):

| Ressource | Endpunkte |
|---|---|
| Logout | `POST /api/logout` |
| Materialien / Kategorien / Lager / Lieferanten / Kunden | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update` (`materials` / `categories` / `warehouses` / `suppliers` / `customers`) |
| Wareneingang / Warenausgang | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| Bestandsabfrage | `GET /api/stocks` (Mehrfachfilter + Paginierung) |

---

<a id="faq"></a>
## ❓ Häufige Fragen

<details>
<summary><b>Muss eine externe Datenbank installiert werden? Wie lautet das Standardkonto?</b></summary>
Nein. Das eingebettete SQLite legt `wms.db` und alle Tabellen beim ersten Start automatisch an. Standardkonto ist `admin` / `admin`; bitte Passwort und `JWT_SECRET` vor dem Produktiveinsatz ändern.
</details>

<details>
<summary><b>Was tun, wenn der Port belegt ist? Wo liegt das Datenverzeichnis?</b></summary>
Starten Sie mit `PORT=9090` oder passen Sie `server.port` in `application.yml` an. Die Daten liegen unter Windows in `C:\ProgramData\wms` und unter Linux / macOS in `/wms`.
</details>

---

<a id="community"></a>
## 📚 Dokumentation & Feedback

- 📖 [Benutzerhandbuch (Chinesisch)](docs/用户操作手册.md) · [Deployment-Anleitung](DEPLOYMENT.md) · [Feedback-Leitfaden](docs/FEEDBACK.md) · [Dokumentationsindex](docs/README.md)
- 🐛 [Issue erstellen](https://github.com/shuying-code/rwms/issues/new/choose) (Maintainer bearbeiten Anfragen in der Regel einmal wöchentlich)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Mitwirken](CONTRIBUTING.md) · 🔐 [Sicherheitsrichtlinie](SECURITY.md) · ⚖️ [Verhaltenskodex](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Mitwirkende & Trends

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
  <p>⭐ Wenn dir <b>rwms</b> weiterhilft, freuen wir uns über einen Star zur Unterstützung der Open-Source-Entwicklung!</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Weitere Projekte (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Nach oben</a>)</p>
