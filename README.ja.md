<p align="center">🌐 <b>言語</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# rwms（Rust 倉庫管理システム）

**Rust + Axum + SeaORM** で書かれた**ローカルファースト・単一バイナリ・外部データベース不要**の倉庫管理システム（WMS）です。
**SQLite** を内蔵し、完全な Web フロントエンド（HTML/CSS/JS）と JWT 認証を備え、**すぐに使えて単一バイナリで配布**、Windows / macOS / Linux に対応します。

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/rwms/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/rwms?display_name=tag">
</p>

> ローカルファースト：データはローカルの SQLite に保存され、MySQL/PostgreSQL のインストールもクラウドアカウントも不要。起動するだけです。

---

## rwms を選ぶ理由

- **単一バイナリ + SQLite 内蔵**：外部 DB もミドルウェアも不要。`cargo build --release` で得た 1 つの exe だけで動作します。
- **充実した Web UI**：ログイン、ダッシュボード、資材 / 分類 / 倉庫 / 仕入先 / 顧客 / 入庫 / 出庫 / 在庫などの画面をすぐに利用できます。
- **DDD 4 層アーキテクチャ**：interface → application → domain ← infrastructure。境界が明確で保守・拡張が容易です。
- **JWT 認証 + ミドルウェア**：公開ルートと保護ルートを分離し、Bearer トークンを検証します。

---

## 機能

- **認証**：`POST /api/login` で JWT を取得、`POST /api/logout` でログアウト。保護 API は JWT ミドルウェアで検証。
- **資材管理**：一覧 / 詳細 / 追加 / 更新 / 削除（ページング）。
- **分類管理**：資材カテゴリの CRUD。
- **倉庫管理**：複数倉庫の情報管理。
- **仕入先管理**：仕入先情報の管理。
- **顧客管理**：顧客情報の管理。
- **入庫伝票**：作成（明細付き）、一覧、詳細、承認（承認/却下）、削除、明細照会。
- **出庫伝票**：作成（明細付き）、一覧、詳細、承認（承認/却下）、削除、明細照会。
- **在庫照会**：複数条件での絞り込み + ページング。
- **ヘルスチェック**：`GET /health` が `{"status":"UP"}` を返し、コンテナ/K8s の存活監視に利用できます。

## 技術スタックとアーキテクチャ

| レイヤ | 技術 / 説明 |
|---|---|
| Web フレームワーク | `axum 0.7`（ルーティング、エクストラクタ、ミドルウェア） |
| 非同期ランタイム | `tokio 1`（full） |
| ORM / データベース | `sea-orm 0.12` + SQLite（`sqlx-sqlite`、完全ローカル） |
| シリアライズ | `serde` / `serde_json` |
| 認証 | `jsonwebtoken`（JWT）+ `auth_middleware` |
| 設定 | `application.yml` + `dotenvy` |
| ログ | `tracing` / `tracing-subscriber` / `tracing-appender`（ローテーションログ） |
| フロントエンド | 素の HTML5 + CSS3 + JavaScript（`static/`、`ServeDir` で配信） |
| インストーラ | Inno Setup（Windows、任意） |

**DDD 4 層アーキテクチャ**

```
interfaces (HTTP/Router/DTO/Handlers)
      │
      ▼
application (Service ユースケース編成)
      │
      ▼
domain (Aggregate / Repository trait / Domain Service)
      ▲
      │
infrastructure (SeaORM Repo 実装 / 設定 / データベース)
```

### Crate 分割の理由 —— Cargo Workspace マルチ Crate 並列ビルド

Cargo の並列実行とインクリメンタルキャッシュの単位は **Crate** です（個別の `.rs` ファイルではありません）。単一 Crate 構成では、手続きマクロ展開（`DeriveEntityModel` / `DeriveActiveModel`）、ジェネリクスの単相化（`axum::Router`）、型チェックが 1 つの単位で直列に詰まり、1 ファイルの編集で Crate 全体が無効化されます。幅広くフラットな DAG に分割すれば、上流が `.rmeta` メタデータを出力した時点で（LLVM コード生成を待たずに）独立したトラックが並列コンパイルされます。`default-members = ["crates/rwms-server"]` と段階的プロファイル（`[profile.dev]` の `debug = "line-tables-only"` + 依存クレート `opt-level = 1`、`[profile.release-fast]`、`[profile.release]` の `thin LTO` / `lto = "thin"`）と組み合わせることで、最も一般的で投資対効果の高いビルド高速化を実現します。

