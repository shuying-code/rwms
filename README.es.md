<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Sistema de Gestión de Almacenes en Rust</h1>

  <p><b>Local-first · Binario único · Sistema de gestión de almacenes (WMS) sin bases de datos externas</b><br />
  Construido con Rust + Axum + SeaORM + SQLite, con interfaz web de 10 páginas y autenticación JWT integradas, listo para usar.</p>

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
    <a href="#highlights"><b>Características</b></a> ·
    <a href="#architecture"><b>Arquitectura</b></a> ·
    <a href="#quick-start"><b>Inicio rápido</b></a> ·
    <a href="#config-api"><b>Configuración y API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Comentarios</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 Descargar última versión</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Abrir un Issue</a> ·
    <a href="DEPLOYMENT.md">📖 Guía de despliegue</a> ·
    <a href="CHANGELOG.md">📜 Registro de cambios</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Tabla de contenidos</kbd></summary>
  <ul>
  <li><a href="#highlights">Características</a></li>
  <li><a href="#architecture">Arquitectura</a></li>
  <li><a href="#quick-start">Inicio rápido</a></li>
  <li><a href="#config-api">Configuración y API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Comentarios</a></li>
  <li><a href="#contributors-trends">Colaboradores y tendencias</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-first · Sin middleware externo**  
> Los datos se almacenan localmente en SQLite (`wms.db`). No requiere instalar MySQL / PostgreSQL ni crear cuentas en la nube; las tablas y migraciones se crean automáticamente en el primer inicio.

---

<a id="highlights"></a>
## ✨ Características principales

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 Binario único + SQLite integrado</h3>
      <p>Cero dependencias de bases de datos externas. Tras ejecutar <code>cargo build --release</code> basta un solo ejecutable; soporte multiplataforma para Windows / macOS / Linux e imágenes de contenedor en GHCR.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ Interfaz Web integrada de 10 páginas</h3>
      <p><code>static/</code> incluye de fábrica inicio de sesión, panel principal, materiales, categorías, almacenes, proveedores, clientes, órdenes de entrada, órdenes de salida y consulta de inventario (HTML/CSS/JS nativos).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 Arquitectura DDD de 4 capas y 5 crates</h3>
      <p>Desacoplada mediante <code>Arc&lt;dyn *Repository&gt;</code>, manteniendo la línea Web (<code>axum</code>) y la línea ORM (<code>sea-orm</code>) sin dependencias cruzadas para compilación paralela de doble vía.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Autenticación JWT + Health Probe</h3>
      <p>Separación estricta entre rutas públicas y protegidas con verificación Bearer Token en middleware. Incluye <code>GET /health</code> para comprobaciones de estado en contenedores y K8s.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Arquitectura

**Cargo Workspace paralelo de 5 crates y diseño DDD de doble vía**

```mermaid
flowchart BT
    subgraph L0["L0: Capa de dominio pura (cero SeaORM / Axum / Tokio)"]
        rwms_domain["rwms-domain (Agregados + 12 Repository Traits)"]
    end

    subgraph L1["L1: Vías paralelas Web y ORM"]
        subgraph WebTrack["Vía A: Aplicación y Axum HTTP (cero SeaORM)"]
            rwms_application["rwms-application (Servicios + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 controladores + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Vía B: SeaORM y persistencia (cero Axum)"]
            rwms_infrastructure["rwms-infrastructure (11 modelos SeaORM + SQLx)"]
        end
    end

    subgraph L2["L2: Capa ligera de arranque DI"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### Resumen del stack tecnológico

| Capa | Tecnología / Descripción |
|---|---|
| Framework Web | `axum 0.7` (enrutamiento, extractores, middleware) |
| Runtime asíncrono | `tokio 1` (full) |
| ORM / Base de datos | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, totalmente local) |
| Auth / Config / Logs | `jsonwebtoken` + `auth_middleware`; `application.yml` + `dotenvy`; logs rotativos con `tracing` |
| Frontend y empaquetado | HTML5 / CSS3 / JS nativos (`static/`); Inno Setup (opcional en Windows); `Dockerfile` |

<details>
<summary><b>🧩 Desplegar estructura de directorios y páginas frontend integradas</b></summary>

```text
crates/
  rwms-domain/             Capa de dominio: agregados, traits de repositorio, domain_service
  rwms-application/        Capa de aplicación: auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     Infraestructura: entidades y repositorios SeaORM, app_config, inicialización y migraciones DB
  rwms-interfaces/         Capa de interfaz: rutas HTTP, controladores, middleware JWT, AppState
  rwms-server/             Punto de entrada (main.rs): raíz de composición, logs y conexión DB, servidor Axum
