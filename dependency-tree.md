# Dependency tree discord-phoenix (static, from strings)

Source: `raw/strings.txt` (strings -n 6, 1.72 million lines). Raw list: `raw/crates.txt`.

## Build environment (facts)

- **Bazel + rules_rust/crate_universe**, no Cargo layout: third-party paths `external/+desktop_crates+ld_desktop_crates__<crate>-<ver>/src/...`, first-party `external/+desktop_crates+ld_desktop_src/...`.
- `cargo/registry/25cdd57fae9f0462/` only for std backtrace deps (rustc-demangle 0.1.28, gimli 0.34.0, addr2line 0.27.1, miniz_oxide 0.9.1, hashbrown 0.17.1) -> come from the prebuilt toolchain std.
- Toolchain: `rustc 1.102.0-nightly (739adecd4 2026-11-24)`, C/C++: clang 20.1.2, linker LLD 23.1.6, remnants of GCC 12 (Ubuntu sysroot CRT).
- `.cargo/git`: **0 hits**. No classic Git deps visible.

**Limitation:** Only crates with panic/location paths end up in the binary. Header-/macro-only or panic-free crates (e.g. `prost`, `serde_derive`, `thiserror`) are missing -> the list is a lower bound. 332 versioned third-party crates found.

## Third-party crates by group

### UI / GPUI / Rendering / Fonts / Text (65)

`accesskit-0.25.2`, `accesskit_unix-0.24.1`, `ash-0.38.0-1.3.281`, `ashpd-0.13.13`, `atspi-common-0.13.0`, `atspi-proxies-0.13.0`, `bit-set-0.10.0`, `bit-vec-0.9.1`, `bytemuck-1.25.2`, `codespan-reporting-0.13.1`, `data-url-0.3.2`, `etagere-0.2.15`, `fearless_simd-1.2.0`, `fontdb-0.24.0`, `font-types-0.11.3`, `glow-0.17.0`, `gpu-allocator-0.28.0`, `half-2.7.1`, `harfrust-0.15.0`, `harfrust-0.5.2`, `icu_collections-2.4.0`, `icu_normalizer-2.4.0`, `icu_segmenter-2.4.0`, `imagesize-0.15.0`, `khronos-egl-6.0.0`, `kurbo-0.13.1`, `lyon_geom-1.0.20`, `lyon_path-1.0.19`, `naga-30.0.1`, `naga-types-30.0.1`, `pulldown-cmark-0.13.6`, `qrcode-0.14.1`, `read-fonts-0.37.0`, `read-fonts-0.41.0`, `read-fonts-0.46.0`, `resvg-0.50.0`, `roxmltree-0.20.0`, `roxmltree-0.21.2`, `rust-stemmers-1.2.0`, `simplecss-0.2.2`, `skrifa-0.40.0`, `skrifa-0.44.0`, `spellbook-0.4.2`, `svgtypes-0.16.2`, `swash-0.2.10`, `taffy-0.15.1`, `thumbhash-0.1.0`, `tiny-skia-0.12.0`, `tiny-skia-path-0.12.0`, `unicode-bidi-0.3.18`, `unicode-linebreak-0.1.5`, `unicode-script-0.5.9`, `unicode-segmentation-1.13.3`, `unicode-width-0.2.2`, `usvg-0.50.0`, `wgpu-30.0.1`, `wgpu-core-30.0.1`, `wgpu-hal-30.0.1`, `wgpu-types-30.0.1`, `whatlang-0.18.0`, `xmlwriter-0.1.0`, `yazi-0.2.2`, `zed-font-kit-0.14.1-zed`, `zeno-0.3.3`, `zerotrie-0.2.5`

### Platform Linux (X11/Wayland/DBus/Portal/Tray) (39)

