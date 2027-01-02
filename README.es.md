<p align="center">🌐 <b>Idioma</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# rwms (Sistema de Gestión de Almacenes en Rust)

Un **sistema de gestión de almacenes (WMS) local, de un solo binario y sin base de datos externa**, escrito en **Rust + Axum + SeaORM**.
Incorpora **SQLite**, un frontend web completo (HTML/CSS/JS) y autenticación JWT — **listo para usar y desplegar como un único binario** — en Windows / macOS / Linux.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/rwms/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/rwms?display_name=tag">
</p>

> Local primero: los datos se almacenan en un archivo SQLite local — sin instalar MySQL/PostgreSQL ni cuenta en la nube; simplemente ejecútalo.

---

## Por qué rwms

- **Un solo binario + SQLite integrado**: sin base de datos externa ni middleware — basta un exe de `cargo build --release`.
- **Interfaz web completa**: inicio de sesión, panel, páginas de materiales / categorías / almacenes / proveedores / clientes / entradas / salidas / inventario listas para usar.
- **Arquitectura DDD de 4 capas**: interfaces → aplicación → dominio ← infraestructura; límites claros, fácil de mantener y ampliar.
- **Autenticación JWT + middleware**: rutas públicas y protegidas separadas, con validación de Bearer token.

---

## Funciones

- **Autenticación**: `POST /api/login` para obtener un JWT; `POST /api/logout`; las API protegidas pasan por el middleware JWT.
- **Materiales**: listar / detalle / crear / actualizar / eliminar (paginado).
- **Categorías**: CRUD de categorías de materiales.
- **Almacenes**: gestión de múltiples almacenes.
- **Proveedores**: gestión de información de proveedores.
- **Clientes**: gestión de información de clientes.
- **Órdenes de entrada**: crear (con líneas), listar, detalle, auditar (aprobar/rechazar), eliminar, consultar líneas.
- **Órdenes de salida**: crear (con líneas), listar, detalle, auditar (aprobar/rechazar), eliminar, consultar líneas.
- **Consulta de inventario**: filtros por múltiples condiciones + paginación.
- **Verificación de estado**: `GET /health` devuelve `{"status":"UP"}` para sondas de contenedor/K8s.

## Tecnologías y arquitectura

| Capa | Tecnología / Notas |
|---|---|
| Framework web | `axum 0.7` (rutas, extractores, middleware) |
| Runtime asíncrono | `tokio 1` (full) |
| ORM / base de datos | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, totalmente local) |
| Serialización | `serde` / `serde_json` |
| Autenticación | `jsonwebtoken` (JWT) + `auth_middleware` |
| Configuración | `application.yml` + `dotenvy` |
| Registro | `tracing` / `tracing-subscriber` / `tracing-appender` (logs rotativos) |
| Frontend | HTML5 + CSS3 + JavaScript nativos (`static/`, servido por `ServeDir`) |
| Instalador | Inno Setup (Windows, opcional) |

**Arquitectura DDD de 4 capas**

```
interfaces (HTTP/Router/DTO/Handlers)
      │
      ▼
application (orquestación de casos de uso Service)
      │
      ▼
domain (Aggregate / Repository trait / Domain Service)
      ▲
      │
infrastructure (implementación SeaORM Repo / configuración / base de datos)
```

### Por qué dividir por Crate — compilación paralela multi-crate con Cargo Workspace

La unidad de concurrencia y caché incremental de Cargo es el **Crate** (no los archivos `.rs` individuales). En un único crate, la expansión de proc-macros (`DeriveEntityModel` / `DeriveActiveModel`), la monomorfización genérica (`axum::Router`) y la comprobación de tipos se bloquean juntas, y editar un solo archivo invalida todo el crate. Un DAG amplio y plano permite que ramas independientes se compilen en paralelo en cuanto se emite el metadato `.rmeta` superior (sin esperar al codegen de LLVM). Junto con `default-members = ["crates/rwms-server"]` y perfiles escalonados (`[profile.dev]` con `debug = "line-tables-only"` + `opt-level = 1` en dependencias, `[profile.release-fast]` y `[profile.release]` con `thin LTO` / `lto = "thin"`), es la optimización más común y con mayor ROI en Rust.

