#!/bin/sh
# Arma la página y la documentación en dist/sitio y las abre solo en este equipo.
# Uso: herramientas/ver_sitio.sh [puerto]
set -eu
cd "$(dirname "$0")/.."
puerto="${1:-4400}"
(cd docs-sitio && { [ -d node_modules ] || npm ci; } && ASTRO_TELEMETRY_DISABLED=1 npm run build)
sitio=dist/sitio
mkdir -p "$sitio/documentacion" "$sitio/descargas"
cp -r landing/. "$sitio/"
cp -r docs-sitio/dist/. "$sitio/documentacion/"
for f in dist/linux/tasaria dist/windows/Tasaria.exe; do
    if [ -f "$f" ]; then cp "$f" "$sitio/descargas/"; else echo "Falta $f: su descarga no va a funcionar." >&2; fi
done
echo "Abre http://127.0.0.1:$puerto (Ctrl+C para cerrar)"
exec python3 -m http.server "$puerto" --bind 127.0.0.1 --directory "$sitio"
