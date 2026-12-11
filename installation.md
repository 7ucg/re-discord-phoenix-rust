# Discord Phoenix – Install layout (Phase 1)

As of 2026-12-11. Collected read-only. Values of tokens/IDs/hashes that relate to an account: [REDACTED]. Raw data: `raw/strings-*.txt`.

## 1. RPM package `discord-1.0.174-1.x86_64`

| Field | Value |
|---|---|
| Signature | none (unsigned) |
| Build | 2026-12-10 03:58, host `buildkite-agent-linux-native-nix-canary-…` |
| Size | ~10 MB (launcher + bootstrapper only, no client) |

Files:
- `/usr/bin/discord` → symlink to `../share/discord/discord` (Rust launcher, 398 KB, stripped)
- `/usr/share/discord/updater_bootstrap` (Rust, 9.7 MB, GUI via winit/tiny-skia, X11+Wayland)
- `/usr/share/discord/launcher.conf`
- `/usr/share/applications/discord.desktop` (`Exec=/usr/bin/discord --url -- %u`, `MimeType=x-scheme-handler/discord`, `StartupWMClass=discord`)
- `/usr/share/icons/hicolor/256x256/apps/discord.png`

`launcher.conf`:
```toml
channel = "stable"
executable = "Discord"
version = "0.1.3"
```
Further keys accepted by the parser according to strings: `repository`, `directory` (not set).

## 2. User install `~/.config/discord/` (updater root)

| Path | Content |
|---|---|
| `launcher_settings.toml` | `distribution = "phoenix"` (values: `app` \| `phoenix`) |
| `install-state/app.toml` | `next = "1.0.174"` |
| `install-state/phoenix.toml` | `next = "2.0.101321"` |
| `installer.db` | SQLite, updater DB (see 4) |
| `Discord` | symlink → `app-1.0.174/Discord` (legacy launch pointer of the Electron world) |
| `1.0.174/.first-run` | marker |
| `app-1.0.174/` | Electron client: `Discord` (219 MB), `updater_launcher`, `updater.node`, `resources/{app.asar, build_info.json, bootstrap/manifest.json}`, `modules/discord_{desktop_core,erlpack,game_utils,krisp,rpc,spellcheck,utils,voice,zstd}-1` |
| `phoenix-2.0.101321/` | Phoenix host (see 3) |
| `phoenix/` | Phoenix data folder (see 5) |
| `updater_launcher.log` | launcher decisions (see 6) |
| `logs/` | Electron logs incl. `Discord --url --_updater_rCURRENT.log` |
| Rest | Chromium profile of the Electron client (Cookies, Local Storage, Cache, GPUCache, Crashpad, sentry/, settings.json, quotes.json …) |

`app-1.0.174/resources/build_info.json` keys: `releaseChannel`, `sentryDist`, `sentryRelease`, `version` (= `stable`, `stable-linux-x64`, `discord-desktop-614e211…`, `1.0.174`).

## 3. Phoenix host `phoenix-2.0.101321/`

```
Discord                         shell wrapper: exec "$(dirname "$0")/bin/discord-phoenix" "$@"
discord-packaging.json          {"bundle_id":null,"channel":"stable","helpers":[],"platform":"linux","preserved":{},"runtime_executable":"Discord","version":2}
bin/discord-phoenix             416 MB, Rust (rustc 1.102.0-nightly 2026-11-24), clang 20 / LLD, BuildID 26e9f236452a9e7954f29fdb326c02c4d29ada31
lib/discord-phoenix/
  libdiscord_media_core.so      112 MB
  discord_media                 media process
  discord-desktop-crash-handler
  discord-openh264-helper
  video-codec-probe
  krisp-{bvc-o-pro-v3,nc-o-lite-v1,nc-o-med-v7,nc-o-nb-v2,vad-o-v2}.kef
  modules/discord_cef-0/discord_cef/
    libcef.so (277 MB), discord-phoenix-cef-helper, cef-manifest.json, *.pak, icudtl.dat,
    libffmpeg.so, libvk_swiftshader.so, libvulkan.so.1, locales/, licenses/
share/doc/discord-phoenix/ThirdPartyNotices.html
```
The binary copy in `bin/` is byte-identical to the original (cmp).

### Version of the Phoenix ELF
From log `startup/build` (strings `0.1.0-dev.20261209223016.g5738c3c` and `release/phoenix_desktop` are also in the ELF):

