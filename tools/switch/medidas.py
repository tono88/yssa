#!/usr/bin/env python3
"""Compara las medidas de la libc de Rust con las de devkitA64.

    tools/switch/medidas.py [carpeta de preparar.sh]

Rust copia a mano las estructuras y los números de C. Si uno no coincide,
compila igual y falla solo en la consola: con `st_size` ocho bytes más allá,
el tamaño de cada archivo es su fecha y no se lee ninguno. `construir.sh` lo
pasa antes de compilar. Solo mira lo que el juego usa; la red, no.
"""

import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DKP = os.environ.get("DEVKITPRO", "/opt/devkitpro")
AQUI = Path(__file__).resolve().parent
DONDE = Path(sys.argv[1] if len(sys.argv) > 1 else Path.home() / ".cache/yssa-switch")

ESTRUCTURAS = {
    "stat": "st_dev st_ino st_mode st_nlink st_uid st_gid st_rdev st_size "
    "st_atim st_mtim st_ctim st_blksize st_blocks",
    "dirent": "d_ino d_type d_name",
    "timespec": "tv_sec tv_nsec",
    "timeval": "tv_sec tv_usec",
}
TIPOS = "time_t clockid_t mode_t off_t ino_t dev_t nlink_t size_t pthread_t pthread_key_t"
# De estos solo importa que quepan: Rust les puede dar sitio de más.
QUE_QUEPAN = (
    "pthread_attr_t pthread_mutex_t pthread_mutexattr_t pthread_cond_t "
    "pthread_condattr_t pthread_rwlock_t"
)
NUMEROS = """
O_RDONLY O_WRONLY O_RDWR O_CREAT O_EXCL O_TRUNC O_APPEND O_NONBLOCK O_CLOEXEC
S_IFMT S_IFREG S_IFDIR S_IFLNK DT_REG DT_DIR SEEK_SET SEEK_CUR SEEK_END
F_GETFD F_SETFD F_GETFL F_SETFL FD_CLOEXEC CLOCK_REALTIME CLOCK_MONOTONIC
EPERM ENOENT EINTR EIO EBADF EAGAIN ENOMEM EACCES EBUSY EEXIST ENOTDIR EISDIR
EINVAL ENFILE EMFILE EFBIG ENOSPC ESPIPE EROFS EPIPE ENAMETOOLONG ENOTEMPTY
ENOSYS ETIMEDOUT ENOTSUP EDEADLK
""".split()
CABECERAS = "errno fcntl sys/stat sys/types dirent pthread time sys/time unistd".split()


def corre(orden, **mas):
    r = subprocess.run(orden, capture_output=True, text=True, **mas)
    if r.returncode:
        sys.exit(r.stderr[-3000:])


def main():
    # Nombre, en C, en Rust.
    casos = [(n, n, f"libc::{n} as i64") for n in NUMEROS]
    for e, campos in ESTRUCTURAS.items():
        casos.append((e, f"sizeof(struct {e})", f"size_of::<libc::{e}>() as i64"))
        for c in campos.split():
            en_c = f"__builtin_offsetof(struct {e}, {c})"
            casos.append((f"{e}.{c}", en_c, f"offset_of!(libc::{e}, {c}) as i64"))
    for t in (TIPOS + " " + QUE_QUEPAN).split():
        casos.append((t, f"sizeof({t})", f"size_of::<libc::{t}>() as i64"))

    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        # C calcula sus medidas y Rust las comprueba al compilar.
        (d / "m.c").write_text(
            "".join(f"#include <{c}.h>\n" for c in CABECERAS)
            + "".join(f"const long v{i} = {c[1]};\n" for i, c in enumerate(casos))
        )
        gcc = f"{DKP}/devkitA64/bin/aarch64-none-elf-gcc"
        orden = [gcc, "-D__SWITCH__", f"-I{DKP}/libnx/include", "-mtp=soft", "-S", "-o"]
        corre([*orden, str(d / "m.s"), str(d / "m.c")])
        ensamblado = (d / "m.s").read_text()
        en_c = {
            int(m[1]): int(m[2] or 0)
            for m in re.finditer(
                r"^v(\d+):\n\s+\.(?:xword\s+(-?\d+)|zero\s+8)", ensamblado, re.M
            )
        }
        assert len(en_c) == len(casos), "no se entiende lo que dice el compilador de C"
        prueba = ["#![no_std]", "use core::mem::{offset_of, size_of};"]
        for i, (nombre, _, en_rust) in enumerate(casos):
            igual = ">=" if nombre in QUE_QUEPAN.split() else "=="
            aviso = f"{nombre}: en la consola es {en_c[i]}"
            prueba.append(f'const _: () = assert!({en_rust} {igual} {en_c[i]}, "{aviso}");')
        (d / "src").mkdir()
        (d / "src/lib.rs").write_text("\n".join(prueba))
        (d / "Cargo.toml").write_text(
            '[package]\nname = "medidas"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n'
            f'[dependencies]\nlibc = {{ path = "{DONDE}/crates/libc", default-features = false }}\n'
        )
        entorno = os.environ | {
            "RUSTUP_TOOLCHAIN": "yssa-switch",
            "RUSTC_BOOTSTRAP": "1",
            "CARGO_UNSTABLE_JSON_TARGET_SPEC": "true",
            "CARGO_TARGET_DIR": str(d / "target"),
        }
        orden = ["cargo", "check", "-q", "-Zbuild-std=core", "--target"]
        corre([*orden, str(AQUI / "aarch64-nintendo-switch.json")], cwd=d, env=entorno)
    print(f"{len(casos)} medidas iguales que en la consola")


main()
