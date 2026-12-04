//! Astrolabe.dll proxy.
//!
//! The patch is loaded in place of the game's Astrolabe.dll, the SDK's telemetry and crash
//! reporting library. The game's SDK calls its exports (Astrolabe_Init, Astrolabe_GetCurrentTime,
//! ...); without them those calls fail with EntryPointNotFoundException, and parts of the SDK that
//! depend on them, such as the announcements board, give up. Every export here forwards to the
//! original DLL, which the launcher keeps next to the patch. The original is loaded on the first
//! call, never from DllMain. If it cannot be found, the calls return 0.

use std::ffi::c_void;
use std::sync::Once;

use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleExW, GetProcAddress, LoadLibraryW,
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};

/// The exports of the 7.x Astrolabe.dll, in slot order.
pub const NAMES: [&str; 47] = [
    "Astrolabe_AddDetectionThread",
    "Astrolabe_BuriedReport",
    "Astrolabe_CrashReport",
    "Astrolabe_CrashReportSetCustomData",
    "Astrolabe_DisableBuried",
    "Astrolabe_EnableAreaSensitive",
    "Astrolabe_EnableHttpProxy",
    "Astrolabe_GameLogReport",
    "Astrolabe_GetCurrentTime",
    "Astrolabe_GetLocalTime",
    "Astrolabe_GetOccurTime",
    "Astrolabe_Init",
    "Astrolabe_InstallCrashReport",
    "Astrolabe_InstallGameLog",
    "Astrolabe_InstallHang",
    "Astrolabe_InstallLogPlugin",
    "Astrolabe_InstallMemMonitor",
    "Astrolabe_InstallReplay",
    "Astrolabe_IsLastLaunchCrashed",
    "Astrolabe_LogPluginClose",
    "Astrolabe_LogPluginDisableCallback",
    "Astrolabe_LogPluginFlush",
    "Astrolabe_LogPluginSetUploadConfig",
    "Astrolabe_LogPluginSetUploadSeperateConfig",
    "Astrolabe_LogPluginUpload",
    "Astrolabe_LogPluginUploadWithAttachment",
    "Astrolabe_LogPluginWrite",
    "Astrolabe_OnHang",
    "Astrolabe_RemoveDetectionThread",
    "Astrolabe_ReplayFightingReport",
    "Astrolabe_ReplayReport",
    "Astrolabe_SendHeartBeat",
    "Astrolabe_SetConfig",
    "Astrolabe_SetCustomData",
    "Astrolabe_SetFtcSwitch",
    "Astrolabe_SetJavaVM",
    "Astrolabe_SetLrsag",
    "Astrolabe_SetNetworkStateFunction",
    "Astrolabe_SetReportEnv",
    "Astrolabe_SetWindowThreadId",
    "Astrolabe_Start",
    "Astrolabe_StartAcc",
    "Astrolabe_StartReport",
    "Astrolabe_StartWithoutReport",
    "Astrolabe_StartWithoutReportAndTime",
    "Astrolabe_TimeDestroy",
    "Astrolabe_UploadFileByChunks",
];

/// File names the original may have next to the patch, tried in order.
const ORIGINAL_NAMES: [&str; 3] = [
    "Astrolabe.dll.gclauncher-original",
    "Astrolabe_original.dll",
    "Astrolabe.dll.bak",
];

#[no_mangle]
static mut ASTROLABE_SLOTS: [usize; 47] = [0; 47];

static RESOLVE: Once = Once::new();

std::arch::global_asm!(
    r#"
    .text
    .globl Astrolabe_AddDetectionThread
    .p2align 4
Astrolabe_AddDetectionThread:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 0]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 0]
2:
    jmp rax
    .globl Astrolabe_BuriedReport
    .p2align 4
Astrolabe_BuriedReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 8]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 8]
2:
    jmp rax
    .globl Astrolabe_CrashReport
    .p2align 4
Astrolabe_CrashReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 16]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 16]
2:
    jmp rax
    .globl Astrolabe_CrashReportSetCustomData
    .p2align 4
