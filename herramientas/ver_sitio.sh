#!/bin/sh
# Arma la página y la documentación en dist/sitio y las abre solo en este equipo.
# Uso: herramientas/ver_sitio.sh [puerto]
# TASARIA_SITIO=https://dominio cambia la dirección de los vínculos canónicos y las vistas previas.
set -eu
cd "$(dirname "$0")/.."
puerto="${1:-4400}"
export TASARIA_SITIO="${TASARIA_SITIO:-http://127.0.0.1:$puerto}"
node herramientas/prueba_cuenta.mjs
(cd docs-sitio && { [ -d node_modules ] || npm ci; } && ASTRO_TELEMETRY_DISABLED=1 npm run build)
sitio=dist/sitio
rm -rf "$sitio/documentacion"
mkdir -p "$sitio/documentacion" "$sitio/descargas"
cp -r landing/. "$sitio/"
sed -i "s#__SITIO__#$TASARIA_SITIO#g" "$sitio/index.html"
printf 'User-agent: *\nAllow: /\nSitemap: %s/documentacion/sitemap-index.xml\n' "$TASARIA_SITIO" > "$sitio/robots.txt"
cp -r docs-sitio/dist/. "$sitio/documentacion/"
for f in dist/linux/tasaria dist/windows/Tasaria.exe; do
    if [ -f "$f" ]; then cp "$f" "$sitio/descargas/"; else echo "Falta $f: su descarga no va a funcionar." >&2; fi
done
echo "Abre http://127.0.0.1:$puerto (Ctrl+C para cerrar)"
exec python3 -m http.server "$puerto" --bind 127.0.0.1 --directory "$sitio"
