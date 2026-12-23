#!/bin/sh
# Genera recursos/LICENCIAS.txt, que acompaña a cada descarga. Córrelo si cambian las dependencias.
# Necesita: cargo install cargo-about --features cli
set -eu
cd "$(dirname "$0")/.."
salida=recursos/LICENCIAS.txt
cargo about generate -c herramientas/about.toml herramientas/about.hbs -o "$salida"
raya() { printf '\n================================================================================\n%s\n\n' "$1" >> "$salida"; }
raya "Slint (Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0)"
echo "Copyright © SixtyFPS GmbH. Texto: https://slint.dev/terms-and-conditions#royalty-free" >> "$salida"
raya "Tipografía Inter (OFL-1.1)"; cat ui/fonts/OFL-Inter.txt >> "$salida"
raya "Tipografía IBM Plex Mono (OFL-1.1)"; cat ui/fonts/OFL-IBMPlexMono.txt >> "$salida"
raya "Iconos Lucide"; cat ui/iconos/LICENSE >> "$salida"
echo "Listo: $salida"
