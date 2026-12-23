"""Matas, flores, bancales y motas del clima para el mapa del Valle.

Saca assets/arte/valle/vegetacion/vegetacion.png: una rejilla de celdas de
96x128 con el pie de cada dibujo en (48, 122). El orden de las celdas es el
de NOMBRES, y es el que usa crates/yssa_game/src/vegetacion.rs.

Uso: python3 tools/arte/vegetacion.py assets/arte/valle/vegetacion
"""
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

CELDA = (96, 128)
PIE = (48, 122)
COLUMNAS = 6
K = 4  # se dibuja a cuatro veces y se reduce
NOMBRES = [
    "hierba_a", "hierba_b", "hierba_c", "juncos", "helecho", "flor_lila",
    "flor_amarilla", "flor_roja", "arbusto", "mata_de_fibra", "mata_cortada", "frutal",
    "vilano", "sedimento", "bancal", "sembrado", "brote", "mata",
    "maduro_fibra", "maduro_frutal", "gota", "mota", "onda", "bruma",
    "deposito_vacio", "deposito_lleno", "caja_de_piedra", "cajon_de_recortes",
]
VERDES = [(118, 146, 90), (96, 128, 82), (146, 164, 100), (134, 138, 78), (104, 140, 104)]
TIERRA = (146, 114, 88)


