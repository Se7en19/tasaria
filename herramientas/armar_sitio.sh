#!/bin/sh
# Arma la página (web/, Next.js) y la documentación (docs-sitio/, Astro) en dist/sitio. No publica nada.
# TASARIA_SITIO=https://dominio pone la dirección en los vínculos canónicos y las vistas previas.
set -eu
cd "$(dirname "$0")/.."
export TASARIA_SITIO="${TASARIA_SITIO:-http://127.0.0.1:4400}"
node herramientas/prueba_cuenta.mjs
(cd docs-sitio && { [ -d node_modules ] || npm ci; } && ASTRO_TELEMETRY_DISABLED=1 npm run build)
(cd web && { [ -d node_modules ] || npm ci; } && NEXT_TELEMETRY_DISABLED=1 npm run build)
sitio=dist/sitio
rm -rf "$sitio"
mkdir -p "$sitio/documentacion" "$sitio/descargas"
cp -r web/out/. "$sitio/"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
printf 'User-agent: *\nAllow: /\nSitemap: %s/documentacion/sitemap-index.xml\n' "$TASARIA_SITIO" > "$sitio/robots.txt"
cp -r docs-sitio/dist/. "$sitio/documentacion/"
cp recursos/LICENCIAS.txt "$sitio/licencias.txt"
# Sin alguna descarga, el botón daría error: mejor no armar el sitio.
cp "dist/linux/tasaria-$version-linux-x86_64.tar.gz" "$sitio/descargas/"
cp "dist/windows/Tasaria-Setup-$version.exe" "$sitio/descargas/"
