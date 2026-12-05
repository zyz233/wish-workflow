# 最小 Pingora 反向代理（写法参考）

> **读取纪律**：同一会话只读一次。SKILL、deployment、rust_cms 适配器里的指向都只是指路，读过就复用，不要重复打开。

> **什么时候读**：用户明确要上线、没指定 nginx/Caddy，AI 决定自己写一个最小代理时。
> **定位**：这是给 AI 的写法参考，不是可直接 cargo run 的源码包。仓库不再附带完整 Cargo 工程和 `Cargo.lock`——AI 按当前 pingora 版本新建项目、复制骨架、编译验证。
> **验证过的版本**：pingora `0.9.x`（2025-12）。API 会变，编译不过按报错调整，不要硬贴旧签名。

## 安全约束（先落实，再写代码）

1. **只监听 `127.0.0.1`**：配合 Cloudflare 隧道 / 花生壳时，隧道客户端连本机端口就够了。监听 `0.0.0.0` 等于绕过 Cloudflare 把端口裸奔公网；只有方案 C（云服务器直连）且已配防火墙时才允许。
2. **固定上游**：入口端口一一对应写死的 `127.0.0.1:上游端口`，**不要按请求 URL 动态选目标**，避免被当成开放代理 / SSRF 跳板。
3. **HTTPS 交给外层**：走 Cloudflare 隧道时由 Cloudflare 终止 TLS，代理不碰证书私钥；只有用户明确要代理直连 TLS（方案 C）时才启用 `CERT` / `KEY`。
4. **真实 IP 透传**：`cf-connecting-ip` 优先，再取 `x-forwarded-for`，让应用层能做限流/黑名单。
5. **鉴权不在此层**：登录、防注入、防越权由应用代码按 `references/security-coding.md` 做；上线前按 `references/deployment.md` D.4 自查。

## 新建项目

```bash
cargo new --bin my-proxy
cd my-proxy
```

`Cargo.toml`：

```toml
[package]
name = "my-proxy"
version = "0.1.0"
edition = "2021"

[dependencies]
async-trait = "0.1"
pingora = { version = "0.9", features = ["openssl", "lb"] }
```

> 不需要 HTTPS 直连时可以去掉 `openssl` feature；但 Cloudflare 隧道场景保留也无害。不要为了省事把版本写成 `*`。

## 最小 `src/main.rs`

