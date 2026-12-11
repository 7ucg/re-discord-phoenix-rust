# re-discord-phoenix-rust

Reverse-engineering notes on **Discord "Phoenix"**, the new native Discord desktop client for Linux,
plus a small script that installs it using Discord's official packages.

Phoenix is not Electron. It is a single native Rust binary (internal name `discord-desktop`)
built from Discord's `libdiscord` monorepo. Its UI runs on a fork of Zed's GPUI framework, rendered
through wgpu (Vulkan first, GLES fallback). Chromium is used only as an optional embedded module (CEF).

Analysed build: Phoenix **2.0.101321** (`0.1.0-dev.20261209223016.g5738c3c`, update channel
`release/phoenix_desktop`) on Fedora 45, x86-64, delivered by the official `discord-1.0.174` RPM.

## Install and use Phoenix

```bash
git clone https://github.com/7ucg/re-discord-phoenix-rust.git
cd re-discord-phoenix-rust
./install.sh
```

What the script does:

1. If `/usr/bin/discord` is missing, it downloads the official package from `discord.com`
   (`.rpm` for dnf/zypper, `.deb` for apt) and installs it with `sudo`.
   Use `--package FILE` to install a package you already downloaded.
2. It writes `distribution = "phoenix"` to `~/.config/discord/launcher_settings.toml`.
   The official launcher reads this file to decide between the Electron client (`app`) and Phoenix.
3. It adds a **Discord Phoenix** menu entry (`~/.local/share/applications/discord-phoenix.desktop`).
4. It starts the launcher. On first start, Discord's own bootstrapper downloads Phoenix
   (about 320 MB) from `updates.discord.com` / `dl2.discordapp.net`. After that, Phoenix updates itself.

| Option | Effect |
|---|---|
| `--no-launch` | Configure only, do not start Discord |
| `--electron` | Switch back to the classic Electron client |
| `--uninstall` | Remove the menu entry and switch back to Electron (downloaded builds stay in `~/.config/discord/phoenix-*`) |
| `--package FILE` | Install this official `.rpm`/`.deb` instead of downloading one |
| `--local` | Do not contact Discord's servers. Unpack the archived build from `dist/` into `~/.local/share/discord-phoenix`, link `~/.local/bin/discord-phoenix` and add a menu entry. No root needed. `--local --uninstall` removes it. |

### Install as a system package (.rpm / .deb)

