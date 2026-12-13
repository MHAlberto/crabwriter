#!/usr/bin/env bash
set -euo pipefail
version=$(sed -n 's/^version="\(.*\)"/\1/p' Cargo.toml)
out="dist/CrabWriter-$version-linux-x86_64"
debversion=$(printf '%s' "$version" | tr '-' '~')
pkg=$(mktemp -d)
chmod 755 "$pkg"
install -Dm755 dist/crabwriter "$pkg/usr/bin/crabwriter"
install -Dm644 assets/brand/icon.png "$pkg/usr/share/icons/hicolor/256x256/apps/crabwriter.png"
mkdir -p "$pkg/DEBIAN" "$pkg/usr/share/doc/crabwriter" "$pkg/usr/share/applications"
cp README.md LICENSE assets/fonts/*.txt dist/THIRD_PARTY.txt "$pkg/usr/share/doc/crabwriter/"
cat > "$pkg/usr/share/applications/crabwriter.desktop" <<'ENTRY'
[Desktop Entry]
Type=Application
Name=CrabWriter
Comment=Escritura y organización de manuscritos
Icon=crabwriter
Exec=crabwriter %f
MimeType=application/x-crabwriter;
Terminal=false
Categories=Office;WordProcessor;
ENTRY
mkdir -p "$pkg/usr/share/mime/packages"
cat > "$pkg/usr/share/mime/packages/crabwriter.xml" <<'MIME'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-crabwriter">
    <comment>Proyecto de CrabWriter</comment>
    <glob pattern="*.cw"/>
  </mime-type>
</mime-info>
MIME
cat > "$pkg/DEBIAN/control" <<EOF
Package: crabwriter
Version: $debversion
Section: editors
Priority: optional
Architecture: amd64
Maintainer: M. H. Alberto <178853318+MHAlberto@users.noreply.github.com>
Depends: libc6 (>= 2.39), libgcc-s1, libgl1, libxkbcommon0, libwayland-client0, libx11-6, libxcb1, libxkbcommon-x11-0
Recommends: xdg-desktop-portal, curl, xdg-utils
Description: Editor local de escritura y desarrollo literario
 Organiza manuscritos .cw y revisa la ortografía en español de México.
 Incluye modos de concentración, estadísticas y exportación sin conexión.
EOF
dpkg-deb --root-owner-group --build "$pkg" "$out.deb"
dpkg-deb --info "$out.deb"
sudo apt-get install -y "./$out.deb"
cmp dist/crabwriter /usr/bin/crabwriter
CRABWRITER_INSTALLER_SHA256=$(sha256sum "$out.deb"|cut -d' ' -f1) cargo build -p xtask --release --locked --bin descargar
tar -czf "$out-descargador.tar.gz" -C target/release descargar
mkdir -p publish
cp "$out.deb" "$out.zip" "$out-descargador.tar.gz" publish/
