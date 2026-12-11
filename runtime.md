# Phase 3 – Runtime behavior discord-phoenix 2.0.101321

As of: 2026-12-11. Sources: live process (PID 10660, real profile, read passively only), logs/DBs in the real data folder (structure only), two strace runs of the binary copy in a throwaway profile, `raw/strings.txt`.
All values (tokens, IDs, cookies, port secrets, names) are omitted or `[R]`. Assumptions are marked as **(A)**.

## A. Passive (real installation)

### Process/thread model (live, PID 10660)
- **One main process** `phoenix-2.0.101321/bin/discord-phoenix`, parent process `systemd --user` (detached from the launcher). 84 threads.
- **Only child process:** `Discord Helper (Crash Handler)` = self-exec of the Phoenix binary (argv0 "Discord Phoenix Crash Handler", 4 threads), Unix socket under `/tmp/ld-crash-<uid>/ld-<hex>`.
- **No CEF, no discord_media process**: `libcef.so` not mapped; only `libdiscord_media_core.so` in-process. Log: "voice engine: PhoenixMediaEngine (rust, linked), the only engine … started in process". CEF (`modules/discord_cef-0`) is only loaded on demand **(A: Activities/Embedded Web)**; the sandbox run created an empty `…/discord-phoenix/cef`.
- **Native UI** (no Chromium renderer): log frames "view Region · workspace prepaint", `request_layout`, crate paths `desktop/vendor/gpui-pre(-linux)` → GPUI (Zed framework) + wgpu 30 + tiny_skia + Rive.
- Thread names (grouped): `Worker-#`×8, `session-events`×8, `discord:disk$#`×8, `libdiscord`×5, `updater-client-*`×4, `anim-decode-#`×4, `zbus::Connection`×3, `global-shortcut`×3, `os-notification`, `module-rt`, `crash-reporter-*`, `blocking-#`, `tokio-rt-worker`, `smol-#`, `async-io`, `single-instance`, `proxy-settings`, `network-watch`, `network-netlink`, `pw-ctl`, `pw-camera`, `pa-hw-mute`, `linux-audio-{xrun,vol,notify}`, `voice-watchdog`, `main-watchdog`, `media-events-#`, `media-log-filter`, `call-sounds`, `device-push`, `os-dnd`, `pointer-caps`, `hw-adapters-watch`, `global-keys-x#`, `lifecycle-probe`, `log-writer`, `malloc-trim`, `fatal-signal`, `dbus`, `Timer`, `updater-main`.
  → Async runtimes: tokio **and** smol/async-io in parallel; D-Bus via zbus; audio PipeWire/Pulse.
- FDs: 49 sockets, 25 epoll, 28 eventfd, DRM `renderD128`, dmabuf/syncobj (GPU). Notable: open FDs on Electron files (`~/.config/discord/{GPUCache,DawnWebGPUCache,DawnGraphiteCache}`, `Local Storage/leveldb`, `app-1.0.174/*.pak`) – **(A)** inherited from the Electron client (env contains `ELECTRON_PA_APP_NAME`, `CHROME_DESKTOP`, `DISCORD_LAUNCHER_*`) or leveldb reading by `electron_sync`.

### Network (ss -tunp, live)
| Socket | Purpose |
|---|---|
| TCP ESTAB → 162.159.130.234:443 | gateway.discord.gg (Cloudflare) – a single long-lived WSS connection |
| LISTEN 127.0.0.1:6463 | RPC WebSocket (range 6463–6472, log "rpc: an account listens on 127.0.0.1") |
| LISTEN 127.0.0.1:36465 (ephemeral) | Single-instance hand-off (= `app.port`) |
| Unix `$XDG_RUNTIME_DIR/discord-ipc-0` | IPC RPC (Rich Presence), as in Electron |
| 34 `u_str`, 4 `u_seq` | Wayland, D-Bus, PipeWire, crash handler |
- Local source address `198.18.0.1` → system sits behind a fake-IP TUN (Clash/sing-box-like); not Phoenix-specific.
- Foreign process `socat UNIX-LISTEN:/run/user/1000/app/com.discordapp.Discord/discord-ipc-0 … UNIX-CONNECT:…/discord-ipc-0` bridges Flatpak apps to the IPC – not part of Phoenix.

