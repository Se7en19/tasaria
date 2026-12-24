#!/bin/sh
# Compila Tasaria para Windows y arma dist/windows/Tasaria-Setup-x.y.z.exe. La versión sale de Cargo.toml.
# Necesita rustup, cargo-zigbuild, zig, LLVM, rsvg-convert, ImageMagick y NSIS. Sin NSIS usa Docker.
# TASARIA_EXE=ruta usa un ejecutable ya compilado.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
exe="${TASARIA_EXE:-}"
if [ -z "$exe" ]; then
    RUSTFLAGS="--remap-path-prefix=$HOME=/build" CROSS_COMPILE=llvm- cargo zigbuild --release --target x86_64-pc-windows-gnu
    exe="${CARGO_TARGET_DIR:-target}/x86_64-pc-windows-gnu/release/tasaria.exe"
fi
mkdir -p dist/windows/imagenes
# ImageMagick 7 se llama magick; el 6 de Ubuntu, convert.
magick=$(command -v magick || command -v convert)
cp "$exe" dist/windows/Tasaria.exe
for i in lateral cabecera; do
    # Al doble de tamaño, para pantallas de alta densidad.
    rsvg-convert -z 2 "recursos/instalador/$i.svg" | "$magick" - -alpha off -type TrueColor "BMP3:dist/windows/imagenes/$i.bmp"
done
salida="Tasaria-Setup-$version.exe"
rm -f dist/windows/Tasaria-Setup-*.exe
opciones="-V2 -WX -INPUTCHARSET UTF8 -DVERSION=$version -DEXE=../../dist/windows/Tasaria.exe -DIMAGENES=../../dist/windows/imagenes -DSALIDA=../../dist/windows/$salida"
if command -v makensis > /dev/null; then
    makensis $opciones recursos/instalador/tasaria.nsi
else
    printf 'FROM debian:stable-slim\nRUN apt-get update && apt-get install -y --no-install-recommends nsis\n' | docker build -q -t tasaria-nsis - > /dev/null
    docker run --rm --network none --user "$(id -u):$(id -g)" -v "$PWD:/tasaria" -w /tasaria tasaria-nsis makensis $opciones recursos/instalador/tasaria.nsi
fi
rm -r dist/windows/imagenes
echo "Listo: dist/windows/$salida"
