# Discord Phoenix 2.0.101321: Architecture (Phase 4, synthesis)

As of 2026-12-11. This file summarizes `installation.md`, `dependency-tree.md`, `module-map.md`, `imports.md`, `runtime.md` and `reconstructed/*.pseudo.rs`. Markers: **(V)** marks an assumption, **(K)** marks a corrected or flagged contradiction between the source files (see section 8). Values of tokens, IDs, secrets and DSN keys are not reproduced.

## 1. Install layout and startup chain

```
RPM discord-1.0.174 (unsigned)
  /usr/bin/discord ─► /usr/share/discord/discord   Rust launcher (≙ app-*/updater_launcher)
  /usr/share/discord/updater_bootstrap             Rust, winit/tiny-skia GUI, first-time install
  /usr/share/discord/launcher.conf                 channel=stable, executable=Discord, version=0.1.3

Launcher
  1. Config root: $DISCORD_USER_DATA_DIR → $XDG_CONFIG_HOME/discord → ~/.config/discord
  2. Distribution: --distribution=<app|phoenix> (precedence (V)) otherwise launcher_settings.toml
  3. Host choice: install-state/<dist>.toml (next=<ver>) vs. legacy symlink ~/.config/discord/Discord
  4. no host → updater_bootstrap (bootstrap-install)
  5. sets DISCORD_LAUNCHER_PATH, DISCORD_LAUNCHER_INVOKED_AT_MS, exec host
        │
        ├─ dist=app     → app-1.0.174/Discord        Electron, web app from discord.com, Node modules discord_*-1
        └─ dist=phoenix → phoenix-2.0.101321/Discord  shell wrapper → bin/discord-phoenix (native, Rust)
```

| Layer | Electron (`app-1.0.174`) | Phoenix (`phoenix-2.0.101321`) |
|---|---|---|
| UI | Chromium renderer + JS bundle | GPUI fork + wgpu, no web page |
| Updater | `updater.node` (Rust `updater_client`) | integrated into the binary (`install=integrated updater=engine`) |
| Voice/Media | `discord_voice` module | `libdiscord_media_core.so` (in-process) |
| Data | Chromium profile in the config root | `~/.config/discord/phoenix/` (integrated); standalone: `$XDG_DATA_HOME/discord-phoenix` |
| Local RPC | 127.0.0.1:6463–6472, `discord-ipc-N` | identical |

Both hosts are installed per user. Updater state lives in `installer.db` (one table `key_values`, manifests per `host/<app|phoenix>/stable/linux/x64`). The Electron client had already installed Phoenix alongside, prefs flag `desktop.client_switch.install_rollout`. Phoenix imports settings and token once via `electron_sync` from the Electron LevelDB. **(V)** The switch happens via a rollout from the Electron client, which rewrites `launcher_settings.toml`.

**Update path:** Manifests come from `updates.discord.com` (overridable via `new_update_endpoint`), packages from `stable.dl2.discordapp.net/distro/<host>/<channel>/linux/x64/<ver>/full.distro`, deltas via `/from/<alt>`. Formats: Brotli (mt), bsdiff, ManifestPatch. Integrity: SHA-256 per package and per file. Signatures: see section 8, item 1 **(K)**.

## 2. Tech stack

