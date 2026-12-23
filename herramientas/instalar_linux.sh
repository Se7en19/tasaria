#!/bin/sh
# Instala Tasaria para la persona actual, sin sudo.
# En el paquete descargado usa el programa incluido. En el código fuente lo compila.
set -eu
cd "$(dirname "$0")"
if [ -f tasaria ]; then
    programa=tasaria
    icono=tasaria.svg
else
    cd ..
    cargo build --release
    programa=target/release/tasaria
    icono=docs/marca/icono-app.svg
fi
bin="$HOME/.local/bin"
datos="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 "$programa" "$bin/tasaria"
install -Dm644 "$icono" "$datos/icons/hicolor/scalable/apps/tasaria.svg"
mkdir -p "$datos/applications"
cat > "$datos/applications/tasaria.desktop" <<FIN
[Desktop Entry]
Type=Application
Name=Tasaria
GenericName=Contribuciones de comercio exterior
Comment=Calcula contribuciones de importación en tu equipo
Exec="$bin/tasaria"
Icon=tasaria
Terminal=false
Categories=Office;Finance;
Keywords=pedimento;aduana;IGI;IVA;DTA;fracción;tarifa;importación;
StartupWMClass=tasaria
FIN
update-desktop-database "$datos/applications" 2>/dev/null || true
gtk-update-icon-cache -q -t "$datos/icons/hicolor" 2>/dev/null || true
echo "Listo: busca Tasaria en el menú de aplicaciones."