Dividir `rwms` resuelve el acoplamiento de 120 archivos `.rs` (11 modelos de entidad `SeaORM` con proc-macros, 11 repositorios SQLx y 10 controladores genéricos `Axum`) en un solo crate. Gracias al despacho dinámico `Arc<dyn *Repository>`, junto con `jwt_utils` en `rwms-application` y `AppState` en `rwms-interfaces`, la **rama Web (`rwms-application` → `rwms-interfaces`) y la rama ORM (`rwms-infrastructure`) se compilan 100% en paralelo** sin dependencias cruzadas:

```mermaid
flowchart BT
    subgraph L0["L0: Dominio puro (cero SeaORM / Axum / Tokio, 1–2s .rmeta)"]
        rwms_domain["rwms-domain<br/>Agregados + 12 Repository Trait"]
    end

    subgraph L1["L1: Web y ORM 100% en paralelo (doble rama)"]
        subgraph WebTrack["Rama A: App y Axum HTTP (cero SeaORM)"]
            rwms_application["rwms-application<br/>Service + jwt_utils"]
            rwms_interfaces["rwms-interfaces<br/>10 Controladores + AppState + axum"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Rama B: Macros SeaORM y persistencia (cero Axum)"]
            rwms_infrastructure["rwms-infrastructure<br/>11 Modelos SeaORM + SQLx + app_config"]
        end
    end

    subgraph L2["L2: Capa ligera de arranque DI (default-members)"]
        rwms_server["rwms-server<br/>bin: rwms, build_app_state()"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

| Capa / Crate | Dependencias pesadas aisladas y límite de desacoplo | Beneficio directo |
|---|---|---|
| `crates/rwms-domain` | Agregados, objetos de valor, servicios de dominio, traits de repositorio `#[async_trait]`; **cero `sea-orm` / cero `axum` / cero `tokio`** | Compila primero y genera `.rmeta` en ~1–2s para desbloquear el resto |
| `crates/rwms-application` | 9 servicios de aplicación, `ServiceError`, `jwt_utils`; solo depende de `rwms-domain` + crates ligeros | Aísla la orquestación de casos de uso sin deps Web ni BD |
| `crates/rwms-interfaces` | DTOs, 10 controladores `axum`, `auth_middleware`, `routes.rs`, `AppState`; aísla `axum` / `axum-extra` / `tower` / `tower-http` (**cero `sea-orm`**) | Forma la rama Web, en paralelo con `rwms-infrastructure` |
| `crates/rwms-infrastructure` | 11 modelos de entidad `SeaORM` (proc-macros), 11 impls `SeaOrm*Repository`, `database.rs`, `database_init.rs`, `app_config.rs`; aísla `sea-orm` / `sqlx-sqlite` / `serde_yaml` / `dotenvy` | Forma la rama ORM; macros y SQLx no bloquean la capa Web |
| `crates/rwms-server` (`bin: rwms`) | Raíz de composición ligera: `main.rs` + cableado DI `build_app_state()` | Mantiene `Dockerfile` y CI multiplataforma sin cambios y preserva rutas `application.yml` / `static/` |

**Ganancias en compilación incremental:**
- Cambiar rutas HTTP, DTOs o controladores **no** recompila proc-macros ni modelos `SeaORM`.
- Cambiar SQL, esquema o configuración **no** recompila controladores ni middleware `Axum`.
- El ligero `rwms-server` se vuelve a enlazar en **~1s**.

## Páginas del frontend

