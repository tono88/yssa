#!/usr/bin/env bash
# Compila la demo para Nintendo Switch y deja `yssa.nro`.
#
#   tools/switch/construir.sh [carpeta de salida]     (de fábrica, target/switch)
#
# Antes, una vez, tools/switch/preparar.sh.
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd)
raiz=$(cd "$aqui/../.." && pwd)
donde=${YSSA_SWITCH:-$HOME/.cache/yssa-switch}
salida=${1:-$raiz/target/switch}
export DEVKITPRO=${DEVKITPRO:-/opt/devkitpro}
export PATH=$DEVKITPRO/devkitA64/bin:$DEVKITPRO/tools/bin:$PATH
export RUSTUP_TOOLCHAIN=yssa-switch RUSTC_BOOTSTRAP=1 CARGO_UNSTABLE_JSON_TARGET_SPEC=true
export CC_aarch64_nintendo_switch=aarch64-none-elf-gcc
export AR_aarch64_nintendo_switch=aarch64-none-elf-ar
maquina="-march=armv8-a+crc+crypto -mtune=cortex-a57 -mtp=soft -ffunction-sections -D__SWITCH__ -I$DEVKITPRO/libnx/include"
export CFLAGS_aarch64_nintendo_switch="$maquina -fPIC -ftls-model=local-exec"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$donde/target}
mkdir -p "$salida"
"$aqui/medidas.py" "$donde"

# shellcheck disable=SC2086
aarch64-none-elf-gcc -O2 -Wall -Werror $maquina -fPIE -c "$aqui/puente/puente.c" -o "$salida/puente.o"

# Los parches cambian Cargo.lock; el del repositorio se deja como está.
cerradura=$(mktemp)
cp "$raiz/Cargo.lock" "$cerradura"
trap 'cp "$cerradura" "$raiz/Cargo.lock"; rm -f "$cerradura"' EXIT
cd "$raiz"
# El puente y libnx van por delante de la libc, que trae otra `fcntl`.
cargo rustc -p yssa_game --bin yssa --release \
    --config "$donde/parches.toml" -Zbuild-std=std,panic_abort \
    --target "$aqui/aarch64-nintendo-switch.json" -- \
    -Z pre-link-args="$salida/puente.o -Wl,-u,fcntl -L$DEVKITPRO/libnx/lib -lnx" \
    -C link-args="-L$DEVKITPRO/portlibs/switch/lib \
-Wl,--start-group -lEGL -lGLESv2 -lglapi -ldrm_nouveau -lstdc++ -lnx -lm -lc -lgcc -Wl,--end-group"

# Nada puede llevar otra libc que la retocada: compila, y falla en la consola.
if find "$CARGO_TARGET_DIR/aarch64-nintendo-switch" -path '*libc*' -name '*.d' \
    -exec grep -l 'registry/src.*newlib/horizon' {} + | grep .; then
    echo "eso se compiló con la libc sin parches: repite preparar.sh" >&2
    exit 1
fi

elf=$CARGO_TARGET_DIR/aarch64-nintendo-switch/release/yssa.elf
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
aarch64-none-elf-strip -o "$salida/yssa.elf" "$elf"
nacptool --create "¿Y si fuéramos árboles? (demo)" "Tecnodyne" "$version" "$salida/yssa.nacp"
rm -rf "$salida/romfs"
mkdir -p "$salida/romfs"
cp -r assets "$salida/romfs/assets"
# Lo que lee el equipo y no el juego.
find "$salida/romfs" \( -name '*.md' -o -name '*.svg' -o -name '*.kra' \) -delete
elf2nro "$salida/yssa.elf" "$salida/yssa.nro" \
    --nacp="$salida/yssa.nacp" --icon="$aqui/icono.jpg" --romfsdir="$salida/romfs"
rm -rf "$salida/romfs"
ls -l "$salida/yssa.nro"
