<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Sistema de Gerenciamento de Armazém em Rust</h1>

  <p><b>Local-first · Binário único · Sistema de gerenciamento de armazém (WMS) sem banco de dados externo</b><br />
  Construído com Rust + Axum + SeaORM + SQLite, com interface web de 10 páginas e autenticação JWT integradas, pronto para uso.</p>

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
    <a href="#highlights"><b>Destaques</b></a> ·
    <a href="#architecture"><b>Arquitetura</b></a> ·
    <a href="#quick-start"><b>Início rápido</b></a> ·
    <a href="#config-api"><b>Configuração e API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 Baixar versão mais recente</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Abrir uma Issue</a> ·
    <a href="DEPLOYMENT.md">📖 Guia de implantação</a> ·
    <a href="CHANGELOG.md">📜 Registro de alterações</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sumário</kbd></summary>
  <ul>
  <li><a href="#highlights">Destaques</a></li>
  <li><a href="#architecture">Arquitetura</a></li>
  <li><a href="#quick-start">Início rápido</a></li>
  <li><a href="#config-api">Configuração e API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contribuidores e tendências</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-first · Zero middleware externo**  
> Os dados ficam armazenados localmente em SQLite (`wms.db`). Não é preciso instalar MySQL / PostgreSQL nem ter conta na nuvem; as tabelas e migrações são criadas automaticamente na primeira inicialização.

---

<a id="highlights"></a>
## ✨ Destaques principais

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 Binário único + SQLite embarcado</h3>
      <p>Zero dependências de bancos externos. Após <code>cargo build --release</code>, um único executável inicia tudo; suporte multiplataforma para Windows / macOS / Linux e imagens de contêiner no GHCR.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ Interface Web completa de 10 páginas</h3>
      <p><code>static/</code> já traz login, dashboard, materiais, categorias, armazéns, fornecedores, clientes, pedidos de entrada, pedidos de saída e consulta de estoque (HTML/CSS/JS puro).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 Arquitetura DDD de 4 camadas e 5 crates</h3>
      <p>Desacoplada via <code>Arc&lt;dyn *Repository&gt;</code>, mantendo a trilha Web (<code>axum</code>) e a trilha ORM (<code>sea-orm</code>) sem dependências cruzadas para compilação paralela em trilha dupla.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Autenticação JWT + Health Probe</h3>
      <p>Separação estrita entre rotas públicas e protegidas com validação Bearer Token no middleware. Oferece <code>GET /health</code> para checagem de integridade em contêineres e K8s.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Arquitetura

**Cargo Workspace paralelo de 5 crates & DDD em trilha dupla**

```mermaid
flowchart BT
    subgraph L0["L0: Camada de domínio pura (zero SeaORM / Axum / Tokio)"]
        rwms_domain["rwms-domain (Agregados + 12 Repository Traits)"]
    end

    subgraph L1["L1: Trilhas paralelas Web e ORM"]
        subgraph WebTrack["Trilha A: Aplicação e Axum HTTP (zero SeaORM)"]
            rwms_application["rwms-application (Serviços + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 controladores + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Trilha B: SeaORM e persistência (zero Axum)"]
            rwms_infrastructure["rwms-infrastructure (11 modelos SeaORM + SQLx)"]
        end
    end

    subgraph L2["L2: Casca leve de inicialização DI"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### Visão geral da stack tecnológica

| Camada | Tecnologia / Notas |
|---|---|
| Framework Web | `axum 0.7` (rotas, extratores, middleware) |
| Runtime assíncrono | `tokio 1` (full) |
| ORM / Banco de dados | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, totalmente local) |
| Auth / Config / Logs | `jsonwebtoken` + `auth_middleware`; `application.yml` + `dotenvy`; logs rotativos com `tracing` |
| Frontend e empacotamento | HTML5 / CSS3 / JS puro (`static/`); Inno Setup (opcional no Windows); `Dockerfile` |

<details>
<summary><b>🧩 Expandir estrutura de diretórios e lista de páginas frontend</b></summary>

```text
crates/
  rwms-domain/             Camada de domínio: agregados, traits de repositório, domain_service
  rwms-application/        Camada de aplicação: auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     Infraestrutura: entidades e repositórios SeaORM, app_config, init e migrações de DB
  rwms-interfaces/         Camada de interface: rotas HTTP, controladores, middleware JWT, AppState
  rwms-server/             Ponto de entrada (main.rs): composição DI, logs e conexão DB, servidor Axum