static/                    10 páginas: login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      Manual de usuario, guía de comentarios e índice de documentación
.github/workflows/         Flujo unificado de publicación (release.yml)
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 Inicio rápido

### Docker (recomendado)

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### Binario o desde el código fuente (Rust 1.85+, Edition 2024)

```bash
# Compilar desde el código fuente
cargo build --release

# Iniciar el servidor (por defecto 0.0.0.0:8080)
rwms
```

- **URL de acceso**: <http://localhost:8080/login.html>
- **Health check**: <http://localhost:8080/health> (devuelve `{"status":"UP","service":"WMS"}`)
- **Credenciales por defecto**: `admin` / `admin` (**cambia la contraseña y `JWT_SECRET` en producción**)

> Binarios precompilados (Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`): [Releases](https://github.com/shuying-code/rwms/releases).

---

<a id="config-api"></a>
## ⚙️ Configuración y API

### Variables de entorno y directorio de datos

| Variable | Descripción |
|---|---|
| `PORT` | Puerto de escucha (por defecto `server.port` en `application.yml`, es decir `8080`) |
| `JWT_SECRET` | Clave secreta JWT (sobrescribe `jwt.secret`, **obligatoria en producción**) |
| `APP_ENV` | Identificador de entorno (`dev` / `test` / `prod`) |
| `RUST_LOG` | Filtro de nivel de registro (por ejemplo `info`, `debug`) |

Ubicación de la base SQLite `wms.db` y logs diarios `wms.log`: Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/` (en Docker se recomienda montar un volumen en `/wms`).

### Resumen de la API REST

- **Rutas públicas**: `GET /` · `GET /health` · `POST /api/login`
- **Rutas protegidas** (requieren `Authorization: Bearer <token>`):

| Recurso | Endpoints |
|---|---|
| Cerrar sesión | `POST /api/logout` |
| Materiales / Categorías / Almacenes / Proveedores / Clientes | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update` (`materials` / `categories` / `warehouses` / `suppliers` / `customers`) |
| Órdenes de entrada / salida | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| Consulta de inventario | `GET /api/stocks` (filtros múltiples + paginación) |

---

<a id="faq"></a>
## ❓ Preguntas frecuentes

<details>
<summary><b>¿Necesito instalar una base de datos externa? ¿Cuál es la cuenta por defecto?</b></summary>
No. El SQLite integrado crea `wms.db` y sus tablas automáticamente en el primer inicio. La cuenta predeterminada es `admin` / `admin`; cambia la contraseña y `JWT_SECRET` antes de usarla en producción.
</details>

<details>
<summary><b>¿Qué hago si el puerto está ocupado? ¿Dónde están los datos?</b></summary>
Inicia con `PORT=9090` o modifica `server.port` en `application.yml`. Los datos se encuentran en `C:\ProgramData\wms` en Windows y en `/wms` en Linux / macOS.
</details>

---

<a id="community"></a>
## 📚 Documentación y comentarios

- 📖 [Manual de usuario (chino)](docs/用户操作手册.md) · [Guía de despliegue](DEPLOYMENT.md) · [Guía de comentarios](docs/FEEDBACK.md) · [Índice de documentación](docs/README.md)
- 🐛 [Enviar un Issue](https://github.com/shuying-code/rwms/issues/new/choose) (los mantenedores suelen revisarlos una vez por semana)
- 📜 [Registro de cambios](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de seguridad](SECURITY.md) · ⚖️ [Código de conducta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Colaboradores y tendencias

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
  <p>⭐ Si <b>rwms</b> te resulta útil, ¡dale una estrella (Star) para apoyar el desarrollo de código abierto!</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Más proyectos (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Volver arriba</a>)</p>
