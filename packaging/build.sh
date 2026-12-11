#!/usr/bin/env bash
# Build standalone discord-phoenix .rpm and .deb packages from the archived binaries in dist/.
# Layout: /opt/discord-phoenix/{bin,lib,share} (same relative layout Discord's updater uses, so the
# binary finds its helpers and libdiscord_media_core.so), /usr/bin/discord-phoenix symlink,
# desktop entry and icon. Output: packaging/out/.
#
# Usage: packaging/build.sh [rpm|deb|all]   (default: all; needs rpmbuild and/or dpkg-deb)
set -euo pipefail

WHAT="${1:-all}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
HERE="$ROOT/packaging"
ZIP="$ROOT/dist/phoenix-2.0.101321.zip"
NAME=discord-phoenix
VERSION=2.0.101321
OUT="$HERE/out"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

extract() {  # split zip -> $1
  if command -v 7z >/dev/null; then 7z x -y -bd -o"$1" "$ZIP" >/dev/null
  else zip -q -s 0 "$ZIP" --out "$WORK/full.zip" && unzip -q "$WORK/full.zip" -d "$1" && rm "$WORK/full.zip"
  fi
}

stage() {  # filesystem tree shared by both package formats
  local s="$WORK/root"
  mkdir -p "$s/opt/$NAME" "$s/usr/bin" "$s/usr/share/applications" "$s/usr/share/icons/hicolor/256x256/apps"
  extract "$s/opt/$NAME"
  # The analysed copy kept libdiscord_media_core.so only in lib/; bin/ needs just the executable.
  chmod -R u=rwX,go=rX "$s/opt/$NAME"
  find "$s/opt/$NAME" -type f -exec sh -c 'file -b "$1" | grep -q ELF && chmod 755 "$1"' _ {} \;
  ln -s "/opt/$NAME/bin/discord-phoenix" "$s/usr/bin/$NAME"
  sed "s#@EXEC@#/usr/bin/$NAME#" "$HERE/$NAME.desktop" > "$s/usr/share/applications/$NAME.desktop"
  install -m644 "$HERE/$NAME.png" "$s/usr/share/icons/hicolor/256x256/apps/$NAME.png"
  echo "$s"
}

build_deb() {
  local s="$1" d="$WORK/deb"
  cp -a "$s" "$d"
  mkdir -p "$d/DEBIAN"
  cat > "$d/DEBIAN/control" <<EOF
Package: $NAME
Version: $VERSION
Architecture: amd64
Maintainer: re-discord-phoenix-rust <noreply@users.noreply.github.com>
Depends: libc6 (>= 2.31), libstdc++6, libgcc-s1, libxkbcommon0, libxkbcommon-x11-0, libpulse0
Recommends: libvulkan1, libwayland-client0, libxcb1, libnss3, libgbm1
Section: net
Priority: optional
Installed-Size: $(du -sk "$d" | cut -f1)
Description: Discord Phoenix, the native Rust/GPUI Discord client (repackaged)
 Unofficial repackaging of Discord's proprietary Phoenix build $VERSION
 for research and interoperability. Not affiliated with Discord Inc.
EOF
  dpkg-deb --root-owner-group -Zxz --build "$d" "$OUT/${NAME}_${VERSION}_amd64.deb"
}

build_rpm() {
  local s="$1" t="$WORK/rpm"
  mkdir -p "$t"/{SPECS,RPMS,BUILD,BUILDROOT}
  cat > "$t/SPECS/$NAME.spec" <<EOF
Name: $NAME
Version: $VERSION
Release: 1
Summary: Discord Phoenix, the native Rust/GPUI Discord client (repackaged)
License: Proprietary
URL: https://discord.com/
ExclusiveArch: x86_64
# Prebuilt vendor binaries: no stripping, no debuginfo, explicit deps (CEF/Vulkan are dlopen'ed).
AutoReqProv: no
Requires: glibc, libstdc++, libgcc, libxkbcommon, libxkbcommon-x11, pulseaudio-libs
Recommends: vulkan-loader, libwayland-client, libxcb, nss, mesa-libgbm
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

%description
Unofficial repackaging of Discord's proprietary Phoenix build $VERSION
for research and interoperability. Not affiliated with Discord Inc.

%install
cp -a "$s"/. %{buildroot}/

%files
/opt/$NAME
/usr/bin/$NAME
/usr/share/applications/$NAME.desktop
/usr/share/icons/hicolor/256x256/apps/$NAME.png
EOF
  rpmbuild -bb --quiet --define "_topdir $t" "$t/SPECS/$NAME.spec"
  cp "$t"/RPMS/x86_64/*.rpm "$OUT/"
}

mkdir -p "$OUT"
S="$(stage)"
case "$WHAT" in
  rpm) build_rpm "$S" ;;
  deb) build_deb "$S" ;;
  all) build_rpm "$S"; build_deb "$S" ;;
  *) echo "usage: $0 [rpm|deb|all]" >&2; exit 2 ;;
esac
ls -la "$OUT"
