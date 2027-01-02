<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Rust 창고 관리 시스템</h1>

  <p><b>로컬 우선 · 단일 바이너리 · 외부 데이터베이스 의존성이 없는 창고 관리 시스템(WMS)</b><br />
  Rust + Axum + SeaORM + SQLite 기반으로 구축되었으며, 10페이지 분량의 Web 관리 UI와 JWT 인증을 내장해 바로 사용할 수 있습니다.</p>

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
    <a href="#highlights"><b>핵심 특징</b></a> ·
    <a href="#architecture"><b>아키텍처</b></a> ·
    <a href="#quick-start"><b>빠른 시작</b></a> ·
    <a href="#config-api"><b>설정 및 API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>피드백</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 최신 버전 다운로드</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Issue 제출</a> ·
    <a href="DEPLOYMENT.md">📖 배포 가이드</a> ·
    <a href="CHANGELOG.md">📜 변경 로그</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 목차</kbd></summary>
  <ul>
  <li><a href="#highlights">핵심 특징</a></li>
  <li><a href="#architecture">아키텍처</a></li>
  <li><a href="#quick-start">빠른 시작</a></li>
  <li><a href="#config-api">설정 및 API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">피드백</a></li>
  <li><a href="#contributors-trends">기여자 및 트렌드</a></li>
  </ul>
</details>

---

> [!TIP]
> **로컬 우선 · 외부 미들웨어 제로**  
> 데이터는 로컬 SQLite(`wms.db`)에 저장됩니다. MySQL / PostgreSQL 설치나 클라우드 계정이 필요 없으며, 최초 실행 시 테이블 생성과 마이그레이션이 자동으로 수행됩니다.

---

<a id="highlights"></a>
## ✨ 핵심 특징

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 단일 바이너리 + 내장 SQLite</h3>
      <p>외부 데이터베이스 의존성이 없습니다. <code>cargo build --release</code> 후 실행 파일 하나로 바로 시작할 수 있으며, Windows / macOS / Linux 및 GHCR 컨테이너 이미지를 지원합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ 10페이지 완전한 Web UI 내장</h3>
      <p><code>static/</code>에 로그인, 대시보드, 자재, 카테고리, 창고, 공급업체, 고객, 입고 전표, 출고 전표, 재고 조회 페이지가 기본 제공됩니다(순수 HTML/CSS/JS).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 5-Crate DDD 4계층 아키텍처</h3>
      <p><code>Arc&lt;dyn *Repository&gt;</code>로 결합을 분리하여 Web 트랙(<code>axum</code>)과 ORM 트랙(<code>sea-orm</code>) 간 교차 의존성을 없애고 100% 듀얼 트랙 병렬 컴파일을 달성했습니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 JWT 인증 + 헬스 프로브</h3>
      <p>공개 라우트와 보호 라우트를 엄격히 분리하고 Bearer Token 미들웨어로 검증합니다. 컨테이너 및 K8s 상태 확인을 위해 <code>GET /health</code>를 제공합니다.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ 아키텍처 설계

**5-Crate 병렬 Cargo Workspace & DDD 듀얼 트랙 병렬 구조**

```mermaid
flowchart BT
    subgraph L0["L0: 순수 도메인 계층 (SeaORM / Axum / Tokio 제로)"]
        rwms_domain["rwms-domain (애그리거트 + 12 Repository Trait)"]
    end

    subgraph L1["L1: Web 및 ORM 듀얼 트랙 병렬"]
        subgraph WebTrack["트랙 A: 애플리케이션 & Axum HTTP (SeaORM 제로)"]
            rwms_application["rwms-application (Service + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 컨트롤러 + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["트랙 B: SeaORM & 영속화 (Axum 제로)"]
            rwms_infrastructure["rwms-infrastructure (11 SeaORM 모델 + SQLx)"]
        end
    end

    subgraph L2["L2: 얇은 DI 부트스트랩 셸"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### 기술 스택 개요

| 계층 | 기술 / 설명 |
|---|---|
| Web 프레임워크 | `axum 0.7` (라우팅, 추출기, 미들웨어) |
| 비동기 런타임 | `tokio 1` (full) |
| ORM / 데이터베이스 | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, 완전 로컬) |
| 인증 / 설정 / 로깅 | `jsonwebtoken` + `auth_middleware`; `application.yml` + `dotenvy`; `tracing` 롤링 로그 |
| 프론트엔드 및 패키징 | 순수 HTML5 / CSS3 / JS (`static/`); Inno Setup (Windows 선택 사항); `Dockerfile` |

<details>
<summary><b>🧩 디렉터리 구조 및 내장 프론트엔드 페이지 목록 펼치기</b></summary>

```text
crates/
  rwms-domain/             도메인 계층: aggregate, repository trait, domain_service
  rwms-application/        애플리케이션 계층: auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     인프라 계층: SeaORM 엔티티 및 리포지토리 구현, app_config, DB 초기화 및 마이그레이션
  rwms-interfaces/         인터페이스 계층: HTTP 라우트, 컨트롤러, JWT 미들웨어, AppState
  rwms-server/             진입점(main.rs): 컴포지션 루트, 로깅 및 DB 연결, Axum 서버
