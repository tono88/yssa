"""Quienes miran desde el otro lado de la matriz de luces (círculo 4).

Junta los renders de Ada e Irene «más gradual» del círculo 4 (casi árbol:
arte/sala-por-grados/v2-mas-gradual/, hilo de arte) en una tira de 720x360
que se deshace en el papel por los bordes.

Uso: python3 tools/arte/miran.py <carpeta con ada_c4.png e irene_c4.png> assets/arte/valle/piezas
"""
import os
import sys

import numpy as np
from PIL import Image

ANCHO, ALTO = 720, 360
# El trozo de cada lámina que se ve: los troncos se salen por arriba y por abajo.
TROZO = (0, 190, 1000, 1137)


def leer(ruta):
    im = Image.open(ruta).convert("RGB").crop(TROZO)
    escala = ALTO / im.height
    return np.asarray(im.resize((round(im.width * escala), ALTO), Image.LANCZOS), dtype=np.float32)


def suave(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def main(origen, salida):
    ada, irene = leer(os.path.join(origen, "ada_c4.png")), leer(os.path.join(origen, "irene_c4.png"))
    # Una al lado de la otra, fundidas donde se tocan, que es todo fondo.
    w = ada.shape[1]
    junta = 2 * w - ANCHO
    lienzo = np.zeros((ALTO, ANCHO, 3), dtype=np.float32)
    lienzo[:, :w] = ada
    peso = np.ones(w, dtype=np.float32)
    peso[:junta] = suave(np.arange(junta) / junta)
    peso = peso[None, :, None]
    lienzo[:, ANCHO - w:] = lienzo[:, ANCHO - w:] * (1 - peso) + irene * peso
    yy, xx = np.mgrid[0:ALTO, 0:ANCHO]
    alfa = suave(xx / 90) * suave((ANCHO - 1 - xx) / 90) * suave(yy / 70) * suave((ALTO - 1 - yy) / 50)
    rgba = np.dstack([lienzo, alfa * 255]).clip(0, 255).astype(np.uint8)
    Image.fromarray(rgba, "RGBA").save(os.path.join(salida, "miran.png"))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