```rust
use async_trait::async_trait;
use pingora::prelude::*;
use std::time::Duration;

#[allow(dead_code)] // 仅方案 C 直连 TLS 时启用，路径按实际环境填
const CERT: &str = "/etc/ssl/certs/fullchain.cer";
#[allow(dead_code)]
const KEY: &str = "/etc/ssl/private/private.key";

struct PortProxy {
    upstream: &'static str,
    name: &'static str,
}

#[async_trait]
impl ProxyHttp for PortProxy {
    type CTX = ();

    fn new_ctx(&self) -> Self::CTX {}

    async fn upstream_peer(&self, session: &mut Session, _ctx: &mut ()) -> Result<Box<HttpPeer>> {
        let mut peer = Box::new(HttpPeer::new(self.upstream, false, String::new()));
        peer.options.read_timeout = Some(Duration::from_secs(3600));
        peer.options.write_timeout = Some(Duration::from_secs(3600));
        peer.options.idle_timeout = Some(Duration::from_secs(3600));
        println!("[{}] {} -> {}", self.name, session.req_header().uri.path(), self.upstream);
        Ok(peer)
    }

    async fn upstream_request_filter(
        &self,
        session: &mut Session,
        upstream_request: &mut RequestHeader,
        _ctx: &mut Self::CTX,
    ) -> Result<()> {
        let client_ip = session
            .client_addr()
            .map(|addr| {
                let s = addr.to_string();
                match s.rsplit_once(':') {
                    Some((ip, _)) => ip.trim_matches(|c| c == '[' || c == ']').to_string(),
                    None => s,
                }
            })
            .unwrap_or_else(|| "127.0.0.1".to_string());

        let xff = match session.get_header_bytes("cf-connecting-ip") {
            cf if !cf.is_empty() => String::from_utf8_lossy(cf).to_string(),
            _ => {
                let existing = session.get_header_bytes("x-forwarded-for");
                if existing.is_empty() {
                    client_ip.clone()
                } else {
                    String::from_utf8_lossy(existing).to_string()
                }
            }
        };

        let scheme = if session.req_header().uri.scheme_str() == Some("https") { "https" } else { "http" };
        let xfp = match session.get_header_bytes("x-forwarded-proto") {
            p if !p.is_empty() => String::from_utf8_lossy(p).to_string(),
            _ => scheme.to_string(),
        };

        upstream_request.insert_header("X-Real-IP", client_ip.as_str())?;
        upstream_request.insert_header("X-Forwarded-For", xff.as_str())?;
        upstream_request.insert_header("X-Forwarded-Proto", xfp.as_str())?;
        Ok(())
    }

    async fn upstream_response_filter(
        &self,
        _session: &mut Session,
        _upstream_response: &mut ResponseHeader,
        _ctx: &mut Self::CTX,
    ) -> Result<()> {
        Ok(())
    }
}

macro_rules! make_service {
    ($conf:expr, $name:expr, $upstream:expr, $listen:expr) => {{
        let mut svc = http_proxy_service($conf, PortProxy { upstream: $upstream, name: $name });
        svc.add_tcp($listen);
        svc
    }};
}

fn main() {
    let mut server = Server::new(None).unwrap();
    server.bootstrap();

    // 入口端口 -> 上游，一行一个项目；示例端口按实际改
    server.add_service(make_service!(&server.configuration, "project_a", "127.0.0.1:9510", "127.0.0.1:9502"));
    server.add_service(make_service!(&server.configuration, "project_b", "127.0.0.1:9511", "127.0.0.1:9503"));

    println!("proxy started: 127.0.0.1:9502 -> 127.0.0.1:9510, 127.0.0.1:9503 -> 127.0.0.1:9511");
    server.run_forever();
}
```

## 静态文件（可选，别默认手写）

用户要托管纯静态文件时，优先让项目框架直接托管，或用 nginx/Caddy。非要在代理里内置，至少做到：只读、防目录穿越、隐藏文件拒绝、禁止把上传目录当程序执行、支持 `HEAD`/`Range`、`Content-Type` 用 `application/octet-stream` 或白名单。写完后按 `references/security-coding.md` 过一遍上传与路径穿越。

## 编译、运行、验证

```bash
cargo build --release
./target/release/my-proxy &
curl -I http://127.0.0.1:9502/
```

- 代理起来后，先 `curl` 本机入口端口，再 `curl` 公网域名，最后用手机开一次；三层都通才算完。
- 配开机自启：Linux 用 systemd（`Restart=always`），macOS 用 launchd。`nohup` 不算配好。
- 二进制是单文件，放运行目录，日志写文件，别把 `target/` 一起交付。

## 常见坑

- **API 会变**：`HttpPeer::new` 的参数、`ProxyHttp` 的方法签名在不同版本有差异；编译不过先看 pingora 当前版本的 docs/示例，不要硬贴旧代码。
- **不要监听 `0.0.0.0`**：除非方案 C 且防火墙只放行必要端口；否则 Cloudflare 的防护等于白配。
- **不要动态转发**：上游写死，别根据请求头/URL 改目标，避免 SSRF/开放代理。
- **不要提交 `Cargo.lock` 到 skill 仓库**：每个项目依赖树不同，让 AI 在实际项目里生成。
- **必须编译验证**：AI 写完后要真的 `cargo build --release` 通过、`curl` 通，再把结果交给用户；不许把没编译过的代码当成品。
