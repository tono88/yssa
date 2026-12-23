"""El Valle 220 años después (círculo 6): cobertizo, patio del viajero y gimnasio de Ivo, como ampliación cenital
en hoja aparte, con la misma escala y formato que el mapa del Valle (1 px = 0,2 mm). Los interiores se ven sin techo.
NO es material público: enseña los 220 años y a Elin (pedido de Ana).
Según assets/guion/circulo_6.ron:
- patio_del_viajero (el más cuidado): a dos calles de donde estuvo la carpintería de Aron; piedras donde drena mal y
  el brote entre ellas (capa aparte, crece), el cordel de diecisiete nudos más uno nuevo junto al brote, la vela al pie,
  un banco contra el muro (la sombra avanza: capa aparte) y sitio para Elin.
- cobertizo: recinto pequeño con estante (la vara de Joel), la caja de guerreros (cuatro, falta el rojo), figuras
  talladas, la vela de cocina en un trapo y la casa pequeña torcida con su puerta sin puerta.
- gimnasio de Ivo: frase pintada en la pared (ilegible a esta escala), colchonetas, sitio para un muchacho caído y el
  narrador de pie.
Uso: python3 regreso.py <carpeta_salida>
"""
import sys, os, math
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from estilo import Lienzo, hexc, mix

W, H = 2048, 1280
MM = 0.2
OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
ORDER = ['papel', 'suelo', 'caminos', 'sombras', 'rincones', 'edificios', 'tinta', 'brote', 'sombra_tarde', 'salpicaduras', 'etiquetas']
LZ = Lienzo(W, H, ORDER, {'papel': 'svg:src-over', 'etiquetas': 'svg:src-over'}, seed=37)
L = LZ.L; over = LZ.over
rng = np.random.default_rng(37)


def paint(layer, bb, m, col, ink=0.0, **kw):
    if bb is None or m.max() < 0.01: return
    d = dict(opacity=0.55, warp=3, soft=1.2, edge=0.85, rim=2.5, gran=0.08, var=0.25, reserve=0.0, bloom=0.3); d.update(kw)
    rgb, al, mw = LZ.wash(bb, m, hexc(col), **d); over(layer, bb[0], bb[1], rgb, al)
    if ink: LZ.contour('tinta', bb, m, alpha=ink, width=1.1, broken=0.1)


def polyp(layer, pts, col, pad=12, **kw):
    bb = LZ.bbox(pts, pad)
    if bb is not None: paint(layer, bb, LZ.poly(bb, pts), col, **kw)


def ellp(layer, c, rx, ry, col, rot=0.0, pad=12, **kw):
    bb = LZ.bbox([(c[0] - rx, c[1] - ry), (c[0] + rx, c[1] + ry)], pad + max(rx, ry) * 0.2)
    if bb is not None: paint(layer, bb, LZ.ell(bb, c, rx, ry, rot), col, **kw)


def linep(layer, pts, w, col, pad=10, **kw):
    bb = LZ.bbox(pts, w + pad)
    if bb is None: return
    m = np.zeros((bb[3], bb[2]), np.float32)
    for a, b in zip(pts[:-1], pts[1:]): m = np.maximum(m, LZ.cap(bb, a, b, w))
    paint(layer, bb, m, col, **kw)


def rect(layer, x0, y0, x1, y1, col, **kw): polyp(layer, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col, **kw)


BLOCK = []
def muro(x0, y0, x1, y1, col='#b9a98e'):
    rect('edificios', x0, y0, x1, y1, col, ink=0.7, opacity=0.85, pad=4, bloom=0); BLOCK.append((x0, y0, x1, y1))


def casa(x, y, w, h, roof):
    rect('sombras', x - w / 2 + 8, y - h / 2 + 8, x + w / 2 + 8, y + h / 2 + 10, '#a99cc8', opacity=0.3)
    rect('edificios', x - w / 2, y - h / 2, x + w / 2, y, mix(roof, '#ffffff', 0.25), opacity=0.65, ink=0.5)
    rect('edificios', x - w / 2, y, x + w / 2, y + h / 2, mix(roof, '#5a2a20', 0.15), opacity=0.7, ink=0.5)
    BLOCK.append((x - w / 2, y - h / 2, x + w / 2, y + h / 2))


