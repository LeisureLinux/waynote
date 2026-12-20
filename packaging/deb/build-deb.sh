#!/usr/bin/env bash
# Build a .deb from a compiled waynote binary + the repo's shipped assets.
#
# Usage:
#   build-deb.sh <binary> <version> <output.deb>
#
# <version> is the Debian version string (no epoch), e.g. "0.1.10-i18n.1".
# The installed layout mirrors packaging/aur/waynote-bin/PKGBUILD:
#   /usr/bin/waynote
#   /usr/share/licenses/waynote/LICENSE
#   /usr/share/icons/hicolor/scalable/apps/waynote.svg
#   /usr/share/applications/waynote.desktop
#   /usr/lib/systemd/user/waynote.service
set -euo pipefail

BIN="${1:?usage: build-deb.sh <binary> <version> <output.deb>}"
VERSION="${2:?usage: build-deb.sh <binary> <version> <output.deb>}"
OUT="${3:?usage: build-deb.sh <binary> <version> <output.deb>}"

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

install -Dm755 "$BIN" "$STAGE/usr/bin/waynote"
install -Dm644 "$ROOT/LICENSE" "$STAGE/usr/share/licenses/waynote/LICENSE"
install -Dm644 "$ROOT/assets/waynote.svg" \
  "$STAGE/usr/share/icons/hicolor/scalable/apps/waynote.svg"
install -Dm644 "$ROOT/packaging/waynote.desktop" \
  "$STAGE/usr/share/applications/waynote.desktop"
install -Dm644 "$ROOT/packaging/waynote.service" \
  "$STAGE/usr/lib/systemd/user/waynote.service"

install -dm755 "$STAGE/DEBIAN"
cat > "$STAGE/DEBIAN/control" <<EOF
Package: waynote
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: amd64
Maintainer: FreeLAMP.com <contact@freelamp.com>
Homepage: https://github.com/LeisureLinux/waynote
Depends: libgtk-4-1, libgtk4-layer-shell0, libwayland-client0
Description: Wayland-native markdown sticky notes for tiling WMs
 Waynote keeps quick, glanceable notes on the desktop layer of a tiling
 Wayland compositor. Notes are plain Markdown files with YAML frontmatter,
 rendered live and reconciled with external edits. Control is via a
 StatusNotifier tray and gapplication actions.
 .
 This is the i18n fork (English / 简体中文).
EOF

dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
echo "built $OUT"
