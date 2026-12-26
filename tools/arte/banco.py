"""El banco de medir del laboratorio (círculo 1): la esfera de los dos
relojes gemelos, a lápiz de color sobre el cuaderno.

Saca en assets/arte/valle/piezas/:
- esfera.png (256x256): la esfera de un reloj sin agujas; las agujas las
  pone el juego, que es quien sabe la hora de dentro y la de fuera.
- recinto.png (320x320): la pared del recinto vista de frente, con su
  ventana redonda, para ponerla alrededor del reloj de dentro.

Son dibujos provisionales de programación.

Uso: python3 tools/arte/banco.py assets/arte/valle/piezas
"""
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw

from puertas import rayado, borde_blando

SEPIA = (96, 66, 48, 255)


def temblor(rng, n, cuanto):
    return rng.normal(0, cuanto, n)


def esfera():
    lado, c = 256, 128
    rng = np.random.default_rng(11)
    im = Image.new("RGBA", (lado, lado), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.ellipse((10, 10, lado - 11, lado - 11), fill=(244, 236, 216, 255))
    # el aro, a mano: dos pasadas que no coinciden del todo
    for pasada, radio in enumerate((113, 116)):
        puntos = []
        for k in range(73):
            a = k / 72 * math.tau
            r = radio + rng.normal(0, 0.9)
            puntos.append((c + r * math.cos(a), c + r * math.sin(a)))
        d.line(puntos, fill=SEPIA if pasada == 0 else (132, 96, 70, 255), width=4 - pasada)
    # las doce rayas; más largas las de los cuartos
    for k in range(12):
        a = k / 12 * math.tau - math.pi / 2
        largo = 20 if k % 3 == 0 else 11
        r0, r1 = 104 - largo, 104
        dx, dy = rng.normal(0, 0.8, 2)
        d.line((c + r0 * math.cos(a) + dx, c + r0 * math.sin(a) + dy,
                c + r1 * math.cos(a), c + r1 * math.sin(a)),
               fill=SEPIA, width=5 if k % 3 == 0 else 3)
    d.ellipse((c - 7, c - 7, c + 7, c + 7), fill=SEPIA)
    return borde_blando(rayado(im, 12, fuerza=14), 0.8)


def recinto():
    lado, c = 320, 160
    im = Image.new("RGBA", (lado, lado), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    pared, canto = (150, 168, 158, 255), (92, 108, 102, 255)
    d.rounded_rectangle((6, 6, lado - 7, lado - 7), 26, fill=pared, outline=canto, width=6)
    # los remaches de las esquinas
    for x in (30, lado - 30):
        for y in (30, lado - 30):
            d.ellipse((x - 7, y - 7, x + 7, y + 7), fill=canto)
    # la ventana redonda: por ella se ve la esfera
    d.ellipse((c - 124, c - 124, c + 124, c + 124), fill=canto)
    im = rayado(im, 13, fuerza=20)
    a = np.array(im)
    yy, xx = np.mgrid[0:lado, 0:lado]
    a[(xx - c) ** 2 + (yy - c) ** 2 < 116 ** 2, 3] = 0
    return borde_blando(Image.fromarray(a, "RGBA"), 0.8)


def main(salida):
    os.makedirs(salida, exist_ok=True)
    esfera().save(os.path.join(salida, "esfera.png"))
    recinto().save(os.path.join(salida, "recinto.png"))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "assets/arte/valle/piezas")
