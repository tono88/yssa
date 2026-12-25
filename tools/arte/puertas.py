"""Lo que señala en el mapa por dónde se entra: el felpudo de las casas a las
que se pasa y el portón de tablas de las galerías.

Saca en assets/arte/valle/piezas/:
- felpudo.png (120x72): una estera de paja gastada, vista desde arriba.
- puerta.png (240x160): la puerta que se abre, de frente y de canto.
- luz_de_puerta.png (96x96): la luz que sale al suelo.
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


PUERTA = (48, 80)   # px por cuadro: el doble de lo que mide en el mapa
CUADROS = 5


def puerta():
    """La puerta de una casa, abriéndose en cinco cuadros. Arriba, de frente: el
    hueco con la luz de dentro y la hoja que cede hacia el fondo. Abajo, de
    canto, para las casas con la puerta a un lado: la hoja que sale del muro."""
    w, h = PUERTA
    madera, canto, sombra = (104, 62, 40, 255), (74, 44, 32, 255), (62, 40, 32, 255)
    im = Image.new("RGBA", (w * CUADROS, h * 2), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    for i in range(CUADROS):
        abre = i / (CUADROS - 1)
        x0 = i * w
        if i:
            d.rectangle((x0 + 6, 8, x0 + w - 8, h - 5), fill=(92, 62, 46, 255))
            for k in range(6):   # la luz de dentro, más clara hacia el suelo
                y = 20 + k * 9
                d.rectangle((x0 + 7, y, x0 + w - 9, h - 5), fill=(146 + k * 18, 100 + k * 18, 62 + k * 13, 255))
            ancho = (w - 14) * (1 - 0.82 * abre)
            alza = 9 * abre
            hoja = [(x0 + 6, 8), (x0 + 6 + ancho, 8 + alza * 0.6), (x0 + 6 + ancho, h - 5 - alza), (x0 + 6, h - 5)]
            d.polygon(hoja, fill=madera, outline=sombra)
            d.line((x0 + 6 + ancho / 2, 10 + alza * 0.3, x0 + 6 + ancho / 2, h - 7 - alza * 0.5), fill=canto, width=2)
            d.ellipse((x0 + 2 + ancho, h * 0.55, x0 + 5 + ancho, h * 0.55 + 4), fill=(222, 176, 96, 255))
        ancho = 5 + 24 * abre
        baja = 8 * abre
        if i:
            hoja = [(x0 + 2, h + 10), (x0 + 2 + ancho, h + 10 + baja), (x0 + 2 + ancho, 2 * h - 12 + baja), (x0 + 2, 2 * h - 12)]
            d.polygon(hoja, fill=madera, outline=sombra)
            d.line((x0 + 2 + ancho / 2, h + 13 + baja / 2, x0 + 2 + ancho / 2, 2 * h - 15 + baja / 2), fill=canto, width=2)
            if i > 1:
                d.ellipse((x0 + ancho - 4, h * 1.55 + baja, x0 + ancho, h * 1.55 + 4 + baja), fill=(222, 176, 96, 255))
    return borde_blando(rayado(im, 13, 18), 0.6)


def luz_de_puerta():
    """La luz que sale al suelo cuando la puerta se abre."""
    n = 96
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32)
    r = np.hypot((xx - n / 2) / (n / 2), (yy - n / 2) / (n / 2))
    a = np.zeros((n, n, 4), np.uint8)
    a[..., :3] = (255, 214, 140)
    a[..., 3] = (np.clip(1 - r, 0, 1) ** 1.5 * 200).astype(np.uint8)
    return Image.fromarray(a, "RGBA")


def felpudo():
    """Una estera de paja gastada: se ve al acercarse, sin gritar."""
    w, h = 120, 72
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.ellipse((8, 8, w - 9, h - 9), fill=(190, 160, 118, 255))
    for k in range(3):   # la paja, trenzada en óvalos
        m = 14 + k * 9
        d.ellipse((m, m * 0.72, w - 1 - m, h - 1 - m * 0.72), outline=(160, 130, 94, 255), width=2)
    im = rayado(im, 3, 22)
    # pisada: el borde se deshace en el papel y el centro está más gastado
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    r = np.hypot((xx - w / 2) / (w / 2 - 6), (yy - h / 2) / (h / 2 - 6))
    a = np.array(im)
    a[..., 3] = (a[..., 3] * np.clip((1.04 - r) / 0.34, 0, 1) * (0.72 + 0.28 * np.clip(r, 0, 1))).astype(np.uint8)
    return borde_blando(Image.fromarray(a, "RGBA"))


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


def manta(fondo="assets/mapas/interiores/cuartos/casa_narrador.png"):
    """La manta de la cama de casa, para taparse al dormir: del color que la
    cama tiene pintada en su cuarto, con el embozo vuelto."""
    try:
        r, g, b = Image.open(fondo).convert("RGB").getpixel((57, 170))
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
    puerta().save(os.path.join(salida, "puerta.png"))
    luz_de_puerta().save(os.path.join(salida, "luz_de_puerta.png"))
    porton().save(os.path.join(salida, "porton.png"))
    bandera().save(os.path.join(salida, "bandera.png"))
    manta().save(os.path.join(salida, "manta.png"))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "assets/arte/valle/piezas")
