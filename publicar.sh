#!/bin/bash
# Compila y publica la versión que dice juego/Cargo.toml. Uso: ./publicar.sh [--solo-compilar]
set -euo pipefail
cd "$(dirname "$0")"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' juego/Cargo.toml | head -1); S=target/salida; rm -rf $S; mkdir -p $S
awk -v v="# $V" '$0==v{f=1;next} /^# /{f=0} f&&NF' NOVEDADES.md > $S/notas.md
[ -s $S/notas.md ] || { echo "Faltan las novedades de la $V en NOVEDADES.md"; exit 1; }
cargo test --release
${CARGO_WIN:-cargo-win} build --release; W=target/x86_64-pc-windows-gnu/release
cp $W/nalcaria.exe $S/Nalcaria.exe; cp $W/Nalcaria-Launcher.exe $S/; cp $W/Nalcaria-Servidor.exe $S/
# servidor para Linux, sin depender de nada instalado en el equipo
RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --target x86_64-unknown-linux-gnu -p anfitrion; cp target/x86_64-unknown-linux-gnu/release/Nalcaria-Servidor $S/Nalcaria-Servidor-linux
android/compilar.sh $S/Nalcaria.apk
# «b1» es la forma en que el cargador y el código Java del APK hablan con el juego; si cambian, sube el número y se pedirá el APK completo
cp target/apk/raiz/lib/arm64-v8a/libjuego_nalcaria.so $S/juego-arm64-b1.so; cp target/apk/raiz/lib/armeabi-v7a/libjuego_nalcaria.so $S/juego-armv7-b1.so
[ "${1:-}" = --solo-compilar ] && exit 0
[ -z "$(git status --porcelain)" ] || { echo "Hay cambios sin guardar en git"; exit 1; }
git push origin HEAD
R=$(mktemp -d); trap 'git worktree remove --force "$R/v"; rm -rf "$R"' EXIT
git fetch -q origin versiones && git worktree add -q -B versiones "$R/v" origin/versiones
python3 android/agregar_version.py "$R/v" "$V" $S
cd "$R/v"; git add -A; git commit -qm "Nalcaria $V"; git push origin versiones
