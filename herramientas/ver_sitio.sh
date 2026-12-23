#!/bin/sh
# Arma el sitio y lo abre solo en este equipo.
# Uso: herramientas/ver_sitio.sh [puerto]
set -eu
cd "$(dirname "$0")/.."
puerto="${1:-4400}"
TASARIA_SITIO="${TASARIA_SITIO:-http://127.0.0.1:$puerto}" herramientas/armar_sitio.sh
echo "Abre http://127.0.0.1:$puerto (Ctrl+C para cerrar)"
exec python3 -m http.server "$puerto" --bind 127.0.0.1 --directory dist/sitio
