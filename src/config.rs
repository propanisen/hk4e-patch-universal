//! Server target configuration.
//!
//! Lookup order (first match wins):
//! 1. environment variable `HK4E_PATCH_SERVER`
//! 2. file `hk4e-patch-server.txt` next to the game executable
//!    (first line that is not empty and does not start with `#`)
//! 3. default `127.0.0.1:8088`
//!
//! Accepted formats: `host`, `host:port`, `http://host:port`, `https://host[:port]`
//! (trailing path is ignored). Without a port, http uses 8088 and https 443.

use lazy_static::lazy_static;

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 8088;
const DEFAULT_HTTPS_PORT: u16 = 443;
const ENV_VAR: &str = "HK4E_PATCH_SERVER";
const FILE_NAME: &str = "hk4e-patch-server.txt";

pub struct Target {
    pub host: String,
    pub port: u16,
    /// The server speaks HTTPS (address given as `https://...`).
    pub secure: bool,
    pub source: &'static str,
}

lazy_static! {
    pub static ref TARGET: Target = load();
}

fn parse(raw: &str) -> Option<(String, u16, bool)> {
    let s = raw.trim();
    let (s, secure) = match s.strip_prefix("https://") {
        Some(rest) => (rest, true),
        None => (s.strip_prefix("http://").unwrap_or(s), false),
    };
    let s = s.split('/').next()?.trim();
    if s.is_empty() {
        return None;
    }
    let default_port = if secure { DEFAULT_HTTPS_PORT } else { DEFAULT_PORT };
    match s.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() => Some((h.to_string(), p.parse().ok()?, secure)),
        Some(_) => None,
        None => Some((s.to_string(), default_port, secure)),
    }
}

fn from_file() -> Option<(String, u16, bool)> {
    let exe = std::env::current_exe().ok()?;
    let text = std::fs::read_to_string(exe.parent()?.join(FILE_NAME)).ok()?;
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .and_then(parse)
}

fn load() -> Target {
    if let Some((host, port, secure)) = std::env::var(ENV_VAR).ok().as_deref().and_then(parse) {
        return Target { host, port, secure, source: "env HK4E_PATCH_SERVER" };
    }
    if let Some((host, port, secure)) = from_file() {
        return Target { host, port, secure, source: FILE_NAME };
    }
    Target { host: DEFAULT_HOST.to_string(), port: DEFAULT_PORT, secure: false, source: "default" }
}

/// `http(s)://host:port` without trailing slash.
pub fn base_url() -> String {
    let scheme = if TARGET.secure { "https" } else { "http" };
    format!("{scheme}://{}:{}", TARGET.host, TARGET.port)
}

// ---------------------------------------------------------------------------
// Optional key override
//
// If these files exist next to the game executable they replace the keys that
// are embedded at build time, so servers with custom keys need no rebuild:
//   hk4e-patch-server_public_key.bin   (raw 268-byte RSA key blob)
//   hk4e-patch-sdk_public_key.xml      (SDK RSA public key, XML format)
// ---------------------------------------------------------------------------

static EMBEDDED_SERVER_KEY: &[u8] = include_bytes!("../server_public_key.bin");
static EMBEDDED_SDK_KEY: &str = include_str!("../sdk_public_key.xml");

fn exe_dir_file(name: &str) -> Option<std::path::PathBuf> {
    let p = std::env::current_exe().ok()?.parent()?.join(name);
    p.is_file().then_some(p)
}

lazy_static! {
    pub static ref SERVER_KEY: (Vec<u8>, &'static str) = {
        match exe_dir_file("hk4e-patch-server_public_key.bin").and_then(|p| std::fs::read(p).ok()) {
            Some(k) if k.len() == EMBEDDED_SERVER_KEY.len() => (k, "hk4e-patch-server_public_key.bin"),
            Some(k) => {
                println!("[!] server key file has {} bytes, expected {}; using embedded key",
                         k.len(), EMBEDDED_SERVER_KEY.len());
                (EMBEDDED_SERVER_KEY.to_vec(), "embedded")
            }
            None => (EMBEDDED_SERVER_KEY.to_vec(), "embedded"),
        }
    };
    pub static ref SDK_KEY: (String, &'static str) = {
        match exe_dir_file("hk4e-patch-sdk_public_key.xml").and_then(|p| std::fs::read_to_string(p).ok()) {
            Some(k) if k.contains("<RSAKeyValue>") => (k.trim().to_string(), "hk4e-patch-sdk_public_key.xml"),
            Some(_) => {
                println!("[!] SDK key file is not an <RSAKeyValue> document; using embedded key");
                (EMBEDDED_SDK_KEY.to_string(), "embedded")
            }
            None => (EMBEDDED_SDK_KEY.to_string(), "embedded"),
        }
    };
}

