"""Las láminas de la cubierta (círculo 5, contemplación con mando del tiempo):
lo que se ve por la cámara de Nora, sus grabaciones, Irene, Ada y la libreta.

Acuarela en aguadas sueltas con rayas de crayón encima, como el resto. Lo que
en el juego se mueve sale suelto (láminas, hojas, dedos): el juego lo dobla y
lo hace crecer al paso que diga el mando.

Son dibujos provisionales de programación.

Uso: python3 tools/arte/contemplar.py [salida] [lámina ...]
"""
import math, os, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

W, H = 1200, 675
RAIZ = Path(__file__).resolve().parents[2]
SEPIA = (92, 66, 50)


# --- la acuarela ------------------------------------------------------------

def _ruido(w, h, celda, semilla):
    """Ruido suave, de -1 a 1, con manchas de ese tamaño."""
    rng = np.random.default_rng(semilla)
    chico = rng.random((max(2, h // celda + 2), max(2, w // celda + 2)))
    im = Image.fromarray((chico * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC)
    return np.asarray(im, np.float32) / 127.5 - 1


_GRANO = {}


def grano(w, h):
    """El grano del papel: el mismo para toda la lámina."""
    if (w, h) not in _GRANO:
        _GRANO[w, h] = 0.6 * _ruido(w, h, 2, 5) + 0.4 * _ruido(w, h, 5, 6)
    return _GRANO[w, h]


def curva(puntos, cerrada=True, paso=10):
    """Una línea suave por los puntos (Catmull-Rom)."""
    p = [np.array(q, float) for q in puntos]
    n = len(p)
    sale = []
    for i in range(n if cerrada else n - 1):
        if cerrada:
            a, b, c, d = p[i - 1], p[i], p[(i + 1) % n], p[(i + 2) % n]
        else:
            a, b, c, d = p[max(i - 1, 0)], p[i], p[i + 1], p[min(i + 2, n - 1)]
        for k in range(paso):
            t = k / paso
            sale.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t
                                     + (3 * b - 3 * c + d - a) * t ** 3)))
    if not cerrada:
        sale.append(tuple(p[-1]))
    return sale


class Lamina:
    def __init__(self, w=W, h=H, papel=None):
        self.w, self.h = w, h
        self.a = np.zeros((h, w, 4), np.float32)
        if papel:
            self.a[..., :3] = papel
            self.a[..., 3] = 1
            self.a[..., :3] += (grano(w, h) * 5 + _ruido(w, h, 90, 3) * 5)[..., None]

    def _echar(self, caja, color, alfa):
        """Pone color (con alfa) sobre lo que hay en esa caja."""
        x0, y0, x1, y1 = caja
        bajo = self.a[y0:y1, x0:x1]
        a = alfa[..., None]
        total = a + bajo[..., 3:] * (1 - a)
        con = np.where(total > 1e-4, (color * a + bajo[..., :3] * bajo[..., 3:] * (1 - a)) / np.maximum(total, 1e-4), bajo[..., :3])
        self.a[y0:y1, x0:x1] = np.concatenate([con, total], -1)

    def mancha(self, puntos, color, otro=None, agua=0.9, borde=0.22, tiembla=5, semilla=1, suave=True, blando=1.0):
        """Una aguada: canto irregular y más cargado, color que se corre."""
        q = curva(puntos) if suave else puntos
        xs, ys = [p[0] for p in q], [p[1] for p in q]
        m = int(tiembla * 2 + blando * 4 + 8)
        x0, y0 = max(0, int(min(xs)) - m), max(0, int(min(ys)) - m)
        x1, y1 = min(self.w, int(max(xs)) + m), min(self.h, int(max(ys)) + m)
        if x1 - x0 < 2 or y1 - y0 < 2:
            return
        w, h = x1 - x0, y1 - y0
        im = Image.new("L", (w * 2, h * 2))
        ImageDraw.Draw(im).polygon([((x - x0) * 2, (y - y0) * 2) for x, y in q], fill=255)
        im = im.resize((w, h), Image.BOX)
        if tiembla:
            d = np.asarray(im.filter(ImageFilter.GaussianBlur(tiembla * 0.7)), np.float32) / 255
            r = _ruido(self.w, self.h, 14, semilla)[y0:y1, x0:x1] * 0.16 + grano(self.w, self.h)[y0:y1, x0:x1] * 0.07
            t = np.clip((d + r - 0.5) * (tiembla * 0.9) / blando + 0.5, 0, 1)
        else:
            t = np.asarray(im.filter(ImageFilter.GaussianBlur(blando * 0.6)), np.float32) / 255
        dentro = np.asarray(Image.fromarray((t * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(5)), np.float32) / 255
        canto = np.clip(t * (1 - dentro) * 2.4, 0, 1)
        corre = np.clip(_ruido(self.w, self.h, 70, semilla + 9)[y0:y1, x0:x1] * 0.7 + 0.5, 0, 1)[..., None]
        c = np.array(color, np.float32) * (1 - corre) + np.array(otro or color, np.float32) * corre
        c = c * (1 - borde * canto[..., None]) + (grano(self.w, self.h)[y0:y1, x0:x1] * 6)[..., None]
        # lo muy cargado tapa; lo aguado deja ver lo de debajo a manchas
        fuerza = 1.0 if agua >= 0.95 else agua * (0.92 + 0.10 * _ruido(self.w, self.h, 45, semilla + 4)[y0:y1, x0:x1])
        self._echar((x0, y0, x1, y1), np.clip(c, 0, 255), np.clip(t * fuerza, 0, 1))

    def crayon(self, puntos, color=SEPIA, grueso=2.6, fuerza=0.8, semilla=1, suave=True, cerrada=False, pasadas=2):
        """Una línea de lápiz de color: dos pasadas que no coinciden y el
        grano del papel que asoma."""
        q = curva(puntos, cerrada) if suave else list(puntos)
        rng = np.random.default_rng(semilla)
        xs, ys = [p[0] for p in q], [p[1] for p in q]
        m = int(grueso * 3 + 6)
        x0, y0 = max(0, int(min(xs)) - m), max(0, int(min(ys)) - m)
        x1, y1 = min(self.w, int(max(xs)) + m), min(self.h, int(max(ys)) + m)
        if x1 - x0 < 2 or y1 - y0 < 2:
            return
        im = Image.new("L", ((x1 - x0) * 2, (y1 - y0) * 2))
        d = ImageDraw.Draw(im)
        for _ in range(pasadas):
            ox, oy = rng.normal(0, grueso * 0.22, 2)
            r = [((x - x0 + ox + rng.normal(0, 0.25)) * 2, (y - y0 + oy + rng.normal(0, 0.25)) * 2) for x, y in q]
            d.line(r, fill=200, width=max(1, int(grueso * 2)), joint="curve")
        t = np.asarray(im.resize((x1 - x0, y1 - y0), Image.BOX), np.float32) / 255
        g = grano(self.w, self.h)[y0:y1, x0:x1]
        t = t * np.clip(0.85 + g * 0.9, 0.1, 1) * fuerza
        self._echar((x0, y0, x1, y1), np.broadcast_to(np.array(color, np.float32), (y1 - y0, x1 - x0, 3)), np.clip(t, 0, 1))

    def rayas(self, puntos, color, angulo=-55, cada=6, grueso=2.0, fuerza=0.35, semilla=1):
        """Sombreado de crayón dentro de una forma."""
        q = curva(puntos)
        xs, ys = [p[0] for p in q], [p[1] for p in q]
        x0, y0 = max(0, int(min(xs))), max(0, int(min(ys)))
        x1, y1 = min(self.w, int(max(xs)) + 1), min(self.h, int(max(ys)) + 1)
        if x1 - x0 < 3 or y1 - y0 < 3:
            return
        w, h = x1 - x0, y1 - y0
        forma = Image.new("L", (w, h))
        ImageDraw.Draw(forma).polygon([(x - x0, y - y0) for x, y in q], fill=255)
        im = Image.new("L", (w, h))
        d = ImageDraw.Draw(im)
        rng = np.random.default_rng(semilla)
        a = math.radians(angulo)
        ux, uy = math.cos(a), math.sin(a)
        largo = math.hypot(w, h)
        n = int(largo / cada) + 1
        for k in range(-n, n + 1):
            cx, cy = w / 2 - uy * k * cada + rng.normal(0, 1), h / 2 + ux * k * cada + rng.normal(0, 1)
            b = rng.normal(0, 0.05)
            d.line((cx - (ux - b) * largo, cy - uy * largo, cx + (ux + b) * largo, cy + uy * largo),
                   fill=int(rng.integers(120, 230)), width=max(1, round(grueso)))
        t = np.asarray(im, np.float32) / 255 * np.asarray(forma.filter(ImageFilter.GaussianBlur(1.5)), np.float32) / 255
        t *= np.clip(0.6 + grano(self.w, self.h)[y0:y1, x0:x1] * 1.2, 0, 1) * fuerza
        self._echar((x0, y0, x1, y1), np.broadcast_to(np.array(color, np.float32), (h, w, 3)), t)

    def poner(self, otra, x=0, y=0):
        h, w = otra.a.shape[:2]
        self._echar((x, y, x + w, y + h), otra.a[..., :3], otra.a[..., 3])

    def imagen(self):
        a = self.a.copy()
        a[..., 3] *= 255
        return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA")


def elipse(cx, cy, rx, ry, n=14, giro=0.0):
    g = math.radians(giro)
    return [(cx + rx * math.cos(a) * math.cos(g) - ry * math.sin(a) * math.sin(g),
             cy + rx * math.cos(a) * math.sin(g) + ry * math.sin(a) * math.cos(g))
            for a in (k / n * math.tau for k in range(n))]


def tono(c, k):
    return tuple(max(0, min(255, v * k)) for v in c)


# --- la gente de la sala ------------------------------------------------------
# Los colores de ropa, piel y pelo son los del reparto de arte (sala_grados.py).

ADA = dict(piel=(217, 168, 136), pelo=(74, 46, 34), ropa=(95, 122, 100), pant=(78, 74, 82), labio=(176, 108, 96), ojo=(59, 42, 30))
NORA = dict(piel=(196, 143, 108), pelo=(184, 176, 166), ropa=(138, 78, 90), pant=(90, 80, 72), labio=(158, 98, 86), ojo=(58, 40, 28))
IRENE = dict(piel=(230, 184, 150), pelo=(106, 58, 36), ropa=(63, 90, 115), pant=(106, 86, 68), labio=(188, 120, 106), ojo=(74, 52, 36))


def cara(l, cx, cy, s, g, nino=False, gira=0.0, ojos="abiertos", mira=(0, 0), boca=0.0, aros=False, semilla=1, inclina=0.0, solo_ojos=False):
    """Una cara de frente o casi (gira de -1 a 1), con su forma: frente,
    pómulo, mandíbula y mentón. s es media altura de la cara."""
    a = math.radians(inclina)

    def P(x, y):
        # el giro corre los rasgos hacia un lado y aprieta el lejano
        return (cx + (x * math.cos(a) - y * math.sin(a)) * s, cy + (x * math.sin(a) + y * math.cos(a)) * s)

    piel, sombra = g["piel"], tono(g["piel"], 0.82)
    ancho = 0.76 if nino else 0.70
    mand = 0.60 if nino else 0.54
    ment = 0.22 if nino else 0.20
    k = gira * 0.10
    borde = [P(0 + k, -1.0), P(ancho * 0.72 + k, -0.86), P(ancho + k * .5, -0.42), P(ancho * 0.97 + k * .5, 0.0), P(mand + 0.05 + k, 0.46),
             P(ment + 0.10 + k * 1.6, 0.86), P(k * 2, 0.97), P(-ment - 0.10 + k * 1.6, 0.86), P(-mand - 0.05 + k, 0.46),
             P(-ancho * 0.97 + k * .5, 0.0), P(-ancho + k * .5, -0.42), P(-ancho * 0.72 + k, -0.86)]
    fx = gira * 0.26  # los rasgos se corren
    if not solo_ojos:
        # orejas
        for lado in (-1, 1):
            if lado * gira < 0.5:
                l.mancha([P(lado * (ancho + 0.0) + k, -0.14), P(lado * (ancho + 0.13) + k, -0.12), P(lado * (ancho + 0.10) + k, 0.14), P(lado * ancho * 0.94 + k, 0.2)],
                         sombra, piel, tiembla=2, semilla=semilla + 1)
        l.mancha(borde, piel, tono(piel, 1.05), agua=1.0, borde=0.18, tiembla=2.5, semilla=semilla)
        # sombra de un lado, bajo el pómulo y el mentón
        l.mancha([P(ancho * 0.86, -0.5), P(ancho * 0.97, 0.0), P(mand, 0.5), P(ment + 0.05, 0.88), P(ment + 0.02, 0.62), P(mand * 0.70, 0.30), P(ancho * 0.66, 0.0)],
                 sombra, agua=0.42, borde=0.05, tiembla=4, semilla=semilla + 2)
        # un poco de color en las mejillas
        for lado in (-1, 1):
            l.mancha([P(fx + lado * 0.42 + x, 0.24 + y) for x, y in ((-.13, 0), (0, -.08), (.13, 0), (0, .08))], tono(g["labio"], 1.12), agua=0.20, borde=0, tiembla=5, semilla=semilla + 3, blando=2)
        # nariz: sombra de un lado, aletas
        nl = 0.27 if nino else 0.34
        l.mancha([P(fx * 1.25 + 0.03, -0.12), P(fx * 1.35 + 0.10, nl - 0.08), P(fx * 1.35 + 0.09, nl), P(fx * 1.3 - 0.01, nl)], sombra, agua=0.7, borde=0.05, tiembla=2, semilla=semilla + 4)
        l.crayon([P(fx * 1.35 - 0.09, nl - 0.03), P(fx * 1.35 - 0.04, nl + 0.025), P(fx * 1.35 + 0.05, nl + 0.03), P(fx * 1.35 + 0.10, nl - 0.04)], tono(piel, 0.55), s * 0.028, 0.75, semilla)
    # ojos
    oy = 0.02 if nino else -0.04
    ro = 0.155 if nino else 0.13
    for lado in (-1, 1):
        ex = fx + lado * (0.33 - 0.05 * lado * gira)
        ap = ro * (0.70 if ojos == "abiertos" else 0.42 if ojos == "bajos" else 0.0)
        if ap > 0:
            blanco = [P(ex - ro, oy + 0.02), P(ex - ro * 0.4, oy - ap), P(ex + ro * 0.4, oy - ap), P(ex + ro, oy + 0.015), P(ex + ro * 0.4, oy + ap * 0.72), P(ex - ro * 0.4, oy + ap * 0.72)]
            l.mancha(blanco, (250, 245, 236), agua=1, borde=0.10, tiembla=0, semilla=semilla)
            ri = min(ro * 0.60, ap * 1.02)
            px, py = ex + mira[0] * ro * 0.35, oy - ap * 0.08 + mira[1] * ap * 0.4 + (ap * 0.15 if ojos == "bajos" else 0)
            l.mancha([P(px + ri * math.cos(t) * 0.98, py + ri * math.sin(t)) for t in np.linspace(0, math.tau, 12, endpoint=False)], g["ojo"], tono(g["ojo"], 1.6), agua=1, borde=0.4, tiembla=0, semilla=semilla)
            l.mancha([P(px + ri * 0.45 * math.cos(t), py + ri * 0.45 * math.sin(t)) for t in np.linspace(0, math.tau, 10, endpoint=False)], (24, 16, 12), agua=1, tiembla=0, borde=0)
            l.mancha([P(px - ri * 0.35 + ri * 0.24 * math.cos(t), py - ri * 0.4 + ri * 0.24 * math.sin(t)) for t in np.linspace(0, math.tau, 8, endpoint=False)], (255, 255, 250), agua=1, tiembla=0, borde=0)
        else:
            l.mancha(elipse(*P(ex, oy), ro * 1.15 * s, ro * 0.75 * s), piel, agua=1, borde=0, tiembla=0)
        # párpado y pestaña
        y = oy + 0.05 if ap == 0 else oy
        l.crayon([P(ex - ro * 1.1, y + 0.02), P(ex - ro * 0.4, y - ap), P(ex + ro * 0.45, y - ap), P(ex + ro * 1.12, y + 0.0)] if ap > 0
                 else [P(ex - ro, y - 0.01), P(ex, y + 0.05), P(ex + ro, y - 0.01)], (58, 38, 30), s * 0.040, 0.95, semilla)
        if not solo_ojos:
            l.crayon([P(ex - ro * 0.9, oy - ro * 1.05), P(ex, oy - ro * 1.28), P(ex + ro * 0.95, oy - ro * 1.0)], tono(piel, 0.66), s * 0.018, 0.5, semilla + 2)
            cj = tono(g["pelo"], 0.8 if g["pelo"][0] < 150 else 0.62)
            alto = oy - (0.24 if nino else 0.27)
            l.crayon([P(ex - lado * 0.16, alto + 0.05), P(ex + lado * 0.02, alto - 0.015), P(ex + lado * 0.19, alto + 0.045)], cj, s * (0.05 if nino else 0.055), 0.8, semilla + 3)
        if aros:
            l.crayon([P(ex + 0.235 * math.cos(t), oy + 0.02 + 0.20 * math.sin(t)) for t in np.linspace(0, math.tau, 18)], (70, 60, 58), s * 0.030, 0.85, semilla + 4)
    if aros:
        l.crayon([P(fx - 0.10, oy), P(fx, oy - 0.03), P(fx + 0.10, oy)], (70, 60, 58), s * 0.026, 0.8, semilla)
    if solo_ojos:
        return
    # boca
    by, mb = (0.58, 0.17) if nino else (0.60, 0.20)
    bx = fx * 1.15
    if boca > 0:
        l.mancha([P(bx - mb * 0.8, by), P(bx, by - 0.03), P(bx + mb * 0.8, by), P(bx, by + 0.12 * boca)], (112, 52, 48), agua=1, borde=0.1, tiembla=1, semilla=semilla)
    l.mancha([P(bx - mb, by), P(bx - 0.05, by - 0.045), P(bx, by - 0.03), P(bx + 0.05, by - 0.045), P(bx + mb, by), P(bx, by + 0.012)], tono(g["labio"], 0.92), agua=0.8, borde=0.1, tiembla=1, semilla=semilla)
    l.mancha([P(bx - mb * 0.75, by + 0.02 + 0.09 * boca), P(bx, by + 0.02 + 0.10 * boca), P(bx + mb * 0.75, by + 0.02 + 0.09 * boca), P(bx, by + 0.085 + 0.10 * boca)], g["labio"], agua=0.7, borde=0.1, tiembla=1, semilla=semilla)
    l.crayon([P(bx - mb, by - 0.005), P(bx, by + 0.012), P(bx + mb, by - 0.008)], (110, 60, 52), s * 0.022, 0.8, semilla)
    # el contorno, apenas
    l.crayon(borde[2:11], tono(piel, 0.58), s * 0.022, 0.5, semilla)


def mechones(l, hebras, color, grueso, semilla=1, fuerza=0.5):
    """Pelo: hebras de crayón más claras y más oscuras sobre su mancha."""
    rng = np.random.default_rng(semilla)
    for i, h in enumerate(hebras):
        l.crayon([(x + rng.normal(0, 1), y + rng.normal(0, 1)) for x, y in h], tono(color, 0.62 if i % 3 else 1.45), grueso, fuerza, semilla + i)


# --- fondos -------------------------------------------------------------------

PARED = (226, 214, 194)
SUELO = (206, 188, 162)
MADERA = (186, 142, 100)
CINTA = (232, 190, 62)
VERDE = [(92, 138, 74), (122, 164, 84), (66, 112, 70), (156, 186, 98), (84, 140, 98)]


def sala(horizonte=430, semilla=1):
    """La sala: la pared clara, la luz de las ventanas altas y el suelo."""
    l = Lamina(papel=(238, 230, 214))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, horizonte), (-20, horizonte + 6)], PARED, (214, 206, 196), agua=0.85, semilla=semilla, suave=False)
    for x in (120, 520, 900):   # la luz que entra, tumbada en la pared
        l.mancha([(x, 40), (x + 150, 20), (x + 230, horizonte - 60), (x + 60, horizonte - 40)], (252, 238, 200), agua=0.5, borde=0, tiembla=14, semilla=semilla + x, suave=False, blando=3)
    l.mancha([(-20, horizonte), (W + 20, horizonte - 6), (W + 20, H + 20), (-20, H + 20)], SUELO, tono(SUELO, 0.93), agua=0.95, semilla=semilla + 3, suave=False)
    l.crayon([(0, horizonte + 1), (W, horizonte - 5)], tono(SUELO, 0.7), 2, 0.5, 4, suave=False)
    return l


