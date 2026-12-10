"""Mapa explorable del Valle, circulo 0 (issues #27 y #45), en el estilo de acuarela de la guia.
Vista cenital a escala del Valle: 1 px = 0,2 mm del auditorio. 4096 x 2560 px = 82 x 51 cm de piso.
Al oeste, la piedra porosa del Valle viejo; al este, el salon de vetas paralelas, con dos grietas
habitadas (las juntas de los tablones), los soportes en serie y la base de un gran arbol.
Uso: python3 mapa.py <carpeta_salida>
Salida pensada para Bevy: un PNG por capa (mismo tamano, origen arriba a la izquierda),
zonas.png (color plano por zona), colision.png (blanco = se camina), zonas.ron y rincones.ron.
"""
import sys, os, math, json, time
T0 = time.time()
def tick(msg): pass
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL

W, H = 4096, 2560
MM = 0.2  # mm por pixel
OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
ORDER = ['papel', 'suelo', 'grietas', 'cultivos', 'caminos', 'sombras', 'rincones', 'edificios',
         'soportes', 'gran_arbol', 'tinta', 'luz', 'copas', 'salpicaduras', 'etiquetas']
BLEND = {'papel': 'svg:src-over', 'etiquetas': 'svg:src-over', 'copas': 'svg:src-over'}
LZ = Lienzo(W, H, ORDER, BLEND, seed=11)
L = LZ.L; over = LZ.over
rng = np.random.default_rng(5)
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)

def paint(layer, bb, m, col, ink=0.0, **kw):
    if bb is None or m.max() < 0.01: return
    d = dict(opacity=0.55, warp=3, soft=1.2, edge=0.85, rim=2.5, gran=0.08, var=0.25, reserve=0.0, bloom=0.3)
    d.update(kw)
    rgb, al, mw = LZ.wash(bb, m, hexc(col), **d)
    over(layer, bb[0], bb[1], rgb, al)
    if ink: LZ.contour('tinta', bb, m, alpha=ink, width=1.1, broken=0.1)
    return mw

def polyp(layer, pts, col, pad=12, **kw):
    bb = LZ.bbox(pts, pad)
    if bb is None: return
    return paint(layer, bb, LZ.poly(bb, pts), col, **kw)

def ellp(layer, c, rx, ry, col, rot=0.0, pad=12, **kw):
    bb = LZ.bbox([(c[0] - rx, c[1] - ry), (c[0] + rx, c[1] + ry)], pad + max(rx, ry) * 0.2)
    if bb is None: return
    return paint(layer, bb, LZ.ell(bb, c, rx, ry, rot), col, **kw)

def linep(layer, pts, w, col, pad=10, **kw):
    bb = LZ.bbox(pts, w + pad)
    if bb is None: return
    m = np.zeros((bb[3], bb[2]), np.float32)
    for a, b in zip(pts[:-1], pts[1:]): m = np.maximum(m, LZ.cap(bb, a, b, w))
    return paint(layer, bb, m, col, **kw)

def smooth_path(pts, n=8):
    """curva Catmull-Rom por los puntos de control"""
    P = [pts[0]] + list(pts) + [pts[-1]]; out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = map(np.array, P[i - 1:i + 3])
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(tuple(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3)))
    out.append(tuple(pts[-1])); return out

# ================= geografia =================
def lindero_x(y): return 1350 + 70 * math.sin(y / 330.0) + 30 * math.sin(y / 97.0 + 1.3)
LX = 1350 + 70 * np.sin(yy / 330.0) + 30 * np.sin(yy / 97.0 + 1.3) + (LZ.N_MID - 0.5) * 40
stone = (xx < LX).astype(np.float32)
wood = 1 - stone
J1, J2, JW = 650, 2150, 70      # juntas de los tablones (grietas): centro y media anchura
def jy(y0, x): return y0 + 14 * math.sin(x / 260.0) + 8 * math.sin(x / 71.0)
JY1 = J1 + 14 * np.sin(xx / 260.0) + 8 * np.sin(xx / 71.0)
JY2 = J2 + 14 * np.sin(xx / 260.0 + 2) + 8 * np.sin(xx / 71.0 + 1)
crack1 = wood * smooth(JW - np.abs(yy - JY1) + (LZ.N_MID - 0.5) * 18, -2, 6)
crack2 = wood * smooth(JW - np.abs(yy - JY2) + (LZ.N_MID - 0.5) * 18, -2, 6)
END_X = 2600  # junta de cabeza del tablon norte (vertical)
crack3 = wood * (yy < JY1) * smooth(26 - np.abs(xx - END_X - 6 * np.sin(yy / 50)), -2, 4)
cracks = np.clip(crack1 + crack2 + crack3, 0, 1)

tick('geografia')
# ----- papel y suelo -----
LZ.papel()
grain = 0.5 + 0.5 * np.sin(yy * 0.045 + LZ.N_LOW * 9 + np.sin(xx * 0.004) * 2.0)
rgb, al, _ = LZ.wash((0, 0, W, H), wood, hexc('#d9ab78'), opacity=0.42, warp=8, soft=2, edge=0.5, rim=6, gran=0.06, var=0.35, bloom=0.5)
L['suelo'][0][:] = rgb * (0.9 + 0.14 * grain[..., None]); L['suelo'][1][:] = al
rgb, al, _ = LZ.wash((0, 0, W, H), stone, hexc('#c9bfae'), opacity=0.45, warp=10, soft=3, edge=0.9, rim=8, gran=0.25, var=0.4, bloom=0.7)
over('suelo', 0, 0, rgb, al)
# vetas finas del salon
vet = np.clip((np.abs(np.sin(yy * 0.11 + LZ.N_MID * 6)) > 0.985).astype(np.float32) * wood * (LZ.N_LOW > 0.4), 0, 1)
over('suelo', 0, 0, hexc('#a8774e'), blur(vet, 1) * 0.35)

tick('suelo')
# ----- poros de la piedra; galerias viejas al noroeste -----
pores = []
for i in range(260):
    x, y = rng.uniform(30, 1300), rng.uniform(30, H - 30)
    if x > lindero_x(y) - 40: continue
    gal = 150 < x < 900 and 120 < y < 680
    r = rng.uniform(18, 60) if gal else rng.uniform(5, 22)
    if gal and rng.random() < 0.3: r = rng.uniform(60, 95)
    pores.append((x, y, r, gal))
pore_m = np.zeros((H, W), np.float32)
for x, y, r, gal in pores:
    bb = LZ.bbox([(x - r, y - r), (x + r, y + r)], 14)
    m = LZ.ell(bb, (x, y), r, r * rng.uniform(0.7, 1.0), rng.uniform(0, 3))
    if (380 < x < 820 and 1790 < y < 2010) or (990 < x < 1130 and 1530 < y < 1650) or (x < 170 and y > 1940) or (195 < x < 385 and 1836 < y < 1936): continue   # suelo de instituto, casa de Emil y zanja (sin cambiar el azar del resto)
    pore_m[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]] = np.maximum(pore_m[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]], m)
    paint('grietas', bb, m, '#6e6070' if gal else '#8a7f80', ink=0.35 if r > 15 else 0, opacity=0.6, bloom=0.4, reserve=0.3)
tick('poros')
# ----- grietas (juntas): fondo en sombra, bordes con pigmento -----
rgb, al, _ = LZ.wash((0, 0, W, H), cracks, hexc('#8a6a5a'), opacity=0.55, warp=5, soft=1.6, edge=1.0, rim=6, gran=0.1, var=0.3, bloom=0.5)
over('grietas', 0, 0, rgb, al)
deep = wood * (smooth(20 - np.abs(yy - JY1), 0, 8) + smooth(20 - np.abs(yy - JY2), 0, 8)) + crack3 * smooth(10 - np.abs(xx - END_X), 0, 6)
over('grietas', 0, 0, hexc('#5a4050'), np.clip(blur(deep, 3), 0, 1) * 0.45)
LZ.contour('tinta', (0, 0, W, H), cracks, alpha=0.55, width=1.3, broken=0.12)
# lindero: borde de la piedra
LZ.contour('tinta', (0, 0, W, H), stone, alpha=0.5, width=1.4, broken=0.15)

