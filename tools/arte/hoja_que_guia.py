"""La hoja que apunta hacia la persona que se busca, a cera, como los objetos.

Mira a la derecha: el juego la gira (`crates/yssa_game/src/buscar.rs`).

Uso: python3 tools/arte/hoja_que_guia.py assets/arte/interfaz/mapa/hoja_que_guia.png
"""
import math
import random
import sys

from PIL import Image, ImageDraw

from objetos import CELDA, K, SEPIA, Cera

VERDE = (126, 158, 88)


def borde(lado):
    """Medio contorno: panza cerca del rabo y una punta larga a la derecha."""
    puntos = []
    for i in range(25):
        t = i / 24
        x = 12 + 48 * t
        y = 32 + lado * 17 * math.sin(math.pi * t**0.62) ** 0.9 * (1 - 0.25 * t)
        puntos.append((x, y))
    return puntos


def main(salida):
    cera = Cera(random.Random(5))
    cera.forma(puntos=borde(-1) + borde(1)[::-1], color=VERDE)
    d = ImageDraw.Draw(cera.im)
    linea = lambda a, b, ancho: d.line(
        [(a[0] * K, a[1] * K), (b[0] * K, b[1] * K)], fill=SEPIA + (255,), width=ancho
    )
    linea((3, 33), (54, 32), 9)
    for x in (22, 31, 40):
        for lado in (-1, 1):
            linea((x, 32), (x + 8, 32 + lado * (11 - (x - 22) * 0.2)), 5)
    cera.im.resize((CELDA * 2, CELDA * 2), Image.LANCZOS).save(salida)


main(sys.argv[1])
