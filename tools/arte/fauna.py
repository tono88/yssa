"""Los animales del Valle, en acuarela y cera, para el mapa y las grietas.

Saca assets/arte/valle/fauna/fauna.png: una rejilla de celdas de 96x96 con
lo que pisa cada animal en (48, 84). Todos miran a la derecha. El orden de
las celdas es el de NOMBRES, y es el que usa crates/yssa_game/src/fauna.rs.

El perro es el de Joel: tres patas (le falta una de delante) y el mismo
pelo claro que en el rincón del torno (`tools/arte/3d/secretos.py`).

También mira los tejados de `assets/mapas/valle_c0/volumenes.png` y apunta en
perchas.ron en qué puntos del caballete se puede posar un pájaro. Hay que
volver a pasarlo si `relieve.py` cambia las casas.

Uso: python3 tools/arte/fauna.py assets/arte/valle/fauna
"""
import math, os, re, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

CELDA = 96
PIE = (48, 84)
COLUMNAS = 8
K = 4  # se dibuja a cuatro veces y se reduce
PAPEL = (244, 238, 220)
TINTA = (92, 66, 58)

# Lomo, vientre, ala y pico de cada pájaro.
PAJAROS = {
    "pardo": ((158, 122, 92), (232, 214, 186), (122, 90, 70), (206, 150, 84)),
    "azul": ((112, 144, 168), (240, 222, 196), (82, 108, 138), (120, 98, 84)),
    "ocre": ((214, 164, 92), (246, 230, 190), (150, 112, 78), (196, 112, 78)),
}
MARIPOSAS = {
    "ambar": ((228, 160, 84), (246, 214, 140)),
    "lila": ((168, 144, 204), (218, 200, 232)),
    "blanca": ((226, 218, 200), (250, 246, 232)),
}
NOMBRES = (
    [f"{c}_{p}" for c in PAJAROS for p in ("posado", "mira", "pica", "vuela_a", "vuela_b", "vuela_c")]
    + ["alto_a", "alto_b", "alto_c"]
    + [f"mariposa_{c}_{p}" for c in MARIPOSAS for p in "abc"]
    + ["escarabajo_a", "escarabajo_b"]
    + ["lagartija_quieta", "lagartija_a", "lagartija_b"]
    + ["liebre_sentada", "liebre_oreja", "liebre_come", "liebre_salta_a", "liebre_salta_b"]
    + ["rana_quieta", "rana_croa", "rana_salta"]
    + ["perro_sentado", "perro_cola", "perro_echado", "perro_echado_oreja"]
    + [f"perro_anda_{i}" for i in "abcd"]
    + ["perro_huele", "perro_ladra"]
    + ["libelula_a", "libelula_b"]
)