tick('grietas')
# ----- la franja de luz (capa propia: el juego la desplaza hacia el poniente) -----
lu = (xx - 1000) * 0.53 - (yy - 500) * -0.85  # banda perpendicular a la direccion (0.85, 0.53)
band = smooth(300 - np.abs((xx - 1000) * 0.53 + (yy - 500) * -0.85 + 0) , 0, 120)
L['luz'][0][:] = hexc('#f6d24a')[None, None, :] * (0.95 + 0.1 * LZ.GRAIN[..., None])
L['luz'][1][:] = np.clip(band * 0.22 * (0.85 + 0.3 * LZ.N_LOW), 0, 1)

# ================= objetos del mundo =================
ZONES = []   # (id, nombre, forma, datos, color_id)
def zone(zid, nombre, kind, data, nota=''):
    ZONES.append(dict(id=zid, nombre=nombre, forma=kind, datos=data, nota=nota))
RINCONES = []
def rincon(rid, nombre, pos, zona, que, ruta=None):
    RINCONES.append(dict(id=rid, nombre=nombre, pos=[int(pos[0]), int(pos[1])], zona=zona, que=que, ruta=ruta))
BLOCK = []   # mascaras de colision (forma, datos)

tick('luz')
# ----- soportes en serie (patas de silla): siempre a la misma distancia -----
SOP = [(1760, 330), (4010, 330), (1760, 2440), (4010, 2440)]
for i, (x, y) in enumerate(SOP):
    s = 66
    ellp('sombras', (x + 90, y + 60), 120, 90, '#a99cc8', opacity=0.25, bloom=0.4)
    polyp('soportes', [(x - s, y - s), (x + s, y - s), (x + s, y + s), (x - s, y + s)], '#8a8f9a', ink=0.7, opacity=0.6, reserve=0.7)
    ellp('soportes', (x, y), s * 1.25, s * 1.25, '#5a5f6a', opacity=0.35, bloom=0.2)  # taco de plastico
    polyp('soportes', [(x - s * 0.6, y - s * 0.6), (x + s * 0.6, y - s * 0.6), (x + s * 0.6, y + s * 0.6), (x - s * 0.6, y + s * 0.6)], '#b9bec8', opacity=0.45)
    BLOCK.append(('ell', (x, y, s * 1.3, s * 1.3)))

tick('soportes')
# ----- el gran arbol: tronco con banda de color y raices (se lee como arbol, no como zapato) -----
TREE = [(3080, 1080, 0.12), (3640, 1150, -0.08)]
for k, (cx, cy, rot) in enumerate(TREE):
    ca, sa = math.cos(rot), math.sin(rot)
    def R(dx, dy): return (cx + dx * ca - dy * sa, cy + dx * sa + dy * ca)
    # sombra grande y fria del arbol
    ellp('sombras', R(160, 420), 420, 560, '#a99cc8', rot=rot, opacity=0.28, bloom=0.5)
    # raices: lobulos alrededor del tronco (la suela vista como raigambre)
    outline = []
    for t in np.linspace(0, 2 * math.pi, 120, endpoint=False):
        lob = 1 + 0.38 * max(0.0, math.cos(7 * t + k)) ** 2 + 0.05 * math.sin(13 * t)
        outline.append(R(270 * math.cos(t) * lob, 330 + 280 * math.sin(t) * lob))
    polyp('gran_arbol', outline, '#9a7258', ink=0.7, opacity=0.5, reserve=0.6, bloom=0.5)
    for q in range(7):  # surcos de raiz
        a0 = 2 * math.pi * q / 7 - k
        linep('tinta', [R(215 * math.cos(a0), 330 + 200 * math.sin(a0)), R(290 * math.cos(a0 + 0.06), 330 + 280 * math.sin(a0 + 0.06)), R(350 * math.cos(a0 - 0.04), 330 + 340 * math.sin(a0 - 0.04))], 3, SEPIA, opacity=0.4, edge=0.3, bloom=0)
    # tronco: corte redondo, corteza y banda de color
    tc = R(0, 330)
    ellp('gran_arbol', tc, 210, 190, '#b08a62', opacity=0.6, ink=0.8, reserve=0.5)
    bb = LZ.bbox([(tc[0] - 240, tc[1] - 230), (tc[0] + 240, tc[1] + 230)], 10)
    ring = np.clip(LZ.ell(bb, tc, 225, 205) - LZ.ell(bb, tc, 185, 168), 0, 1)
    paint('gran_arbol', bb, ring, '#d0705e' if k == 0 else '#4f93c2', opacity=0.7, ink=0.6, bloom=0.5)
    for rr_ in (120, 70, 30):
        bb2 = LZ.bbox([(tc[0] - rr_, tc[1] - rr_), (tc[0] + rr_, tc[1] + rr_)], 6)
        LZ.contour('tinta', bb2, LZ.ell(bb2, tc, rr_, rr_ * 0.9), alpha=0.35, width=1.0, broken=0.3)
    BLOCK.append(('poly', outline))
    # copa: capa propia que el juego aclara cuando el jugador entra debajo
    bb = LZ.bbox([(cx - 700, cy - 600), (cx + 700, cy + 1200)], 20)
    cm = LZ.ell(bb, (cx + 60, cy + 300), 400, 520, rot)
    lr = np.random.default_rng(70 + k)
    for _ in range(26):
        cm = np.maximum(cm, LZ.ell(bb, (cx + lr.uniform(-380, 440), cy + 300 + lr.uniform(-500, 440)), lr.uniform(90, 180), lr.uniform(90, 180)))
    rgb, al, _ = LZ.wash(bb, cm, hexc('#7fae5a'), opacity=0.75, warp=10, soft=4, edge=1.0, rim=6, gran=0.05, var=0.35, bloom=0.7, reserve=0.4)
    over('copas', bb[0], bb[1], rgb, al)
    ys_, xs_ = np.nonzero(cm > 0.6)
    for _ in range(300):
        i = lr.integers(0, len(xs_)); px, py = xs_[i] + bb[0], ys_[i] + bb[1]
        r_ = lr.uniform(14, 40)
        b2 = (px + lr.uniform(-1, 1) * r_, py + lr.uniform(-1, 1) * r_)
        sb = LZ.bbox([(px, py), b2], r_ + 8)
        if sb is None: continue
        m = LZ.cap(sb, (px, py), b2, r_)
        rgb, al, _ = LZ.wash(sb, m, hexc(lr.choice(['#5f8a3e', '#9cc46a', '#c6e07a', '#4f7a3a', '#8fbf8a', '#f6d24a'])), opacity=0.6, warp=2, soft=1.2, edge=0.9, rim=2, gran=0.05, bloom=0.2)
        cmc = cm[sb[1] - bb[1]:sb[1] - bb[1] + sb[3], sb[0] - bb[0]:sb[0] - bb[0] + sb[2]]
        if cmc.shape != al.shape: continue
        over('copas', sb[0], sb[1], rgb, al * cmc)
    LZ.halo('copas', bb, cm, seed=90 + k, amt=0.35, spread=40, colors=['#c6e07a', '#9ed9c8', '#f6d24a'], inside=0.15)

tick('arbol')
# ----- piedra del lindero con el mirador encima -----
LS = (1440, 1500)
outline = [(LS[0] + 150 * math.cos(t) * (1 + 0.12 * math.sin(3 * t)), LS[1] + 120 * math.sin(t) * (1 + 0.1 * math.cos(4 * t))) for t in np.linspace(0, 2 * math.pi, 24, endpoint=False)]
ellp('sombras', (LS[0] + 70, LS[1] + 60), 170, 130, '#a99cc8', opacity=0.3)
polyp('rincones', outline, '#b9b3a6', ink=0.7, opacity=0.6, reserve=0.6, bloom=0.5)
# la piedra se puede subir (el mirador esta encima): no bloquea

