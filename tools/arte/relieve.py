#!/usr/bin/env python3
"""Le da volumen al mapa del Valle: luz sobre el suelo y edificios que se levantan.

    python3 tools/arte/relieve.py <carpeta de trabajo> assets/mapas/valle_c0

Corre `mapa.py` (el mismo mapa, las mismas casas, la misma colisión) apuntando
dónde pone cada edificio, y deja en la carpeta del juego:

- `suelo.png`: el suelo sin edificios, iluminado desde el noroeste a partir de
  un mapa de alturas (piedra, poros, grietas, la piedra del mirador, raíces) y
  con las sombras que echan las casas.
- `volumenes.png` y `volumenes.ron`: lo que está de pie (casas, puestos,
  soportes, troncos, matas), cada cosa con el punto donde pisa. El juego las
  ordena por profundidad y las aclara cuando el narrador pasa por detrás.

La hoja plana (`fondo_borde.png`) sigue siendo la de `mapa_a_juego.py`: es lo
que se ve al subir a mirar, cuando el Valle vuelve a ser un dibujo.
"""
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

AQUI = Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI))
from estilo import Lienzo, blur, hexc, mix, smooth  # noqa: E402

PAPEL = hexc("#fbf5e8")
# De dónde viene la luz, en px de pantalla: del noroeste.
LUZ = np.array([-0.62, -0.78])


# --- el suelo ----------------------------------------------------------------

def correr_mapa(trabajo: Path) -> dict:
    """Corre mapa.py sin dibujar los edificios y devuelve lo que pintó."""
    texto = (AQUI / "mapa.py").read_text(encoding="utf-8")

    def cambia(viejo, nuevo):
        nonlocal texto
        assert texto.count(viejo) == 1, (texto.count(viejo), viejo)
        texto = texto.replace(viejo, nuevo)

    # Las casas se apuntan en vez de pintarse; los muebles y los bancos, no.
    cambia("def village(cx, cy", """CASAS = []
_plana = house
def house(x, y, w, h, roof, rot=0.0, ink=0.55):
    if (w >= 40 and h >= 22) and not (400 < x < 800 and 1810 < y < 1990):
        CASAS.append(dict(x=float(x), y=float(y), w=float(w), h=float(h), techo=str(roof), rot=float(rot)))
        BLOCK.append(('poly', [(x + dx * math.cos(rot) - dy * math.sin(rot), y + dx * math.sin(rot) + dy * math.cos(rot))
                               for dx, dy in ((-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2))]))
    else: _plana(x, y, w, h, roof, rot, ink)

def village(cx, cy""")
    cambia("tick('etiquetas')", "raise StopIteration")
    donde = {"__file__": str(AQUI / "mapa.py"), "__name__": "mapa"}
    viejo, sys.argv = sys.argv, ["mapa.py", str(trabajo)]
    try:
        exec(compile(texto, "mapa.py", "exec"), donde)
    except StopIteration:
        pass
    sys.argv = viejo
    return donde


def mitad(a):
    a = np.asarray(a, np.float32)
    return (a[0::2, 0::2] + a[1::2, 0::2] + a[0::2, 1::2] + a[1::2, 1::2]) / 4


def alturas(g: dict, casas: list) -> tuple:
    """El mapa de alturas a media resolución, en px del mapa: (suelo, con casas)."""
    lz, capas = g["LZ"], g["PRE"]
    h, w = g["H"] // 2, g["W"] // 2
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32) * 2 + 1
    piedra = blur(mitad(g["stone"]), 9)
    # Un terreno que ondula despacio: más en la piedra que en las vetas.
    onda = blur(mitad(lz.N_LOW), 6)
    z = 14 * piedra + onda * (34 * piedra + 16 * (1 - piedra))
    z += (mitad(lz.N_MID) - 0.5) * 5 * piedra
    for x, y, r, gal in g["pores"]:
        d = np.hypot(xx - x, (yy - y) / 0.85) / r
        # Las cuencas de las galerías se pisan: son suaves. Los poros, hondos.
        z -= (0.42 if gal else 0.95) * r * smooth(1.05 - d, 0, 0.75)
    grieta = blur(mitad(g["cracks"]), 1.5)
    z = z * (1 - grieta) - 60 * grieta
    z += PIEDRA_ALTO * altura_de_la_piedra(xx, yy)
    for cx, cy, r, alto in ((2120, 980, 64, 40), (3520, 2380, 112, 34)):
        z += alto * np.sqrt(np.clip(1 - ((xx - cx) ** 2 + (yy - cy) ** 2) / r ** 2, 0, 1))
    d = np.hypot((xx - 3330) / 195, (yy - 380) / 150)
    z -= 34 * smooth(1.05 - d, 0, 1)
    z += 26 * blur(mitad(capas["gran_arbol"]), 3)
    z += 7 * blur(mitad(capas["cultivos"]), 1)
    z -= 5 * blur(mitad(capas["caminos"]), 2)
    # Los muros del instituto, que se ve por dentro: salas hondas, tabiques altos.
    im = Image.new("L", (w, h), 0)
    lapiz = ImageDraw.Draw(im)
    lapiz.rectangle([v / 2 for v in (g["IX0"], g["IY0"], g["IX1"], g["IY1"])], fill=255)
    for _, r, _c in g["SALAS_INST"]:
        lapiz.rectangle([v / 2 for v in r], fill=0)
    for gx in g["VANOS_INST"]:
        lapiz.rectangle([(gx - 18) / 2, 1922 / 2, (gx + 18) / 2, 1934 / 2], fill=0)
    z += 30 * blur(np.asarray(im, np.float32) / 255, 0.7)
    con = z.copy()
    for c in casas:
        im = Image.new("L", (w, h), 0)
        ImageDraw.Draw(im).polygon([(x / 2, y / 2) for x, y in planta(c)], fill=255)
        con += np.asarray(im, np.float32) / 255 * (c["alto"] * 0.9)
    for x, y in SOPORTES:
        con[int(y / 2) - 33:int(y / 2) + 33, max(int(x / 2) - 33, 0):int(x / 2) + 33] += 150
    return z, con, grieta


