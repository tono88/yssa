#!/usr/bin/env bash
# Prepara lo necesario para compilar el juego para Nintendo Switch.
#
#   tools/switch/preparar.sh [carpeta]     (de fábrica, ~/.cache/yssa-switch)
#
# Hace falta devkitPro con `switch-dev`, `switch-mesa` y `switch-libdrm_nouveau`
# en $DEVKITPRO (o /opt/devkitpro). La imagen oficial de Docker
# `devkitpro/devkita64` los trae. Lo demás se descarga aquí: el Rust de la
# versión fijada, su biblioteca estándar y los crates que hay que retocar,
# que se dejan en la carpeta con los parches de `parches/` puestos.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd)
donde=${1:-$HOME/.cache/yssa-switch}
rust=1.100.1
export DEVKITPRO=${DEVKITPRO:-/opt/devkitpro}

[ -f "$DEVKITPRO/libnx/switch.specs" ] || { echo "falta devkitPro en $DEVKITPRO" >&2; exit 1; }
[ -f "$DEVKITPRO/portlibs/switch/lib/libEGL.a" ] || { echo "falta switch-mesa" >&2; exit 1; }
mkdir -p "$donde/crates"

# baja <crate> <versión>: lo deja sin tocar en $donde/crates/<crate>.
baja() {
    rm -rf "$donde/crates/$1"
    curl -fsSL "https://static.crates.io/crates/$1/$1-$2.crate" | tar xz -C "$donde/crates"
    mv "$donde/crates/$1-$2" "$donde/crates/$1"
}

echo '[patch.crates-io]' > "$donde/parches.toml"
for parche in "$aqui"/parches/*.diff; do
    nombre=$(basename "$parche" .diff)
    version=${nombre##*-}
    crate=${nombre%-*}
    baja "$crate" "$version"
    patch -s -p1 -d "$donde/crates/$crate" < "$parche"
    echo "$crate = { path = \"$donde/crates/$crate\" }" >> "$donde/parches.toml"
done
cp "$aqui/parches/cpal_switch.rs" "$donde/crates/cpal/src/host/switch.rs"

# La biblioteca estándar lleva su propia copia de libc: se le pone la misma.
rustup toolchain install "$rust" --profile minimal --component rust-src
rm -rf "$donde/rust"
cp -r "$(rustc "+$rust" --print sysroot)" "$donde/rust"
for libc in "$donde"/rust/lib/rustlib/src/rust/library/vendor/libc-*; do
    rm -rf "$libc/src"
    cp -r "$donde/crates/libc/src" "$libc/src"
    python3 -I - "$libc/.cargo-checksum.json" <<'PY'
import json, sys
suma = json.load(open(sys.argv[1]))
suma["files"] = {}
json.dump(suma, open(sys.argv[1], "w"))
PY
done
rustup toolchain link yssa-switch "$donde/rust"
echo "listo en $donde; ahora tools/switch/construir.sh"
