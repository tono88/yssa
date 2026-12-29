"""El brote del patio (círculo 6) y lo que se ve cambiar a su alrededor.

Saca en assets/arte/valle/brote:

- `brote.png`: una rejilla de celdas de 192x240 con el pie de cada dibujo en
  (96, 226). Arriba, el brote en sus seis tamaños; en la fila de en medio,
  los mismos con las hojas caídas; abajo, la piedra que se aparta, la vela
  de Ari apagada y encendida, una raya del muro con su fecha y otra con la
  letra de Elin.
- `tierra.png` (la tierra mojada), `charco.png` (el agua parada) y
  `reguero.png` (por donde corre): manchas tumbadas en el suelo.
- `cordel.png`: el cordel tendido, sin nudos; y `nudo.png`, uno.

Los usa crates/yssa_game/src/brote.rs. Son dibujos de programación, a la
espera de los de arte; la cera es la misma de tools/arte/vegetacion.py.

Uso: python3 tools/arte/brote.py assets/arte/valle/brote
"""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

CELDA = (192, 240)
PIE = (96, 226)
K = 3  # se dibuja a tres veces y se reduce
TAMANOS = 6
VERDE = [(112, 150, 84), (134, 170, 96), (92, 130, 80)]
TALLO = (120, 128, 74)
SEPIA = (92, 66, 48)
PIEDRA = (158, 148, 138)


