#!/usr/bin/env python3
"""Los muebles de las salas del Instituto, de pie sobre el mapa.

El Instituto se ve en planta, sin techo, y sus mesas venían pintadas en el
suelo: se andaba por encima. Esto las levanta con el mismo dibujo que los
muebles de las casas y quita sus celdas de las que se pisan.

    ARTE3D=<tools/arte/3d de la rama de arte> python3 tools/arte/muebles_instituto.py assets

Deja `arte/valle/piezas/muebles_instituto.png` y `mapas/valle_c0/muebles.ron`,
y toca `mapas/valle_c0/rejilla.bin`. Hay que volver a correrlo si se rehace el
mapa (después de `tools/mapa_a_juego.py`); correrlo dos veces no cambia nada.
"""
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import interiores as I
from interiores_pintados import repintar

# El trozo del mapa que ocupa el Instituto; aquí dentro, px del mapa.
X0, Y0, X1, Y1 = 392, 1800, 808, 2000
# La cámara del laboratorio sigue pintada en el suelo, pero no se pisa.
CAMARA = (750, 1864, 26, 22)
# Entre las mesas de biología y entre los pupitres no cabe una persona: se
# rodean, no se cruzan.
SIN_HUECO = [(408, 1824, 512, 1870), (600, 1858, 672, 1906)]


def amueblar(c):
    for i in range(3):      # biología: las mesas, con sus frascos
        t = c.caja(417 + i * 32, 1844, 22, 26, 13, (166, 196, 176), I.tono(I.MADERA, 0.95))
        for k in range(3):
            c.e(t[0] + 3 + k * 6, t[1] + 5 + (k % 2) * 8, t[0] + 8 + k * 6, t[1] + 11 + (k % 2) * 8, (120, 154, 92))
    t = c.caja(529, 1852, 44, 18, 14, I.MADERA_CLARA, I.MADERA)     # dirección: el escritorio
    c.r(t[0] + 8, t[1] + 4, t[0] + 20, t[1] + 13, I.TELA)
    c.r(t[0] + 28, t[1] + 5, t[0] + 36, t[1] + 9, I.ROJO)
    for f in range(3):      # el aula: los pupitres
        for k in range(3):
            c.caja(604 + k * 26, 1861 + f * 18, 16, 9, 8, I.MADERA_CLARA, I.MADERA)
    for k in range(3):      # el laboratorio: los relojes y la levadura
        t = c.caja(700, 1834 + k * 24, 14, 12, 10, (230, 186, 104), I.MADERA)
        c.e(t[0] + 3, t[1] + 2, t[0] + 11, t[1] + 10, I.TELA)


def main(assets: Path) -> None:
    hoja = Image.new("RGB", (X1 - X0, Y1 - Y0), (214, 208, 190))
    c = I.Cuarto(ImageDraw.Draw(hoja, "RGBA"), -X0, -Y0, X1 - X0, Y1 - Y0)
    vacio = hoja.copy()
    amueblar(c)
    silueta = I.de_pie(c, [vacio], hoja, (0, 0))
    pintada = Image.fromarray(repintar(np.asarray(hoja), None, 11))
    sueltos = Image.new("RGBA", hoja.size, (0, 0, 0, 0))
    sueltos.paste(pintada, (0, 0), silueta)
    sueltos.save(assets / "arte/valle/piezas/muebles_instituto.png")

    mapa = assets / "mapas/valle_c0"
    filas = ["// Lo escribe tools/arte/muebles_instituto.py: no se edita a mano.",
             "// Cada mueble: su recuadro en el mapa (el dibujo es ese trozo de muebles_instituto.png, que",
             "// empieza en `esquina`) y la y del suelo en la que se apoya.",
             f"(\n    esquina: ({X0}, {Y0}),\n    muebles: ["]
    filas += [f"        ({x0}, {y0}, {x1}, {y1}, {base})," for x0, y0, x1, y1, base in c.muebles]
    (mapa / "muebles.ron").write_text("\n".join(filas) + "\n    ],\n)\n", encoding="utf-8")

    ancho, alto = map(int, re.search(r"tamano: \((\d+), (\d+)\)", (mapa / "zonas.ron").read_text(encoding="utf-8")).groups())
    rejilla = np.frombuffer((mapa / "rejilla.bin").read_bytes(), np.uint8).reshape(alto // 8, ancho // 8, 2).copy()
    ys, xs = np.mgrid[0:alto // 8, 0:ancho // 8] * 8 + 4      # el centro de cada celda
    cx, cy, rx, ry = CAMARA
    tapa = ((xs - cx) / rx) ** 2 + ((ys - cy) / ry) ** 2 < 1
    for x0, y0, x1, y1 in c.bultos:
        # Las salas son pequeñas: se tapa lo que ocupa el mueble, sin holgura.
        x0, y0, x1, y1 = x0 + I.HOLGURA_LADO, y0 + I.HOLGURA_DETRAS, x1 - I.HOLGURA_LADO, y1 - I.HOLGURA_DELANTE
        tapa |= (xs >= x0) & (xs <= x1) & (ys >= y0) & (ys <= y1)
    for x0, y0, x1, y1 in SIN_HUECO:
        tapa |= (xs >= x0) & (xs <= x1) & (ys >= y0) & (ys <= y1)
    antes = int(rejilla[..., 1].astype(bool).sum())
    rejilla[..., 1][tapa] = 0
    (mapa / "rejilla.bin").write_bytes(rejilla.tobytes())
    print(f"{len(c.muebles)} muebles; {antes - int(rejilla[..., 1].astype(bool).sum())} celdas menos que pisar")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