def butacas(l, y, alto, n, color, semilla=1):
    paso = W / n
    for i in range(n + 1):
        x = i * paso - paso * 0.4
        l.mancha([(x, y), (x + paso * 0.78, y - 3), (x + paso * 0.82, y + alto), (x - paso * 0.04, y + alto)], color, tono(color, 0.85), agua=0.9, tiembla=4, semilla=semilla + i, borde=0.25)
        l.rayas([(x + 6, y + 8), (x + paso * 0.7, y + 6), (x + paso * 0.74, y + alto), (x + 4, y + alto)], tono(color, 0.6), fuerza=0.22, semilla=i)


def cinta(l, y, grueso, semilla=1):
    l.mancha([(-20, y), (W * 0.5, y - 5), (W + 20, y + 2), (W + 20, y + grueso), (W * 0.5, y + grueso - 5), (-20, y + grueso)], CINTA, (244, 210, 96), agua=0.96, tiembla=2, semilla=semilla, borde=0.15)
    l.rayas([(0, y), (W, y), (W, y + grueso), (0, y + grueso)], (180, 138, 40), angulo=-40, cada=9, fuerza=0.25)


# --- el pelo y el cuerpo de cada una ------------------------------------------

def cuerpo(l, cx, cy, s, g, ancho=1.5, abajo=700, semilla=1, cae=0.45, detras=False):
    """Cuello, hombros y ropa, hasta la altura `abajo`."""
    piel, ropa = g["piel"], g["ropa"]
    y0 = cy + s * 0.72
    l.mancha([(cx - s * .30, y0), (cx + s * .30, y0), (cx + s * .36, y0 + s * .62), (cx, y0 + s * .80), (cx - s * .36, y0 + s * .62)], tono(piel, 0.86), piel, tiembla=2, semilla=semilla)
    h = y0 + s * 0.42
    forma = [(cx - s * .34, h), (cx - s * ancho * .72, h + s * .20), (cx - s * ancho, h + s * cae + s * .25), (cx - s * ancho * 1.08, abajo), (cx, abajo + 12),
             (cx + s * ancho * 1.08, abajo), (cx + s * ancho, h + s * cae + s * .25), (cx + s * ancho * .72, h + s * .20), (cx + s * .34, h), (cx, h - s * .08 if detras else h + s * .30)]
    l.mancha(forma, ropa, tono(ropa, 1.18), agua=0.98, borde=0.28, tiembla=4, semilla=semilla + 1)
    l.rayas(forma, tono(ropa, 0.6), cada=7, fuerza=0.32, semilla=semilla + 2)
    l.rayas(forma, tono(ropa, 1.5), angulo=-50, cada=17, fuerza=0.28, semilla=semilla + 5)
    # el cuello de la prenda y dos pliegues
    l.crayon([(cx - s * .36, h + 2), (cx, h - s * .06 if detras else h + s * .32), (cx + s * .36, h + 2)], tono(ropa, 0.6), s * .035, 0.8, semilla)
    for lado in (-1, 1):
        l.crayon([(cx + lado * s * ancho * .70, h + s * .75), (cx + lado * s * ancho * .66, h + s * 1.4), (cx + lado * s * ancho * .74, abajo)], tono(ropa, 0.6), s * .03, 0.55, semilla + lado)


