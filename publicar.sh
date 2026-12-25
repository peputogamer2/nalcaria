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
git push origin HEAD
R=$(mktemp -d); trap 'git worktree remove --force "$R/v"; rm -rf "$R"' EXIT
git fetch -q origin versiones && git worktree add -q -B versiones "$R/v" origin/versiones
python3 android/agregar_version.py "$R/v" "$V" $S
cd "$R/v"; git add -A; git commit -qm "Nalcaria $V"; git push origin versiones
