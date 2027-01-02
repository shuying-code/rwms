<p align="center">🌐 <b>Sprache</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# rwms (Lagerverwaltungssystem in Rust)

Ein **lokales Lagerverwaltungssystem (WMS) als einzelne Binärdatei ohne externe Datenbank**, geschrieben in **Rust + Axum + SeaORM**.
Es enthält **SQLite**, ein vollständiges Web-Frontend (HTML/CSS/JS) und JWT-Authentifizierung — **sofort einsatzbereit, als ein einziges Binary bereitstellbar** — unter Windows / macOS / Linux.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/rwms/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/rwms?display_name=tag">
</p>

> Local-first: Die Daten liegen in einer lokalen SQLite-Datei — keine MySQL-/PostgreSQL-Installation, kein Cloud-Konto; einfach starten.

---

## Warum rwms

- **Einzelnes Binary + integriertes SQLite**: keine externe DB, keine Middleware — eine exe aus `cargo build --release` genügt.
- **Vollständige Web-UI**: Anmeldung, Dashboard sowie Seiten für Materialien / Kategorien / Lager / Lieferanten / Kunden / Eingang / Ausgang / Bestand sofort nutzbar.
- **DDD-4-Schichten-Architektur**: interfaces → application → domain ← infrastructure; klare Grenzen, leicht zu warten und zu erweitern.
- **JWT-Authentifizierung + Middleware**: öffentliche und geschützte Routen getrennt, Bearer-Token-Prüfung.

---

## Funktionen

- **Authentifizierung**: `POST /api/login` für ein JWT; `POST /api/logout`; geschützte APIs laufen über die JWT-Middleware.
- **Materialien**: Liste / Detail / Anlegen / Ändern / Löschen (paginiert).
- **Kategorien**: CRUD für Materialkategorien.
- **Lager**: Verwaltung mehrerer Lager.
- **Lieferanten**: Verwaltung von Lieferantendaten.
- **Kunden**: Verwaltung von Kundendaten.
- **Eingangsbelege**: Anlegen (mit Positionen), Liste, Detail, Prüfung (genehmigen/ablehnen), Löschen, Positionsabfrage.
- **Ausgangsbelege**: Anlegen (mit Positionen), Liste, Detail, Prüfung (genehmigen/ablehnen), Löschen, Positionsabfrage.
- **Bestandsabfrage**: Filter nach mehreren Kriterien + Paginierung.
- **Health-Check**: `GET /health` liefert `{"status":"UP"}` für Container-/K8s-Probes.

## Technologie-Stack und Architektur

| Schicht | Technologie / Hinweis |
|---|---|
| Web-Framework | `axum 0.7` (Routing, Extractor, Middleware) |
| Async-Runtime | `tokio 1` (full) |
| ORM / Datenbank | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, vollständig lokal) |
| Serialisierung | `serde` / `serde_json` |
| Authentifizierung | `jsonwebtoken` (JWT) + `auth_middleware` |
| Konfiguration | `application.yml` + `dotenvy` |
| Logging | `tracing` / `tracing-subscriber` / `tracing-appender` (rotierende Logdateien) |
| Frontend | Reines HTML5 + CSS3 + JavaScript (`static/`, ausgeliefert via `ServeDir`) |
| Installer | Inno Setup (Windows, optional) |

**DDD-4-Schichten-Architektur**

```
interfaces (HTTP/Router/DTO/Handlers)
      │
      ▼
application (Service-Use-Case-Orchestrierung)
      │
      ▼
domain (Aggregate / Repository trait / Domain Service)
      ▲
      │
infrastructure (SeaORM-Repo-Implementierung / Konfiguration / Datenbank)
```

### Warum nach Crate aufteilen — Paralleler Multi-Crate-Build mit Cargo Workspace

