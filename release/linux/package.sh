#!/usr/bin/env bash
# Native Rust packages: an AppImage with bundled libraries, and a system-managed deb.
set -euo pipefail
target="${1:?a Rust target triple is required}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
source release/linux/target.sh
source release/linux/baseline.env
version="$(node release/common/version.mjs)"
deb_version="${version//-/~}"
release="$root/target/$target/release"
bundle="$release/bundle"
tools="$root/target/release-tools"
stem="Vinc-$version-$platform"
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
appdir="$workdir/vinc.AppDir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications" "$appdir/usr/share/icons/hicolor/256x256/apps"
install -m755 "$release/vinc" "$release/winc-pty" "$appdir/usr/bin/"
install -m644 "$bundle/icons/vinc.png" "$appdir/usr/share/icons/hicolor/256x256/apps/vinc.png"
install -m644 release/linux/vinc.desktop "$appdir/usr/share/applications/vinc.desktop"
desktop-file-validate "$appdir/usr/share/applications/vinc.desktop"

# Keep the deb independent of AppImage's patched RPATHs and bundled libraries.
deb="$workdir/deb"
mkdir -p "$deb/DEBIAN" "$deb/usr/share/doc/vinc" "$bundle/deb" "$bundle/appimage"
cp -a "$appdir/usr" "$deb/"
# The remote servers are uploaded to hosts, never run from here: they live beside the libraries,
# not on the PATH. Every host system ships in every package.
servers=("$root/target/remote-server/winc-server-Linux-x86_64" "$root/target/remote-server/winc-server-Linux-aarch64"
  "$root/target/remote-server/winc-server-Darwin-arm64"
  "$root/target/remote-server/winc-server-Darwin-x86_64"
  "$root/target/remote-server/winc-server-Windows-x86_64"
  "$root/target/remote-server/winc-server-Windows-aarch64")
install -Dm755 "${servers[@]}" -t "$deb/usr/lib/winc"
# File manager context menus and the vinc:// link handler belong to the installed package only: the
# AppImage installs nothing.
install -m644 release/linux/vinc-url-handler.desktop "$deb/usr/share/applications/"
# The .winc-project type; the shared-mime-info trigger updates the database.
install -Dm644 release/linux/vinc.xml "$deb/usr/share/mime/packages/vinc.xml"
install -Dm644 crates/winc-app/assets/file-icons/project.svg \
  "$deb/usr/share/icons/hicolor/scalable/mimetypes/application-x-winc-project.svg"
desktop-file-validate "$deb/usr/share/applications/vinc-url-handler.desktop"
install -Dm644 release/linux/file-manager/winc-open-file.desktop release/linux/file-manager/winc-open-folder.desktop \
  -t "$deb/usr/share/kio/servicemenus"
install -Dm644 release/linux/file-manager/*.nemo_action -t "$deb/usr/share/nemo/actions"
install -m644 LICENSE NOTICE "$deb/usr/share/doc/vinc/"
cat > "$deb/DEBIAN/control" <<EOF
Package: vinc
Version: $deb_version
Section: editors
Priority: optional
Architecture: $deb_arch
Maintainer: DEEIX-AI <41963680+Noxiven@users.noreply.github.com>
Homepage: https://winc.si
Depends: libc6 (>= $GLIBC_FLOOR), libgcc-s1, fontconfig, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libxrandr2, libwayland-client0
Recommends: fonts-dejavu-core
Description: A lighter, faster desktop code editor
 A native Rust editor with its own rendering engine, Git integration and terminal.
EOF
dpkg-deb --root-owner-group --build "$deb" "$bundle/deb/$stem.deb"

APPIMAGE_EXTRACT_AND_RUN=1 "$tools/linuxdeploy.AppImage" --appimage-extract-and-run \
  --appdir "$appdir" --executable "$appdir/usr/bin/vinc" --executable "$appdir/usr/bin/winc-pty" \
  --desktop-file "$appdir/usr/share/applications/vinc.desktop" \
  --icon-file "$appdir/usr/share/icons/hicolor/256x256/apps/vinc.png" \
  --exclude-library 'libwayland-*' 2>&1 | tee "${LINUXDEPLOY_DEBUG_LOG:-$workdir/linuxdeploy.log}"
# Added after linuxdeploy: it would otherwise treat the static servers as libraries to patch.
install -Dm755 "${servers[@]}" -t "$appdir/usr/lib/winc"
rm -f "$appdir/AppRun"
install -m755 release/linux/AppRun "$appdir/AppRun"
# The AppDir holds servers for two architectures, so appimagetool cannot infer the architecture of
# the AppImage from the files in it and needs it named.
ARCH="$machine" APPIMAGE_EXTRACT_AND_RUN=1 "$tools/appimagetool.AppImage" --appimage-extract-and-run \
  --runtime-file "$tools/runtime" "$appdir" "$bundle/appimage/$stem.AppImage"