Astrolabe_CrashReportSetCustomData:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 24]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 24]
2:
    jmp rax
    .globl Astrolabe_DisableBuried
    .p2align 4
Astrolabe_DisableBuried:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 32]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 32]
2:
    jmp rax
    .globl Astrolabe_EnableAreaSensitive
    .p2align 4
Astrolabe_EnableAreaSensitive:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 40]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 40]
2:
    jmp rax
    .globl Astrolabe_EnableHttpProxy
    .p2align 4
Astrolabe_EnableHttpProxy:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 48]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 48]
2:
    jmp rax
    .globl Astrolabe_GameLogReport
    .p2align 4
Astrolabe_GameLogReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 56]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 56]
2:
    jmp rax
    .globl Astrolabe_GetCurrentTime
    .p2align 4
Astrolabe_GetCurrentTime:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 64]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 64]
2:
    jmp rax
    .globl Astrolabe_GetLocalTime
    .p2align 4
Astrolabe_GetLocalTime:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 72]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 72]
2:
    jmp rax
    .globl Astrolabe_GetOccurTime
    .p2align 4
Astrolabe_GetOccurTime:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 80]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 80]
2:
    jmp rax
    .globl Astrolabe_Init
    .p2align 4
Astrolabe_Init:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 88]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 88]
2:
    jmp rax
    .globl Astrolabe_InstallCrashReport
    .p2align 4
Astrolabe_InstallCrashReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 96]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 96]
2:
    jmp rax
    .globl Astrolabe_InstallGameLog
    .p2align 4
Astrolabe_InstallGameLog:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 104]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 104]
2:
    jmp rax
    .globl Astrolabe_InstallHang
    .p2align 4
Astrolabe_InstallHang:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 112]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 112]
2:
    jmp rax
    .globl Astrolabe_InstallLogPlugin
    .p2align 4
Astrolabe_InstallLogPlugin:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 120]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 120]
2:
    jmp rax
    .globl Astrolabe_InstallMemMonitor
    .p2align 4
Astrolabe_InstallMemMonitor:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 128]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 128]
2:
    jmp rax
    .globl Astrolabe_InstallReplay
    .p2align 4
Astrolabe_InstallReplay:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 136]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 136]
2:
    jmp rax
    .globl Astrolabe_IsLastLaunchCrashed
    .p2align 4
Astrolabe_IsLastLaunchCrashed:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 144]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 144]
2:
    jmp rax
    .globl Astrolabe_LogPluginClose
    .p2align 4
Astrolabe_LogPluginClose:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 152]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 152]
2:
    jmp rax
    .globl Astrolabe_LogPluginDisableCallback
    .p2align 4
Astrolabe_LogPluginDisableCallback:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 160]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 160]
2:
    jmp rax
    .globl Astrolabe_LogPluginFlush
    .p2align 4
Astrolabe_LogPluginFlush:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 168]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 168]
2:
    jmp rax
    .globl Astrolabe_LogPluginSetUploadConfig
    .p2align 4
Astrolabe_LogPluginSetUploadConfig:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 176]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 176]
2:
    jmp rax
    .globl Astrolabe_LogPluginSetUploadSeperateConfig
    .p2align 4
Astrolabe_LogPluginSetUploadSeperateConfig:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 184]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 184]
2:
    jmp rax
    .globl Astrolabe_LogPluginUpload
    .p2align 4
Astrolabe_LogPluginUpload:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 192]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 192]
2:
    jmp rax
    .globl Astrolabe_LogPluginUploadWithAttachment
    .p2align 4
Astrolabe_LogPluginUploadWithAttachment:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 200]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 200]
2:
    jmp rax
    .globl Astrolabe_LogPluginWrite
    .p2align 4
Astrolabe_LogPluginWrite:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 208]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 208]
2:
    jmp rax
    .globl Astrolabe_OnHang
    .p2align 4
Astrolabe_OnHang:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 216]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 216]
2:
    jmp rax
    .globl Astrolabe_RemoveDetectionThread
    .p2align 4
Astrolabe_RemoveDetectionThread:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 224]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 224]
2:
    jmp rax
    .globl Astrolabe_ReplayFightingReport
    .p2align 4
