use async_trait::async_trait;
use bytes::Bytes;
use percent_encoding::percent_decode;
use pingora::http::ResponseHeader;
use pingora::prelude::*;
use std::io::{self, SeekFrom};
use std::path::{Component, Path, PathBuf};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

const FILES_DIR: &str = "/var/www/uploads";
const CHUNK: usize = 64 * 1024;

/// 直接读取 www/file_upload/uploads/ 的静态文件服务，按日期目录组织，无上游后端。
pub struct FileServer {
    root: PathBuf,
}

impl FileServer {
    pub fn new() -> Self {
        std::fs::create_dir_all(FILES_DIR).expect("create uploads dir");
        Self {
            root: std::fs::canonicalize(FILES_DIR).expect("canonicalize uploads dir"),
        }
    }

    async fn dispatch(&self, session: &mut Session) -> Result<()> {
        let method = session.req_header().method.as_str().to_string();
        if method != "GET" && method != "HEAD" {
            return self.text(session, 405, "仅支持 GET / HEAD").await;
        }

        let raw_path = session.req_header().uri.path().to_string();
        if raw_path.is_empty() || raw_path == "/" {
            return self.listing(session, &method, "").await;
        }

        let decoded = match percent_decode(raw_path.as_bytes()).decode_utf8() {
            Ok(v) => v.into_owned(),
            Err(_) => return self.text(session, 400, "路径编码无效").await,
        };

        let mut target = self.root.clone();
        for comp in Path::new(decoded.trim_start_matches('/')).components() {
            match comp {
                Component::Normal(part) => {
                    if part.to_string_lossy().starts_with('.') {
                        return self.text(session, 400, "不允许访问隐藏文件").await;
                    }
                    target.push(Path::new(part));
                }
                _ => return self.text(session, 400, "非法路径").await,
            }
        }

        let meta = match tokio::fs::metadata(&target).await {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return self.text(session, 404, "文件不存在").await
            }
            Err(e) => {
                return self
                    .text(session, 500, &format!("读取文件信息失败: {e}"))
                    .await
            }
        };
        let canonical = tokio::fs::canonicalize(&target)
            .await
            .map_err(|e| Error::because(ErrorType::InternalError, "canonicalize file", e))?;
        if !canonical.starts_with(&self.root) {
            return self.text(session, 403, "禁止访问").await;
        }

        if meta.is_dir() {
            let rel = decoded.trim_start_matches('/');
            return self.listing(session, &method, rel).await;
        }
        if !meta.is_file() {
            return self.text(session, 404, "不是文件").await;
        }

