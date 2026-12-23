#!/bin/sh
# Publica el sitio ya armado en AWS Amplify. Sube solo dist/sitio, nunca el código.
# Uso: TASARIA_SITIO=https://dominio herramientas/publicar.sh [preview|production]
# Antes: aws login
set -eu
cd "$(dirname "$0")/.."
entorno="${1:-preview}"
: "${TASARIA_SITIO:?Falta TASARIA_SITIO con la dirección pública del sitio}"
case "$entorno" in preview|production) ;; *) echo "Entorno desconocido: $entorno" >&2; exit 2 ;; esac
# El CLI puede estar en ~/.local/bin.
PATH="$HOME/.local/bin:$PATH"
aws sts get-caller-identity > /dev/null
export AWS_AMPLIFY_TELEMETRY=0
herramientas/armar_sitio.sh
exec aws amplifygen3 deploy --prebuilt dist/sitio --env "$entorno"