Páginas en `static/`: `login.html` (inicio de sesión), `index.html` (inicio), `material.html` (materiales), `category.html` (categorías), `warehouse.html` (almacenes), `supplier.html` (proveedores), `customer.html` (clientes), `inorder.html` (entradas), `outorder.html` (salidas), `stock.html` (inventario).

## Plataformas compatibles

| Plataforma | Estado | Notas |
|---|---|---|
| Windows x64 | ✅ | Recomendado; también incluye script de instalador Inno Setup |
| macOS (Intel / Apple Silicon) | ✅ compilación CI | Binario universal generado por `release.yml` |
| Linux x64 | ✅ compilación CI | Directorio de datos por defecto `/wms` (volumen montable) |

## Compilación

Requiere Rust **1.85+** (`edition = "2024"`).

```bash
cargo build --release
```

### Windows (MSVC)

```powershell
# Requiere Visual Studio Build Tools (C++ y Windows SDK)
cargo build --release
```

### macOS / Linux

```bash
cargo build --release
```

## Artefactos precompilados / multiplataforma

- **Releases**: <https://github.com/shuying-code/rwms/releases> (Windows / macOS universal / Linux x64).
- **Flujo de lanzamiento unificado**: `.github/workflows/release.yml` (`Release Build`) compila artefactos para tres plataformas e imagen GHCR manualmente o por tag `vXX.XX.XX`, generando `SHA256SUMS.txt`.
- **Imagen de contenedor (GHCR)**:

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
# abre http://localhost:8080/login.html
```

## Uso

```bash
rwms                 # inicia el servidor (por defecto 0.0.0.0:8080)
```

- URL: <http://localhost:8080/login.html>
- Cuenta por defecto: `admin` / `admin` (**cámbiala en producción**)
- Verificación de estado: <http://localhost:8080/health>

Al iniciar crea `wms.db` en el directorio de datos y genera las tablas automáticamente (esquema y migraciones en el primer arranque).

## Configuración

La configuración proviene de `application.yml` (cambia con `APP_ENV`). Variables de entorno habituales:

| Variable | Descripción |
|---|---|
| `PORT` | Puerto de escucha (por defecto `server.port` en `application.yml`, es decir, 8080) |
| `JWT_SECRET` | Secreto JWT (sobrescribe `jwt.secret`; **obligatorio en producción**) |
| `APP_ENV` | Entorno (dev / test / prod) |
| `RUST_LOG` | Filtro de nivel de log (p. ej. `info`, `debug`) |

## Base de datos y directorio de datos

La ubicación del archivo SQLite `wms.db` depende de la plataforma:

| Plataforma | Ruta |
|---|---|
| Windows | `C:\ProgramData\wms\wms.db` |
| Linux / macOS | `/wms/wms.db` (Docker: monta un volumen en `/wms`) |

Los logs se guardan en el mismo directorio que la base de datos (`wms.log`, rotación diaria).

## Resumen de la API

**Rutas públicas (sin autenticación)**: `GET /`, `GET /health`, `POST /api/login`.

**Rutas protegidas (requieren `Authorization: Bearer <token>`)**:

| Recurso | Endpoints |
|---|---|
| Cierre de sesión | `POST /api/logout` |
| Materiales | `GET/POST /api/materials`, `GET/DELETE /api/materials/:id`, `POST /api/materials/update` |
| Categorías | `GET/POST /api/categories`, `GET/DELETE /api/categories/:id`, `POST /api/categories/update` |
| Almacenes | `GET/POST /api/warehouses`, `GET/DELETE /api/warehouses/:id`, `POST /api/warehouses/update` |
| Proveedores | `GET/POST /api/suppliers`, `GET/DELETE /api/suppliers/:id`, `POST /api/suppliers/update` |
| Clientes | `GET/POST /api/customers`, `GET/DELETE /api/customers/:id`, `POST /api/customers/update` |
| Entradas | `GET/POST /api/in-orders`, `GET/DELETE /api/in-orders/:id`, `POST /api/in-orders/audit`, `GET /api/in-orders/:id/items` |
| Salidas | `GET/POST /api/out-orders`, `GET/DELETE /api/out-orders/:id`, `POST /api/out-orders/audit`, `GET /api/out-orders/:id/items` |
| Inventario | `GET /api/stocks` |

## Estructura del proyecto

```
crates/
  rwms-domain/             capa de dominio: agregados, objetos de valor, traits de repositorio, servicios de dominio
  rwms-application/        capa de aplicación: servicios de casos de uso y DTO
  rwms-infrastructure/     infraestructura: modelos/repositorios SeaORM, configuración e inicialización de BD
  rwms-interfaces/         capa de interfaces: rutas HTTP, controladores, middleware JWT, AppState
  rwms-server/             punto de entrada (main.rs): composición de dependencias y servidor Axum