MIRADOR, PIEDRA_ALTO = (1440, 1500), 30
SOPORTES = [(1760, 330), (4010, 330), (1760, 2440), (4010, 2440)]


def altura_de_la_piedra(x, y):
    """La piedra del mirador se sube: 0 al pie, 1 arriba. El juego usa la
    misma cuenta para levantar a quien está encima (`relieve.rs`)."""
    d = np.hypot((x - MIRADOR[0]) / 150, (y - MIRADOR[1]) / 120)
    return smooth(1.10 - d, 0, 0.30)


def iluminar(fondo, g, casas):
    z, con, grieta = alturas(g, casas)
    h, w = z.shape
    gy, gx = np.gradient(z, 2.0)
    # Pendiente hacia la luz: lo que sube al alejarse del noroeste se enciende.
    pend = gx * -LUZ[0] + gy * -LUZ[1]
    luz = np.tanh(pend * 1.5)
    # Sombras echadas: se camina hacia la luz mirando si algo tapa el sol.
    # Solo las del terreno: las de las casas las pone el juego, que las
    # mueve con la hora del día.
    con = z
    sombra = np.zeros_like(z)
    for paso in range(2, 92, 3):
        dx, dy = int(round(LUZ[0] * paso)), int(round(LUZ[1] * paso))
        tapa = np.full_like(z, -1e3)
        tapa[max(-dy, 0):, max(-dx, 0):] = con[:h + min(dy, 0), :w + min(dx, 0)]
        sombra = np.maximum(sombra, smooth(tapa - z - paso * 2 * 0.95, 0, 7))
    sombra = blur(sombra, 1.6)
    # Lo hondo recibe menos cielo.
    hondo = np.clip((blur(z, 26) - z) / 60, 0, 1)
    f = np.asarray(fondo.resize((w, h), Image.LANCZOS), np.float32) / 255
    frio = np.array([0.60, 0.55, 0.74], np.float32)
    oscuro = np.clip(-luz, 0, 1) * 0.62 + hondo * 0.5
    f = f * (1 - np.clip(oscuro, 0, 0.85)[..., None] * (1 - frio))
    f = f * (1 - 0.60 * sombra[..., None] * (1 - frio))
    claro = np.clip(luz, 0, 1)[..., None] * 0.5 * (1 - 0.6 * sombra[..., None])
    f = f + (np.array([1.0, 0.97, 0.86], np.float32) - f) * claro
    f = cantil_de_la_piedra(f, g)
    return pared_de_las_grietas(f, g, grieta), z


def cantil_de_la_piedra(f, g):
    """El lado sur de la piedra del mirador, que cae a plomo hacia quien mira."""
    lz = g["LZ"]
    h, w = f.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32) * 2 + 1
    ang = np.arctan2((yy - MIRADOR[1]) / 120, (xx - MIRADOR[0]) / 150)
    d = np.hypot((xx - MIRADOR[0]) / 150, (yy - MIRADOR[1]) / 120) / (1 + 0.10 * np.sin(3 * ang + 1.6))
    sur = smooth(np.sin(ang), 0.05, 0.5)
    m = blur((((d > 1.10 - 0.26 * sur) & (d < 1.10)).astype(np.float32)) * (sur > 0), 0.8) * mitad(g["stone"]).clip(0, 1)
    t = np.clip((d - (1.10 - 0.26 * sur)) / np.maximum(0.26 * sur, 0.02), 0, 1)
    grano = mitad(lz.GRAIN)
    tono = (0.93 - 0.20 * t) * (0.90 + 0.20 * grano) * (1 - 0.14 * np.cos(ang).clip(0, 1))
    tono *= 0.95 + 0.06 * np.sin(ang * 34 + mitad(lz.N_MID) * 7)
    f = f * (1 - m[..., None]) + hexc("#d2b494")[None, None] * tono[..., None] * m[..., None]
    canto = np.exp(-((d - (1.10 - 0.26 * sur)) / 0.018) ** 2) * sur
    return f + (1 - f) * (canto * 0.55)[..., None]