Die Parallelitäts- und inkrementelle Cache-Einheit von Cargo ist das **Crate** (nicht einzelne `.rs`-Dateien). In einem einzelnen Crate stauen sich Proc-Macro-Expansion (`DeriveEntityModel` / `DeriveActiveModel`), generische Monomorphisierung (`axum::Router`) und Typprüfung gemeinsam, und eine einzige Änderung invalidiert das gesamte Crate. Ein breiter, flacher DAG lässt unabhängige Stränge parallel kompilieren, sobald die vorgelagerten `.rmeta`-Metadaten vorliegen (ohne auf LLVM-Codegen zu warten). Zusammen mit `default-members = ["crates/rwms-server"]` und abgestuften Profilen (`[profile.dev]` mit `debug = "line-tables-only"` + `opt-level = 1` für Abhängigkeiten, `[profile.release-fast]` sowie `[profile.release]` mit `thin LTO` / `lto = "thin"`) ist das die gängigste Build-Beschleunigung mit dem höchsten ROI in Rust.

Die Aufteilung von `rwms` löst die Kopplung von 120 `.rs`-Dateien (11 `SeaORM`-Entitätsmodelle mit Proc-Macros, 11 SQLx-Repositories und 10 generische `Axum`-Controller) in einem einzigen Crate. Durch dynamisches Dispatching via `Arc<dyn *Repository>` sowie `jwt_utils` in `rwms-application` und `AppState` in `rwms-interfaces` kompilieren der **Web-Strang (`rwms-application` → `rwms-interfaces`) und der ORM-Strang (`rwms-infrastructure`) zu 100 % parallel** ohne gegenseitige Abhängigkeit:

```mermaid
flowchart BT
    subgraph L0["L0: Reine Domain (null SeaORM / Axum / Tokio, 1–2s .rmeta)"]
        rwms_domain["rwms-domain<br/>Aggregate + 12 Repository Trait"]
    end

    subgraph L1["L1: Web und ORM 100 % parallel (Doppelstrang)"]
        subgraph WebTrack["Strang A: App und Axum HTTP (null SeaORM)"]
            rwms_application["rwms-application<br/>Service + jwt_utils"]
            rwms_interfaces["rwms-interfaces<br/>10 Controller + AppState + axum"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Strang B: SeaORM-Makros und Persistenz (null Axum)"]
            rwms_infrastructure["rwms-infrastructure<br/>11 SeaORM-Modelle + SQLx + app_config"]
        end
    end

    subgraph L2["L2: Schlanke DI-Startschicht (default-members)"]
        rwms_server["rwms-server<br/>bin: rwms, build_app_state()"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

| Schicht / Crate | Isolierte schwere Abhängigkeiten & Grenze | Direkter Nutzen |
|---|---|---|
| `crates/rwms-domain` | Aggregate, Value Objects, Domain-Services, `#[async_trait]`-Repository-Traits; **null `sea-orm` / null `axum` / null `tokio`** | Kompiliert zuerst, liefert `.rmeta` in ~1–2s und gibt alle nachgelagerten Stränge frei |
| `crates/rwms-application` | 9 Anwendungsservices, `ServiceError`, `jwt_utils`; hängt nur von `rwms-domain` + leichten Crates ab | Isoliert Use-Case-Orchestrierung ohne Web- oder DB-Abhängigkeiten |
| `crates/rwms-interfaces` | DTOs, 10 `axum`-Controller, `auth_middleware`, `routes.rs`, `AppState`; isoliert `axum` / `axum-extra` / `tower` / `tower-http` (**null `sea-orm`**) | Bildet den Web-Strang, parallel zu `rwms-infrastructure` |
| `crates/rwms-infrastructure` | 11 `SeaORM`-Proc-Macro-Modelle, 11 `SeaOrm*Repository`-Impls, `database.rs`, `database_init.rs`, `app_config.rs`; isoliert `sea-orm` / `sqlx-sqlite` / `serde_yaml` / `dotenvy` | Bildet den ORM-Strang; Makros und SQLx blockieren die Web-Schicht nicht |
| `crates/rwms-server` (`bin: rwms`) | Schlanke Composition Root: `main.rs` + DI-Verdrahtung `build_app_state()` | Hält `Dockerfile` und Cross-Platform-CI unverändert und bewahrt Laufzeitpfade `application.yml` / `static/` |

**Vorteile beim inkrementellen Build:**
- Änderungen an HTTP-Routen, DTOs oder Controllern kompilieren `SeaORM`-Proc-Macros und Entitätsmodelle **nicht** neu.
- Änderungen an SQL, Schema oder Konfiguration kompilieren `Axum`-Controller und Middleware **nicht** neu.
- Das schlanke `rwms-server` wird in **~1s** neu gelinkt.

