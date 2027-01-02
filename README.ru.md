<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Система управления складом на Rust</h1>

  <p><b>Локальная · один бинарный файл · система управления складом (WMS) без внешних СУБД</b><br />
  Построена на Rust + Axum + SeaORM + SQLite, включает встроенный веб-интерфейс из 10 страниц и JWT-аутентификацию, готова к работе «из коробки».</p>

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
    <a href="#highlights"><b>Преимущества</b></a> ·
    <a href="#architecture"><b>Архитектура</b></a> ·
    <a href="#quick-start"><b>Быстрый старт</b></a> ·
    <a href="#config-api"><b>Конфигурация и API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Обратная связь</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 Скачать последнюю версию</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Создать Issue</a> ·
    <a href="DEPLOYMENT.md">📖 Руководство по развёртыванию</a> ·
    <a href="CHANGELOG.md">📜 Журнал изменений</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Содержание</kbd></summary>
  <ul>
  <li><a href="#highlights">Преимущества</a></li>
  <li><a href="#architecture">Архитектура</a></li>
  <li><a href="#quick-start">Быстрый старт</a></li>
  <li><a href="#config-api">Конфигурация и API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Обратная связь</a></li>
  <li><a href="#contributors-trends">Участники и динамика</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-first · Без внешних сервисов**  
> Данные хранятся локально в SQLite (`wms.db`). Не требуется установка MySQL / PostgreSQL или облачная учётная запись — при первом запуске таблицы и миграции создаются автоматически.

---

<a id="highlights"></a>
## ✨ Ключевые особенности

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 Один бинарник + встроенный SQLite</h3>
      <p>Нулевая зависимость от внешних СУБД. После <code>cargo build --release</code> достаточно одного исполняемого файла. Поддерживаются Windows / macOS / Linux и Docker-образы в GHCR.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ Встроенный Web UI на 10 страниц</h3>
      <p>Каталог <code>static/</code> содержит готовые страницы входа, дашборда, товаров, категорий, складов, поставщиков, клиентов, приходных/расходных накладных и остатков (нативный HTML/CSS/JS).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 4-слойная DDD-архитектура из 5 крейтов</h3>
      <p>Разделение через <code>Arc&lt;dyn *Repository&gt;</code> полностью устраняет перекрёстные зависимости между Web-веткой (<code>axum</code>) и ORM-веткой (<code>sea-orm</code>), обеспечивая параллельную компиляцию.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 JWT-аутентификация + Health Probe</h3>
      <p>Строгое разделение публичных и защищённых маршрутов с проверкой Bearer-токена в middleware. Эндпоинт <code>GET /health</code> удобен для проверок доступности в контейнерах и K8s.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Архитектура

**Параллельный Cargo Workspace из 5 крейтов и двухтрековый DDD**

```mermaid
flowchart BT
    subgraph L0["L0: Чистый доменный слой (без SeaORM / Axum / Tokio)"]
        rwms_domain["rwms-domain (Агрегаты + 12 Repository Trait)"]
    end

    subgraph L1["L1: Параллельные ветки Web и ORM"]
        subgraph WebTrack["Трек A: Приложение и Axum HTTP (без SeaORM)"]
            rwms_application["rwms-application (Сервисы + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 контроллеров + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Трек B: SeaORM и хранилище (без Axum)"]
            rwms_infrastructure["rwms-infrastructure (11 моделей SeaORM + SQLx)"]
        end
    end

    subgraph L2["L2: Тонкая DI-оболочка запуска"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### Стек технологий

| Слой | Технологии / описание |
|---|---|
| Web-фреймворк | `axum 0.7` (маршрутизация, экстракторы, middleware) |
| Асинхронный рантайм | `tokio 1` (full) |
| ORM / БД | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, полностью локально) |
| Аутентификация / конфиг / логи | `jsonwebtoken` + `auth_middleware`; `application.yml` + `dotenvy`; ротация логов `tracing` |
| Фронтенд и сборка | Нативные HTML5 / CSS3 / JS (`static/`); Inno Setup (опционально для Windows); `Dockerfile` |

<details>
<summary><b>🧩 Показать структуру каталогов и список страниц интерфейса</b></summary>

```text
crates/
  rwms-domain/             Доменный слой: агрегаты, трейты репозиториев, domain_service
  rwms-application/        Слой приложения: auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     Инфраструктура: сущности и репозитории SeaORM, app_config, инициализация и миграции БД
  rwms-interfaces/         Интерфейсный слой: HTTP-маршруты, контроллеры, JWT middleware, AppState
  rwms-server/             Точка входа (main.rs): DI-сборка, логирование и подключение к БД, сервер Axum