Prebuilt packages are attached to the GitHub Release
[v2.0.101321](https://github.com/7ucg/re-discord-phoenix-rust/releases/tag/v2.0.101321), with `SHA256SUMS`:

```bash
gh release download v2.0.101321 -R 7ucg/re-discord-phoenix-rust
sha256sum -c SHA256SUMS
```

To build them yourself instead:

`packaging/build.sh` builds standalone packages from `dist/` (needs `rpmbuild` and/or `dpkg-deb`;
`7z` or `zip`+`unzip`). It takes about 5 minutes and creates two packages of about 320 MB each:

```bash
packaging/build.sh            # both; or: packaging/build.sh rpm | deb
sudo dnf install ./packaging/out/discord-phoenix-2.0.101321-1.x86_64.rpm   # Fedora / openSUSE (zypper)
sudo apt install ./packaging/out/discord-phoenix_2.0.101321_amd64.deb      # Debian / Ubuntu
```

The package installs to `/opt/discord-phoenix` and adds `/usr/bin/discord-phoenix`, a
**Discord Phoenix** menu entry and an icon. It does not conflict with the official `discord` package.
User data should go to `~/.config/discord/phoenix/`, as with the official install (not verified for the package).

`packaging/build.sh all` builds both packages cleanly, and static checks (`rpm -K`/`-qlp`/`-qp`,
`dpkg-deb --info`/`--contents`) confirm they are intact with sane metadata and file layout;
`packaging/out/SHA256SUMS` is a stale leftover from an earlier run, not evidence of corruption, since
`build.sh` does not regenerate it. Because `sudo` needs an interactive password in this environment, a
real `dnf install`/`apt install` — and with it the postinst scripts, dependency resolution and on-disk
placement — remains untested and should be checked manually before distributing the packages.

Notes:

- The default mode downloads everything from Discord's servers. `--local` and the packages use the
  archived build 2.0.101321 from `dist/`. Its built-in updater may still fetch newer versions.
- Phoenix may be gated by a server-side rollout (the Electron client carries a
  `client_switch.install_rollout` flag). Not tested: what the bootstrapper does when no Phoenix build is
  offered. If Phoenix does not start, run `./install.sh --electron`.
- The launcher honours `DISCORD_USER_DATA_DIR` and `XDG_CONFIG_HOME`. The script does too.

## Findings at a glance

| Area | Result |
|---|---|
| Install chain | RPM → Rust launcher → `launcher_settings.toml` → `install-state/<dist>.toml` → `~/.config/discord/phoenix-<ver>/` |
| Language / build | Rust (rustc 1.102 nightly), built with Bazel + `rules_rust`, about 5,600 first-party `.rs` files, at least 332 third-party crates |
| UI | GPUI fork (`vendor/gpui-pre*`) on wgpu 30, Vulkan or GLES, Wayland and X11, HDR, zero-copy video |
| Shared core | Platform-neutral `crates/*` (client, gateway, http, state, voice) with traces of mobile, React Native, WASM and TUI targets |
| Networking | rustls 0.23 with the platform verifier, **no certificate pinning**; QUIC through quinn; media/RTC with BoringSSL in `libdiscord_media_core.so` |
| Gateway | `?encoding={etf\|json}&v=<n>&compress={zstd-stream\|zlib-stream}` |
| Updater | Manifests from `updates.discord.com`, packages from `dl2.discordapp.net` (Brotli + bsdiff deltas); on Linux trusted on HTTPS + SHA-256 alone, by Phoenix's own account — a separate signed-manifest check exists only for the opt-in enterprise/testers "pinned update manifest" feature |
| Processes | One Rust process (about 84 threads) with the media engine in-process; crash handler as a re-executed copy of the binary; CEF helpers only when needed |

## Repository layout

| File | Content |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | Overall picture and open questions. **Start here.** |
| [installation.md](installation.md) | Install layout, launcher logic, updater, data directories |
| [dependency-tree.md](dependency-tree.md) | Third-party crates with versions, first-party crates |
| [module-map.md](module-map.md) | First-party module hierarchy, GPUI mapping, embedded assets and shaders |
| [imports.md](imports.md) | Linked and `dlopen`ed libraries, media-core exports |
| [runtime.md](runtime.md) | strace of a logged-out start in a throw-away profile, endpoints, TLS |
| [reconstructed/](reconstructed/) | Pseudocode for entry, gateway connect, token handling and the render loop |
| [tools/](tools/) | rizin wrapper and xref/caller helper scripts for the 416 MB binary |
| [install.sh](install.sh) | Phoenix installer, described above |
| [packaging/](packaging/) | `.rpm`/`.deb` build script, desktop entry, icon |
| `dist/` | Split zip of the analysed binaries, see below |

### Analysed binaries (`dist/`)

The analysed Phoenix 2.0.101321 files (`bin/`, `lib/`, `share/`, about 955 MB) are in `dist/` as a
split zip archive. Each part is under 100 MB to stay within GitHub's file size limit. To extract:

```bash
7z x dist/phoenix-2.0.101321.zip
```

Without 7-Zip: `zip -s 0 dist/phoenix-2.0.101321.zip --out phoenix.zip && unzip phoenix.zip`.
`libdiscord_media_core.so` is only stored once, under `lib/discord-phoenix/`.
These are Discord's proprietary files, included only so the analysis can be reproduced.
To run them, use `install.sh --local` or the packages from `packaging/build.sh`.

`raw/` (strings dumps, strace logs, about 265 MB) is not committed. Regenerate it with the steps in the
analysis docs.

## Method and limits

- Static analysis: strings and panic-location paths (the binary is stripped), `readelf`/`objdump`/`ldd`,
  and rizin with manually mapped segments, because a full analysis of 416 MB did not finish.
- Smaller binaries (`/usr/share/discord/discord` launcher, `discord_media`) were fully decompiled with Ghidra 12.2
  through [REA](https://github.com/morluto/rea) (`rea decompile-all <bin> --provider ghidra --output raw/rea/<name>`,
  about 3 minutes each). The output stays in `raw/rea/` and is not committed.
- Runtime: one logged-out start under `strace`, in an empty throw-away profile.
  **Not covered:** anything after login (gateway traffic, voice UDP). No MITM was attempted.
- Everything in `reconstructed/` is **reconstructed from disassembly, not original source code**.
  Uncertain parts are marked `ASSUMPTION`.
- No tokens, cookies or account data are included. Values from local profiles appear only as key names.
- Static dumps in `raw/` can be regenerated from a local install with `scripts/collect-raw.sh`; the
  strace-based runtime capture still needs the manual throwaway-profile recipe in `runtime.md`.

## Legal

This is independent research for interoperability and documentation. It is not affiliated with or
endorsed by Discord Inc. "Discord" is a trademark of Discord Inc. Using the Phoenix client is subject
to Discord's Terms of Service.

The repository's own content is licensed under the [MIT License](LICENSE). Discord's software is not;
see [NOTICE.md](NOTICE.md) for the exact scope.
