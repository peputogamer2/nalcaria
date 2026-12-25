#!/bin/bash
# Traduce las opciones estilo clang que manda rustc y enlaza con lld contra librerías de sistema vacías.
a=(); for x in "$@"; do case "$x" in -Wl,*) IFS=, read -ra p <<<"${x#-Wl,}"; a+=("${p[@]}");; -march=*|-mthumb|-marm|-m64|-nodefaultlibs|-nostartfiles|--target=*|-pie|-no-pie|-static-pie|-lgcc|-lunwind|-lgcc_s) ;; *) a+=("$x");; esac; done
exec ld.lld-18 "${a[@]}" -L"$ANDROID_STUBS" -z max-page-size=16384 --hash-style=both --build-id --no-undefined