### app.port
- 39 bytes ASCII, mode 0600: `<port 5 digits> <32 hex characters>` (values `[R]`). Port = live LISTEN 36465.
- Strings: `single_instance.rs`, "single instance: no hand-off listener", "dropped a hand-off", "turned a launch away", "an update is being applied".
- → Local TCP hand-off channel for second launches (argv/deeplinks/focus); 128-bit hex = shared secret for authentication **(A)**. Additionally `app.lock` (flock). Not Discord RPC.

### Data folder `~/.config/discord/phoenix` (integrated mode)
Standalone mode instead uses `$XDG_DATA_HOME/discord-phoenix` (data) and `$XDG_STATE_HOME/discord-phoenix/logs`.

| File | Type / structure |
|---|---|
| `accounts.json` | JSON array: `id, username, global_name, avatar` |
| `session.json` | JSON: `user_id, qos.{user_id,derived}` – **no token** |
| `device_prefs.json` | JSON, keys `desktop.*`, `libdiscord.*` (among others `libdiscord.http_cookies`, `libdiscord.voice.*`, `BrowserHandoffStore`) |
| `hw-caps-v1.json` | Encoder/decoder probe (backend, codecs, vendor/device_id) |
| `perf-run.json` | Jank/memory/exit context |
| `electron-sync/{state,synced}.json` | Import from Electron: len/mtime per leveldb file; synced settings keys per account |
| `blocked_domains.bin` | Binary, 353 KB (hash/domain list **(A)**) |
| `games/detectable-v1-*.bin` | Binary, magic `LDGAMES\0` |
| `media/public/small/<sha256>-0-…`, `media/accounts/<id>/large/…` | Own HTTP cache, magic `LDHTTP1\n` + length + JSON header `{"status":200,"headers":…}` + body; `public.refs` = list of SHA-256 |
| `openh264/libopenh264-2.7.0-linux64.8.so` | Loaded from Cisco at runtime (see B) |
| `crashes/sentry-user` | 27 bytes binary (Sentry user ID **(A)**) |
| `store/<user-id>/cache.sqlite` (+WAL/SHM) | SQLite 3.53, see below |

**cache.sqlite** – 22 KV tables, all `(k TEXT PRIMARY KEY, v BLOB) WITHOUT ROWID` (only `messages` with ROWID); values = JSON blobs:
`meta, guilds, guild_versions, channels, read_states, user_guild_settings, user_settings_proto, guild_emojis, guild_stickers, non_guild_versions, users, members, relationships, message_channels, prefs, drafts, analytics, channel_stubs, channel_topics, channel_access, channel_hashes, messages`.
`meta` keys among others: `cache_version, connected, experiments (~58 KB), me, my_members, guild_order, last_identify_ms, force_resync_version, read_state_resync_version, domain.{connections,profiles,scheduled_events,soundboard,threads,…}, games.*, message_rows:<channel>, request_senders/*`.
→ Local gateway state cache (fast start without a full READY **(A)**).

**Token storage:** not on disk. Log: `keychain: com.discord.libdiscord.storage.discord` → Secret Service (zbus). Without keyring: "secrets: keeping them in memory for this run only". Initial token import from Electron leveldb via `electron_sync` ("import_account", "tokens_later").

### Logs (`phoenix/logs`)
- `discord-desktop.log`, `libdiscord.log`: JSON lines `{"v":1,timestamp,level,target,message,fields}`; lock file.
- Startup fields: `release_version 0.1.0-dev.20261209223016.g5738c3c`, `update_channel release/phoenix_desktop`, Rust `profile worker`, target `x86_64-unknown-linux-gnu`.
- **Endpoints (log "startup: endpoints"):** `stack=production api_host=discord.com gateway_host=gateway.discord.gg remote_auth_host=remote-auth-gateway.discord.gg`.
- Gateway sequence: `Connecting → Identifying → Connected → READY` (gateway_hello→identify ~1 ms; READY after ~1.3 s).
- Updater: `https://updates.discord.com/`, downloads `https://stable.dl2.discordapp.net/distro/phoenix/stable/linux/x64/2.0.…`; the updater also updates the Electron client ("the Electron client is up to date").
- RTC: latency tests against regions (brussels, denmark, frankfurt, london, rotterdam).
- Media: Krisp SDK 9.9.3 static, video encoder probe via helper (vulkan-vaapi H264/H265 on AMD), OpenH264 in the "sandboxed helper".

