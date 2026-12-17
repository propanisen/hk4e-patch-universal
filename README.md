# hk4e-patch-universal

A version-agnostic client patch for the anime game with the emergency food, built for use with private game servers.

The original [hk4e-patch](https://git.xeondev.com/reversedrooms/hk4e-patch) hard-coded memory offsets for one specific game version per release. This fork instead locates all of its patch points at runtime by scanning byte patterns, so a build can survive small game updates; bigger ones, such as 7.3.0, still need new patterns. The current target is the anime game 7.3.0; older versions (this fork descends from a 6.5-era codebase) may work but are untested.

## Game versions

| Release | Game version |
| --- | --- |
| v0.3.0 and older | 7.2.0 |
| v0.4.0 and newer | 7.3.0 |

The game moved code around in 7.3.0, so the patterns of v0.3.0 no longer match there. **v0.3.0 is
for 7.2.0 only**; for 7.3.0 use v0.4.0 or newer. Like the
[Grasscutter server](https://github.com/propanisen/Grasscutter), the patch follows 7.3.0 for now
and only every second or third game version after it.

## How it works

The project builds to a single Rust cdylib, `ext.dll`, that runs inside the game process, loaded in place of the game's own `Astrolabe.dll` (see Build for deployment).

On `DLL_PROCESS_ATTACH` the patch verifies it is running inside `GenshinImpact.exe` / `YuanShen.exe`, allocates a debug console for logging, then brings up the modules described below.

Two pieces of plumbing make the rest possible:

- **Byte-pattern scanning** — patch points are found by scanning the `.text` PE section (native code) or the `il2cpp` section (compiled Unity C# code) for byte signatures with wildcards. Signatures are chosen around stable instruction sequences, which is what makes the patch survive game updates without per-version offsets.
- **`Marshal.PtrToStringAnsi` bridge** — the game is an IL2CPP (managed C#) application. To hand it new strings from Rust — replacement URLs, replacement keys — the patch pattern-scans and calls IL2CPP's own `Marshal.PtrToStringAnsi`, so the strings are allocated on the managed heap and owned by the game.

Before any module runs, the patch restores the original `NtProtectVirtualMemory` pointer that VMProtect has hooked to prevent changing the page protection of executable segments (the original address is recovered from address bits leaked by a neighbouring ntdll routine; a Wine variant is handled too). Without this, its own inline hooks could not be applied. Hooks are installed with [ilhook](https://crates.io/crates/ilhook): `JmpBack` hooks to observe and adjust, `Retn` hooks to fully replace a function.

### Modules

**Security** — makes the client trust a private server's cryptography:

- hooks `MhyRsaPerformCryptoAction` and swaps the server RSA public key in memory for the bundled `server_public_key.bin` whenever the game processes its 268-byte RSA key blob;
- hooks the return of the key signature check and forces it to succeed;
- hooks `SdkUtilRsaEncrypt` (IL2CPP) and swaps the RSA key parameter for the bundled `sdk_public_key.xml`, so the miHoYo SDK login flow encrypts to the private server's key as well.

**Http** — redirects the game's web traffic:

- hooks `WebRequestUtils.MakeInitialUrl` (IL2CPP) and rewrites every URL to the configured server (default `http://127.0.0.1:8088`), keeping the request path. `/query_cur_region` is deliberately left untouched (its address is supplied by the dispatch response);
- hooks `Browser::LoadURL` (IL2CPP) with the same rewrite for the in-game WebView.

**WinHttp** — catches what Http can't. The game's main traffic runs over raw sockets, but the native login SDK (`HYPass` / ma-passport) issues its requests through WinHTTP directly:

- hooks `WinHttpConnect` and retargets any connection to a `hoyoverse.com` / `mihoyo.com` / `yuanshen.com` / `hoyolab.com` host (or subdomain) to `127.0.0.1:8088`, tracking the redirected connection handles;
- hooks `WinHttpOpenRequest` and strips `WINHTTP_FLAG_SECURE` from requests on those handles, so they are sent as plain HTTP to the local proxy (which does not terminate TLS);
- hooks `WinHttpCloseHandle` to garbage-collect the tracked handles.

**CcpBlocker** — hooks `ws2_32!getaddrinfo` and resolves the official global dispatch endpoints (`dispatchosglobal.yuanshen.com`, `dispatchcnglobal.yuanshen.com`) to `0.0.0.0`, so the client cannot fall back to official dispatch. This module is enabled first, before every other one.

**Misc** — hooks Unity's `SetCustomPropertyFloat` and no-ops it (used by the game's dither transition effect).

## Configuration

The redirect target (`127.0.0.1:8088`) and the redirected domains are hard-coded constants in `src/modules/http.rs` and `src/modules/winhttp.rs`. The replacement RSA public keys live in `sdk_public_key.xml` and `server_public_key.bin` and must match the keys your server actually uses.

## Fork changes (propanisen/hk4e-patch-universal)

This fork makes the patch usable as a prebuilt binary, so nobody has to rebuild it
just to point it at a different server.

### Server address at runtime

The redirect target is no longer hard-coded. Lookup order (first match wins):

1. environment variable `HK4E_PATCH_SERVER`
2. file `hk4e-patch-server.txt` next to `GenshinImpact.exe` (first non-empty line not starting with `#`)
3. default `127.0.0.1:8088`

Accepted formats: `host`, `host:port`, `http://host:port`, `https://host[:port]`. Without a port,
plain addresses use 8088 and `https://` uses 443. With `https://` the redirected requests stay
encrypted, so the server needs a certificate the game trusts (for example from Let's Encrypt
behind a reverse proxy).

### Optional key override

If these files exist next to the game executable, they replace the embedded keys:

| File | Content |
| --- | --- |
| `hk4e-patch-server_public_key.bin` | raw 268-byte RSA key blob |
| `hk4e-patch-sdk_public_key.xml` | SDK RSA public key (`<RSAKeyValue>` XML) |

Invalid files are ignored and the embedded keys are used. The debug console prints which
server and which keys are active.

### Verifiable, reproducible builds

Release binaries are built only by GitHub Actions from the tagged source
(`.github/workflows/build.yml`), never on a personal machine.

- Every release ships `SHA256SUMS`.
- Every build has a signed build provenance attestation. Verify a downloaded DLL with:

  ```sh
  gh attestation verify ext.dll -R propanisen/hk4e-patch-universal
  ```

- The build is reproducible. With the pinned toolchain (`rust-toolchain.toml`), the committed
  `Cargo.lock`, Debian 13 `mingw-w64` and the toolchain installed under `/opt/rust`
  (GNU ld orders the import table by input file path), `./build.sh` produces a
  byte-identical `ext.dll`.
  Compare your `dist/SHA256SUMS` with the release:

  ```sh
  podman run --rm -v "$PWD:/src:Z" -w /src \
    -e RUSTUP_HOME=/opt/rust/rustup -e CARGO_HOME=/opt/rust/cargo debian:13 bash -c \
    'apt-get update -qq && apt-get install -y -qq mingw-w64 curl git >/dev/null &&
     curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal --default-toolchain none &&
     git config --global --add safe.directory /src && PATH=/opt/rust/cargo/bin:$PATH ./build.sh'
  ```

## Build

```
./build.sh
```

produces `dist/ext.dll` and `dist/SHA256SUMS` (Windows target `x86_64-pc-windows-gnu`, cross-compiled with mingw-w64). To deploy it, copy the file next to `GenshinImpact.exe` and rename it to `Astrolabe.dll`, replacing the original (keep a backup) — the game then loads the patch at startup.

The patch forwards every function of the original `Astrolabe.dll` (47 `Astrolabe_*` exports) to the original file, so the game's telemetry calls keep working. Keep the original next to the patch under one of these names: `Astrolabe.dll.gclauncher-original` (what GCLauncher does), `Astrolabe_original.dll` or `Astrolabe.dll.bak`; or point `HK4E_PATCH_ASTROLABE_ORIGINAL` at it. Without it those calls return 0.

## Credits

This project is a continuation of several generations of the same patch:

- [xeondev / reversedrooms](https://git.xeondev.com/reversedrooms/hk4e-patch) — original hk4e-patch (version-specific)
- [oureveryday](https://github.com/oureveryday) — original "universal" rewrite (repo no longer available)
- [slxyyds](https://github.com/slxyyds/hk4e-patch-universal) — update for 6.5+, base of this fork
- [KitsukiDev](https://github.com/KitsukiDev) — WinHttp module, current maintenance

## License

GPL-3.0 — see [LICENSE](LICENSE). Derived from hk4e-patch, © 2024 reversedrooms.

Unofficial fan project, not affiliated with HoYoverse. Never use the login of your official account
on a private server.