| Area | Components |
|---|---|
| Build | Bazel + rules_rust/crate_universe, monorepo `misc/incubator/libdiscord/` (5631 .rs). rustc 1.102.0-nightly, clang 20.1.2, LLD 23.1.6. At least 332 third-party crates |
| UI | checked-in fork of Zed GPUI (`desktop/vendor/gpui-pre{,-linux,-wgpu,-scheduler,-http-client}`, `gpui-base`), new API (`Entity<T>`, `App`, `Context<T>`). Design system `mana-*`, components `leyline`, layout taffy 0.15, text cosmic-text fork + swash/skrifa, FreeType static |
| Graphics | wgpu/wgpu-hal/naga 30.0.1, Vulkan (ash 0.38) first, GLES/EGL as fallback. No blade. Rive C++ runtime static, Lottie (`crates/lottie`), resvg/tiny-skia |
| Platform | Wayland (wayland-client 0.31 + own protocol patches) / X11 (x11rb) / headless. D-Bus purely in Rust (zbus 5, ashpd, oo7, ksni, notify-rust, atspi) |
| Async | tokio 1.54 **and** smol/async-io in parallel, rayon |
| Network | reqwest 0.12+0.13 / hyper 1.12 / h2, tokio-tungstenite 0.30, quinn 0.11 + `web-transport-proto`, rustls 0.23.46 (aws-lc-rs + ring) |
| Data | rusqlite (bundled SQLite), rusty-leveldb (Electron import), serde_json, ciborium, own protobufs (`crates/proto`) |
| Media | `libdiscord_media_core.so`: WebRTC, Opus, OpenH264 (loaded from Cisco at runtime), dav1d, libvpx, AV1, Krisp, PulseAudio (NEEDED), PipeWire/portal ScreenCast, VA-API/NVDEC/NVENC (dlopen), BoringSSL |
| Web | CEF (`modules/discord_cef-0/libcef.so`, 107 `cef_*` C API functions via dlopen), loaded only on demand |
| Crash/Telemetry | Sentry 0.49, crash-handler/minidump-writer, `errmon`/`errmon_redact` |

Linkage of the main binary: only 7 NEEDED libs (xkbcommon{,-x11}, libm, libstdc++, libgcc_s, libc, ld-linux). Everything else via dlopen: Vulkan, EGL/GBM, xcb, wayland, VA-API, CUDA, PipeWire, fontconfig, libcef, media_core.

## 3. Shared core boundary desktop/mobile

```
discord-desktop (main.rs, boot, app, session, workspace)            ┐
 ├─ desktop/discord-desktop-<feature>[-view]  (92 crates)            │ desktop only
 ├─ desktop/{mana-*, leyline, nexus-gpui, discord-gpui-support}      │ (GPUI-bound)
 ├─ desktop/vendor/gpui-pre*                                         ┘
 └─ crates/*  (141 crates, platform-neutral)                          ┐
      client, api, http, gateway, net, ws, tls, proto, state-core,    │ libdiscord
      disk, auth, voice, media, intl, markup, ops-*, *-model          │ shared core
    media_engine/{foundation,engine,components,sys}                   │
    discord_common/*, discord_updater/*                               ┘ also in Electron/bootstrap
```

- **Fact:** The core contains no UI code. `crates/views`, `view-rules` and `ui-state-contract` provide view models and selectors, `ops-*` contains the feature logic. The desktop crates render this data with GPUI.
- **Hints at other frontends:** Mobile files are compiled into the desktop binary (`*_mobile.rs`, `ios_attribution.rs`, `push/mobile_text.rs`). In addition there are `crates/rn-strings` and `rn_*` keys (React Native resources), `ws/src/native.rs` (implies a WASM variant) and Windows files (`data_root/windows_split.rs`, `tz/windows.rs`). The crash host list names `libapp.so`/`anr` (Android), `liblibdiscord_wasm_host.so`, `discord-tui`, `discord-desktop.exe`, `LibdiscordHost`, `PhoenixHost`.
- **(V)** libdiscord is a shared Rust client core for desktop (GPUI), mobile (as a native lib under RN), WASM/web and a TUI client. The boundary runs between `crates/*` and `desktop/*`. Telemetry ingest literal: `desktop-linux/-macos/-windows`.

## 4. Networking

