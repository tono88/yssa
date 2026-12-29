#!/usr/bin/env python3
"""Prepara el mapa pintado del Valle para el juego.

Uso: python3 tools/mapa_a_juego.py <carpeta del mapa de arte> assets/mapas/valle_c0

La carpeta de arte es la que entrega el generador (`tools/arte/mapa.py`): trae
`bevy/*.png`, `zonas.png`, `colision.png` y `zonas.ron`. Este script deja en la
carpeta de destino lo que carga el juego:

- `fondo_borde.png`, `luz.png`, `copas.png`, `etiquetas.png`: las capas a
  media resolución, para que pesen poco y carguen en la web. El fondo lleva
  la orilla en alfa, para que la hoja del mapa se funda con la mesa.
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

# Lugares del guion que la lámina de arte todavía no pinta y que programación
# sitúa sobre la piedra del salón, al norte de la grieta: (id, nombre, centro
# y radios de su elipse, color). Se añaden al final de `zonas.ron` y solo
# ocupan celdas que eran del salón. Cuando arte los pinte, se quitan de aquí.
ZONAS_DE_MAS = [
    ("estacion_provisional", "Estación provisional", (2420, 470), (130, 62), (96, 142, 150)),
    ("borde_norte", "Borde norte", (2610, 78), (190, 60), (142, 96, 150)),
]
# La leyenda de la lámina, abajo a la izquierda, en px de la capa a media resolución.
LEYENDA = (16, 1176, 700, 1280)


def main(origen: Path, destino: Path) -> None:
    destino.mkdir(parents=True, exist_ok=True)
    for nombre in ["fondo_borde", "luz", "copas", "etiquetas"]:
        im = Image.open(origen / "bevy" / f"{nombre}.png")
        im = im.resize((im.width // 2, im.height // 2), Image.LANCZOS)
        if nombre == "etiquetas":
            # El título y la escala de la lámina son para el equipo: nombran
            # la sala, y en el juego el Valle todavía no sabe que existe.
            im.paste((0, 0, 0, 0), LEYENDA)
        im.save(destino / f"{nombre}.png", optimize=True)

    # Los datos viajan con la rejilla: sus índices son los de este zonas.ron.
    (destino / "rincones.ron").write_bytes((origen / "rincones.ron").read_bytes())
    ron = con_zonas_de_mas((origen / "zonas.ron").read_text(encoding="utf-8"))
    (destino / "zonas.ron").write_text(ron, encoding="utf-8")
    colores = [
        tuple(int(c) for c in m.groups())
        for m in re.finditer(r"Zona\(id: \"[^\"]+\".*?color: \((\d+), (\d+), (\d+)\)", ron)
    ]
    zonas = np.asarray(Image.open(origen / "zonas.png").convert("RGB"))
    alto, ancho = zonas.shape[:2]
    indice = np.zeros((alto, ancho), dtype=np.uint8)
    for i, color in enumerate(colores):
        indice[(zonas == np.array(color, dtype=np.uint8)).all(axis=2)] = i + 1

    pintar_zonas_de_mas(indice, ron)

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
    ensanchar_pasos(rejilla, ron)
    abrir_puertas(rejilla, ron)
    (destino / "rejilla.bin").write_bytes(rejilla.tobytes())
    print(f"{columnas}x{filas} celdas, {len(colores)} zonas")


def con_zonas_de_mas(ron: str) -> str:
    """Añade a `zonas.ron` las zonas de `ZONAS_DE_MAS` que arte aún no trae."""
    lineas = [
        f'        Zona(id: "{i}", nombre: "{n}", forma: Elipse(cx: {c[0]}, cy: {c[1]}, rx: {r[0]}, ry: {r[1]}), '
        f'color: ({k[0]}, {k[1]}, {k[2]}), nota: "puesta por programación (tools/mapa_a_juego.py) hasta que arte la pinte"),\n'
        for i, n, c, r, k in ZONAS_DE_MAS
        if f'Zona(id: "{i}"' not in ron
    ]
    corte = ron.index("    ],\n    rutas:")
    return ron[:corte] + "".join(lineas) + ron[corte:]


def pintar_zonas_de_mas(indice: np.ndarray, ron: str) -> None:
    """Da a cada zona de más las celdas de su elipse que eran del salón."""
    ids = [m.group(1) for m in re.finditer(r'Zona\(id: "([^"]+)"', ron)]
    salon = ids.index("salon") + 1
    alto, ancho = indice.shape
    ys, xs = np.mgrid[0:alto, 0:ancho]
    for nombre, _, (cx, cy), (rx, ry), _ in ZONAS_DE_MAS:
        dentro = ((xs - cx) / rx) ** 2 + ((ys - cy) / ry) ** 2 <= 1.0
        indice[dentro & (indice == salon)] = ids.index(nombre) + 1


# Rutas de zonas.ron que cruzan una grieta por un paso estrecho.
PASOS = ["cruce_grieta_norte", "paso_pelusa"]


def ensanchar_pasos(rejilla: np.ndarray, ron: str) -> None:
    """Deja los pasos de las grietas con tres celdas de ancho.

    Con la colisión estricta el puente azul queda de una sola celda (8 px) y
    cuesta acertarle. A lo largo de cada ruta de paso se abre una celda más a
    cada lado.
    """
    filas, columnas = rejilla.shape[:2]
    for nombre in PASOS:
        m = re.search(r'Ruta\(id: "%s".*?puntos: \[([^\]]*)\]' % nombre, ron)
        if not m:
            continue
        puntos = [(int(x), int(y)) for x, y in re.findall(r"\((\d+), (\d+)\)", m.group(1))]
        for (x0, y0), (x1, y1) in zip(puntos, puntos[1:]):
            pasos = max(abs(x1 - x0), abs(y1 - y0)) // (CELDA // 2) + 1
            for t in range(pasos + 1):
                c = round((x0 + (x1 - x0) * t / pasos) / CELDA)
                f = round((y0 + (y1 - y0) * t / pasos) / CELDA)
                rejilla[max(f - 1, 0):min(f + 2, filas), max(c - 1, 0):min(c + 2, columnas), 1] = 1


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
