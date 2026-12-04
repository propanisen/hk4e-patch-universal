use std::{sync::RwLock};

use lazy_static::lazy_static;
use windows::Win32::System::Console;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::Win32::{Foundation::HINSTANCE, System::LibraryLoader::GetModuleFileNameA};
use std::ffi::CStr;
use std::path::Path;

mod astrolabe_proxy;
mod config;
mod interceptor;
mod marshal;
mod modules;
mod util;

use crate::modules::{MhyContext, ModuleManager,
                     CcpBlocker, Http, Misc, Security, WinHttp};

unsafe fn thread_func() {
    config::mark("thread_func: start");
    let mut module_manager = MODULE_MANAGER.write().unwrap();

    // Block query_security_file ASAP (can be disabled for Wine/Proton, see config.rs)
    if config::block_official_dispatch() {
        config::mark("CcpBlocker: enabling");
        module_manager.enable(MhyContext::<CcpBlocker>::new(""));
    }

    // VMProtect hooks NtProtectVirtualMemory to block protection changes; this undoes it.
    // Under Wine the address-recovery trick depends on the exact ntdll layout and crashes,
    // and VMProtect's guard is typically absent there anyway. Skip it on Wine unless forced
    // with HK4E_PATCH_MEMPROTECT=1.
    let force = matches!(std::env::var("HK4E_PATCH_MEMPROTECT").as_deref().map(str::trim), Ok("1"));
    if force || !util::is_wine() {
        config::mark("disable_memprotect_guard: start");
        util::disable_memprotect_guard();
        config::mark("disable_memprotect_guard: done");
    } else {
        config::mark("disable_memprotect_guard: skipped (wine)");
    }
    // With file logging, skip the console window entirely (it would stay empty).
    // Otherwise open one for the debug output; it may be unavailable under Proton,
    // so never abort here.
    if config::log_to_file_enabled() {
        config::redirect_log_to_file();
    } else {
        let _ = Console::AllocConsole();
    }
    config::mark("console/log ready");

    println!("Genshin Impact encryption patch\nMade by xeondev, modified by Kitsxki_\n(Modded for all version >= 6.5)");

    let mut buffer = [0u8; 260];
    GetModuleFileNameA(None, &mut buffer);
    let exe_path = CStr::from_ptr(buffer.as_ptr() as *const i8).to_str().unwrap();
    let exe_name = Path::new(exe_path).file_name().unwrap().to_str().unwrap();
    println!("Current executable name: {}", exe_name);

    if exe_name != "GenshinImpact.exe" && exe_name != "YuanShen.exe" {
        println!("Executable is not Genshin. Skipping initialization.");
        return;
    }

    println!("Server: {} (source: {})", config::base_url(), config::TARGET.source);
    println!("Keys: server={} sdk={}", config::SERVER_KEY.1, config::SDK_KEY.1);
    println!("Official dispatch blocked: {}", config::block_official_dispatch());
    println!("Initializing modules...");

    module_manager.enable(MhyContext::<Security>::new(&exe_name));
    marshal::find();
    module_manager.enable(MhyContext::<Http>::new(&exe_name));
    module_manager.enable(MhyContext::<Misc>::new(&exe_name));
    module_manager.enable(MhyContext::<WinHttp>::new(&exe_name));

    println!("Successfully initialized!");
}

lazy_static! {
    static ref MODULE_MANAGER: RwLock<ModuleManager> = RwLock::new(ModuleManager::default());
}

#[no_mangle]
#[allow(non_snake_case)]
unsafe extern "system" fn DllMain(_: HINSTANCE, call_reason: u32, _: *mut ()) -> bool {
    if call_reason == DLL_PROCESS_ATTACH {
        #[cfg(debug_assertions)]
        {
            thread_func();
        }
        #[cfg(not(debug_assertions))]
        {
            std::thread::spawn(|| thread_func());
        }
    }

    true
}