def pared_de_las_grietas(f, g, grieta):
    """Mirando desde el sur se ve la pared norte de cada grieta."""
    lz = g["LZ"]
    h, w = grieta.shape
    alto = 15  # a media resolución
    borde = grieta > 0.5
    fuera = np.full((h, w), 1e3, np.float32)
    lejos = np.full(w, 1e3, np.float32)
    for y in range(h):
        lejos = np.where(borde[y], lejos + 1, 0)
        fuera[y] = lejos
    filo = borde & (fuera <= alto + 6 * mitad(lz.N_MID))
    t = np.clip(fuera / alto, 0, 1)
    veta = np.asarray(Image.fromarray(((mitad(lz.GRAIN)[:1] * 255).repeat(h, 0)).astype(np.uint8)), np.float32) / 255
    estrato = 0.5 + 0.5 * np.sin(fuera * 1.15 + mitad(lz.N_LOW) * 9)
    tono = (0.86 - 0.40 * t) * (0.86 + 0.22 * veta + 0.09 * estrato)
    pared = hexc("#b98a68")[None, None] * tono[..., None]
    m = blur(filo.astype(np.float32), 0.7)[..., None]
    f = f * (1 - m) + pared * m
    # Sombra al pie de la pared y un filo de luz en el labio del sur.
    pie = borde & (fuera > alto) & (fuera < alto + 16)
    k = np.where(pie, 1 - (fuera - alto) / 16, 0)
    f *= 1 - 0.34 * blur(k.astype(np.float32), 1)[..., None]
    labio = np.zeros((h, w), np.float32)
    labio[1:] = (borde[:-1] & ~borde[1:])
    return f + (1 - f) * np.clip(blur(labio, 1.2) * 1.3, 0, 0.55)[..., None]


# --- lo que está de pie ------------------------------------------------------

def planta(c):
    ca, sa = math.cos(c["rot"]), math.sin(c["rot"])
    return [(c["x"] + dx * ca - dy * sa, c["y"] + dx * sa + dy * ca)
            for dx, dy in ((-c["w"] / 2, -c["h"] / 2), (c["w"] / 2, -c["h"] / 2),
                           (c["w"] / 2, c["h"] / 2), (-c["w"] / 2, c["h"] / 2))]


class Hoja:
    """Un papelito transparente donde se pinta una pieza, opaca, en acuarela."""

    lz = None
    vez = 0

    def __init__(self, ancho, alto):
        if Hoja.lz is None:
            Hoja.lz = Lienzo(1100, 1100, ["x"], {}, seed=31)
        self.w, self.h = int(ancho), int(alto)
        Hoja.vez += 1
        r = np.random.default_rng(Hoja.vez)
        self.ox = int(r.integers(0, 1100 - self.w))
        self.oy = int(r.integers(0, 1100 - self.h))
        self.rgb = np.ones((self.h, self.w, 3), np.float32)
        self.a = np.zeros((self.h, self.w), np.float32)

    def bb(self):
        return (self.ox, self.oy, self.w, self.h)

    def poli(self, puntos):
        return Lienzo.poly((0, 0, self.w, self.h), puntos)

    def linea(self, a, b, r):
        return Lienzo.cap((0, 0, self.w, self.h), a, b, r)

    def elipse(self, c, rx, ry, rot=0.0):
        return Lienzo.ell((0, 0, self.w, self.h), c, rx, ry, rot)

    def pinta(self, m, color, fuerza=0.9, luz=None, alfa=1.0, **kw):
        """Aguada sobre papel, opaca. `luz` (h, w) multiplica el tono."""
        d = dict(opacity=fuerza, warp=1.8, soft=0.7, edge=0.55, rim=1.8, gran=0.10, var=0.22, bloom=0.25)
        d.update(kw)
        rgb, al, mw = self.lz.wash(self.bb(), m, hexc(color), **d)
        c = PAPEL * (1 - al[..., None]) + PAPEL * rgb * al[..., None]
        if luz is not None:
            c = np.clip(c * luz[..., None], 0, 1)
        k = smooth(mw, 0.25, 0.75) * alfa
        oa = k + self.a * (1 - k)
        self.rgb = np.where(oa[..., None] > 1e-4,
                            (c * k[..., None] + self.rgb * (self.a * (1 - k))[..., None])
                            / np.maximum(oa, 1e-4)[..., None], self.rgb)
        self.a = oa

    def tinta(self, m, color="#5a3a28", fuerza=0.35):
        m = m * self.a * fuerza
        self.rgb = self.rgb * (1 - m[..., None]) + hexc(color) * m[..., None]

    def imagen(self):
        # Bajo lo transparente queda el color de la orilla: sin cerco blanco.
        rgb = self.rgb.copy()
        lleno = self.a > 0.02
        if lleno.any():
            borroso = np.dstack([blur(rgb[..., i] * lleno, 3) for i in range(3)])
            peso = blur(lleno.astype(np.float32), 3)[..., None]
            rgb = np.where(lleno[..., None], rgb, borroso / np.maximum(peso, 1e-3))
        return Image.fromarray((np.dstack([np.clip(rgb, 0, 1), self.a]) * 255 + 0.5).astype(np.uint8), "RGBA")


