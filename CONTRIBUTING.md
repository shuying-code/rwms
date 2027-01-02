# Contributing to RWMS

感谢关注 RWMS（Rust 仓库管理系统）！欢迎提交 Bug 报告、功能建议与 Pull Request。

## 项目结构（5-Crate DDD Workspace）

- `rwms-domain`：领域实体、值对象、仓储 Trait 与业务规则
- `rwms-application`：应用服务与 DTO
- `rwms-interfaces`：REST API 路由与请求处理器
- `rwms-infrastructure`：SeaORM SQLite 实现、配置与认证基础设施
- `rwms-server`：程序入口与静态 Web UI 托管

## 本地验证

```bash
cargo check --workspace
cargo test --workspace
cargo build --release
```

发起 PR 前请确认没有提交数据库文件、日志或敏感配置，并遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。