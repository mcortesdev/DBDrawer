#!/usr/bin/env bash
set -euo pipefail
root=$(mktemp -d)
mkdir -p "$root/DEBIAN" "$root/usr/share/applications"
install -Dm755 target/release/dbdrawer-native "$root/usr/bin/dbdrawer-native"
install -Dm644 native/assets/icons/128x128.png "$root/usr/share/icons/hicolor/128x128/apps/dbdrawer-native.png"
install -Dm644 native/assets/fonts/*.txt -t "$root/usr/share/doc/dbdrawer-native"
install -Dm644 native/assets/engines/LICENSE "$root/usr/share/doc/dbdrawer-native/Engines-LICENSE.txt"
cat > "$root/DEBIAN/control" <<EOF
Package: dbdrawer-native
Version: $VERSION
Architecture: amd64
Maintainer: DBDrawer <noreply@github.com>
Depends: libc6 (>= 2.39), libgcc-s1, libssl3t64, libgl1, libegl1, libx11-6, libxkbcommon0, libwayland-client0, xdg-utils
Recommends: pkexec, xdg-desktop-portal
Description: Editor visual de esquemas de bases de datos
EOF
cat > "$root/usr/share/applications/dbdrawer-native.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=DBDrawer
Exec=/usr/bin/dbdrawer-native
Icon=dbdrawer-native
Terminal=false
Categories=Development;Database;
EOF
dpkg-deb --root-owner-group --build "$root" target/DBDrawer-linux-amd64.deb
dpkg-deb --info target/DBDrawer-linux-amd64.deb