def pelo_ada(l, cx, cy, s, detras):
    c = ADA["pelo"]
    if detras:   # el moño y la mata recogida
        l.mancha(elipse(cx + s * .18, cy - s * 1.18, s * .36, s * .30), c, tono(c, 1.4), tiembla=4, semilla=31)
        mechones(l, [[(cx + s * (.18 + .3 * math.cos(a)), cy - s * (1.18 + .24 * math.sin(a))), (cx + s * .18, cy - s * 1.2), (cx + s * (.18 - .3 * math.cos(a + .5)), cy - s * (1.18 - .22 * math.sin(a)))] for a in np.linspace(0, 6, 7)], c, s * .03, 32)
        l.mancha([(cx - s * .80, cy + s * .05), (cx - s * .86, cy - s * .6), (cx - s * .4, cy - s * 1.12), (cx + s * .4, cy - s * 1.12), (cx + s * .88, cy - s * .6), (cx + s * .82, cy + s * .05)], c, tiembla=4, semilla=33)
        return
    l.mancha([(cx - s * .78, cy + s * .02), (cx - s * .84, cy - s * .52), (cx - s * .56, cy - s * 1.02), (cx, cy - s * 1.16), (cx + s * .58, cy - s * 1.02), (cx + s * .85, cy - s * .5), (cx + s * .78, cy + s * .04),
              (cx + s * .70, cy - s * .36), (cx + s * .46, cy - s * .70), (cx + s * .02, cy - s * .80), (cx - s * .40, cy - s * .60), (cx - s * .68, cy - s * .30)], c, tono(c, 1.35), agua=0.98, tiembla=4, semilla=34)
    mechones(l, [[(cx - s * (.76 - .07 * i), cy - s * (.05 + .10 * i)), (cx - s * (.62 - .10 * i), cy - s * (.62 + .05 * i)), (cx + s * (.05 + .05 * i), cy - s * (.96 + .02 * i))] for i in range(6)]
             + [[(cx + s * (.77 - .05 * i), cy - s * (.05 + .1 * i)), (cx + s * (.68 - .08 * i), cy - s * (.6 + .05 * i)), (cx + s * .15, cy - s * (.95 + .02 * i))] for i in range(6)], c, s * .032, 35)
    # un mechón suelto
    l.crayon([(cx - s * .66, cy - s * .3), (cx - s * .80, cy + s * .1), (cx - s * .70, cy + s * .48)], c, s * .04, 0.8, 36)


def pelo_nora(l, cx, cy, s, detras):
    c = NORA["pelo"]
    if detras:
        l.mancha([(cx - s * .84, cy + s * .30), (cx - s * .94, cy - s * .5), (cx - s * .5, cy - s * 1.18), (cx + s * .5, cy - s * 1.18), (cx + s * .94, cy - s * .5), (cx + s * .84, cy + s * .30)], tono(c, .85), c, tiembla=6, semilla=41)
        return
    l.mancha([(cx - s * .80, cy + s * .12), (cx - s * .90, cy - s * .5), (cx - s * .55, cy - s * 1.10), (cx + s * .1, cy - s * 1.24), (cx + s * .65, cy - s * 1.05), (cx + s * .90, cy - s * .45), (cx + s * .80, cy + s * .12),
              (cx + s * .70, cy - s * .34), (cx + s * .30, cy - s * .60), (cx - s * .25, cy - s * .74), (cx - s * .62, cy - s * .42)], c, tono(c, 1.15), agua=0.97, tiembla=6, semilla=42)
    mechones(l, [[(cx - s * (.80 - .1 * i), cy + s * (.08 - .1 * i)), (cx - s * (.74 - .13 * i), cy - s * (.6 + .07 * i)), (cx - s * (.2 - .1 * i), cy - s * 1.1)] for i in range(6)]
             + [[(cx + s * (.80 - .07 * i), cy + s * (.08 - .1 * i)), (cx + s * (.80 - .1 * i), cy - s * (.6 + .06 * i)), (cx + s * (.1 + .05 * i), cy - s * 1.12)] for i in range(6)], c, s * .032, 43, 0.6)


def pelo_irene(l, cx, cy, s, detras):
    c = IRENE["pelo"]
    if detras:
        l.mancha([(cx - s * .84, cy - s * .5), (cx - s * .45, cy - s * 1.14), (cx + s * .45, cy - s * 1.14), (cx + s * .84, cy - s * .5), (cx + s * .98, cy + s * .5), (cx + s * .82, cy + s * 1.35), (cx + s * .3, cy + s * 1.1), (cx - s * .3, cy + s * 1.1), (cx - s * .84, cy + s * 1.35), (cx - s * .98, cy + s * .5)],
                 tono(c, .8), c, tiembla=5, semilla=51)
        return
    l.mancha([(cx - s * .80, cy + s * .40), (cx - s * .92, cy - s * .4), (cx - s * .55, cy - s * 1.04), (cx, cy - s * 1.16), (cx + s * .55, cy - s * 1.04), (cx + s * .92, cy - s * .4), (cx + s * .80, cy + s * .40),
              (cx + s * .70, cy - s * .20), (cx + s * .56, cy - s * .40), (cx + s * .20, cy - s * .44), (cx, cy - s * .38), (cx - s * .28, cy - s * .46), (cx - s * .60, cy - s * .36), (cx - s * .70, cy - s * .10)], c, tono(c, 1.3), agua=0.97, tiembla=4, semilla=52)
    mechones(l, [[(cx + s * (-.62 + .2 * i), cy - s * .42), (cx + s * (-.55 + .18 * i), cy - s * .75), (cx + s * (-.12 + .04 * i), cy - s * 1.08)] for i in range(7)]
             + [[(cx + e * s * (.80 - .05 * i), cy + s * (.36 - .1 * i)), (cx + e * s * (.86 - .06 * i), cy - s * (.3 + .1 * i)), (cx + e * s * .3, cy - s * 1.02)] for e in (-1, 1) for i in range(3)], c, s * .034, 53)


GENTE = {"ada": (ADA, pelo_ada), "nora": (NORA, pelo_nora), "irene": (IRENE, pelo_irene)}


def busto(l, quien, cx, cy, s, abajo=700, ancho=1.5, **kw):
    g, pelo = GENTE[quien]
    pelo(l, cx, cy, s, True)
    cuerpo(l, cx, cy, s, g, ancho, abajo, semilla=sum(map(ord, quien)))
    if quien == "nora":
        kw["aros"] = kw.get("aros", True)
    cara(l, cx, cy, s, g, nino=quien == "irene", semilla=sum(map(ord, quien)), **kw)
    pelo(l, cx, cy, s, False)


def cierra(l, quien, cx, cy, s, **kw):
    g, _ = GENTE[quien]
    cara(l, cx, cy, s, g, nino=quien == "irene", ojos="cerrados", aros=quien == "nora" and kw.pop("aros", True), solo_ojos=True, **kw)


# --- las láminas ----------------------------------------------------------------

TODAS = [("nora", 838, 236, 104, dict(gira=-0.25, mira=(-0.4, 0.5), ancho=1.42)),
         ("ada", 440, 300, 128, dict(gira=0.15, mira=(0.1, 0.4), ancho=1.5)),
         ("irene", 655, 408, 112, dict(gira=0.0, mira=(0, 0.3), ancho=1.12))]


def mesa(l, y=604):
    l.mancha([(-20, y), (W * .5, y - 4), (W + 20, y + 2), (W + 20, H + 20), (-20, H + 20)], MADERA, tono(MADERA, 1.12), agua=1, borde=0.2, semilla=61)
    for k in range(5):
        yy = y + 14 + k * 14
        l.crayon([(0, yy), (W * .3, yy + 3), (W * .7, yy - 2), (W, yy + 2)], tono(MADERA, 0.7), 2, 0.4, k)


def todas():
    l = sala(470)
    butacas(l, 356, 120, 9, (150, 96, 88), 5)
    for q, x, y, s, kw in TODAS:
        busto(l, q, x, y, s, **kw)
    mesa(l)
    return l