`calloop-0.14.5`, `calloop-wayland-source-0.4.1`, `dirs-sys-0.5.0`, `endi-1.1.1`, `enumflags2-0.7.12`, `filetime-0.2.29`, `iana-time-zone-0.1.65`, `ksni-0.3.7`, `memmap2-0.9.12`, `mio-1.2.4`, `nix-0.28.0`, `nix-0.30.1`, `notify-rust-4.18.2`, `oo7-0.6.0`, `polling-3.11.0`, `procfs-core-0.18.0`, `rustix-1.1.6`, `same-file-1.0.6`, `signal-hook-registry-1.4.8`, `socket2-0.6.5`, `sysinfo-0.40.4`, `uds-0.4.2`, `walkdir-2.5.0`, `wayland-backend-0.3.17`, `wayland-client-0.31.15`, `wayland-cursor-0.31.14`, `wayland-protocols-0.32.13`, `wayland-protocols-plasma-0.3.12`, `wayland-protocols-wlr-0.3.12`, `wayland-sys-0.31.11`, `x11rb-0.13.2`, `x11rb-protocol-0.13.2`, `xcursor-0.3.11`, `xim-parser-0.2.2`, `xkbcommon-0.8.0`, `zbus-5.19.0`, `zed-xim-0.4.0-zed`, `zvariant-5.15.1`, `zvariant_utils-4.2.0`

### Network / HTTP / TLS / QUIC / WebSocket (32)

`aws-lc-rs-1.18.2`, `form_urlencoded-1.2.2`, `h2-0.4.20`, `http-1.5.0`, `httparse-1.10.1`, `http-body-util-0.1.5`, `httpdate-1.0.3`, `hyper-1.12.0`, `hyper-rustls-0.27.10`, `hyper-util-0.1.21`, `idna-1.1.0`, `ipnet-2.12.2`, `percent-encoding-2.3.2`, `quinn-0.11.9`, `quinn-proto-0.11.13`, `quinn-udp-0.5.16`, `reqwest-0.12.28`, `reqwest-0.13.5`, `ring-0.17.14`, `rustls-0.23.46`, `rustls-pki-types-1.16.0`, `rustls-platform-verifier-0.7.1`, `rustls-webpki-0.103.16`, `tokio-rustls-0.26.6`, `tokio-tungstenite-0.30.0`, `tower-0.5.3`, `tower-http-0.6.11`, `tungstenite-0.30.0`, `untrusted-0.9.0`, `url-2.5.8`, `want-0.3.2`, `web-transport-proto-0.2.8`

### Async / Concurrency (42)

`arc-swap-1.9.5`, `async-broadcast-0.7.2`, `async-channel-2.5.0`, `async-compression-0.4.52`, `async-executor-1.14.1`, `async-fs-2.2.0`, `async-io-2.6.0`, `async-lock-3.5.0`, `async-process-2.5.0`, `async-task-4.7.1`, `atomic-waker-1.1.2`, `blocking-1.7.0`, `concurrent-queue-2.5.0`, `crossbeam-channel-0.5.17`, `crossbeam-deque-0.8.8`, `crossbeam-epoch-0.9.21`, `crossbeam-queue-0.3.14`, `event-listener-5.4.2`, `event-listener-strategy-0.5.4`, `fastrand-2.5.0`, `flume-0.12.0`, `futures-channel-0.3.34`, `futures-core-0.3.34`, `futures-executor-0.3.34`, `futures-lite-2.6.1`, `futures-util-0.3.34`, `parking-2.2.1`, `parking_lot-0.12.5`, `parking_lot_core-0.9.12`, `piper-0.2.5`, `pollster-0.4.0`, `rayon-1.12.0`, `rayon-core-1.13.0`, `scoped-tls-1.0.1`, `sharded-slab-0.1.7`, `slab-0.4.12`, `slabbin-1.2.0`, `smol-2.0.2`, `smol_str-0.3.7`, `thread_local-1.1.10`, `tokio-1.54.1`, `tokio-util-0.7.20`

### Crypto / Hash / RNG (38)

`aes-0.8.4`, `block-buffer-0.10.4`, `block-buffer-0.12.1`, `block-padding-0.3.3`, `chacha20-0.10.2`, `cipher-0.4.4`, `const-oid-0.9.6`, `crc32c-0.6.9`, `crypto-bigint-0.5.5`, `crypto_secretbox-0.1.1`, `curve25519-dalek-4.1.3`, `der-0.7.10`, `digest-0.10.7`, `ecdsa-0.16.9`, `foldhash-0.2.0`, `generic-array-0.14.7`, `getrandom-0.3.4`, `hkdf-0.12.4`, `hmac-0.12.1`, `md-5-0.10.6`, `num-bigint-dig-0.9.1`, `poly1305-0.8.0`, `rand-0.10.3`, `rand-0.8.8`, `rand-0.9.5`, `rand_chacha-0.3.1`, `rand_chacha-0.9.0`, `rand_core-0.10.1`, `rand_core-0.6.4`, `rand_core-0.9.5`, `rustc-hash-2.1.3`, `salsa20-0.10.2`, `sec1-0.7.3`, `sha1-0.10.7`, `sha1-0.11.0`, `sha1_smol-1.0.1`, `sha2-0.10.9`, `subtle-2.6.1`

