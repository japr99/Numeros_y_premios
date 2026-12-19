#!/bin/sh
# Crea dist/GeneradorNumerosPremios-<version>.dmg con la app y un acceso
# directo a Aplicaciones. El número de versión se lee de Cargo.toml (fuente
# única), de modo que el DMG lleva siempre la versión actual.
# Usa hdiutil (create-dmg no hace falta).
set -euo pipefail

cd "$(dirname "$0")"

APP="Generador de Numeros Premios.app"
DIST="dist"

if [ ! -d "$APP" ]; then
    echo "No existe $APP — ejecuta antes ./build_app.sh"
    exit 1
fi

# Versión mayor.minor de Cargo.toml (p.ej. 1.1.0 -> 1.1).
VERSION=$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"([0-9]+\.[0-9]+).*/\1/')
if [ -z "$VERSION" ]; then
    echo "No se pudo leer la versión de Cargo.toml"
    exit 1
fi
DMG="$DIST/GeneradorNumerosPremios-$VERSION.dmg"

echo "==> Versión: $VERSION"
echo "==> Preparando carpeta de staged"
rm -rf "$DIST/dmg"
mkdir -p "$DIST/dmg"
cp -R "$APP" "$DIST/dmg/"
ln -s /Applications "$DIST/dmg/Applications"

echo "==> Creando $DMG"
rm -f "$DMG"
hdiutil create -ov \
    -volname "Generador de Numeros Premios" \
    -srcfolder "$DIST/dmg" \
    -format UDZO \
    "$DMG"

echo ""
echo "Listo: $DMG"