# ================= edificios del Valle =================
ROOFS = ['#d9653f', '#e08a3a', '#c4503a', '#e6b05a', '#9a6ab0', '#4f93c2', '#7f9a4e']
def house(x, y, w, h, roof, rot=0.0, ink=0.55):
    ca, sa = math.cos(rot), math.sin(rot)
    def R(dx, dy): return (x + dx * ca - dy * sa, y + dx * sa + dy * ca)
    polyp('sombras', [R(-w / 2 + 8, -h / 2 + 8), R(w / 2 + 8, -h / 2 + 8), R(w / 2 + 8, h / 2 + 10), R(-w / 2 + 8, h / 2 + 10)], '#a99cc8', opacity=0.3, pad=6)
    polyp('edificios', [R(-w / 2, -h / 2), R(w / 2, -h / 2), R(w / 2, 0), R(-w / 2, 0)], mix(roof, '#ffffff', 0.25), opacity=0.65, pad=6, bloom=0.2, reserve=0.3)
    polyp('edificios', [R(-w / 2, 0), R(w / 2, 0), R(w / 2, h / 2), R(-w / 2, h / 2)], mix(roof, '#5a2a20', 0.15), opacity=0.7, pad=6, bloom=0.2)
    bb = LZ.bbox([R(-w / 2, -h / 2), R(w / 2, h / 2), R(-w / 2, h / 2), R(w / 2, -h / 2)], 6)
    LZ.contour('tinta', bb, LZ.poly(bb, [R(-w / 2, -h / 2), R(w / 2, -h / 2), R(w / 2, h / 2), R(-w / 2, h / 2)]), alpha=ink, width=1.0, broken=0.1)
    BLOCK.append(('poly', [R(-w / 2, -h / 2), R(w / 2, -h / 2), R(w / 2, h / 2), R(-w / 2, h / 2)]))

def village(cx, cy, n, spread, seed, along=None, sz=(50, 90)):
    r = np.random.default_rng(seed)
    for i in range(n):
        if along is not None:
            x = cx + r.uniform(-spread, spread); y = along(x) + r.choice([-1, 1]) * r.uniform(28, 48)
        else:
            x, y = cx + r.normal(0, spread), cy + r.normal(0, spread * 0.7)
        w = r.uniform(*sz); h = w * r.uniform(0.55, 0.8)
        house(x, y, w, h, r.choice(ROOFS), rot=r.uniform(-0.25, 0.25) if along is None else r.uniform(-0.06, 0.06), ink=0.45)

tick('lindero')
# ---- caminos (antes de las casas, quedan debajo) ----
ROAD = '#e2c28a'
viejo = smooth_path([(230, 2420), (300, 2150), (420, 1850), (560, 1560), (640, 1250), (560, 960), (520, 700), (560, 420)])
linep('caminos', viejo, 16, ROAD, opacity=0.6, ink=0.3, edge=0.6, bloom=0.3)
este = smooth_path([(640, 1250), (850, 1330), (1050, 1360), (1250, 1420), (1380, 1560), (1600, 1600), (1900, 1520), (2250, 1420), (2550, 1380)])
linep('caminos', este, 13, ROAD, opacity=0.55, ink=0.3, edge=0.6)
ramal = smooth_path([(560, 1560), (800, 1720), (1000, 1950), (1150, 2150), (1500, 2110), (1680, 2080)])
linep('caminos', ramal, 11, ROAD, opacity=0.5, ink=0.25)
mercado = smooth_path([(1260, 2140), (1285, 2210), (1270, 2310), (1220, 2390)])
linep('caminos', mercado, 9, ROAD, opacity=0.5, ink=0.2)
plaza = smooth_path([(612, 1150), (660, 1142)]) + smooth_path([(765, 1205), (790, 1260), (840, 1325)])
linep('caminos', smooth_path([(612, 1150), (660, 1142)]), 9, ROAD, opacity=0.5, ink=0.2)
linep('caminos', smooth_path([(765, 1205), (790, 1260), (840, 1325)]), 9, ROAD, opacity=0.5, ink=0.2)
norte = smooth_path([(1300, 760), (1500, jy(J1, 1500) + 2), (1900, jy(J1, 1900)), (2300, jy(J1, 2300)), (2580, jy(J1, 2580)), (2900, jy(J1, 2900)), (3400, jy(J1, 3400)), (3900, jy(J1, 3900))])
linep('caminos', norte, 9, '#d9b77a', opacity=0.55, ink=0.2)
sur = smooth_path([(1500, jy(J2, 1500)), (1800, jy(J2, 1800)), (2200, jy(J2, 2200)), (2700, jy(J2, 2700)), (3300, jy(J2, 3300))])
linep('caminos', sur, 9, '#d9b77a', opacity=0.55, ink=0.2)
# senderos secretos: punteados
def dotted(pts, col, w=6, gap=26, op=0.6):
    P = smooth_path(pts, 12); acc = 0.0
    for a, b in zip(P[:-1], P[1:]):
        d = math.hypot(b[0] - a[0], b[1] - a[1]); acc += d
        if int(acc / gap) % 2 == 0: linep('caminos', [a, b], w, col, opacity=op, edge=0.3, bloom=0, pad=4)
dotted([(700, 520), (820, 760), (900, 1000), (960, 1260)], '#8a6a8a')                     # tunel de las galerias a casa de Edda
dotted([(2650, 1380), (2500, 1650), (2400, 1900), (2380, J2 - 60)], '#c9a46a')           # rastro de migas hasta las terrazas
dotted([(3900, 1900), (3800, 2050), (3650, J2 - 30)], '#9a8fb8')                # paso por la pelusa

tick('caminos')
# ---- zonas con edificio propio ----
house(980, 1330, 150, 100, '#c4503a', rot=0.05, ink=0.75); house(900, 1245, 80, 55, '#e08a3a', ink=0.7)          # casa de Edda + fondo
linep('caminos', [(1060, 1340), (1260, 1400)], 10, '#c9a46a', opacity=0.5)                                       # corredor hacia el lindero
house(430, 1150, 130, 90, '#4f93c2', rot=-0.1, ink=0.75)                                                          # casa del narrador
house(290, 1760, 200, 120, '#e6b05a', ink=0.75); polyp('cultivos', [(200, 1840), (380, 1840), (380, 1930), (200, 1930)], '#c6e07a', opacity=0.35)  # escuela y patio
# el patio de la escuela sirve de sala del consejo (círculo 1: «la sala del consejo era pequeña»): tarima y filas de bancos
polyp('edificios', [(255, 1846), (325, 1846), (325, 1860), (255, 1860)], '#b08a5a', ink=0.6, opacity=0.85, pad=4)
for r_ in range(4):
    for c_ in range(2): polyp('edificios', [(214 + c_ * 88, 1872 + r_ * 14), (280 + c_ * 88, 1872 + r_ * 14), (280 + c_ * 88, 1878 + r_ * 14), (214 + c_ * 88, 1878 + r_ * 14)], '#c9a46a', opacity=0.75, pad=3, bloom=0)
house(820, 1690, 210, 140, '#9a6ab0', rot=0.03, ink=0.8); ellp('grietas', (900, 1800), 34, 30, '#5a4050', opacity=0.7, ink=0.6)  # archivo + bajada al tercer sotano
house(660, 2060, 170, 90, '#7f9a4e', ink=0.7)
for q in range(6): polyp('edificios', [(600 + q * 24, 2140), (618 + q * 24, 2140), (618 + q * 24, 2190), (600 + q * 24, 2190)], '#8fc7e8', opacity=0.5, pad=4)  # estacionamiento
# el instituto (región Mixta instituto_y_archivo, círculo 1): edificio largo visto en planta, sin techo, para que se lean
# las salas del guion: laboratorio de biología, dirección y laboratorio (con la cámara), y el pasillo con la bajada al sótano
IX0, IY0, IX1, IY1 = 400, 1810, 800, 1990
polyp('sombras', [(IX0 + 10, IY0 + 10), (IX1 + 10, IY0 + 10), (IX1 + 10, IY1 + 12), (IX0 + 10, IY1 + 12)], '#a99cc8', opacity=0.32, pad=6)
polyp('edificios', [(IX0, IY0), (IX1, IY0), (IX1, IY1), (IX0, IY1)], '#b9ad98', ink=0.8, opacity=0.85, pad=6, bloom=0.2)   # muros
SALAS_INST = [('laboratorio_biologia', (408, 1822, 512, 1924), '#d3e6c6'), ('direccion', (518, 1822, 584, 1924), '#ecd9b6'),
              ('escuela_tecnica', (590, 1822, 688, 1924), '#f0e4c8'), ('laboratorio', (694, 1822, 792, 1924), '#d8e4ec'),
              ('instituto_pasillo', (408, 1932, 792, 1982), '#f1e8d6')]
VANOS_INST = (460, 551, 639, 743)
for _, (a0, b0, a1, b1), c in SALAS_INST:
    polyp('edificios', [(a0, b0), (a1, b0), (a1, b1), (a0, b1)], c, opacity=0.9, pad=4, bloom=0.15, reserve=0.15, gran=0.04)
