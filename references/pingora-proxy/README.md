# 参考：最小 Pingora 反向代理

这是给 **AI** 看的参考实现，用户不需要碰这些文件。

当用户上线项目、且没有明确要求 nginx/Caddy 时，AI 要**自己写一个最小的 Pingora 代理并部署**（用户机器上通常没有现成封装）。写的时候参考本目录：

- `src/main.rs`：端口 → 上游的固定转发写法（`make_service!` 宏注册 service、`PortProxy` 实现 `ProxyHttp`、真实 IP 透传、长超时）。新增项目只要加一行 service、改端口和上游地址。
- `Cargo.toml`：依赖 `pingora`（features `openssl` + `lb`）、`async-trait` 等。
- `Cargo.lock`：已验证可用的依赖版本。
- `src/file_server.rs`：（可选）静态文件服务，用户要托管纯静态文件时参考。

**注意**：这只是参考模板，AI 要根据用户实际项目的端口/域名改写，不要原样使用里面的示例路由（`9502` / `9503` / `9504`）。编译产物是单二进制，配成后台服务即可。用户全程不用写一行代码。

## 安全约束（AI 必读，改写模板时逐条落实）

1. **监听地址**：默认只监听 `127.0.0.1`（`add_tcp("127.0.0.1:端口")`）。配合 Cloudflare 隧道/花生壳时隧道客户端连本机端口就够了；监听 `0.0.0.0` 等于把端口直接暴露公网、绕过 Cloudflare 的防护，除非用户选方案 C（云服务器直连）且已配好防火墙，否则禁止。
2. **固定转发**：上游写死为 `127.0.0.1:端口`，按入口端口一一对应，**不做按请求 URL 动态选目标**的转发，避免被当成开放代理 / SSRF 跳板。
3. **HTTPS 交给外层**：走 Cloudflare 隧道时由 Cloudflare 终止 TLS，代理不碰证书私钥；`CERT`/`KEY` 只在用户明确要代理直连 TLS（方案 C）时才启用。
4. **真实 IP 透传**：`cf-connecting-ip` 优先，再取 `x-forwarded-for`，让应用层能做限流/黑名单（见 `src/main.rs` 的 `upstream_request_filter`）。
5. **鉴权不在此层**：代理只转发，登录鉴权、防注入、防越权由应用代码按 `references/security-coding.md` 实现；上线前按 `references/deployment.md` D.4 做安全自查。
