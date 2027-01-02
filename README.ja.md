<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Rust 倉庫管理システム</h1>

  <p><b>ローカルファースト · シングルバイナリ · 外部データベース不要の倉庫管理システム（WMS）</b><br />
  Rust + Axum + SeaORM + SQLite で構築され、10 ページの Web 管理画面と JWT 認証を標準搭載し、すぐに使えます。</p>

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
    <a href="#highlights"><b>主な特徴</b></a> ·
    <a href="#architecture"><b>アーキテクチャ</b></a> ·
    <a href="#quick-start"><b>クイックスタート</b></a> ·
    <a href="#config-api"><b>設定と API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>フィードバック</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 最新版をダウンロード</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Issue を報告</a> ·
    <a href="DEPLOYMENT.md">📖 デプロイガイド</a> ·
    <a href="CHANGELOG.md">📜 変更履歴</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目次</kbd></summary>
  <ul>
  <li><a href="#highlights">主な特徴</a></li>
  <li><a href="#architecture">アーキテクチャ</a></li>
  <li><a href="#quick-start">クイックスタート</a></li>
  <li><a href="#config-api">設定と API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">フィードバック</a></li>
  <li><a href="#contributors-trends">コントリビューターとトレンド</a></li>
  </ul>
</details>

---

> [!TIP]
> **ローカルファースト · 外部ミドルウェア不要**  
> データはローカルの SQLite（`wms.db`）に保存されます。MySQL / PostgreSQL のインストールやクラウドアカウントは不要で、初回起動時にテーブル作成とマイグレーションを自動実行します。

---

<a id="highlights"></a>
## ✨ 主な特徴

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 シングルバイナリ + 組み込み SQLite</h3>
      <p>外部データベース依存ゼロ。<code>cargo build --release</code> で生成される単一の実行ファイルで起動でき、Windows / macOS / Linux および GHCR コンテナイメージに対応しています。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ 10 ページの Web UI を内蔵</h3>
      <p><code>static/</code> にログイン、ダッシュボード、資材、カテゴリ、倉庫、仕入先、顧客、入庫伝票、出庫伝票、在庫照会ページを標準同梱（素の HTML/CSS/JS）。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 5-Crate DDD 4 層アーキテクチャ</h3>
      <p><code>Arc&lt;dyn *Repository&gt;</code> で疎結合化し、Web トラック（<code>axum</code>）と ORM トラック（<code>sea-orm</code>）の相互依存を排除。100% デュアルトラック並列コンパイルを実現しています。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 JWT 認証 + ヘルスプローブ</h3>
      <p>公開ルートと保護ルートを厳格に分離し、Bearer Token ミドルウェアで検証。コンテナや K8s の死活監視向けに <code>GET /health</code> を提供します。</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ アーキテクチャ設計

**5-Crate 並列 Cargo Workspace & DDD デュアルトラック並列**

```mermaid
flowchart BT
    subgraph L0["L0: 純粋ドメイン層（SeaORM / Axum / Tokio 非依存）"]
        rwms_domain["rwms-domain (集約 + 12 Repository Trait)"]
    end

    subgraph L1["L1: Web と ORM のデュアルトラック並列"]
        subgraph WebTrack["トラック A: アプリケーション & Axum HTTP（SeaORM 非依存）"]
            rwms_application["rwms-application (Service + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 コントローラ + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["トラック B: SeaORM & 永続化（Axum 非依存）"]
            rwms_infrastructure["rwms-infrastructure (11 SeaORM モデル + SQLx)"]
        end
    end

    subgraph L2["L2: 薄い DI 起動シェル"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### 技術スタック概要

| レイヤー | 技術 / 説明 |
|---|---|
| Web フレームワーク | `axum 0.7`（ルーティング、エクストラクタ、ミドルウェア） |
| 非同期ランタイム | `tokio 1`（full） |
| ORM / データベース | `sea-orm 0.12` + SQLite（`sqlx-sqlite`、完全ローカル） |
| 認証 / 設定 / ログ | `jsonwebtoken` + `auth_middleware`；`application.yml` + `dotenvy`；`tracing` ローテーションログ |
| フロントエンド & パッケージング | 素の HTML5 / CSS3 / JS（`static/`）；Inno Setup（Windows 任意）；`Dockerfile` |

<details>
<summary><b>🧩 ディレクトリ構造と内蔵フロントエンドページ一覧を展開</b></summary>

```text
crates/
  rwms-domain/             ドメイン層：aggregate、repository trait、domain_service
  rwms-application/        アプリケーション層：auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     インフラ層：SeaORM エンティティ・リポジトリ実装、app_config、DB 初期化・マイグレーション
  rwms-interfaces/         インターフェース層：HTTP ルート、コントローラ、JWT ミドルウェア、AppState
  rwms-server/             エントリポイント（main.rs）：コンポジションルート、ログ・DB 接続、Axum サーバ