for gx in VANOS_INST:   # vanos de las salas al pasillo
    polyp('edificios', [(gx - 18, 1923), (gx + 18, 1923), (gx + 18, 1933), (gx - 18, 1933)], '#f1e8d6', opacity=0.95, pad=3, bloom=0)
for q in range(3):   # biología: mesas con frascos
    house(428 + q * 32, 1850, 20, 40, '#9ac2a8', ink=0.4)
    for k_ in range(3): ellp('edificios', (422 + q * 32 + k_ * 6, 1886), 3, 3, '#7f9a4e', opacity=0.8, pad=2, bloom=0)
house(551, 1858, 44, 24, '#a07a4e', ink=0.5)                                                                     # dirección: el escritorio
polyp('edificios', [(524, 1900), (578, 1900), (578, 1914), (524, 1914)], '#c9b48a', opacity=0.7, pad=3)        # estante
for r_ in range(3):   # aula del tercer piso (escuela_tecnica): pupitres en filas y la pizarra; ventanas al norte
    for c_ in range(3): house(612 + c_ * 26, 1866 + r_ * 18, 16, 9, '#c9a46a', ink=0.3)
polyp('edificios', [(606, 1832), (672, 1832), (672, 1838), (606, 1838)], '#4a5a52', opacity=0.8, pad=3, bloom=0)
for k_ in range(4): polyp('edificios', [(596 + k_ * 24, 1806), (612 + k_ * 24, 1806), (612 + k_ * 24, 1814), (596 + k_ * 24, 1814)], '#bfe0f0', ink=0.5, opacity=0.95, pad=3, bloom=0)
ellp('edificios', (750, 1864), 28, 24, '#c9d4cd', ink=0.75, opacity=0.9, reserve=0.3)                          # laboratorio: la cámara
ellp('edificios', (750, 1864), 9, 11, '#d9a84e', opacity=0.9, pad=3, bloom=0)
for k_ in range(3): house(708, 1840 + k_ * 24, 14, 12, '#e6b05a', ink=0.35)                                     # los relojes y la levadura
linep('edificios', [(722, 1864), (716, 1864)], 2, '#4a4a52', opacity=0.6, pad=3, bloom=0)
ellp('grietas', (760, 1958), 18, 15, '#5a4050', opacity=0.75, ink=0.6)                                         # bajada al sótano
for k_ in range(3): linep('edificios', [(748, 1950 + k_ * 6), (772, 1950 + k_ * 6)], 2, '#b9ad98', opacity=0.7, pad=2, bloom=0)
BLOCK.append(('poly', [(IX0, IY0), (IX1, IY0), (IX1, IY1), (IX0, IY1)]))
house(1070, 2160, 180, 110, '#e08a3a', rot=-0.05, ink=0.75)
for q in range(5): linep('edificios', [(1000 + q * 12, 2240), (1150 + q * 12, 2235)], 5, '#b08a4e', opacity=0.6, pad=4)  # madera apilada
house(260, 2340, 140, 95, '#d9653f', rot=0.08, ink=0.75)                                                          # casa de Orla
ellp('caminos', (266, 2272), 22, 10, '#d8ccb4', opacity=0.6, ink=0.3, pad=4)                                         # el escalón de la entrada
# casa de Emil (cap. X): casa pequeña de una sola ventana, con las macetas en el lado sin luz
house(1060, 1590, 96, 66, '#c79a62', rot=0.06, ink=0.75)
polyp('edificios', [(1036, 1554), (1060, 1555), (1060, 1561), (1036, 1560)], '#bfe0f0', ink=0.5, opacity=0.95, pad=3, bloom=0)   # la ventana
for k_ in range(3): ellp('edificios', (1022 + k_ * 16, 1540), 6, 6, '#7f9a4e', ink=0.4, opacity=0.85, pad=3, bloom=0)
# la zanja del poniente y el puente de tablones de Aron (puerta puente_de_la_carpinteria): salida a la hoja del borde poniente
zanja_p = [(70 + 18 * math.sin(y / 150.0), y) for y in range(1960, H + 1, 40)]
linep('grietas', zanja_p, 40, '#6e5a5a', opacity=0.6, ink=0.4)
BLOCK.append(('poly', [(20, 1960), (125, 1960), (125, H), (20, H)]))
PUY = 2100
for q in range(6):
    y_ = PUY - 45 + q * 18
    polyp('edificios', [(10, y_), (150, y_ + 3), (150, y_ + 15), (10, y_ + 12)], '#c49a62', ink=0.6, opacity=0.85, pad=4)
linep('caminos', smooth_path([(150, PUY + 8), (220, PUY + 20), (300, 2150)]), 11, ROAD, opacity=0.5, ink=0.25)
# camino del lindero, el tramo de la escena del vehículo de Clara (círculo 1): un carro detenido a un lado
VX, VY = 1760, 1610
house(VX, VY, 70, 40, '#7fa8c2', rot=-0.2, ink=0.7)
for (dx_, dy_) in ((-24, -22), (24, -30), (-18, 26), (30, 18)): ellp('edificios', (VX + dx_, VY + dy_), 8, 6, '#3e3a36', opacity=0.8, pad=3, bloom=0)
house(1150, 1880, 140, 90, '#7f9a4e', rot=-0.12, ink=0.75); ellp('edificios', (1225, 1930), 16, 16, '#9aa3ae', opacity=0.6)  # taller (Bruno)
house(600, 960, 120, 80, '#e6b05a', ink=0.7); ellp('edificios', (680, 1000), 20, 20, '#d9653f', opacity=0.6)     # comedor del viejo camino
house(1700, jy(J2, 1700) - 30, 160, 80, '#8fc7e8', ink=0.8)                                                       # estacion de bombeo (en la grieta)
# plaza mayor: losas claras en óvalo, el pozo en medio y bancos alrededor (pisable)
ellp('caminos', (740, 1140), 92, 64, '#eadcc0', opacity=0.75, ink=0.45, edge=0.6, bloom=0.2)
for q in range(10):
    a_ = q / 10 * 2 * math.pi
    ellp('caminos', (740 + 62 * math.cos(a_), 1140 + 42 * math.sin(a_)), 14, 10, '#dccba8', opacity=0.5, pad=4, bloom=0)
ellp('rincones', (740, 1140), 20, 16, '#7fa8c2', opacity=0.75, ink=0.7); ellp('rincones', (740, 1140), 9, 7, '#3e5a70', opacity=0.7)   # el pozo
for (bx_, by_, br_) in ((680, 1085, 0.3), (805, 1090, -0.3), (675, 1195, -0.3), (808, 1192, 0.3)):
    house(bx_, by_, 34, 10, '#b08a5a', rot=br_, ink=0.4)                                                          # bancos
# mercado del sur: puestos con toldo a rayas, al aire libre
for q, (mx_, my_) in enumerate(((1235, 2255), (1295, 2245), (1350, 2275), (1225, 2320), (1290, 2335))):
    tol_ = ['#d9653f', '#e6b05a', '#7f9a4e', '#4f93c2', '#c4503a'][q]
    house(mx_, my_, 40, 26, tol_, rot=0.05 * (q - 2), ink=0.5)
    for k_ in range(3): linep('edificios', [(mx_ - 16 + k_ * 14, my_ - 12), (mx_ - 16 + k_ * 14, my_)], 4, '#fbf0d6', opacity=0.7, pad=3, bloom=0)
ellp('cultivos', (1265, 2295), 30, 14, '#e6b05a', opacity=0.35)                                                    # cestos en el suelo
# clínica del sur: casa de techo verde pálido con huerto de hierbas
house(1205, 2445, 130, 80, '#9ac2a8', rot=0.04, ink=0.75)
polyp('cultivos', [(1120, 2500), (1290, 2500), (1290, 2530), (1120, 2530)], '#c6e07a', opacity=0.4)
ellp('rincones', (1790, jy(J2, 1790) + 20), 26, 26, '#4f93c2', opacity=0.6, ink=0.6)
# terrazas que bajan a la grieta de la bomba
for q in range(5):
    y = JY2_ = jy(J2, 2500) - 120 + q * 22
    polyp('grietas', [(2380 + q * 10, y), (2640 - q * 10, y), (2640 - q * 10, y + 18), (2380 + q * 10, y + 18)], '#c9a46a', opacity=0.45 + 0.05 * q, ink=0.4, pad=4)
