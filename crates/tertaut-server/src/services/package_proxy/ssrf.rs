use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::error::AppError;

pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_forbidden_ipv4(mapped);
            }
            is_forbidden_ipv6(v6)
        }
    }
}

fn is_forbidden_ipv4(v4: Ipv4Addr) -> bool {
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        || (v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64)
}

fn is_forbidden_ipv6(v6: Ipv6Addr) -> bool {
    v6.is_loopback()
        || v6.is_unspecified()
        || v6.is_multicast()
        || (v6.segments()[0] & 0xfe00) == 0xfc00
        || (v6.segments()[0] & 0xffc0) == 0xfe80
}

pub async fn validate_safe_external_url(raw_url: &str) -> Result<reqwest::Url, AppError> {
    let parsed = reqwest::Url::parse(raw_url.trim())
        .map_err(|_| AppError::BadRequest("URL upstream/webhook tidak valid".into()))?;

    let scheme = parsed.scheme();
    if scheme != "https" && scheme != "http" {
        return Err(AppError::BadRequest(
            "hanya skema http/https yang diizinkan".into(),
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::BadRequest(
            "URL tidak boleh mengandung kredensial userinfo".into(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::BadRequest("host URL tidak valid".into()))?
        .trim_end_matches('.')
        .to_ascii_lowercase();

    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host == "metadata.google.internal"
    {
        return Err(AppError::BadRequest(
            "host internal/localhost tidak diizinkan".into(),
        ));
    }

    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_forbidden_ip(ip) {
            return Err(AppError::BadRequest(
                "alamat IP privat/loopback tidak diizinkan".into(),
            ));
        }
        return Ok(parsed);
    }

    let port = parsed.port_or_known_default().unwrap_or(443);
    let addrs = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|_| AppError::BadRequest("gagal melakukan resolusi DNS host target".into()))?;

    let mut resolved_any = false;
    for addr in addrs {
        resolved_any = true;
        if is_forbidden_ip(addr.ip()) {
            return Err(AppError::BadRequest(
                "host mengarah ke alamat IP privat/internal yang dilarang".into(),
            ));
        }
    }
    if !resolved_any {
        return Err(AppError::BadRequest("host tidak memiliki alamat IP".into()));
    }

    Ok(parsed)
}

pub fn validate_safe_subpath(subpath: &str) -> Result<String, AppError> {
    let lower = subpath.to_ascii_lowercase();
    if subpath.contains('\0')
        || subpath.contains('\\')
        || lower.contains("%2e")
        || lower.contains("%00")
        || subpath.contains('?')
        || subpath.contains('#')
    {
        return Err(AppError::BadRequest("subpath tidak valid".into()));
    }
    for seg in subpath.split('/') {
        if seg == ".." || seg == "." {
            return Err(AppError::BadRequest(
                "path traversal tidak diizinkan".into(),
            ));
        }
    }
    Ok(subpath.trim_start_matches('/').to_string())
}
