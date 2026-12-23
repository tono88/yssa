"""Lo que señala en el mapa por dónde se entra: el felpudo de las casas a las
que se pasa y el portón de tablas de las galerías.

Saca en assets/arte/valle/piezas/:
- felpudo.png (120x72): una esterilla trenzada, vista desde arriba.
- porton.png (160x208): tres tablas, dos travesaños y la tranca.
- bandera.png (64x92): la estaca con el trapo rojo de la brigada, como la de
  la boca, para marcar el camino.
- manta.png (208x176): la manta de la cama de casa, para taparse al dormir.

Son dibujos provisionales de programación, a lápiz de color como el resto.

Uso: python3 tools/arte/puertas.py assets/arte/valle/piezas
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter


def rayado(im, semilla, fuerza=26):
    """Trazo de crayón: grano y rayas finas en diagonal sobre lo pintado."""
    rng = np.random.default_rng(semilla)
    a = np.array(im).astype(np.float32)
    h, w = a.shape[:2]
    grano = rng.normal(0, fuerza * 0.5, (h, w, 1))
    yy, xx = np.mgrid[0:h, 0:w]
    rayas = np.sin((xx + yy * 1.7) * 0.9 + rng.normal(0, 0.8, (h, w))) * fuerza * 0.4
    a[..., :3] = np.clip(a[..., :3] + grano + rayas[..., None], 0, 255)
    return Image.fromarray(a.astype(np.uint8), "RGBA")


def borde_blando(im, cuanto=1.2):
    r, g, b, alfa = im.split()
    return Image.merge("RGBA", (r, g, b, alfa.filter(ImageFilter.GaussianBlur(cuanto))))


def felpudo():
    w, h = 120, 72
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((6, 8, w - 7, h - 9), 10, fill=(178, 96, 70, 255), outline=(104, 58, 44, 255), width=3)
    d.rounded_rectangle((18, 18, w - 19, h - 19), 6, outline=(226, 178, 128, 255), width=3)
    for x in range(26, w - 24, 10):
        d.line((x, 24, x + 6, h - 25), fill=(214, 150, 104, 255), width=2)
    # los flecos de los dos cabos
    for y in range(12, h - 10, 6):
        d.line((2, y, 8, y), fill=(104, 58, 44, 255), width=2)
        d.line((w - 9, y, w - 3, y), fill=(104, 58, 44, 255), width=2)
    return borde_blando(rayado(im, 3))


def porton():
    w, h = 160, 208
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    madera, veta, sombra = (150, 104, 66, 255), (112, 74, 46, 255), (74, 48, 34, 255)
    d.rounded_rectangle((4, 4, w - 5, h - 5), 8, fill=sombra)
    ancho = (w - 24) // 3
    for i in range(3):
        x = 12 + i * ancho
        d.rounded_rectangle((x + 2, 12, x + ancho - 3, h - 13), 5, fill=madera)
        for k in range(3):
            xx = x + 10 + k * (ancho - 20) // 2
            d.line((xx, 20, xx + (k - 1) * 3, h - 22), fill=veta, width=2)
    for y in (46, h - 58):
        d.rounded_rectangle((8, y, w - 9, y + 16), 4, fill=(176, 128, 82, 255), outline=sombra, width=2)
        for x in (22, w // 2, w - 22):
            d.ellipse((x - 3, y + 5, x + 3, y + 11), fill=sombra)
    # la tranca, cruzada
    d.rounded_rectangle((2, h // 2 - 9, w - 3, h // 2 + 9), 5, fill=(196, 150, 98, 255), outline=sombra, width=2)
    return borde_blando(rayado(im, 5, 22))


def manta(fondo="assets/mapas/interiores/fondo.png"):
    """La manta de la cama de casa, para taparse al dormir: del color que la
    cama tiene pintada en la hoja de interiores, con el embozo vuelto."""
    try:
        r, g, b = Image.open(fondo).convert("RGB").getpixel((327, 330))
    except OSError:
        r, g, b = 96, 150, 200
    w, h = 208, 176
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    borde = (int(r * 0.62), int(g * 0.62), int(b * 0.62), 255)
    d.rounded_rectangle((4, 4, w - 5, h - 5), 12, fill=(r, g, b, 255), outline=borde, width=3)
    # el embozo: la vuelta de la sábana, más clara
    d.rounded_rectangle((8, 8, w - 9, 40), 8, fill=(236, 232, 222, 255), outline=borde, width=2)
    # dos pliegues a lo largo
    for x in (w // 3, 2 * w // 3):
        d.line((x, 52, x - 6, h - 14), fill=borde, width=2)
    return borde_blando(rayado(im, 7, fuerza=18))


def bandera():
    w, h = 64, 92
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    # dos piedras que sujetan la estaca
    for x, y, r in ((8, 76, 11), (24, 79, 12)):
        d.ellipse((x - 2, y - 2, x + 2 * r, y + r), fill=(222, 212, 194, 255), outline=(176, 162, 142, 255), width=2)
    d.rounded_rectangle((14, 6, 23, h - 8), 4, fill=(158, 124, 90, 255), outline=(112, 84, 60, 255), width=2)
    d.polygon([(22, 8), (58, 12), (56, 36), (22, 31)], fill=(206, 92, 78, 255), outline=(150, 62, 54, 255))
    d.line((22, 31, 56, 36), fill=(232, 150, 132, 255), width=2)
    return borde_blando(rayado(im, 11, fuerza=20), 0.8)


def main(salida):
    os.makedirs(salida, exist_ok=True)
    felpudo().save(os.path.join(salida, "felpudo.png"))
    porton().save(os.path.join(salida, "porton.png"))
    bandera().save(os.path.join(salida, "bandera.png"))
    manta().save(os.path.join(salida, "manta.png"))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "assets/arte/valle/piezas")
