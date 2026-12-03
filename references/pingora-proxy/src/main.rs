mod file_server;

use async_trait::async_trait;
use file_server::FileServer;
use pingora::http::ResponseHeader;
use pingora::prelude::*;
use std::time::Duration;

#[allow(dead_code)] // 需要 HTTPS 直连时启用；证书路径按实际环境填写
const CERT: &str = "/etc/ssl/certs/fullchain.cer";
#[allow(dead_code)] // 需要 HTTPS 直连时启用；私钥路径按实际环境填写
const KEY: &str = "/etc/ssl/private/private.key";

/// 端口分流代理：每个监听端口对应一个固定上游。
/// 新增项目时：在 main() 里加一个 service，分配一个入口端口 + 上游地址，重编译即可。
struct PortProxy {
    /// 上游地址（形如 "127.0.0.1:9101"）
    upstream: &'static str,
    /// 日志标识
    name: &'static str,
}

#[async_trait]
impl ProxyHttp for PortProxy {
    type CTX = ();

    fn new_ctx(&self) -> Self::CTX {}

    async fn upstream_peer(&self, session: &mut Session, _ctx: &mut ()) -> Result<Box<HttpPeer>> {
        let mut peer = Box::new(HttpPeer::new(self.upstream, false, String::new()));

        // 长超时（对应原 nginx 的 proxy_read/send_timeout 3600s）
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
        // 客户端真实 IP（对应 nginx 的 $remote_addr）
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

        // X-Forwarded-For：CF-Connecting-IP 优先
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

        // X-Forwarded-Proto
        let scheme = if session.req_header().uri.scheme_str() == Some("https") {
            "https"
        } else {
            "http"
        };
        let xfp = match session.get_header_bytes("x-forwarded-proto") {
            p if !p.is_empty() => String::from_utf8_lossy(p).to_string(),
            _ => scheme.to_string(),
        };

        upstream_request.insert_header("X-Real-IP", client_ip.as_str())?;
        upstream_request.insert_header("X-Forwarded-For", xff.as_str())?;
        upstream_request.insert_header("X-Forwarded-Proto", xfp.as_str())?;

        Ok(())
    }

    /// 响应原样回传：Range 206 / SSE / chunked 不修改
    async fn upstream_response_filter(
        &self,
        _session: &mut Session,
        _upstream_response: &mut ResponseHeader,
        _ctx: &mut Self::CTX,
    ) -> Result<()> {
        Ok(())
    }
}

/// 创建一个代理 service
macro_rules! make_service {
    ($conf:expr, $name:expr, $upstream:expr, $listen:expr) => {{
        let mut svc = http_proxy_service(
            $conf,
            PortProxy {
                upstream: $upstream,
                name: $name,
            },
        );
        svc.add_tcp($listen);
        svc
    }};
}

fn main() {
    let mut server = Server::new(None).unwrap();
    server.bootstrap();

    // ── 路由表（示例）──────────────────────────────────────────
    // 格式：入口端口 → 上游地址（你的项目实际监听端口）
    // 新增项目：复制一行 make_service!，改服务名、端口和上游，重编译即可。
    // 对外域名在 Cloudflare 隧道 / 花生壳里配，不写在这里。
    //
    // 安全：默认只监听 127.0.0.1（本机），隧道客户端连本机端口就够了。
    // 只有云服务器直连（方案 C）且已配防火墙时，才把监听改成 0.0.0.0，
    // 否则等于把端口裸奔公网、绕过 Cloudflare 的防护。
    //
    //  入口端口   上游              用途
    //  ────────  ───────────────  ──────────────────────
    //  9502      127.0.0.1:9510  示例项目 A
    //  9503      127.0.0.1:9511  示例项目 B
    // ─────────────────────────────────────────────────────────────

    // 1) 示例项目 A：入口 9502 → 上游 9510
    server.add_service(make_service!(
        &server.configuration,
        "project_a",
        "127.0.0.1:9510",
        "127.0.0.1:9502"
    ));

    // 2) 示例项目 B：入口 9503 → 上游 9511
    server.add_service(make_service!(
        &server.configuration,
        "project_b",
        "127.0.0.1:9511",
        "127.0.0.1:9503"
    ));

    // 3)（可选）静态文件下载：直接读本地目录，无独立后端
    // let mut files = http_proxy_service(&server.configuration, FileServer::new());
    // files.add_tcp("127.0.0.1:9504");
    // server.add_service(files);

    // 4)（可选）HTTPS 直连：仅方案 C 且已配防火墙时用，需要填 CERT/KEY
    // let mut tls = http_proxy_service(&server.configuration,
    //     PortProxy { upstream: "127.0.0.1:9510", name: "tls" });
    // tls.add_tls("127.0.0.1:8443", CERT, KEY).expect("TLS failed");
    // server.add_service(tls);

    println!("proxy started: 127.0.0.1:9502 -> 127.0.0.1:9510 (project_a), 127.0.0.1:9503 -> 127.0.0.1:9511 (project_b)");
    server.run_forever();
}
