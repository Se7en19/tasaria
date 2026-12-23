#!/bin/sh
# Publica la versión de Cargo.toml como release de GitHub, con su etiqueta, sus notas y sus archivos.
# Antes: CHANGELOG.md con su sección, paquete_linux.sh, instalador_windows.sh, commit y push.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
etiqueta="v$version"
error() { echo "$1" >&2; exit 1; }
[ -z "$(git status --porcelain)" ] || error "Hay cambios sin commit."
git fetch -q origin main --tags
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || error "main no está igual que en GitHub. Haz push primero."
! git rev-parse -q --verify "refs/tags/$etiqueta" > /dev/null || error "$etiqueta ya existe. Sube la versión en Cargo.toml."
notas=$(awk -v v="## [$version]" 'index($0, v) == 1 { si = 1; next } /^## / { si = 0 } si' CHANGELOG.md)
[ -n "$notas" ] || error "CHANGELOG.md no tiene la sección $version."
linux="dist/linux/tasaria-$version-linux-x86_64.tar.gz"
windows="dist/windows/Tasaria-Setup-$version.exe"
for f in "$linux" "$windows"; do
    [ -f "$f" ] || error "Falta $f."
    [ -z "$(find Cargo.toml Cargo.lock build.rs src ui datos recursos -type f -newer "$f" | head -1)" ] || error "$f es anterior al código. Compílalo otra vez."
done
sumas=$(mktemp -d)
trap 'rm -r "$sumas"' EXIT
(cd dist/linux && sha256sum "${linux##*/}"; cd ../windows && sha256sum "${windows##*/}") > "$sumas/SHA256SUMS"
git tag -a "$etiqueta" -m "Tasaria $version"
git push -q origin "$etiqueta"
gh release create "$etiqueta" --verify-tag --latest --title "Tasaria $version" --notes "$notas" "$linux" "$windows" "$sumas/SHA256SUMS"