house(2560, jy(J2, 2560) + 5, 120, 60, '#4f93c2', ink=0.7)                                                       # la bomba vieja
# barrio de la luz, en la piedra bajo la franja
village(1000, 520, 14, 120, 3)
# aldeas de las grietas
village(2300, 0, 16, 600, 4, along=lambda x: jy(J1, x), sz=(40, 70))
village(3300, 0, 12, 450, 5, along=lambda x: jy(J1, x), sz=(40, 70))
village(2100, 0, 8, 300, 6, along=lambda x: jy(J2, x), sz=(40, 65))
village(3100, 0, 10, 350, 7, along=lambda x: jy(J2, x), sz=(40, 65))
# dispersos en el Valle viejo
village(380, 1450, 9, 110, 8); village(780, 2350, 8, 120, 9); village(1150, 900, 6, 90, 10)
# mural en la pared de la grieta norte ("esta en la pared")
linep('rincones', [(1960, jy(J1, 1960) - 52), (2060, jy(J1, 2060) - 52)], 6, '#d0705e', opacity=0.7, pad=4)
for q in range(5): ellp('rincones', (1970 + q * 22, jy(J1, 1970 + q * 22) - 52), 6, 6, '#e6b05a', opacity=0.8, pad=3)

tick('edificios')
# ---- cultivos: el terreno de la familia, al pie del gran arbol, y siembras bajo la luz ----
def field(x0, y0, w, h, rows, col='#c6e07a', rcol='#6f9a3e', rot=0.0):
    ca, sa = math.cos(rot), math.sin(rot)
    def R(dx, dy): return (x0 + dx * ca - dy * sa, y0 + dx * sa + dy * ca)
    polyp('cultivos', [R(0, 0), R(w, 0), R(w, h), R(0, h)], col, opacity=0.35, ink=0.3, pad=6)
    for q in range(rows):
        yq = h * (q + 0.5) / rows
        linep('cultivos', [R(6, yq), R(w - 6, yq)], 3.5, rcol, opacity=0.6, pad=4, bloom=0)
field(2280, 1150, 380, 200, 10, rot=0.04); field(2300, 1420, 300, 190, 9, col='#e6d27a', rot=-0.03)
for i in range(14):
    x, y = rng.uniform(700, 2000), rng.uniform(150, 1300)
    if band[int(y), int(x)] > 0.5 and cracks[int(y), int(x)] < 0.1 and abs(x - lindero_x(y)) > 80:
        field(x, y, rng.uniform(90, 170), rng.uniform(60, 100), 5, rot=rng.uniform(-0.2, 0.2))

tick('cultivos')
# ================= rincones (lo que se descubre explorando) =================
# nudo de la madera: un estanque oscuro con anillos
NU = (3330, 380)
for q, rr_ in enumerate((150, 115, 80, 45)):
    ellp('rincones', NU, rr_ * 1.3, rr_, '#a8774e' if q % 2 == 0 else '#8a5a3e', opacity=0.35, ink=0.35, rot=0.1)
ellp('rincones', NU, 36, 26, '#5a4050', opacity=0.6, rot=0.1)
rincon('nudo', 'El remolino', NU, 'salon', 'Un remolino de vetas que baja hacia un ojo oscuro. Desde el borde se oye el agua de las grietas.')
# cabeza de clavo: cupula de metal
CL = (2120, 980)
ellp('rincones', CL, 62, 62, '#9aa3ae', opacity=0.55, ink=0.7, reserve=0.8); ellp('rincones', (CL[0] - 18, CL[1] - 20), 18, 12, '#ffffff', opacity=0.6)
BLOCK.append(('ell', (CL[0], CL[1], 62, 62)))
rincon('clavo', 'La cúpula fría', CL, 'salon', 'Una cúpula de metal frío en mitad del salón. Cuando la franja de luz le pasa por encima, quema; después guarda el calor durante semanas.')
# boton perdido: refugio con cuatro ventanas
BT = (3520, 2380)
ellp('rincones', BT, 110, 104, '#d07890', opacity=0.55, ink=0.75, reserve=0.6)
for dx, dy in ((-28, -28), (28, -28), (-28, 28), (28, 28)): ellp('rincones', (BT[0] + dx, BT[1] + dy), 13, 13, '#5a3040', opacity=0.6)
rincon('boton', 'La cúpula rosa', BT, 'salon', 'Una cúpula rosa con cuatro agujeros. Alguien vive dentro y no quiere visitas.')
# hilo: puente sobre la grieta norte
HI = [(2200, jy(J1, 2200) - 110), (2215, jy(J1, 2215)), (2235, jy(J1, 2235) + 110)]
linep('rincones', smooth_path(HI, 10), 5, '#4f93c2', opacity=0.7, ink=0.4)
rincon('hilo', 'El puente azul', HI[1], 'grietas_norte', 'Una fibra azul cruza la grieta. Los niños la usan de puente; los viejos, no.', ruta='cruce_grieta_norte')
# pelusa: matorral
PE = (3920, 1880)
for q in range(40):
    a = rng.uniform(0, 2 * math.pi); r_ = rng.uniform(0, 110)
    linep('rincones', [(PE[0] + r_ * math.cos(a), PE[1] + r_ * math.sin(a)), (PE[0] + (r_ + 60) * math.cos(a + 0.4), PE[1] + (r_ + 60) * math.sin(a + 0.4))], 2.5, '#9a8fb8', opacity=0.45, bloom=0, pad=4)
rincon('pelusa', 'El matorral gris', PE, 'salon', 'Un matorral gris y suave por donde se baja a la grieta sur sin que nadie te vea.', ruta='paso_pelusa')
# migas
for q in range(9):
    x, y = 2600 - q * 30 + rng.uniform(-15, 15), 1600 + q * 55
    ellp('rincones', (x, y), rng.uniform(10, 20), rng.uniform(8, 16), '#e6b05a', opacity=0.6, ink=0.4, pad=4)
rincon('migas', 'Las piedras doradas', (2500, 1800), 'salon', 'Un rastro de piedras doradas y blandas que nadie recuerda haber traído. Huelen a algo que da hambre. Lleva a las terrazas.', ruta='rastro_migas')
# cabello: tronco caido junto a las galerias
linep('rincones', smooth_path([(980, 160), (1100, 260), (1180, 420), (1230, 620)], 10), 4, '#4a3020', opacity=0.6, ink=0.3)
rincon('cabello', 'El tronco negro', (1150, 330), 'barrio_luz', 'Un tronco larguísimo, negro y flexible, caído entre las casas. Nadie recuerda de qué árbol cayó.')
rincon('mural', 'La pared pintada', (2010, jy(J1, 2010) - 52), 'grietas_norte', 'En la pared de la grieta hay una hilera de puntos y una línea roja a la altura del pecho. Los niños dicen que por debajo de la línea no se guarda nada.')
rincon('tunel_galerias', 'El túnel viejo', (820, 760), 'galerias_viejas', 'Un poro que sigue y sigue por debajo de la piedra hasta el fondo de la casa de Edda.', ruta='tunel_galerias')
rincon('mano_ocre', 'La mano ocre', (420, 380), 'galerias_viejas', '')  # el texto lo da el guion (circulo_0.ron, descubrimiento mano_ocre)
ellp('rincones', (420, 380), 16, 20, '#c98a3a', opacity=0.75, ink=0.5, pad=4)