| Channel | Implementation | Finding |
|---|---|---|
| REST | `crates/http` (130 files, routes/lane/response_cache), reqwest/hyper, `https://discord.com/api/v9` | Default headers: User-Agent, `X-Super-Properties`, `X-Discord-Locale/-Timezone`, `X-Debug-Options`, `X-Routing-Key`, `X-Discord-TC`. Where `Authorization` is set was not found **(V: `http::header::AUTHORIZATION` constant)** |
| Gateway | `crates/gateway` (transport, session, compression, send_budget), tokio-tungstenite + rustls | URL `{base}/?encoding={json\|etf}&v={u8}[&compress=zstd-stream\|zlib-stream]` (0x16293be0, exact). Base: `resume_gateway_url` → cached URL → `wss://gateway.discord.gg`. Warm socket preconnect, send budget, backpressure, resume/re-identify. If zstd fails, a reconnect with zlib-stream follows. Defaults from the session constructor: `encoding=json`, `v=9`, `compress=zstd-stream` (static, see §7.1; not seen on the wire) |
| Remote auth | `wss://remote-auth-gateway.discord.gg/?v=2` | QR login. Additionally browser handoff `discord.com/handoff?rpc=…&key=…` → web page connects back to 127.0.0.1:6463 |
| Voice/RTC | `crates/voice`, `ops-voice`, media_core (WebRTC + BoringSSL DTLS/SRTP) | Region latency tests via `latency.discord.media/rtc`, `router.discordapp.net`. Build feature `dave-required` (E2EE protocol DAVE). **(V)** quinn/WebTransport for `ops-voice/webtransport_datagrams` |
| CDN/Media | `crates/media`, own HTTP cache (`LDHTTP1`) | cdn.discordapp.com, media.discordapp.net, images-ext-1 |
| Local | RPC WS 127.0.0.1:6463–6472, Unix `discord-ipc-0`, single-instance TCP (`app.port`: port + 128-bit secret, **(V)** auth of the hand-off) | compatible with Electron |

**Token:** Stored in the Secret Service (oo7/zbus), log name `com.discord.libdiscord.storage.discord`, secrets `token`, `rpc_tokens`, `external_reports`. Fallback chain per code: sealed file (HKDF, user-bound) → memory only. A plaintext `secrets.json` exists only in the dev build **(K, see 8.4)**. In the gateway frame the token is in plaintext under `d.token` (protected by TLS). Only the internal frame capture (0x16294020) replaces it with `"<token>"`. READY and `StoredSession` carry `session_id`, `resume_gateway_url`, `auth_token`, `user`, `qos_token`.

**TLS/Pinning:** Three separate stacks: app network rustls 0.23 (aws-lc-rs/ring) with `rustls-platform-verifier` 0.7, media BoringSSL in media_core, CEF its own BoringSSL. There are no `webpki-roots`, no SPKI/pin-sha256 strings and no custom `ServerCertVerifier`. The trust base is the system CA store (`/etc/pki/...`, `SSL_CERT_FILE`/`SSL_CERT_DIR`). **No pinning detectable**, checked statically only, without a MITM test.

## 5. Render pipeline

```
Wayland wl_surface.frame / X11 clock (discord_idle_frames, discord_refresh_park)
  └► on_request_frame 0x1408e570 (gpui-pre window.rs)
       ├ App borrow check → defer
       ├ Power state → FramePacer (frame_pacing.rs: 2 ms slack, drift-free grid, FPS estimate)
       ├ next-frame callbacks
       └ dirty/force → window.draw (layout taffy → paint → scene, discord_scene_sort/rect_cull/bounds_tree)
                       window.present → PlatformWindow::draw → WgpuRenderer::draw 0x13550080
                         get_current_texture → (Outdated/Lost: reconfigure)
                         draw_with_damage 0x13553b00 (damage_fill/verify/kept/copy, hdr_compose)
                         Passes 0x13556e20: gpu_prepass_encoder → main_encoder/main_pass, batches by primitive
                         guarded queue.submit → SurfaceTexture::present
  Watchdog frame_watch.rs: input without a following frame → restart frame source
  Device lost: rebuild WgpuContext ("GPU recovery complete")
```