def _brazo_en_alto(l, hombro, codo, mano, ropa, piel, gordo, semilla):
    """Un brazo levantado con la mano abierta."""
    def tira(a, b, ga, gb):
        dx, dy = b[0] - a[0], b[1] - a[1]
        n = math.hypot(dx, dy)
        px, py = -dy / n, dx / n
        return [(a[0] + px * ga, a[1] + py * ga), (b[0] + px * gb, b[1] + py * gb), (b[0] - px * gb, b[1] - py * gb), (a[0] - px * ga, a[1] - py * ga)]
    puno = (codo[0] + (mano[0] - codo[0]) * .72, codo[1] + (mano[1] - codo[1]) * .72)
    l.mancha(tira(puno, mano, gordo * .42, gordo * .4), piel, tono(piel, .9), agua=1, tiembla=2, semilla=semilla)
    for f in (tira(hombro, codo, gordo, gordo * .8), tira(codo, puno, gordo * .82, gordo * .6)):
        l.mancha(f, ropa, tono(ropa, 1.2), agua=1, tiembla=3, semilla=semilla + 1)
        l.rayas(f, tono(ropa, .6), cada=6, fuerza=.35, semilla=semilla + 2)
    x, y = mano
    for k, a in enumerate((-.62, -.24, .06, .36, .95)):
        largo = gordo * (1.3 if k < 4 else 1.0)
        ex, ey = x + math.sin(a) * largo, y - math.cos(a) * largo
        l.mancha(elipse((x + ex) / 2, (y + ey) / 2, gordo * .17, largo * .62, giro=a), piel, tono(piel, .95), agua=1, tiembla=1, semilla=semilla + 3 + k)
    l.mancha(elipse(x, y, gordo * .5, gordo * .6), piel, piel, agua=1, borde=0, tiembla=2, semilla=semilla + 9)


def todas_adios():
    """Encima de `todas`: Irene con los dos brazos en alto, la mano de Ada a
    medio camino y, sobre la cubierta, el guerrero rojo con su brazo nuevo."""
    l = Lamina()
    _brazo_en_alto(l, (270, 560), (196, 440), (214, 300), ADA["ropa"], ADA["piel"], 40, 301)
    _brazo_en_alto(l, (580, 600), (528, 440), (590, 258), IRENE["ropa"], IRENE["piel"], 28, 321)
    _brazo_en_alto(l, (734, 600), (784, 440), (722, 258), IRENE["ropa"], IRENE["piel"], 28, 341)
    mesa(l)
    # el guerrero, de espaldas a quien mira: solo un trozo de madera pintada
    rojo, clara = (150, 66, 54), (236, 208, 160)
    gx, gy = 940, 560
    l.mancha([(gx - 12, gy - 60), (gx + 12, gy - 60), (gx + 20, gy + 40), (gx + 14, gy + 64), (gx - 14, gy + 64), (gx - 20, gy + 40)], rojo, tono(rojo, 1.2), agua=1, tiembla=2, semilla=361)
    l.rayas([(gx - 12, gy - 60), (gx + 12, gy - 60), (gx + 18, gy + 60), (gx - 18, gy + 60)], tono(rojo, .6), cada=5, fuerza=.4, semilla=362)
    l.mancha(elipse(gx, gy - 80, 17, 20), rojo, tono(rojo, 1.15), agua=1, tiembla=2, semilla=363)
    l.mancha([(gx - 18, gy - 48), (gx - 32, gy + 4), (gx - 24, gy + 8), (gx - 10, gy - 34)], rojo, agua=1, tiembla=2, semilla=364)
    l.mancha([(gx + 8, gy - 52), (gx + 18, gy - 34), (gx + 46, gy - 92), (gx + 30, gy - 100)], clara, clara, agua=1, tiembla=1, semilla=365)
    for a in (-.35, 0.05, .45):
        l.mancha(elipse(gx + 39 + math.sin(a) * 12, gy - 102 - math.cos(a) * 12, 4.2, 11, giro=a), clara, agua=1, tiembla=1, semilla=366)
    return l


def todas_cierran():
    l = Lamina()
    for q, x, y, s, kw in TODAS:
        kw = {k: v for k, v in kw.items() if k == "gira"}
        cierra(l, q, x, y, s, **kw)
    return l


def tronco(l, cx, r, g, bandas, rama, semilla):
    """Lo que alguien es cuando no se mueve: un tronco con bandas del color
    de su ropa y una tibia."""
    corteza = (176, 152, 130)
    ang, rr = rama
    x1, y1 = cx + math.sin(ang) * 620, 330 - math.cos(ang) * 620
    dx, dy = math.cos(ang) * rr, math.sin(ang) * rr
    l.mancha([(cx - rr * .5, 420), (x1 - dx, y1 - dy), (x1 + dx, y1 + dy), (cx + rr * .5, 420)], corteza, tono(corteza, 1.1), agua=1, borde=0.3, semilla=semilla + 1, tiembla=5, suave=False)
    l.mancha([(cx - r * .92, -20), (cx + r * .92, -20), (cx + r, 300), (cx + r * 1.18, 700), (cx - r * 1.18, 700), (cx - r, 300)], corteza, tono(corteza, 1.12), agua=1, borde=0.3, semilla=semilla, tiembla=6)
    for y, alto, c in bandas:
        l.mancha([(cx - r * 1.06, y), (cx, y + 9), (cx + r * 1.06, y - 2), (cx + r * 1.07, y + alto), (cx, y + alto + 10), (cx - r * 1.07, y + alto + 2)], c, tono(c, 1.15), agua=0.72, borde=0.12, semilla=semilla + int(y), tiembla=6)
    forma = [(cx - r, 0), (cx + r, 0), (cx + r * 1.1, 690), (cx - r * 1.1, 690)]
    l.rayas(forma, tono(corteza, 0.62), angulo=84, cada=11, grueso=2, fuerza=0.36, semilla=semilla)
    l.rayas(forma, tono(corteza, 1.3), angulo=88, cada=23, grueso=3, fuerza=0.3, semilla=semilla + 3)


def todas_arboles():
    l = sala(470)
    tronco(l, 838, 82, NORA, [(300, 46, (138, 78, 90)), (430, 30, (196, 143, 108)), (520, 60, (168, 120, 128))], (0.34, 46), 71)
    tronco(l, 440, 100, ADA, [(250, 34, (217, 168, 136)), (380, 70, (95, 122, 100)), (520, 40, (190, 200, 170))], (-0.42, 56), 72)
    tronco(l, 655, 58, IRENE, [(380, 26, (230, 184, 150)), (470, 56, (63, 90, 115))], (0.22, 30), 73)
    mesa(l)
    return l


SENTADA = (420, 236, 76)


def ada_sentada():
    l = sala(420, 11)
    butacas(l, 300, 126, 10, (150, 96, 88), 15)
    cx, cy, s = SENTADA
    ropa, pant = ADA["ropa"], ADA["pant"]
    # la sombra en el suelo
    l.mancha(elipse(cx + 20, 592, 250, 34), (150, 128, 104), agua=0.5, borde=0, tiembla=12, semilla=2, blando=3)
    # las piernas cruzadas
    l.mancha([(cx - 90, 470), (cx + 90, 470), (cx + 80, 574), (cx - 80, 574)], tono(pant, .8), agua=1, semilla=80)
    for lado in (-1, 1):
        pierna = [(cx + lado * 40, 470), (cx + lado * 150, 480), (cx + lado * 212, 530), (cx + lado * 190, 575), (cx + lado * 60, 590), (cx - lado * 60, 588), (cx - lado * 70, 556), (cx + lado * 60, 540)]
        l.mancha(pierna, pant, tono(pant, 1.25), agua=1, borde=0.25, semilla=81 + lado, tiembla=4)
        l.rayas(pierna, tono(pant, 0.6), cada=7, fuerza=0.35, semilla=82 + lado)
        l.crayon([(cx + lado * 190, 545), (cx + lado * 80, 556), (cx - lado * 40, 560)], tono(pant, 0.55), 3, 0.6, 83)
    for lado in (-1, 1):
        z = [(cx - lado * 58, 556), (cx - lado * 108, 562), (cx - lado * 124, 586), (cx - lado * 88, 600), (cx - lado * 48, 594)]
        l.mancha(z, (62, 52, 48), (96, 80, 70), agua=1, semilla=84, tiembla=3)
    pelo_ada(l, cx, cy, s, True)
    cuerpo(l, cx, cy, s, ADA, 1.34, 520, semilla=85)
    # los brazos: uno sobre la pierna; el otro, al bolsillo del teléfono
    piel = ADA["piel"]
    for lado, mano in ((-1, (cx - 118, 512)), (1, (cx + 78, 486))):
        codo = (cx + lado * 134, 440)
        hombro = (cx + lado * 92, 340)
        brazo = [(hombro[0] - 20 * lado, hombro[1] - 4), (hombro[0] + 24 * lado, hombro[1] + 14), (codo[0] + 20 * lado, codo[1]), (codo[0] + 4 * lado, codo[1] + 34), (mano[0], mano[1] + 14), (mano[0] - 6 * lado, mano[1] - 20), (codo[0] - 24 * lado, codo[1] - 6)]
        l.mancha(brazo, tono(ropa, 1.05), tono(ropa, 1.22), agua=1, borde=0.3, semilla=86 + lado, tiembla=3)
        l.rayas(brazo, tono(ropa, 0.6), cada=6, fuerza=0.32, semilla=87 + lado)
        l.crayon(brazo[1:6], tono(ropa, 0.55), 2.6, 0.55, 88)
        m = [(mano[0] - 16, mano[1] - 12), (mano[0] + 10, mano[1] - 16), (mano[0] + 26, mano[1]), (mano[0] + 18, mano[1] + 18), (mano[0] - 12, mano[1] + 18), (mano[0] - 22, mano[1] + 4)]
        l.mancha(m, piel, tono(piel, 1.05), agua=1, borde=0.2, semilla=89, tiembla=2)
        for k in range(3):
            l.crayon([(mano[0] - 6 + k * 9, mano[1] + 2), (mano[0] - 5 + k * 10, mano[1] + 16)], tono(piel, 0.6), 2, 0.6, k)
    l.crayon([(cx + 52, 476), (cx + 112, 470)], tono(ropa, 0.5), 3, 0.7, 90)
    cara(l, cx, cy, s, ADA, gira=0.12, mira=(0.1, 0.5), semilla=91)
    pelo_ada(l, cx, cy, s, False)
    # Irene, dormida sobre la mochila, bajo el abrigo de su madre
    l.mancha(elipse(850, 590, 270, 30), (150, 128, 104), agua=0.5, borde=0, tiembla=12, semilla=3, blando=3)
    moch = (176, 84, 66)
    f = [(640, 590), (636, 520), (668, 480), (740, 476), (776, 510), (784, 590)]
    l.mancha(f, moch, tono(moch, 1.2), agua=1, semilla=92)
    l.rayas(f, tono(moch, 0.6), fuerza=0.3, semilla=93)
    l.crayon([(664, 540), (712, 532), (764, 540)], tono(moch, 0.5), 3, 0.7, 94)
    ic = (744, 508, 52)
    c = IRENE["pelo"]
    l.mancha([(700, 470), (752, 446), (800, 470), (806, 530), (770, 566), (700, 570), (676, 530)], tono(c, .85), c, agua=1, semilla=95)
    cara(l, ic[0] + 6, ic[1] + 4, ic[2], IRENE, nino=True, gira=0.35, ojos="cerrados", inclina=62, semilla=96)
    l.mancha([(700, 478), (742, 450), (792, 462), (800, 482), (760, 470), (724, 486), (706, 520), (688, 530)], c, tono(c, 1.3), agua=1, semilla=97, tiembla=3)
    mechones(l, [[(690 + 6 * i, 540 - 8 * i), (704 + 10 * i, 482 - 3 * i), (770 + 3 * i, 458 + 2 * i)] for i in range(6)], c, 2, 98)
    ab = (186, 158, 118)
    f = [(786, 560), (800, 520), (860, 492), (960, 486), (1060, 512), (1120, 556), (1136, 592), (960, 606), (800, 602)]
    l.mancha(f, ab, tono(ab, 1.14), agua=1, borde=0.28, semilla=99, tiembla=5)
    l.rayas(f, tono(ab, 0.62), cada=8, fuerza=0.34, semilla=100)
    for a, b in (((850, 500), (870, 598)), ((940, 490), (980, 600)), ((1030, 506), (1070, 594))):
        l.crayon([a, ((a[0] + b[0]) / 2 - 14, (a[1] + b[1]) / 2), b], tono(ab, 0.58), 2.6, 0.55, 101)
    cinta(l, 636, 15, 7)
    return l