`rwms` は 120 個の `.rs` ファイル（手続きマクロを持つ 11 個の `SeaORM` エンティティモデル、11 個の SQLx リポジトリ実装、10 個の `Axum` ジェネリックコントローラ）が単一 Crate に結合する課題を解消しています。`Arc<dyn *Repository>` の動的ディスパッチに加え、`jwt_utils` を `rwms-application`、`AppState` を `rwms-interfaces` に配置することで、**Web トラック（`rwms-application` → `rwms-interfaces`）と ORM トラック（`rwms-infrastructure`）が相互依存ゼロで 100% 並列コンパイル**できます。

```mermaid
flowchart BT
    subgraph L0["L0: 純粋ドメイン（SeaORM / Axum / Tokio ゼロ、1–2s .rmeta）"]
        rwms_domain["rwms-domain<br/>集約 + 12 Repository Trait"]
    end

    subgraph L1["L1: Web と ORM 100% デュアルトラック並列"]
        subgraph WebTrack["トラック A: アプリ & Axum HTTP（SeaORM ゼロ）"]
            rwms_application["rwms-application<br/>Service + jwt_utils"]
            rwms_interfaces["rwms-interfaces<br/>10 コントローラ + AppState + axum"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["トラック B: SeaORM マクロ & 永続化（Axum ゼロ）"]
            rwms_infrastructure["rwms-infrastructure<br/>11 SeaORM モデル + SQLx + app_config"]
        end
    end

    subgraph L2["L2: 薄い DI 起動シェル（default-members）"]
        rwms_server["rwms-server<br/>bin: rwms, build_app_state()"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

| レイヤ / Crate | 分離された重い依存と境界 | 直接的な効果 |
|---|---|---|
| `crates/rwms-domain` | 集約、値オブジェクト、ドメインサービス、`#[async_trait]` リポジトリ trait（**`sea-orm` / `axum` / `tokio` ゼロ**） | 最初にコンパイルされ、約 1–2s で `.rmeta` を出力して下流を解放 |
| `crates/rwms-application` | 9 個のアプリケーションサービス、`ServiceError`、`jwt_utils`（依存は `rwms-domain` + 軽量 crate のみ） | Web や DB 依存なしでユースケース編成を分離 |
| `crates/rwms-interfaces` | DTO、10 個の `axum` コントローラ、`auth_middleware`、`routes.rs`、`AppState`。`axum` / `axum-extra` / `tower` / `tower-http` を分離（**`sea-orm` ゼロ**） | Web トラックを形成し、`rwms-infrastructure` と完全並列 |
| `crates/rwms-infrastructure` | 11 個の `SeaORM` エンティティモデル（手続きマクロ）、11 個の `SeaOrm*Repository` 実装、`database.rs`、`database_init.rs`、`app_config.rs`。`sea-orm` / `sqlx-sqlite` / `serde_yaml` / `dotenvy` を分離 | ORM トラックを形成し、マクロ展開や SQLx が Web 層をブロックしない |
| `crates/rwms-server`（`bin: rwms`） | 薄いコンポジションルート：`main.rs` + `build_app_state()` の DI 配線 | `Dockerfile` とクロスプラットフォーム CI を無変更で維持し、実行時の `application.yml` / `static/` パスも保持 |

**インクリメンタルビルドの効果：**
- HTTP ルート、DTO、コントローラを変更しても、`SeaORM` 手続きマクロとエンティティモデルは再コンパイルされません。
- SQL、スキーマ、設定ロジックを変更しても、`Axum` コントローラやミドルウェアは再コンパイルされません。
- 薄い `rwms-server` の再リンクは約 **1s** で完了します。