## Frontend-Seiten

Seiten in `static/`: `login.html` (Anmeldung), `index.html` (Start), `material.html` (Materialien), `category.html` (Kategorien), `warehouse.html` (Lager), `supplier.html` (Lieferanten), `customer.html` (Kunden), `inorder.html` (Eingang), `outorder.html` (Ausgang), `stock.html` (Bestand).

## Unterstützte Plattformen

| Plattform | Status | Hinweis |
|---|---|---|
| Windows x64 | ✅ | Empfohlen; Inno-Setup-Installer-Skript enthalten |
| macOS (Intel / Apple Silicon) | ✅ CI-Build | Universal-Binary via `release.yml` |
| Linux x64 | ✅ CI-Build | Standard-Datenverzeichnis `/wms` (mountbares Volume) |

## Build

Erfordert Rust **1.85+** (`edition = "2024"`).

```bash
cargo build --release
```

### Windows (MSVC)

```powershell
# Benötigt Visual Studio Build Tools (C++ und Windows SDK)
cargo build --release
```

### macOS / Linux

```bash
cargo build --release
```

## Vorgefertigte / plattformübergreifende Artefakte

- **Releases**: <https://github.com/shuying-code/rwms/releases> (Windows / macOS universal / Linux x64).
- **Vereinheitlichter Release-Workflow**: `.github/workflows/release.yml` (`Release Build`) baut Artefakte für drei Plattformen und GHCR-Images manuell oder per Tag `vXX.XX.XX` inkl. `SHA256SUMS.txt`.
- **Container-Image (GHCR)**:

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
# http://localhost:8080/login.html im Browser öffnen
```

## Verwendung

```bash
rwms                 # Server starten (Standard 0.0.0.0:8080)
```

- URL: <http://localhost:8080/login.html>
- Standardkonto: `admin` / `admin` (**in Produktion unbedingt ändern**)
- Health-Check: <http://localhost:8080/health>

Beim Start wird `wms.db` im Datenverzeichnis angelegt und Tabellen automatisch erstellt (Schema und Migrationen beim ersten Start).

## Konfiguration

Die Konfiguration stammt aus `application.yml` (umschaltbar via `APP_ENV`). Häufige Umgebungsvariablen:

| Variable | Beschreibung |
|---|---|
| `PORT` | Listen-Port (Standard `server.port` aus `application.yml`, also 8080) |
| `JWT_SECRET` | JWT-Secret (überschreibt `jwt.secret`; **in Produktion erforderlich**) |
| `APP_ENV` | Umgebung (dev / test / prod) |
| `RUST_LOG` | Log-Level-Filter (z. B. `info`, `debug`) |

## Datenbank und Datenverzeichnis

Der Speicherort der SQLite-Datei `wms.db` hängt von der Plattform ab:

| Plattform | Pfad |
|---|---|
| Windows | `C:\ProgramData\wms\wms.db` |
| Linux / macOS | `/wms/wms.db` (Docker: Volume nach `/wms` mounten) |

Logdateien liegen im selben Verzeichnis wie die Datenbank (`wms.log`, tägliche Rotation).

## API-Überblick

**Öffentliche Routen (ohne Auth)**: `GET /`, `GET /health`, `POST /api/login`.

**Geschützte Routen (erfordern `Authorization: Bearer <token>`)**:

| Ressource | Endpunkte |
|---|---|
| Abmelden | `POST /api/logout` |
| Materialien | `GET/POST /api/materials`, `GET/DELETE /api/materials/:id`, `POST /api/materials/update` |
| Kategorien | `GET/POST /api/categories`, `GET/DELETE /api/categories/:id`, `POST /api/categories/update` |
| Lager | `GET/POST /api/warehouses`, `GET/DELETE /api/warehouses/:id`, `POST /api/warehouses/update` |
| Lieferanten | `GET/POST /api/suppliers`, `GET/DELETE /api/suppliers/:id`, `POST /api/suppliers/update` |
| Kunden | `GET/POST /api/customers`, `GET/DELETE /api/customers/:id`, `POST /api/customers/update` |
| Eingang | `GET/POST /api/in-orders`, `GET/DELETE /api/in-orders/:id`, `POST /api/in-orders/audit`, `GET /api/in-orders/:id/items` |
| Ausgang | `GET/POST /api/out-orders`, `GET/DELETE /api/out-orders/:id`, `POST /api/out-orders/audit`, `GET /api/out-orders/:id/items` |
| Bestand | `GET /api/stocks` |

## Projektstruktur

```
crates/
  rwms-domain/             Domänenschicht: Aggregate, Value Objects, Repository-Traits, Domain Services
  rwms-application/        Anwendungsschicht: Use-Case-Services und DTOs
  rwms-infrastructure/     Infrastruktur: SeaORM-Modelle/Repositories, Konfiguration, DB-Init
  rwms-interfaces/         Schnittstellenschicht: HTTP-Routen, Controller, JWT-Middleware, AppState
  rwms-server/             Einstiegspunkt (main.rs): Composition Root und Axum-HTTP-Server