tick('rincones')
# ================= zonas (ids del guion: assets/guion/circulo_0.ron) =================
zone('galerias_viejas', 'Galerías viejas', 'rect', [130, 100, 920, 700])
zone('barrio_luz', 'Barrio de la luz', 'ellipse', [1010, 520, 260, 190])
zone('casa_narrador', 'Casa del narrador', 'ellipse', [430, 1150, 110, 85])
zone('comedor_viejo_camino', 'Comedor del viejo camino', 'ellipse', [620, 975, 90, 65])
zone('casa_edda', 'Casa de Edda', 'ellipse', [990, 1340, 100, 70])
zone('casa_edda_fondo', 'Casa de Edda · fondo', 'ellipse', [900, 1245, 55, 40])
zone('casa_edda_corredor', 'Casa de Edda · corredor', 'rect', [1060, 1330, 1270, 1420])
zone('lindero', 'Lindero', 'ellipse', [1430, 1500, 230, 260])
zone('mirador', 'Mirador (piedra del lindero)', 'ellipse', [1440, 1490, 90, 70], nota='se sube por el lado sur de la piedra')
zone('escuela', 'Escuela', 'rect', [180, 1690, 400, 1940])
zone('archivo', 'Archivo', 'ellipse', [820, 1690, 120, 85])
zone('archivo_tercer_sotano', 'Archivo · tercer sótano', 'ellipse', [900, 1800, 40, 36])
zone('instituto_estacionamiento', 'Instituto · estacionamiento', 'rect', [570, 2010, 760, 2200])
zone('carpinteria', 'Carpintería', 'ellipse', [1070, 2160, 110, 75])
zone('carpinteria_sala', 'Carpintería · sala', 'ellipse', [1100, 2150, 45, 35])
zone('casa_orla', 'Casa de Orla', 'ellipse', [260, 2340, 100, 75])
zone('taller', 'Taller', 'ellipse', [1150, 1880, 95, 70], nota='lo usan los eventos de Bruno')
zone('estacion_bombeo', 'Estación de bombeo', 'ellipse', [1730, J2, 130, 80])
zone('grieta_bomba', 'Grieta de la bomba (terrazas)', 'rect', [2360, J2 - 140, 2680, J2 + 60])
zone('grietas_norte', 'Grietas del norte', 'rect', [1400, J1 - 80, 4096, J1 + 80])
zone('terreno', 'Terreno', 'rect', [2250, 1120, 2700, 1640])
zone('terreno_base_arbol', 'Terreno · base del gran árbol', 'ellipse', [2800, 1500, 110, 140])
zone('plaza_mayor', 'Plaza mayor', 'ellipse', [740, 1140, 95, 68], nota='donde se cruzan el viejo camino y el del lindero')
zone('mercado_sur', 'Mercado del sur', 'ellipse', [1285, 2290, 85, 58], nota='puestos al aire libre, a un lado del ramal sur')
zone('clinica_sur', 'Clínica del sur', 'ellipse', [1205, 2445, 80, 55])
zone('casa_emil', 'Casa de Emil', 'ellipse', [1060, 1590, 70, 52], nota='una sola ventana; macetas lejos de la luz')
zone('casa_orla_entrada', 'Casa de Orla · escalón', 'ellipse', [266, 2272, 34, 22], nota='el escalón de la puerta, donde el narrador espera de noche')
zone('camino_del_lindero', 'Tramo del carro', 'rect', [1670, 1520, 1900, 1650], nota='mismo id que la ruta: el tramo donde se detiene el vehículo de Clara')
zone('instituto_pasillo', 'Instituto', 'rect', [408, 1932, 792, 1982], nota='vestíbulo y pasillo del instituto; no lo usa el guion')
zone('laboratorio_biologia', 'Instituto · laboratorio de biología', 'rect', [408, 1822, 512, 1924])
zone('direccion', 'Instituto · dirección', 'rect', [518, 1822, 584, 1924])
zone('escuela_tecnica', 'Instituto · aula del tercer piso', 'rect', [590, 1822, 688, 1924], nota='donde el narrador da clase; ventanas al norte (se ve el borde norte). En el libro está en el tercer piso')
zone('laboratorio', 'Instituto · laboratorio', 'rect', [694, 1822, 792, 1924], nota='la cámara del laboratorio (cámara de círculo 1)')
zone('sotano', 'Instituto · bajada al sótano', 'ellipse', [760, 1958, 24, 20], nota='Boca sotano_de_la_camara: abajo, la sala de la cámara grande; de ahí sale el montacargas a la meseta')
zone('salon', 'Salón', 'fondo', [], nota='todo el piso de vetas que no es otra zona')
zone('piedra_poniente', 'Piedra del Valle viejo', 'fondo', [], nota='la piedra porosa al poniente del lindero que no es otra zona')

RUTAS = [
    dict(id='viejo_camino', nombre='El viejo camino', puntos=viejo[::4], nota='une la casa de Orla con las galerías'),
    dict(id='camino_del_lindero', nombre='Camino del lindero', puntos=este[::4], nota='de la casa del narrador al terreno, pasando por el lindero'),
    dict(id='ramal_sur', nombre='Ramal sur', puntos=ramal[::4], nota='del archivo a la carpintería y la estación de bombeo'),
    dict(id='camino_del_mercado', nombre='Camino del mercado', puntos=mercado[::4], nota='del ramal sur al mercado y la clínica del sur'),
    dict(id='camino_grieta_norte', nombre='Por la grieta del norte', puntos=norte[::4], nota='va por el fondo de la grieta'),
    dict(id='camino_grieta_sur', nombre='Por la grieta sur', puntos=sur[::4], nota='va por el fondo de la grieta'),
    dict(id='tunel_galerias', nombre='Túnel de las galerías (secreto)', puntos=[[700, 520], [820, 760], [900, 1000], [960, 1260]], nota='bajo la piedra: no hay colisión de superficie'),
    dict(id='rastro_migas', nombre='Rastro de piedras doradas (secreto)', puntos=[[2650, 1380], [2500, 1650], [2400, 1900], [2380, J2 - 60]], nota='lleva a las terrazas'),
    dict(id='paso_pelusa', nombre='Paso del matorral gris (secreto)', puntos=[[3900, 1900], [3800, 2050], [3650, J2 - 30]], nota='bajada oculta a la grieta sur'),
    dict(id='cruce_grieta_norte', nombre='Puente azul', puntos=[list(map(int, p)) for p in HI], nota='único cruce de la grieta norte al este de la junta de cabeza'),
]

# ================= salpicaduras y goteos, con medida =================
for k in range(16):
    ex_ = rng.choice([rng.uniform(40, 260), rng.uniform(W - 260, W - 40)]); ey_ = rng.uniform(80, H - 80)
    LZ.splat('salpicaduras', ex_, ey_, 110, 14, seed=500 + k, size=(1.5, 5), alpha=0.55)
LZ.drips('salpicaduras', [(rng.uniform(100, W - 100), H - rng.uniform(70, 140)) for _ in range(9)], seed=77, length=(30, 90), alpha=0.4)

tick('salpicaduras')
# ================= etiquetas (capa aparte, se puede ocultar) =================
lab = Image.new('RGBA', (W, H), (0, 0, 0, 0)); dr = ImageDraw.Draw(lab)
fZ = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 34)
fR = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 26)
fT = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 64)
def center(z):
    d = z['datos']
    if z['forma'] == 'rect': return ((d[0] + d[2]) / 2, (d[1] + d[3]) / 2)
    if z['forma'] == 'ellipse': return (d[0], d[1])
    return (1950, 1250)
for z in ZONES:
    if z['id'] in ('casa_edda_fondo', 'carpinteria_sala', 'archivo_tercer_sotano', 'mirador', 'laboratorio_biologia', 'direccion', 'laboratorio', 'sotano', 'escuela_tecnica', 'casa_orla_entrada'): continue
    cx_, cy_ = center(z); t = z['nombre']; w_ = dr.textlength(t, font=fZ)
    dr.text((cx_ - w_ / 2 + 2, cy_ - 80 + 2), t, font=fZ, fill=(255, 255, 255, 200))
    dr.text((cx_ - w_ / 2, cy_ - 80), t, font=fZ, fill=(84, 52, 34, 235))
for r_ in RINCONES:
    x, y = r_['pos']; t = '· ' + r_['nombre']
    dr.text((x + 26, y - 14), t, font=fR, fill=(110, 60, 90, 220))
dr.text((70, H - 130), 'El Valle · círculo 0 · mapa explorable', font=fT, fill=(84, 52, 34, 235))
dr.text((72, H - 60), '1 px = 0,2 mm del salón · las rutas punteadas son secretas · la franja dorada es la luz (se corre al poniente)', font=fR, fill=(84, 52, 34, 210))
la = np.asarray(lab, np.float32) / 255
L['etiquetas'][0][:] = la[..., :3]; L['etiquetas'][1][:] = la[..., 3]

# colision.png: blanco = se camina; negro = bloqueado (soportes, arbol, piedra, casas, poros hondos, bordes de grieta)
col_m = np.ones((H, W), np.float32)
cim = Image.new('L', (W, H), 255); cd = ImageDraw.Draw(cim)
for kind, d in BLOCK:
    if kind == 'ell': cd.ellipse([d[0] - d[2], d[1] - d[3], d[0] + d[2], d[1] + d[3]], fill=0)
    else: cd.polygon([tuple(p) for p in d], fill=0)