LZ.papel()
# el suelo del Valle de entonces: piedra más gastada, calles empedradas en rejilla suelta
rect('suelo', 20, 20, W - 20, H - 20, '#e9dcc4', opacity=0.55, reserve=0.2)
CALLES = [[(0, 260), (W, 300)], [(0, 760), (W, 730)], [(560, 0), (590, H)], [(1420, 0), (1380, H)]]
for c in CALLES: linep('caminos', c, 34, '#dccaa6', opacity=0.6, ink=0.25, edge=0.6)
ROOFS = ['#c98a6a', '#d0a060', '#9a8ab0', '#7fa0b8', '#9ab08a', '#c47a6a']
PUESTAS = []
for k in range(400):   # casas del barrio, más apretadas que antes
    if len(PUESTAS) >= 34: break
    x = rng.uniform(80, W - 80); y = rng.uniform(80, H - 80)
    if any(abs(x - px) < 120 and abs(y - py) < 90 for px, py in PUESTAS): continue
    if any(abs(y - (c[0][1] + c[1][1]) / 2) < 70 for c in CALLES[:2]) or any(abs(x - (c[0][0] + c[1][0]) / 2) < 70 for c in CALLES[2:]): continue
    if 620 < x < 1360 and 330 < y < 700: continue          # el patio
    if 80 < x < 520 and 820 < y < 1220: continue            # el cobertizo
    if 1460 < x < 1990 and 800 < y < 1220: continue         # el gimnasio
    if 620 < x < 1360 and 800 < y < 1220 and k % 2: continue
    w = rng.uniform(70, 120); casa(x, y, w, w * rng.uniform(0.55, 0.8), ROOFS[k % len(ROOFS)])
    PUESTAS.append((x, y))
    if k % 3 == 0: ellp('rincones', (x + w * 0.7, y + 30), 18, 16, '#9ab07a', opacity=0.6, ink=0.3, pad=4)   # huertito

# ===== patio del viajero (el más cuidado): muros bajos, piedras, el brote, el cordel, la vela, el banco =====
PX0, PY0, PX1, PY1 = 680, 360, 1300, 690
rect('caminos', PX0, PY0, PX1, PY1, '#efe3c8', opacity=0.7, reserve=0.3)
muro(PX0 - 14, PY0 - 14, PX1 + 14, PY0)                    # muro norte (el del banco)
muro(PX0 - 14, PY0 - 14, PX0, PY1 + 14); muro(PX1, PY0 - 14, PX1 + 14, PY1 + 14)
muro(PX0 - 14, PY1, 940, PY1 + 14); muro(1040, PY1, PX1 + 14, PY1 + 14)   # entrada al sur, hacia la calle
BX, BY = 990, PY0 + 34                                      # el banco contra el muro
rect('edificios', BX - 110, BY - 16, BX + 110, BY + 16, '#b08a5a', ink=0.6, opacity=0.85, pad=4)
for q in range(4): linep('edificios', [(BX - 104, BY - 10 + q * 7), (BX + 104, BY - 10 + q * 7)], 1.5, '#8a6a44', opacity=0.5, pad=3, bloom=0)
BLOCK.append((BX - 110, BY - 16, BX + 110, BY + 16))
# las piedras donde drena mal, con humedad alrededor, y el brote entre ellas
SX, SY = 860, 560
ellp('suelo', (SX, SY), 120, 80, '#c9c2a8', opacity=0.35)
for k in range(9):
    a = k / 9 * 2 * math.pi + 0.3
    ellp('rincones', (SX + 70 * math.cos(a) * (1 + 0.2 * (k % 2)), SY + 46 * math.sin(a)), 24, 17, '#a69e92', rot=a, ink=0.5, opacity=0.8, pad=4)