def mezcla(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def cera(im, rnd):
    """Grano de cera: el color no cubre igual y deja asomar el papel a rayas."""
    a = np.asarray(im, np.float32).copy()
    h, w = a.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    raya = np.sin((xx * 0.5 + yy * 0.33) * 1.7 + rnd.uniform(0, 6)) * 0.5 + 0.5
    claro = np.clip(raya * 0.6 + rnd.random((h, w)) * 0.6 - 0.62, 0, 1)[..., None]
    a[..., :3] = a[..., :3] * (1 - 0.5 * claro) + np.array([244, 238, 220]) * 0.5 * claro
    return Image.fromarray(a.astype(np.uint8), "RGBA")


def hoja(d, base, angulo, largo, ancho, color, cae):
    """Una hoja ancha: nace en `base`, sale con `angulo` (0 = arriba) y se vence."""
    izq, der, medio = [], [], []
    x, y = base
    a = angulo
    pasos = 14
    lado = 1 if angulo >= 0 else -1
    for i in range(pasos + 1):
        t = i / pasos
        w = ancho * math.sin(math.pi * t ** 0.75) ** 0.8 if 0 < t < 1 else 0
        nx, ny = math.cos(a), math.sin(a)
        izq.append((x - nx * w, y - ny * w))
        der.append((x + nx * w, y + ny * w))
        medio.append((x, y))
        x += math.sin(a) * largo / pasos
        y -= math.cos(a) * largo / pasos
        a += lado * (0.045 + cae * 0.12)
    borde = izq + der[::-1]
    d.polygon(borde, fill=color + (255,))
    # Media hoja con más luz, el nervio y el borde, a lápiz de cera.
    d.polygon(izq + medio[::-1], fill=mezcla(color, (240, 238, 200), 0.22) + (255,))
    d.line(medio, fill=mezcla(color, (60, 70, 50), 0.45) + (220,), width=K)
    d.line(borde + borde[:1], fill=mezcla(color, SEPIA, 0.55) + (230,), width=K, joint="curve")


def brote(d, rnd, tamano, caido):
    """El brote con 1 + `tamano` pares de hojas; caído, con sed."""
    bx, by = PIE[0] * K, PIE[1] * K
    pares = 1 + tamano
    alto = (34 + 25 * tamano) * K
    cae = 1.0 if caido else 0.0
    # Un montoncito de tierra a los pies.
    d.ellipse([bx - 24 * K, by - 7 * K, bx + 24 * K, by + 5 * K], fill=(138, 108, 84, 255))
    d.ellipse([bx - 18 * K, by - 6 * K, bx + 10 * K, by - 1 * K], fill=(160, 130, 102, 255))
    puntos = []
    for i in range(20):
        t = i / 19
        vence = math.sin(t * 1.4) * (6 + 16 * cae) * K * (0.4 + 0.12 * tamano)
        puntos.append((bx + vence, by - 3 * K - t * alto * (1 - 0.13 * cae)))
    d.line(puntos, fill=TALLO + (255,), width=int((3.2 + 0.7 * tamano) * K), joint="curve")
    d.line(puntos, fill=mezcla(TALLO, SEPIA, 0.45) + (200,), width=K)
    for j in range(pares):
        t = (j + 1) / pares
        x, y = puntos[min(19, int(t * 19))]
        # Las de abajo, más abiertas y más grandes; las de la punta, al sol.
        abre = 1.25 - 0.62 * t + cae * 0.55
        largo = (30 + 3.2 * tamano) * (1.12 - 0.42 * t) * K * (1 if pares > 1 else 0.95)
        for lado in (-1, 1):
            color = VERDE[int(rnd.integers(len(VERDE)))]
            if caido:
                color = mezcla(color, (186, 172, 104), 0.42)
            hoja(d, (x, y), lado * (abre + rnd.uniform(-0.1, 0.1)), largo * rnd.uniform(0.92, 1.05),
                 largo * 0.2, color, cae)


def piedra(d, rnd):
    bx, by = PIE[0] * K, PIE[1] * K
    d.ellipse([bx - 50 * K, by - 12 * K, bx + 56 * K, by + 9 * K], fill=(88, 72, 92, 70))
    borde = []
    for i in range(40):
        a = i / 40 * math.tau
        r = 1 + 0.05 * math.sin(a * 3 + 1) + 0.03 * math.sin(a * 5)
        borde.append((bx + math.cos(a) * 48 * r * K, by - 25 * K + math.sin(a) * (27 if math.sin(a) > 0 else 32) * r * K))
    d.polygon(borde, fill=PIEDRA + (255,))
    d.ellipse([bx - 36 * K, by - 52 * K, bx + 26 * K, by - 22 * K], fill=mezcla(PIEDRA, (246, 238, 222), 0.4) + (255,))
    for _ in range(26):
        x, y = bx + rnd.uniform(-34, 34) * K, by - 25 * K + rnd.uniform(-20, 18) * K
        d.line([(x, y), (x + 5 * K, y - 2 * K)], fill=mezcla(PIEDRA, SEPIA, 0.35) + (120,), width=K)
    d.line(borde + borde[:1], fill=mezcla(PIEDRA, SEPIA, 0.7) + (235,), width=2 * K, joint="curve")


def vela(d, encendida):
    bx, by = PIE[0] * K, PIE[1] * K
    # El trapo en que vino envuelta, abierto a los pies.
    d.polygon([(bx - 26 * K, by), (bx - 10 * K, by - 8 * K), (bx + 14 * K, by - 7 * K), (bx + 28 * K, by + 2 * K), (bx + 4 * K, by + 6 * K)],
              fill=(206, 188, 164, 255), outline=SEPIA + (200,))
    d.rounded_rectangle([bx - 8 * K, by - 40 * K, bx + 8 * K, by - 3 * K], radius=3 * K, fill=(246, 236, 212, 255), outline=SEPIA + (220,), width=K)
    d.line([(bx - 4 * K, by - 38 * K), (bx - 4 * K, by - 8 * K)], fill=(226, 208, 176, 255), width=2 * K)
    d.line([(bx, by - 40 * K), (bx + K, by - 47 * K)], fill=(70, 52, 42, 255), width=K + 1)
    if encendida:
        d.polygon([(bx, by - 72 * K), (bx + 8 * K, by - 52 * K), (bx, by - 44 * K), (bx - 7 * K, by - 52 * K)], fill=(246, 178, 74, 255))
        d.ellipse([bx - 4 * K, by - 58 * K, bx + 4 * K, by - 46 * K], fill=(255, 238, 170, 255))


def raya(d, rnd, color):
    """Una raya en el muro, a la altura de lo que medía, y su fecha al lado."""
    bx, by = PIE[0] * K, PIE[1] * K
    d.line([(bx - 60 * K, by - 2 * K), (bx + 2 * K, by - 4 * K)], fill=color + (255,), width=6 * K)
    x = bx + 12 * K
    for _ in range(4):
        # La fecha no se lee: son garabatos, como se ven de lejos.
        w = rnd.uniform(8, 13) * K
        d.line([(x, by - 2 * K), (x + w * 0.4, by - 14 * K), (x + w * 0.7, by - 3 * K), (x + w, by - 9 * K)], fill=color + (240,), width=3 * K, joint="curve")
        x += w + 3 * K


def lienzo(tam):
    im = Image.new("RGBA", (tam[0] * K, tam[1] * K), (0, 0, 0, 0))
    return im, ImageDraw.Draw(im, "RGBA")


def acabar(im, tam, rnd):
    return cera(im.resize(tam, Image.LANCZOS), rnd)


def mancha(tam, color, rnd, fuerza, blando, bordes=0.0):
    """Una aguada tumbada: borde irregular y, si se pide, más oscuro."""
    w, h = tam
    yy, xx = np.mgrid[0:h, 0:w]
    x, y = (xx - w / 2) / (w / 2), (yy - h / 2) / (h / 2)
    a = np.arctan2(y, x)
    r = np.hypot(x, y)
    fases = rnd.uniform(0, math.tau, 4)
    limite = 0.78 + sum(0.05 / (i + 1) * np.sin(a * (i + 2) + f) for i, f in enumerate(fases))
    dentro = np.clip((limite - r) / blando, 0, 1)
    orilla = np.exp(-(((limite - r) - 0.05) / 0.05) ** 2) * bordes
    alfa = np.clip(dentro * fuerza + orilla * dentro, 0, 1)
    out = np.zeros((h, w, 4), np.uint8)
    out[..., :3] = color
    out[..., 3] = (alfa * 255).astype(np.uint8)
    return Image.fromarray(out, "RGBA")


def main(salida):
    os.makedirs(salida, exist_ok=True)
    atlas = Image.new("RGBA", (CELDA[0] * TAMANOS, CELDA[1] * 3), (0, 0, 0, 0))
    for fila, caido in enumerate((False, True)):
        for t in range(TAMANOS):
            rnd = np.random.default_rng(300 + t)
            im, d = lienzo(CELDA)
            brote(d, rnd, t, caido)
            atlas.paste(acabar(im, CELDA, rnd), (t * CELDA[0], fila * CELDA[1]))
    sueltos = [
        lambda d, r: piedra(d, r),
        lambda d, r: vela(d, False),
        lambda d, r: vela(d, True),
        lambda d, r: raya(d, r, (150, 74, 54)),
        lambda d, r: raya(d, r, (64, 88, 120)),
    ]
    for i, dibujar in enumerate(sueltos):
        rnd = np.random.default_rng(400 + i)
        im, d = lienzo(CELDA)
        dibujar(d, rnd)
        atlas.paste(acabar(im, CELDA, rnd), (i * CELDA[0], 2 * CELDA[1]))
    atlas.save(os.path.join(salida, "brote.png"))

    rnd = np.random.default_rng(7)
    mancha((320, 220), (96, 70, 52), rnd, 0.62, 0.35).save(os.path.join(salida, "tierra.png"))
    agua = mancha((300, 200), (128, 160, 178), rnd, 0.62, 0.05, bordes=0.4)
    d = ImageDraw.Draw(agua, "RGBA")
    d.arc([70, 50, 190, 110], 190, 320, fill=(238, 246, 250, 210), width=4)
    d.arc([150, 100, 240, 150], 200, 330, fill=(238, 246, 250, 160), width=3)
    agua.save(os.path.join(salida, "charco.png"))
    im, d = lienzo((80, 240))
    curva = [((40 + 9 * math.sin(i / 5)) * K, (6 + i * 5.7) * K) for i in range(41)]
    for i, (x, y) in enumerate(curva):
        w = (15 - i * 0.24) * K
        d.ellipse([x - w, y - w * 0.7, x + w, y + w * 0.7], fill=(128, 160, 178, 150))
    d.line(curva[2:30], fill=(236, 244, 248, 190), width=2 * K, joint="curve")
    im.filter(ImageFilter.GaussianBlur(K)).resize((80, 240), Image.LANCZOS).save(os.path.join(salida, "reguero.png"))

    # El cordel: una cuerda suelta en el suelo, a lo largo.
    ancho, alto = 960, 72
    im, d = lienzo((ancho, alto))
    curva = [(x * K, (36 + 9 * math.sin(x / 150) + 4 * math.sin(x / 47)) * K) for x in range(6, ancho - 5, 6)]
    d.line([(x + 2 * K, y + 5 * K) for x, y in curva], fill=(88, 72, 92, 80), width=6 * K, joint="curve")
    d.line(curva, fill=(196, 152, 88, 255), width=7 * K, joint="curve")
    for i in range(0, len(curva) - 1):
        x, y = curva[i]
        d.line([(x - 2 * K, y + 3 * K), (x + 2 * K, y - 3 * K)], fill=(132, 94, 52, 230), width=K)
    acabar(im, (ancho, alto), np.random.default_rng(9)).save(os.path.join(salida, "cordel.png"))
    im, d = lienzo((48, 48))
    d.ellipse([9 * K, 13 * K, 41 * K, 43 * K], fill=(88, 72, 92, 80))
    d.ellipse([8 * K, 8 * K, 40 * K, 38 * K], fill=(186, 138, 74, 255), outline=SEPIA + (235,), width=2 * K)
    d.arc([12 * K, 10 * K, 38 * K, 40 * K], 200, 300, fill=(236, 204, 140, 255), width=3 * K)
    d.line([(14 * K, 30 * K), (34 * K, 16 * K)], fill=(120, 84, 48, 230), width=2 * K)
    acabar(im, (48, 48), np.random.default_rng(10)).save(os.path.join(salida, "nudo.png"))


if __name__ == "__main__":
    main(sys.argv[1])