## フロントエンドページ

`static/` 内のページ：`login.html`（ログイン）、`index.html`（ホーム）、`material.html`（資材）、`category.html`（分類）、`warehouse.html`（倉庫）、`supplier.html`（仕入先）、`customer.html`（顧客）、`inorder.html`（入庫）、`outorder.html`（出庫）、`stock.html`（在庫）。

## 対応プラットフォーム

| プラットフォーム | 状態 | 説明 |
|---|---|---|
| Windows x64 | ✅ | 推奨。Inno Setup インストーラスクリプトも同梱 |
| macOS（Intel / Apple Silicon） | ✅ CI ビルド | ユニバーサルバイナリを `release.yml` で生成 |
| Linux x64 | ✅ CI ビルド | 既定のデータディレクトリは `/wms`（ボリュームをマウント可能） |

## ビルド

Rust **1.85+** が必要です（`edition = "2024"`）。

```bash
cargo build --release
```

### Windows（MSVC）

```powershell
# Visual Studio Build Tools（C++ と Windows SDK）が必要
cargo build --release
```

### macOS / Linux

```bash
cargo build --release
```

## ビルド済み / クロスプラットフォーム成果物

- **Releases**：<https://github.com/shuying-code/rwms/releases>（Windows / macOS universal / Linux x64）。
- **統合リリースワークフロー**：`.github/workflows/release.yml`（`Release Build`）が手動または `vXX.XX.XX` タグで 3 プラットフォーム成果物と GHCR イメージを生成し、`SHA256SUMS.txt` を付与します。
- **コンテナイメージ（GHCR）**：

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
# ブラウザで http://localhost:8080/login.html を開く
```

## 使い方

```bash
rwms                 # サーバー起動（既定 0.0.0.0:8080）
```

- URL：<http://localhost:8080/login.html>
- 既定アカウント：`admin` / `admin`（**本番では必ず変更してください**）
- ヘルスチェック：<http://localhost:8080/health>

起動時にデータディレクトリへ `wms.db` を作成し、テーブルを自動作成します（初回起動でスキーマ作成とマイグレーションを実行）。

## 設定

設定は `application.yml` から読み込みます（`APP_ENV` で切り替え可能）。主な環境変数：

| 変数 | 説明 |
|---|---|
| `PORT` | 待受ポート（既定は `application.yml` の `server.port`、すなわち 8080） |
| `JWT_SECRET` | JWT シークレット（`jwt.secret` を上書き、**本番では必須**） |
| `APP_ENV` | 実行環境（dev / test / prod） |
| `RUST_LOG` | ログレベルフィルタ（例：`info`、`debug`） |

## データベースとデータディレクトリ

SQLite ファイル `wms.db` の位置はプラットフォームごとに決まります：

| プラットフォーム | パス |
|---|---|
| Windows | `C:\ProgramData\wms\wms.db` |
| Linux / macOS | `/wms/wms.db`（Docker では `/wms` にボリュームをマウント推奨） |

ログファイルはデータベースと同じディレクトリに出力されます（`wms.log`、日次ローテーション）。

## API 概要

**公開ルート（認証不要）**：`GET /`、`GET /health`、`POST /api/login`。

**保護ルート（`Authorization: Bearer <token>` が必要）**：

| リソース | エンドポイント |
|---|---|
| ログアウト | `POST /api/logout` |
| 資材 | `GET/POST /api/materials`、`GET/DELETE /api/materials/:id`、`POST /api/materials/update` |
| 分類 | `GET/POST /api/categories`、`GET/DELETE /api/categories/:id`、`POST /api/categories/update` |
| 倉庫 | `GET/POST /api/warehouses`、`GET/DELETE /api/warehouses/:id`、`POST /api/warehouses/update` |
| 仕入先 | `GET/POST /api/suppliers`、`GET/DELETE /api/suppliers/:id`、`POST /api/suppliers/update` |
| 顧客 | `GET/POST /api/customers`、`GET/DELETE /api/customers/:id`、`POST /api/customers/update` |
| 入庫 | `GET/POST /api/in-orders`、`GET/DELETE /api/in-orders/:id`、`POST /api/in-orders/audit`、`GET /api/in-orders/:id/items` |
| 出庫 | `GET/POST /api/out-orders`、`GET/DELETE /api/out-orders/:id`、`POST /api/out-orders/audit`、`GET /api/out-orders/:id/items` |
| 在庫 | `GET /api/stocks` |

## プロジェクト構成

```
crates/
  rwms-domain/             ドメイン層：集約、値オブジェクト、リポジトリ trait、ドメインサービス
  rwms-application/        アプリケーション層：ユースケースサービスと DTO
  rwms-infrastructure/     インフラ層：SeaORM モデル/リポジトリ実装、設定、DB 初期化
  rwms-interfaces/         インターフェース層：HTTP ルート、コントローラー、JWT ミドルウェア、AppState
  rwms-server/             エントリポイント（main.rs）：DI 構成と Axum HTTP サーバー