| Field | Value |
|---|---|
| app / version | `discord-desktop` / `0.1.0` (Cargo version, core_version 0.1.0) |
| release_version | `0.1.0-dev.20261209223016.g5738c3c` |
| sha | `5738c3cb341ccc1627c2b0a4b3d43728f0d813f7` (dirty=false) |
| update_channel | `release/phoenix_desktop` |
| native_build_number | `101321` (= host version 2.0.101321) |
| client_build_number | `687742` |
| profile | `worker`, debug_assertions=false, `x86_64-unknown-linux-gnu` |

UI stack according to type names: `gpui` (Zed UI framework), crates `discord_desktop_*`, `libdiscord*`, `leyline`; CEF only as an embedded webview module.

## 4. Updater DB `installer.db`

Schema:
```sql
CREATE TABLE key_values (key TEXT NOT NULL PRIMARY KEY, value TEXT NOT NULL);
```
5 rows (values JSON):

| key | Structure |
|---|---|
| `install_id` | UUID string [REDACTED] |
| `host/app/stable/linux/x64` | `[{host_version:{host:{name,release_channel,platform,arch},version:[1,0,174]}, install_state:"Installed", distro_manifest:{manifest_version:1, files:{<pfad>:{"New":{"Sha256":…}}}}, modules:[…]}]` (195 KB) |
| `latest/host/app/stable/linux/x64` | `{full:{host_version,package_sha256,package_size,url}, deltas:[…], required_modules, metadata_version, required_update}` |
| `host/phoenix/stable/linux/x64` | as above, 250 files, all of type `New` |
| `latest/host/phoenix/stable/linux/x64` | as above |

File op types (strings): `New`, `Bsdiff`, `Deleted`; install states: `PendingInstall`, `Installed`, `PendingDelete`.

## 5. Phoenix data folder `phoenix/` (keys only)

| File | Structure |
|---|---|
| `accounts.json` | list `[{id, username, global_name, avatar, discriminator}]` |
| `session.json` (0600) | `{user_id, qos:{user_id, derived}}` |
| `app.port` (0600) | text `<port> <32-hex-Token>` – local control port + secret [REDACTED] (assumption: single instance/IPC) |
| `app.lock`, `device_prefs.json.lock` | locks |
| `device_prefs.json` | flat keys, values = JSON strings: `desktop.{accessibility,appearance,appearance.theme,appearance.mode_themes,camera_preview_width,chat_bar,client_switch.install_rollout,keybinds,main_account,notifications,overlay,phoenix.welcome_seen,phoenix.welcome_pressed,pip,system.minimize_to_tray,system.start_minimized,voice,window_state}`, `libdiscord.{apex_launch_latch,connected_devices.ignored,device_prefs.version,http_cookies,login_required_actions,media.video_hook,native_permission_states,voice.*}`, `BrowserHandoffStore`, `LAST_CLIENT_HEARTBEAT_SESSION` |
| `hw-caps-v1.json` | `{schema,key,answers[],decoders[{backend,adapter,value.decoders[{backend,codecs,vendor_id,device_id,minor}]}],encoders{adapters[{backend,codecs,device_id,luid,name,vendor_id}],detail,found,options,outcome,probed_unix,source}}` |
| `perf-run.json` | `{version,boot_id,launch_id,pid,process_start,started_at_ms,updated_at_ms,clean_exit,crash,oom_kills,*_memory_kb,call.build_number,exit_ctx{…},jank{…}}` |
| `electron-sync/state.json` | `{accounts[], leveldb:{<datei>:{len,mtime_ns}}, settings:{len,mtime_ns}}` – fingerprint of the Electron profile |
| `electron-sync/synced.json` | `{device:{desktop.*,libdiscord.*}, host:{desktop.system.*,desktop.window_state}, <user-id>:{per-Account-Settings}}` – settings imported from Electron |
| `modules/state.json` | `{"modules":{}}` |
| `blocked_domains.bin` | binary, 353 KB (header `01 1a 0d 00`) |
| `games/detectable-v1-<ts>.bin` | binary, magic `LDGAMES\0`, game detection list |
| `store/<user-id>/cache.sqlite{,-wal,-shm}` | account cache (not opened in phase 1) |
| `accounts/<user-id>/instance.lock` | lock |
| `media/accounts/<user-id>/{large,small,public.refs}`, `media/public/` | media cache |
| `openh264/libopenh264-2.7.0-linux64.8.so` | Cisco codec loaded at runtime |
| `voice-data/krisp/`, `voice-logs/` | voice |
| `logs/discord-desktop.log`, `logs/libdiscord.log` (0600, JSON lines) | logs |
| `crashes/{sentry-queue/,sentry-user}` | Sentry |

Note: folder names under `store/`, `accounts/`, `media/accounts/` are account IDs [REDACTED].