Astrolabe_ReplayFightingReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 232]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 232]
2:
    jmp rax
    .globl Astrolabe_ReplayReport
    .p2align 4
Astrolabe_ReplayReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 240]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 240]
2:
    jmp rax
    .globl Astrolabe_SendHeartBeat
    .p2align 4
Astrolabe_SendHeartBeat:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 248]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 248]
2:
    jmp rax
    .globl Astrolabe_SetConfig
    .p2align 4
Astrolabe_SetConfig:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 256]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 256]
2:
    jmp rax
    .globl Astrolabe_SetCustomData
    .p2align 4
Astrolabe_SetCustomData:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 264]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 264]
2:
    jmp rax
    .globl Astrolabe_SetFtcSwitch
    .p2align 4
Astrolabe_SetFtcSwitch:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 272]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 272]
2:
    jmp rax
    .globl Astrolabe_SetJavaVM
    .p2align 4
Astrolabe_SetJavaVM:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 280]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 280]
2:
    jmp rax
    .globl Astrolabe_SetLrsag
    .p2align 4
Astrolabe_SetLrsag:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 288]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 288]
2:
    jmp rax
    .globl Astrolabe_SetNetworkStateFunction
    .p2align 4
Astrolabe_SetNetworkStateFunction:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 296]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 296]
2:
    jmp rax
    .globl Astrolabe_SetReportEnv
    .p2align 4
Astrolabe_SetReportEnv:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 304]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 304]
2:
    jmp rax
    .globl Astrolabe_SetWindowThreadId
    .p2align 4
Astrolabe_SetWindowThreadId:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 312]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 312]
2:
    jmp rax
    .globl Astrolabe_Start
    .p2align 4
Astrolabe_Start:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 320]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 320]
2:
    jmp rax
    .globl Astrolabe_StartAcc
    .p2align 4
Astrolabe_StartAcc:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 328]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 328]
2:
    jmp rax
    .globl Astrolabe_StartReport
    .p2align 4
Astrolabe_StartReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 336]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 336]
2:
    jmp rax
    .globl Astrolabe_StartWithoutReport
    .p2align 4
Astrolabe_StartWithoutReport:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 344]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 344]
2:
    jmp rax
    .globl Astrolabe_StartWithoutReportAndTime
    .p2align 4
Astrolabe_StartWithoutReportAndTime:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 352]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 352]
2:
    jmp rax
    .globl Astrolabe_TimeDestroy
    .p2align 4
Astrolabe_TimeDestroy:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 360]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 360]
2:
    jmp rax
    .globl Astrolabe_UploadFileByChunks
    .p2align 4
Astrolabe_UploadFileByChunks:
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 368]
    test rax, rax
    jnz 2f
    call astrolabe_resolve_saving_args
    mov rax, qword ptr [rip + ASTROLABE_SLOTS + 368]
2:
    jmp rax

    .p2align 4
astrolabe_resolve_saving_args:
    // Entry: rsp is 16-aligned (the stub was entered with rsp = 8 mod 16, then called us).
    // Four pushes and 0x70 keep it aligned for the call, with 0x20 shadow space below the
    // saved xmm registers.
    push rcx
    push rdx
    push r8
    push r9
    sub rsp, 0x70
    movdqu xmmword ptr [rsp + 0x28], xmm0
    movdqu xmmword ptr [rsp + 0x38], xmm1
    movdqu xmmword ptr [rsp + 0x48], xmm2
    movdqu xmmword ptr [rsp + 0x58], xmm3
    call astrolabe_resolve
    movdqu xmm0, xmmword ptr [rsp + 0x28]
    movdqu xmm1, xmmword ptr [rsp + 0x38]
    movdqu xmm2, xmmword ptr [rsp + 0x48]
    movdqu xmm3, xmmword ptr [rsp + 0x58]
    add rsp, 0x70
    pop r9
    pop r8
    pop rdx
    pop rcx
    ret

    .p2align 4
