#!/usr/bin/env python3
"""Pinta la hoja de las casas por dentro y la deja lista para el juego.

Uso: python3 tools/arte/interiores.py assets/mapas/interiores

Cada casa es un cuarto visto desde arriba y un poco de frente, como las
casas del mapa: el suelo, la pared del fondo de pie y los muebles con su
cara de delante. Todos comparten una hoja de coordenadas, pero cada uno
tiene su dibujo: el juego carga solo aquel en el que se está. Las casas con
dueño en los libros están aquí; las de los barrios, en `casas_de_barrio.py`.

Los muebles no son dibujos del suelo: se choca con ellos y, como el juego los
vuelve a pintar de pie (`muebles` en `cuartos.ron`), tapan a quien pasa por
detrás.

Es el dibujo de base, con la paleta del mapa: para el juego se corre
`interiores_pintados.py`, que lo repinta en acuarela con este mismo formato.

Deja en la carpeta de destino:
- `cuartos/<casa>.png` y `cuartos/<casa>_muebles.png`: el cuarto entero y sus
  muebles sueltos, sobre nada.
- `zonas.ron`: una zona por cuarto, con el mismo id que la casa en el Valle.
- `rejilla.bin`: celdas de 8 px con (zona, caminable), como las demás hojas.
- `cuartos.ron`: de cada cuarto, por dónde se entra y se sale, dónde se
  pone la gente, dónde está cada cosa que se puede mirar (los ids son los
  de `assets/progresion/casas.ron` y `vecinos.ron`) y qué recuadros son
  muebles, con la y del suelo en la que se apoyan.
- `rincones.ron` (vacío), que el formato pide.

Requiere Pillow y numpy.
"""
import sys
from pathlib import Path

import numpy as np
from scipy.ndimage import binary_fill_holes
from PIL import Image, ImageDraw, ImageFilter, ImageOps

CELDA = 8
ANCHO_DE_LA_HOJA = 4096       # de las coordenadas: los dibujos van aparte
ENTRE_CUARTOS = 8
# Lo que no se pisa alrededor de un mueble. A los lados, medio cuerpo: pegado
# a una mesa no se la pisa con el hombro.
HOLGURA_LADO, HOLGURA_DETRAS, HOLGURA_DELANTE = 6, 2, 3
ALTO_PARED = 64               # la pared del fondo, de pie
MURO = 10                     # grosor de los muros de los lados y de delante
VANO = 48                     # ancho de la puerta
FELPUDO = 30                  # lo que sobresale el escalón por delante

FUERA = (52, 42, 38)
TINTA = (74, 56, 46)
PAPEL = (236, 228, 212)
SUELOS = {
    "madera": ((196, 160, 116), (176, 140, 100)),
    "piedra": ((188, 184, 172), (168, 164, 154)),
    "baldosa": ((204, 178, 150), (186, 150, 124)),
}
PAREDES = {
    "crema": (232, 218, 190), "azul": (176, 198, 208), "rosa": (226, 196, 182),
    "verde": (190, 204, 172), "gris": (198, 194, 186), "ocre": (222, 196, 140),
}
MADERA, MADERA_OSCURA, MADERA_CLARA = (150, 110, 78), (112, 80, 58), (190, 150, 108)
ROJO, AZUL, VERDE, AMARILLO = (198, 108, 88), (110, 150, 185), (128, 160, 112), (230, 196, 110)
PAJA = (198, 164, 118)
METAL, TELA, NEGRO = (150, 156, 160), (238, 232, 220), (60, 52, 50)


def tono(c, k):
    return tuple(int(max(0, min(255, v * k))) for v in c)


class Cuarto:
    """Dibuja en coordenadas del cuarto: (0, 0) es la esquina del suelo."""

    def __init__(self, d, ox, oy, w, h):
        self.d, self.ox, self.oy, self.w, self.h = d, ox, oy, w, h
        self.bultos = []      # lo que no se pisa: (x0, y0, x1, y1)
        self.muebles = []     # lo que está de pie: su recuadro y la y en la que se apoya
        self.vaciar = lambda: None   # se llama antes del primer mueble, con el cuarto aún vacío

    def cuerpo(self, x0, y0, x1, y1, base):
        """Un trozo de mueble que tapa a quien pase por detrás de `base`."""
        self.muebles.append((x0 - 1, y0 - 1, x1 + 1, y1 + 1, base))

    def r(self, x0, y0, x1, y1, color, borde=True):
        self.d.rectangle(
            (self.ox + x0, self.oy + y0, self.ox + x1, self.oy + y1),
            fill=color, outline=tono(color, 0.72) if borde else None,
        )

    def e(self, x0, y0, x1, y1, color, borde=True):
        self.d.ellipse(
            (self.ox + x0, self.oy + y0, self.ox + x1, self.oy + y1),
            fill=color, outline=tono(color, 0.72) if borde else None,
        )

    def linea(self, puntos, color, ancho=1):
        self.d.line([(self.ox + x, self.oy + y) for x, y in puntos], fill=color, width=ancho)

    def caja(self, x, y, w, h, alto, tapa, frente=None, pisa=True, base=None):
        """Un mueble: `x, y, w, h` es lo que ocupa en el suelo; `alto`, lo que
        sube, y `base`, la y en la que se apoya si no es la de su frente."""
        self.vaciar()
        frente = frente or tono(tapa, 0.8)
        # sombra de contacto
        self.d.ellipse((self.ox + x - 3, self.oy + y + h - 5, self.ox + x + w + 5, self.oy + y + h + 5),
                       fill=(0, 0, 0, 46))
        self.r(x, y + h - alto, x + w, y + h, frente)
        self.r(x, y - alto, x + w, y + h - alto, tapa)
        self.cuerpo(x, y - alto, x + w, y + h, y + h if base is None else base)
        if pisa:
            self.bultos.append((x - HOLGURA_LADO, y - HOLGURA_DETRAS, x + w + HOLGURA_LADO, y + h + HOLGURA_DELANTE))
        return x, y - alto, x + w, y + h - alto     # la tapa, para poner cosas encima