def mezcla(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def curva(puntos, cerrada=True, pasos=10):
    """Una línea suave que pasa por los puntos (Catmull-Rom)."""
    n = len(puntos)
    sale = []
    for i in range(n if cerrada else n - 1):
        p = [puntos[(i + k) % n] if cerrada else puntos[min(max(i + k, 0), n - 1)] for k in (-1, 0, 1, 2)]
        for s in range(pasos):
            t = s / pasos
            sale.append(tuple(
                0.5 * (2 * p[1][e] + (p[2][e] - p[0][e]) * t
                       + (2 * p[0][e] - 5 * p[1][e] + 4 * p[2][e] - p[3][e]) * t * t
                       + (3 * p[1][e] - p[0][e] - 3 * p[2][e] + p[3][e]) * t ** 3)
                for e in (0, 1)))
    if not cerrada:
        sale.append(puntos[-1])
    return sale


class Lienzo:
    """Una celda; se dibuja con el origen en lo que pisa y la y hacia arriba."""

    def __init__(self, rnd):
        self.im = Image.new("RGBA", (CELDA * K, CELDA * K), (0, 0, 0, 0))
        self.rnd = rnd

    def a_px(self, p):
        return ((PIE[0] + p[0]) * K, (PIE[1] - p[1]) * K)

    def forma(self, puntos, color, vientre=None, borde=0.42, recta=False, alfa=255):
        """Una mancha: el color se aguanta en el borde y se aclara dentro."""
        px = [self.a_px(p) for p in (puntos if recta else curva(puntos))]
        mascara = Image.new("L", self.im.size, 0)
        ImageDraw.Draw(mascara).polygon(px, fill=255)
        ys = [p[1] for p in px]
        alto, bajo = min(ys), max(ys)
        w, h = self.im.size
        yy = np.linspace(0, 1, h, dtype=np.float32) * h
        t = np.clip((yy - alto) / max(1.0, bajo - alto), 0, 1)[:, None, None]
        luz = np.array(mezcla(color, PAPEL, 0.20), np.float32)
        otro = np.array(vientre or mezcla(color, TINTA, 0.16), np.float32)
        cuerpo = np.broadcast_to(luz + (otro - luz) * t ** 1.6, (h, w, 3)).copy()
        # Aguada desigual.
        n = Image.fromarray((self.rnd.random((12, 12)) * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC)
        cuerpo *= 0.93 + 0.14 * (np.asarray(n, np.float32)[..., None] / 255)
        # El pigmento se junta en la orilla.
        dentro = mascara.filter(ImageFilter.GaussianBlur(2.2 * K))
        orilla = np.clip(1.0 - (np.asarray(dentro, np.float32) - 128) / 100, 0, 1)[..., None] * borde
        tinta = np.array(mezcla(color, TINTA, 0.72), np.float32)
        cuerpo = cuerpo + (tinta - cuerpo) * orilla
        capa = Image.fromarray(np.clip(cuerpo, 0, 255).astype(np.uint8)).convert("RGBA")
        capa.putalpha(mascara if alfa == 255 else mascara.point(lambda v: v * alfa // 255))
        self.im.alpha_composite(capa)

    def raya(self, puntos, color, ancho, suave=True):
        px = [self.a_px(p) for p in (curva(puntos, False) if suave and len(puntos) > 2 else puntos)]
        d = ImageDraw.Draw(self.im)
        g = max(1, round(ancho * K))
        d.line(px, fill=color + (255,), width=g, joint="curve")
        r = g / 2
        for x, y in (px[0], px[-1]):
            d.ellipse([x - r, y - r, x + r, y + r], fill=color + (255,))

    def punto(self, p, r, color):
        x, y = self.a_px(p)
        ImageDraw.Draw(self.im).ellipse([x - r * K, y - r * K, x + r * K, y + r * K], fill=color + (255,))

    def ojo(self, p, r=1.1):
        self.punto(p, r, (52, 38, 40))
        self.punto((p[0] + r * 0.35, p[1] + r * 0.4), r * 0.36, (252, 248, 238))

    def acabar(self):
        im = self.im.resize((CELDA, CELDA), Image.LANCZOS)
        a = np.asarray(im, np.float32).copy()
        yy, xx = np.mgrid[0:CELDA, 0:CELDA]
        raya = np.sin((xx * 0.9 + yy * 0.55) * 1.7 + self.rnd.uniform(0, 6)) * 0.5 + 0.5
        grano = self.rnd.random((CELDA, CELDA)).astype(np.float32)
        claro = np.clip(raya * 0.5 + grano * 0.55 - 0.62, 0, 1)[..., None]
        a[..., :3] = a[..., :3] * (1 - 0.4 * claro) + np.array(PAPEL, np.float32) * 0.4 * claro
        return Image.fromarray(a.astype(np.uint8), "RGBA")


def girar(puntos, grados, centro=(0, 0)):
    c, s = math.cos(math.radians(grados)), math.sin(math.radians(grados))
    return [(centro[0] + (x - centro[0]) * c - (y - centro[1]) * s,
             centro[1] + (x - centro[0]) * s + (y - centro[1]) * c) for x, y in puntos]


# --- pájaros ------------------------------------------------------------------

def pajaro(l, colores, pose):
    lomo, vientre, ala, pico = colores
    if pose.startswith("vuela"):
        return pajaro_en_vuelo(l, colores, pose[-1])
    inclina = -34 if pose == "pica" else 0
    eje = (0, 7)
    g = lambda ps: girar(ps, inclina, eje)
    # Patas: no se inclinan.
    for x in (-1.2, 2.2):
        l.raya([(x, 6), (x + 0.6, 0.6)], pico, 0.8, False)
        l.raya([(x - 0.8, 0.4), (x + 2.8, 0.4)], pico, 0.7, False)
    # Cola.
    l.forma(g([(-8, 9), (-19, 7.5), (-20.5, 9.6), (-9, 12.5)]), ala)
    # Cuerpo: pecho lleno, espalda en cuesta.
    l.forma(g([(-10, 9), (-6, 5), (1, 3.6), (7.5, 6), (10, 11), (8, 16), (2, 16.5), (-5, 13.5)]), lomo, vientre)
    cab = g([(8, 17.5)])[0]
    if pose == "mira":
        cab = (cab[0] - 1.6, cab[1] + 0.8)
    lado = -1 if pose == "mira" else 1
    ang = inclina * 1.25
    cabeza = [(cab[0] + x * lado, cab[1] + y) for x, y in girar(
        [(-5.2, -2), (-4.6, 3), (-0.6, 5.4), (3.8, 3.6), (5, 0), (3, -3.6), (-1.6, -4.6)], ang)]
    picos = [(cab[0] + x * lado, cab[1] + y) for x, y in girar([(4.2, 1.6), (9, -0.2), (4.4, -1.6)], ang)]
    l.forma(picos, pico, recta=True)
    l.forma(cabeza, lomo, mezcla(lomo, vientre, 0.75))
    ojo = [(cab[0] + x * lado, cab[1] + y) for x, y in girar([(1.8, 0.9)], ang)][0]
    l.ojo(ojo, 1.05)
    # Ala plegada, con dos plumas marcadas.
    l.forma(g([(4.5, 13.4), (1, 8), (-7, 6.8), (-13.5, 8.6), (-6, 13), (0, 15)]), ala)
    for dy in (0, 2.2):
        l.raya(g([(1, 9.6 + dy), (-4, 8.6 + dy), (-9.5, 8.7 + dy * 0.6)]), mezcla(ala, PAPEL, 0.4), 0.6)


def pajaro_en_vuelo(l, colores, fase):
    lomo, vientre, ala, pico = colores
    y0 = {"a": 10, "b": 12, "c": 14}[fase]
    m = lambda ps: [(x, y + y0) for x, y in ps]
    lejos = mezcla(ala, PAPEL, 0.28)
    alas = {
        "a": [(3, 4), (1.5, 13), (-5, 23), (-9.5, 25), (-8.5, 15), (-6, 4)],
        "b": [(4, 3), (0, 8.5), (-9, 11.5), (-19, 10.5), (-12, 5.5), (-5, 1.5)],
        "c": [(3.5, 1), (1, -7), (-5, -14.5), (-9.5, -15.5), (-8.5, -7), (-5, 1.5)],
    }[fase]
    l.forma(m([(x + 4.5, y * 0.92) for x, y in alas]), lejos)
    l.forma(m([(-9, 0), (-21, 1.4), (-20.5, 4.4), (-9, 4)]), ala)
    l.forma(m([(-11, 1.6), (-4, -3), (5, -3.4), (11, 0), (11, 4), (4, 5.4), (-5, 4.6)]), lomo, vientre)
    l.forma(m([(15.5, 4.2), (20.5, 2.6), (15.6, 1.3)]), pico, recta=True)
    l.forma(m([(8, 1), (8.4, 5.6), (12, 7.4), (16, 5.4), (16.4, 2), (12.6, -0.8)]), lomo, mezcla(lomo, vientre, 0.75))
    l.ojo((13.4, 4 + y0), 0.95)
    l.forma(m(alas), ala)
    # Las plumas largas, en claro.
    raiz = (0, 2.5)
    for k in (0.45, 0.7):
        p = alas[2 if k < 0.6 else 3]
        l.raya(m([raiz, (raiz[0] + (p[0] - raiz[0]) * 0.8 - 2 * k, raiz[1] + (p[1] - raiz[1]) * 0.8)]),
               mezcla(ala, PAPEL, 0.38), 0.6, False)


def alto(l, fase):
    """Quien cruza alto, visto desde arriba: va hacia la derecha."""
    color, punta = (150, 146, 156), (104, 98, 116)
    abre = {"a": 1.0, "b": 0.78, "c": 0.52}[fase]
    atras = {"a": 0, "b": 3, "c": 7}[fase]
    c = 30
    m = lambda ps: [(x, y + c) for x, y in ps]
    for s in (1, -1):
        l.forma(m([(7, 1.5 * s), (6 - atras * 0.3, 11 * s * abre), (-1 - atras, 21 * s * abre), (-11 - atras, 31 * s * abre),
                   (-9 - atras, 19 * s * abre), (-5, 9 * s * abre), (-5, 1.5 * s)]), color)
        l.forma(m([(-3 - atras, 23 * s * abre), (-11 - atras, 31 * s * abre), (-9.5 - atras, 21.5 * s * abre)]), punta)
    l.forma(m([(-8, 0), (-21, 5), (-18, 0), (-21, -5)]), punta)
    l.forma(m([(16, 0), (11, 3.4), (0, 3.6), (-11, 1.8), (-11, -1.8), (0, -3.6), (11, -3.4)]), mezcla(color, PAPEL, 0.35))
    l.forma(m([(15, 1.2), (20.5, 0), (15, -1.2)]), (206, 150, 84), recta=True)


# --- lo que revolotea ---------------------------------------------------------

def mariposa(l, colores, fase):
    ala, claro = colores
    abre = {"a": 1.0, "b": 0.62, "c": 0.22}[fase]
    c = 26
    for s in (-1, 1):
        g = lambda ps: [(x * abre * s, y + c) for x, y in ps]
        l.forma(g([(0.4, 0), (6, -2), (8.4, -6.6), (4.6, -9.4), (0.8, -4)]), claro)
        l.forma(g([(0.4, 1), (4, 7.6), (10.4, 9.4), (12, 5), (7.6, 0.4), (0.8, -1)]), ala)
        l.forma(g([(7, 5.4), (9.6, 7.2), (10.2, 4.8), (8, 3.6)]), claro, borde=0.1)
    l.raya([(0, c - 5.6), (0, c + 3.6)], (88, 66, 60), 1.5, False)
    for s in (-1, 1):
        l.raya([(0, c + 3.6), (1.2 * s, c + 6.6), (3 * s, c + 8)], (88, 66, 60), 0.4)


def libelula(l, fase):
    c = 26
    sube = 6 if fase == "a" else 1.5
    for x in (2, -1.6):
        l.forma([(x, c + 0.6), (x + 3.4, c + sube + 4), (x + 1.6, c + sube + 11), (x - 2.4, c + sube + 7)], (206, 226, 232), alfa=170)
        l.forma([(x, c - 0.2), (x + 3, c - sube * 0.6 - 3), (x + 1, c - sube * 0.6 - 9), (x - 2.4, c - sube * 0.6 - 5)], (206, 226, 232), alfa=120)
    l.raya([(4, c), (-4, c + 0.4), (-17, c - 0.6)], (78, 138, 150), 1.6)
    l.punto((5.6, c + 0.2), 2.0, (78, 118, 130))
    l.punto((6.4, c + 0.8), 0.8, (226, 214, 150))


def escarabajo(l, fase):
    d = 1 if fase == "a" else -1
    for i, x in enumerate((-4.4, 0, 4.4)):
        s = d * (1 if i % 2 == 0 else -1)
        l.raya([(x, 3), (x + 1.4 * s, 0.4)], (70, 52, 50), 0.8, False)
        l.raya([(x, 6), (x - 1.4 * s, 9.6)], (110, 88, 80), 0.7, False)
    l.forma([(5, 2), (8.6, 3), (9.4, 5.2), (7.4, 7.4), (5, 7.6)], (96, 74, 66))
    l.forma([(-8.6, 4), (-6, 1), (1, 0.6), (6, 2.4), (6.6, 6), (2.4, 9.2), (-4, 9), (-8, 7)], (116, 128, 84), (70, 84, 66))
    l.raya([(6.4, 5.6), (0, 6.2), (-8, 5.2)], (66, 70, 54), 0.6)
    l.raya([(3, 8), (-2, 8.2)], (214, 216, 170), 0.8, False)
    for s in (0, 1.6):
        l.raya([(8.8, 5.4 + s * 0.4), (11.4, 7 + s)], (70, 52, 50), 0.5, False)


# --- lo que anda por el suelo -------------------------------------------------

def lagartija(l, pose):
    color, claro = (134, 146, 98), (214, 204, 150)
    onda = {"quieta": 0.6, "a": 2.6, "b": -2.6}[pose]
    c = 6
    patas = {"quieta": (3, 3), "a": (5, 0), "b": (0, 5)}[pose]
    for x, s, q in ((6, 1, patas[0]), (6, -1, patas[1]), (-5, 1, patas[1]), (-5, -1, patas[0])):
        l.raya([(x, c), (x + q - 2, c + 4.4 * s), (x + q + 0.6, c + 6 * s)], mezcla(color, TINTA, 0.25), 1.2)
    l.forma([(-9, c - 1.8), (-17, c - 1.3 + onda), (-27, c + onda * 0.4 - onda), (-17, c + 1.3 + onda), (-9, c + 1.8)], color)
    l.forma([(-10, c), (-6, c - 2.9), (2, c - 2.7), (8, c - 2.2), (8, c + 2.2), (2, c + 2.7), (-6, c + 2.9)], color, mezcla(color, TINTA, 0.2))
    l.forma([(7, c - 1.8), (12, c - 2.9), (16.6, c - 0.8), (16.6, c + 0.8), (12, c + 2.9), (7, c + 1.8)], mezcla(color, claro, 0.25))
    l.raya([(9, c), (0, c), (-9, c), (-16, c + onda * 0.9)], claro, 0.9)
    l.punto((12.6, c + 2.1), 0.8, (52, 38, 40))
    l.punto((12.6, c - 2.1), 0.8, (52, 38, 40))


def liebre(l, pose):
    pelo, claro = (176, 142, 106), (240, 226, 202)
    if pose.startswith("salta"):
        lejos = mezcla(pelo, TINTA, 0.22)
        if pose == "salta_a":  # estirada
            l.forma([(10, 14), (18, 10), (25, 9.4), (24, 7.4), (15, 7), (8, 9)], lejos)
            l.forma([(-12, 13), (-20, 8), (-29, 5.4), (-29, 7.6), (-20, 12), (-12, 17)], lejos)
            cuerpo = [(-17, 14), (-12, 9), (0, 8.6), (11, 10), (16, 15), (11, 20), (0, 21), (-12, 20)]
            cab = (17, 19)
        else:  # recogida
            l.forma([(6, 9), (4, 3), (1, 0.4), (4, 0), (8, 4), (11, 9)], lejos)
            l.forma([(-8, 12), (-3, 5), (5, 1), (4, -0.4), (-6, 2), (-13, 9)], lejos)
            cuerpo = [(-14, 13), (-11, 6), (0, 6), (9, 8), (12, 14), (6, 21), (-3, 24), (-11, 20)]
            cab = (13.5, 18)
        orejas = (165, 176)
        l.punto((cuerpo[0][0] - 1.5, cuerpo[0][1] + 3), 2.9, claro)
        l.forma(cuerpo, pelo, claro)
        if pose == "salta_a":
            l.forma([(8, 13), (17, 7), (24, 4.6), (23, 2.8), (13, 4.6), (4, 10)], pelo)
            l.forma([(-9, 17), (-17, 11), (-28, 2), (-30, 3.4), (-22, 12), (-15, 19)], pelo)
        else:
            l.forma([(-12, 17), (-4, 14), (3, 6), (9, 1), (7, -0.4), (-3, 3), (-12, 9)], pelo)
    else:
        come = pose == "come"
        l.punto((-14.5, 6.4), 3.2, claro)
        l.forma([(5, 9), (7.4, 3), (6.4, 0), (10.6, 0), (11, 4), (10, 10)], mezcla(pelo, TINTA, 0.2))
        pecho = 15 if come else 20
        l.forma([(-14, 6), (-10, 1), (2, 0.6), (9, 4), (12, pecho - 5), (8, pecho), (1, 19), (-8, 17.6), (-13.6, 12)], pelo, claro)
        l.forma([(-12, 9), (-6, 12.6), (1, 9), (1.6, 3), (-3, 0.4), (-11, 1.6)], mezcla(pelo, TINTA, 0.06))
        l.forma([(-5, 0), (6, 0), (7, 1.8), (1, 3.2), (-5, 2.8)], pelo)
        l.forma([(6, 10), (7.6, 4), (7, 0), (11, 0), (11.4, 5), (10.6, 11)], pelo)
        cab = (13.4, 12.6) if come else (10.4, 23)
        # El cuello, para que la cabeza no quede suelta.
        l.forma([(1, 17), (8, 9), (12, 10), (cab[0] + 2, cab[1] - 2), (cab[0] - 4, cab[1] + 1)], pelo, claro, borde=0.12)
        orejas = (128, 144) if come else ((104, 60) if pose == "oreja" else (104, 118))
    for i, a in enumerate(orejas):
        r = [(0, -2), (6, -2.7), (14, -1.6), (17, 0.4), (14, 1.9), (6, 2.2), (0, 1.6)]
        base = (cab[0] - 2.6 + i * 0.8, cab[1] + 3)
        ps = [(base[0] + x, base[1] + y) for x, y in girar(r, a)]
        l.forma(ps, mezcla(pelo, TINTA, 0.24 if i == 0 else 0.0), (226, 180, 160) if i else None)
    baja = -30 if pose == "come" else 0
    cara = girar([(-5.4, -1), (-3.8, 4), (1, 5), (5.4, 2.4), (8, -1.4), (5.4, -4), (-0.4, -4.8), (-4.4, -3.8)], baja)
    l.forma([(cab[0] + x, cab[1] + y) for x, y in cara], pelo, claro)
    o, n = girar([(2.4, 1.4), (7.8, -1.2)], baja)
    l.ojo((cab[0] + o[0], cab[1] + o[1]), 1.25)
    l.punto((cab[0] + n[0], cab[1] + n[1]), 0.8, (150, 96, 90))


def rana(l, pose):
    piel, claro = (124, 154, 92), (232, 230, 178)
    if pose == "salta":
        l.forma([(-6, 13), (-14, 8), (-22, 9.4), (-28, 5), (-27, 3.4), (-20, 6.4), (-12, 4), (-3, 8)], mezcla(piel, TINTA, 0.12))
        l.forma([(-9, 11), (-4, 7), (6, 9), (13, 14), (11, 18.6), (4, 19), (-4, 16)], piel, claro)
        l.raya([(7, 10), (13, 7), (16, 7.6)], piel, 1.8)
        l.punto((9, 19), 2.2, piel)
        l.ojo((9.6, 19.4), 1.2)
        return
    hincha = 6.0 if pose == "croa" else 0.6
    l.forma([(-10, 4), (-7, 9.6), (-1, 7.6), (0, 2), (-3, 0), (-10, 0.4)], mezcla(piel, TINTA, 0.10))
    l.forma([(8 + hincha * 0.4, 7.6), (9 + hincha, 4), (6 + hincha * 0.4, 1.4), (2, 3), (3, 7)], claro)
    l.forma([(-9.4, 5), (-6, 1.6), (4, 2), (9.6, 7), (9.4, 10.6), (4, 13), (-3, 12)], piel, claro)
    l.forma([(-10.4, 3), (-8, 7.6), (-2, 7), (0, 3), (-2, 0), (-9, 0)], piel)
    l.raya([(-7, 0.5), (1.6, 0.5)], mezcla(piel, TINTA, 0.2), 1.3, False)
    l.raya([(4, 5), (5.4, 0.6), (8, 0.5)], piel, 1.9)
    l.punto((4.6, 13), 2.4, piel)
    l.ojo((5.2, 13.4), 1.3)
    l.raya([(9.4, 9.2), (5.4, 8.4), (3, 9)], mezcla(piel, TINTA, 0.55), 0.5)


def perro(l, pose):
    """Tres patas: la de delante del lado de acá le falta."""
    pelo, claro, manto = (206, 172, 124), (240, 220, 180), (176, 136, 96)
    lejos = mezcla(pelo, TINTA, 0.24)

    def cabeza(c, baja=0, ladra=False, oreja=False):
        g = lambda ps: [(c[0] + x, c[1] + y) for x, y in girar(ps, baja)]
        l.forma(g([(-4.6, 3), (-3.6 if not oreja else -5, 11), (-0.6, 5.6)]), lejos)
        if ladra:
            l.forma(g([(3, -2.6), (12, -3.8), (12.4, -5.6), (3, -6)]), claro)
        l.forma(g([(-7, -3), (-6.4, 3.6), (-1, 6.8), (4.6, 5), (7, 2.2), (13.4, 1.4), (14.8, -1), (12.6, -2.8), (5, -4.4), (-1.6, -5.6)]), pelo, claro)
        l.forma(g([(-4, 6.6), (-9.4, 4.4), (-10.6, -1.6), (-7.4, -3), (-4, 1.6)]) if not oreja else
                g([(-5.6, 4), (-7.4, 11.6), (-4.4, 12.6), (-0.8, 6.4)]), manto)
        l.punto(g([(14, 0.6)])[0], 1.5, (64, 48, 48))
        l.ojo(g([(4.2, 2)])[0], 1.2)
        l.raya(g([(13, -1.6), (9.4, -2.4), (6, -1.8)]), mezcla(pelo, TINTA, 0.6), 0.5)

    if pose.startswith("echado"):
        l.forma([(-17, 3), (-26, 2), (-31, 5), (-30, 6.6), (-25, 5), (-17, 7)], pelo)
        l.forma([(8, 5), (20, 3.6), (22, 1), (18, 0), (6, 0.4)], pelo, claro)
        l.forma([(-20, 4), (-17, 0), (0, 0), (12, 1), (14, 8), (9, 13.6), (-2, 14), (-13, 13), (-19, 9)], pelo, claro)
        l.forma([(-9, 13.4), (4, 13.8), (8, 10.6), (-2, 9), (-12, 10)], manto, borde=0.15)
        l.forma([(-18, 8), (-11, 11.4), (-4, 7), (-5, 1), (-14, 0)], mezcla(pelo, TINTA, 0.05))
        cabeza((15, 11 if pose == "echado" else 14.4), -10 if pose == "echado" else 4, oreja=pose != "echado")
    elif pose in ("sentado", "cola", "ladra"):
        cola = [(-13, 4), (-21, 3), (-27, 6), (-26, 8), (-20, 6), (-12, 8)] if pose == "sentado" else \
               [(-13, 4), (-20, 8), (-23, 15), (-20.6, 15.8), (-16, 10.6), (-10, 8)]
        l.forma(cola, pelo)
        l.forma([(4, 17), (6, 8), (5, 0), (10.4, 0), (10.4, 9), (11, 18)], lejos)
        l.forma([(-14, 6), (-10, 0.6), (-1, 0.6), (6, 7), (12, 17), (11, 25), (5, 27.4), (-1, 23), (-8, 16)], pelo, claro)
        # El hombro cerrado donde estuvo la otra pata.
        l.raya([(6.4, 15), (8.6, 12.6), (10.8, 14)], mezcla(pelo, TINTA, 0.4), 0.8)
        l.forma([(-1, 22), (-8, 15.4), (-12, 9.6), (-6, 12), (1, 18), (4, 25)], manto, borde=0.15)
        l.forma([(-13, 7), (-7, 12), (0, 8), (1.6, 1.6), (-3, 0), (-12, 0.4)], mezcla(pelo, TINTA, 0.04))
        l.raya([(-7, 0.8), (3.6, 0.8)], pelo, 2.2, False)
        cabeza((11, 31), 14 if pose == "ladra" else 0, ladra=pose == "ladra", oreja=pose == "cola")
    else:
        # A tres patas: la de delante da un salto corto y las de atrás van juntas.
        paso = {"anda_a": 0, "anda_b": 1, "anda_c": 2, "anda_d": 3}.get(pose, 0)
        bota = (0, 1.8, 2.6, 0.8)[paso] if pose != "huele" else 0
        del_, tras = ((5, -4), (1, 1), (-4, 5), (0, 2))[paso] if pose != "huele" else (0, 0)
        alza_d, alza_t = ((0, 0), (0, 2), (3, 0), (4, 0))[paso] if pose != "huele" else (0, 0)
        y = 13 + bota
        l.forma([(-15, y + 6), (-23, y + 9), (-27, y + 15), (-25, y + 16.4), (-20, y + 12.6), (-13, y + 10)], pelo)
        l.forma([(-12, y + 3), (-13 + tras * 0.5, 7 + alza_t), (-14 + tras * 1.3, alza_t), (-9.6 + tras * 1.3, alza_t), (-8.6 + tras * 0.5, 7), (-6, y + 2)], lejos)
        l.forma([(6, y + 4), (7 + del_ * 0.5, 7 + alza_d), (6.4 + del_, alza_d), (11 + del_, alza_d), (11.6 + del_ * 0.5, 7), (13, y + 4)], lejos)
        l.forma([(-17, y + 4), (-13, y - 1.4), (0, y - 0.4), (10, y - 1), (15, y + 5), (12, y + 11), (2, y + 11.4), (-10, y + 11.4), (-16, y + 9)], pelo, claro)
        l.forma([(-10, y + 11), (4, y + 11), (8, y + 8), (-2, y + 6), (-13, y + 7)], manto, borde=0.15)
        l.raya([(7.4, y + 3), (10, y + 0.6), (12.4, y + 2.4)], mezcla(pelo, TINTA, 0.4), 0.8)
        l.forma([(-16, y + 6), (-15 + tras * 0.4, 7 + alza_t), (-18 + tras * 1.6, alza_t), (-13 + tras * 1.6, alza_t), (-10.6 + tras * 0.5, 7), (-6, y + 4), (-9, y + 9)], pelo)
        if pose == "huele":
            l.forma([(8, y + 11), (17, y + 7), (22, y - 1), (17, y - 5), (9, y - 1)], pelo, claro)
            cabeza((19.4, y - 3.4), -30)
        else:
            l.forma([(6, y + 11), (12, y + 18), (18, y + 15), (15, y + 5), (9, y + 4)], pelo, claro)
            cabeza((16, y + 16.6))


def pintar(nombre, rnd):
    l = Lienzo(rnd)
    quien, _, pose = nombre.partition("_")
    if quien in PAJAROS:
        pajaro(l, PAJAROS[quien], pose)
    elif quien == "mariposa":
        color, fase = pose.split("_")
        mariposa(l, MARIPOSAS[color], fase)
    else:
        {"alto": alto, "libelula": libelula, "escarabajo": escarabajo, "lagartija": lagartija,
         "liebre": liebre, "rana": rana, "perro": perro}[quien](l, pose)
    return l.acabar()


def perchas(mapa):
    """Por pieza de `volumenes.ron`: puntos del filo del tejado, desde el pie."""
    texto = open(os.path.join(mapa, "volumenes.ron")).read()
    alfa = np.asarray(Image.open(os.path.join(mapa, "volumenes.png")).convert("RGBA"))[..., 3]
    casas = {int(p) for p in re.findall(r"\(pieza: (\d+),[^\n]*tapa: true\)", texto)}
    piezas = re.findall(r"\(rect: \((\d+), (\d+), (\d+), (\d+)\), ancla: \(([\d.]+), ([\d.]+)\), escala: ([\d.]+)\)", texto)
    lineas = []
    for i, pieza in enumerate(piezas):
        x, y, w, h = map(int, pieza[:4])
        ax, ay, escala = map(float, pieza[4:])
        puntos = []
        for parte in (0.3, 0.5, 0.7):
            columna = alfa[y:y + h, x + int(w * parte)]
            lleno = np.flatnonzero(columna > 150)
            # Un tronco se desvanece hacia arriba: no tiene filo donde posarse.
            if i in casas and len(lleno) and lleno[0] < h * 0.4 and (columna[: lleno[0]] > 8).sum() < 14:
                puntos.append(f"({(int(w * parte) - ax) * escala:.0f}, {(ay - lleno[0] - 1) * escala:.0f})")
        lineas.append(f"    [{', '.join(puntos)}],")
    return "\n".join(["// Dónde se posa un pájaro en cada pieza de volumenes.ron: px a la derecha y hacia arriba",
                      "// de su pie. Lo escribe tools/arte/fauna.py: no se edita a mano.", "[", *lineas, "]", ""])


def main(salida):
    filas = math.ceil(len(NOMBRES) / COLUMNAS)
    atlas = Image.new("RGBA", (CELDA * COLUMNAS, CELDA * filas), (0, 0, 0, 0))
    for i, nombre in enumerate(NOMBRES):
        rnd = np.random.default_rng(2000 + i)
        atlas.paste(pintar(nombre, rnd), ((i % COLUMNAS) * CELDA, (i // COLUMNAS) * CELDA))
    os.makedirs(salida, exist_ok=True)
    atlas.save(os.path.join(salida, "fauna.png"))
    print(len(NOMBRES), "celdas", atlas.size)
    mapa = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/mapas/valle_c0")
    with open(os.path.join(salida, "perchas.ron"), "w") as f:
        f.write(perchas(mapa))


if __name__ == "__main__":
    main(sys.argv[1])
