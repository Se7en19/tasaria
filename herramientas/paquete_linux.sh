#!/bin/sh
# Compila Tasaria para Linux y arma dist/linux/tasaria-x.y.z-linux-x86_64.tar.gz. La versión sale de Cargo.toml.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
# Compila en un contenedor con Ubuntu 22.04: el programa abre con su glibc (2.35) y con las posteriores,
# no solo con la del equipo que lo compila. Dentro, las rutas son /tasaria, sin la carpeta personal.
printf '%s\n' \
    'FROM rust:1.100-bookworm AS rust' \
    'FROM ubuntu:22.04' \
    'RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates gcc libc6-dev pkg-config libfontconfig1-dev' \
    'COPY --from=rust /usr/local/rustup /usr/local/rustup' \
    'COPY --from=rust /usr/local/cargo /usr/local/cargo' \
    'ENV RUSTUP_HOME=/usr/local/rustup PATH=/usr/local/cargo/bin:/usr/sbin:/usr/bin:/sbin:/bin' \
    | docker build -q -t tasaria-linux - > /dev/null
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/tasaria" -w /tasaria -e CARGO_HOME=/tasaria/target/jammy/cargo \
    tasaria-linux cargo build --release --locked --target-dir target/jammy
nombre="tasaria-$version"
rm -rf dist/linux
mkdir -p "dist/linux/$nombre"
install -m755 target/jammy/release/tasaria "dist/linux/$nombre/tasaria"
install -m755 herramientas/instalar_linux.sh "dist/linux/$nombre/instalar.sh"
install -m644 docs/marca/icono-app.svg "dist/linux/$nombre/tasaria.svg"
install -m644 LICENSE NOTICE recursos/LICENCIAS.txt "dist/linux/$nombre/"
tar -C dist/linux --owner=0 --group=0 --numeric-owner -czf "dist/linux/$nombre-linux-x86_64.tar.gz" "$nombre"
rm -r "dist/linux/$nombre"
echo "Listo: dist/linux/$nombre-linux-x86_64.tar.gz"
