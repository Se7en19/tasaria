#!/bin/sh
# Compila Tasaria para Linux y arma dist/linux/tasaria-x.y.z-linux-x86_64.tar.gz. La versión sale de Cargo.toml.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
# La opción quita la ruta de la carpeta personal del programa.
RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --target-dir target/dist
nombre="tasaria-$version"
rm -rf dist/linux
mkdir -p "dist/linux/$nombre"
install -m755 target/dist/release/tasaria "dist/linux/$nombre/tasaria"
install -m755 herramientas/instalar_linux.sh "dist/linux/$nombre/instalar.sh"
install -m644 docs/marca/icono-app.svg "dist/linux/$nombre/tasaria.svg"
install -m644 LICENSE NOTICE recursos/LICENCIAS.txt "dist/linux/$nombre/"
tar -C dist/linux --owner=0 --group=0 --numeric-owner -czf "dist/linux/$nombre-linux-x86_64.tar.gz" "$nombre"
rm -r "dist/linux/$nombre"
echo "Listo: dist/linux/$nombre-linux-x86_64.tar.gz"