astrolabe_missing:
    xor eax, eax
    ret

    .section .drectve
    .ascii " -export:Astrolabe_AddDetectionThread -export:Astrolabe_BuriedReport -export:Astrolabe_CrashReport -export:Astrolabe_CrashReportSetCustomData -export:Astrolabe_DisableBuried -export:Astrolabe_EnableAreaSensitive -export:Astrolabe_EnableHttpProxy -export:Astrolabe_GameLogReport -export:Astrolabe_GetCurrentTime -export:Astrolabe_GetLocalTime -export:Astrolabe_GetOccurTime -export:Astrolabe_Init -export:Astrolabe_InstallCrashReport -export:Astrolabe_InstallGameLog -export:Astrolabe_InstallHang -export:Astrolabe_InstallLogPlugin -export:Astrolabe_InstallMemMonitor -export:Astrolabe_InstallReplay -export:Astrolabe_IsLastLaunchCrashed -export:Astrolabe_LogPluginClose -export:Astrolabe_LogPluginDisableCallback -export:Astrolabe_LogPluginFlush -export:Astrolabe_LogPluginSetUploadConfig -export:Astrolabe_LogPluginSetUploadSeperateConfig -export:Astrolabe_LogPluginUpload -export:Astrolabe_LogPluginUploadWithAttachment -export:Astrolabe_LogPluginWrite -export:Astrolabe_OnHang -export:Astrolabe_RemoveDetectionThread -export:Astrolabe_ReplayFightingReport -export:Astrolabe_ReplayReport -export:Astrolabe_SendHeartBeat -export:Astrolabe_SetConfig -export:Astrolabe_SetCustomData -export:Astrolabe_SetFtcSwitch -export:Astrolabe_SetJavaVM -export:Astrolabe_SetLrsag -export:Astrolabe_SetNetworkStateFunction -export:Astrolabe_SetReportEnv -export:Astrolabe_SetWindowThreadId -export:Astrolabe_Start -export:Astrolabe_StartAcc -export:Astrolabe_StartReport -export:Astrolabe_StartWithoutReport -export:Astrolabe_StartWithoutReportAndTime -export:Astrolabe_TimeDestroy -export:Astrolabe_UploadFileByChunks"
    .text
"#
);

extern "C" {
    fn astrolabe_missing();
}

/// Fills every slot: with the original's export, or with a stub that returns 0.
#[no_mangle]
unsafe extern "win64" fn astrolabe_resolve() {
    RESOLVE.call_once(|| {
        let original = load_original();
        let missing = astrolabe_missing as usize;
        for (i, name) in NAMES.iter().enumerate() {
            let proc = original.and_then(|module| {
                let c_name = format!("{name}\0");
                GetProcAddress(module, PCSTR::from_raw(c_name.as_ptr()))
            });
            let addr = proc.map_or(missing, |p| p as usize);
            std::ptr::addr_of_mut!(ASTROLABE_SLOTS[i]).write_volatile(addr);
        }
        match original {
            Some(_) => println!("Astrolabe proxy: forwarding {} exports to the original", NAMES.len()),
            None => println!("Astrolabe proxy: original not found, exports return 0"),
        }
    });
}

unsafe fn load_original() -> Option<HMODULE> {
    let mut own = HMODULE::default();
    GetModuleHandleExW(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        PCWSTR::from_raw(astrolabe_resolve as *const c_void as *const u16),
        &mut own,
    )
    .ok()?;
    let mut buf = [0u16; 1024];
    let len = GetModuleFileNameW(own, &mut buf) as usize;
    let own_path = String::from_utf16_lossy(&buf[..len]);
    let dir = std::path::Path::new(&own_path).parent()?;

    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("HK4E_PATCH_ASTROLABE_ORIGINAL") {
        candidates.push(p.into());
    }
    candidates.extend(ORIGINAL_NAMES.iter().map(|n| dir.join(n)));

    for path in candidates {
        if !path.is_file() {
            continue;
        }
        let wide = crate::util::wide_str(&path.to_string_lossy());
        if let Ok(module) = LoadLibraryW(PCWSTR::from_raw(wide.as_ptr())) {
            println!("Astrolabe proxy: loaded {}", path.display());
            return Some(module);
        }
        println!("Astrolabe proxy: could not load {}", path.display());
    }
    None
}
