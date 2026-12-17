use std::ffi::CString;

use super::{MhyContext, MhyModule, ModuleType};
use crate::marshal;
use anyhow::Result;
use ilhook::x64::Registers;
use crate::util;

const WEB_REQUEST_UTILS_MAKE_INITIAL_URL: &str = "55 56 57 53 48 81 EC 88 00 00 00 48 8D AC 24 80 00 00 00 48 C7 45 F0 FE FF FF FF 48 89 D6 48 89 CF 48 8B 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 48 85 F6 0F 84";
const BROWSER_LOAD_URL: &str = "56 57 55 53 48 83 EC 28 44 89 C5 48 89 D3 48 89 CE 80 3D ?? ?? ?? ?? 00 0F 84 ?? ?? ?? ?? 48 8B 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 48 89 C7 48 89 C1 E8 ?? ?? ?? ?? 48 85 FF 0F 84 ?? ?? ?? ?? 48 89 77 ?? 48 89 5F ?? 40 88 6F ??";

pub struct Http;

impl MhyModule for MhyContext<Http> {
    unsafe fn init(&mut self) -> Result<()> {

        let web_request_utils_make_initial_url = util::pattern_scan_il2cpp(self.assembly_name, WEB_REQUEST_UTILS_MAKE_INITIAL_URL);
        if let Some(addr) = web_request_utils_make_initial_url {
            println!("web_request_utils_make_initial_url: {:x}", addr as usize);
            self.interceptor.attach(
                addr as usize,
                on_make_initial_url,
            )?;
        }
        else
        {
            println!("Failed to find web_request_utils_make_initial_url");
        }

        let browser_load_url = util::pattern_scan_il2cpp(self.assembly_name, BROWSER_LOAD_URL);
        if let Some(addr) = browser_load_url {
            // 7.3.0: the pattern starts at the function itself.
            println!("browser_load_url: {:x}", addr as usize);
            self.interceptor.attach(
                addr as usize,
                on_browser_load_url,
            )?;
        }
        else
        {
            println!("Failed to find browser_load_url");
        }
        
        Ok(())
    }

    unsafe fn de_init(&mut self) -> Result<()> {
        Ok(())
    }

    fn get_module_type(&self) -> super::ModuleType {
        ModuleType::Http
    }
}

unsafe extern "win64" fn on_make_initial_url(reg: *mut Registers, _: usize) {
    let str_length = *((*reg).rcx.wrapping_add(16) as *const u32);
    let str_ptr = (*reg).rcx.wrapping_add(20) as *const u8;

    let slice = std::slice::from_raw_parts(str_ptr, (str_length * 2) as usize);
    let url = String::from_utf16le(slice).unwrap();

    let Some(new_url) = redirected_url(&url) else {
        return;
    };

    if !url.contains("/query_cur_region") {
        println!("Redirect: {url} -> {new_url}");
        (*reg).rcx =
            marshal::ptr_to_string_ansi(CString::new(new_url.as_str()).unwrap().as_c_str()) as u64;
    }
}

unsafe extern "win64" fn on_browser_load_url(reg: *mut Registers, _: usize) {
    let str_length = *((*reg).rdx.wrapping_add(16) as *const u32);
    let str_ptr = (*reg).rdx.wrapping_add(20) as *const u8;

    let slice = std::slice::from_raw_parts(str_ptr, (str_length * 2) as usize);
    let url = String::from_utf16le(slice).unwrap();

    let Some(new_url) = redirected_url(&url) else {
        println!("Browser::LoadURL: {url} (kept)");
        return;
    };

    println!("Browser::LoadURL: {url} -> {new_url}");

    (*reg).rdx =
        marshal::ptr_to_string_ansi(CString::new(new_url.as_str()).unwrap().as_c_str()) as u64;
}

/// The URL on the private server for an official one, or None to leave the URL alone.
///
/// Only http(s) URLs on the official domains move. Everything else stays: file:// URLs point
/// at the SDK's local web packages (webres/*/index.bytes), which the in-game web pages such as
/// the announcements board are built from, and turning them into server URLs breaks those pages.
fn redirected_url(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("");
    if !super::winhttp::should_redirect(host) {
        return None;
    }

    let mut new_url = crate::config::base_url();
    new_url.push_str(&rest[authority.len()..]);
    Some(new_url)
}

#[cfg(test)]
mod tests {
    use super::redirected_url;

    #[test]
    fn official_urls_move_to_the_server() {
        let base = crate::config::base_url();
        assert_eq!(
            redirected_url("https://dispatchosglobal.yuanshen.com/query_region_list?x=1"),
            Some(format!("{base}/query_region_list?x=1"))
        );
        assert_eq!(
            redirected_url("https://webstatic-sea.hoyoverse.com/hk4e/announcement/index.html#/"),
            Some(format!("{base}/hk4e/announcement/index.html#/"))
        );
        assert_eq!(redirected_url("http://hoyoverse.com"), Some(base));
    }

    #[test]
    fn local_and_foreign_urls_stay() {
        assert_eq!(
            redirected_url("file://C:/users/x/AppData/LocalLow/miHoYo/Genshin Impact/webres/Default/index.bytes"),
            None
        );
        assert_eq!(redirected_url("https://example.org/a"), None);
        assert_eq!(redirected_url("https://evilhoyoverse.com/a"), None);
    }
}