cm_ = np.asarray(cim, np.float32) / 255
edge_band = np.clip(blur(cracks, 2) * (1 - blur(cracks, 2)) * 4, 0, 1) > 0.5
pore_block = (pore_m > 0.5) & ~((xx > 130) & (xx < 920) & (yy > 100) & (yy < 700))
walk = (cm_ > 0.5) & ~edge_band & ~pore_block
# cruces: hilo, terrazas, rampas en los extremos de las grietas
for (x0_, y0_, x1_, y1_) in [(2180, int(J1 - 120), 2260, int(J1 + 120)), (2370, int(J2 - 150), 2650, int(J2)), (1380, int(J1 - 120), 1520, int(J1 + 120)),
                             (1420, int(J2 - 120), 1560, int(J2 + 120)), (3600, int(J2 - 120), 3700, int(J2 + 20)), (2560, 0, 2640, int(J1 + 120))]:
    walk[y0_:y1_, x0_:x1_] |= (cm_[y0_:y1_, x0_:x1_] > 0.5)

# interiores del instituto: salas y pasillo pisables, unidos por los vanos; los muros entre salas siguen bloqueando
for _, (a0, b0, a1, b1), _c in SALAS_INST:
    walk[b0 + 3:b1 - 2, a0 + 3:a1 - 2] = True
for gx in VANOS_INST:
    walk[1918:1938, gx - 16:gx + 16] = True

# ================= puertas: cada edificio con zona tiene una entrada que se ve =================
# (zona, casa: centro, ancho, alto, giro; lado de la puerta; sala interior que se abre o None)
DOOR_SPECS = [
    ('casa_narrador', (430, 1150, 130, 90, -0.1), 'E', None),
    ('comedor_viejo_camino', (600, 960, 120, 80, 0.0), 'S', None),
    ('casa_edda', (980, 1330, 150, 100, 0.05), 'E', None),
    ('casa_edda_fondo', (900, 1245, 80, 55, 0.0), 'N', 'casa_edda_fondo'),
    ('escuela', (290, 1760, 200, 120, 0.0), 'S', None),
    ('archivo', (820, 1690, 210, 140, 0.03), 'S', None),
    ('instituto_estacionamiento', (660, 2060, 170, 90, 0.0), 'S', None),
    ('carpinteria', (1070, 2160, 180, 110, -0.05), 'N', 'carpinteria_sala'),
    ('casa_orla', (260, 2340, 140, 95, 0.08), 'N', None),
    ('taller', (1150, 1880, 140, 90, -0.12), 'O', None),
    ('estacion_bombeo', (1700, jy(J2, 1700) - 30, 160, 80, 0.0), 'N', None),
    ('clinica_sur', (1205, 2445, 130, 80, 0.04), 'N', None),
    ('instituto_pasillo', (600, 1900, 400, 180, 0.0), 'S', None),   # entrada_del_instituto
    ('casa_emil', (1060, 1590, 96, 66, 0.06), 'S', None),
]
SIDE = {'N': (0, -1), 'S': (0, 1), 'E': (1, 0), 'O': (-1, 0)}
ROUTE_PTS = np.array([p for r_ in (viejo, este, ramal, norte, sur, mercado) for p in r_], np.float32)
def in_zone(z, x, y):
    d = z['datos']
    if z['forma'] == 'rect': return d[0] <= x <= d[2] and d[1] <= y <= d[3]
    if z['forma'] == 'ellipse': return ((x - d[0]) / d[2]) ** 2 + ((y - d[1]) / d[3]) ** 2 <= 1
    return False
DOORS = []
for zid, (hx, hy, hw, hh, rot), side, sala in DOOR_SPECS:
    ca, sa = math.cos(rot), math.sin(rot)
    def R(dx, dy): return (hx + dx * ca - dy * sa, hy + dx * sa + dy * ca)
    ux, uy = SIDE[side]; half = hh / 2 if uy else hw / 2
    nx, ny = ux * ca - uy * sa, ux * sa + uy * ca            # normal hacia afuera, ya girada
    tx, ty = -ny, nx                                          # a lo largo del muro
    off = {'carpinteria': 28, 'instituto_pasillo': 120}.get(zid, 0)                    # la puerta de la carpinteria queda frente a la sala
    wx, wy = R(ux * half, uy * half); wx, wy = wx + tx * off, wy + ty * off   # punto del muro donde va la puerta
    def Q(a, b): return (wx + tx * a + nx * b, wy + ty * a + ny * b)   # a: a lo largo, b: hacia afuera
    # sombra y escalon de piedra clara afuera
    polyp('sombras', [Q(-24, 4), Q(26, 4), Q(26, 24), Q(-24, 24)], '#a99cc8', opacity=0.3, pad=6)
    polyp('edificios', [Q(-22, 2), Q(22, 2), Q(22, 20), Q(-22, 20)], '#e4dccb', ink=0.75, opacity=0.8, pad=6, bloom=0, reserve=0.4)
    # umbral claro en el muro y hoja de puerta oscura
    polyp('edificios', [Q(-18, -16), Q(18, -16), Q(18, 2), Q(-18, 2)], '#fbf0d6', ink=0.6, opacity=0.9, pad=6, bloom=0)
    polyp('edificios', [Q(-12, -14), Q(12, -14), Q(12, -1), Q(-12, -1)], '#6e4128', ink=0.8, opacity=0.85, pad=6, bloom=0)
    ellp('edificios', Q(7, -7), 2.2, 2.2, '#f6d24a', opacity=0.9, pad=3, bloom=0)   # pomo
    out = Q(0, 24)                                            # punto de llegada: sobre el escalon, ya afuera y pisable
    # caminito que llega desde la ruta mas cercana
    d2 = ((ROUTE_PTS - np.array(out)) ** 2).sum(1); k = int(d2.argmin()); rp = tuple(ROUTE_PTS[k])
    if math.sqrt(d2[k]) < 420:
        mid = Q(0, 34 + 0.45 * math.sqrt(d2[k]))
        linep('caminos', smooth_path([Q(0, 20), mid, rp], 10), 7, '#e2c28a', opacity=0.6, ink=0.2, edge=0.5, bloom=0.2)
    # colision: escalon y llegada pisables, muesca en el muro para tocar la puerta
    sim = Image.new('L', (W, H), 0)
    ImageDraw.Draw(sim).polygon([Q(-22, -10), Q(22, -10), Q(22, 44), Q(-22, 44)], fill=255)
    walk |= np.asarray(sim) > 0
    if sala:   # interior pisable con pasillo desde la puerta
        z = [q for q in ZONES if q['id'] == sala][0]; cx, cy, rx, ry = z['datos']
        inner = ((xx - cx) / rx) ** 2 + ((yy - cy) / ry) ** 2 <= 1
        ax, ay = Q(0, 10); L_ = math.hypot(cx - ax, cy - ay); dxu, dyu = (cx - ax) / L_, (cy - ay) / L_
        along = (xx - ax) * dxu + (yy - ay) * dyu; perp = np.abs((xx - ax) * -dyu + (yy - ay) * dxu)
        walk |= inner | ((perp <= 18) & (along >= -4) & (along <= L_))
    zz = [q for q in ZONES if q['id'] == zid][0]
    if not in_zone(zz, *out) and zz['forma'] == 'ellipse':   # la zona crece lo justo para incluir su escalon
        d = zz['datos']; k_ = math.sqrt(((out[0] - d[0]) / d[2]) ** 2 + ((out[1] - d[1]) / d[3]) ** 2) * 1.06
        zz['datos'] = [d[0], d[1], math.ceil(d[2] * k_), math.ceil(d[3] * k_)]
        print('zona', zid, 'crece a', zz['datos'][2:], flush=True)
    ang = math.atan2(ny, nx)
    DOORS.append(dict(zona=zid, x=int(round(out[0])), y=int(round(out[1])), umbral=(int(round(wx)), int(round(wy))), lado=side,
                      angulo=round(ang, 3), interior=sala))
walk[PUY - 40:PUY + 52, 0:160] = True   # el puente
DOORS.append(dict(zona='piedra_poniente', x=30, y=PUY + 8, umbral=(0, PUY + 8), lado='O', angulo=round(math.pi, 3), interior=None))   # puente_de_la_carpinteria
print('puertas', len(DOORS), flush=True)