static/                    10개 페이지: login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      사용 설명서, 피드백 가이드 및 문서 색인
.github/workflows/         통합 릴리스 워크플로우(release.yml)
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 빠른 시작

### Docker (권장)

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### 바이너리 또는 소스 실행 (Rust 1.85+, Edition 2024)

```bash
# 소스 빌드
cargo build --release

# 서버 시작 (기본값 0.0.0.0:8080)
rwms
```

- **접속 주소**: <http://localhost:8080/login.html>
- **헬스 체크**: <http://localhost:8080/health> (`{"status":"UP","service":"WMS"}` 반환)
- **기본 계정**: `admin` / `admin` (**운영 환경에서는 반드시 비밀번호와 `JWT_SECRET`을 변경하세요**)

> 사전 빌드된 바이너리 다운로드 (Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`): [Releases](https://github.com/shuying-code/rwms/releases).

---

<a id="config-api"></a>
## ⚙️ 설정 및 API

### 환경 변수 및 데이터 디렉터리

| 변수 | 설명 |
|---|---|
| `PORT` | 수신 포트 (기본값은 `application.yml`의 `server.port`, 즉 `8080`) |
| `JWT_SECRET` | JWT 서명 키 (`jwt.secret` 재정의, **운영 환경 필수**) |
| `APP_ENV` | 실행 환경 식별자 (`dev` / `test` / `prod`) |
| `RUST_LOG` | 로그 레벨 필터 (예: `info`, `debug`) |

SQLite 데이터베이스 `wms.db` 및 일별 롤링 로그 `wms.log` 위치: Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/` (Docker는 `/wms`에 볼륨 마운트 권장).

### REST API 개요

- **공개 라우트**: `GET /` · `GET /health` · `POST /api/login`
- **보호 라우트** (`Authorization: Bearer <token>` 필요):

| 리소스 | 엔드포인트 |
|---|---|
| 로그아웃 | `POST /api/logout` |
| 자재 / 카테고리 / 창고 / 공급업체 / 고객 | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update` (`materials` / `categories` / `warehouses` / `suppliers` / `customers`) |
| 입고 / 출고 전표 | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| 재고 조회 | `GET /api/stocks` (다중 조건 필터 + 페이지네이션) |

---

<a id="faq"></a>
## ❓ 자주 묻는 질문

<details>
<summary><b>외부 데이터베이스를 설치해야 하나요? 기본 계정은 무엇인가요?</b></summary>
아니요. 내장 SQLite가 최초 시작 시 `wms.db`와 테이블을 자동으로 생성합니다. 기본 계정은 `admin` / `admin`이며, 운영 환경 사용 전 반드시 비밀번호와 `JWT_SECRET`을 변경하세요.
</details>

<details>
<summary><b>포트가 이미 사용 중이면 어떻게 하나요? 데이터 디렉터리는 어디에 있나요?</b></summary>
`PORT=9090`을 지정하거나 `application.yml`의 `server.port`를 수정해 실행하세요. 데이터는 Windows에서는 `C:\ProgramData\wms`, Linux / macOS에서는 `/wms`에 저장됩니다.
</details>

---

<a id="community"></a>
## 📚 문서 및 피드백

- 📖 [사용자 매뉴얼 (중국어)](docs/用户操作手册.md) · [배포 가이드](DEPLOYMENT.md) · [피드백 가이드](docs/FEEDBACK.md) · [문서 색인](docs/README.md)
- 🐛 [Issue 제출](https://github.com/shuying-code/rwms/issues/new/choose) (메인테이너가 보통 주 1회 집중 처리합니다)
- 📜 [변경 로그](CHANGELOG.md) · 🤝 [기여 가이드](CONTRIBUTING.md) · 🔐 [보안 정책](SECURITY.md) · ⚖️ [행동 강령](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 기여자 및 트렌드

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
  <p>⭐ <b>rwms</b>가 도움이 되었다면 오픈소스 개발을 응원하는 의미로 Star를 눌러주세요!</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">더 많은 오픈소스 프로젝트 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 맨 위로 돌아가기</a>)</p>