// ---------------------------------------------------------------------------
// Official dispatch blocking
//
// By default the CcpBlocker module resolves the official global dispatch hosts
// to 0.0.0.0 so the client cannot fall back to them. Under Wine/Proton this
// breaks startup: without the security config from the official dispatch, the
// client tries to load its kernel anti-cheat driver, which cannot load under
// Wine, and exits. Set HK4E_PATCH_BLOCK_DISPATCH=0 to let only that request
// through; login and game traffic are still redirected to the private server.
// ---------------------------------------------------------------------------

pub fn block_official_dispatch() -> bool {
    !matches!(
        std::env::var("HK4E_PATCH_BLOCK_DISPATCH").as_deref().map(str::trim),
        Ok("0") | Ok("false") | Ok("no") | Ok("off")
    )
}

// ---------------------------------------------------------------------------
// Optional log file
//
// With HK4E_PATCH_LOG=1 all console output is written to hk4e-patch.log next to
// the game executable instead (useful under Wine/Proton, where the debug
// console window is often not shown). Any other non-empty value is used as
// the log file path.
// ---------------------------------------------------------------------------

/// True when HK4E_PATCH_LOG requests a log file (value other than unset/empty/0).
pub fn log_to_file_enabled() -> bool {
    matches!(std::env::var("HK4E_PATCH_LOG"), Ok(v) if !matches!(v.trim(), "" | "0"))
}

pub fn redirect_log_to_file() {
    use std::os::windows::io::IntoRawHandle;
    use windows::Win32::{Foundation::HANDLE, System::Console};

    let Ok(v) = std::env::var("HK4E_PATCH_LOG") else { return };
    let v = v.trim();
    if v.is_empty() || v == "0" {
        return;
    }
    let path = if v == "1" {
        match std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("hk4e-patch.log"))) {
            Some(p) => p,
            None => return,
        }
    } else {
        std::path::PathBuf::from(v)
    };
    if let Ok(f) = std::fs::File::create(&path) {
        let h = HANDLE(f.into_raw_handle() as isize);
        unsafe {
            let _ = Console::SetStdHandle(Console::STD_OUTPUT_HANDLE, h);
            let _ = Console::SetStdHandle(Console::STD_ERROR_HANDLE, h);
        }
    }
}

/// Append one line to the log file immediately (works before stdout is redirected
/// and survives a hang or crash right after the call). No-op without HK4E_PATCH_LOG.
pub fn mark(msg: &str) {
    use std::io::Write;
    let Ok(v) = std::env::var("HK4E_PATCH_LOG") else { return };
    let v = v.trim();
    if v.is_empty() || v == "0" {
        return;
    }
    let path = if v == "1" {
        match std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("hk4e-patch.trace"))) {
            Some(p) => p,
            None => return,
        }
    } else {
        std::path::PathBuf::from(format!("{v}.trace"))
    };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{msg}");
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn addresses() {
        assert_eq!(parse("10.0.0.5"), Some(("10.0.0.5".into(), 8088, false)));
        assert_eq!(parse("10.0.0.5:9000"), Some(("10.0.0.5".into(), 9000, false)));
        assert_eq!(parse("http://gc.example.org:8088/x"), Some(("gc.example.org".into(), 8088, false)));
        assert_eq!(parse("https://gc.example.org"), Some(("gc.example.org".into(), 443, true)));
        assert_eq!(parse("https://gc.example.org:8443/"), Some(("gc.example.org".into(), 8443, true)));
        assert_eq!(parse("  "), None);
        assert_eq!(parse(":80"), None);
    }
}
