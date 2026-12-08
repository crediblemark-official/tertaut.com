use std::net::{IpAddr, SocketAddr};

use axum::http::HeaderMap;

fn is_trusted_proxy_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || (v6.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

/// Resolves client IP safely: only trusts `X-Forwarded-For` / `CF-Connecting-IP`
/// when the direct TCP peer is a loopback or private reverse-proxy address.
pub fn resolve_client_ip(peer: Option<SocketAddr>, headers: &HeaderMap) -> Option<String> {
    let trusted_proxy = peer.map(|p| is_trusted_proxy_ip(p.ip())).unwrap_or(false);
    if trusted_proxy {
        if let Some(cf) = headers
            .get("cf-connecting-ip")
            .and_then(|v| v.to_str().ok())
        {
            let trimmed = cf.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            if let Some(first) = xff
                .split(',')
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return Some(first.to_string());
            }
        }
    }
    peer.map(|p| p.ip().to_string())
}

/// Escapes HTML special characters before interpolating into transactional email bodies.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn ignores_forwarded_for_from_untrusted_public_peer() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("1.2.3.4"));
        let peer: SocketAddr = "203.0.113.10:5555".parse().unwrap();
        assert_eq!(
            resolve_client_ip(Some(peer), &headers).as_deref(),
            Some("203.0.113.10")
        );
    }

    #[test]
    fn trusts_forwarded_for_from_loopback_proxy() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.7, 127.0.0.1"),
        );
        let peer: SocketAddr = "127.0.0.1:4000".parse().unwrap();
        assert_eq!(
            resolve_client_ip(Some(peer), &headers).as_deref(),
            Some("198.51.100.7")
        );
    }

    #[test]
    fn escapes_html_injection_chars() {
        assert_eq!(
            escape_html("<script>alert(\"xss\")</script>"),
            "&lt;script&gt;alert(&quot;xss&quot;)&lt;/script&gt;"
        );
    }
}