# borde para Bevy: el mapa se pinta hasta la orilla y una mascara de borde de acuarela lo funde con la madera de la sala
dist_ = np.minimum(np.minimum(xx, W - 1 - xx), np.minimum(yy, H - 1 - yy))
borde = smooth(dist_ - 30 - 90 * LZ.N_MID - 40 * LZ.N_LOW, 0, 160)
L['tinta'][1] *= 0.12   # mancha suelta sin contorno (decisión de Ana del 8 de diciembre): la tinta queda como un susurro
PRE = {n: L[n][1].copy() for n in ORDER}   # alfas antes del margen de papel
LZ.margen(keep=('papel', 'etiquetas'), pad=24)
L['copas'][1] *= 0.6  # las copas se ven a medias: el juego las aclara aun mas cuando el jugador entra debajo

tick('etiquetas')
# ================= salida =================
prev = LZ.compose()
prev.save(os.path.join(OUT, 'mapa_valle_vista_previa.png'))
prev.resize((W // 4, H // 4), Image.LANCZOS).save(os.path.join(OUT, 'mapa_valle_miniatura.png'))
ldir = os.path.join(OUT, 'capas'); os.makedirs(ldir, exist_ok=True)
LZ.export_ora(os.path.join(OUT, 'mapa_valle.ora'), 'mapa_valle', prev, ldir)

# version para Bevy: fondo estatico ya compuesto + capas vivas en mezcla normal (sprites con alfa)
bdir = os.path.join(OUT, 'bevy'); os.makedirs(bdir, exist_ok=True)
STATIC = ORDER[:ORDER.index('tinta') + 1]
MARG = {n: L[n][1].copy() for n in ORDER}
for n in ORDER: L[n][1][:] = PRE[n]
L['copas'][1] *= 0.6
keep_order, keep_blend = LZ.order, LZ.blend
LZ.order = STATIC; fondo = LZ.compose(); LZ.order = keep_order
fondo.save(os.path.join(bdir, 'fondo.png'))
fb = np.dstack([np.asarray(fondo, np.float32) / 255, borde]); Image.fromarray((fb * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(bdir, 'fondo_borde.png'))
def normal_png(name, k=1.0, darken=1.0):
    rgb, a = L[name]
    arr = np.dstack([np.clip(rgb * darken, 0, 1), np.clip(a * k, 0, 1)])
    Image.fromarray((arr * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(bdir, name + '.png'))
normal_png('luz', 0.7)            # se desplaza hacia el poniente con el tiempo del Valle
normal_png('copas')               # encima del jugador; bajar el alfa cuando entra debajo
normal_png('salpicaduras', 0.8, 0.95)
normal_png('etiquetas')           # solo para depurar o para el mapa del cuaderno
for n in ORDER: L[n][1][:] = MARG[n]
# zonas.png: un color plano por zona (sin suavizado), para consultar con un pixel
zim = Image.new('RGB', (W, H), (0, 0, 0)); zd = ImageDraw.Draw(zim)
COLS = {}
zd.rectangle([0, 0, W, H], fill=(40, 40, 40))  # salon por defecto
salon_idx = [i for i, z in enumerate(ZONES) if z['id'] == 'salon'][0]
COLS['salon'] = (40, 40, 40)
COLS['piedra_poniente'] = (90, 90, 90)
zim.paste((90, 90, 90), mask=Image.fromarray((stone * 255).astype(np.uint8), 'L'))  # la piedra no es salon
order = sorted(range(len(ZONES)), key=lambda i: -(ZONES[i]['datos'][2] * ZONES[i]['datos'][3] if ZONES[i]['forma'] == 'ellipse' else
                                                   ((ZONES[i]['datos'][2] - ZONES[i]['datos'][0]) * (ZONES[i]['datos'][3] - ZONES[i]['datos'][1]) if ZONES[i]['forma'] == 'rect' else 1e12)))
for n, i in enumerate(order):
    z = ZONES[i]
    if z['forma'] == 'fondo': continue
    col = (int(60 + (n * 53) % 190), int(60 + (n * 97) % 190), int(60 + (n * 151) % 190)); COLS[z['id']] = col
    d = z['datos']
    if z['forma'] == 'rect': zd.rectangle(d, fill=col)
    else: zd.ellipse([d[0] - d[2], d[1] - d[3], d[0] + d[2], d[1] + d[3]], fill=col)
zim.save(os.path.join(OUT, 'zonas.png'))
Image.fromarray((walk * 255).astype(np.uint8), 'L').save(os.path.join(OUT, 'colision.png'))
Image.fromarray((borde * 255).astype(np.uint8), 'L').save(os.path.join(bdir, 'borde.png'))

def ron_str(s): return '"' + s.replace('"', '\\"') + '"'
with open(os.path.join(OUT, 'zonas.ron'), 'w', encoding='utf-8') as f:
    f.write('// Zonas del mapa del Valle, circulo 0. Coordenadas en px de las capas (origen arriba a la izquierda, y hacia abajo).\n')
    f.write('// En Bevy: x_mundo = x - %d, y_mundo = %d - y (si el mapa se centra en el origen). 1 px = %.1f mm del salon.\n' % (W // 2, H // 2, MM))
    f.write('// Los ids coinciden con assets/guion/circulo_0.ron (EnZona). color = valor RGB de la zona en zonas.png.\n')
    f.write('MapaValle(\n    tamano: (%d, %d),\n    mm_por_px: %.1f,\n    zonas: [\n' % (W, H, MM))
    for z in ZONES:
        d = z['datos']
        if z['forma'] == 'rect': forma = 'Rect(x0: %d, y0: %d, x1: %d, y1: %d)' % tuple(int(v) for v in d)
        elif z['forma'] == 'ellipse': forma = 'Elipse(cx: %d, cy: %d, rx: %d, ry: %d)' % tuple(int(v) for v in d)
        else: forma = 'Fondo'
        c = COLS.get(z['id'], (40, 40, 40))
        f.write('        Zona(id: %s, nombre: %s, forma: %s, color: (%d, %d, %d), nota: %s),\n' % (ron_str(z['id']), ron_str(z['nombre']), forma, *c, ron_str(z['nota'])))
    f.write('    ],\n    rutas: [\n')
    for r_ in RUTAS:
        pts = ', '.join('(%d, %d)' % (int(p[0]), int(p[1])) for p in r_['puntos'])
        f.write('        Ruta(id: %s, nombre: %s, puntos: [%s], nota: %s),\n' % (ron_str(r_['id']), ron_str(r_['nombre']), pts, ron_str(r_['nota'])))
    f.write('    ],\n    // Puertas: (x, y) es el punto de llegada frente al escalon, pisable y dentro de la zona; umbral es la mitad del muro.\n')
    f.write('    // lado: N, S, E u O del edificio; angulo: direccion hacia afuera en radianes (x a la derecha, y hacia abajo). interior: sala pisable que abre.\n    puertas: [\n')
    for d in DOORS:
        f.write('        Puerta(zona: %s, x: %d, y: %d, umbral: (%d, %d), lado: %s, angulo: %.3f, interior: %s),\n' % (
            ron_str(d['zona']), d['x'], d['y'], *d['umbral'], ron_str(d['lado']), d['angulo'], ('Some(%s)' % ron_str(d['interior'])) if d['interior'] else 'None'))
    f.write('    ],\n    capas: [%s],\n)\n' % ', '.join(ron_str(f'{i:02d}_{n}.png') for i, n in enumerate(ORDER)))
with open(os.path.join(OUT, 'rincones.ron'), 'w', encoding='utf-8') as f:
    f.write('// Rincones que se descubren explorando (#45). pos en px de las capas. ruta: id de una ruta de zonas.ron, si abre una.\n// El nombre visible nunca nombra el objeto humano. que vacio: el texto lo da el guion (descubrimiento con el mismo id).\n[\n')
    for r_ in RINCONES:
        f.write('    Rincon(id: %s, nombre: %s, pos: (%d, %d), zona: %s, que: %s, ruta: %s),\n' % (
            ron_str(r_['id']), ron_str(r_['nombre']), r_['pos'][0], r_['pos'][1], ron_str(r_['zona']), ron_str(r_['que']),
            ('Some(%s)' % ron_str(r_['ruta'])) if r_['ruta'] else 'None'))
    f.write(']\n')
print('ok')