static/                    10 páginas: login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      Manual do usuário, guia de feedback e índice de documentação
.github/workflows/         Fluxo unificado de release (release.yml)
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 Início rápido

### Docker (recomendado)

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### Binário ou código-fonte (Rust 1.85+, Edition 2024)

```bash
# Compilar a partir do código-fonte
cargo build --release

# Iniciar o servidor (padrão 0.0.0.0:8080)
rwms
```

- **Endereço de acesso**: <http://localhost:8080/login.html>
- **Health check**: <http://localhost:8080/health> (retorna `{"status":"UP","service":"WMS"}`)
- **Credenciais padrão**: `admin` / `admin` (**altere a senha e `JWT_SECRET` em produção**)

> Binários pré-compilados (Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`): [Releases](https://github.com/shuying-code/rwms/releases).

---

<a id="config-api"></a>
## ⚙️ Configuração e API

### Variáveis de ambiente e diretório de dados

| Variável | Descrição |
|---|---|
| `PORT` | Porta de escuta (padrão `server.port` em `application.yml`, ou seja `8080`) |
| `JWT_SECRET` | Chave secreta JWT (sobrescreve `jwt.secret`, **obrigatória em produção**) |
| `APP_ENV` | Identificador de ambiente (`dev` / `test` / `prod`) |
| `RUST_LOG` | Filtro de nível de log (ex.: `info`, `debug`) |

Local do banco SQLite `wms.db` e logs diários `wms.log`: Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/` (no Docker, recomenda-se montar um volume em `/wms`).

### Visão geral da API REST

- **Rotas públicas**: `GET /` · `GET /health` · `POST /api/login`
- **Rotas protegidas** (exigem `Authorization: Bearer <token>`):

| Recurso | Endpoints |
|---|---|
| Logout | `POST /api/logout` |
| Materiais / Categorias / Armazéns / Fornecedores / Clientes | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update` (`materials` / `categories` / `warehouses` / `suppliers` / `customers`) |
| Pedidos de entrada / saída | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| Consulta de estoque | `GET /api/stocks` (múltiplos filtros + paginação) |

---

<a id="faq"></a>
## ❓ Perguntas frequentes

<details>
<summary><b>Preciso instalar um banco de dados externo? Qual é a conta padrão?</b></summary>
Não. O SQLite embarcado cria automaticamente `wms.db` e suas tabelas na primeira inicialização. A conta padrão é `admin` / `admin`; altere a senha e `JWT_SECRET` antes do uso em produção.
</details>

<details>
<summary><b>O que fazer se a porta já estiver em uso? Onde ficam os dados?</b></summary>
Inicie com `PORT=9090` ou altere `server.port` em `application.yml`. Os dados ficam em `C:\ProgramData\wms` no Windows e `/wms` no Linux / macOS.
</details>

---

<a id="community"></a>
## 📚 Documentação e feedback

- 📖 [Manual do usuário (chinês)](docs/用户操作手册.md) · [Guia de implantação](DEPLOYMENT.md) · [Guia de feedback](docs/FEEDBACK.md) · [Índice de documentação](docs/README.md)
- 🐛 [Abrir uma Issue](https://github.com/shuying-code/rwms/issues/new/choose) (os mantenedores costumam revisar uma vez por semana)
- 📜 [Registro de alterações](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de segurança](SECURITY.md) · ⚖️ [Código de conduta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contribuidores e tendências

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
  <p>⭐ Se o <b>rwms</b> ajudar você, deixe uma estrela (Star) para apoiar o desenvolvimento open source!</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Mais projetos (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Voltar ao topo</a>)</p>