- **Backend:** wgpu 30, Vulkan first (`discord_vulkan_first.rs`), GLES fallback (3 GLSL `#version` strings). Metal and blade are missing in the Linux build.
- **Shaders:** WGSL via naga (55 vertex, 69 fragment, 8 compute). Among them the Zed set (`vs/fs_quad`, `_shadow`, `_underline`, `_mono_sprite`, `_poly_sprite`, `_subpixel_sprite`, `_path_tile`, `_surface`) and Discord additions (`*_layered`, `fs_opaque_quad`, `fs_discord_surface(_color)`, `fs_discord_hdr_tile`, `fs_discord_gain_map_tile`, `fs_gaussian`, `fs_halve`, `fs_compose`, `fs_effect`, `fs_texture_sprite`, `fs_clear`). Plus 95 SPIR-V blobs, **(V)** for Rive Vulkan (`rive::gpu::DrawPipelineVulkan`).
- **Discord extensions:** HDR (tonemap, gain map, ExtendedSrgb), zero-copy NV12/DMA-BUF video, Vulkan video decode, opaque timeline sync, damage tracking, render effects (blur), COLR fonts. Video and **(V)** CEF layers end up as a `Surfaces` batch in the scene (`discord-desktop-cef/{paint,video_stream,gpu_linux}`).

## 6. Process model

| Process | Status (live and sandbox) | Role |
|---|---|---|
| `discord-phoenix` | always, approx. 84 threads (tokio + smol, `session-events`, `discord:disk`, `updater-*`, `pw-*`, `zbus`, watchdogs) | UI, core, network, updater, media engine in-process |
| Crash handler | always, self-exec (argv0 „Discord Phoenix Crash Handler“), Unix socket `/tmp/ld-crash-<uid>/` | minidumps, Sentry |
| `discord-openh264-helper` | when video is needed, „sandboxed helper“ | isolated OpenH264 codec (Cisco binary from ciscobinary.openh264.org) |
| `video-codec-probe` | on HW probe | encoder/decoder probe → `hw-caps-v1.json` |
| `discord_media` | **not observed**. Live log: „PhoenixMediaEngine (rust, linked), the only engine … started in process“ | **(V)** out-of-process mode (`media_engine/engine/oop-media`: supervisor/wire/link, `components/ipc`) is behind an experiment/gate (`ops-voice/oop_media`) |
| `discord-phoenix-cef-helper` | **not observed**, `libcef.so` not mapped | **(V)** Chromium subprocesses only for Activities, embedded web and checkout. Backend selectable via `DISCORD_DESKTOP_WEBVIEW_BACKEND`. `cef_check` checks nss3/nspr4/cups |
| `--phoenix-linux-relaunch` / `--phoenix-linux-exediff-prefetch` | special path in `rust_main` | relaunch after update |

The media boundary is a C ABI: `libdiscord_media_core.so` exports only `dme_get_interface` (vtable). Audio output runs via PulseAudio in media_core. PipeWire in the main process serves **(V)** camera and control (threads `pw-ctl`, `pw-camera`).

## 7. Open questions

