#!/usr/bin/env bash
set -euo pipefail
root=$(mktemp -d)
app="$root/DBDrawer.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create target/{x86_64,aarch64}-apple-darwin/release/dbdrawer-native -output "$app/Contents/MacOS/DBDrawer"
lipo "$app/Contents/MacOS/DBDrawer" -verify_arch arm64 x86_64
cp native/assets/icons/icon.icns native/assets/fonts/*.txt "$app/Contents/Resources/"
cp native/assets/engines/LICENSE "$app/Contents/Resources/Engines-LICENSE.txt"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.mcortes.dbdrawer.native</string>
<key>CFBundleName</key><string>DBDrawer</string>
<key>CFBundleExecutable</key><string>DBDrawer</string>
<key>CFBundleIconFile</key><string>icon.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$VERSION</string>
<key>CFBundleVersion</key><string>$VERSION</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
pkgbuild --analyze --root "$root" target/components.plist
plutil -replace 0.BundleIsRelocatable -bool false target/components.plist
pkgbuild --root "$root" --component-plist target/components.plist --install-location /Applications \
  --identifier com.mcortes.dbdrawer.native --version "$VERSION" target/DBDrawer-macos-universal.pkg
pkgutil --payload-files target/DBDrawer-macos-universal.pkg