static/                    10 ページ：login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      操作マニュアル、フィードバックガイド、ドキュメント索引
.github/workflows/         統合リリースワークフロー（release.yml）
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 クイックスタート

### Docker（推奨）

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### バイナリまたはソースから実行（Rust 1.85+、Edition 2024）

```bash
# ソースからビルド
cargo build --release

# サーバを起動（デフォルト 0.0.0.0:8080）
rwms
```

- **アクセス URL**：<http://localhost:8080/login.html>
- **ヘルスチェック**：<http://localhost:8080/health>（`{"status":"UP","service":"WMS"}` を返却）
- **初期アカウント**：`admin` / `admin`（**本番環境では必ずパスワードと `JWT_SECRET` を変更してください**）

> ビルド済みバイナリのダウンロード（Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`）：[Releases](https://github.com/shuying-code/rwms/releases)。

---

<a id="config-api"></a>
## ⚙️ 設定と API

### 環境変数とデータディレクトリ

| 変数 | 説明 |
|---|---|
| `PORT` | リッスンポート（デフォルトは `application.yml` の `server.port` = `8080`） |
| `JWT_SECRET` | JWT 署名鍵（`jwt.secret` を上書き、**本番環境で必須**） |
| `APP_ENV` | 実行環境識別子（`dev` / `test` / `prod`） |
| `RUST_LOG` | ログレベルフィルタ（例：`info`、`debug`） |

SQLite データベース `wms.db` と日次ローテーションログ `wms.log` の保存先：Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/`（Docker では `/wms` にボリュームをマウントすることを推奨）。

### REST API 概要

- **公開ルート**：`GET /` · `GET /health` · `POST /api/login`
- **保護ルート**（`Authorization: Bearer <token>` が必要）：

| リソース | エンドポイント |
|---|---|
| ログアウト | `POST /api/logout` |
| 資材 / カテゴリ / 倉庫 / 仕入先 / 顧客 | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update`（`materials` / `categories` / `warehouses` / `suppliers` / `customers`） |
| 入庫伝票 / 出庫伝票 | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| 在庫照会 | `GET /api/stocks`（複合条件フィルタ + ページネーション） |

---

<a id="faq"></a>
## ❓ よくある質問

<details>
<summary><b>外部データベースのインストールは必要ですか？初期アカウントは？</b></summary>
不要です。組み込みの SQLite が初回起動時に `wms.db` とテーブルを自動作成します。初期アカウントは `admin` / `admin` です。本番利用前にパスワードと `JWT_SECRET` を変更してください。
</details>

<details>
<summary><b>ポートが使用中の場合はどうすればよいですか？データディレクトリはどこですか？</b></summary>
`PORT=9090` を指定するか、`application.yml` の `server.port` を変更して起動してください。データは Windows では `C:\ProgramData\wms`、Linux / macOS では `/wms` に保存されます。
</details>

---

<a id="community"></a>
## 📚 ドキュメントとフィードバック

- 📖 [ユーザー操作マニュアル（中国語）](docs/用户操作手册.md) · [デプロイガイド](DEPLOYMENT.md) · [フィードバックガイド](docs/FEEDBACK.md) · [ドキュメント索引](docs/README.md)
- 🐛 [Issue を作成](https://github.com/shuying-code/rwms/issues/new/choose)（メンテナが通常週 1 回まとめて確認します）
- 📜 [変更履歴](CHANGELOG.md) · 🤝 [コントリビューションガイド](CONTRIBUTING.md) · 🔐 [セキュリティポリシー](SECURITY.md) · ⚖️ [行動規範](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 コントリビューターとトレンド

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
  <p>⭐ <b>rwms</b> が役立ちましたら、オープンソース開発の応援にぜひ Star を付けてください！</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">その他のプロジェクト (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ トップへ戻る</a>)</p>