        let name = target
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.serve_file(session, &method, canonical, meta.len(), &name)
            .await
    }

    async fn serve_file(
        &self,
        session: &mut Session,
        method: &str,
        path: PathBuf,
        len: u64,
        name: &str,
    ) -> Result<()> {
        let mut start = 0u64;
        let mut end = len.saturating_sub(1);
        let mut status = 200u16;

        let range = session
            .req_header()
            .headers
            .get("range")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        if let Some(header) = range {
            match parse_range(&header, len) {
                Ok(Some((s, e))) => {
                    start = s;
                    end = e;
                    status = 206;
                }
                Ok(None) => {}
                Err(()) => {
                    let mut resp = ResponseHeader::build(416, None)?;
                    resp.insert_header("Content-Range", format!("bytes */{len}"))?;
                    resp.set_content_length(0)?;
                    session.write_response_header(Box::new(resp), true).await?;
                    return Ok(());
                }
            }
        }

        let body_len = if len == 0 { 0 } else { end - start + 1 };
        let mut resp = ResponseHeader::build(status, None)?;
        // 一律作为不可执行的二进制下载，避免 html/js/svg 等被浏览器内联渲染执行。
        resp.insert_header("Content-Type", "application/octet-stream")?;
        resp.insert_header("X-Content-Type-Options", "nosniff")?;
        resp.insert_header("Content-Security-Policy", "default-src 'none'; sandbox")?;
        resp.insert_header("X-Frame-Options", "DENY")?;
        resp.insert_header("Content-Disposition", disposition(name))?;
        resp.insert_header("Accept-Ranges", "bytes")?;
        resp.set_content_length(body_len as usize)?;
        if status == 206 {
            resp.insert_header("Content-Range", format!("bytes {start}-{end}/{len}"))?;
        }

        println!("[files] {method} /{name} {status} {body_len} bytes");
        if method == "HEAD" || body_len == 0 {
            session.write_response_header(Box::new(resp), true).await?;
            return Ok(());
        }

        session.write_response_header(Box::new(resp), false).await?;
        let mut file = File::open(&path)
            .await
            .map_err(|e| Error::because(ErrorType::InternalError, "open file", e))?;
        if start > 0 {
            file.seek(SeekFrom::Start(start))
                .await
                .map_err(|e| Error::because(ErrorType::InternalError, "seek file", e))?;
        }

        let mut remaining = body_len;
        let mut buf = vec![0u8; CHUNK];
        while remaining > 0 {
            let want = remaining.min(CHUNK as u64) as usize;
            let n = file
                .read(&mut buf[..want])
                .await
                .map_err(|e| Error::because(ErrorType::InternalError, "read file", e))?;
            if n == 0 {
                break;
            }
            session
                .write_response_body(Some(Bytes::copy_from_slice(&buf[..n])), false)
                .await?;
            remaining -= n as u64;
        }
        session.write_response_body(None, true).await?;
        Ok(())
    }

    async fn listing(&self, session: &mut Session, method: &str, rel: &str) -> Result<()> {
        let dir = if rel.is_empty() {
            self.root.clone()
        } else {
            self.root.join(rel.trim_end_matches('/'))
        };
        let prefix = if rel.is_empty() {
            String::new()
        } else {
            format!("{}/", rel.trim_end_matches('/'))
        };

        let mut entries: Vec<(String, bool)> = Vec::new();
        if let Ok(mut read_dir) = tokio::fs::read_dir(&dir).await {
            while let Ok(Some(entry)) = read_dir.next_entry().await {
                let is_dir = entry
                    .metadata()
                    .await
                    .map(|m| m.is_dir())
                    .unwrap_or(false);
                let is_file = entry
                    .metadata()
                    .await
                    .map(|m| m.is_file())
                    .unwrap_or(false);
                if !is_dir && !is_file {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.starts_with('.') {
                    entries.push((name, is_dir));
                }
            }
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0));

        let mut html = format!(
            "<!doctype html><meta charset=\"utf-8\"><title>文件列表</title><h1>文件列表 / {prefix}</h1><ul>"
        );
        for (name, is_dir) in entries {
            html.push_str(&format!(
                "<li><a href=\"/{}{}{}\">{}</a></li>",
                prefix,
                pct_encode(&name),
                if is_dir { "/" } else { "" },
                escape_html(&name)
            ));
        }
        html.push_str("</ul>");

        let body = Bytes::from(html);
        let mut resp = ResponseHeader::build(200, None)?;
        resp.insert_header("Content-Type", "text/html; charset=utf-8")?;
        resp.insert_header("X-Content-Type-Options", "nosniff")?;
        resp.insert_header("Content-Security-Policy", "default-src 'none'")?;
        resp.set_content_length(body.len())?;
        println!("[files] {method} /{prefix} 200 {} bytes", body.len());
        session.write_response_header(Box::new(resp), false).await?;
        if method == "HEAD" {
            session.write_response_body(None, true).await?;
        } else {
            session.write_response_body(Some(body), true).await?;
        }
        Ok(())
    }

    async fn text(&self, session: &mut Session, code: u16, msg: &str) -> Result<()> {
        let body = Bytes::from(format!("{code} {msg}\n"));
        let mut resp = ResponseHeader::build(code, None)?;
        resp.insert_header("Content-Type", "text/plain; charset=utf-8")?;
        resp.insert_header("X-Content-Type-Options", "nosniff")?;
        resp.insert_header("Content-Security-Policy", "default-src 'none'")?;
        resp.set_content_length(body.len())?;
        println!("[files] {code} {msg}");
        session.write_response_header(Box::new(resp), false).await?;
        session.write_response_body(Some(body), true).await?;
        Ok(())
    }
}

#[async_trait]
impl ProxyHttp for FileServer {
    type CTX = ();

    fn new_ctx(&self) -> Self::CTX {}

    async fn request_filter(&self, session: &mut Session, _ctx: &mut Self::CTX) -> Result<bool> {
        if let Err(e) = self.dispatch(session).await {
            eprintln!("[files] request failed: {e}");
        }
        Ok(true)
    }

    async fn upstream_peer(
        &self,
        _session: &mut Session,
        _ctx: &mut Self::CTX,
    ) -> Result<Box<HttpPeer>> {
        Err(Error::new(ErrorType::InternalError))
    }
}

/// 支持单段 bytes=start-end / start- / -suffix，多段范围返回 Err（416）。
fn parse_range(header: &str, len: u64) -> std::result::Result<Option<(u64, u64)>, ()> {
    if len == 0 {
        return Ok(None);
    }
    let spec = header.trim().strip_prefix("bytes=").ok_or(())?;
    if spec.contains(',') {
        return Err(());
    }
    let (raw_start, raw_end) = spec.split_once('-').ok_or(())?;
    if raw_start.is_empty() && raw_end.is_empty() {
        return Err(());
    }

    let (start, end) = if raw_start.is_empty() {
        let suffix: u64 = raw_end.parse().map_err(|_| ())?;
        if suffix == 0 {
            return Err(());
        }
        (len.saturating_sub(suffix), len - 1)
    } else {
        let start: u64 = raw_start.parse().map_err(|_| ())?;
        let end = if raw_end.is_empty() {
            len - 1
        } else {
            raw_end.parse().map_err(|_| ())?
        };
        (start, end)
    };

    if start >= len || start > end {
        return Err(());
    }
    Ok(Some((start, end.min(len - 1))))
}

fn disposition(name: &str) -> String {
    let mut ascii = String::new();
    for c in name.chars() {
        if c.is_ascii() && !c.is_control() && c != '"' && c != '\\' {
            ascii.push(c);
        } else {
            ascii.push('_');
        }
    }
    if ascii.is_empty() {
        ascii.push_str("download");
    }
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{}", pct_encode(name))
}

fn pct_encode(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn escape_html(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}
