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

# La biblioteca estándar fija su propia libc, y esa no conoce la consola: con
# ella lee mal el tamaño de los archivos y no abre ninguno. Se le quita el
# origen fijo para que use la de aquí, como el resto del juego.
rustup toolchain install "$rust" --profile minimal --component rust-src
rm -rf "$donde/rust"
cp -r "$(rustc "+$rust" --print sysroot)" "$donde/rust"
python3 -I - "$donde/rust/lib/rustlib/src/rust/library/Cargo.lock" <<'PY'
import re, sys
texto = open(sys.argv[1]).read()
suelta, veces = re.subn(
    r'(name = "libc"\nversion = "[^"]+"\n)source = .*\nchecksum = .*\n', r"\1", texto
)
assert veces == 1, "la libc de la biblioteca estándar no está donde se esperaba"
open(sys.argv[1], "w").write(suelta)
PY
rustup toolchain link yssa-switch "$donde/rust"
# Lo compilado con otra libc no vale.
rm -rf "$donde/target"
echo "listo en $donde; ahora tools/switch/construir.sh"