static/                    páginas frontend (HTML/CSS/JS, 10 páginas)
docs/                      manual de usuario, guía de comentarios, índice
.github/workflows/         flujo de lanzamiento unificado (release.yml)
application.yml            configuración de la aplicación
Dockerfile                 construcción de imagen de contenedor
installer.iss / setup.iss  scripts de Inno Setup (Windows)
build.ps1                  script local de empaquetado (Windows)
```

## Verificación

- `GET /health` devuelve `{"status":"UP","service":"WMS"}`.
- `GET /` devuelve un mensaje de inicio correcto.
- La CI compila en las tres plataformas (Windows / macOS / Ubuntu).

## Preguntas frecuentes (FAQ)

**P: ¿Necesito instalar una base de datos?**
No. SQLite está integrado; `wms.db` se crea y las tablas se construyen al primer arranque.

**P: ¿Cuál es la cuenta por defecto?**
`admin` / `admin`. Cambia la contraseña y `JWT_SECRET` antes del uso real.

**P: El puerto está ocupado, ¿qué hago?**
Inicia con `PORT=9090` (o cambia `server.port` en `application.yml`).

**P: ¿Dónde está el directorio de datos?**
Ver «Base de datos y directorio de datos»; Windows es `C:\ProgramData\wms`, Linux/macOS es `/wms`.

## Comentarios (Issues)

¿Encontraste un problema o tienes una sugerencia? Usa GitHub Issues: <https://github.com/shuying-code/rwms/issues/new/choose>. Lee la **[guía de comentarios](docs/FEEDBACK.md)** antes de enviar.

- **🐞 Reporte de error**: errores reproducibles, fallos, crashes
- **💡 Solicitud de función**: nuevas funciones o mejoras
- **❓ Consulta / comentarios**: uso, configuración, opiniones generales

> Los mantenedores suelen atender los issues **una vez por semana**. Cuanto más específico sea el informe (versión, SO, pasos, errores, ejemplo mínimo), más rápida será la corrección.

## Resumen de cambios

- **Workspace paralelo de 5 crates**: dividido en `rwms-domain`, `rwms-application`, `rwms-infrastructure`, `rwms-interfaces` y `rwms-server`.
- **Flujo de lanzamiento unificado**: `.github/workflows/release.yml` (`Release Build`) con tags `vXX.XX.XX`, `SHA256SUMS.txt` e imagen GHCR.
- **Comentarios en chino línea por línea**: añadidos en fuentes Rust / HTML / PowerShell.
- Primera versión pública: API backend WMS completa + frontend web integrado + autenticación JWT.
- Compilaciones multiplataforma (Windows / macOS / Linux) + imagen de contenedor (GHCR).
- Ver `CHANGELOG.md` y `DEPLOYMENT.md` para más detalles.

## Documentación

| Archivo | Contenido |
|---|---|
| `DEPLOYMENT.md` | Despliegue y empaquetado |
| `docs/FEEDBACK.md` | Guía de comentarios |
| `docs/README.md` | Índice de documentación |

## Licencia

[MIT](LICENSE)