for (dx, dy) in ((-14, 4), (10, -8)): ellp('rincones', (SX + dx, SY + dy), 16, 12, '#9a9286', ink=0.4, opacity=0.7, pad=4)
# brote: capa aparte (el juego la escala o la cambia por las de crecimiento)
ellp('brote', (SX, SY - 6), 22, 18, '#9ac27a', opacity=0.8, ink=0.0, bloom=0.2)
for a in (0.4, 2.1, 3.9, 5.2): ellp('brote', (SX + 20 * math.cos(a), SY - 6 + 14 * math.sin(a)), 13, 7, '#7fae5a', rot=a, opacity=0.8, pad=4)
# el cordel de diecisiete nudos más uno nuevo, tendido junto al brote, y la vela al pie
CP = [(SX + 40, SY + 40), (SX + 130, SY + 52), (SX + 230, SY + 48), (SX + 300, SY + 60)]
linep('rincones', CP, 2.5, '#d9b26a', opacity=0.9, pad=4, bloom=0)
for k in range(18):
    t = k / 17; x = CP[0][0] + t * (CP[-1][0] - CP[0][0]); y = CP[0][1] + t * (CP[-1][1] - CP[0][1]) + 4 * math.sin(t * 3)
    ellp('rincones', (x, y), 4.5 if k < 17 else 5.5, 4.5 if k < 17 else 5.5, '#b88f4a' if k < 17 else '#e8c47a', opacity=0.95, ink=0.5 if k == 17 else 0, pad=3, bloom=0)
ellp('rincones', (SX - 46, SY + 34), 11, 11, '#fff2d8', ink=0.5, opacity=0.95, pad=4)          # vela
ellp('rincones', (SX - 46, SY + 34), 4, 4, '#ffd23a', opacity=0.95, pad=3, bloom=0)
ellp('sombras', (SX - 46, SY + 34), 30, 30, '#ffe9a8', opacity=0.25)
ELIN = (BX + 60, BY + 70)                                    # sitio de Elin los sábados (vacío: lo ocupa el juego)
# la sombra de la tarde: capa aparte, el juego la desplaza desde el muro hacia el sur
polyp('sombra_tarde', [(PX0, PY0), (PX1, PY0), (PX1, PY0 + 120), (PX0, PY0 + 150)], '#8f97b8', opacity=0.35)