1. **(resolved statically)** Gateway defaults: the session constructor `0x14d67c00` (called via `0x15303b60` from `0x15300f10`, which also references the `identify` string) writes `mov dword [rbx+0x1b2], 0x09020000`, i.e. `encoding` (`+0x1b2`) = 0 → **`json`**, `compress` (`+0x1b4`) = 2 → **`zstd-stream`**, `v` (`+0x1b5`) = **9**. The same struct gets the reconnect-jitter callback `0x16293b70` (random `f64`, right before `build_gateway_url` `0x16293be0`) at `+0x188`. Default URL therefore: `wss://gateway.discord.gg/?encoding=json&v=9&compress=zstd-stream` (zlib-stream on zstd failure, see §4). Not confirmed on the wire (no TLS keylog/proxy capture).
2. **(narrowed)** `token_life.rs` lives at `crates/client/src/client/token_life.rs` (`libdiscord::client::token_life`) and governs the session token's lifecycle (refresh/expiry). **(narrowed further)** The REST default-header builder is `0x16d9e2a0`: User-Agent, `X-Super-Properties`, `Accept-Language`, `X-Discord-Locale`, `X-Discord-Timezone`, `X-Debug-Options`, `X-Routing-Key`, `X-Discord-TC` — **no** `Authorization`, so the token header is added per request elsewhere. The `SuperProperties` serializer (also the IDENTIFY `properties` object) is `0x16d95bba` (`os`, `browser`, `release_channel`, `client_version`, `client_build_number`, `native_build_number`, `os_version`, `os_arch`, `app_arch`, `system_locale`, `window_manager`, `distro`, `display_server`, `runtime_environment`, `has_client_mods`, `client_launch_id`, `client_heartbeat_session_id`, `client_app_state`, …). `0x16dbb6dc` holds a static list of 11 **sensitive header names** (`authorization`, `cf-access-token`, `cookie`, `x-captcha-key`, `x-captcha-rqtoken`, `x-captcha-session-id`, `x-discord-mfa-authorization`, `x-discord-trace-grant`, `x-fingerprint`, `x-installation-id`, `x-super-properties`, table at `0x187fd140`), consistent with redaction/marking-sensitive before logging. The exact site that inserts `Authorization: <token>` and builds the IDENTIFY frame is still open.
3. **(resolved for the default path)** A string next to the updater's own strings states plainly: *"updater: Linux builds carry no OS code signature; this update is trusted on HTTPS and SHA-256 alone."* The `discord-desktop-updater/src/signature.rs` module and the error *"no trusted key's signature verifies"* sit next to `USE_PINNED_PHOENIX_UPDATE_MANIFEST` / `pinned_update.json` strings, so the trusted-key check applies only to the opt-in **pinned update manifest** feature (enterprise/testers), not the default Linux update flow. Phoenix's runtime-module loader (`dl.discordapp.net/modules/ndi/{target}/manifest.signed.json`, `discord_runtime_module_v1`) is a separate, likewise still-open mechanism. **(narrowed)** The pinned-manifest verify loop (`discord_desktop_updater::signature`, `0x119f8590`) iterates a trusted-key slice and calls into an `EVP_DigestVerifyInit`/`EVP_DigestVerify`-shaped sequence; strings (`aws-lc-rs-1.18.2/src/ed25519.rs`, aws-lc's `p_ed25519*.c`) and the linked `aws-lc-rs-1.18.2` crate point to **Ed25519 via aws-lc-rs** (**ASSUMPTION**: inferred from the call shape and the 32-byte key argument, not a resolved symbol — the binary has no `.symtab`). The embedded trusted public key's location in `.rodata`/`.data.rel.ro` was not found in this pass; needs a follow-up trace up the caller chain or a `search_bytes` sweep. **(narrowed further)** Caller chain: `0x1106a34e` (5.4 KB async state machine) → `0x119f8fc0` → `0x119f8590`. The keys arrive as a `Vec<[u8; 32]>` (`ptr` at `+0x8`, `len` at `+0x10`, stride 32) read from the updater state field `[state+0x40]` (second argument from `[state+0x68]`); there is no static key reference at the call sites, so the key list is built at runtime when that state is constructed. No 43/44-char Base64 Ed25519 key string was found in the string dump; the 64-hex-char strings there look like asset hashes. Next step: find the writer of `state+0x40`.
4. **(narrowed)** IPC format of `oop-media/wire`: a Unix `socketpair` byte stream (`ipc-transport/src/pipe/{unix.rs,framing.rs,byte_pipe.rs}`) with length-checked framing and a size-validated "sealed fd" sub-message (**ASSUMPTION**: a sealed memfd for shared memory, not confirmed by disasm); the handshake requires a first `Ready` message plus an epoch/build check, and the payload codec is assumed CBOR (ciborium error strings sit adjacent; no protobuf hits near the relevant files). Telemetry keys (`media_process_ipc_rtt_*`, `_ipc_bytes_in/out`, `_restarts`) confirm a real OOP link exists in the binary, but it was not observed live (voice ran in-process) and the spawn/connect call site was not xref'd (zero rip-lea hits for the relevant strings; would need a full `aaa` pass). Start conditions for CEF and for `discord_media` as a separate process are still open. **(narrowed further)** Split of the code: the client side (`oop-media/src/{supervisor,link,client,direct,desktop,library,…}.rs`) is in `discord-phoenix`; the serving side (`oop-media/src/{media_process,wire,…}.rs`, `ipc-transport/src/pipe/*`) is in `libdiscord_media_core.so`; `discord_media` (2.2 MB, Ghidra via REA, 2,535 functions) is only a thin host: NEEDED `libdiscord_media_core.so`, sets crash/Sentry tags (`process_type=discord_media`, `media_process_pid`, `launch`), starts the crash reporter (`--crash-marker`, `DISCORD_MEDIA_CRASH_TEST`) and hands over to the library. **Mode selection** (`0x1155c6a0`, called from `0xe4c082c`): env **`LIBDISCORD_MEDIA_MODE`** = `oop` / `in_process` / `linked` wins; an unknown value logs *"oop-media: unknown engine mode (oop, in_process or linked); deciding without it"*. Without the env var the result of `0x144966db` decides (an experiment/flag value; telemetry `oop-media exposure` from `0xe5494d3`), else the mode stays undecided and the default applies. Fallbacks in strings: if `discord_media` is missing/not executable/another build, voice is off (dev hint: `LIBDISCORD_MEDIA_MODE=in_process`); after repeated crashes *"the voice engine is unavailable until Discord restarts"*. This explains the in-process voice in the runtime capture. CEF start conditions remain open.
5. **(narrowed)** `secret_policy.rs` (`crates/disk/src/secret_policy.rs`, `libdiscord_disk::secret_policy`) chooses between the OS keychain (via the `rust-keyring` crate / Secret Service) and a `sealed_secrets_file` fallback, matching the runtime.md log line about keeping secrets "in memory for this run only" when the keychain is unavailable. **(resolved)** The sealed-secrets-file fallback is Windows-only (DPAPI-backed, `#[cfg(windows)]`'d out on Linux) — the Linux binary only carries the dead error strings ("a sealed secrets file needs Windows", "this build has no OS keychain support") and has no KDF to find there; without D-Bus/keychain it just keeps secrets in memory, matching runtime.md. The linked `hkdf`/`hmac`/`sha2` crypto belongs to oo7's file-keyring backend for the portal path, not a bespoke KDF in `libdiscord_disk` (**ASSUMPTION**: not confirmed by a disassembled call path from `secret_policy.rs` into `oo7`).
6. **(narrowed)** `blocked_domains.rs` lives at `crates/client/src/ops/blocked_domains.rs` (`libdiscord::ops`), an ordinary client "ops" module alongside `auth.rs`, `store.rs`, `calls.rs`. This points to a cached, server-provided domain blocklist for chat link-safety warnings, not a security-critical pinning artifact. **(narrowed)** `blocked_domains.bin` (353205 bytes) has near-maximal entropy (7.9994 bits/byte) and no known compression magic, ruling out plain-text or uncompressed JSON; the body divides cleanly into fixed-width (8- or 4-byte) records but isn't sorted as u64/u32, consistent with a flat array of hash digests or a bloom-filter bit array rather than serialized strings (**ASSUMPTION**: exact record width and the leading version-tag field are not confirmed; the resolved xref sites are indirect-call-heavy and the serializer — `serde_json` vs. `bincode` vs. something else — was not identified). **(resolved)** Role of quinn/QUIC: it backs **WebTransport-over-QUIC to the voice SFU**, not HTTP/3 for REST/CDN — dedicated modules (`ops-voice/webtransport_datagrams/{hub,quic,session_targets}.rs`), SFU-address/cert-pinning strings and structs (`SfuEndpoint`, `WebTransportCertificate`, `StartWebTransportSession`), and the quinn/quinn-proto/quinn-udp/web-transport-proto dependency cluster all confirm this; no evidence ties quinn to reqwest/hyper's REST or CDN paths (**ASSUMPTION**: reqwest may still carry optional HTTP/3 support, but nothing found ties it to quinn).
7. **(resolved)** Launcher order, from Ghidra pseudocode via REA (`rea decompile-all`, main at `0x154850`): argv is scanned for `--distribution=<x>` (scan stops at `--`, parser `0x152eb5`); if a value was found, reading `launcher_settings.toml` is skipped entirely (`local_6d0 != 0` → jump past the TOML read). **CLI wins over TOML.** The TOML is only parsed if it is at most 4096 bytes (`settings exceed size limit`), then the `distribution` key is read. When it falls back to `updater_bootstrap`, it can forward `--distribution <value>`, depending on a comparison of the selected distribution with `app` (**ASSUMPTION**: the comparison's polarity, `FUN_00154846`, was not checked).
8. What `"libdiscord-desktop:integrated:7dc9a3544f48"` in `rust_main` means: the hash differs from the Git SHA `5738c3c`. **(V)** Bazel config or instance ID.
9. Mobile/WASM target platforms are inferred only from path names; there is no binary evidence of another platform.

## 8. Contradictions between the source files (verified)

1. **Update signature (corrected, then resolved):** `installation.md` §7 says: „No indications of a manifest/package signature“. That is confirmed for the default Linux update path: a string in the Phoenix binary states outright that *"Linux builds carry no OS code signature; this update is trusted on HTTPS and SHA-256 alone"*. The `discord-desktop-updater/src/signature.rs` module and the error string „no trusted key's signature verifies“ that sit next to it belong to a separate, opt-in **pinned update manifest** feature (`USE_PINNED_PHOENIX_UPDATE_MANIFEST`, `pinned_update.json`) for enterprise/testers use, not the normal update flow. Phoenix additionally loads runtime modules via `dl.discordapp.net/modules/ndi/{target}/manifest.signed.json` (`discord_runtime_module_v1`) — a third, still-open mechanism. For the bootstrap and Electron `updater.node` it remains TLS + SHA-256.
2. **Gateway encoding (flagged):** `gateway_connect.pseudo.rs` shows both variants (`json`, `etf`) as runtime configuration; the example there names `etf`. `runtime.md` assumes JSON. In favor of JSON: the frame capture (0x16294020) parses outgoing frames via `serde_json::from_slice` and has a lossy string fallback for non-JSON. That is not proof. Status: undecided, both statements remain assumptions.
3. **Trust store (corrected):** `installation.md` §7 names „rustls 0.23 + webpki + native certs“. More precisely (per `runtime.md` and `dependency-tree.md`): `rustls-platform-verifier` 0.7.1 + `rustls-webpki`, no `rustls-native-certs` crate, no `webpki-roots`. Result: system CA store via the platform verifier.
4. **Token fallback (flagged):** `token_handling.pseudo.rs` names the chain Secret Service → sealed file → memory. `runtime.md` shows, in the sandbox run without D-Bus, directly „keeping them in memory for this run only“. No hard contradiction: the sealed file was apparently not usable there (standalone mode or unknown condition). The order of the chain remains a **(V)**.
5. **Keyring service name (corrected):** The pseudo-Rust assumes `com.discord.libdiscord.storage`. The live log shows `com.discord.libdiscord.storage.discord`; that one holds.
6. **„build-number“ in `entry.pseudo.rs` (clarified):** The value `1796856753753` is a Unix timestamp in ms (2026-12-09 22:52:33 UTC, matching the release date). It is neither `native_build_number` 101321 nor `client_build_number` 687742.
7. **`accounts.json` fields (minor):** `runtime.md` does not name `discriminator`. `installation.md` and `token_handling.pseudo.rs` name it. Holds: the field is present.
8. **OpenH264:** `imports.md` names a separate helper process. `runtime.md` saw an exec error in the copy (ENOENT due to the layout). No contradiction: the helper is intended in the real install.
9. **PipeWire in the main binary:** `imports.md` left the role open. The live threads `pw-ctl` and `pw-camera` support camera and control in the main process **(V)**.
