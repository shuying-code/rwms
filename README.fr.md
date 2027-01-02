<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="RWMS" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>rwms · Système de gestion d’entrepôt en Rust</h1>

  <p><b>Local-first · Binaire unique · Système de gestion d’entrepôt (WMS) sans base de données externe</b><br />
  Construit avec Rust + Axum + SeaORM + SQLite, livré avec une interface Web de 10 pages et authentification JWT, prêt à l’emploi.</p>

  <p>🌐 <b>Language</b> : <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/rwms/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/rwms/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/rwms/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/rwms/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/rwms/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/rwms?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Docker-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>Points forts</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#quick-start"><b>Démarrage rapide</b></a> ·
    <a href="#config-api"><b>Config &amp; API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Retours</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/rwms/releases/latest">📥 Télécharger la dernière version</a> ·
    <a href="https://github.com/shuying-code/rwms/issues/new/choose">🐛 Ouvrir une Issue</a> ·
    <a href="DEPLOYMENT.md">📖 Guide de déploiement</a> ·
    <a href="CHANGELOG.md">📜 Journal des modifications</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sommaire</kbd></summary>
  <ul>
  <li><a href="#highlights">Points forts</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#quick-start">Démarrage rapide</a></li>
  <li><a href="#config-api">Config &amp; API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Retours</a></li>
  <li><a href="#contributors-trends">Contributeurs et tendances</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-first · Zéro middleware externe**  
> Les données sont stockées localement dans SQLite (`wms.db`). Aucune installation de MySQL / PostgreSQL ni compte cloud n’est nécessaire ; les tables et migrations sont créées automatiquement au premier lancement.

---

<a id="highlights"></a>
## ✨ Points forts

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📦 Binaire unique + SQLite embarqué</h3>
      <p>Zéro dépendance à une base de données externe. Un seul exécutable suffit après <code>cargo build --release</code> ; compatibilité Windows / macOS / Linux et images Docker sur GHCR.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ Interface Web complète de 10 pages</h3>
      <p><code>static/</code> inclut nativement les pages de connexion, tableau de bord, articles, catégories, entrepôts, fournisseurs, clients, bons d’entrée, bons de sortie et stocks (HTML/CSS/JS natifs).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧱 Architecture DDD 4 couches en 5 crates</h3>
      <p>Découplée via <code>Arc&lt;dyn *Repository&gt;</code>, isolant totalement la piste Web (<code>axum</code>) et la piste ORM (<code>sea-orm</code>) sans dépendance croisée pour une compilation parallèle intégrale.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Authentification JWT + sonde de santé</h3>
      <p>Séparation stricte entre routes publiques et protégées avec middleware Bearer Token. Expose <code>GET /health</code> pour les sondes de disponibilité Docker et Kubernetes.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>
## 🏗️ Architecture

**Cargo Workspace parallèle à 5 crates & DDD double piste**

```mermaid
flowchart BT
    subgraph L0["L0 : Couche domaine pure (zéro SeaORM / Axum / Tokio)"]
        rwms_domain["rwms-domain (Agrégats + 12 Repository Traits)"]
    end

    subgraph L1["L1 : Double piste parallèle Web & ORM"]
        subgraph WebTrack["Piste A : Application & Axum HTTP (zéro SeaORM)"]
            rwms_application["rwms-application (Services + jwt_utils)"]
            rwms_interfaces["rwms-interfaces (10 contrôleurs + AppState + axum)"]
            rwms_application --> rwms_interfaces
        end
        subgraph DbTrack["Piste B : SeaORM & persistance (zéro Axum)"]
            rwms_infrastructure["rwms-infrastructure (11 modèles SeaORM + SQLx)"]
        end
    end

    subgraph L2["L2 : Fine enveloppe de démarrage DI"]
        rwms_server["rwms-server (bin: rwms · build_app_state)"]
    end

    rwms_domain --> rwms_application
    rwms_domain --> rwms_infrastructure
    rwms_interfaces --> rwms_server
    rwms_infrastructure --> rwms_server
```

### Aperçu de la pile technique

| Couche | Technologie / Détails |
|---|---|
| Framework Web | `axum 0.7` (routage, extracteurs, middleware) |
| Runtime asynchrone | `tokio 1` (full) |
| ORM / Base de données | `sea-orm 0.12` + SQLite (`sqlx-sqlite`, 100 % local) |
| Auth / Config / Journaux | `jsonwebtoken` + `auth_middleware` ; `application.yml` + `dotenvy` ; logs rotatifs `tracing` |
| Frontend et packaging | HTML5 / CSS3 / JS natifs (`static/`) ; Inno Setup (optionnel sous Windows) ; `Dockerfile` |

<details>
<summary><b>🧩 Déplier l’arborescence et la liste des pages intégrées</b></summary>