def ada_sentada_cierra():
    l = Lamina()
    cx, cy, s = SENTADA
    cierra(l, "ada", cx, cy, s, gira=0.12)
    return l


def ada_sentada_habla():
    """La misma cara con la boca entreabierta: solo ese trozo."""
    l = Lamina()
    cx, cy, s = SENTADA
    cara(l, cx, cy, s, ADA, gira=0.12, mira=(0.1, 0.5), semilla=91, boca=0.9)
    yy, xx = np.mgrid[0:H, 0:W]
    lejos = np.hypot((xx - cx - 4) / (s * .36), (yy - cy - s * .62) / (s * .22))
    l.a[..., 3] *= np.clip((1.15 - lejos) * 4, 0, 1)
    return l


def nora_sin_ventana():
    """Nora mirando a un lado, con la pared libre para lo que mira."""
    l = sala(560, 21)
    busto(l, "nora", 860, 300, 150, gira=-0.35, mira=(-0.8, -0.1), ancho=1.45, abajo=720)
    return l


def nora():
    l = sala(560, 21)
    # la ventana alta, detrás, y su verde
    l.mancha([(90, 30), (430, 24), (434, 430), (94, 438)], (214, 226, 196), agua=1, semilla=22, suave=False)
    for k, (x, y, r) in enumerate([(150, 130, 90), (280, 110, 110), (380, 200, 80), (170, 280, 110), (320, 320, 110), (260, 210, 90)]):
        l.mancha(elipse(x, y, r * .8, r * .7), VERDE[k % 5], VERDE[(k + 1) % 5], agua=0.8, tiembla=12, semilla=23 + k)
    marco = (150, 120, 92)
    for q in ([(76, 14), (446, 10), (448, 34), (78, 40)], [(74, 424), (450, 416), (452, 446), (74, 452)], [(72, 14), (98, 14), (100, 450), (76, 450)], [(424, 10), (450, 10), (454, 444), (428, 444)], [(252, 20), (268, 20), (272, 436), (256, 436)]):
        l.mancha(q, marco, tono(marco, 1.15), agua=1, suave=False, tiembla=2, semilla=30)
    busto(l, "nora", 720, 300, 150, gira=-0.2, mira=(-0.3, 0.3), ancho=1.45, abajo=720)
    return l


def nora_cierra():
    l = Lamina()
    cierra(l, "nora", 720, 300, 150, gira=-0.2)
    return l


def ada():
    l = sala(560, 31)
    butacas(l, 430, 130, 8, (150, 96, 88), 35)
    busto(l, "ada", 600, 306, 158, gira=0.12, mira=(0.1, 0.4), ancho=1.45, abajo=720)
    return l


def ada_cierra():
    l = Lamina()
    cierra(l, "ada", 600, 306, 158, gira=0.12)
    return l


def espaldas():
    """Me dieron la espalda para que yo pudiera estar solo."""
    l = sala(470, 41)
    butacas(l, 356, 120, 9, (150, 96, 88), 45)
    for q, x, y, s, an in (("nora", 860, 226, 100, 1.4), ("ada", 430, 250, 112, 1.45), ("irene", 610, 400, 92, 1.1)):
        g, _ = GENTE[q]
        c = g["pelo"]
        cuerpo(l, x, y, s, g, an, 700, semilla=46, detras=True)
        largo = 1.25 if q == "irene" else 0.62 if q == "ada" else 0.55
        f = [(x - s * .72, y + s * .1), (x - s * .82, y - s * .5), (x - s * .45, y - s * 1.12), (x + s * .45, y - s * 1.12), (x + s * .82, y - s * .5), (x + s * .72, y + s * .1), (x + s * (.72 if q == "irene" else .42), y + s * largo), (x, y + s * (largo + .08)), (x - s * (.72 if q == "irene" else .42), y + s * largo)]
        l.mancha(f, c, tono(c, 1.3), agua=1, semilla=47, tiembla=5)
        mechones(l, [[(x + s * k * .11, y - s * 1.05), (x + s * k * .16, y - s * .3), (x + s * k * .12, y + s * (largo - .05))] for k in range(-5, 6)], c, s * .032, 48)
        if q == "ada":
            l.mancha(elipse(x + s * .05, y - s * .95, s * .4, s * .34), c, tono(c, 1.4), semilla=49)
            mechones(l, [[(x + s * (.05 + .34 * math.cos(a)), y - s * (.95 + .28 * math.sin(a))), (x + s * .05, y - s * .97), (x + s * (.05 - .3 * math.cos(a + .6)), y - s * (.95 - .26 * math.sin(a)))] for a in np.linspace(0, 6, 8)], c, s * .03, 50)
    mesa(l)
    return l


def hilera():
    l = sala(300, 51)
    butacas(l, 190, 120, 14, (164, 116, 106), 55)
    butacas(l, 300, 170, 9, (150, 96, 88), 56)
    for q, x, y, s, com in (("ada", 520, 268, 44, 1), ("irene", 690, 300, 38, -1)):
        busto(l, q, x, y, s, abajo=440, ancho=1.3, gira=0.5 * com, mira=(0.4 * com, 0.4), ojos="bajos")
        g = GENTE[q][0]
        # las manos, con lo que comen
        my = y + s * 2.1
        f = [(x - s * .9, my + s * .9), (x - s * .5, my), (x + s * .5, my), (x + s * .9, my + s * .9)]
        l.mancha(f, g["ropa"], tono(g["ropa"], 1.2), agua=1, semilla=57, tiembla=2)
        l.mancha(elipse(x, my, s * .5, s * .26), g["piel"], agua=1, semilla=58, tiembla=2)
        l.mancha(elipse(x, my - s * .16, s * .38, s * .18), (232, 206, 150), (206, 160, 96), agua=1, semilla=59, tiembla=2)
        l.mancha([(x - s * 1.2, 430), (x + s * 1.2, 430), (x + s * 1.1, 560), (x - s * 1.1, 560)], g["pant"], tono(g["pant"], 1.2), agua=1, semilla=60, tiembla=4)
    cinta(l, 606, 16, 8)
    return l


# -- la ventana de Nora

def ventana_cielo():
    l = Lamina(papel=(232, 238, 226))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, 420), (-20, 470)], (206, 224, 228), (240, 236, 206), agua=0.9, borde=0, semilla=1, blando=4)
    for k in range(26):
        rng = np.random.default_rng(k)
        x, y = rng.uniform(-20, W), rng.uniform(300, 640)
        l.mancha(elipse(x, y, rng.uniform(60, 130), rng.uniform(40, 80)), tono(VERDE[k % 5], 1.25), tono(VERDE[(k + 2) % 5], 1.3), agua=0.5, borde=0.08, tiembla=16, semilla=100 + k, blando=2)
    return l


def ventana_troncos():
    l = Lamina()
    c = (86, 66, 54)

    def rama(x0, y0, x1, y1, g0, g1, sem, hondo=0):
        mx, my = (x0 + x1) / 2 + np.random.default_rng(sem).normal(0, 16), (y0 + y1) / 2
        a = math.atan2(y1 - y0, x1 - x0) + math.pi / 2
        ux, uy = math.cos(a), math.sin(a)
        gm = (g0 + g1) / 2
        f = [(x0 + ux * g0, y0 + uy * g0), (mx + ux * gm, my + uy * gm), (x1 + ux * g1, y1 + uy * g1), (x1 - ux * g1, y1 - uy * g1), (mx - ux * gm, my - uy * gm), (x0 - ux * g0, y0 - uy * g0)]
        l.mancha(f, c, tono(c, 1.35), agua=1, borde=0.25, semilla=sem, tiembla=3)
        if g0 > 10:
            l.rayas(f, tono(c, 0.6), angulo=80, cada=8, fuerza=0.4, semilla=sem)
            l.rayas(f, tono(c, 1.7), angulo=86, cada=19, fuerza=0.3, semilla=sem + 1)
        if hondo:   # se dividen y se vuelven a dividir
            rng = np.random.default_rng(sem + 50)
            for lado in (-1, 1):
                ang = a - math.pi / 2 + lado * rng.uniform(0.3, 0.65)
                largo = math.hypot(x1 - x0, y1 - y0) * rng.uniform(0.55, 0.75)
                rama(x1, y1, x1 + math.cos(ang) * largo, y1 + math.sin(ang) * largo, g1, g1 * 0.45, sem * 2 + lado + 7, hondo - 1)

    rama(290, 700, 320, 320, 52, 36, 3, 4)
    rama(860, 700, 830, 260, 62, 40, 5, 4)
    rama(560, 700, 575, 420, 26, 17, 9, 4)
    rama(1130, 700, 1105, 380, 34, 22, 12, 4)
    return l


