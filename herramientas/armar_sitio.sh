#!/bin/sh
# Arma la página y la documentación en dist/sitio. No publica nada.
# TASARIA_SITIO=https://dominio pone la dirección en los vínculos canónicos y las vistas previas.
set -eu
cd "$(dirname "$0")/.."
export TASARIA_SITIO="${TASARIA_SITIO:-http://127.0.0.1:4400}"
node herramientas/prueba_cuenta.mjs
(cd docs-sitio && { [ -d node_modules ] || npm ci; } && ASTRO_TELEMETRY_DISABLED=1 npm run build)
sitio=dist/sitio
rm -rf "$sitio"
mkdir -p "$sitio/documentacion" "$sitio/descargas"
cp -r landing/. "$sitio/"
sed -i "s#__SITIO__#$TASARIA_SITIO#g" "$sitio/index.html"
printf 'User-agent: *\nAllow: /\nSitemap: %s/documentacion/sitemap-index.xml\n' "$TASARIA_SITIO" > "$sitio/robots.txt"
cp -r docs-sitio/dist/. "$sitio/documentacion/"
for f in dist/linux/tasaria dist/windows/Tasaria.exe; do
    if [ -f "$f" ]; then cp "$f" "$sitio/descargas/"; else echo "Falta $f: su descarga no va a funcionar." >&2; fi
done