### Media (audio/image/video/codecs) (22)

`audioadapter-buffers-5.2.0`, `color_quant-1.1.0`, `fdeflate-0.3.7`, `gif-0.14.2`, `image-0.25.10`, `image-webp-0.2.4`, `ogg-0.9.2`, `png-0.18.1`, `rubato-5.0.1`, `symphonia-bundle-flac-0.5.5`, `symphonia-bundle-mp3-0.5.5`, `symphonia-codec-alac-0.5.5`, `symphonia-codec-pcm-0.5.5`, `symphonia-codec-vorbis-0.5.5`, `symphonia-core-0.5.5`, `symphonia-format-isomp4-0.5.5`, `symphonia-format-ogg-0.5.5`, `symphonia-format-riff-0.5.5`, `symphonia-metadata-0.5.5`, `symphonia-utils-xiph-0.5.5`, `weezl-0.1.12`, `zune-core-0.5.3`

### Serialization / Parsing / Encoding (30)

`aho-corasick-1.1.5`, `base64-0.22.1`, `base64-0.23.1`, `byteorder-1.5.0`, `byteorder-lite-0.1.0`, `ciborium-0.2.2`, `ciborium-ll-0.2.2`, `data-encoding-2.11.1`, `encoding_rs-0.8.44`, `hex-0.4.3`, `integer-encoding-2.1.3`, `integer-encoding-3.0.4`, `memchr-2.8.3`, `phf-0.12.1`, `phf-0.14.0`, `phf_shared-0.12.1`, `phf_shared-0.14.0`, `regex-1.13.1`, `regex-automata-0.4.18`, `regex-lite-0.1.9`, `regex-syntax-0.8.11`, `schemars-1.2.3`, `serde-1.0.229`, `serde_core-1.0.229`, `serde_json-1.0.154`, `simdutf8-0.1.5`, `tinyvec-1.13.3`, `unicase-2.10.0`, `uuid-1.29.2`, `winnow-1.0.5`

### Storage / Compression / Archives (17)

`bipatch-1.0.0`, `brotli-decompressor-6.3.1`, `bzip2-0.6.1`, `compression-codecs-0.4.47`, `compression-core-0.4.34`, `flate2-1.1.11`, `libbz2-rs-sys-0.2.6`, `libsqlite3-sys-0.38.2`, `miniz_oxide-0.8.9`, `miniz_oxide-0.9.1`, `rusqlite-0.40.2`, `rusty-leveldb-4.0.2`, `snap-1.1.2`, `tar-0.4.46`, `zip-2.6.1`, `zopfli-0.8.4`, `zstd-safe-8.2.0`

### Crash / Diagnostics / Logging / Time (30)

`addr2line-0.25.1`, `anyhow-1.0.104`, `backtrace-0.3.76`, `chrono-0.4.45`, `crash-handler-0.7.0`, `debugid-0.8.0`, `error-graph-0.1.1`, `findshlibs-0.10.2`, `gimli-0.32.3`, `goblin-0.9.3`, `hdrhistogram-7.6.0`, `iced-x86-1.22.0`, `jiff-0.2.43`, `jiff-core-0.1.5`, `jiff-tzdb-0.1.9`, `log-0.4.35`, `matchers-0.2.0`, `minidump-writer-0.12.0`, `plain-0.2.3`, `rustc-demangle-0.1.28`, `scroll-0.12.0`, `sentry-0.49.5`, `sentry-backtrace-0.49.5`, `sentry-core-0.49.5`, `sentry-debug-images-0.49.5`, `sentry-types-0.49.5`, `time-0.3.55`, `tracing-core-0.1.36`, `tracing-log-0.2.0`, `tracing-subscriber-0.3.23`