# ===== cobertizo (sin techo): estante, caja de guerreros, figuras talladas, vela en trapo, casa torcida =====
CX0, CY0, CX1, CY1 = 140, 880, 470, 1160
rect('caminos', CX0, CY0, CX1, CY1, '#d8c4a0', opacity=0.7)
muro(CX0 - 16, CY0 - 16, CX1 + 16, CY0, '#a08060'); muro(CX0 - 16, CY0 - 16, CX0, CY1 + 16, '#a08060')
muro(CX1, CY0 - 16, CX1 + 16, CY1 + 16, '#a08060'); muro(CX0 - 16, CY1, 270, CY1 + 16, '#a08060'); muro(340, CY1, CX1 + 16, CY1 + 16, '#a08060')
rect('edificios', CX0 + 10, CY0 + 8, CX1 - 10, CY0 + 40, '#b89468', ink=0.6, opacity=0.85, pad=4); BLOCK.append((CX0 + 10, CY0 + 8, CX1 - 10, CY0 + 40))   # estante
linep('rincones', [(CX0 + 40, CY0 + 24), (CX0 + 230, CY0 + 24)], 4, '#8a6a44', ink=0.5, opacity=0.95, pad=4, bloom=0)                            # la vara de Joel
for k in range(9): linep('rincones', [(CX0 + 50 + k * 20, CY0 + 19), (CX0 + 50 + k * 20, CY0 + 29)], 1.2, '#4a3426', opacity=0.8, pad=3, bloom=0)  # marcas a cuchillo
for k in range(12):   # figuras talladas en el estante
    ellp('rincones', (CX0 + 250 + (k % 6) * 12, CY0 + 18 + (k // 6) * 14), 4, 4, '#c9a46a', ink=0.4, opacity=0.9, pad=3, bloom=0)
rect('edificios', CX0 + 30, CY0 + 90, CX0 + 110, CY0 + 150, '#a3835a', ink=0.7, opacity=0.85, pad=4); BLOCK.append((CX0 + 30, CY0 + 90, CX0 + 110, CY0 + 150))   # la caja
for k, c in enumerate(('#7fb3d8', '#e2b456', '#9ac27a', '#b0a0c0')):   # cuatro guerreros descoloridos; falta el rojo
    ellp('rincones', (CX0 + 48 + k * 15, CY0 + 120), 5, 7, mix(c, '#e8e0d0', 0.45), opacity=0.9, pad=3, bloom=0)
ellp('rincones', (CX0 + 48 + 4 * 15, CY0 + 120), 5, 7, '#efe3c8', ink=0.3, opacity=0.6, pad=3, bloom=0)   # el hueco del rojo
ellp('rincones', (CX1 - 60, CY0 + 110), 22, 14, '#d9c9b0', ink=0.5, opacity=0.85, rot=0.4, pad=4)          # vela de cocina en su trapo
ellp('rincones', (CX1 - 60, CY0 + 110), 6, 6, '#fff2d8', opacity=0.9, pad=3, bloom=0)
HX, HY = CX0 + 230, CY0 + 200                                # la casa pequeña torcida, con la puerta sin puerta
polyp('edificios', [(HX - 40, HY - 26), (HX + 36, HY - 34), (HX + 44, HY + 24), (HX - 34, HY + 30)], '#c98a6a', ink=0.75, opacity=0.8, pad=4)
polyp('edificios', [(HX - 8, HY + 24), (HX + 10, HY + 22), (HX + 12, HY + 30), (HX - 6, HY + 32)], '#efe3c8', opacity=0.95, pad=3, bloom=0)
BLOCK.append((HX - 40, HY - 34, HX + 44, HY + 20))

# ===== gimnasio de Ivo (sin techo): colchonetas, la frase pintada en la pared, sitio para el muchacho y el narrador =====
GX0, GY0, GX1, GY1 = 1500, 840, 1960, 1180
rect('caminos', GX0, GY0, GX1, GY1, '#e4d8c0', opacity=0.7)
muro(GX0 - 18, GY0 - 18, GX1 + 18, GY0); muro(GX0 - 18, GY0 - 18, GX0, GY1 + 18); muro(GX1, GY0 - 18, GX1 + 18, GY1 + 18)
muro(GX0 - 18, GY1, 1680, GY1 + 18); muro(1780, GY1, GX1 + 18, GY1 + 18)
x = GX0 + 40   # la frase: renglón pintado a lo largo del muro norte, ilegible a esta escala
while x < GX1 - 60:
    l = rng.uniform(14, 40)
    linep('rincones', [(x, GY0 - 9 + rng.uniform(-2, 2)), (x + l, GY0 - 9 + rng.uniform(-2, 2))], 3, '#c4503a', opacity=0.9, pad=3, bloom=0)
    x += l + rng.uniform(8, 16)
for k, (mx, my) in enumerate(((1600, 960), (1760, 960), (1600, 1080), (1760, 1080))):
    rect('rincones', mx - 70, my - 45, mx + 70, my + 45, ['#7fa8c2', '#9ac2a8', '#9ac2a8', '#7fa8c2'][k], ink=0.5, opacity=0.7, pad=4)
MUCHACHO = (1700, 1020); NARRADOR_G = (1770, 1050)

# salpicaduras, etiquetas
LZ.splat('salpicaduras', 1900, 120, 140, 12, seed=41, alpha=0.5)
LZ.splat('salpicaduras', 120, 140, 120, 10, seed=42, alpha=0.5)
lab = Image.new('RGBA', (W, H), (0, 0, 0, 0)); d = ImageDraw.Draw(lab)
f = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 34)
for t, (x_, y_) in (('Patio del viajero', (860, 300)), ('Cobertizo', (230, 820)), ('Gimnasio', (1650, 780))):
    d.text((x_, y_), t, font=f, fill=(70, 56, 44, 230))
a = np.asarray(lab, np.float32) / 255; L['etiquetas'][0][:] = a[..., :3]; L['etiquetas'][1][:] = a[..., 3]

L['tinta'][1] *= 0.12   # mancha suelta sin contorno (decisión de Ana del 8 de diciembre): la tinta queda como un susurro
prev = LZ.compose(); prev.save(os.path.join(OUT, 'regreso_vista_previa.png'))
bdir = os.path.join(OUT, 'bevy'); os.makedirs(bdir, exist_ok=True)
keep = LZ.order; LZ.order = ORDER[:ORDER.index('tinta') + 1]; LZ.compose().save(os.path.join(bdir, 'fondo.png')); LZ.order = keep
for n in ('brote', 'sombra_tarde', 'salpicaduras', 'etiquetas'):
    rgb, al = L[n]; Image.fromarray((np.dstack([np.clip(rgb, 0, 1), np.clip(al, 0, 1)]) * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(bdir, n + '.png'))
ZONES = [('regreso', 'El Valle, después', None, (80, 80, 80)),
         ('patio_del_viajero', 'Patio del viajero', (PX0, PY0, PX1, PY1), (200, 160, 90)),
         ('cobertizo', 'Cobertizo', (CX0, CY0, CX1, CY1), (120, 90, 160)),
         ('gimnasio', 'Gimnasio de Ivo', (GX0, GY0, GX1, GY1), (90, 150, 190))]
z = Image.new('RGB', (W, H), (80, 80, 80)); zd = ImageDraw.Draw(z)
for _, _, r, c in ZONES[1:]: zd.rectangle(r, fill=c)
z.save(os.path.join(OUT, 'zonas.png'))
walk = Image.new('L', (W, H), 255); wd = ImageDraw.Draw(walk)
for b in BLOCK: wd.rectangle(b, fill=0)
walk.save(os.path.join(OUT, 'colision.png'))
with open(os.path.join(OUT, 'zonas.ron'), 'w', encoding='utf-8') as fo:
    fo.write('// El Valle 220 años después (círculo 6): hoja aparte, mismo formato que el mapa del Valle. NO es material público.\n')
    fo.write('// Capas vivas en bevy/: brote.png (crece a lo largo del círculo: escalar desde su centro) y sombra_tarde.png (desplazar hacia +y con la tarde).\n')
    fo.write('MapaValle(\n    tamano: (%d, %d),\n    mm_por_px: %.1f,\n    zonas: [\n' % (W, H, MM))
    for zid, nom, r, c in ZONES:
        forma = 'Fondo' if r is None else 'Rect(x0: %d, y0: %d, x1: %d, y1: %d)' % r
        fo.write('        Zona(id: "%s", nombre: "%s", forma: %s, color: (%d, %d, %d), nota: ""),\n' % (zid, nom, forma, *c))
    fo.write('    ],\n    rutas: [],\n    puertas: [\n')
    for zid, x_, y_ in (('patio_del_viajero', 990, PY1 + 30), ('cobertizo', 305, CY1 + 30), ('gimnasio', 1730, GY1 + 32)):
        fo.write('        Puerta(zona: "%s", x: %d, y: %d, umbral: (%d, %d), lado: "S", angulo: 1.571, interior: None),\n' % (zid, x_, y_, x_, y_ - 30))
    fo.write('    ],\n    capas: [],\n)\n')
    fo.write('// Sitios: brote (%d, %d); vela (%d, %d); banco (%d, %d); Elin (%d, %d); muchacho caído (%d, %d); narrador en el gimnasio (%d, %d);\n'
             % (SX, SY, SX - 46, SY + 34, BX, BY, *ELIN, *MUCHACHO, *NARRADOR_G))
    fo.write('// cobertizo: vara de Joel (%d, %d), caja de guerreros (%d, %d), vela en trapo (%d, %d), casa torcida (%d, %d).\n'
             % (CX0 + 135, CY0 + 24, CX0 + 70, CY0 + 120, CX1 - 60, CY0 + 110, HX, HY))
print('ok')
