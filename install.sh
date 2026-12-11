#!/usr/bin/env bash
# Install the native Discord "Phoenix" client on Linux. Default mode uses Discord's official
# packages and updater; --local installs the archived build from dist/ instead.
#
# How it works (see installation.md): the official package installs a small Rust launcher
# (/usr/bin/discord). The launcher reads `distribution` from launcher_settings.toml
# ("app" = Electron, "phoenix" = native client). If no usable Phoenix host is installed,
# it runs /usr/share/discord/updater_bootstrap, which downloads Phoenix from
# updates.discord.com / dl2.discordapp.net.
#
# --local skips Discord's servers: it unpacks the archived build from dist/ into
# ~/.local/share/discord-phoenix (no root) and adds ~/.local/bin/discord-phoenix + a menu entry.
# System-wide .rpm/.deb packages: packaging/build.sh.
#
# Usage: ./install.sh [--local] [--package FILE] [--no-launch] [--electron] [--uninstall]
set -euo pipefail

PKG=""; LAUNCH=1; DIST=phoenix; UNINSTALL=0; LOCAL=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --local) LOCAL=1; shift ;;
    --package) PKG="$2"; shift 2 ;;
    --no-launch) LAUNCH=0; shift ;;
    --electron) DIST=app; shift ;;          # switch back to the classic Electron client
    --uninstall) UNINSTALL=1; DIST=app; shift ;;
    -h|--help) sed -n '2,18p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

CFG="${DISCORD_USER_DATA_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/discord}"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
DESKTOP="$APPS/discord-phoenix.desktop"

install_package() {
  [[ -x /usr/bin/discord ]] && return 0
  local fmt tool
  if command -v dnf >/dev/null; then fmt=rpm; tool=(sudo dnf install -y)
  elif command -v zypper >/dev/null; then fmt=rpm; tool=(sudo zypper --non-interactive install --allow-unsigned-rpm)
  elif command -v apt-get >/dev/null; then fmt=deb; tool=(sudo apt-get install -y)
  else echo "No dnf/zypper/apt-get found. Install the official Discord package manually." >&2; exit 1
  fi
  if [[ -z "$PKG" ]]; then
    PKG="$(mktemp -d)/discord.$fmt"
    echo "Downloading official Discord $fmt package from discord.com ..."
    curl -fL --proto '=https' -o "$PKG" "https://discord.com/api/download?platform=linux&format=$fmt"
  fi
  # Absolute path so dnf/apt treat it as a local file, not a package name.
  "${tool[@]}" "$(realpath "$PKG")"
}

set_distribution() {
  mkdir -p "$CFG"
  printf 'distribution = "%s"\n' "$1" > "$CFG/launcher_settings.toml"
  echo "Set $CFG/launcher_settings.toml -> distribution = \"$1\""
}

REPO="$(cd "$(dirname "$0")" && pwd)"
LOCAL_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/discord-phoenix"
LOCAL_BIN="$HOME/.local/bin/discord-phoenix"
ICON="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps/discord-phoenix.png"

if (( LOCAL )); then
  if (( UNINSTALL )); then
    rm -rf "$LOCAL_DIR"; rm -f "$LOCAL_BIN" "$DESKTOP" "$ICON"
    echo "Removed the local Discord Phoenix install."; exit 0
  fi
  ZIP="$REPO/dist/phoenix-2.0.101321.zip"
  [[ -f "$ZIP" ]] || { echo "missing $ZIP" >&2; exit 1; }
  rm -rf "$LOCAL_DIR"; mkdir -p "$LOCAL_DIR" "$(dirname "$LOCAL_BIN")" "$APPS" "$(dirname "$ICON")"
  echo "Unpacking $ZIP -> $LOCAL_DIR"
  if command -v 7z >/dev/null; then 7z x -y -bd -o"$LOCAL_DIR" "$ZIP" >/dev/null
  else
    tmp="$(mktemp -d)"; zip -q -s 0 "$ZIP" --out "$tmp/full.zip"
    unzip -q "$tmp/full.zip" -d "$LOCAL_DIR"; rm -rf "$tmp"
  fi
  chmod 755 "$LOCAL_DIR/bin/discord-phoenix"
  # Symlink is fine: the binary resolves its helpers relative to its real path (/proc/self/exe).
  ln -sf "$LOCAL_DIR/bin/discord-phoenix" "$LOCAL_BIN"
  install -m644 "$REPO/packaging/discord-phoenix.png" "$ICON"
  sed "s#@EXEC@#$LOCAL_BIN#" "$REPO/packaging/discord-phoenix.desktop" > "$DESKTOP"
  echo "Installed. Start with: $LOCAL_BIN (or 'Discord Phoenix' in the app menu)."
  (( LAUNCH )) && nohup "$LOCAL_BIN" >/dev/null 2>&1 &
  exit 0
fi

if (( UNINSTALL )); then
  rm -f "$DESKTOP"
  [[ -d "$CFG" ]] && set_distribution app
  echo "Removed the Phoenix desktop entry and switched the launcher back to Electron."
  echo "Downloaded Phoenix builds stay in $CFG/phoenix-*; delete them by hand if wanted."
  exit 0
fi

install_package
set_distribution "$DIST"

if [[ "$DIST" == phoenix ]]; then
  mkdir -p "$APPS"
  cat > "$DESKTOP" <<'EOF'
[Desktop Entry]
Name=Discord Phoenix
Comment=Native Discord client (Rust/GPUI), started via the official launcher
Exec=/usr/bin/discord --distribution=phoenix --url -- %u
Icon=discord
Type=Application
Categories=Network;InstantMessaging;
MimeType=x-scheme-handler/discord;
StartupWMClass=discord
EOF
  echo "Wrote $DESKTOP"
else
  rm -f "$DESKTOP"
fi

if (( LAUNCH )); then
  echo "Starting Discord ($DIST). On first run the official bootstrapper downloads the client."
  nohup /usr/bin/discord --distribution="$DIST" >/dev/null 2>&1 &
fi
