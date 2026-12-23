"""El interior de la cápsula visto desde arriba, para cuando está cerrada.

Saca capsula_fuera.png (1400x1400, un punto por px del mapa), la penumbra que
tapa lo que hay alrededor, y capsula_dentro.png (880x880): el suelo de
planchas y la pared con lo que el guion nombra: la consola, la matriz de
luces, la baliza y el control de retorno gastado de las pruebas. El círculo
que se pisa mide 528 px (132 del mapa); lo demás es la pared.

Es un dibujo provisional de programación, a lápiz de color como el resto.

Uso: python3 tools/arte/capsula.py assets/arte/valle/piezas
"""
import math
import os
import sys

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from puertas import borde_blando, rayado

LADO, C = 880, 440
PISA, PARED = 264, 392
TINTA = (70, 66, 78, 255)


def aro(d, r, **k):
    d.ellipse((C - r, C - r, C + r, C + r), **k)


def en(angulo, r):
    a = math.radians(angulo)
    return C + math.cos(a) * r, C + math.sin(a) * r


def girado(pieza, angulo, r, im):
    """Pega una pieza en la pared, mirando al centro. 270 es arriba."""
    p = pieza.rotate(270 - angulo, resample=Image.BICUBIC, expand=True)
    x, y = en(angulo, r)
    im.alpha_composite(p, (int(x - p.width / 2), int(y - p.height / 2)))


def tabla(w, h, relleno):
    p = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(p)
    d.rounded_rectangle((3, 3, w - 4, h - 4), 14, fill=relleno, outline=TINTA, width=5)
    return p, d


def consola():
    p, d = tabla(250, 96, (142, 150, 160, 255))
    d.rounded_rectangle((26, 14, 146, 80), 8, fill=(56, 74, 88, 255), outline=TINTA, width=4)
    # el dibujo de acuarela que llega por la consola: manchas, sin forma
    for x, y, c in ((50, 36, (214, 170, 120, 255)), (78, 52, (150, 184, 148, 255)), (108, 34, (196, 132, 116, 255)), (120, 58, (130, 158, 186, 255))):
        d.ellipse((x - 13, y - 10, x + 13, y + 10), fill=c)
    for i in range(3):
        d.ellipse((166 + i * 24, 22, 180 + i * 24, 36), fill=(228, 196, 130, 255), outline=TINTA, width=2)
    d.line((166, 60, 228, 60), fill=TINTA, width=4)
    d.ellipse((186, 50, 204, 70), fill=(220, 214, 200, 255), outline=TINTA, width=3)
    return p


def matriz():
    p, d = tabla(118, 104, (92, 98, 112, 255))
    for i in range(7):
        for j in range(7):
            x, y = 17 + i * 14, 11 + j * 13
            luz = (i, j) in {(3, 3), (2, 3), (4, 3)}
            d.ellipse((x - 4, y - 4, x + 4, y + 4), fill=(250, 226, 150, 255) if luz else (62, 66, 78, 255))
    return p


def retorno():
    p, d = tabla(92, 92, (150, 156, 164, 255))
    d.ellipse((18, 18, 74, 74), fill=(190, 88, 74, 255), outline=TINTA, width=4)
    # la marca de desgaste
    d.ellipse((34, 32, 58, 52), fill=(222, 150, 136, 255))
    return p


def baliza():
    p = Image.new("RGBA", (84, 84), (0, 0, 0, 0))
    d = ImageDraw.Draw(p)
    d.ellipse((6, 6, 78, 78), fill=(250, 232, 170, 90))
    d.ellipse((24, 24, 60, 60), fill=(250, 236, 186, 255), outline=TINTA, width=3)
    return p


def dentro():
    im = Image.new("RGBA", (LADO, LADO), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    aro(d, PARED + 8, fill=(58, 54, 66, 255))
    aro(d, PARED, fill=(120, 128, 138, 255))
    aro(d, PISA + 22, fill=(88, 92, 104, 255))
    aro(d, PISA + 10, fill=(186, 184, 176, 255))
    # las planchas del suelo
    for r in (90, 178):
        aro(d, r, outline=(150, 148, 144, 255), width=4)
    for a in range(0, 360, 45):
        d.line((*en(a, 90), *en(a, PISA + 8)), fill=(150, 148, 144, 255), width=4)
    # remaches de la pared y las costillas de la cubierta
    for a in range(0, 360, 15):
        x, y = en(a, PARED - 16)
        d.ellipse((x - 5, y - 5, x + 5, y + 5), fill=(82, 86, 98, 255))
    for a in range(30, 390, 60):
        d.line((*en(a, PISA + 26), *en(a, PARED - 30)), fill=(92, 98, 110, 255), width=10)
    centro = (PISA + PARED) / 2 + 2
    girado(consola(), 270, centro, im)
    girado(matriz(), 205, centro, im)
    girado(retorno(), 335, centro, im)
    girado(baliza(), 90, centro, im)
    return borde_blando(rayado(im, 21, fuerza=16), 0.8)


def fuera():
    lado = 1400
    grano = Image.effect_noise((lado, lado), 26).point(lambda v: min(255, max(0, v)) // 24 * 24)
    im = Image.merge("RGB", [grano.point(lambda v, b=b: b + (v - 120) // 14) for b in (50, 47, 60)])
    # el hueco a cuatro veces su tamaño y reducido, para que no salga a dientes
    r, m = PARED + 6, lado * 2
    hueco = Image.new("L", (lado * 4, lado * 4), 255)
    ImageDraw.Draw(hueco).ellipse((m - r, m - r, m + r, m + r), fill=0)
    hueco = hueco.resize((lado, lado), Image.LANCZOS)
    im.putalpha(hueco)
    return im.quantize(64, method=Image.FASTOCTREE)


if __name__ == "__main__":
    salida = sys.argv[1] if len(sys.argv) > 1 else "assets/arte/valle/piezas"
    dentro().save(os.path.join(salida, "capsula_dentro.png"))
    fuera().save(os.path.join(salida, "capsula_fuera.png"))