def follaje(semilla):
    """Una mata de láminas, suelta: el juego la mece."""
    l = Lamina(460, 360)
    rng = np.random.default_rng(semilla)
    for k in range(9):
        a = rng.uniform(0, math.tau)
        r = rng.uniform(0, 1) ** .5
        l.mancha(elipse(230 + 130 * r * math.cos(a), 180 + 90 * r * math.sin(a), rng.uniform(56, 88), rng.uniform(42, 66), giro=rng.uniform(-30, 30)), VERDE[rng.integers(5)], VERDE[rng.integers(5)], agua=0.62, tiembla=14, semilla=semilla * 20 + k, borde=0.16)
    # las láminas, una a una, en el canto y por dentro
    for k in range(230):
        a = rng.uniform(0, math.tau)
        r = rng.uniform(0.2, 1.0) ** .6
        x, y = 230 + 196 * r * math.cos(a), 180 + 146 * r * math.sin(a)
        c = tono(VERDE[rng.integers(5)], rng.uniform(0.7, 1.35))
        t = rng.uniform(7, 14)
        l.mancha(elipse(x, y, t, t * .5, 8, rng.uniform(0, 180)), c, agua=0.85, tiembla=0, borde=0.2, semilla=k)
    return l


def ventana_marco():
    """El marco de la ventana alta, visto desde dentro."""
    l = Lamina()
    c = (168, 134, 100)
    for q in ([(-10, -10), (W + 10, -10), (W + 10, 34), (-10, 38)], [(-10, H - 44), (W + 10, H - 40), (W + 10, H + 10), (-10, H + 10)], [(-10, -10), (34, -10), (38, H + 10), (-10, H + 10)], [(W - 36, -10), (W + 10, -10), (W + 10, H + 10), (W - 34, H + 10)],
              [(588, 20), (610, 20), (612, H - 30), (590, H - 30)]):
        l.mancha(q, c, tono(c, 1.15), agua=1, suave=False, tiembla=3, borde=0.3, semilla=61)
        l.rayas(q, tono(c, 0.6), angulo=2 if q[1][0] - q[0][0] > 200 else 88, cada=9, fuerza=0.35, semilla=62)
    return l


def copas_verdes():
    """Desde arriba, los árboles verdes vuelven a ser copas."""
    l = Lamina(papel=(206, 214, 176))
    rng = np.random.default_rng(8)
    sitios = [(210, 200, 150), (560, 150, 170), (930, 210, 165), (330, 500, 175), (720, 480, 160), (1060, 540, 140), (60, 420, 110)]
    for x, y, r in sitios:
        l.mancha(elipse(x + 24, y + 30, r * 1.02, r * .96), (96, 112, 82), agua=0.45, borde=0, tiembla=16, semilla=int(x), blando=3)
    for i, (x, y, r) in enumerate(sitios):
        for k in range(26):
            a = k * 2.4
            q = r * math.sqrt(k / 26) * 0.86
            t = r * rng.uniform(.26, .40)
            l.mancha(elipse(x + q * math.cos(a), y + q * math.sin(a), t, t * .85), tono(VERDE[(i + k) % 5], rng.uniform(.85, 1.15)), VERDE[(k + 2) % 5], agua=0.62, tiembla=9, semilla=200 + i * 30 + k, borde=0.22)
        for k in range(90):
            a, q = rng.uniform(0, math.tau), r * rng.uniform(.1, 1.02)
            l.mancha(elipse(x + q * math.cos(a), y + q * math.sin(a), 8, 4, 8, rng.uniform(0, 180)), tono(VERDE[rng.integers(5)], rng.uniform(.65, 1.4)), agua=0.8, tiembla=0, semilla=k)
    return l


# -- Irene en la silla, de espaldas

def irene_ventana():
    l = Lamina(papel=(236, 226, 206))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, H + 20), (-20, H + 20)], PARED, (218, 204, 182), agua=0.9, semilla=71, suave=False)
    v = (330, 40, 870, 400)
    l.mancha([(v[0], v[1]), (v[2], v[1]), (v[2], v[3]), (v[0], v[3])], (220, 234, 220), agua=1, suave=False, semilla=72)
    rng = np.random.default_rng(73)
    for x in (430, 640, 800):
        l.mancha([(x - 14, v[3]), (x - 10, 200), (x + 12, 200), (x + 18, v[3])], (92, 72, 58), agua=0.9, semilla=int(x))
    for k in range(46):
        x, y = rng.uniform(v[0] + 40, v[2] - 40), rng.uniform(v[1] + 34, v[3] - 90)
        l.mancha(elipse(x, y, rng.uniform(34, 60), rng.uniform(26, 44)), VERDE[k % 5], VERDE[(k + 1) % 5], agua=0.62, tiembla=10, semilla=300 + k)
    c = (168, 134, 100)
    for q in ([(306, 16), (894, 12), (894, 46), (306, 50)], [(296, 392), (904, 388), (910, 430), (292, 434)], [(306, 16), (340, 16), (340, 420), (306, 420)], [(860, 14), (894, 14), (894, 420), (860, 420)], [(592, 30), (608, 30), (608, 400), (592, 400)]):
        l.mancha(q, c, tono(c, 1.15), agua=1, suave=False, tiembla=3, borde=0.3, semilla=74)
        l.rayas(q, tono(c, 0.6), angulo=3, cada=9, fuerza=0.3, semilla=75)
    l.mancha([(-20, 590), (W + 20, 584), (W + 20, H + 20), (-20, H + 20)], SUELO, tono(SUELO, .92), agua=0.95, suave=False, semilla=76)
    # la cámara de Nora, en su trípode
    for x in (1000, 1040, 1084):
        l.crayon([(1040, 330), (x, 600)], (70, 66, 66), 6, 0.9, x, suave=False)
    l.mancha([(1002, 270), (1080, 264), (1084, 326), (1004, 332)], (72, 70, 74), (104, 100, 104), agua=1, suave=False, tiembla=3, semilla=77)
    l.mancha([(960, 284), (1004, 278), (1004, 316), (962, 314)], (92, 90, 94), agua=1, suave=False, tiembla=3, semilla=78)
    return l


def silla():
    l = Lamina(300, 330)
    c = (150, 96, 70)
    f = [(40, 120), (260, 116), (268, 150), (34, 156)]
    for q in ([(52, 150), (74, 150), (70, 322), (48, 322)], [(228, 148), (250, 148), (256, 322), (234, 322)], [(92, 150), (108, 150), (108, 290), (94, 290)], [(192, 150), (208, 150), (210, 290), (194, 290)], f):
        l.mancha(q, c, tono(c, 1.2), agua=1, suave=False, tiembla=3, borde=0.3, semilla=81)
        l.rayas(q, tono(c, 0.55), cada=7, fuerza=0.35, semilla=82)
    return l


def irene_espaldas():
    l = Lamina(300, 470)
    cx, cy, s = 150, 100, 66
    ropa, pant, piel, c = IRENE["ropa"], IRENE["pant"], IRENE["piel"], IRENE["pelo"]
    for lado in (-1, 1):
        f = [(cx + lado * 6, 300), (cx + lado * 54, 300), (cx + lado * 48, 446), (cx + lado * 12, 446)]
        l.mancha(f, pant, tono(pant, 1.2), agua=1, suave=False, tiembla=3, semilla=83)
        l.rayas(f, tono(pant, 0.6), cada=7, fuerza=0.35, semilla=84)
        l.mancha(elipse(cx + lado * 32, 450, 28, 14), (78, 58, 46), agua=1, tiembla=2, semilla=85)
        # los brazos, arriba: las manos en el vidrio
        b = [(cx + lado * 44, 176), (cx + lado * 82, 196), (cx + lado * 112, 128), (cx + lado * 106, 70), (cx + lado * 84, 72), (cx + lado * 84, 122), (cx + lado * 62, 150)]
        l.mancha(b, ropa, tono(ropa, 1.25), agua=1, tiembla=3, semilla=86)
        l.rayas(b, tono(ropa, 0.6), cada=6, fuerza=0.35, semilla=87)
        l.mancha(elipse(cx + lado * 95, 52, 15, 19), piel, tono(piel, .9), agua=1, tiembla=2, semilla=88)
        for k in (-1, 0, 1):
            l.mancha(elipse(cx + lado * 95 + k * 9, 34 + abs(k) * 3, 4.6, 12), piel, agua=1, tiembla=1, semilla=89)
    t = [(cx - 50, 172), (cx + 50, 172), (cx + 62, 230), (cx + 58, 318), (cx - 58, 318), (cx - 62, 230)]
    l.mancha(t, ropa, tono(ropa, 1.2), agua=1, tiembla=4, semilla=90)
    l.rayas(t, tono(ropa, 0.6), cada=6, fuerza=0.35, semilla=91)
    f = [(cx - s * .78, cy), (cx - s * .8, cy - s * .6), (cx - s * .4, cy - s * 1.1), (cx + s * .4, cy - s * 1.1), (cx + s * .8, cy - s * .6), (cx + s * .78, cy), (cx + s * .8, cy + s * 1.2), (cx + s * .3, cy + s * 1.65), (cx - s * .3, cy + s * 1.65), (cx - s * .8, cy + s * 1.2)]
    l.mancha(f, c, tono(c, 1.35), agua=1, tiembla=4, semilla=92)
    mechones(l, [[(cx + k * 6, cy - s * 1.05), (cx + k * 11, cy + s * .2), (cx + k * 8, cy + s * 1.5)] for k in range(-5, 6)], c, 2.4, 93)
    return l


# -- el vasito

def suelo_del_vasito():
    l = Lamina(papel=(224, 208, 184))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, 190), (-20, 196)], PARED, tono(PARED, .92), agua=0.95, suave=False, semilla=1)
    butacas(l, 60, 140, 8, (150, 96, 88), 65)
    l.mancha([(-20, 190), (W + 20, 184), (W + 20, H + 20), (-20, H + 20)], SUELO, (222, 206, 178), agua=0.95, suave=False, semilla=2)
    for y in (250, 330, 430, 560):
        l.crayon([(0, y), (W * .5, y + 4), (W, y - 3)], tono(SUELO, .78), 2, 0.4, y)
    for k, x in enumerate((180, 520, 900)):
        l.crayon([(x, 200), (x - 60 + k * 50, H)], tono(SUELO, .78), 2, 0.35, k)
    l.mancha([(700, 200), (1000, 190), (1180, 420), (820, 460)], (250, 236, 200), agua=0.45, borde=0, tiembla=16, blando=4, semilla=4)
    cinta(l, 566, 24, 9)
    return l


