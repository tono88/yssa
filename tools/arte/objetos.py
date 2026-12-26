"""Lo que la gente lleva en la mano, a cera, para el mapa y las vistas.

Saca assets/arte/valle/objetos/objetos.png: una rejilla de celdas de 64x64
con cada objeto centrado. El orden de las celdas es el de NOMBRES, y es el
que usa crates/yssa_game/src/gestos.rs.

Uso: python3 tools/arte/objetos.py assets/arte/valle/objetos
"""
import math, os, random, sys
import numpy as np
from PIL import Image, ImageDraw

CELDA = 64
COLUMNAS = 5
K = 4  # se dibuja a cuatro veces y se reduce
NOMBRES = [
    "fibra", "semilla", "sedimento", "madera", "fruto",
    "cordel", "cuerda", "tabla", "vela", "pan",
    "taza", "cuaderno", "regadera", "herramienta", "cesto",
    "olla", "placa", "mochila", "trapo", "lampara",
]
SEPIA = (92, 66, 48)


def oscuro(c, t=0.3):
    return tuple(int(v * (1 - t)) for v in c)


def claro(c, t=0.3):
    return tuple(int(v + (255 - v) * t) for v in c)


class Cera:
    """Un lienzo que rellena con trazos de cera y perfila en sepia."""

    def __init__(self, rnd):
        self.im = Image.new("RGBA", (CELDA * K, CELDA * K), (0, 0, 0, 0))
        self.rnd = rnd

    def forma(self, puntos=None, caja=None, color=(200, 180, 120), borde=True):
        capa = Image.new("L", self.im.size, 0)
        d = ImageDraw.Draw(capa)
        puntos = [(x * K, y * K) for x, y in puntos] if puntos else None
        caja = [v * K for v in caja] if caja else None
        if puntos:
            d.polygon(puntos, fill=255)
        else:
            d.ellipse(caja, fill=255)
        # El relleno: el color liso y, encima, rayas de cera más claras y más oscuras.
        relleno = Image.new("RGBA", self.im.size, color + (255,))
        r = ImageDraw.Draw(relleno)
        for _ in range(46):
            x = self.rnd.uniform(-40, CELDA * K)
            y = self.rnd.uniform(0, CELDA * K)
            largo = self.rnd.uniform(30, 90)
            tono = claro(color, self.rnd.uniform(0.1, 0.35)) if self.rnd.random() < 0.6 else oscuro(color, self.rnd.uniform(0.08, 0.22))
            r.line([(x, y), (x + largo, y - largo * 0.8)], fill=tono + (150,), width=self.rnd.choice([3, 4, 6]))
        self.im.paste(relleno, (0, 0), capa)
        if borde:
            b = ImageDraw.Draw(self.im)
            linea = oscuro(color, 0.45)
            if puntos:
                b.line(puntos + [puntos[0]], fill=linea + (230,), width=5, joint="curve")
            else:
                b.ellipse(caja, outline=linea + (230,), width=5)

    def raya(self, puntos, color=SEPIA, ancho=1.4):
        d = ImageDraw.Draw(self.im)
        d.line([(x * K, y * K) for x, y in puntos], fill=color + (235,), width=int(ancho * K), joint="curve")

    def fin(self):
        im = self.im.resize((CELDA, CELDA), Image.LANCZOS)
        # El grano del papel: la cera no llega a todos los poros.
        a = np.array(im).astype(np.float32)
        grano = np.random.default_rng(self.rnd.randint(0, 9999)).random((CELDA, CELDA))
        a[..., 3] *= np.where(grano > 0.93, 0.72, 1.0)
        return Image.fromarray(a.astype(np.uint8))


