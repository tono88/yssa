#!/usr/bin/env python3
"""Pinta la miniatura de la consola con las láminas de la portada.

    tools/switch/icono.py [copia grande.png]

Deja `icono.jpg` (256×256, lo que pide el menú de la consola).
"""

import sys
from pathlib import Path

from PIL import Image, ImageEnhance, ImageFilter

AQUI = Path(__file__).resolve().parent
PORTADA = AQUI.parents[1] / "assets/arte/portada"
LADO = 1024


def pon(lienzo, nombre, ancho, x, y):
    """La lámina, a este ancho y con su esquina aquí."""
    lamina = Image.open(PORTADA / f"{nombre}.png").convert("RGBA")
    alto = round(lamina.height * ancho / lamina.width)
    lamina = lamina.resize((ancho, alto), Image.Resampling.LANCZOS)
    capa = Image.new("RGBA", lienzo.size)
    capa.paste(lamina, (x, y))
    lienzo.alpha_composite(capa)
    return capa


def main():
    m = Image.new("RGBA", (LADO, LADO), (250, 236, 196, 255))
    pon(m, "cielo", 2000, -500, -130)
    pon(m, "lejos", 1700, -340, -60)
    pon(m, "medio", 1500, -70, 0)
    pon(m, "valle", 1900, -560, -100)
    pon(m, "ventanas", 1900, -560, -100)
    pon(m, "rayos", 1400, -150, 0)
    # Los dos de espaldas, grandes: es lo que se reconoce en pequeño.
    pon(m, "loma", 2350, -330, -442)
    pon(m, "cerca", 1720, -100, -20)
    pon(m, "hojas", 1500, -240, -10)
    m = ImageEnhance.Color(m).enhance(1.25)
    m = ImageEnhance.Contrast(m).enhance(1.06)
    # El título, con papel claro detrás para leerse sobre los troncos.
    suelto = Image.new("RGBA", m.size)
    titulo = pon(suelto, "logotipo", 880, 72, 48).getchannel("A")
    halo = titulo.filter(ImageFilter.MaxFilter(25)).filter(ImageFilter.GaussianBlur(16))
    papel = Image.new("RGBA", m.size, (255, 248, 226, 255))
    papel.putalpha(halo.point(lambda v: min(255, round(v * 1.1))))
    m.alpha_composite(papel)
    m.alpha_composite(suelto)
    m = m.convert("RGB")
    if len(sys.argv) > 1:
        m.save(sys.argv[1])
    pequena = m.resize((256, 256), Image.Resampling.LANCZOS)
    pequena.save(AQUI / "icono.jpg", quality=93, subsampling=0)


main()