def irene_de_rodillas():
    """Irene de rodillas, con los brazos hacia el vasito."""
    l = Lamina(520, 470)
    cx, cy, s = 260, 120, 82
    ropa, pant, piel = IRENE["ropa"], IRENE["pant"], IRENE["piel"]
    pelo_irene(l, cx, cy, s, True)
    for lado in (-1, 1):
        f = [(cx + lado * 20, 350), (cx + lado * 110, 350), (cx + lado * 146, 420), (cx + lado * 120, 456), (cx + lado * 24, 456)]
        l.mancha(f, pant, tono(pant, 1.2), agua=1, tiembla=4, semilla=94)
        l.rayas(f, tono(pant, 0.6), cada=7, fuerza=0.35, semilla=95)
    cuerpo(l, cx, cy, s, IRENE, 1.06, 384, semilla=96)
    for lado in (-1, 1):
        b = [(cx + lado * 58, 216), (cx + lado * 98, 240), (cx + lado * 116, 330), (cx + lado * 76, 408), (cx + lado * 50, 396), (cx + lado * 70, 326)]
        l.mancha(b, ropa, tono(ropa, 1.25), agua=1, tiembla=3, semilla=97)
        l.rayas(b, tono(ropa, 0.6), cada=6, fuerza=0.35, semilla=98)
        l.crayon(b[1:5], tono(ropa, 0.55), 2.4, 0.6, 99)
        l.mancha(elipse(cx + lado * 58, 412, 20, 17), piel, tono(piel, .92), agua=1, tiembla=2, semilla=100)
        for k in range(3):
            l.crayon([(cx + lado * (50 + k * 6), 412), (cx + lado * (44 + k * 6), 426)], tono(piel, .6), 1.8, .6, k)
    cara(l, cx, cy, s, IRENE, nino=True, ojos="bajos", mira=(0, .6), semilla=101)
    pelo_irene(l, cx, cy, s, False)
    return l


def vasito():
    """El recipiente con tierra y un brote; al costado, la tira de papel con
    marcas a lápiz y una fecha al lado de cada una."""
    l = Lamina(300, 420)
    v = [(58, 170), (242, 170), (222, 400), (78, 400)]
    l.mancha(v, (226, 234, 232), agua=0.55, suave=False, tiembla=2, semilla=1)
    t = [(66, 262), (150, 254), (234, 264), (222, 398), (78, 398)]
    l.mancha(t, (112, 78, 56), (142, 102, 72), agua=0.95, tiembla=4, semilla=2)
    l.rayas(t, (66, 44, 34), cada=8, fuerza=0.4, semilla=3)
    # el brote
    l.crayon([(148, 260), (144, 200), (152, 140), (146, 92)], (96, 142, 70), 9, 0.95, 4)
    for x, y, g in ((106, 82, 200), (190, 78, -20), (112, 148, 190), (190, 142, -14)):
        l.mancha(elipse(x, y, 40, 17, giro=g), (112, 162, 82), (146, 190, 96), agua=0.95, tiembla=3, semilla=int(x))
        l.crayon([(148, y + 18), ((148 + x) / 2, y + 7), (x, y)], (74, 112, 58), 2, .7, 5)
    # la tira con sus rayitas y sus fechas
    l.mancha([(164, 100), (214, 102), (210, 392), (162, 390)], (250, 244, 228), agua=0.97, suave=False, tiembla=2, semilla=6)
    rng = np.random.default_rng(7)
    for k in range(8):
        y = 376 - k * 34
        l.crayon([(166, y), (186, y + rng.normal(0, 1.5))], (70, 62, 70), 2.4, .9, k, suave=False)
        x = 191
        for _ in range(3):   # la fecha, garabateada
            l.crayon([(x, y - 5), (x + 3, y + 4), (x + 5, y - 3)], (96, 86, 96), 1.4, .8, k)
            x += 7
    # el canto del plástico, por delante
    l.crayon([(58, 170), (150, 178), (242, 170), (150, 162), (58, 170)], (150, 164, 164), 2.6, .7, 8)
    for a, b in (((58, 170), (78, 400)), ((242, 170), (222, 400)), ((78, 400), (222, 400))):
        l.crayon([a, b], (150, 164, 164), 2.6, .7, 9, suave=False)
    l.crayon([(82, 200), (94, 350)], (255, 255, 255), 6, .5, 10, suave=False)
    return l


# -- las piezas de las grabaciones

def fondo_brote():
    l = Lamina(papel=(238, 232, 214))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, 540), (-20, 540)], (226, 228, 208), (242, 232, 204), agua=0.7, borde=0, semilla=1, suave=False)
    l.mancha([(-20, 530), (300, 520), (620, 536), (900, 522), (W + 20, 534), (W + 20, H + 20), (-20, H + 20)], (118, 84, 62), (146, 106, 76), agua=1, semilla=2)
    l.rayas([(0, 535), (W, 535), (W, H), (0, H)], (70, 48, 38), cada=10, fuerza=0.35, semilla=3)
    rng = np.random.default_rng(4)
    for k in range(40):
        x, y = rng.uniform(0, W), rng.uniform(548, H)
        l.mancha(elipse(x, y, rng.uniform(3, 9), rng.uniform(2, 6), 8), tono((150, 116, 90), rng.uniform(.7, 1.3)), agua=.8, tiembla=0, semilla=k)
    return l


def fondo_raiz():
    l = Lamina(papel=(150, 112, 82))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, 96), (-20, 100)], (230, 226, 206), agua=1, suave=False, semilla=1)
    l.mancha([(-20, 92), (400, 84), (800, 98), (W + 20, 88), (W + 20, H + 20), (-20, H + 20)], (128, 92, 66), (98, 68, 52), agua=1, semilla=2, borde=.1)
    l.rayas([(0, 100), (W, 100), (W, H), (0, H)], (62, 42, 34), cada=12, fuerza=0.3, semilla=3)
    rng = np.random.default_rng(5)
    for k in range(120):
        x, y = rng.uniform(0, W), rng.uniform(116, H)
        l.mancha(elipse(x, y, rng.uniform(3, 14), rng.uniform(2, 9), 9), tono((156, 124, 98), rng.uniform(.6, 1.25)), agua=.75, tiembla=1, semilla=k)
    # la piedra
    p = [(500, 330), (590, 296), (700, 306), (764, 356), (752, 424), (660, 456), (548, 446), (488, 396)]
    l.mancha(p, (158, 154, 150), (194, 188, 178), agua=1, borde=.35, semilla=6)
    l.rayas(p, (92, 90, 92), cada=9, fuerza=.35, semilla=7)
    l.crayon([(560, 330), (620, 350), (690, 340)], (96, 94, 96), 3, .5, 8)
    return l


def fondo_planta():
    l = Lamina(papel=(236, 232, 216))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, H + 20), (-20, H + 20)], (222, 224, 204), (240, 226, 200), agua=.8, borde=0, suave=False, semilla=1)
    for k, (x, y) in enumerate([(120, 120), (1040, 180), (980, 560), (180, 560), (620, 80)]):
        l.mancha(elipse(x, y, 170, 120), tono(VERDE[k], 1.35), agua=.28, borde=0, tiembla=20, blando=5, semilla=k)
    return l


def pieza_tallo(color, semilla):
    """Un toque de pincel redondo: con muchos se hace un tallo o una raíz."""
    l = Lamina(64, 64)
    l.mancha(elipse(32, 32, 24, 24), color, tono(color, 1.18), agua=1, borde=.35, tiembla=2, semilla=semilla)
    l.rayas(elipse(32, 32, 22, 22), tono(color, .6), cada=6, grueso=1, fuerza=.35, semilla=semilla)
    return l


def hoja(w, h, color, semilla):
    """Una hoja tumbada, con el rabillo a la izquierda."""
    l = Lamina(w, h)
    m = h / 2
    f = [(6, m), (w * .22, m - h * .30), (w * .55, m - h * .42), (w * .86, m - h * .20), (w - 6, m), (w * .86, m + h * .20), (w * .55, m + h * .42), (w * .22, m + h * .30)]
    l.mancha(f, color, tono(color, 1.25), agua=1, borde=.28, tiembla=3, semilla=semilla)
    l.rayas(f, tono(color, .6), cada=7, grueso=1, fuerza=.35, semilla=semilla)
    l.crayon([(6, m), (w * .5, m + 1), (w - 12, m)], tono(color, .55), max(1.6, h * .03), .75, semilla)
    for k in (.3, .5, .7):
        for s in (-1, 1):
            l.crayon([(w * k, m), (w * (k + .12), m + s * h * .26)], tono(color, .6), 1.4, .5, semilla)
    return l


def dedo():
    """La punta de un dedo que se acerca, desde la derecha."""
    l = Lamina(520, 200)
    p = ADA["piel"]
    f = [(16, 96), (30, 64), (80, 50), (200, 46), (360, 38), (540, 24), (540, 176), (360, 156), (200, 146), (80, 140), (30, 128)]
    l.mancha(f, p, tono(p, 1.06), agua=1, borde=.2, tiembla=3, semilla=1)
    l.mancha([(80, 140), (200, 122), (380, 132), (540, 146), (540, 180), (360, 158), (200, 148)], tono(p, .8), agua=.6, borde=0, tiembla=4, semilla=2)
    l.mancha([(20, 82), (36, 62), (84, 56), (94, 76), (60, 88)], (244, 214, 196), agua=.9, borde=.25, tiembla=1, semilla=3)
    for x in (204, 214, 360, 372):
        l.crayon([(x, 60), (x + 6, 92), (x, 128)], tono(p, .64), 2, .5, x)
    l.crayon(f[:6], tono(p, .55), 2.4, .5, 4)
    l.crayon(f[5:], tono(p, .55), 2.4, .5, 5)
    return l


def bicho():
    """Un animal pequeño de alas claras. Para él, todo esto va despacio."""
    l = Lamina(120, 90)
    l.mancha(elipse(62, 56, 26, 12), (74, 62, 66), (110, 92, 90), agua=1, tiembla=1, semilla=1)
    l.mancha(elipse(92, 52, 12, 10), (60, 50, 54), agua=1, tiembla=1, semilla=2)
    l.mancha(elipse(98, 49, 5, 5), (150, 70, 56), agua=1, tiembla=0, semilla=3)
    for x in (48, 62, 76):
        l.crayon([(x, 64), (x - 4, 74), (x + 3, 84)], (60, 50, 54), 1.8, .9, x)
    return l


def ala():
    l = Lamina(90, 50)
    l.mancha([(6, 40), (30, 10), (70, 6), (84, 20), (50, 40)], (206, 216, 224), (236, 236, 236), agua=.72, borde=.3, tiembla=1, semilla=1)
    for q in ([(8, 40), (40, 22), (78, 16)], [(8, 40), (44, 32), (64, 32)]):
        l.crayon(q, (130, 140, 150), 1.4, .7, 2)
    return l