def mesa(c, x, y, w=96, h=52, mantel=None):
    t = c.caja(x, y, w, h, 20, mantel or MADERA_CLARA, MADERA)
    # las patas: dos huecos oscuros en la cara de delante
    c.r(x + 8, y + h - 12, x + w - 8, y + h, tono(MADERA_OSCURA, 0.8), borde=False)
    c.r(x, y + h - 20, x + 7, y + h, MADERA)
    c.r(x + w - 7, y + h - 20, x + w, y + h, MADERA)
    return t


def plato(c, x, y, color=TELA):
    c.e(x - 8, y - 5, x + 8, y + 5, color)
    c.e(x - 4, y - 2, x + 4, y + 2, tono(color, 0.93), borde=False)


def silla(c, x, y, color=MADERA):
    c.caja(x, y, 20, 16, 10, tono(color, 1.1), color)
    c.r(x, y - 26, x + 20, y - 10, tono(color, 0.92))      # el respaldo
    c.cuerpo(x, y - 26, x + 20, y - 10, y + 16)


def olla(c, x, y, r=11, color=METAL):
    c.e(x - r, y - r * 0.6, x + r, y + r * 0.6, tono(color, 0.8))
    c.e(x - r + 3, y - r * 0.6 + 2, x + r - 3, y + r * 0.6 - 2, (120, 96, 70), borde=False)


def fogon(c, x, y, ollas=1, w=70):
    t = c.caja(x, y, w, 34, 26, (120, 108, 104), (96, 86, 84))
    c.r(x + 8, y + 34 - 16, x + 26, y + 34 - 4, (224, 140, 70), borde=False)   # la lumbre
    for i in range(ollas):
        olla(c, x + 18 + i * (w - 36) / max(1, ollas - 1) if ollas > 1 else x + w / 2, t[1] + 16, 12 if ollas == 1 else 10)


def estufa(c, x, y):
    c.caja(x, y, 34, 26, 34, (96, 90, 92), (78, 72, 74))
    c.r(x + 9, y + 26 - 20, x + 25, y + 26 - 8, (232, 150, 80), borde=False)
    c.r(x + 14, y - 64, x + 20, y - 34, (86, 80, 82))       # el tubo
    c.cuerpo(x + 14, y - 64, x + 20, y - 34, y + 26)
    # ropa secando al lado
    c.linea([(x + 40, y - 30), (x + 92, y - 30)], TINTA)
    for i, col in enumerate((AZUL, TELA, ROJO)):
        c.r(x + 44 + i * 16, y - 30, x + 56 + i * 16, y - 12, col)


def cama(c, x, y, manta=AZUL):
    # Apoyada por la cabecera: quien se acuesta queda encima.
    t = c.caja(x, y, 54, 84, 14, manta, tono(manta, 0.8), base=y + 4)
    c.r(t[0] + 6, t[1] + 4, t[2] - 6, t[1] + 22, TELA)       # la almohada


def lampara(c, x, y):
    c.caja(x, y, 26, 20, 26, MADERA_CLARA, MADERA)
    c.e(x - 16, y - 62, x + 42, y - 14, (255, 236, 170, 70), borde=False)   # el halo
    c.r(x + 11, y - 44, x + 15, y - 26, METAL)
    c.e(x + 4, y - 58, x + 22, y - 42, AMARILLO)
    c.cuerpo(x + 5, y - 57, x + 21, y - 26, y + 20)


def banco(c, x, y, w=110, cosas="herramientas"):
    t = c.caja(x, y, w, 36, 28, MADERA_CLARA, MADERA)
    c.r(x + 6, y + 36 - 18, x + w - 6, y + 36 - 6, tono(MADERA_OSCURA, 0.9), borde=False)
    if cosas == "herramientas":
        c.r(t[0] + 10, t[1] + 8, t[0] + 34, t[1] + 14, METAL)
        c.r(t[0] + 44, t[1] + 16, t[0] + 52, t[1] + 28, MADERA_OSCURA)
        c.linea([(t[0] + 62, t[1] + 10), (t[2] - 12, t[1] + 24)], TINTA, 2)
    elif cosas == "cordel":
        for i in range(3):
            c.e(t[0] + 12 + i * 26, t[1] + 8, t[0] + 30 + i * 26, t[1] + 26, (214, 190, 140))
    elif cosas == "papeles":
        for i in range(4):
            c.r(t[0] + 8 + i * 24, t[1] + 6 + (i % 2) * 6, t[0] + 26 + i * 24, t[1] + 22 + (i % 2) * 6, TELA)
    elif cosas == "placas":
        for i in range(4):
            c.r(t[0] + 8 + i * 24, t[1] + 6, t[0] + 26 + i * 24, t[1] + 26, (70, 78, 92) if i % 2 else (176, 186, 196))
    return t


