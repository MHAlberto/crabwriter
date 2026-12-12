#!/usr/bin/env bash
set -euo pipefail
version=$(sed -n 's/^version="\(.*\)"/\1/p' Cargo.toml)
out="dist/CrabWriter-$version-macos-universal"
app="dist/CrabWriter.app"
res="$app/Contents/Resources"
mkdir -p "$app/Contents/MacOS" "$res" dist/CrabWriter.iconset publish
case "$(uname -m)" in
  arm64) other=x86_64-apple-darwin ;;
  x86_64) other=aarch64-apple-darwin ;;
  *) echo "Arquitectura de compilación desconocida" >&2; exit 1 ;;
esac
rustup target add "$other"
cargo build --release --locked -p crabwriter-desktop --target "$other"
lipo -create dist/crabwriter "target/$other/release/crabwriter" -output "$app/Contents/MacOS/crabwriter"
lipo "$app/Contents/MacOS/crabwriter" -verify_arch arm64 x86_64
cp README.md LICENSE assets/fonts/*.txt dist/THIRD_PARTY.txt "$res/"
for n in 16 32 128 256 512; do
  sips -z "$n" "$n" assets/brand/crabwriter.png --out "dist/CrabWriter.iconset/icon_${n}x$n.png" >/dev/null
  sips -z "$((2*n))" "$((2*n))" assets/brand/crabwriter.png --out "dist/CrabWriter.iconset/icon_${n}x$n@2x.png" >/dev/null
done
iconutil -c icns dist/CrabWriter.iconset -o "$res/CrabWriter.icns"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.mhalberto.crabwriter</string>
<key>CFBundleName</key><string>CrabWriter</string>
<key>CFBundleExecutable</key><string>crabwriter</string>
<key>CFBundleIconFile</key><string>CrabWriter</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>$GITHUB_RUN_NUMBER</string>
<key>CFBundleShortVersionString</key><string>${version%%-*}</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
pkgbuild --component "$app" --install-location /Applications --identifier com.mhalberto.crabwriter --version "${version%%-*}" "$out.pkg"
pkgutil --payload-files "$out.pkg" > dist/payload.txt
grep 'Contents/MacOS/crabwriter' dist/payload.txt
mkdir -p dist/image
ditto "$app" dist/image/CrabWriter.app
ln -s /Applications dist/image/Applications
hdiutil create -ov -format UDZO -volname CrabWriter -srcfolder dist/image "$out.dmg"
hdiutil verify "$out.dmg"
export CRABWRITER_INSTALLER_SHA256
CRABWRITER_INSTALLER_SHA256=$(shasum -a 256 "$out.pkg"|cut -d' ' -f1)
cargo build -p xtask --release --locked --bin descargar
cargo build -p xtask --release --locked --bin descargar --target "$other"
lipo -create target/release/descargar "target/$other/release/descargar" -output dist/Descargar.command
lipo dist/Descargar.command -verify_arch arm64 x86_64
codesign --force --sign - dist/Descargar.command
ditto -ck --keepParent dist/Descargar.command "$out-descargador.zip"
cp "$out.pkg" "$out.dmg" "$out-descargador.zip" publish/