## B. Active (copy in throwaway profile)

Invocation: `HOME/XDG_*/DISCORD_USER_DATA_DIR=raw/sandbox-home`, `DBUS_SESSION_BUS_ADDRESS` invalid (prevents access to the real keyring), `LD_LIBRARY_PATH=…/lib/discord-phoenix`, `timeout 40 strace -f -tt -e trace=file,network,process`. Log: `raw/strace.log` (365k lines), stdout: `raw/sandbox-stdout.log`. Second run `raw/strace-dns.log` (`-s 200`, sendto/connect, xdg-open replaced by a stub).
- Result: login screen, **not signed in** ("fully loaded at 823 ms (signed out, login)"), clean exit after SIGTERM. No access to `~/.config/discord/phoenix/` (0 open/stat); `~/.config/discord/phoenix-2.0.101321/lib` only through the LD_LIBRARY_PATH search.
- The real instance had exited normally beforehand (11:05:01 UTC) – not caused by the test.
- Mode: "updater: selected none install=standalone" – copy outside the install tree → updates off.

### Subprocesses
| Process | Finding |
|---|---|
| `discord-phoenix` (main) | 48 direct threads (clone3) |
| Crash Handler | Self-exec, argv0 "Discord Phoenix Crash Handler", binds Unix `/tmp/ld-crash-1000/ld-<hex>` |
| `discord-openh264-helper` | exec relative to the exe (`bin/`) → ENOENT in the copy, exit 1 (expects helper layout) |
| `video-codec-probe` | only searched for (bin/, lib/discord-phoenix/) |
| `xdg-open` → `kde-open` → Firefox | **Browser hand-off**: `https://discord.com/handoff?rpc=[R]&key=[R]` is opened automatically on signed-out start; the web page connects back to `127.0.0.1:6463` (shown in strace: Firefox connect 127.0.0.1:6463). → Login transfer browser session → desktop via local RPC. |
| `xdg-mime query default x-scheme-handler/spotify` | Spotify integration probe |

(bwrap/glycin/gfxtest/QUIC traffic belong to the launched Firefox, not to Phoenix.)

### Network of the Phoenix copy (signed out)
DNS via systemd-resolved Varlink (`/run/systemd/resolve/io.systemd.Resolve`) or 127.0.0.53. Resolved names (second run): `discord.com`, `remote-auth-gateway.discord.gg`, `cdn.discordapp.com`, `status.discord.com`, `ciscobinary.openh264.org`.

| Target | Host (getent/DNS log) | Protocol |
|---|---|---|
| 162.159.13x.232:443 | discord.com / status.discord.com | TCP/TLS (REST) |
| 162.159.13x.234:443 | remote-auth-gateway.discord.gg (QR login: "remote auth: QR session ready") | TCP/TLS, WSS `?v=2` |
| 162.159.13x.233:443 | cdn.discordapp.com | TCP/TLS |
| 54.192.35.x:443 (CloudFront fra56) | ciscobinary.openh264.org → downloads `libopenh264-2.7.0-linux64.8.so.bz2` (1.7 MB) | TCP/TLS |
| 127.0.0.1:6463 LISTEN, `discord-ipc-0` | local RPC | TCP/Unix |
- Socket types total (incl. Firefox): INET-STREAM 66, INET-DGRAM 83, INET6-STREAM 10, INET6-DGRAM 34, UNIX-STREAM 124, UNIX-SEQPACKET 3, NETLINK 63. Phoenix UDP: only `connect(port 0)` for getaddrinfo address sorting; no QUIC observed from Phoenix (quinn crate present → **(A)** voice/RTC or later). No gateway (signed out), no voice UDP.
- Sentry DSN present: `https://[KEY]@o64374.ingest.us.sentry.io/4512273212899328` (not contacted in the test run).
- Trust store accesses: `/etc/pki/tls/certs`, `/etc/pki/ca-trust/source/{anchors,blocklist}` (+ `p11-kit-proxy.so` search).