static/                    10 страниц: login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      Руководство пользователя, гайд по обратной связи и индекс документации
.github/workflows/         Единый workflow релизов (release.yml)
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 Быстрый старт

### Docker (рекомендуется)

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### Запуск из бинарника или исходников (Rust 1.85+, Edition 2024)

```bash
# Сборка из исходников
cargo build --release

# Запуск сервера (по умолчанию 0.0.0.0:8080)
rwms
```

- **Веб-интерфейс**: <http://localhost:8080/login.html>
- **Проверка здоровья**: <http://localhost:8080/health> (возвращает `{"status":"UP","service":"WMS"}`)
- **Учётные данные по умолчанию**: `admin` / `admin` (**обязательно смените пароль и `JWT_SECRET` в продакшене**)

> Готовые сборки (Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`): [Releases](https://github.com/shuying-code/rwms/releases).

---

<a id="config-api"></a>
## ⚙️ Конфигурация и API

### Переменные окружения и каталог данных

| Переменная | Описание |
|---|---|
| `PORT` | Порт сервера (по умолчанию берётся из `server.port` в `application.yml`, т.е. `8080`) |
| `JWT_SECRET` | Секретный ключ JWT (переопределяет `jwt.secret`, **обязателен в продакшене**) |
| `APP_ENV` | Идентификатор окружения (`dev` / `test` / `prod`) |
| `RUST_LOG` | Фильтр уровня логирования (например, `info`, `debug`) |

Расположение базы SQLite `wms.db` и ежедневных логов `wms.log`: Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/` (для Docker рекомендуется монтировать том в `/wms`).

### Обзор REST API

- **Публичные маршруты**: `GET /` · `GET /health` · `POST /api/login`
- **Защищённые маршруты** (требуют `Authorization: Bearer <token>`):

| Ресурс | Эндпоинты |
|---|---|
| Выход | `POST /api/logout` |
| Товары / категории / склады / поставщики / клиенты | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update` (`materials` / `categories` / `warehouses` / `suppliers` / `customers`) |
| Приходные / расходные накладные | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| Остатки на складе | `GET /api/stocks` (фильтрация по нескольким условиям + пагинация) |

---

<a id="faq"></a>
## ❓ Частые вопросы

<details>
<summary><b>Нужно ли устанавливать внешнюю БД? Какой логин и пароль по умолчанию?</b></summary>
Нет. Встроенный SQLite автоматически создаёт `wms.db` и все таблицы при первом запуске. Учётная запись по умолчанию: `admin` / `admin`; перед использованием в продакшене смените пароль и `JWT_SECRET`.
</details>

<details>
<summary><b>Что делать, если порт занят? Где хранятся данные?</b></summary>
Запустите с `PORT=9090` или измените `server.port` в `application.yml`. На Windows данные находятся в `C:\ProgramData\wms`, на Linux / macOS — в `/wms`.
</details>

---

<a id="community"></a>
## 📚 Документация и обратная связь

- 📖 [Руководство пользователя (китайский)](docs/用户操作手册.md) · [Развёртывание](DEPLOYMENT.md) · [Обратная связь](docs/FEEDBACK.md) · [Индекс документации](docs/README.md)
- 🐛 [Создать Issue](https://github.com/shuying-code/rwms/issues/new/choose) (мейнтейнеры обычно обрабатывают обращения раз в неделю)
- 📜 [Журнал изменений](CHANGELOG.md) · 🤝 [Вклад в проект](CONTRIBUTING.md) · 🔐 [Политика безопасности](SECURITY.md) · ⚖️ [Кодекс поведения](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Участники и динамика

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
  <p>⭐ Если <b>rwms</b> оказался полезным, поставьте звезду (Star) в поддержку open-source разработки!</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Другие проекты (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Наверх</a>)</p>