def gota():
    l = Lamina(40, 50)
    l.mancha([(20, 4), (32, 26), (28, 42), (20, 46), (12, 42), (8, 26)], (170, 204, 214), (214, 232, 234), agua=.85, borde=.4, tiembla=0, semilla=1)
    l.mancha(elipse(15, 32, 3, 5), (255, 255, 255), agua=.9, borde=0, tiembla=0)
    return l


# -- la libreta y lo demás

def libreta():
    l = Lamina(papel=(246, 238, 220))
    l.mancha([(-20, -20), (W + 20, -20), (W + 20, H + 20), (-20, H + 20)], (248, 240, 222), (238, 228, 204), agua=.8, borde=0, suave=False, semilla=1)
    for y in range(56, H, 38):
        l.crayon([(0, y), (W, y + 1)], (170, 186, 196), 1.4, .4, y, suave=False, pasadas=1)
    l.mancha([(0, 0), (26, 0), (30, H), (0, H)], (200, 180, 150), agua=.4, borde=0, suave=False, semilla=2, blando=3)
    return l


def trazo():
    """Un trazo corto de lápiz, tumbado."""
    l = Lamina(64, 16)
    l.crayon([(5, 8), (32, 7.4), (59, 8)], (74, 58, 58), 5, 1.0, 3)
    return l


def paquete():
    l = Lamina(150, 104)
    f = [(8, 10), (142, 6), (144, 94), (6, 98)]
    l.mancha(f, (244, 232, 204), (232, 214, 178), agua=1, suave=False, tiembla=2, borde=.3, semilla=1)
    l.crayon([(10, 12), (74, 56), (142, 8)], (156, 124, 90), 2.4, .7, 2, suave=False)
    l.crayon([(8, 96), (58, 48)], (156, 124, 90), 1.6, .4, 3, suave=False)
    l.crayon([(144, 92), (90, 48)], (156, 124, 90), 1.6, .4, 4, suave=False)
    l.mancha(elipse(75, 54, 12, 11), (178, 82, 62), agua=1, tiembla=2, semilla=5)
    return l


def valle_abajo():
    """El Valle visto desde la meseta: la lámina del mapa, con la mesa a la
    sombra de la sala."""
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/mapas/valle_c0")
    m = Image.open(os.path.join(raiz, "fondo_borde.png")).convert("RGB")
    e = 2048 / 3000
    # el lindero y el terreno, con el pie del grande
    x1 = 2048
    ancho = 1180
    alto = round(ancho * H / W)
    y0 = int(1500 * e * m.size[1] / 1280 - alto / 2)
    y0 = max(0, min(m.size[1] - alto, y0))
    t = m.crop((x1 - ancho, y0, x1, y0 + alto)).resize((W, H), Image.LANCZOS)
    l = Lamina(papel=(240, 232, 214))
    a = np.asarray(t, np.float32)
    a = a * np.array([.90, .86, .84]) + grano(W, H)[..., None] * 6
    l.a[..., :3] = a
    yy, xx = np.mgrid[0:H, 0:W]
    bor = np.clip(np.hypot((xx - W / 2) / (W * .62), (yy - H / 2) / (H * .66)) - .62, 0, 1)[..., None] * 1.1
    l.a[..., :3] = l.a[..., :3] * (1 - bor) + np.array([92, 74, 66]) * bor
    return l


def luz():
    """Alguien de abajo, desde aquí: un punto de luz."""
    l = Lamina(32, 32)
    yy, xx = np.mgrid[0:32, 0:32]
    r = np.hypot(xx - 15.5, yy - 15.5)
    l.a[..., :3] = (255, 236, 176)
    l.a[..., 3] = np.clip(np.exp(-(r / 5.5) ** 2) * 1.1, 0, 1) * np.clip((15.5 - r) / 4, 0, 1)
    return l


def cubierta():
    """El canto de la cubierta de la cápsula alrededor de lo que se mira."""
    w, h = 1280, 760
    l = Lamina(w, h)
    metal = (112, 126, 122)
    fuera = [(6, 60), (60, 8), (w - 60, 8), (w - 6, 60), (w - 6, h - 60), (w - 60, h - 8), (60, h - 8), (6, h - 60)]
    l.mancha(fuera, metal, (146, 158, 150), agua=1, suave=False, tiembla=4, borde=.35, semilla=1)
    l.rayas(fuera, (70, 82, 80), cada=9, fuerza=.3, semilla=2)
    # el hueco
    hx, hy = 44, 44
    im = Image.new("L", (w * 2, h * 2), 255)
    ImageDraw.Draw(im).rounded_rectangle((hx * 2, hy * 2, (w - hx) * 2, (h - hy) * 2), 76, fill=0)
    l.a[..., 3] *= np.asarray(im.resize((w, h), Image.BOX), np.float32) / 255
    l.crayon([(hx + 30, hy - 3), (w - hx - 30, hy - 3)], (64, 74, 74), 4, .7, 3, suave=False)
    l.crayon([(hx + 30, h - hy + 3), (w - hx - 30, h - hy + 3)], (196, 204, 196), 3, .6, 4, suave=False)
    for x in list(range(110, w - 60, 132)):
        for y in (24, h - 24):
            l.mancha(elipse(x, y, 6, 6), (176, 182, 172), (90, 100, 98), agua=1, tiembla=0, borde=.5, semilla=x)
    for y in range(120, h - 60, 130):
        for x in (24, w - 24):
            l.mancha(elipse(x, y, 6, 6), (176, 182, 172), (90, 100, 98), agua=1, tiembla=0, borde=.5, semilla=y)
    return l


def perilla():
    l = Lamina(96, 96)
    l.mancha(elipse(48, 48, 38, 38), (186, 132, 74), (220, 176, 106), agua=1, borde=.4, tiembla=2, semilla=1)
    l.rayas(elipse(48, 48, 34, 34), (112, 74, 42), cada=7, fuerza=.35, semilla=2)
    l.crayon([(48, 46), (48, 14)], (70, 46, 34), 6, .95, 3, suave=False)
    l.mancha(elipse(48, 48, 9, 9), (112, 74, 46), agua=1, tiembla=1, semilla=4)
    return l


def gente():
    """Los de abajo, vistos despacio: siluetas lavadas de gente que anda, sin
    cara ni nombre. Seis filas (tres personas, hacia la derecha y en espejo)
    y nueve columnas: de pie y los ocho tiempos del paso."""
    from PIL import ImageOps
    ficha = Image.new("RGBA", (900, 900), (0, 0, 0, 0))
    for fila, quien in enumerate(("kai", "leira", "erik")):
        hoja = Image.open(RAIZ / f"assets/arte/valle/elenco_perfil/{quien}/{quien}_perfil_hoja12_200x300.png").convert("RGBA")
        for k in range(9):
            c = hoja.crop((k * 200, 0, k * 200 + 200, 300)).resize((100, 150), Image.LANCZOS)
            a = np.asarray(c, float)
            luz = a[..., :3].mean(-1, keepdims=True)
            lavado = np.array([255, 244, 214.0]) * (0.72 + 0.28 * luz / 255)
            f = np.concatenate([lavado, a[..., 3:] * 0.9], -1).clip(0, 255).astype("uint8")
            c = Image.fromarray(f, "RGBA").filter(ImageFilter.GaussianBlur(0.8))
            ficha.paste(c, (k * 100, fila * 150))
            ficha.paste(ImageOps.mirror(c), (k * 100, (fila + 3) * 150))
    return ficha


def desenfocada(f):
    """La misma lámina antes de secarse: manchas de color sin rasgos."""
    def hace():
        l = f()
        im = l.imagen().convert("RGB")
        im = im.resize((W // 4, H // 4), Image.BOX).filter(ImageFilter.GaussianBlur(9)).resize((W, H), Image.BICUBIC)
        s = Lamina(papel=(236, 226, 208))
        s.a[..., :3] = np.asarray(im, np.float32) + grano(W, H)[..., None] * 9 + _ruido(W, H, 60, 5)[..., None] * 8
        return s
    return hace


LAMINAS = {
    "todas": todas, "todas_cierran": todas_cierran, "todas_adios": todas_adios, "gente": gente, "todas_arboles": todas_arboles,
    "ada_sentada": ada_sentada, "ada_sentada_cierra": ada_sentada_cierra, "ada_sentada_habla": ada_sentada_habla, "ada_sentada_agua": desenfocada(ada_sentada),
    "nora": nora, "nora_sin_ventana": nora_sin_ventana, "nora_cierra": nora_cierra, "ada": ada, "ada_cierra": ada_cierra, "espaldas": espaldas, "hilera": hilera,
    "ventana_cielo": ventana_cielo, "ventana_troncos": ventana_troncos, "ventana_marco": ventana_marco, "copas_verdes": copas_verdes,
    **{f"follaje_{i}": (lambda i=i: follaje(i + 1)) for i in range(4)},
    "irene_ventana": irene_ventana, "silla": silla, "irene_espaldas": irene_espaldas,
    "suelo_del_vasito": suelo_del_vasito, "irene_de_rodillas": irene_de_rodillas, "vasito": vasito,
    "fondo_brote": fondo_brote, "fondo_raiz": fondo_raiz, "fondo_planta": fondo_planta,
    "tallo": lambda: pieza_tallo((128, 170, 88), 1), "raiz": lambda: pieza_tallo((236, 218, 180), 2),
    "hoja": lambda: hoja(220, 110, (112, 162, 82), 1), "foliolo": lambda: hoja(150, 48, (96, 150, 88), 2),
    "dedo": dedo, "bicho": bicho, "ala": ala, "gota": gota,
    "libreta": libreta, "trazo": trazo, "paquete": paquete, "valle_abajo": valle_abajo, "luz": luz, "cubierta": cubierta, "perilla": perilla,
}


def guardar(l, ruta):
    im = l if isinstance(l, Image.Image) else l.imagen()
    # Lo que casi no se ve deja un cerco cuadrado al reducir los colores.
    im.putalpha(im.getchannel("A").point(lambda a: 0 if a < 12 else a))
    if im.getextrema()[3][0] == 255:
        im.convert("RGB").quantize(256, dither=Image.FLOYDSTEINBERG).save(ruta)
    elif max(im.size) >= 400:
        im.quantize(256, method=Image.Quantize.FASTOCTREE).save(ruta)
    else:
        im.save(ruta)


if __name__ == "__main__":
    salida = sys.argv[1] if len(sys.argv) > 1 else "assets/arte/valle/contemplar"
    os.makedirs(salida, exist_ok=True)
    for nombre in sys.argv[2:] or LAMINAS:
        guardar(LAMINAS[nombre](), os.path.join(salida, nombre + ".png"))
        print(nombre)