static/                    フロントエンド（HTML/CSS/JS、10 ページ）
docs/                      マニュアル・フィードバックガイド・索引
.github/workflows/         統合リリースワークフロー（release.yml）
application.yml            アプリ設定
Dockerfile                 コンテナイメージビルド
installer.iss / setup.iss  Inno Setup スクリプト（Windows）
build.ps1                  Windows ローカルパッケージスクリプト
```

## 動作確認

- `GET /health` が `{"status":"UP","service":"WMS"}` を返す。
- `GET /` が起動成功メッセージを返す。
- CI が 3 プラットフォーム（Windows / macOS / Ubuntu）でビルド成功。

## よくある質問（FAQ）

**Q：データベースのインストールは必要ですか？**
不要です。SQLite を内蔵し、初回起動時に `wms.db` を作成してテーブルを構築します。

**Q：既定アカウントは？**
`admin` / `admin`。本番運用前にパスワードと `JWT_SECRET` を変更してください。

**Q：ポートが使用中です。どうすれば？**
`PORT=9090` で起動するか、`application.yml` の `server.port` を変更してください。

**Q：データディレクトリはどこ？**
「データベースとデータディレクトリ」を参照。Windows は `C:\ProgramData\wms`、Linux/macOS は `/wms`。

## フィードバック（Issues）

問題や提案は GitHub Issues へ：<https://github.com/shuying-code/rwms/issues/new/choose>。投稿前に **[フィードバックガイド](docs/FEEDBACK.md)** をお読みください。

- **🐞 バグ報告**：再現可能な不具合、クラッシュ、エラー
- **💡 機能要望**：新機能や改善
- **❓ 質問 / フィードバック**：使い方、設定、一般的な意見

> メンテナは通常**週に一度** issue をまとめて対応します。報告が具体的（バージョン、OS、再現手順、エラー、最小サンプル）なほど早く修正できます。

## 更新サマリ

- **5-crate 並列ワークスペース**：`rwms-domain` / `rwms-application` / `rwms-infrastructure` / `rwms-interfaces` / `rwms-server` に分割。
- **統合リリースワークフロー**：`.github/workflows/release.yml`（`Release Build`）に一本化し、`vXX.XX.XX` タグ・`SHA256SUMS.txt`・GHCR イメージを自動生成。
- **ソースコード中国語行コメント**：Rust / HTML / PowerShell 全体に中国語コメントを付与。
- 初回公開版：WMS バックエンド API 一式 + Web フロントエンド内蔵 + JWT 認証。
- クロスプラットフォームビルド（Windows / macOS / Linux）+ コンテナイメージ（GHCR）。
- 詳細は `CHANGELOG.md` と `DEPLOYMENT.md` を参照。

## ドキュメント

| ファイル | 内容 |
|---|---|
| `DEPLOYMENT.md` | デプロイとパッケージング |
| `docs/FEEDBACK.md` | フィードバックガイド |
| `docs/README.md` | ドキュメント索引 |

## ライセンス

[MIT](LICENSE)
