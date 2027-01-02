# Security Policy

如发现 `rwms` 的安全漏洞（例如鉴权绕过、越权操作、注入或敏感信息泄露），请勿在公开 Issue 中披露可利用细节。

请通过 GitHub Security Advisory 私密提交：
<https://github.com/shuying-code/rwms/security/advisories/new>

生产部署前建议通过环境变量配置强随机 JWT 密钥、修改默认管理员密码并启用 HTTPS 反向代理。