static/                    Frontend-Seiten (HTML/CSS/JS, 10 Seiten)
docs/                      Benutzerhandbuch, Feedback-Leitfaden, Doku-Index
.github/workflows/         vereinheitlichter Release-Workflow (release.yml)
application.yml            App-Konfiguration
Dockerfile                 Container-Image-Build
installer.iss / setup.iss  Inno-Setup-Skripte (Windows)
build.ps1                  lokales Packaging-Skript (Windows)
```

## Verifikation

- `GET /health` liefert `{"status":"UP","service":"WMS"}`.
- `GET /` liefert eine Erfolgsmeldung beim Start.
- CI baut auf allen drei Plattformen (Windows / macOS / Ubuntu) erfolgreich.

## FAQ

**F: Muss ich eine Datenbank installieren?**
Nein. SQLite ist integriert; `wms.db` wird beim ersten Start erstellt und Tabellen werden angelegt.

**F: Wie lautet das Standardkonto?**
`admin` / `admin`. Vor dem echten Einsatz Passwort und `JWT_SECRET` ändern.

**F: Der Port ist belegt — was nun?**
Mit `PORT=9090` starten (oder `server.port` in `application.yml` ändern).

**F: Wo ist das Datenverzeichnis?**
Siehe „Datenbank und Datenverzeichnis"; Windows: `C:\ProgramData\wms`, Linux/macOS: `/wms`.

## Feedback (Issues)

Problem oder Vorschlag? Nutze GitHub Issues: <https://github.com/shuying-code/rwms/issues/new/choose>. Lies vor dem Einreichen den **[Feedback-Leitfaden](docs/FEEDBACK.md)**.

- **🐞 Bug-Report**: reproduzierbare Fehler, Abstürze, Ausfälle
- **💡 Funktionswunsch**: neue Funktionen oder Verbesserungen
- **❓ Frage / Feedback**: Nutzung, Konfiguration, allgemeines Feedback

> Maintainer bearbeiten Issues in der Regel **einmal pro Woche**. Je konkreter der Bericht (Version, OS, Schritte, Fehler, Minimalbeispiel), desto schneller die Behebung.

## Änderungsübersicht

- **Paralleler 5-Crate-Workspace**: aufgeteilt in `rwms-domain`, `rwms-application`, `rwms-infrastructure`, `rwms-interfaces` und `rwms-server`.
- **Vereinheitlichter Release-Workflow**: `.github/workflows/release.yml` (`Release Build`) mit `vXX.XX.XX`-Tags, `SHA256SUMS.txt` und GHCR-Image.
- **Chinesische Zeilenkommentare**: für Rust / HTML / PowerShell ergänzt.
- Erste öffentliche Version: vollständige WMS-Backend-API + integriertes Web-Frontend + JWT-Authentifizierung.
- Plattformübergreifende Builds (Windows / macOS / Linux) + Container-Image (GHCR).
- Details siehe `CHANGELOG.md` und `DEPLOYMENT.md`.

## Dokumentation

| Datei | Inhalt |
|---|---|
| `DEPLOYMENT.md` | Deployment und Paketierung |
| `docs/FEEDBACK.md` | Feedback-Leitfaden |
| `docs/README.md` | Dokumentationsindex |

## Lizenz

[MIT](LICENSE)