MUROS = ["#ecd9b4", "#e6c9a0", "#e9dcc6", "#dfc3a6", "#e8d2b8", "#d9cdb4"]


def casa(c, semilla):
    """Una casa vista desde el sur y desde arriba: fachada, tejado y chimenea."""
    r = np.random.default_rng(semilla)
    w, h, rot, alto = c["w"], c["h"], c["rot"], c["alto"]
    cumbrera = 12 + 0.26 * h
    ca, sa = math.cos(rot), math.sin(rot)
    mx, arriba = int(w * 0.62 + h * 0.3) + 16, int(h / 2 + alto + cumbrera) + 26
    pieza = Hoja(2 * mx, arriba + int(h / 2 + abs(sa) * w / 2) + 16)
    px, py = mx, arriba

    def R(dx, dy, z=0.0):
        return (px + dx * ca - dy * sa, py + dx * sa + dy * ca - z)

    yy, _ = np.mgrid[0:pieza.h, 0:pieza.w].astype(np.float32)
    muro = MUROS[int(r.integers(len(MUROS)))]
    vuelo = 6
    # Faldón de atrás: apenas asoma por encima de la cumbrera, y le da el sol.
    pieza.pinta(pieza.poli([R(-w / 2 - vuelo, -h / 2 - vuelo, alto - 3), R(w / 2 + vuelo, -h / 2 - vuelo, alto - 3),
                            R(w / 2 + vuelo, 0, alto + cumbrera), R(-w / 2 - vuelo, 0, alto + cumbrera)]),
                mix(c["techo"], "#fff2c8", 0.48), 0.75)
    # El costado que el giro deja ver.
    if abs(rot) > 0.015:
        s = 1 if rot > 0 else -1
        pieza.pinta(pieza.poli([R(s * w / 2, h / 2), R(s * w / 2, -h / 2), R(s * w / 2, -h / 2, alto),
                                R(s * w / 2, 0, alto + cumbrera), R(s * w / 2, h / 2, alto)]),
                    mix(muro, "#7a6a90", 0.30 if s > 0 else 0.05), 0.95)
    # La fachada: más oscura arriba, bajo el alero, y sucia al pie.
    pie = R(0, h / 2)[1]
    t = np.clip((pie - yy) / alto, 0, 1)
    sombra = 1 - 0.30 * smooth(t, 0.70, 0.95) - 0.12 * smooth(-t, -0.16, 0.0)
    pieza.pinta(pieza.poli([R(-w / 2, h / 2), R(w / 2, h / 2), R(w / 2, h / 2, alto), R(-w / 2, h / 2, alto)]),
                muro, 0.95, luz=sombra * 0.97)
    F = lambda dx, z: R(dx, h / 2, z)  # un punto de la fachada
    rect = lambda x0, x1, z0, z1: pieza.poli([F(x0, z0), F(x1, z0), F(x1, z1), F(x0, z1)])
    # Zócalo de piedra y vigas en las esquinas.
    pieza.pinta(rect(-w / 2, w / 2, 0, 7), "#a89a88", 0.8, bloom=0)
    for x in (-w / 2 + 2, w / 2 - 2):
        pieza.pinta(rect(x - 2, x + 2, 0, alto), "#8a6242", 0.8, bloom=0)
    # Puerta y ventanas.
    ph = min(34, alto * 0.66)
    puerta = c.get("puerta")
    if puerta is not None:
        pieza.pinta(rect(puerta - 12, puerta + 12, 0, ph + 4), "#8a6242", 0.85, bloom=0)
        pieza.pinta(rect(puerta - 9, puerta + 9, 0, ph), "#5d3a26", 0.95, bloom=0)
        pieza.tinta(pieza.linea(F(puerta, 2), F(puerta, ph - 2), 0.5), "#2e1c12", 0.6)
        pieza.pinta(pieza.elipse(F(puerta + 6, ph * 0.45), 1.6, 1.6), "#f6d24a", 1.0, bloom=0)
    luces = []
    plantas = 2 if alto > 66 else 1
    for piso in range(plantas):
        z0 = 16 + piso * 30 if plantas == 2 else alto * 0.36
        n = max(1, int((w - 16) // 34))
        for i in range(n):
            x = (i + 0.5) / n * (w - 14) - (w - 14) / 2
            if puerta is not None and piso == 0 and abs(x - puerta) < 21:
                continue
            if w < 60 and puerta is not None and piso == 0:
                continue
            pieza.pinta(rect(x - 8, x + 8, z0 - 2, z0 + 17), "#8a6242", 0.8, bloom=0)
            pieza.pinta(rect(x - 6, x + 6, z0, z0 + 15), "#f3cf73" if r.random() < 0.55 else "#a9c9d6", 0.9, bloom=0.4)
            pieza.tinta(np.maximum(pieza.linea(F(x, z0), F(x, z0 + 15), 0.6),
                                   pieza.linea(F(x - 6, z0 + 7), F(x + 6, z0 + 7), 0.6)), "#5a3a28", 0.8)
            luces.append(x)
            if r.random() < 0.5:  # una jardinera
                for k in range(5):
                    pieza.pinta(pieza.elipse(F(x - 7 + k * 3.5, z0 - 3 + r.uniform(-1, 2)), 2.6, 2.4),
                                str(r.choice(["#7f9a4e", "#9cc46a", "#d0705e", "#e6b05a"])), 0.95, bloom=0)
    # Tejado de delante, con hiladas y un borde que echa sombra.
    fr = [R(-w / 2 - vuelo, h / 2 + vuelo, alto - 4), R(w / 2 + vuelo, h / 2 + vuelo, alto - 4),
          R(w / 2 + vuelo, 0, alto + cumbrera), R(-w / 2 - vuelo, 0, alto + cumbrera)]
    ycum, yale = R(0, 0, alto + cumbrera)[1], R(0, h / 2 + vuelo, alto - 4)[1]
    baja = np.clip((yy - ycum) / max(yale - ycum, 1), 0, 1)
    m = pieza.poli(fr)
    pieza.pinta(m, mix(c["techo"], "#e8c9a4", 0.24), 0.80, luz=1.05 - 0.20 * baja, var=0.42, bloom=0.6, reserve=0.45)
    hiladas = max(3, int((yale - ycum) / 8))
    for i in range(1, hiladas):
        k = i / hiladas
        a = [fr[3][j] * (1 - k) + fr[0][j] * k for j in (0, 1)]
        b = [fr[2][j] * (1 - k) + fr[1][j] * k for j in (0, 1)]
        pieza.tinta(pieza.linea(a, b, 0.7) * m, "#6a4236", 0.26)
        for _ in range(int(w / 16)):  # tejas sueltas
            u = r.random()
            q = (a[0] * (1 - u) + b[0] * u, a[1] * (1 - u) + b[1] * u + 3)
            pieza.tinta(pieza.elipse(q, 3.2, 2.0) * m, str(r.choice(["#fff0d0", "#5a2f28", "#ffffff"])), 0.16)
    pieza.tinta(pieza.linea(fr[0], fr[1], 1.4), "#4a2a22", 0.55)
    pieza.tinta(pieza.linea(fr[3], fr[2], 1.3), "#fff2d8", 0.6)
    # Chimenea.
    humo = None
    if c["humo"]:
        x = w * 0.26 * (1 if r.random() < 0.5 else -1)
        q = R(x, -h * 0.06, alto + cumbrera - 4)
        pieza.pinta(pieza.poli([(q[0] - 5, q[1] + 4), (q[0] + 5, q[1] + 4), (q[0] + 5, q[1] - 16), (q[0] - 5, q[1] - 16)]),
                    "#a5806c", 0.95, bloom=0)
        pieza.pinta(pieza.poli([(q[0] - 7, q[1] - 14), (q[0] + 7, q[1] - 14), (q[0] + 7, q[1] - 19), (q[0] - 7, q[1] - 19)]),
                    "#7a5a4c", 0.95, bloom=0)
        humo = (q[0] - px, q[1] - 20 - py)
    # Matas al pie, para que la casa no parezca posada encima.
    for s in (-1, 1):
        for k in range(int(r.integers(2, 5))):
            q = F(s * (w / 2 - 3 - k * 5 + r.uniform(-2, 2)), r.uniform(-3, 4))
            if puerta is not None and abs(s * (w / 2 - 3 - k * 5) - puerta) < 15:
                continue
            pieza.pinta(pieza.elipse(q, r.uniform(4, 7), r.uniform(3, 6)),
                        str(r.choice(["#7f9a4e", "#6f8f5a", "#9cb86a"])), 0.95, bloom=0)
    return pieza.imagen(), (px, py), humo


def puesto(c, semilla):
    """Un puesto del mercado: cuatro palos, un mostrador y el toldo a rayas."""
    w, h = c["w"] + 14, c["h"]
    pieza = Hoja(w + 30, h + 74)
    px, py = pieza.w / 2, 58 + h / 2
    abajo = py + h / 2
    for x in (-w / 2 + 2, w / 2 - 2):
        pieza.pinta(pieza.linea((px + x, abajo), (px + x, abajo - 44), 1.8), "#8a6242", 0.95, bloom=0)
    pieza.pinta(pieza.poli([(px - w / 2, abajo - 2), (px + w / 2, abajo - 2), (px + w / 2, abajo - 17), (px - w / 2, abajo - 17)]),
                "#b08a5a", 0.95)
    r = np.random.default_rng(semilla)
    for i in range(9):
        pieza.pinta(pieza.elipse((px - w / 2 + 5 + i * (w - 10) / 8, abajo - 19 + r.uniform(-1, 1)), 3.4, 3.0),
                    str(r.choice(["#d9653f", "#e6b05a", "#7f9a4e", "#c4503a", "#f6d24a"])), 0.95, bloom=0)
    n = 6
    for i in range(n):
        a, b = -w / 2 - 5 + i * (w + 10) / n, -w / 2 - 5 + (i + 1) * (w + 10) / n
        pieza.pinta(pieza.poli([(px + a, abajo - 36), (px + b, abajo - 36), (px + b * 0.92, abajo - 56), (px + a * 0.92, abajo - 56)]),
                    c["techo"] if i % 2 == 0 else "#fbf0d6", 0.95, bloom=0)
        pieza.pinta(pieza.elipse((px + (a + b) / 2, abajo - 36), (b - a) / 2, 4), c["techo"] if i % 2 == 0 else "#fbf0d6", 1.0, bloom=0)
    return pieza.imagen(), (px, py), None


def pilar(radio, alto, colores, semilla, banda=None, cuadrado=False):
    """Un tronco que se pierde hacia arriba: soportes y grandes árboles.
    Se pinta a media resolución y se deshace antes de llegar al borde."""
    r = np.random.default_rng(semilla)
    pieza = Hoja(radio * 2 + 90, alto + radio + 30)
    px, py = pieza.w / 2, alto + 10
    yy, xx = np.mgrid[0:pieza.h, 0:pieza.w].astype(np.float32)
    u = np.clip((xx - px) / radio, -1, 1)
    sube = np.clip((py - yy) / alto, 0, 1)
    # Se ensancha al pie, como una raíz.
    ancho = radio * (1 + (0.0 if cuadrado else 0.32) * np.exp(-sube * 11))
    curva = 0.30 * radio * np.sqrt(np.clip(1 - u ** 2, 0, 1)) * (0.35 if cuadrado else 1)
    m = np.clip(ancho - np.abs(xx - px) + 0.5, 0, 1) * np.clip(py + curva - yy + 0.5, 0, 1)
    volumen = 1.10 - 0.42 * smooth(u, -0.35, 1.0) - 0.16 * smooth(-u, 0.75, 1.0)
    if cuadrado:
        volumen = np.where(u < 0.46, 1.06 - 0.10 * (u + 1), 0.70) + 0.10 * np.exp(-((u - 0.46) / 0.03) ** 2)
    pieza.pinta(m, colores[0], 0.95, luz=volumen, warp=3, rim=4)
    if not cuadrado:
        for _ in range(70):  # corteza
            x = px + radio * r.uniform(-0.95, 0.95)
            y = py - r.uniform(0, alto)
            largo = r.uniform(18, 70)
            pieza.tinta(pieza.linea((x, y), (x + r.uniform(-4, 4), y - largo), r.uniform(0.7, 1.8)) * m,
                        colores[1], r.uniform(0.18, 0.45))
    if banda:
        z0, z1 = 0.16, 0.26
        franja = m * smooth(sube, z0, z0 + 0.012) * (1 - smooth(sube, z1, z1 + 0.012))
        pieza.pinta(franja, banda, 0.95, luz=volumen, warp=1)
    pieza.a *= 1 - smooth(sube, 0.34, 0.97)
    return pieza.imagen(), (px, py), None


def mata(tipo, semilla):
    r = np.random.default_rng(semilla)
    pieza = Hoja(56, 46)
    px, py = 28, 38
    if tipo == "hierba":
        for _ in range(16):
            x = px + r.normal(0, 7)
            pieza.pinta(pieza.linea((x, py), (x + r.normal(0, 6), py - r.uniform(9, 22)), 1.25),
                        str(r.choice(["#7f9a4e", "#9cc46a", "#6f8f5a", "#b4b06a"])), 0.95, bloom=0, soft=0.5)
    elif tipo == "flores":
        for _ in range(9):
            x, y = px + r.normal(0, 8), py - r.uniform(7, 19)
            pieza.pinta(pieza.linea((x * 0.7 + px * 0.3, py), (x, y), 1.0), "#7f9a4e", 0.95, bloom=0, soft=0.5)
            pieza.pinta(pieza.elipse((x, y), 2.7, 2.5), str(r.choice(["#d0705e", "#f6d24a", "#b9a3dc", "#fbf0d6"])), 1.0, bloom=0)
    elif tipo == "arbusto":
        for _ in range(13):
            pieza.pinta(pieza.elipse((px + r.normal(0, 8), py - 6 - abs(r.normal(0, 8))), r.uniform(5, 9), r.uniform(4, 8)),
                        str(r.choice(["#6f8f5a", "#7f9a4e", "#5f8a3e", "#9cc46a"])), 0.95)
    else:  # pelusa de las vetas
        for _ in range(12):
            a = r.uniform(0, math.pi)
            pieza.pinta(pieza.linea((px + r.normal(0, 4), py), (px + 17 * math.cos(a), py - 4 - 14 * math.sin(a)), 0.9),
                        str(r.choice(["#b9a3a8", "#c9b48a", "#9a8fb8"])), 0.9, bloom=0, soft=0.5)
    return pieza.imagen(), (px, py), None


# --- montar ------------------------------------------------------------------

def preparar_casas(g):
    puertas = {p["zona"]: p for p in g["DOORS"]}
    grandes = {(980, 1330): "casa_edda", (430, 1150): "casa_narrador", (290, 1760): "escuela", (820, 1690): "archivo",
               (660, 2060): "instituto_estacionamiento", (1070, 2160): "carpinteria", (260, 2340): "casa_orla",
               (1060, 1590): "casa_emil", (1150, 1880): "taller", (600, 960): "comedor_viejo_camino",
               (1205, 2445): "clinica_sur", (900, 1245): "casa_edda_fondo"}
    casas = []
    for i, c in enumerate(g["CASAS"]):
        # El mapa encima unas casas con otras: de pie, la que queda dentro de
        # otra no se levanta (su hueco ya lo ocupa la vecina).
        if any(abs(c["x"] - o["x"]) < (c["w"] + o["w"]) * 0.30 and abs(c["y"] - o["y"]) < (c["h"] + o["h"]) * 0.42 for o in casas):
            continue
        zona = grandes.get((int(c["x"]), int(c["y"])))
        c["tipo"] = "puesto" if (c["w"], c["h"]) == (40, 26) else "carro" if (c["w"], c["h"]) == (70, 40) else "casa"
        c["alto"] = {"puesto": 34, "carro": 24}.get(c["tipo"], 0) or (
            78 if zona in ("escuela", "archivo") else 64 if zona else 44 + 0.18 * c["w"])
        # La puerta se pinta donde se entra. Quien entra por otro lado no
        # lleva puerta falsa en la fachada.
        if zona:
            p = puertas.get(zona)
            c["puerta"] = (p["umbral"][0] - c["x"]) if p and p["lado"] == "S" else None
        else:
            c["puerta"] = 0.0 if c["w"] < 60 else -c["w"] * 0.22
        c["humo"] = c["tipo"] == "casa" and (zona in ("casa_edda", "casa_orla", "comedor_viejo_camino", "casa_narrador") or i % 4 == 0)
        casas.append(c)
    return casas


def carro(c, semilla):
    """El vehículo parado junto al camino: una caja baja con capota."""
    pieza = Hoja(110, 80)
    px, py = 55, 50
    for x in (-24, 24):
        pieza.pinta(pieza.elipse((px + x, py + 17), 9, 9), "#4a423c", 0.95, bloom=0)
        pieza.pinta(pieza.elipse((px + x, py + 17), 3.5, 3.5), "#c9b48a", 0.95, bloom=0)
    pieza.pinta(pieza.poli([(px - 36, py + 14), (px + 36, py + 14), (px + 34, py - 8), (px - 34, py - 8)]), c["techo"], 0.95)
    pieza.pinta(pieza.poli([(px - 26, py - 8), (px + 14, py - 8), (px + 8, py - 27), (px - 22, py - 27)]), "#dfe8ea", 0.8)
    pieza.pinta(pieza.poli([(px - 25, py - 25), (px + 11, py - 25), (px + 8, py - 31), (px - 22, py - 31)]), c["techo"], 1.0)
    return pieza.imagen(), (px, py), None


def sembrar(g, casas):
    """Dónde crecen las matas: suelo pisable, lejos de caminos y de puertas."""
    r = np.random.default_rng(77)
    libre = np.asarray(g["walk"]) & (g["PRE"]["caminos"] < 0.05) & (g["PRE"]["cultivos"] < 0.05) & (g["cracks"] < 0.05)
    sitios = []
    for _ in range(9000):
        if len(sitios) >= 330:
            break
        x, y = r.uniform(140, 3950), r.uniform(140, 2420)
        piedra = g["stone"][int(y), int(x)] > 0.5
        if (not piedra and r.random() < 0.72) or not libre[int(y), int(x)]:
            continue
        if 380 < x < 820 and 1790 < y < 2010:
            continue
        if any(abs(x - c["x"]) < c["w"] * 0.7 + 12 and -c["h"] * 0.7 - c["alto"] - 14 < y - c["y"] < c["h"] / 2 + 14 for c in casas):
            continue
        if any(math.hypot(x - p["x"], y - p["y"]) < 60 for p in g["DOORS"]):
            continue
        # Crecen en corros, no repartidas como sal.
        for _ in range(int(r.integers(1, 5))):
            a, b = x + r.normal(0, 26), y + r.normal(0, 18)
            if 100 < a < 3990 and 100 < b < 2450 and libre[int(b), int(a)]:
                tipos = ["hierba", "hierba", "flores", "arbusto"] if piedra else ["pelusa", "pelusa", "hierba"]
                sitios.append((a, b, str(r.choice(tipos)), int(r.integers(4))))
    return sitios


def main(trabajo: Path, destino: Path) -> None:
    trabajo.mkdir(parents=True, exist_ok=True)
    g = correr_mapa(trabajo)
    lz, capas = g["LZ"], g["L"]
    casas = preparar_casas(g)
    # El suelo: todo lo fijo menos lo que ahora está de pie.
    for n in g["ORDER"]:
        capas[n][1][:] = g["PRE"][n]
    capas["soportes"][1][:] = 0
    capas["sombras"][1][:] = 0
    lz.order = g["ORDER"][:g["ORDER"].index("tinta") + 1]
    suelo, _ = iluminar(lz.compose(), g, casas)
    alfa = mitad(g["borde"])
    Image.fromarray((np.dstack([np.clip(suelo, 0, 1), alfa]) * 255 + 0.5).astype(np.uint8), "RGBA").save(
        destino / "suelo.png", optimize=True)

    piezas, puestos = [], []  # (imagen, ancla, escala), (pieza, x, y, orden, humo, tapa)

    def poner(hecho, x, y, orden, escala=1.0, tapa=True):
        im, ancla, humo = hecho
        piezas.append((im, ancla, escala))
        puestos.append((len(piezas) - 1, x, y, orden, humo, tapa))

    for i, c in enumerate(casas):
        sur = max(p[1] for p in planta(c))
        poner({"casa": casa, "puesto": puesto, "carro": carro}[c["tipo"]](c, 100 + i), c["x"], c["y"], sur)
    for i, (x, y) in enumerate(SOPORTES):
        poner(pilar(36, 330, ["#a9aeb8", "#5a5f6a"], 40 + i, cuadrado=True), x, y + 62, y + 66, 2.0)
    for i, (x, y) in enumerate(((3080 - 40, 1080 + 328), (3640 + 26, 1150 + 329))):
        poner(pilar(104, 430, ["#b08a62", "#6e4128"], 50 + i, banda="#d0705e" if i == 0 else "#4f93c2"), x, y + 60, y + 150, 2.0)
    base = len(piezas)
    tipos = ["hierba", "flores", "arbusto", "pelusa"]
    for i, t in enumerate(tipos):
        for k in range(4):
            im, ancla, _ = mata(t, 200 + i * 10 + k)
            piezas.append((im, ancla, 1.0))
    for x, y, t, k in sembrar(g, casas):
        puestos.append((base + tipos.index(t) * 4 + k, x, y, y, None, False))

    # Atlas por estantes, de la pieza más alta a la más baja.
    ancho, x, y, fila = 2048, 0, 0, 0
    lugar = {}
    for i in sorted(range(len(piezas)), key=lambda i: -piezas[i][0].height):
        im = piezas[i][0]
        if x + im.width + 2 > ancho:
            x, y, fila = 0, y + fila + 2, 0
        lugar[i] = (x, y)
        x, fila = x + im.width + 2, max(fila, im.height)
    hoja = Image.new("RGBA", (ancho, (y + fila + 3) // 4 * 4))
    for i, (px, py) in lugar.items():
        hoja.paste(piezas[i][0], (px, py))
    hoja.save(destino / "volumenes.png", optimize=True)

    lineas = ["// Lo que está de pie en el mapa. Lo escribe tools/arte/relieve.py: no se edita a mano.",
              "// piezas: recorte en volumenes.png, ancla (el punto que pisa, en px del recorte) y escala.",
              "// puestos: pieza, sitio en px del mapa, `orden` (la y con la que se compara quien pasa), humo y si tapa.",
              "Volumenes(", "    piezas: ["]
    for i, (im, a, e) in enumerate(piezas):
        lineas.append(f"        (rect: ({lugar[i][0]}, {lugar[i][1]}, {im.width}, {im.height}), ancla: ({a[0]:.1f}, {a[1]:.1f}), escala: {e:.1f}),")
    lineas += ["    ],", "    puestos: ["]
    for p, x, y, o, humo, tapa in puestos:
        hu = f"Some(({humo[0]:.0f}.0, {humo[1]:.0f}.0))" if humo else "None"
        lineas.append(f"        (pieza: {p}, sitio: ({x:.1f}, {y:.1f}), orden: {o:.1f}, humo: {hu}, tapa: {str(tapa).lower()}),")
    lineas += ["    ],", ")", ""]
    (destino / "volumenes.ron").write_text("\n".join(lineas), encoding="utf-8")
    print(f"{len(piezas)} piezas, {len(puestos)} puestas, hoja {hoja.size}")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
