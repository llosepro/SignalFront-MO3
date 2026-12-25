//! Unauthenticated public HTTPS reads from the configured online lobby
//! (`/v1/stats`, the online map library catalog/downloads, and optional gallery
//! category metadata). Blocking: call from worker threads only.

#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
use anyhow::{Context, ensure};
use anyhow::Result;

// The deployment sets this at build time; a runtime override supports staging.
pub const PUBLIC_LOBBY_URL: &str = "https://lobby.vera20k.org";
pub const DEFAULT_LOBBY_URL: &str = match option_env!("VERA20K_LOBBY_URL") {
    Some(value) => value,
    None => PUBLIC_LOBBY_URL,
};
pub const CLIENT_VERSION: &str = env!("VERA20K_VERSION");
pub const USER_AGENT: &str =
    concat!("VERA20k/", env!("VERA20K_VERSION"), " multiplayer-client");
pub const PROBE_USER_AGENT: &str = concat!("VERA20k/", env!("VERA20K_VERSION"), " probe");

/// The configured lobby's HTTPS origin: the build's, or `VERA20K_LOBBY_URL`
/// for staging.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
pub fn lobby_base_url() -> Result<String> {
    let base = std::env::var("VERA20K_LOBBY_URL").unwrap_or_else(|_| DEFAULT_LOBBY_URL.to_owned());
    ensure!(
        base.starts_with("https://") && !base[8..].chars().any(|ch| matches!(ch, '@' | '?' | '#')),
        "the online lobby needs its configured HTTPS service"
    );
    Ok(base)
}

/// The configured lobby's answer to a public read ([`lobby_get`]).
pub struct LobbyAnswer {
    pub status: u16,
    pub etag: Option<String>,
    pub content_range: Option<String>,
    pub body: Box<dyn std::io::Read>,
}

#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
#[derive(Clone, Copy)]
struct HttpTimeouts {
    connect: std::time::Duration,
    response_headers: std::time::Duration,
    per_read: std::time::Duration,
}

#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
const CATALOG_TIMEOUTS: HttpTimeouts = HttpTimeouts {
    connect: std::time::Duration::from_secs(15),
    response_headers: std::time::Duration::from_secs(30),
    per_read: std::time::Duration::from_secs(30),
};

// Map packages are larger than JSON catalogs and can stall between chunks on
// long routes. The download worker retries and, when the CDN supports it,
// asks for the remaining byte range.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
const MAP_DOWNLOAD_TIMEOUTS: HttpTimeouts = HttpTimeouts {
    connect: std::time::Duration::from_secs(20),
    response_headers: std::time::Duration::from_secs(60),
    per_read: std::time::Duration::from_secs(60),
};

/// `GET <path>` from the configured lobby, for the reads that need no
/// session (`/v1/stats`, the map library), with `If-None-Match` when
/// `if_none_match` is given. Blocking: worker threads only. Its timeouts are
/// per read, not the session agent's 12 s in all, so a library map still
/// arrives on a slow line.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
pub fn lobby_get(path: &str, if_none_match: Option<&str>) -> Result<LobbyAnswer> {
    lobby_get_with_headers(path, if_none_match, None, CATALOG_TIMEOUTS)
}

/// A map package GET. `offset > 0` asks a range-aware server for the bytes
/// after an already received prefix; servers that ignore `Range` answer 200
/// and the caller restarts the file.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
pub fn lobby_get_map(path: &str, offset: u64) -> Result<LobbyAnswer> {
    let range = (offset > 0).then(|| format!("bytes={offset}-"));
    lobby_get_with_headers(path, None, range.as_deref(), MAP_DOWNLOAD_TIMEOUTS)
}

#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
fn lobby_get_with_headers(
    path: &str,
    if_none_match: Option<&str>,
    range: Option<&str>,
    timeouts: HttpTimeouts,
) -> Result<LobbyAnswer> {
    let url = format!("{}{path}", lobby_base_url()?.trim_end_matches('/'));
    public_get(&url, if_none_match, range, timeouts)
}

#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
fn public_get(
    url: &str,
    if_none_match: Option<&str>,
    range: Option<&str>,
    timeouts: HttpTimeouts,
) -> Result<LobbyAnswer> {
    // Environment variables win; on Windows also use the current user's
    // Internet Settings proxy (Clash/v2ray-style local HTTP proxies).
    let proxy = configured_proxy();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .proxy(proxy)
        .https_only(true)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(timeouts.connect))
        .timeout_recv_response(Some(timeouts.response_headers))
        .timeout_per_read(Some(timeouts.per_read))
        .build()
        .into();
    let mut request = agent.get(url).header("User-Agent", USER_AGENT);
    if let Some(tag) = if_none_match {
        request = request.header("If-None-Match", tag);
    }
    if let Some(range) = range {
        request = request.header("Range", range);
    }
    let response = request
        .call()
        .with_context(|| format!("cannot reach {url}"))?;
    Ok(LobbyAnswer {
        status: response.status().as_u16(),
        etag: response
            .headers()
            .get("ETag")
            .and_then(|tag| tag.to_str().ok())
            .map(str::to_owned),
        content_range: response
            .headers()
            .get("Content-Range")
            .and_then(|range| range.to_str().ok())
            .map(str::to_owned),
        body: Box::new(response.into_body().into_reader()),
    })
}