def mezcla(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def hoja(d, rnd, base, angulo, largo, ancho, color, curva=0.25):
    """Una hoja larga: nace en `base`, sube con `angulo` (0 = recta) y se dobla."""
    izq, der = [], []
    pasos = 9
    x, y = base
    a = angulo
    for i in range(pasos + 1):
        t = i / pasos
        w = ancho * (1 - t) ** 0.7 * (0.55 + 0.45 * math.sin(min(1, t * 3) * math.pi / 2))
        nx, ny = math.cos(a), math.sin(a)
        izq.append((x - nx * w, y - ny * w))
        der.append((x + nx * w, y + ny * w))
        x += math.sin(a) * largo / pasos
        y -= math.cos(a) * largo / pasos
        a += curva * (1 if angulo >= 0 else -1) * (0.5 + t) / pasos * 4
    tono = mezcla(color, (240, 236, 214), rnd.uniform(0, 0.18))
    d.polygon(izq + der[::-1], fill=tono + (255,))
    # El nervio, a cera: una raya más oscura que no llega a la punta.
    medio = [((p[0] + q[0]) / 2, (p[1] + q[1]) / 2) for p, q in zip(izq, der)][: pasos - 1]
    d.line(medio, fill=mezcla(color, (60, 70, 50), 0.35) + (150,), width=max(1, K // 2))


def mata(d, rnd, n, alto, abre, ancho, colores, base=None, curva=0.25):
    bx, by = base or (PIE[0] * K, PIE[1] * K)
    for i in sorted(range(n), key=lambda _: rnd.random()):
        a = (i / max(1, n - 1) - 0.5) * 2 * abre + rnd.uniform(-0.08, 0.08)
        hoja(d, rnd, (bx + rnd.uniform(-5, 5) * K, by), a, alto * K * rnd.uniform(0.7, 1.0), ancho * K,
             colores[int(rnd.integers(len(colores)))], curva)


def flor(d, rnd, color):
    bx, by = PIE[0] * K, PIE[1] * K
    mata(d, rnd, 5, 30, 0.5, 2.2, VERDES[:2])
    for i in range(3):
        a = (i - 1) * 0.3 + rnd.uniform(-0.1, 0.1)
        alto = rnd.uniform(40, 58) * K
        x, y = bx + math.sin(a) * alto, by - math.cos(a) * alto
        d.line([(bx + (i - 1) * 3 * K, by), (x, y)], fill=VERDES[1] + (255,), width=K + 1)
        r = rnd.uniform(5.5, 7.5) * K
        for p in range(5):
            pa = p * math.tau / 5 + rnd.uniform(0, 0.5)
            px, py = x + math.cos(pa) * r * 0.6, y + math.sin(pa) * r * 0.6
            tono = mezcla(color, (255, 250, 240), rnd.uniform(0, 0.25))
            d.ellipse([px - r * 0.6, py - r * 0.6, px + r * 0.6, py + r * 0.6], fill=tono + (255,))
        d.ellipse([x - r * 0.3, y - r * 0.3, x + r * 0.3, y + r * 0.3], fill=(236, 200, 110, 255))


def manchas(d, rnd, centro, radio, n, colores, aplasta=0.8):
    cx, cy = centro
    for _ in range(n):
        a, rr = rnd.uniform(0, math.tau), radio * math.sqrt(rnd.random())
        x, y = cx + math.cos(a) * rr, cy + math.sin(a) * rr * aplasta
        r = radio * rnd.uniform(0.28, 0.5)
        tono = mezcla(colores[int(rnd.integers(len(colores)))], (240, 236, 214), rnd.uniform(0, 0.2))
        d.ellipse([x - r, y - r * 0.9, x + r, y + r * 0.9], fill=tono + (255,))


def monton(d, rnd, color, ancho, alto, surcos=True):
    bx, by = PIE[0] * K, PIE[1] * K
    d.ellipse([bx - ancho * K, by - alto * K, bx + ancho * K, by + 3 * K], fill=color + (255,))
    d.ellipse([bx - ancho * K * 0.8, by - alto * K * 0.95, bx + ancho * K * 0.5, by - alto * K * 0.3],
              fill=mezcla(color, (255, 240, 215), 0.22) + (255,))
    if surcos:
        for i in range(-2, 3):
            x = bx + i * ancho * K / 3
            d.line([(x - 2 * K, by - alto * K * 0.7), (x + 2 * K, by)], fill=mezcla(color, (70, 50, 40), 0.4) + (170,), width=K)


def estaca(d):
    bx, by = PIE[0] * K + 20 * K, PIE[1] * K
    d.line([(bx, by - 2 * K), (bx, by - 34 * K)], fill=(120, 92, 64, 255), width=2 * K)
    d.line([(bx - 4 * K, by - 30 * K), (bx + 4 * K, by - 30 * K)], fill=(196, 176, 140, 255), width=K + 1)


def pintar(nombre, rnd):
    im = Image.new("RGBA", (CELDA[0] * K, CELDA[1] * K), (0, 0, 0, 0))
    d = ImageDraw.Draw(im, "RGBA")
    bx, by = PIE[0] * K, PIE[1] * K
    if nombre == "hierba_a":
        mata(d, rnd, 9, 36, 0.7, 2.6, VERDES[:3])
    elif nombre == "hierba_b":
        mata(d, rnd, 12, 52, 0.5, 2.4, [VERDES[1], VERDES[4], VERDES[0]])
    elif nombre == "hierba_c":
        mata(d, rnd, 7, 28, 0.9, 3.0, [VERDES[2], VERDES[3]])
    elif nombre == "juncos":
        mata(d, rnd, 7, 86, 0.22, 1.8, [VERDES[1], VERDES[3]], curva=0.08)
        for i in range(3):
            x, y = bx + (i - 1) * 9 * K + rnd.uniform(-2, 2) * K, by - rnd.uniform(74, 92) * K
            d.line([(x, by - 20 * K), (x, y)], fill=VERDES[3] + (255,), width=K + 1)
            d.rounded_rectangle([x - 2.4 * K, y - 15 * K, x + 2.4 * K, y], radius=2 * K, fill=(126, 92, 64, 255))
    elif nombre == "helecho":
        for lado in (-1, 1):
            for j in range(3):
                a = lado * (0.35 + j * 0.33)
                largo = rnd.uniform(40, 56) * K
                puntos = []
                for i in range(12):
                    t = i / 11
                    aa = a + lado * t * 0.5
                    puntos.append((bx + math.sin(aa) * largo * t, by - math.cos(aa) * largo * t))
                d.line(puntos, fill=VERDES[1] + (255,), width=K + 1)
                for i, (x, y) in enumerate(puntos[2:], 2):
                    w = (1 - i / 12) * 9 * K + K
                    for s in (-1, 1):
                        d.ellipse([x - w * 0.45 + s * w * 0.5, y - w * 0.4, x + w * 0.45 + s * w * 0.5, y + w * 0.4],
                                  fill=VERDES[int(rnd.integers(0, 3))] + (255,))
    elif nombre.startswith("flor_"):
        flor(d, rnd, {"lila": (172, 142, 204), "amarilla": (234, 202, 98), "roja": (208, 100, 88)}[nombre[5:]])
    elif nombre == "arbusto":
        d.ellipse([bx - 22 * K, by - 5 * K, bx + 22 * K, by + 3 * K], fill=(84, 96, 80, 70))
        manchas(d, rnd, (bx, by - 26 * K), 26 * K, 34, [VERDES[1], VERDES[0], VERDES[4]])
        manchas(d, rnd, (bx - 6 * K, by - 34 * K), 15 * K, 12, [VERDES[2]])
    elif nombre == "mata_de_fibra":
        mata(d, rnd, 13, 62, 1.05, 4.6, [(126, 158, 132), (104, 142, 122), (150, 172, 138)], curva=0.12)
    elif nombre == "mata_cortada":
        mata(d, rnd, 6, 24, 0.6, 4.2, [(126, 158, 132), (104, 142, 122)], curva=0.1)
        for i in range(-3, 4):
            d.ellipse([bx + i * 5 * K - 2 * K, by - 7 * K, bx + i * 5 * K + 2 * K, by - 3 * K], fill=(206, 214, 176, 255))
    elif nombre in ("frutal", "maduro_frutal"):
        if nombre == "maduro_frutal":
            monton(d, rnd, TIERRA, 30, 12)
        d.polygon([(bx - 3 * K, by - 4 * K), (bx + 3 * K, by - 4 * K), (bx + 2 * K, by - 62 * K), (bx - 2 * K, by - 62 * K)], fill=(128, 98, 72, 255))
        d.line([(bx, by - 44 * K), (bx + 14 * K, by - 62 * K)], fill=(128, 98, 72, 255), width=2 * K)
        manchas(d, rnd, (bx, by - 80 * K), 30 * K, 40, [VERDES[0], VERDES[4], VERDES[2]], aplasta=0.95)
        for _ in range(9):
            a, rr = rnd.uniform(0, math.tau), 26 * K * math.sqrt(rnd.random())
            x, y = bx + math.cos(a) * rr, by - 78 * K + math.sin(a) * rr * 0.9
            d.ellipse([x - 3.4 * K, y - 3.4 * K, x + 3.4 * K, y + 3.4 * K], fill=(214, 122, 78, 255))
    elif nombre == "vilano":
        cx, cy = bx, by - 40 * K
        for i in range(11):
            a = -math.pi / 2 + (i - 5) * 0.26
            d.line([(cx, cy), (cx + math.cos(a) * 15 * K, cy + math.sin(a) * 15 * K)], fill=(250, 246, 232, 230), width=K)
        d.ellipse([cx - 2 * K, cy - K, cx + 2 * K, cy + 5 * K], fill=(150, 118, 84, 255))
    elif nombre == "sedimento":
        monton(d, rnd, (86, 76, 78), 20, 9, surcos=False)
        for _ in range(30):
            x, y = bx + rnd.uniform(-26, 26) * K, by + rnd.uniform(-6, 3) * K
            d.ellipse([x - K, y - K, x + K, y + K], fill=(70, 62, 66, 200))
    elif nombre == "bancal":
        monton(d, rnd, TIERRA, 30, 12)
    elif nombre == "sembrado":
        monton(d, rnd, mezcla(TIERRA, (90, 66, 52), 0.3), 30, 12)
        estaca(d)
    elif nombre == "brote":
        monton(d, rnd, mezcla(TIERRA, (90, 66, 52), 0.3), 30, 12)
        estaca(d)
        mata(d, rnd, 3, 16, 0.5, 3.2, [VERDES[2]], base=(bx, by - 8 * K))
    elif nombre == "mata":
        monton(d, rnd, mezcla(TIERRA, (90, 66, 52), 0.3), 30, 12)
        estaca(d)
        mata(d, rnd, 7, 34, 0.7, 3.6, [VERDES[2], VERDES[0]], base=(bx, by - 8 * K))
    elif nombre == "maduro_fibra":
        monton(d, rnd, mezcla(TIERRA, (90, 66, 52), 0.3), 30, 12)
        mata(d, rnd, 13, 60, 1.0, 4.4, [(126, 158, 132), (104, 142, 122), (150, 172, 138)], base=(bx, by - 8 * K), curva=0.12)
    elif nombre.startswith("deposito"):
        # La pila de piedra de la franja, donde se junta lo que gotea.
        d.ellipse([bx - 26 * K, by - 6 * K, bx + 26 * K, by + 4 * K], fill=(84, 96, 80, 70))
        d.rounded_rectangle([bx - 24 * K, by - 22 * K, bx + 24 * K, by], radius=5 * K, fill=(164, 156, 150, 255))
        d.rounded_rectangle([bx - 24 * K, by - 22 * K, bx + 24 * K, by - 14 * K], radius=4 * K, fill=(190, 184, 176, 255))
        dentro = (156, 196, 214) if nombre.endswith("lleno") else (112, 104, 102)
        d.ellipse([bx - 19 * K, by - 22 * K, bx + 19 * K, by - 13 * K], fill=dentro + (255,))
        if nombre.endswith("lleno"):
            d.arc([bx - 12 * K, by - 20 * K, bx + 6 * K, by - 15 * K], 180, 330, fill=(232, 244, 250, 255), width=K)
        # La canaleta que le llega.
        d.line([(bx + 20 * K, by - 20 * K), (bx + 38 * K, by - 40 * K)], fill=(128, 98, 72, 255), width=3 * K)
    elif nombre == "caja_de_piedra":
        # Donde se guarda la semilla, con su tapa.
        d.ellipse([bx - 18 * K, by - 5 * K, bx + 18 * K, by + 3 * K], fill=(84, 96, 80, 70))
        d.rounded_rectangle([bx - 15 * K, by - 18 * K, bx + 15 * K, by], radius=3 * K, fill=(170, 162, 154, 255))
        d.rounded_rectangle([bx - 17 * K, by - 24 * K, bx + 17 * K, by - 16 * K], radius=3 * K, fill=(196, 190, 180, 255))
        d.line([(bx - 6 * K, by - 20 * K), (bx + 6 * K, by - 20 * K)], fill=(130, 122, 118, 255), width=K + 1)
    elif nombre == "cajon_de_recortes":
        d.ellipse([bx - 20 * K, by - 5 * K, bx + 20 * K, by + 3 * K], fill=(84, 96, 80, 70))
        for i, alto in enumerate([30, 38, 26, 34]):
            x = bx + (i - 1.5) * 7 * K
            d.polygon([(x - 2.5 * K, by - 10 * K), (x + 2.5 * K, by - 10 * K), (x + 4 * K, by - alto * K), (x - K, by - alto * K)],
                      fill=mezcla((196, 160, 112), (150, 112, 76), i / 4) + (255,))
        d.rounded_rectangle([bx - 17 * K, by - 16 * K, bx + 17 * K, by], radius=2 * K, fill=(146, 110, 78, 255))
        d.line([(bx - 17 * K, by - 8 * K), (bx + 17 * K, by - 8 * K)], fill=(112, 84, 60, 255), width=K)
    elif nombre == "gota":
        cx, cy = bx, by - 60 * K
        d.polygon([(cx, cy - 16 * K), (cx + 4 * K, cy), (cx - 4 * K, cy)], fill=(214, 228, 240, 210))
        d.ellipse([cx - 4 * K, cy - 4 * K, cx + 4 * K, cy + 4 * K], fill=(214, 228, 240, 230))
    elif nombre == "mota":
        cx, cy = bx, by - 60 * K
        d.ellipse([cx - 5 * K, cy - 5 * K, cx + 5 * K, cy + 5 * K], fill=(255, 244, 214, 235))
    elif nombre == "onda":
        cx, cy = bx, by - 20 * K
        d.ellipse([cx - 30 * K, cy - 11 * K, cx + 30 * K, cy + 11 * K], outline=(226, 236, 244, 230), width=2 * K)
    elif nombre == "bruma":
        for _ in range(14):
            x, y = bx + rnd.uniform(-26, 26) * K, by - 60 * K + rnd.uniform(-34, 34) * K
            r = rnd.uniform(14, 22) * K
            d.ellipse([x - r, y - r * 0.7, x + r, y + r * 0.7], fill=(246, 244, 238, 70))
    blando = {"bruma": 9, "mota": 2.2, "gota": 0.8, "onda": 1.0}.get(nombre, 0.0)
    if blando:
        im = im.filter(ImageFilter.GaussianBlur(blando * K))
    im = im.resize(CELDA, Image.LANCZOS)
    if nombre in ("gota", "mota", "onda", "bruma", "vilano"):
        return im
    # Grano de cera: el color no cubre igual y deja asomar el papel a rayas.
    a = np.asarray(im, np.float32)
    h, w = a.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    raya = np.sin((xx * 0.9 + yy * 0.55) * 1.7 + rnd.uniform(0, 6)) * 0.5 + 0.5
    grano = rnd.random((h, w)).astype(np.float32)
    claro = np.clip(raya * 0.6 + grano * 0.6 - 0.62, 0, 1)[..., None]
    a[..., :3] = a[..., :3] * (1 - 0.5 * claro) + np.array([244, 238, 220], np.float32) * 0.5 * claro
    return Image.fromarray(a.astype(np.uint8), "RGBA")


def main(salida):
    filas = math.ceil(len(NOMBRES) / COLUMNAS)
    atlas = Image.new("RGBA", (CELDA[0] * COLUMNAS, CELDA[1] * filas), (0, 0, 0, 0))
    for i, nombre in enumerate(NOMBRES):
        rnd = np.random.default_rng(1000 + i)
        atlas.paste(pintar(nombre, rnd), ((i % COLUMNAS) * CELDA[0], (i // COLUMNAS) * CELDA[1]))
    os.makedirs(salida, exist_ok=True)
    atlas.save(os.path.join(salida, "vegetacion.png"))
    print(len(NOMBRES), "celdas", atlas.size)


if __name__ == "__main__":
    main(sys.argv[1])