```text
crates/
  rwms-domain/             Couche domaine : agrégats, traits de dépôt, domain_service
  rwms-application/        Couche applicative : auth/material/category/warehouse/supplier/customer/in_order/out_order/stock
  rwms-infrastructure/     Infrastructure : entités et dépôts SeaORM, app_config, init & migrations DB
  rwms-interfaces/         Couche interface : routes HTTP, contrôleurs, middleware JWT, AppState
  rwms-server/             Point d’entrée (main.rs) : racine de composition, logs & connexion DB, serveur Axum
static/                    10 pages : login / index / material / category / warehouse / supplier / customer / inorder / outorder / stock
docs/                      Manuel utilisateur, guide de retours et index de la documentation
.github/workflows/         Workflow de publication unifié (release.yml)
application.yml / Dockerfile / installer.iss / setup.iss / build.ps1
```

</details>

---

<a id="quick-start"></a>
## 🚀 Démarrage rapide

### Docker (recommandé)

```bash
docker pull ghcr.io/shuying-code/rwms:latest
docker run --rm -p 8080:8080 -v rwms-data:/wms ghcr.io/shuying-code/rwms:latest
```

### Exécution binaire ou depuis les sources (Rust 1.85+, Edition 2024)

```bash
# Compilation depuis les sources
cargo build --release

# Démarrage du serveur (par défaut 0.0.0.0:8080)
rwms
```

- **Interface Web** : <http://localhost:8080/login.html>
- **Health check** : <http://localhost:8080/health> (renvoie `{"status":"UP","service":"WMS"}`)
- **Identifiants par défaut** : `admin` / `admin` (**changez impérativement le mot de passe et `JWT_SECRET` en production**)

> Binaires précompilés (Windows x64 / macOS Universal / Linux x64 + `SHA256SUMS.txt`) : [Releases](https://github.com/shuying-code/rwms/releases).

---

<a id="config-api"></a>
## ⚙️ Configuration et API

### Variables d’environnement et répertoire de données

| Variable | Description |
|---|---|
| `PORT` | Port d’écoute (par défaut `server.port` dans `application.yml`, soit `8080`) |
| `JWT_SECRET` | Secret de signature JWT (surcharge `jwt.secret`, **requis en production**) |
| `APP_ENV` | Environnement d’exécution (`dev` / `test` / `prod`) |
| `RUST_LOG` | Filtre de niveau de log (ex. `info`, `debug`) |

Emplacement de la base SQLite `wms.db` et des journaux quotidiens `wms.log` : Windows `C:\ProgramData\wms\` · Linux / macOS `/wms/` (avec Docker, montez un volume sur `/wms`).

### Aperçu de l’API REST

- **Routes publiques** : `GET /` · `GET /health` · `POST /api/login`
- **Routes protégées** (`Authorization: Bearer <token>` requis) :

| Ressource | Endpoints |
|---|---|
| Déconnexion | `POST /api/logout` |
| Articles / Catégories / Entrepôts / Fournisseurs / Clients | `GET/POST /api/{res}` · `GET/DELETE /api/{res}/:id` · `POST /api/{res}/update` (`materials` / `categories` / `warehouses` / `suppliers` / `customers`) |
| Bons d’entrée / sortie | `GET/POST /api/{in,out}-orders` · `GET/DELETE /api/{in,out}-orders/:id` · `POST /api/{in,out}-orders/audit` · `GET /api/{in,out}-orders/:id/items` |
| Consultation des stocks | `GET /api/stocks` (filtrage multicritère + pagination) |

---

<a id="faq"></a>
## ❓ Questions fréquentes

<details>
<summary><b>Faut-il installer une base de données externe ? Quel est le compte par défaut ?</b></summary>
Non. La base SQLite embarquée crée automatiquement `wms.db` et ses tables au premier démarrage. Le compte par défaut est `admin` / `admin` ; modifiez le mot de passe et `JWT_SECRET` avant toute mise en production.
</details>

<details>
<summary><b>Que faire si le port est déjà utilisé ? Où sont stockées les données ?</b></summary>
Lancez avec `PORT=9090` ou modifiez `server.port` dans `application.yml`. Les données se trouvent dans `C:\ProgramData\wms` sous Windows et `/wms` sous Linux / macOS.
</details>

---

<a id="community"></a>
## 📚 Documentation et retours

- 📖 [Manuel utilisateur (chinois)](docs/用户操作手册.md) · [Guide de déploiement](DEPLOYMENT.md) · [Guide de retours](docs/FEEDBACK.md) · [Index de la documentation](docs/README.md)
- 🐛 [Signaler une Issue](https://github.com/shuying-code/rwms/issues/new/choose) (les mainteneurs traitent généralement les retours une fois par semaine)
- 📜 [Journal des modifications](CHANGELOG.md) · 🤝 [Contribuer](CONTRIBUTING.md) · 🔐 [Politique de sécurité](SECURITY.md) · ⚖️ [Code de conduite](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributeurs et tendances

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
  <p>⭐ Si <b>rwms</b> vous est utile, n’hésitez pas à laisser une étoile (Star) pour soutenir le projet open source !</p>
  <p>
    <a href="https://github.com/shuying-code/rwms/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/rwms/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Autres projets (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Retour en haut</a>)</p>