## 6. Launcher logic (`/usr/bin/discord` ≙ `app-1.0.174/updater_launcher`, same code)

From strings + `updater_launcher.log`:
1. Config root: `$DISCORD_USER_DATA_DIR` → otherwise `$XDG_CONFIG_HOME/discord` → otherwise `$HOME/.config/discord` („neither HOME nor XDG_CONFIG_HOME is set“).
2. Reads `/usr/share/discord/launcher.conf` (channel/executable/version).
3. Distribution: CLI `--distribution=<app|phoenix>` takes precedence — confirmed in Ghidra pseudocode via REA: when it is set, `launcher_settings.toml` is not read at all (ARCHITECTURE.md §7.7); otherwise `launcher_settings.toml` → `distribution`. Channels: `stable|canary|ptb|development`.
4. Candidate selection per distribution: `install-state/<dist>.toml` (`next = "<version>"`) vs. legacy launch symlink `~/.config/discord/Discord`. Log reasons: `install-state newer`, `no legacy pointer`, `launch symlink newer/missing/unusable`, `install-state missing/unusable`, `equal last-write times`, fallback `directory scan`. Result e.g. `selected …/phoenix-2.0.101321/Discord from install-state: no legacy pointer`.
5. No usable host → starts `/usr/share/discord/updater_bootstrap` („Bootstrap installed no usable host“); fallback „no usable app to fall back to“.
6. Sets env `DISCORD_LAUNCHER_PATH`, `DISCORD_LAUNCHER_INVOKED_AT_MS` and execs the host. Staging directory: `.__discord_updater_host_install_staging`.

Who writes `distribution="phoenix"`: file mtime 12:00 = first Phoenix start; the Electron client had already installed Phoenix alongside at 11:55 (Electron updater log: „Stopping phoenix updater“), rollout flag `desktop.client_switch.install_rollout` in the prefs. Assumption: the Electron client downloads Phoenix via rollout and switches `launcher_settings.toml`.

## 7. Update mechanism

- Shared Rust updater (`discord_updater/updater_client`, `updater_shared`, `discord_common/rust/delta_update`), in Electron as `updater.node`, integrated in Phoenix (`updater: selected install=integrated updater=engine`), in the RPM as `updater_bootstrap` (CLI: `--no-gui`, `--root-path`, `--release-channel`, `--distribution`, modes `bootstrap-install`, `pin`).
- Manifest endpoint: `https://updates.discord.com/` (overridable via key `new_update_endpoint`, otherwise fallback „using https://updates.discord.com/“); path fragments `distributions/…/manifests/latest`. Request per `HostIdentifier{name: APP|PHOENIX, release_channel, platform, arch}`.
- Packages: `https://stable.dl2.discordapp.net/distro/<host>/<channel>/linux/x64/<ver>/full.distro`, deltas `…/<ver>/from/<alte-ver>`. Phoenix full = 320 MB, delta 101318→101321 = 4 KB.
- Formats: Brotli (multithreaded, `mt_brotli_decode.rs`), bsdiff (`endsley_bsdiff`), manifest patch (`ManifestPatch`).
- Integrity: SHA-256 per package (`SHA256 mismatch for downloaded package`) and per file in the `distro_manifest`. Transport: rustls 0.23 + webpki + native certs.
- **No indications of a manifest/package signature** (ed25519 or similar). The `ed25519`/`Signature` strings found come from ring/rustls (TLS) or zvariant (D-Bus); assumption: authenticity relies only on TLS + SHA-256 from the manifest loaded via TLS. The RPM itself is also unsigned.
- Further control: `required_update`, `metadata_version`, pinned updates („Applied pinned update manifest“ / „Ignoring pinned update; using channel updates“), telemetry events `DownloadMetrics`, `InstallMetrics`, `LaunchPointerMetrics`.
- Env: `DISCORD_BOOTSTRAP_X11_RETRY`.

## 8. Other paths

| Location | Finding |
|---|---|
| `~/.cache/discord*`, `~/.local/share/discord*` | not present |
| `~/.config/autostart/` | no Discord entry (only net-merge, Nextcloud, vesktop) |
| systemd --user | no unit from the package. Transient `app-discord@….service` / `app-discord-*.scope` (desktop launch). Third-party unit `~/.config/systemd/user/discord-ipc-flatpak-bridge.service` (socat: `$XDG_RUNTIME_DIR/discord-ipc-0` → Flatpak path, Rich Presence; not part of Discord) |
| IPC | `$XDG_RUNTIME_DIR/discord-ipc-0` (RPC socket, occupied via bridge) |