def arco(cx, cy, rx, ry, a0, a1, n=14):
    return [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def pintar(nombre, rnd):
    c = Cera(rnd)
    if nombre == "fibra":
        for i, x in enumerate([22, 27, 32, 37, 42]):
            c.forma(puntos=[(x - 2, 52), (x + 2, 52), (x + 3 + (i - 2) * 3, 14), (x - 1 + (i - 2) * 3, 12)], color=(134, 158, 96))
        c.forma(puntos=[(20, 40), (44, 40), (44, 45), (20, 45)], color=(196, 168, 116))
    elif nombre == "semilla":
        for x, y in [(24, 36), (34, 30), (40, 40), (30, 44)]:
            c.forma(caja=[x - 5, y - 4, x + 5, y + 4], color=(176, 140, 92))
    elif nombre == "sedimento":
        c.forma(puntos=[(14, 46), (22, 30), (32, 24), (44, 30), (50, 46)], color=(170, 160, 150))
        c.raya([(24, 40), (32, 34), (40, 40)], oscuro((170, 160, 150), 0.3))
    elif nombre == "madera":
        c.forma(puntos=[(12, 40), (48, 26), (52, 34), (16, 48)], color=(178, 132, 88))
        c.forma(puntos=[(14, 30), (46, 38), (44, 46), (12, 38)], color=(196, 150, 100))
    elif nombre == "fruto":
        c.forma(caja=[18, 22, 46, 50], color=(214, 120, 96))
        c.raya([(32, 22), (34, 14)], (96, 128, 82), 1.6)
        c.forma(puntos=[(34, 15), (44, 11), (40, 19)], color=(118, 146, 90))
    elif nombre == "cordel":
        c.raya(arco(32, 34, 14, 12, 0, 360, 24), (196, 168, 116), 2.6)
        c.raya(arco(32, 34, 8, 7, 0, 360, 20), (176, 146, 96), 2.2)
        for a in (40, 150, 260):
            x, y = 32 + 14 * math.cos(math.radians(a)), 34 + 12 * math.sin(math.radians(a))
            c.forma(caja=[x - 3, y - 3, x + 3, y + 3], color=(150, 118, 76))
        c.raya([(44, 40), (52, 50)], (196, 168, 116), 2.4)
    elif nombre == "cuerda":
        for r in (16, 11, 6):
            c.raya(arco(32, 34, r, r * 0.8, 0, 360, 26), (170, 134, 90), 3.4)
        c.raya([(46, 38), (54, 52)], (170, 134, 90), 3.4)
    elif nombre == "tabla":
        c.forma(puntos=[(10, 26), (54, 22), (55, 40), (11, 44)], color=(190, 148, 100))
        c.raya([(14, 32), (50, 28)], oscuro((190, 148, 100), 0.25), 0.9)
        c.raya([(15, 39), (51, 35)], oscuro((190, 148, 100), 0.25), 0.9)
    elif nombre == "vela":
        c.forma(puntos=[(26, 28), (38, 28), (39, 52), (25, 52)], color=(236, 222, 186))
        c.raya([(32, 28), (32, 22)], SEPIA, 1.2)
        c.forma(puntos=[(32, 8), (37, 18), (32, 23), (27, 18)], color=(242, 176, 86), borde=False)
    elif nombre == "pan":
        c.forma(puntos=arco(32, 36, 20, 12, 0, 360, 22), color=(206, 158, 98))
        for x in (24, 32, 40):
            c.raya([(x - 3, 30), (x + 3, 38)], oscuro((206, 158, 98), 0.3), 1.3)
    elif nombre == "taza":
        c.forma(puntos=[(18, 24), (42, 24), (39, 48), (21, 48)], color=(226, 214, 196))
        c.raya(arco(43, 34, 7, 7, -80, 80), oscuro((226, 214, 196), 0.45), 2.2)
        c.raya([(26, 18), (28, 12), (26, 8)], (190, 184, 176), 1.0)
        c.raya([(33, 18), (35, 12), (33, 7)], (190, 184, 176), 1.0)
    elif nombre == "cuaderno":
        c.forma(puntos=[(16, 16), (46, 14), (48, 50), (18, 52)], color=(150, 110, 84))
        c.forma(puntos=[(21, 19), (45, 17), (46, 47), (22, 49)], color=(240, 232, 210))
        for y in (26, 32, 38):
            c.raya([(26, y), (41, y - 1)], (150, 140, 128), 0.8)
        c.raya([(44, 44), (54, 30)], (214, 150, 80), 2.0)
    elif nombre == "regadera":
        c.forma(puntos=[(18, 26), (40, 26), (42, 50), (16, 50)], color=(134, 164, 176))
        c.raya([(41, 34), (54, 22)], oscuro((134, 164, 176), 0.4), 2.4)
        c.raya(arco(20, 26, 10, 10, 180, 300), oscuro((134, 164, 176), 0.4), 2.0)
    elif nombre == "herramienta":
        c.forma(puntos=[(29, 22), (35, 22), (36, 54), (28, 54)], color=(178, 132, 88))
        c.forma(puntos=[(16, 12), (48, 12), (48, 24), (16, 24)], color=(150, 150, 156))
    elif nombre == "cesto":
        c.forma(puntos=[(12, 30), (52, 30), (46, 52), (18, 52)], color=(200, 164, 104))
        c.raya(arco(32, 30, 16, 16, 180, 360), oscuro((200, 164, 104), 0.4), 2.2)
        for x in (22, 32, 42):
            c.raya([(x, 32), (x, 50)], oscuro((200, 164, 104), 0.3), 0.9)
        c.raya([(16, 40), (48, 40)], oscuro((200, 164, 104), 0.3), 0.9)
    elif nombre == "olla":
        c.forma(puntos=[(14, 28), (50, 28), (46, 50), (18, 50)], color=(122, 116, 118))
        c.forma(puntos=[(12, 22), (52, 22), (52, 28), (12, 28)], color=(146, 140, 140))
        c.forma(caja=[28, 14, 36, 22], color=(146, 140, 140))
    elif nombre == "placa":
        c.forma(puntos=[(14, 18), (50, 16), (51, 46), (15, 48)], color=(70, 78, 92))
        c.forma(caja=[24, 24, 34, 34], color=(214, 208, 196), borde=False)
        c.forma(caja=[36, 32, 43, 39], color=(190, 184, 176), borde=False)
    elif nombre == "mochila":
        c.forma(puntos=arco(32, 34, 16, 18, 0, 360, 22), color=(120, 138, 110))
        c.forma(puntos=[(22, 34), (42, 34), (41, 48), (23, 48)], color=(146, 160, 130))
        c.raya(arco(32, 16, 6, 5, 180, 360), oscuro((120, 138, 110), 0.4), 2.0)
    elif nombre == "trapo":
        c.forma(puntos=[(14, 30), (30, 20), (50, 28), (48, 46), (30, 52), (16, 46)], color=(222, 206, 184))
        c.raya([(22, 30), (40, 44)], (176, 110, 98), 1.2)
        c.raya([(34, 26), (46, 38)], (176, 110, 98), 1.2)
    elif nombre == "lampara":
        c.raya(arco(32, 18, 8, 8, 180, 360), SEPIA, 1.8)
        c.forma(puntos=[(22, 22), (42, 22), (44, 46), (20, 46)], color=(244, 214, 132))
        c.forma(puntos=[(18, 46), (46, 46), (44, 52), (20, 52)], color=(120, 100, 84))
        c.forma(puntos=[(24, 18), (40, 18), (42, 23), (22, 23)], color=(120, 100, 84))
    return c.fin()


def main(salida):
    filas = math.ceil(len(NOMBRES) / COLUMNAS)
    hoja = Image.new("RGBA", (COLUMNAS * CELDA, filas * CELDA), (0, 0, 0, 0))
    for i, nombre in enumerate(NOMBRES):
        np.random.seed(i)
        hoja.paste(pintar(nombre, random.Random(1000 + i)), ((i % COLUMNAS) * CELDA, (i // COLUMNAS) * CELDA))
    os.makedirs(salida, exist_ok=True)
    hoja.save(os.path.join(salida, "objetos.png"))
    print(len(NOMBRES), "objetos,", hoja.size)


if __name__ == "__main__":
    main(sys.argv[1])