def mostrador(c, x, y, w=150):
    t = c.caja(x, y, w, 30, 34, MADERA_CLARA, MADERA)
    for i in range(1, 4):
        c.linea([(x + i * w / 4, y + 30 - 34), (x + i * w / 4, y + 30)], MADERA_OSCURA)
    c.r(t[0] + 14, t[1] + 8, t[0] + 34, t[1] + 22, TELA)     # la libreta
    c.linea([(t[0] + 17, t[1] + 13), (t[0] + 31, t[1] + 13)], TINTA)
    c.linea([(t[0] + 17, t[1] + 17), (t[0] + 31, t[1] + 17)], TINTA)
    return t


def cajas(c, x, y, n=3, color=MADERA):
    for i in range(n):
        c.caja(x + i * 30, y - (i % 2) * 8, 28, 22, 22 + (i % 2) * 8, tono(color, 1.08), color)


def barril(c, x, y):
    c.caja(x, y, 26, 18, 30, tono(MADERA, 1.1), MADERA)
    c.linea([(x, y + 18 - 20), (x + 26, y + 18 - 20)], MADERA_OSCURA, 2)
    c.linea([(x, y + 18 - 8), (x + 26, y + 18 - 8)], MADERA_OSCURA, 2)


def pupitre(c, x, y):
    c.caja(x, y, 40, 22, 16, MADERA_CLARA, MADERA)
    c.caja(x + 10, y + 30, 20, 12, 8, MADERA, MADERA_OSCURA)


def maquina(c, x, y):
    t = c.caja(x, y, 120, 54, 46, (130, 142, 146), (104, 114, 120))
    c.e(t[0] + 12, t[1] + 8, t[0] + 56, t[1] + 44, (96, 104, 110))
    c.e(t[0] + 26, t[1] + 20, t[0] + 42, t[1] + 32, (60, 66, 72))
    c.r(t[0] + 70, t[1] + 12, t[0] + 106, t[1] + 26, (178, 120, 84))
    c.r(x + 120, y + 10, x + 170, y + 22, (120, 128, 132))   # la tubería
    c.cuerpo(x + 120, y + 10, x + 170, y + 22, y + 22)
    c.bultos.append((x + 118, y + 6, x + 172, y + 26))
    for i in range(3):
        c.e(x + 16 + i * 34, y + 54 - 30, x + 30 + i * 34, y + 54 - 16, (226, 214, 180))


def camilla(c, x, y):
    t = c.caja(x, y, 88, 36, 22, TELA, METAL)
    c.r(t[0] + 4, t[1] + 6, t[0] + 24, t[1] + 30, (214, 224, 228))


