#!/bin/bash
# Arma Nalcaria.apk sin Android Studio ni NDK. Uso: android/compilar.sh [salida.apk]
# Requiere: rustc 1.97 con su código fuente, lld-18, aarch64-linux-gnu-gcc, aapt, zipalign, apksigner, keytool, javac y dalvik-exchange (dx).
# La llave de firma vive fuera del repo; hay que conservarla para poder publicar actualizaciones.
set -euo pipefail
cd "$(dirname "$0")/.."
RAIZ=$PWD; MOTOR=${PUELCHE:-$RAIZ/../puelche/motor}; SALIDA=${1:-$RAIZ/target/Nalcaria.apk}; T=$RAIZ/target/apk; LLAVE=${NALCARIA_LLAVE:-$HOME/.nalcaria/llave.jks}; CLAVE_ARCHIVO=${NALCARIA_CLAVE:-$HOME/.nalcaria/clave}
export PATH=/usr/lib/rust-1.97/bin:$PATH RUSTC_BOOTSTRAP=1
rm -rf "$T"; mkdir -p "$T"
stubs() { # librerías vacías con los símbolos que ofrece Android; las de verdad están en el celular
  local d=$1; shift; mkdir -p "$d"
  for l in c m dl log android EGL; do
    sed -n "s/^$l: //p" android/simbolos.txt | tr ' ' '\n' | sed '/^$/d;s/.*/.globl &\n&:/' > "$d/$l.s"; echo ".section .note.GNU-stack,\"\",%progbits" >> "$d/$l.s"
    "$@" -shared -nostdlib -Wl,-soname,lib$l.so -o "$d/lib$l.so" "$d/$l.s"
  done
}
compilar() { # objetivo, variable de cargo, abi
  ANDROID_STUBS=$T/stubs-$3 env "CARGO_TARGET_$2_LINKER=$RAIZ/android/enlazar.sh" cargo build --release -p nalcaria --lib -Zbuild-std=std,panic_abort --target $1
  mkdir -p "$T/raiz/lib/$3"; cp target/$1/release/libjuego_nalcaria.so "$T/raiz/lib/$3/"
  # el cargador es lo único fijo del APK: el resto se actualiza desde el juego
  $4 -O2 -fPIC -ffreestanding -fno-builtin -fno-stack-protector -fvisibility=hidden -Wno-attributes -DVERSION="\"$VERSION\"" -c -o "$T/cargador-$3.o" android/cargador.c
  ANDROID_STUBS=$T/stubs-$3 android/enlazar.sh -shared -soname libnalcaria.so -s -o "$T/raiz/lib/$3/libnalcaria.so" "$T/cargador-$3.o" -lc -ldl -llog
}
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' juego/Cargo.toml | head -1); IFS=. read -r A B C <<< "$VERSION"; CODIGO=$((A * 10000 + B * 100 + C))
ABIS=${ABIS:-"arm64-v8a armeabi-v7a"}
for a in $ABIS; do case $a in
  arm64-v8a) stubs "$T/stubs-$a" aarch64-linux-gnu-gcc; compilar aarch64-linux-android AARCH64_LINUX_ANDROID $a aarch64-linux-gnu-gcc;;
  armeabi-v7a) stubs "$T/stubs-$a" arm-linux-gnueabihf-gcc; compilar armv7-linux-androideabi ARMV7_LINUX_ANDROIDEABI $a "arm-linux-gnueabihf-gcc -mfloat-abi=softfp";;
  x86_64) stubs "$T/stubs-$a" gcc; compilar x86_64-linux-android X86_64_LINUX_ANDROID $a gcc;;
esac; done
[ -n "${SOLO_LIB:-}" ] && exit 0
JAR=${ANDROID_JAR:-/usr/lib/android-sdk/platforms/android-23/android.jar}
mkdir -p "$T/java"; javac -nowarn -encoding UTF-8 -source 8 -target 8 -bootclasspath "$JAR" -d "$T/java" "$MOTOR"/android/puelche/*.java 2> "$T/javac.txt" || { cat "$T/javac.txt"; exit 1; }
dalvik-exchange --dex --output="$T/raiz/classes.dex" "$T/java" 2> "$T/dex.txt" || { cat "$T/dex.txt"; exit 1; }
aapt package -f -M android/AndroidManifest.xml --version-code $CODIGO --version-name "$VERSION" -S android/res -I "$JAR" -F "$T/base.apk"
(cd "$T/raiz" && zip -q -9 -r "$T/base.apk" lib classes.dex)
zipalign -f 4 "$T/base.apk" "$T/alineado.apk"
if [ ! -f "$LLAVE" ]; then
  mkdir -p "$(dirname "$LLAVE")"; head -c 24 /dev/urandom | base64 | tr -d '/+=' > "$CLAVE_ARCHIVO"; chmod 600 "$CLAVE_ARCHIVO"
  keytool -genkeypair -keystore "$LLAVE" -alias nalcaria -keyalg RSA -keysize 3072 -validity 12000 -storepass:file "$CLAVE_ARCHIVO" -keypass:file "$CLAVE_ARCHIVO" -dname "CN=Nalcaria" 2>/dev/null
fi
apksigner sign --ks "$LLAVE" --ks-key-alias nalcaria --ks-pass "file:$CLAVE_ARCHIVO" --out "$SALIDA" "$T/alineado.apk"
rm -f "$SALIDA.idsig"; apksigner verify --min-sdk-version 26 "$SALIDA"; ls -la "$SALIDA"
