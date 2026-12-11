# Imports / Linkage (static)

Raw data: `raw/readelf-d.*.txt`, `raw/objdump-T.*.txt`, `raw/ldd.*.txt`, `raw/media_core_exports.txt`, `raw/strings_media_core.txt`.

## discord-phoenix (416 MB, PIE, stripped)

- `RUNPATH $ORIGIN/../lib/discord-phoenix`
- `NEEDED` (only 7): `libxkbcommon.so.0`, `libxkbcommon-x11.so.0`, `libm.so.6`, `libstdc++.so.6`, `libgcc_s.so.1`, `libc.so.6`, `ld-linux-x86-64.so.2`. ldd: everything resolvable.
- `UND`-Imports: glibc (pthread/sem/epoll/timerfd/inotify/pidfd/posix_*), xkb_* / xkb_x11_*, `dlopen/dlsym/dlerror` (GLIBC_2.34).
- **Exports (25, .text):** FreeType API (`FT_Init_FreeType`, `FT_New_Face`, `FT_Load_Glyph`, `FT_Get_MM_Var`, ...) + 2 libstdc++ `operator+` instances + `pthread_create`. Assumption: static FreeType is exported so that libs loaded via dlopen (Fontconfig/CEF) use the same instance; `pthread_create` export = interposition (crash handler/thread naming).
- Everything else via **dlopen** (strings in the binary):

| Area | dlopen targets / crates | Finding |
|---|---|---|
| GPU | `libvulkan.so.1` (ash 0.38 / wgpu-hal vulkan), `libEGL.so(.1)`, `libwayland-egl.so(.1)`, `libgbm.so.1` (glow/khronos-egl -> GLES fallback) | wgpu 30, `discord_vulkan_first.rs`; **no blade** (`blade_graphics` 0 hits) |
| HW video | `libva.so.2`, `libva-drm.so.2`, `libcuda.so(.1)`, `libnvcuvid.so(.1)` | `media_engine/sys/{libva,cuda}`, `wgpu_vulkan_decode`, DMA-BUF NV12 import |
| X11 | `libxcb.so.1` (x11rb, dl-libxcb), xkbcommon-x11 (NEEDED) | x11rb 0.13.2, `zed-xim` IME |
| Wayland | `libwayland-client.so(.0)` (wayland-sys dlopen), wayland-protocols(+wlr, +plasma) | own protocol patches: text-input-v3, pointer-lock, layer-shell, HDR layers, activation-token |
| DBus/Portal | pure Rust (`zbus 5.19`, `ashpd 0.13`, `oo7` Secret Service, `ksni` tray, `notify-rust`, `atspi`/accesskit_unix) | no libdbus dependency |
| Audio | `libpipewire-0.3.so.0` (dlopen, in the main binary) | Assumption: screen/soundshare capture or device enumeration; voice audio I/O runs via media_core (PulseAudio) |
| Fonts | `libfontconfig.so(.1)` (dlopen), FreeType static | `cosmic_text_system/discord_system_fonts/fontconfig.rs` |
| TLS | **rustls 0.23.46** + `aws-lc-rs 1.18.2` (AWS-LC C code static) + `ring 0.17.14`, `rustls-platform-verifier 0.7.1`, hyper-rustls, tokio-rustls, quinn (QUIC/HTTP3, `web-transport-proto`) | no OpenSSL/BoringSSL in the main binary |
| CEF | `libcef.so` (dlopen from `modules/discord_cef-0/`), C API: 107 `cef_*` function names (`cef_initialize`, `cef_execute_process`, `cef_browser_host_create_browser(_sync)`, `cef_do_message_loop_work`, `cef_api_hash`, `cef_api_version`, `cef_get_xdisplay`, cookie/scheme/preference managers, ...) | Crate `discord-desktop-cef` + `discord-desktop-platform/src/{cef_check,webview,browser}.rs`; `cef_check` also checks `libnss3.so`, `libnspr4.so`, `libcups.so.2` (Chromium runtime deps) |
| Media core | `libdiscord_media_core.so` (dlopen) -> Symbol `dme_get_interface` | C ABI vtable boundary |
| GStreamer hints | `libgstlibav.so`, `libgstfdkaac.so` | names only; Assumption: detection/blocklist strings (e.g. codec probe), no linkage |
| Crash classification | `libapp.so`, `libart.so`, `libbase.so`, `libphoenix.so`, `liblibdiscord_wasm_host.so` | strings in errmon list, not loaded |

## libdiscord_media_core.so (112 MB)

- `RUNPATH $ORIGIN`; `NEEDED`: `libpulse.so.0`, `libstdc++.so.6`, `libc.so.6`, `ld-linux-x86-64.so.2`, `libm.so.6`, `libgcc_s.so.1`.
- **Only export: `dme_get_interface`** (Discord Media Engine -> function table).
- 649 `UND` imports: ~70 `pa_*` (PulseAudio: threaded_mainloop, stream record/playback, monitor-stream, sink-input/source-output move, subscribe) + glibc + `dlopen/dlsym/dl_iterate_phdr`.
- dlopen targets: `libvulkan.so.1`, `libEGL.so(.1)`, `libwayland-egl.so(.1)`, `libva(.so.2|-drm.so.2)`, `libcuda.so(.1)`, `libnvcuvid.so(.1)`, `libnvidia-encode.so(.1)` (NVENC), `libnvidia-ml.so.1` (NVML).
- Contents (string hits): WebRTC (19), **BoringSSL** (63, DTLS/SRTP for RTC), Opus (109), OpenH264 (35, separate `discord-openh264-helper` process), dav1d (10), libvpx (13), AV1 (83), **Krisp** (572, noise suppression, `.kef` models), PipeWire (55) + `xdg-desktop-portal` ScreenCast (10), X11 (158).
- Toolchain identical to the main binary (rustc 1.102-nightly 739adecd4, clang 20.1.2, LLD 23.1.6) + additionally GCC 9.4 (Ubuntu 20.04) objects -> Assumption: prebuilt C/C++ libs (WebRTC/Krisp) from an older sysroot.

## Conclusion: TLS separation

Two crypto stacks: app network (HTTP/WS/QUIC) = rustls + AWS-LC/ring in the main binary; media/RTC = BoringSSL in media_core; CEF ships its own BoringSSL in `libcef.so`.