### Miscellaneous (collections/utils) (17)

`arrayvec-0.7.8`, `bumpalo-3.20.3`, `bytes-1.12.1`, `hashbrown-0.14.5`, `hashbrown-0.15.5`, `hashbrown-0.16.1`, `hashbrown-0.17.1`, `indexmap-2.14.2`, `itertools-0.14.0`, `itoa-1.0.19`, `lazy_static-1.5.1`, `lru-0.18.5`, `lru-slab-0.1.2`, `once_cell-1.21.4`, `rangemap-1.8.0`, `slotmap-1.1.1`, `smallvec-1.16.5`

### Non-Rust, statically linked (from strings/symbols)

- **Rive C++ Runtime** (`rive::Core`, `rive::gpu::DrawPipelineVulkan`, `rive_hb_buffer_t` = bundled HarfBuzz) -> reason for the `libstdc++` dependency.
- **AWS-LC** C sources (`aws-lc/crypto/...`) via `aws-lc-rs` (default crypto provider of rustls 0.23).
- **FreeType** (`FT_*` is even exported dynamically by the main binary; Assumption: for CEF/Fontconfig interop).
- **SQLite** (`libsqlite3-sys`, bundled), **libbz2-rs-sys**.

## "Git/fork deps" (separate)

No `.cargo/git` checkouts. Notable forks/special versions:

| Crate | Source/note |
|---|---|
| `zed-font-kit-0.14.1-zed`, `zed-xim-0.4.0-zed` | Zed Industries forks (crates.io names with `-zed` suffix) -> inherited from Zed/GPUI |
| `ash-0.38.0-1.3.281` | ash with Vulkan header version 1.3.281 in the version string |
| `harfrust-0.5.2` + `0.15.0`, `read-fonts` 0.37/0.41/0.46, `skrifa` 0.40/0.44 | Multiple versions (font stack Zed-gpui vs. own/rive/resvg paths) |
| `reqwest` 0.12.28 + 0.13.5, `rand` 0.8/0.9/0.10, `hashbrown` x4 | Version duplicates |
| vendored in first-party tree: `desktop/vendor/{gpui-pre, gpui-pre-linux, gpui-pre-wgpu, gpui-pre-scheduler, gpui-pre-http-client, gpui-base, cosmic-text, accesskit_consumer, accesskit_atspi_common}` | GPUI fork + patched cosmic-text/accesskit, checked into the Discord repo |
| `media_engine/third_party/zune-jpeg-0.5.15`, `third_party/{ruzstd, minidumper-0.10.1, discord-markdown}` | vendored/patched in the repo |
| Bazel `external/<sha256-b64>/https/...` (3 items) | http_file downloads (test/fixture images: crunchyroll, wikimedia, r2.dev rivals ranks) |

## First-party (Discord repo)

Root: `ld_desktop_src/` = monorepo checkout. 5631 unique `.rs` paths (`raw/firstparty_paths.txt`), ~270 crate roots. Hierarchy:

- `misc/incubator/libdiscord/` (5562 paths) – **core**
  - `crates/*` (141 Crates): platform-neutral shared core (api, client, http, gateway, net, ws, tls, proto, state-core, voice, media, intl, markup, `ops-*` feature logic, `*-model` data models).
  - `desktop/*` (92 Crates + 9 vendor): `discord-desktop-*` (features + `-view` splits), `mana-*` (design system), `leyline` (component library), `orb-void-stage`, `nexus-gpui`, `discord-gpui-support`, `vendor/*`.
  - `media_engine/{components,engine,foundation,sys,third_party}` – Rust media engine (video, audio, IPC, OOP media, pixel-convert, cuda/libva/dav1d/vpx-sys).
  - `clips/compose`, `third_party/{discord-markdown, ruzstd, minidumper}`.
- `discord_common/rust/{delta_update, discord_webp, endsley_bsdiff, fs_utils}` – shared with other Discord products.
- `discord_updater/{updater_client, updater_shared}` – updater (installer.db / install-state).
- `discord_client_release_health/errmon_redact` – crash/error redaction.

Complete crate->top-module table: `module-map.md`.
