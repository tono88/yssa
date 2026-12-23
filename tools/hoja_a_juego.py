#!/usr/bin/env python3
"""Prepara para el juego una hoja cenital aparte (borde poniente, meseta, regreso).

Uso: python3 tools/hoja_a_juego.py <carpeta de la hoja de arte> assets/mapas/<hoja>

Las hojas aparte tienen el mismo formato que el mapa del Valle
(`tools/mapa_a_juego.py`), pero menos capas: `bevy/fondo.png`,
`bevy/salpicaduras.png`, `bevy/etiquetas.png`, `zonas.png`, `colision.png` y
`zonas.ron`. En la carpeta de destino quedan:

- `fondo.png`: el fondo con las salpicaduras (y el brote, si la hoja lo trae)
  ya encima, a su tamaño.
- `etiquetas.png`, tal cual.
- `zonas.ron` y `rincones.ron` (vacío: lo que hay que mirar lo dice el guion).
- `rejilla.bin`: como la del Valle, celdas de 8 px con (zona, caminable).

La hoja del regreso también: el brote, el cordel, la vela y la piedra que se
aparta son dibujos vivos del juego (`crates/yssa_game/src/brote.rs`), así que
el suelo se toma de `bevy/fondo_patio_vacio.png`, que es el de la lámina sin
ellos, y las demás piedras del corro no se pisan.

La meseta lleva un arreglo: en la lámina la cápsula es un disco macizo y su
zona, todo el cerco. En el juego se entra en ella: el disco se pisa, se llega
por la escotilla y la zona `capsula` es solo el interior.

Requiere Pillow y numpy.
"""
import math
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

CELDA = 8

# La cápsula de la meseta: centro y radio del disco, en px de la hoja, y la
# escotilla por la que se entra (al poniente).
CAPSULA = (1480, 640, 88)
ESCOTILLA = (1368, 640)


# El corro de piedras del patio del viajero: centro, radios y la que falta (la
# que se aparta, la de delante). Es el mismo trazo de `regreso.py`.
CORRO = (860, 560, 70, 46)
PIEDRAS, LA_QUE_SE_APARTA = 9, 2


def piedras_del_corro() -> list[tuple[float, float]]:
    cx, cy, rx, ry = CORRO
    angulos = [(k, k / PIEDRAS * 2 * math.pi + 0.3) for k in range(PIEDRAS)]
    return [
        (cx + rx * math.cos(a) * (1 + 0.2 * (k % 2)), cy + ry * math.sin(a))
        for k, a in angulos
        if k != LA_QUE_SE_APARTA
    ]


def main(origen: Path, destino: Path) -> None:
    destino.mkdir(parents=True, exist_ok=True)
    vacio = origen / "bevy" / "fondo_patio_vacio.png"
    es_el_regreso = vacio.exists()
    fondo = Image.open(vacio if es_el_regreso else origen / "bevy" / "fondo.png").convert("RGBA")
    for capa in ["salpicaduras"]:
        ruta = origen / "bevy" / f"{capa}.png"
        if ruta.exists():
            fondo.alpha_composite(Image.open(ruta).convert("RGBA"))
    fondo.convert("RGB").save(destino / "fondo.png")
    Image.open(origen / "bevy" / "etiquetas.png").save(destino / "etiquetas.png")

    ron = (origen / "zonas.ron").read_text(encoding="utf-8")
    es_la_meseta = '"capsula"' in ron
    if es_la_meseta:
        cx, cy, r = CAPSULA
        ron = re.sub(
            r'(Zona\(id: "capsula".*?forma: )Elipse\([^)]*\)',
            rf"\1Elipse(cx: {cx}, cy: {cy}, rx: {r}, ry: {r})",
            ron,
        )
    (destino / "zonas.ron").write_text(ron, encoding="utf-8")
    (destino / "rincones.ron").write_text(
        "// Esta hoja no tiene rincones propios: lo que hay que mirar lo dice el guion.\n[]\n",
        encoding="utf-8",
    )

    colores = [
        tuple(int(c) for c in m.groups())
        for m in re.finditer(r"Zona\(id: \"[^\"]+\".*?color: \((\d+), (\d+), (\d+)\)", ron)
    ]
    ids = re.findall(r'Zona\(id: "([^"]+)"', ron)
    zonas = np.asarray(Image.open(origen / "zonas.png").convert("RGB"))
    alto, ancho = zonas.shape[:2]
    indice = np.zeros((alto, ancho), dtype=np.uint8)
    for i, color in enumerate(colores):
        indice[(zonas == np.array(color, dtype=np.uint8)).all(axis=2)] = i + 1
    colision = np.asarray(Image.open(origen / "colision.png").convert("L")) > 127

    if es_la_meseta:
        cx, cy, r = CAPSULA
        ys, xs = np.mgrid[0:alto, 0:ancho]
        lejos = np.hypot(xs - cx, ys - cy)
        capsula, meseta = ids.index("capsula") + 1, ids.index("meseta") + 1
        # La zona es solo el interior; el cerco vuelve a ser meseta.
        indice[indice == capsula] = meseta
        indice[lejos <= r] = capsula
        colision = colision.copy()
        # Dentro se pisa, salvo junto a la pared; la pared se cierra del todo
        # y solo se abre por la escotilla.
        colision[lejos <= r - 14] = True
        colision[(lejos > r - 14) & (lejos <= r + 10)] = False
        ex, ey = ESCOTILLA
        colision[ey - 16:ey + 16, ex - 30:cx - r + 30] = True

    filas, columnas = alto // CELDA, ancho // CELDA
    rejilla = np.zeros((filas, columnas, 2), dtype=np.uint8)
    for f in range(filas):
        for c in range(columnas):
            bloque = indice[f * CELDA:(f + 1) * CELDA, c * CELDA:(c + 1) * CELDA]
            valores, cuentas = np.unique(bloque, return_counts=True)
            rejilla[f, c, 0] = valores[cuentas.argmax()]
            libre = colision[f * CELDA:(f + 1) * CELDA, c * CELDA:(c + 1) * CELDA]
            rejilla[f, c, 1] = 1 if libre.all() else 0
    (destino / "rejilla.bin").write_bytes(rejilla.tobytes())
    pisables = int(rejilla[:, :, 1].sum())
    print(f"{columnas}x{filas} celdas, {len(colores)} zonas, {pisables} pisables")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
