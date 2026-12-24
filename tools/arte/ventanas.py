#!/usr/bin/env python3
"""Apunta dónde están las ventanas pintadas de cada casa del Valle.

    python3 tools/arte/ventanas.py assets/mapas/valle_c0

Lee `volumenes.png` y `volumenes.ron` (los escribe `relieve.py`) y deja
`ventanas.ron`: por cada pieza, el centro de cada cristal desde el punto que
pisa la casa, en px del recorte y con la y hacia arriba. El juego las enciende
al caer la luz (`encendido.rs`). Hay que volver a correrlo si cambian las casas.

Requiere Pillow, numpy y scipy.
"""
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

# Un cristal mide 12 × 15 px, partido en cuatro por la cruz de la ventana.
ANCHO, ALTO = (9, 18), (11, 21)


def cristales(recorte: np.ndarray, pisa: float):
    r, g, b, a = (recorte[..., i].astype(int) for i in range(4))
    encendido = (r > 205) & (g > 160) & (b < 150) & (r - b > 92)
    azul = (b > 135) & (b - r > 12) & (g > r + 12)
    y = np.arange(recorte.shape[0])[:, None]
    # Solo la fachada: el tejado tiene los mismos amarillos y azules.
    vale = (a > 200) & (y > pisa - 26)
    for color in (encendido, azul):
        junto = ndimage.binary_closing(np.pad(color & vale, 4), np.ones((5, 5)))[4:-4, 4:-4]
        marcas, _ = ndimage.label(junto)
        for alto, ancho in ndimage.find_objects(marcas):
            w, h = ancho.stop - ancho.start, alto.stop - alto.start
            if ANCHO[0] <= w <= ANCHO[1] and ALTO[0] <= h <= ALTO[1]:
                yield (ancho.start + ancho.stop) / 2, (alto.start + alto.stop) / 2


def main(hoja: Path) -> None:
    atlas = np.asarray(Image.open(hoja / "volumenes.png").convert("RGBA"))
    texto = (hoja / "volumenes.ron").read_text(encoding="utf-8")
    piezas = re.findall(r"\(rect: \((\d+), (\d+), (\d+), (\d+)\), ancla: \(([\d.]+), ([\d.]+)\), escala: ([\d.]+)\)", texto)
    lineas = ["// Las ventanas de cada casa. Lo escribe tools/arte/ventanas.py: no se edita a mano.",
              "// (pieza de volumenes.ron, centros de sus cristales desde donde pisa, en px, y hacia arriba)", "["]
    total = 0
    for i, p in enumerate(piezas):
        x, y, w, h = map(int, p[:4])
        ax, ay, escala = map(float, p[4:])
        if escala != 1.0 or w < 100:
            continue  # troncos, soportes y matas
        suyas = sorted((round(cx - ax, 1), round(ay - cy, 1)) for cx, cy in cristales(atlas[y:y + h, x:x + w], ay))
        if suyas:
            total += len(suyas)
            lineas.append(f"    ({i}, [" + ", ".join(f"({a}, {b})" for a, b in suyas) + "]),")
    (hoja / "ventanas.ron").write_text("\n".join(lineas + ["]", ""]), encoding="utf-8")
    print(f"{total} ventanas")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