def guerreros(c, x, y):
    for i, col in enumerate((ROJO, AZUL, VERDE, AMARILLO, ROJO, AZUL, VERDE)):
        px, py = x + (i % 4) * 12 + (i // 4) * 6, y + (i // 4) * 12
        c.e(px - 3, py - 9, px + 3, py - 3, col)
        c.r(px - 3, py - 4, px + 3, py + 3, col)


def piedra_de_afilar(c, x, y):
    c.caja(x, y, 34, 22, 18, MADERA, MADERA_OSCURA)
    c.e(x + 5, y - 34, x + 29, y - 10, (170, 168, 160))
    c.e(x + 14, y - 25, x + 20, y - 19, MADERA_OSCURA)
    c.cuerpo(x + 7, y - 33, x + 27, y - 18, y + 22)


def madera_secando(c, x, y):
    for i in range(4):
        c.caja(x + i * 4, y - i * 5, 100 - i * 8, 10, 8, tono(MADERA_CLARA, 1.0 + 0.04 * i), MADERA, pisa=(i == 0))
    c.bultos.append((x - 2, y - 20, x + 102, y + 12))


# --- lo que va en la pared del fondo (x es el centro; y va de -ALTO_PARED a 0) ---

def ventana(c, x, color=(250, 240, 196)):
    c.r(x - 22, -52, x + 22, -16, MADERA)
    c.r(x - 18, -48, x + 18, -20, color)
    c.linea([(x, -48), (x, -20)], MADERA)
    c.linea([(x - 18, -34), (x + 18, -34)], MADERA)
    # la luz que deja en el suelo
    c.d.polygon([(c.ox + x - 20, c.oy + 4), (c.ox + x + 20, c.oy + 4), (c.ox + x + 34, c.oy + 60), (c.ox + x - 6, c.oy + 60)],
                fill=(255, 244, 200, 54))


def estante(c, x, w=80, que="frascos"):
    for fila in (-46, -24):
        c.r(x - w / 2, fila, x + w / 2, fila + 4, MADERA)
        n = int(w // 13)
        for i in range(n):
            px = x - w / 2 + 4 + i * 13
            if que == "frascos":
                col = (VERDE, AMARILLO, ROJO, (200, 190, 170))[(i + (fila < -30)) % 4]
                c.r(px, fila - 13, px + 9, fila, tono(col, 1.05))
                c.r(px, fila - 15, px + 9, fila - 12, TELA)
            elif que == "legajos":
                col = ((206, 190, 150), (190, 170, 130), (220, 206, 170))[(i + (fila < -30)) % 3]
                c.r(px, fila - 15, px + 10, fila, col)
                c.linea([(px, fila - 8), (px + 10, fila - 8)], ROJO)
            elif que == "cajas":
                c.r(px, fila - 12, px + 11, fila, (92, 98, 110) if (i + (fila < -30)) % 2 else (150, 130, 104))
            elif que == "velas":
                c.r(px + 3, fila - 14, px + 7, fila, (244, 236, 208))
                c.linea([(px + 5, fila - 17), (px + 5, fila - 14)], TINTA)
            elif que == "tornillos":
                c.r(px, fila - 8, px + 10, fila, METAL)


def pizarra(c, x, w=110):
    c.r(x - w / 2, -54, x + w / 2, -14, MADERA)
    c.r(x - w / 2 + 4, -50, x + w / 2 - 4, -18, (74, 92, 84))
    c.linea([(x - w / 2 + 12, -40), (x - 4, -40)], (224, 224, 214))
    c.linea([(x - w / 2 + 12, -32), (x + w / 4, -32)], (224, 224, 214))
    c.e(x + w / 4, -30, x + w / 2 - 10, -22, (92, 108, 100), borde=False)   # lo borrado con la manga


def tablero_de_herramientas(c, x, w=96):
    c.r(x - w / 2, -54, x + w / 2, -14, MADERA_CLARA)
    for i in range(6):
        px = x - w / 2 + 10 + i * 15
        if i == 3:
            c.d.rectangle((c.ox + px - 2, c.oy - 46, c.ox + px + 6, c.oy - 22), outline=tono(MADERA_CLARA, 0.75))  # la que falta
        else:
            c.r(px, -46, px + 4, -30, MADERA_OSCURA)
            c.r(px - 3, -30, px + 7, -22, METAL)


def tableros(c, x, w=150):
    c.r(x - w / 2, -56, x + w / 2, -12, (126, 136, 140))
    for i in range(5):
        px = x - w / 2 + 14 + i * (w - 28) / 4
        c.e(px - 9, -50, px + 9, -32, (232, 226, 204))
        c.linea([(px, -41), (px + 5 - (i % 3) * 4, -47)], ROJO, 2)
        c.r(px - 6, -26, px + 6, -18, (VERDE, AMARILLO, ROJO)[i % 3])


def rueda(c, x):
    c.e(x - 24, -58, x + 24, -10, (238, 228, 200))
    c.d.pieslice((c.ox + x - 24, c.oy - 58, c.ox + x + 24, c.oy - 10), 270, 360, fill=tono(AMARILLO, 1.02), outline=TINTA)
    c.d.pieslice((c.ox + x - 24, c.oy - 58, c.ox + x + 24, c.oy - 10), 0, 90, fill=tono(VERDE, 1.1), outline=TINTA)
    c.d.pieslice((c.ox + x - 24, c.oy - 58, c.ox + x + 24, c.oy - 10), 90, 180, fill=tono(AZUL, 1.1), outline=TINTA)
    c.d.pieslice((c.ox + x - 24, c.oy - 58, c.ox + x + 24, c.oy - 10), 180, 270, fill=tono(ROJO, 1.1), outline=TINTA)
    c.e(x - 3, -37, x + 3, -31, TINTA)


def perchero(c, x, prenda=(120, 104, 96)):
    c.r(x - 20, -50, x + 20, -46, MADERA)
    c.d.polygon([(c.ox + x - 12, c.oy - 46), (c.ox + x - 2, c.oy - 46), (c.ox + x + 6, c.oy - 8), (c.ox + x - 16, c.oy - 12)],
                fill=prenda, outline=tono(prenda, 0.72))


def cordel_colgado(c, x):
    c.e(x - 3, -52, x + 3, -46, METAL)
    c.linea([(x, -46), (x - 4, -34), (x + 3, -24), (x - 2, -12)], (214, 190, 140), 2)
    for y in (-40, -30, -20):
        c.e(x - 3, y - 2, x + 3, y + 2, (190, 166, 118))


def escalera_abajo(c, x, y):
    c.r(x, y, x + 56, y + 44, (70, 60, 56))
    for i in range(5):
        c.r(x + 4, y + 4 + i * 8, x + 52, y + 9 + i * 8, tono((150, 140, 128), 1 - i * 0.13), borde=False)
    c.bultos.append((x, y, x + 56, y + 44))


# Cada cuarto: lo que se pinta y, con el mismo trazo, lo que el juego necesita saber.
# `cosas`: id de casas.ron -> punto del suelo desde el que se mira (se rellena al pintar).
def casa_narrador(c):
    ventana(c, 80); estante(c, 250, 70, "cajas"); perchero(c, 340)
    mesa(c, 150, 110); plato(c, 172, 104); plato(c, 224, 104, (244, 240, 232)); silla(c, 120, 126); silla(c, 256, 126)
    lampara(c, 300, 40); cama(c, 20, 60); banco(c, 250, 190, 100, "cordel")
    return dict(mesa=(198, 180), lampara=(313, 76), cama=(92, 110), banco=(300, 240)), [("clara", 226, 188), ("", 130, 200)]


def casa_edda(c):
    ventana(c, 70); estante(c, 200, 90, "frascos"); ventana(c, 330)
    fogon(c, 40, 40, 1, 76); mesa(c, 150, 120, 120, 56, mantel=(240, 232, 214))
    for px in (166, 204, 242):
        plato(c, px, 108)
    silla(c, 160, 190); silla(c, 228, 190); silla(c, 286, 132); silla(c, 116, 132)
    lampara(c, 340, 44); cajas(c, 330, 196, 2)
    return (dict(mesa=(210, 196), fogon=(78, 92), silla=(318, 168), lampara=(352, 82), frascos=(200, 18)),
            [("edda", 134, 76), ("", 300, 110), ("", 96, 180), ("", 250, 84)])


def casa_orla(c):
    estante(c, 70, 80, "velas"); ventana(c, 190); cordel_colgado(c, 262); ventana(c, 350)
    fogon(c, 20, 44, 3, 110); estufa(c, 300, 40)
    mesa(c, 170, 126, 110, 54); silla(c, 180, 194); silla(c, 240, 194)
    guerreros(c, 70, 170); banco(c, 330, 150, 80, "herramientas"); silla(c, 356, 198)
    c.bultos.append((62, 156, 116, 190))
    return (dict(ollas=(76, 96), estufa=(316, 84), mesa=(150, 170), guerreros=(92, 208), mesa_kai=(316, 200),
                 velas=(70, 18), cordel=(262, 18)),
            [("orla", 150, 84), ("clara", 240, 96), ("ari", 136, 196), ("kai", 396, 214), ("", 290, 220)])


def casa_emil(c):
    estante(c, 80, 90, "cajas"); ventana(c, 210); perchero(c, 310)
    banco(c, 40, 70, 120, "placas"); c.caja(200, 60, 30, 22, 30, METAL, tono(METAL, 0.8))    # el visor
    c.e(204, 16, 226, 34, (70, 78, 92))
    mesa(c, 210, 150, 90, 50); plato(c, 240, 142, (226, 214, 196)); silla(c, 244, 214)
    cama(c, 320, 60, (150, 130, 120)); c.e(150, 196, 166, 206, (226, 214, 196))               # la taza del suelo
    return (dict(placas=(100, 122), visor=(214, 100), taza=(190, 190), abrigo=(310, 18)),
            [("emil", 170, 110), ("", 150, 160)])


def archivo(c):
    estante(c, 70, 100, "legajos"); estante(c, 190, 100, "legajos"); ventana(c, 290); estante(c, 380, 80, "legajos")
    mostrador(c, 130, 190, 170); banco(c, 30, 70, 110, "papeles"); banco(c, 290, 70, 100, "placas")
    escalera_abajo(c, 370, 150); cajas(c, 20, 200, 2)
    return (dict(mostrador=(330, 236), legajos=(190, 18), tabla=(86, 122), mesa_emil=(340, 122), escalera=(352, 214)),
            [("ilse", 214, 168), ("emil", 290, 128), ("vera", 130, 30), ("", 60, 150)])


def taller(c):
    tablero_de_herramientas(c, 80); estante(c, 210, 90, "tornillos"); ventana(c, 330)
    mostrador(c, 40, 170, 150); banco(c, 230, 60, 130, "herramientas"); cajas(c, 300, 190, 3); barril(c, 20, 50)
    return (dict(mostrador=(220, 214), banco=(296, 112), tornillos=(210, 18), herramientas=(96, 18)),
            [("bruno", 110, 150), ("ari", 200, 40), ("kai", 150, 40), ("", 250, 220)])


def carpinteria(c):
    ventana(c, 70); tablero_de_herramientas(c, 200, 80); ventana(c, 340)
    banco(c, 130, 80, 140, "herramientas"); madera_secando(c, 290, 180); piedra_de_afilar(c, 40, 80)
    silla(c, 50, 190, MADERA_OSCURA); cajas(c, 330, 70, 2, MADERA_CLARA)
    return (dict(banco=(200, 132), madera=(270, 214), piedra=(92, 116), silla=(90, 220)),
            [("aron", 200, 60), ("", 150, 190)])


def estacion_bombeo(c):
    tableros(c, 120, 170); ventana(c, 290, (214, 226, 230)); estante(c, 370, 60, "cajas")
    maquina(c, 150, 120); mesa(c, 30, 170, 70, 44); plato(c, 66, 164, TELA); barril(c, 360, 190); barril(c, 330, 204)
    return (dict(tableros=(120, 18), maquina=(210, 200), cuaderno=(66, 236)),
            [("mara", 190, 30), ("", 110, 110)])


def comedor(c):
    pizarra(c, 80, 100); ventana(c, 220); estante(c, 340, 110, "frascos")
    mostrador(c, 250, 50, 170)
    mesa(c, 40, 110, 80, 46); silla(c, 20, 128); silla(c, 124, 128)
    mesa(c, 180, 150, 80, 46); silla(c, 210, 204); silla(c, 262, 166)
    mesa(c, 320, 170, 86, 46, mantel=(226, 214, 190)); plato(c, 344, 162); plato(c, 380, 162); silla(c, 350, 222)
    return (dict(barra=(230, 86), mesa_fondo=(300, 226), mesa_puerta=(150, 214), pizarra=(80, 18)),
            [("joel", 240, 222), ("bruno", 66, 176), ("mara", 150, 110), ("erik", 398, 236), ("", 120, 60)])


def clinica(c):
    rueda(c, 90); ventana(c, 210, (226, 236, 238)); estante(c, 340, 100, "frascos")
    camilla(c, 230, 90); banco(c, 30, 170, 120, "papeles"); mesa(c, 300, 180, 80, 44); silla(c, 330, 236)
    return (dict(rueda=(90, 18), camilla=(274, 146), banco=(170, 200)),
            [("clara", 300, 150), ("", 200, 210)])


def escuela(c):
    pizarra(c, 200, 180); ventana(c, 50); ventana(c, 370)
    for f in range(2):
        for k in range(4):
            pupitre(c, 60 + k * 84, 80 + f * 76)
    c.caja(360, 222, 60, 16, 12, MADERA, MADERA_OSCURA)       # el banco junto a la puerta
    return (dict(pupitres=(190, 140), pizarra=(200, 18), banco=(340, 246)),
            [("ari", 388, 250), ("clara", 300, 246), ("", 130, 40)])


CUARTOS = [
    # casa, nombre, ancho, alto, suelo, pared, x de la puerta, quién lo pinta, si va en espejo
    ("casa_narrador", "Tu casa", 400, 256, "madera", "crema", 200, casa_narrador, False),
    ("casa_edda", "La cocina de Edda", 416, 256, "baldosa", "rosa", 240, casa_edda, False),
    ("casa_orla", "La casa de Orla", 432, 264, "madera", "ocre", 216, casa_orla, False),
    ("casa_emil", "La casa de Emil", 400, 256, "madera", "azul", 150, casa_emil, False),
    ("archivo", "El archivo", 432, 264, "piedra", "gris", 250, archivo, False),
    ("taller", "El taller", 416, 256, "piedra", "crema", 260, taller, False),
    ("carpinteria", "La carpintería de Aron", 416, 256, "madera", "verde", 210, carpinteria, False),
    ("estacion_bombeo", "La estación de bombeo", 416, 264, "piedra", "gris", 300, estacion_bombeo, False),
    ("comedor_viejo_camino", "El comedor del Viejo Camino", 432, 264, "baldosa", "ocre", 150, comedor, False),
    ("clinica_sur", "La clínica del sur", 416, 256, "baldosa", "azul", 240, clinica, False),
    ("escuela", "La escuela", 432, 264, "madera", "verde", 330, escuela, False),
]


def pintar_suelo(d, ox, oy, w, h, suelo):
    claro, oscuro = SUELOS[suelo]
    d.rectangle((ox, oy, ox + w, oy + h), fill=claro)
    rng = np.random.default_rng(len(suelo) * 7 + w)
    if suelo == "madera":
        for y in range(0, h, 16):
            d.line((ox, oy + y, ox + w, oy + y), fill=oscuro)
            for x in rng.integers(20, w - 20, 3):
                d.line((ox + x, oy + y, ox + x, oy + min(h, y + 16)), fill=oscuro)
    else:
        paso = 32 if suelo == "baldosa" else 40
        for y in range(0, h, paso):
            corrida = (y // paso % 2) * paso // 2 if suelo == "piedra" else 0
            d.line((ox, oy + y, ox + w, oy + y), fill=oscuro)
            for x in range(corrida, w, paso):
                d.line((ox + x, oy + y, ox + x, oy + min(h, y + paso)), fill=oscuro)
                if suelo == "baldosa" and (x // paso + y // paso) % 2 == 0:
                    d.rectangle((ox + x + 1, oy + y + 1, ox + min(w, x + paso) - 1, oy + min(h, y + paso) - 1),
                                fill=tono(claro, 0.95))


def todos():
    """Las casas de siempre y, detrás, las de los barrios."""
    import casas_de_barrio

    return CUARTOS + casas_de_barrio.cuartos()


def repartir(cuartos):
    """Dónde va cada cuarto en la hoja: por filas, los altos con los altos."""
    puestos, x, y, fila = {}, 0, 0, 0
    for i in sorted(range(len(cuartos)), key=lambda i: (-cuartos[i][3], i)):
        w = cuartos[i][2] + 2 * MURO + ENTRE_CUARTOS
        h = cuartos[i][3] + ALTO_PARED + 2 * MURO + FELPUDO + ENTRE_CUARTOS
        w, h = -(-w // CELDA) * CELDA, -(-h // CELDA) * CELDA
        if x + w > ANCHO_DE_LA_HOJA:
            x, y, fila = 0, y + fila, 0
        # El suelo empieza en una celda entera: así ninguna queda a medias.
        puestos[i] = (x + 16, y + ALTO_PARED + 16)
        x, fila = x + w, max(fila, h)
    return puestos, (ANCHO_DE_LA_HOJA, y + fila)


def de_pie(c, vacio, lleno, recuadro):
    """La silueta de los muebles de un cuarto: lo que cambió al ponerlos."""
    silueta = np.zeros((lleno.height, lleno.width), bool)
    if vacio:
        cambia = np.abs(np.asarray(lleno).astype(int) - np.asarray(vacio[0])).sum(-1) > 70
        for x0, y0, x1, y1, _ in c.muebles:
            sitio = np.s_[round(max(0, c.oy + y0 - recuadro[1])):round(c.oy + y1 - recuadro[1]) + 1,
                          round(max(0, c.ox + x0 - recuadro[0])):round(c.ox + x1 - recuadro[0]) + 1]
            silueta[sitio] |= binary_fill_holes(cambia[sitio])
    return Image.fromarray((silueta * 255).astype(np.uint8))


def recortar(destino: Path, recuadros) -> None:
    """De la hoja entera, un dibujo por cuarto y otro con sus muebles sueltos:
    el juego solo carga los del cuarto en el que se está."""
    hoja = Image.open(destino / "fondo.png").convert("RGB")
    sueltos = destino / "cuartos"
    sueltos.mkdir(exist_ok=True)
    for casa, recuadro, silueta in recuadros:
        cuarto = hoja.crop(recuadro)
        cuarto.save(sueltos / f"{casa}.png")
        # Donde no hay mueble, nada: así pesa poco y no mancha los bordes.
        muebles = Image.new("RGBA", cuarto.size, (0, 0, 0, 0))
        muebles.paste(cuarto, (0, 0), silueta)
        muebles.save(sueltos / f"{casa}_muebles.png")
    (destino / "fondo.png").unlink()


# Los sitios del guion que quedan dentro de una casa: su zona, cómo se llama, la
# parte del suelo que ocupa y dónde se pone quien esté ahí. En px del cuarto, ya
# vuelto si va en espejo. La tabla de qué casa es de cada uno, en `yssa_core::casas`.
ANEXOS = {
    "carpinteria": ("carpinteria_sala", "Carpintería · sala", (0, 144, 176, 256), (104, 184)),       # junto a la silla
    "archivo": ("archivo_tercer_sotano", "Archivo · tercer sótano", (312, 160, 432, 264), (336, 190)),  # al pie de la escalera
}


def main(destino: Path) -> list:
    """Pinta la hoja y escribe sus datos. Devuelve, de cada cuarto, su casa,
    su recuadro en la hoja y la silueta de sus muebles."""
    destino.mkdir(parents=True, exist_ok=True)
    lista = todos()
    puestos, (ancho, alto) = repartir(lista)
    hoja = Image.new("RGB", (ancho, alto), FUERA)
    d = ImageDraw.Draw(hoja, "RGBA")
    zona = np.zeros((alto, ancho), np.uint8)
    pisable = np.zeros((alto, ancho), bool)
    zonas, puertas, cuartos, recuadros, de_dentro = [], [], [], [], []
    for i, (casa, nombre, w, h, suelo, pared, puerta, pinta, espejo) in enumerate(lista):
        ox, oy = puestos[i]
        # el cuarto: muros, pared del fondo y suelo
        d.rectangle((ox - MURO, oy - ALTO_PARED - MURO, ox + w + MURO, oy + h + MURO), fill=TINTA)
        pintar_suelo(d, ox, oy, w, h, suelo)
        col = PAREDES[pared]
        d.rectangle((ox, oy - ALTO_PARED, ox + w, oy), fill=col)
        d.rectangle((ox, oy - 12, ox + w, oy), fill=tono(col, 0.82))          # el zócalo
        d.rectangle((ox, oy, ox + w, oy + 7), fill=(0, 0, 0, 34))             # la sombra de la pared
        # la puerta: un vano en el muro de delante y el escalón
        d.rectangle((ox + puerta - VANO // 2, oy + h, ox + puerta + VANO // 2, oy + h + MURO + FELPUDO), fill=SUELOS[suelo][1])
        d.rectangle((ox + puerta - VANO // 2 + 5, oy + h + MURO + 4, ox + puerta + VANO // 2 - 5, oy + h + MURO + FELPUDO - 6),
                    fill=tono(PAJA, 0.94), outline=tono(PAJA, 0.8))   # la estera: se ve, sin gritar
        c = Cuarto(d, ox, oy, w, h)
        recuadro = (ox - MURO, oy - ALTO_PARED - MURO, ox + w + MURO + 1, oy + h + MURO + FELPUDO + 1)
        vacio = []
        c.vaciar = lambda: vacio or vacio.append(hoja.crop(recuadro))
        cosas, sitios = pinta(c)
        silueta = de_pie(c, vacio, hoja.crop(recuadro), recuadro)
        bultos, muebles = c.bultos, c.muebles
        if espejo:
            hoja.paste(ImageOps.mirror(hoja.crop(recuadro)), recuadro[:2])
            silueta = ImageOps.mirror(silueta)
            puerta = w - puerta
            cosas = {k: (w - x, y) for k, (x, y) in cosas.items()}
            sitios = [(q, w - x, y) for q, x, y in sitios]
            bultos = [(w - x1, y0, w - x0, y1) for x0, y0, x1, y1 in bultos]
            muebles = [(w - x1, y0, w - x0, y1, b) for x0, y0, x1, y1, b in muebles]
        # lo que se pisa: el suelo menos los muebles, y el vano hasta el escalón
        zona[oy - ALTO_PARED:oy + h + MURO + FELPUDO, ox - MURO:ox + w + MURO] = i + 1
        pisable[oy:oy + h, ox + CELDA:ox + w - CELDA] = True      # sin meter el hombro en la pared
        for x0, y0, x1, y1 in bultos:
            x0, y0, x1, y1 = (int(round(v)) for v in (x0, y0, x1, y1))
            pisable[max(oy, oy + y0):oy + min(h, y1), ox + max(0, x0):ox + min(w, x1)] = False
        pisable[oy + h:oy + h + MURO + FELPUDO, ox + puerta - VANO // 2:ox + puerta + VANO // 2] = True
        if casa in ANEXOS:
            anexo, como, (x0, y0, x1, y1), (qx, qy) = ANEXOS[casa]
            zona[oy + y0:oy + y1, ox + x0:ox + x1] = len(lista) + len(de_dentro) + 1
            de_dentro.append(f'        Zona(id: "{anexo}", nombre: "{como}", forma: Rect(x0: {ox + x0}, y0: {oy + y0}, '
                             f'x1: {ox + x1}, y1: {oy + y1}), color: (200, 150, {len(de_dentro)}), nota: "por dentro"),')
        r, g, b = 40 + i * 5 % 200, 200 - i * 7 % 180, 90 + i * 9 % 150
        zonas.append(f'        Zona(id: "{casa}", nombre: "{nombre}", forma: Rect(x0: {ox - MURO}, y0: {oy - ALTO_PARED}, '
                     f'x1: {ox + w + MURO}, y1: {oy + h + MURO + FELPUDO}), color: ({r}, {g}, {b}), nota: "por dentro"),')
        llegada = (ox + puerta, oy + h - 22)
        salida = (ox + puerta, oy + h + MURO + FELPUDO - 14)
        puertas.append(f'        Puerta(zona: "{casa}", x: {llegada[0]}, y: {llegada[1]}, umbral: ({salida[0]}, {salida[1]}), '
                       f'lado: "S", angulo: 1.571, interior: None),')
        cuartos.append((casa, (ox, oy, ox + w, oy + h), llegada, salida,
                        [(q, round(ox + x), round(oy + y)) for q, x, y in sitios],
                        [(k, round(ox + x), round(oy + y)) for k, (x, y) in cosas.items()],
                        [tuple(round(v) for v in (ox + x0, oy + y0, ox + x1, oy + y1, oy + b)) for x0, y0, x1, y1, b in muebles],
                        (ANEXOS[casa][0], ox + ANEXOS[casa][3][0], oy + ANEXOS[casa][3][1]) if casa in ANEXOS else None))
        recuadros.append((casa, recuadro, silueta))

    # Aguada: grano de papel y manchas suaves, solo dentro de los cuartos (lo
    # de fuera se queda liso, que pesa menos).
    rng = np.random.default_rng(7)
    a = np.asarray(hoja.convert("RGB")).astype(np.float32)
    grano = rng.normal(0, 1, (alto, ancho)).astype(np.float32)
    pequena = Image.fromarray(((rng.random((alto // 32, ancho // 32)) * 255).astype(np.uint8)))
    manchas = np.asarray(pequena.resize((ancho, alto), Image.BICUBIC)).astype(np.float32) / 255 - 0.5
    dentro = np.zeros((alto, ancho), bool)
    for _, (x0, y0, x1, y1), _ in recuadros:
        dentro[y0:y1, x0:x1] = True
    k = (1 + 0.035 * grano + 0.12 * manchas)[..., None]
    a = np.where(dentro[..., None], np.clip(a * k, 0, 255), a)
    suave = Image.fromarray(a.astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.6))
    suave.save(destino / "fondo.png")

    nf, nc = alto // CELDA, ancho // CELDA
    rejilla = np.zeros((nf, nc, 2), np.uint8)
    rejilla[:, :, 0] = zona.reshape(nf, CELDA, nc, CELDA)[:, CELDA // 2, :, CELDA // 2]
    rejilla[:, :, 1] = pisable.reshape(nf, CELDA, nc, CELDA).all(axis=(1, 3))
    (destino / "rejilla.bin").write_bytes(rejilla.tobytes())

    # A cada sitio y a cada cosa se llega andando desde la puerta.
    mal = []
    for casa, _, llegada, salida, sitios, cosas, _, anexo in cuartos:
        visto, cola = set(), [(llegada[0] // CELDA, llegada[1] // CELDA)]
        while cola:
            q = cola.pop()
            if q not in visto and rejilla[q[1], q[0], 1]:
                visto.add(q)
                cola += [(q[0] + dx, q[1] + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))]
        for nombre, x, y in [("salida",) + salida] + sitios + cosas + ([anexo] if anexo else []):
            if (x // CELDA, y // CELDA) not in visto:
                ox, oy = next(s[:2] for k, s, *_ in cuartos if k == casa)
                mal.append(f"{casa}: a «{nombre or 'sitio'}» en ({x - ox}, {y - oy}) no se llega")
    assert not mal, "\n" + "\n".join(mal)

    (destino / "zonas.ron").write_text(
        "// Las casas por dentro: una zona por cuarto, con el id de su casa en el Valle.\n"
        "// Lo escribe tools/arte/interiores.py; no se edita a mano.\n"
        f"MapaValle(\n    tamano: ({ancho}, {alto}),\n    mm_por_px: 0.2,\n    zonas: [\n"
        + "\n".join(zonas + de_dentro) + "\n    ],\n    rutas: [],\n    puertas: [\n" + "\n".join(puertas)
        + "\n    ],\n    capas: [],\n)\n", encoding="utf-8")
    (destino / "rincones.ron").write_text(
        "// Esta hoja no tiene rincones: lo que hay que mirar va en cuartos.ron.\n[]\n", encoding="utf-8")
    lineas = []
    for (casa, suelo, llegada, salida, sitios, cosas, muebles, anexo), (_, dibujo, _) in zip(cuartos, recuadros):
        s = ", ".join(f'("{q}", ({x}, {y}))' for q, x, y in sitios)
        k = ", ".join(f'("{n}", ({x}, {y}))' for n, x, y in cosas)
        m = ", ".join(str(q) for q in muebles)
        lineas.append(f'    Cuarto(casa: "{casa}", dibujo: {dibujo}, suelo: {suelo}, llegada: {llegada}, salida: {salida},\n'
                      f"        sitios: [{s}],\n        cosas: [{k}],\n        muebles: [{m}]" + (f',\n        anexo: Some(("{anexo[0]}", ({anexo[1]}, {anexo[2]})))' if anexo else "") + "),")
    (destino / "cuartos.ron").write_text(
        "// De cada cuarto: el suelo, dónde se aparece al entrar, dónde se pisa para salir, dónde se pone\n"
        "// la gente (con nombre, su sitio; sin nombre, para quien venga), desde dónde se mira cada cosa y\n"
        "// los muebles: el recuadro de cada uno y la y del suelo en la que se apoya. El anexo es un sitio\n"
        "// del guion que está dentro de esa casa, y dónde se pone quien esté ahí.\n"
        "// En px de la hoja. Lo escribe tools/arte/interiores.py; no se edita a mano.\n[\n"
        + "\n".join(lineas) + "\n]\n", encoding="utf-8")
    print(f"{len(cuartos)} cuartos, hoja de {ancho}x{alto}, {int(rejilla[:, :, 1].sum())} celdas pisables")
    return recuadros


if __name__ == "__main__":
    recortar(Path(sys.argv[1]), main(Path(sys.argv[1])))
