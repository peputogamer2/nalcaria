#!/bin/bash
# Compila y publica la versión que dice juego/Cargo.toml. Uso: ./publicar.sh [--solo-compilar]
set -euo pipefail
cd "$(dirname "$0")"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' juego/Cargo.toml | head -1); S=target/salida; rm -rf $S; mkdir -p $S
awk -v v="# $V" '$0==v{f=1;next} /^# /{f=0} f&&NF' NOVEDADES.md > $S/notas.md
[ -s $S/notas.md ] || { echo "Faltan las novedades de la $V en NOVEDADES.md"; exit 1; }
cargo test --release
${CARGO_WIN:-cargo-win} build --release; W=target/x86_64-pc-windows-gnu/release
cp $W/nalcaria.exe $S/Nalcaria.exe; cp $W/Nalcaria-Launcher.exe $S/
android/compilar.sh $S/Nalcaria.apk
[ "${1:-}" = --solo-compilar ] && exit 0
[ -z "$(git status --porcelain)" ] || { echo "Hay cambios sin guardar en git"; exit 1; }
git tag -f "v$V"; git push origin HEAD "v$V"
gh release create "v$V" $S/Nalcaria.exe $S/Nalcaria-Launcher.exe $S/Nalcaria.apk --title "Nalcaria $V" --notes-file $S/notas.md