## Endpoints from strings
- REST: `https://discord.com` + `/api/v9` (only api/v literal for Discord; `/api/v2/…` = statuspage status.discord.com).
- Gateway: `wss://gateway.discord.gg`, remote auth `wss://remote-auth-gateway.discord.gg/?v=2`. Compression `zstd-stream` with fallback ("zstd-stream failed; reconnecting with zlib-stream"). No `?v=`/`encoding=` literal for the main gateway → query is assembled **(A: v=9)**. Crate paths `libdiscord/crates/gateway/{session,transport/ws,compression,send_budget}.rs`; encoding: serde_json frames (`struct RawFrame`, `OutFrame`, `Hello`) **(A: JSON)**, ETF strings present.
- Others: `cdn.discordapp.com`, `media.discordapp.net`, `images-ext-1.discordapp.net`, `latency.discord.media/rtc`, `router.discordapp.net`, `updates.discord.com`, `dl.discordapp.net/modules/ndi/{target}/manifest.signed.json`, `checkout.discord.com`, `status.discord.com`.
- Staging/internal: `staging.discord.co/api/v9`, `staging-gateway.discord.co`, `remote-auth-gateway.discord.co`, `staging-media/-cdn.discord.co`, `router-stg.discordapp.net`, `*.discord.tools` (design, datadog, dads-stg, newdads).
- Headers: `X-Super-Properties`, `X-Discord-Locale`, `X-Discord-Timezone`, `X-Debug-Options`, `x-captcha-key`, `x-captcha-session-id`, `x-fingerprint`, `x-installation-id`, `x-discord-mfa-authorization` (log redaction regex contains these headers).
- HTTP stack: reqwest 0.12/0.13, hyper 1.12, h2 0.4, quinn 0.11 (HTTP/3 capable), tokio-tungstenite 0.30 (WSS), zstd-safe, flate2.

## Comparison with the Electron client (app-1.0.174)
- Electron loads the web app from `https://discord.com` (app.asar: `https://discord.com/api`, `gateway.discord.gg`, `updates.discord.com`); native modules `discord_erlpack` (ETF) and `discord_zstd` → gateway `v=9&encoding=etf&compress=zstd-stream` **(A, known web client behavior)**.
- Phoenix: same hosts, same REST version **v9**, same compression zstd-stream (+zlib fallback). Difference: encoding probably JSON instead of ETF **(A)**; remote auth v2 identical to the web app.
- Same local RPC interfaces (6463–6472, `discord-ipc-N`) → third-party RPC compatible.

## Cert pinning (static)
- TLS: **rustls 0.23.46** + `rustls-platform-verifier 0.7.1`, `tokio-rustls`, `hyper-rustls`; crypto providers aws-lc-rs 1.18 and ring 0.17.
- **No** `webpki-roots`, no `rustls-native-certs` crate, no SPKI/`pin-sha256` strings, no sign of a custom `ServerCertVerifier`/`NoCertificateVerification`.
- Strings `SSL_CERT_FILE`, `SSL_CERT_DIR`, `/etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem`, `/etc/ssl/certs/ca-certificates.crt` + strace accesses to the system trust store.
- Assessment: **no pinning detectable**; trust = system CA store (or `SSL_CERT_FILE`). A MITM with a locally trusted CA would be technically possible **(A, not tested)**. The CEF part (if loaded) has its own Chromium stack.

## Open points
- Gateway query: static defaults `encoding=json&v=9&compress=zstd-stream` (ARCHITECTURE.md §7.1); not confirmed via TLS keylog/proxy.
- `discord_media` out-of-process mode not triggered. It is selected by `LIBDISCORD_MEDIA_MODE=oop|in_process|linked`, otherwise by an experiment value ("oop-media exposure"), see ARCHITECTURE.md §7.4. To observe it, rerun the capture with `LIBDISCORD_MEDIA_MODE=oop`. CEF start condition still open.
- `blocked_domains.bin` format not decoded.