/// Proxy for lobby HTTPS: standard environment variables first, then the
/// Windows user proxy when no environment proxy is configured.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
fn configured_proxy() -> Option<ureq::Proxy> {
    if let Some(proxy) = ureq::Proxy::try_from_env() {
        return Some(proxy);
    }

    #[cfg(windows)]
    if let Some(server) = windows_system_proxy_server()
        && let Ok(proxy) = ureq::Proxy::new(&server)
    {
        return Some(proxy);
    }

    None
}

/// Parses Windows `ProxyServer`, which may be `host:port` or
/// `http=...;https=...`; lobby traffic is HTTPS.
#[cfg(any(windows, test))]
fn select_windows_proxy_server(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }

    if !value.contains('=') {
        return Some(normalize_proxy_url(value));
    }

    let mut http_proxy = None;
    for entry in value.split(';') {
        let Some((scheme, server)) = entry.split_once('=') else {
            continue;
        };
        let scheme = scheme.trim().to_ascii_lowercase();
        let server = server.trim();
        if server.is_empty() {
            continue;
        }
        let server = normalize_proxy_url(server);
        if scheme == "https" {
            return Some(server);
        }
        if scheme == "http" && http_proxy.is_none() {
            http_proxy = Some(server);
        }
    }
    http_proxy
}

#[cfg(any(windows, test))]
fn normalize_proxy_url(server: &str) -> String {
    let server = server.trim();
    if server.starts_with("http://")
        || server.starts_with("https://")
        || server.starts_with("socks4://")
        || server.starts_with("socks5://")
    {
        server.to_owned()
    } else {
        format!("http://{server}")
    }
}

#[cfg(windows)]
fn windows_system_proxy_server() -> Option<String> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, KEY_READ, REG_DWORD, REG_SZ, RegCloseKey, RegOpenKeyExW,
        RegQueryValueExW,
    };

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe {
        let subkey = wide(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings");
        let mut hkey = std::ptr::null_mut();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        );
        if status != ERROR_SUCCESS {
            return None;
        }

        let enable_name = wide("ProxyEnable");
        let mut enabled = 0u32;
        let mut enabled_type = 0u32;
        let mut enabled_size = std::mem::size_of::<u32>() as u32;
        let enabled_status = RegQueryValueExW(
            hkey,
            enable_name.as_ptr(),
            std::ptr::null(),
            &mut enabled_type,
            &mut enabled as *mut u32 as *mut u8,
            &mut enabled_size,
        );

        if enabled_status != ERROR_SUCCESS || enabled_type != REG_DWORD || enabled != 1 {
            RegCloseKey(hkey);
            return None;
        }

        let server_name = wide("ProxyServer");
        let mut buffer = [0u16; 1024];
        let mut server_type = 0u32;
        let mut server_size = (buffer.len() * std::mem::size_of::<u16>()) as u32;
        let server_status = RegQueryValueExW(
            hkey,
            server_name.as_ptr(),
            std::ptr::null(),
            &mut server_type,
            buffer.as_mut_ptr() as *mut u8,
            &mut server_size,
        );
        RegCloseKey(hkey);

        if server_status != ERROR_SUCCESS || server_type != REG_SZ {
            return None;
        }

        let char_count = (server_size as usize / std::mem::size_of::<u16>()).min(buffer.len());
        let server = String::from_utf16_lossy(&buffer[..char_count]);
        select_windows_proxy_server(server.trim_end_matches('\0'))
    }
}

/// The browser build starts no worker thread for these reads
/// ([`crate::app::worker::THREADS`]).
#[cfg(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown"))]
pub fn lobby_get(_path: &str, _if_none_match: Option<&str>) -> Result<LobbyAnswer> {
    anyhow::bail!("the browser build reads the lobby only through its session")
}

#[cfg(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown"))]
pub fn lobby_get_map(_path: &str, _offset: u64) -> Result<LobbyAnswer> {
    anyhow::bail!("the browser build reads the lobby only through its session")
}

/// Optional gallery metadata for the official lobby. A custom lobby owns its
/// own catalog and never contacts the production website for these categories.
pub fn gallery_categories_get() -> Result<Option<LobbyAnswer>> {
    #[cfg(not(all(feature = "wasm", target_arch = "wasm32", target_os = "unknown")))]
    if lobby_base_url()?.trim_end_matches('/') == PUBLIC_LOBBY_URL {
        return public_get(
            "https://vera20k.org/maps/categories.json",
            None,
            None,
            CATALOG_TIMEOUTS,
        )
        .map(Some);
    }
    Ok(None)
}
