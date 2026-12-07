#!/usr/bin/env python3
"""Prepara el mapa pintado del Valle para el juego.

Uso: python3 tools/mapa_a_juego.py <carpeta del mapa de arte> assets/mapas/valle_c0

La carpeta de arte es la que entrega el generador (`tools/arte/mapa.py`): trae
`bevy/*.png`, `zonas.png`, `colision.png` y `zonas.ron`. Este script deja en la
carpeta de destino lo que carga el juego:

- `fondo.png`, `luz.png`, `copas.png`, `etiquetas.png`: las capas a media
  resolución, para que pesen poco y carguen en la web.
- `zonas.ron` y `rincones.ron`, copiados tal cual.
- `rejilla.bin`: una rejilla de celdas de 8 px con dos bytes por celda
  (zona, caminable). La zona es el índice de `zonas.ron` más uno; 0 es ninguna.

Requiere Pillow y numpy.
"""
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

CELDA = 8
BORDE_PIEDRA_PX = 1400


def main(origen: Path, destino: Path) -> None:
    destino.mkdir(parents=True, exist_ok=True)
    for nombre in ["fondo", "luz", "copas", "etiquetas"]:
        im = Image.open(origen / "bevy" / f"{nombre}.png")
        im = im.resize((im.width // 2, im.height // 2), Image.LANCZOS)
        if nombre == "fondo":
            im = im.convert("RGB")
        im.save(destino / f"{nombre}.png", optimize=True)

    # Los datos viajan con la rejilla: sus índices son los de este zonas.ron.
    for nombre in ["zonas.ron", "rincones.ron"]:
        (destino / nombre).write_bytes((origen / nombre).read_bytes())

    ron = (origen / "zonas.ron").read_text(encoding="utf-8")
    colores = [
        tuple(int(c) for c in m.groups())
        for m in re.finditer(r"Zona\(id: \"[^\"]+\".*?color: \((\d+), (\d+), (\d+)\)", ron)
    ]
    zonas = np.asarray(Image.open(origen / "zonas.png").convert("RGB"))
    alto, ancho = zonas.shape[:2]
    indice = np.zeros((alto, ancho), dtype=np.uint8)
    for i, color in enumerate(colores):
        indice[(zonas == np.array(color, dtype=np.uint8)).all(axis=2)] = i + 1

    # Provisional: `zonas.png` pinta como salón todo lo que no es otra zona,
    # también la piedra del Valle viejo. Hasta que arte lo separe, el salón solo
    # cuenta al oriente del borde de la piedra.
    salon = next((i + 1 for i, m in enumerate(re.finditer(r"Zona\(id: \"([^\"]+)\"", ron)) if m.group(1) == "salon"), 0)
    if salon:
        poniente = np.zeros_like(indice, dtype=bool)
        poniente[:, :BORDE_PIEDRA_PX] = True
        indice[(indice == salon) & poniente] = 0

    colision = np.asarray(Image.open(origen / "colision.png").convert("L")) > 127
    filas, columnas = alto // CELDA, ancho // CELDA
    rejilla = np.zeros((filas, columnas, 2), dtype=np.uint8)
    for f in range(filas):
        for c in range(columnas):
            bloque = indice[f * CELDA:(f + 1) * CELDA, c * CELDA:(c + 1) * CELDA]
            # La zona de la celda es la más frecuente dentro de ella.
            valores, cuentas = np.unique(bloque, return_counts=True)
            rejilla[f, c, 0] = valores[cuentas.argmax()]
            libre = colision[f * CELDA:(f + 1) * CELDA, c * CELDA:(c + 1) * CELDA]
            # Solo se camina por celdas libres del todo: basta un píxel
            # bloqueado para cerrar la celda. Así las grietas no se cruzan más
            # que por sus pasos (#60). Un test del juego comprueba que la casa,
            # el mirador, el puente azul y el norte de la grieta siguen unidos.
            rejilla[f, c, 1] = 1 if libre.all() else 0
    abrir_puertas(rejilla, ron)
    (destino / "rejilla.bin").write_bytes(rejilla.tobytes())
    print(f"{columnas}x{filas} celdas, {len(colores)} zonas")


def abrir_puertas(rejilla: np.ndarray, ron: str) -> None:
    """Abre una puerta a las zonas a las que no se puede llegar.

    Con la colisión estricta, un cuarto pintado dentro de un edificio (la sala
    de la carpintería) queda sin una sola celda pisable desde la que el juego
    lo reconozca, y lo que el guion pone allí no se podría atender. A esas
    zonas se les abre un pasillo de tres celdas desde su centro hasta el suelo
    pisable más cercano.
    """
    ids = [m.group(1) for m in re.finditer(r"Zona\(id: \"([^\"]+)\"", ron)]
    salon = ids.index("salon") + 1 if "salon" in ids else -1
    margen = 2  # celdas: algo menos que el radio generoso del juego (28 px)
    # Como en el juego: una zona se reconoce pisando una celda suya o, desde
    # el fondo (ninguna zona o el salón), a menos del radio generoso.
    fondo_pisable = (rejilla[:, :, 1] != 0) & np.isin(rejilla[:, :, 0], [0, salon])
    for i, nombre in enumerate(ids):
        suya = rejilla[:, :, 0] == i + 1
        fs, cs = np.nonzero(suya)
        if len(fs) == 0 or nombre == "salon":
            continue
        if (suya & (rejilla[:, :, 1] != 0)).any():
            continue
        cerca = np.zeros_like(suya)
        for df in range(-margen, margen + 1):
            for dc in range(-margen, margen + 1):
                cerca |= np.roll(np.roll(suya, df, axis=0), dc, axis=1)
        if (cerca & fondo_pisable).any():
            continue
        fc, cc = int(round(fs.mean())), int(round(cs.mean()))
        libres_f, libres_c = np.nonzero(rejilla[:, :, 1])
        k = ((libres_f - fc) ** 2 + (libres_c - cc) ** 2).argmin()
        ff, cf = int(libres_f[k]), int(libres_c[k])
        pasos = max(abs(ff - fc), abs(cf - cc), 1)
        for t in range(pasos + 1):
            f = round(fc + (ff - fc) * t / pasos)
            c = round(cc + (cf - cc) * t / pasos)
            rejilla[max(f - 1, 0):f + 2, max(c - 1, 0):c + 2, 1] = 1
        print(f"puerta abierta a {nombre}: {pasos} celdas")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
