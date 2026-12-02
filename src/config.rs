//! Server target configuration.
//!
//! Lookup order (first match wins):
//! 1. environment variable `HK4E_PATCH_SERVER`
//! 2. file `hk4e-patch-server.txt` next to the game executable
//!    (first line that is not empty and does not start with `#`)
//! 3. default `127.0.0.1:8088`
//!
//! Accepted formats: `host`, `host:port`, `http://host:port` (trailing path is ignored).

use lazy_static::lazy_static;

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 8088;
const ENV_VAR: &str = "HK4E_PATCH_SERVER";
const FILE_NAME: &str = "hk4e-patch-server.txt";

pub struct Target {
    pub host: String,
    pub port: u16,
    pub source: &'static str,
}

lazy_static! {
    pub static ref TARGET: Target = load();
}

fn parse(raw: &str) -> Option<(String, u16)> {
    let s = raw.trim();
    let s = s.strip_prefix("http://").unwrap_or(s);
    let s = s.split('/').next()?.trim();
    if s.is_empty() {
        return None;
    }
    match s.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() => Some((h.to_string(), p.parse().ok()?)),
        Some(_) => None,
        None => Some((s.to_string(), DEFAULT_PORT)),
    }
}

fn from_file() -> Option<(String, u16)> {
    let exe = std::env::current_exe().ok()?;
    let text = std::fs::read_to_string(exe.parent()?.join(FILE_NAME)).ok()?;
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .and_then(parse)
}

fn load() -> Target {
    if let Some((host, port)) = std::env::var(ENV_VAR).ok().as_deref().and_then(parse) {
        return Target { host, port, source: "env HK4E_PATCH_SERVER" };
    }
    if let Some((host, port)) = from_file() {
        return Target { host, port, source: FILE_NAME };
    }
    Target { host: DEFAULT_HOST.to_string(), port: DEFAULT_PORT, source: "default" }
}

/// `http://host:port` without trailing slash.
pub fn base_url() -> String {
    format!("http://{}:{}", TARGET.host, TARGET.port)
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
