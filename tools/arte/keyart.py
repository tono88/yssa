"""Key art y capsulas de Steam (issue #29), en el estilo de acuarela de la guia.
Vista cenital del circulo 0: la piedra del Valle viejo al oeste, el lindero con el narrador
de espaldas mirando hacia arriba, el salon de vetas con sus grietas habitadas, y las copas de
los grandes arboles en arco. Sin caras humanas, sin los 220 anos, sin Elin (regla de marketing).
La gente del Valle se ve como luz. Una franja de sol cruza en diagonal.
Uso: python3 keyart.py <carpeta_salida>
Salida: maestro 3200x2400 en capas (.ora + PNG por capa) y cinco capsulas en capas, con titulo
en capa aparte (letra provisional: se cambia por el logotipo final sin repintar).
"""
import sys, os, math, json, time
import numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL, PAPEL

OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
T0 = time.time()
def tick(m): print(f'{time.time() - T0:6.1f}s {m}', flush=True)

W, H = 3200, 2400
ORDER = ['papel', 'piedra', 'madera', 'grietas', 'caminos', 'valle', 'sombras', 'luz', 'roca',
         'protagonista', 'tinta', 'copas', 'valle_luz', 'salpicaduras']
BLEND = {'papel': 'svg:src-over', 'copas': 'svg:src-over', 'protagonista': 'svg:src-over', 'valle_luz': 'svg:src-over'}
LZ = Lienzo(W, H, ORDER, BLEND, seed=29)
L = LZ.L; over = LZ.over
rng = np.random.default_rng(29)
LZ.papel()

def paint(layer, bb, m, col, ink=0.0, **kw):
    if bb is None or m.max() < 0.01: return
    d = dict(opacity=0.55, warp=3, soft=1.2, edge=0.85, rim=2.5, gran=0.08, var=0.25, reserve=0.0, bloom=0.3)
    d.update(kw)
    rgb, al, mw = LZ.wash(bb, m, hexc(col), **d)
    over(layer, bb[0], bb[1], rgb, al)
    if ink: LZ.contour('tinta', bb, m, alpha=ink, width=1.1, broken=0.12)
    return mw
def polyp(layer, pts, col, pad=12, **kw):
    bb = LZ.bbox(pts, pad); return None if bb is None else paint(layer, bb, LZ.poly(bb, pts), col, **kw)
def ellp(layer, c, rx, ry, col, rot=0.0, pad=12, **kw):
    bb = LZ.bbox([(c[0] - rx, c[1] - ry), (c[0] + rx, c[1] + ry)], pad + max(rx, ry) * 0.2)
    return None if bb is None else paint(layer, bb, LZ.ell(bb, c, rx, ry, rot), col, **kw)
def linep(layer, pts, w, col, pad=10, **kw):
    bb = LZ.bbox(pts, w + pad)
    if bb is None: return
    m = np.zeros((bb[3], bb[2]), np.float32)
    for a, b in zip(pts[:-1], pts[1:]): m = np.maximum(m, LZ.cap(bb, a, b, w))
    return paint(layer, bb, m, col, **kw)
def smooth_path(pts, n=8):
    P = [pts[0]] + list(pts) + [pts[-1]]; out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = map(np.array, P[i - 1:i + 3])
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(tuple(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3)))
    out.append(tuple(pts[-1])); return out

yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
def lindero(y): return 1480 + 90 * np.sin(y / 340.0) + 35 * np.sin(y / 95.0 + 1.1)
J = [(820, 60), (1880, 60)]                     # juntas de tablones: (y, semiancho)
def jy(y0, x): return y0 + 16 * math.sin(x / 270.0) + 9 * math.sin(x / 73.0)

# ================= suelo: piedra porosa al oeste, vetas al este =================
west = np.clip((lindero(yy) - xx) / 18.0, 0, 1)
bb = (0, 0, W, H)
paint('piedra', bb, west, '#c9bfae', opacity=0.42, warp=8, soft=3, rim=6, reserve=0.0, bloom=0.6, var=0.4)
for _ in range(260):   # poros
    x, y = rng.uniform(0, 1500), rng.uniform(0, H)
    if x > lindero(y) - 30: continue
    r = rng.uniform(5, 26)
    ellp('piedra', (x, y), r, r * rng.uniform(0.6, 1.0), rng.choice(['#a99f90', '#b7a99a', '#9d93a8']), rot=rng.uniform(0, 3), opacity=0.5, pad=4, bloom=0)
east = 1 - west
paint('madera', bb, east, '#e8c48e', opacity=0.38, warp=6, soft=3, rim=6, bloom=0.5, var=0.35)
tick('suelo')
for k in range(70):    # vetas largas
    y0 = rng.uniform(-50, H + 50); amp = rng.uniform(6, 22); fr = rng.uniform(250, 600); ph = rng.uniform(0, 6)
    xs = np.linspace(1350, W + 40, 34)
    pts = [(x, y0 + amp * math.sin(x / fr + ph) + 30 * math.sin(x / 1300 + k)) for x in xs]
    pts = [p for p in pts if p[0] > lindero(p[1]) + 10]
    if len(pts) < 3: continue
    linep('madera', pts, rng.uniform(1.0, 2.4), rng.choice(['#c99a62', '#b9844e', '#d7ab72']), pad=6, opacity=rng.uniform(0.12, 0.3), edge=0.4, bloom=0, warp=1.5)
for jy0, hw in J:      # grietas habitadas
    top = [(x, jy(jy0, x) - hw * 0.35) for x in np.linspace(1350, W + 40, 40)]
    bot = [(x, jy(jy0, x) + hw * 0.35) for x in np.linspace(W + 40, 1350, 40)]
    pts = [p for p in top + bot if p[0] > lindero(p[1]) - 20]
    polyp('grietas', pts, '#8d6a4e', ink=0.55, opacity=0.5, reserve=0.2, bloom=0.4)
tick('vetas y grietas')

# ================= caminos y pueblos del Valle =================
ROAD = '#e2c28a'
viejo = smooth_path([(150, 2380), (330, 2100), (520, 1830), (760, 1610), (1000, 1430), (1220, 1300)])
linep('caminos', viejo, 15, ROAD, opacity=0.6, ink=0.3, edge=0.6)
for jy0, hw in J:
    path = smooth_path([(lindero(jy0) - 160, jy0 + 120), (lindero(jy0) + 40, jy(jy0, lindero(jy0) + 40))] + [(x, jy(jy0, x)) for x in range(1700, W + 100, 300)])
    linep('caminos', path, 8, '#d9b77a', opacity=0.55, ink=0.2)
ramal = smooth_path([(520, 1830), (420, 1560), (380, 1300), (450, 1050)])
linep('caminos', ramal, 10, ROAD, opacity=0.5, ink=0.25)
ROOFS = ['#d9653f', '#e08a3a', '#c4503a', '#e6b05a', '#9a6ab0', '#4f93c2', '#7f9a4e']
HOUSES = []
def house(x, y, w, h, roof, rot=0.0, ink=0.5):
    ca, sa = math.cos(rot), math.sin(rot)
    def R(dx, dy): return (x + dx * ca - dy * sa, y + dx * sa + dy * ca)
    polyp('sombras', [R(-w / 2 + 7, -h / 2 + 7), R(w / 2 + 9, -h / 2 + 7), R(w / 2 + 9, h / 2 + 10), R(-w / 2 + 7, h / 2 + 10)], '#a99cc8', opacity=0.3, pad=6)
    polyp('valle', [R(-w / 2, -h / 2), R(w / 2, -h / 2), R(w / 2, 0), R(-w / 2, 0)], mix(roof, '#ffffff', 0.25), opacity=0.68, pad=6, bloom=0.2, reserve=0.3)
    polyp('valle', [R(-w / 2, 0), R(w / 2, 0), R(w / 2, h / 2), R(-w / 2, h / 2)], mix(roof, '#5a2a20', 0.15), opacity=0.72, pad=6, bloom=0.2)
    bb = LZ.bbox([R(-w / 2, -h / 2), R(w / 2, h / 2), R(-w / 2, h / 2), R(w / 2, -h / 2)], 6)
    LZ.contour('tinta', bb, LZ.poly(bb, [R(-w / 2, -h / 2), R(w / 2, -h / 2), R(w / 2, h / 2), R(-w / 2, h / 2)]), alpha=ink, width=1.0, broken=0.1)
    HOUSES.append((x, y))
def field(x0, y0, w, h, rows, col='#c6e07a', rcol='#6f9a3e', rot=0.0):
    ca, sa = math.cos(rot), math.sin(rot)
    def R(dx, dy): return (x0 + dx * ca - dy * sa, y0 + dx * sa + dy * ca)
    polyp('valle', [R(0, 0), R(w, 0), R(w, h), R(0, h)], col, opacity=0.45, ink=0.3, bloom=0.4, reserve=0.3)
    for i in range(1, rows):
        linep('valle', [R(6, h * i / rows), R(w - 6, h * i / rows)], 2.2, rcol, opacity=0.45, pad=4, bloom=0, edge=0.4)
r2 = np.random.default_rng(8)
for i in range(16):    # Valle viejo
    t = r2.uniform(0.15, 0.95); p = viejo[int(t * (len(viejo) - 1))]
    side = r2.choice([-1, 1]); x, y = p[0] + side * r2.uniform(40, 120), p[1] + side * r2.uniform(20, 90)
    wv = r2.uniform(48, 86); house(x, y, wv, wv * r2.uniform(0.55, 0.8), r2.choice(ROOFS), rot=r2.uniform(-0.35, 0.35))
field(120, 1700, 260, 170, 7, rot=-0.25); field(640, 2050, 300, 160, 6, col='#f6d24a', rcol='#c49a3a', rot=0.15)
field(180, 1250, 190, 230, 8, col='#9ed9c8', rcol='#4f93a2', rot=0.1)
for jy0, hw in J:      # casitas a lo largo de las grietas
    for i in range(9):
        x = r2.uniform(lindero(jy0) + 120, W - 80); y = jy(jy0, x) + r2.choice([-1, 1]) * r2.uniform(36, 58)
        wv = r2.uniform(40, 64); house(x, y, wv, wv * r2.uniform(0.55, 0.75), r2.choice(ROOFS), rot=r2.uniform(-0.06, 0.06), ink=0.4)
tick('valle')

# ================= roca del lindero y narrador de espaldas =================
RS = (1330, 1230)
outline = [(RS[0] + 175 * math.cos(t) * (1 + 0.12 * math.sin(3 * t)), RS[1] + 140 * math.sin(t) * (1 + 0.1 * math.cos(4 * t))) for t in np.linspace(0, 2 * math.pi, 26, endpoint=False)]
ellp('sombras', (RS[0] + 110, RS[1] + 90), 200, 150, '#a99cc8', opacity=0.32, bloom=0.5)
polyp('roca', outline, '#b9b3a6', ink=0.75, opacity=0.62, reserve=0.6, bloom=0.5)
linep('tinta', [(RS[0] - 90, RS[1] + 30), (RS[0] - 20, RS[1] + 60), (RS[0] + 70, RS[1] + 50)], 2, SEPIA, opacity=0.4, bloom=0, edge=0.3)

src = open(os.path.join(HERE, 'sprites.py')).read().split('ANIMS = []')[0]
_argv = sys.argv; sys.argv = [sys.argv[0], '/tmp/_spr']; G = {'__file__': os.path.join(HERE, 'sprites.py')}
exec(compile(src, 'sprites_base', 'exec'), G); sys.argv = _argv
fr = G['draw'](G['CH']['narrador'], 'arriba', idle=0).rgba()     # de espaldas: sin cara
SC = 1.0; S = int(256 * SC)
im = Image.fromarray((np.dstack([fr[..., :3] * fr[..., 3:4], fr[..., 3:4]]) * 255 + 0.5).astype(np.uint8), 'RGBA').resize((S, S), Image.LANCZOS)
arr = np.asarray(im, np.float32) / 255; al = arr[..., 3]; rgb = np.where(al[..., None] > 1e-3, arr[..., :3] / np.maximum(al[..., None], 1e-3), 0)
px, py = int(RS[0] - S / 2), int(RS[1] - G['FEET'] * SC + 40)
over('protagonista', px, py, np.clip(rgb, 0, 1), al)
# sombra larga del narrador hacia abajo a la derecha (el sol viene de arriba a la izquierda)
ellp('sombras', (RS[0] + 70, RS[1] + 60), 46, 120, '#8f86b8', rot=-0.75, opacity=0.35, bloom=0)
tick('narrador')

# ================= copas de los grandes arboles, en arco =================
C0 = (700, 2050)
CANOPIES = []
for ang, rad, size, pal in [(-68, 1750, 250, 0), (-50, 1800, 300, 1), (-31, 1760, 280, 2), (-13, 1800, 330, 3),
                            (4, 1820, 300, 4), (-60, 2520, 330, 5), (-40, 2500, 360, 6), (-21, 2560, 340, 1), (-3, 2580, 330, 2)]:
    a = math.radians(ang); CANOPIES.append((C0[0] + rad * math.cos(a), C0[1] + rad * math.sin(a), size, pal))
PALS = [['#5f8a3e', '#9cc46a', '#c6e07a', '#f6d24a'], ['#4f7a5a', '#8fbf8a', '#9ed9c8', '#c6e07a'],
        ['#7a6a3a', '#c49a3a', '#e6b05a', '#f4a27a'], ['#3f6a4e', '#6f9a3e', '#9cc46a', '#8fc7e8'],
        ['#5a5a8a', '#8f86b8', '#b9a3dc', '#9ed9c8'], ['#6f9a3e', '#c6e07a', '#f6d24a', '#9cc46a'],
        ['#8a4f3a', '#d0705e', '#f4a27a', '#f6d24a']]
BASE = ['#7fae5a', '#6fa58a', '#b89a5a', '#5f9a6a', '#8a86b0', '#8fbf5a', '#c07a5a']
for k, (cx, cy, s, p) in enumerate(CANOPIES):
    ellp('sombras', (cx + s * 0.45, cy + s * 0.55), s * 1.0, s * 0.85, '#a99cc8', rot=0.6, opacity=0.3, bloom=0.5)
    lr = np.random.default_rng(300 + k)
    bb = LZ.bbox([(cx - s * 1.5, cy - s * 1.5), (cx + s * 1.5, cy + s * 1.5)], 30)
    if bb is None: continue
    cm = LZ.ell(bb, (cx, cy), s * 0.82, s * 0.76, lr.uniform(0, 3))
    for _ in range(16):
        a = lr.uniform(0, 2 * math.pi); d = s * lr.uniform(0.45, 0.72)
        cm = np.maximum(cm, LZ.ell(bb, (cx + d * math.cos(a), cy + d * math.sin(a)), s * lr.uniform(0.25, 0.4), s * lr.uniform(0.25, 0.4)))
    rgb, al, _ = LZ.wash(bb, cm, hexc(BASE[p]), opacity=0.72, warp=10, soft=4, edge=1.0, rim=6, gran=0.05, var=0.35, bloom=0.7, reserve=0.45)
    over('copas', bb[0], bb[1], rgb, al)
    ys_, xs_ = np.nonzero(cm > 0.6)
    for _ in range(int(s * 0.7)):
        i = lr.integers(0, len(xs_)); qx, qy = xs_[i] + bb[0], ys_[i] + bb[1]
        r_ = lr.uniform(s * 0.05, s * 0.12)
        b2 = (qx + lr.uniform(-1, 1) * r_, qy + lr.uniform(-1, 1) * r_)
        sb = LZ.bbox([(qx, qy), b2], r_ + 8)
        if sb is None: continue
        m = LZ.cap(sb, (qx, qy), b2, r_)
        # luz arriba-izquierda: las pinceladas de ese lado mas claras
        lit = ((qx - cx) * -0.6 + (qy - cy) * -0.8) / s
        col = PALS[p][int(np.clip(1.5 + lit * 1.6 + lr.normal(0, 0.8), 0, 3))]
        rgb, al, _ = LZ.wash(sb, m, hexc(col), opacity=0.45, warp=2, soft=1.2, edge=0.9, rim=2, gran=0.05, bloom=0.2)
        cmc = cm[sb[1] - bb[1]:sb[1] - bb[1] + sb[3], sb[0] - bb[0]:sb[0] - bb[0] + sb[2]]
        if cmc.shape != al.shape: continue
        over('copas', sb[0], sb[1], rgb, al * cmc)
    LZ.contour('copas', bb, cm, alpha=0.45, width=1.2, broken=0.3)
    LZ.halo('copas', bb, cm, seed=90 + k, amt=0.38, spread=36, colors=list(np.random.default_rng(k).choice(PASTEL, 3, replace=False)), inside=0.12)
    tick(f'copa {k}')

# ================= luz: franja de sol en diagonal, resto en sombra fria =================
FULL = (0, 0, W, H)
dist = np.abs((xx - 1330) * -0.62 + (yy - 1230) * 0.78)   # distancia al rayo de sol que baja por la roca
band = 1 - smooth(dist + 160 * LZ.N_LOW, 300, 470)
cool = (1 - band) * 0.9
rgb, al, _ = LZ.wash(FULL, cool, hexc('#b8b0dc'), opacity=0.32, warp=10, soft=8, edge=0.3, rim=10, gran=0.08, var=0.3, bloom=0.6)
over('luz', 0, 0, rgb, al)
rgb, al, _ = LZ.wash(FULL, band, hexc('#f9dc6a'), opacity=0.2, warp=10, soft=8, edge=0.5, rim=10, gran=0.05, var=0.3, bloom=0.4)
over('luz', 0, 0, rgb, al)
tick('luz')

# ================= la gente del Valle como luz =================
def spark(x, y, s, a=1.0):
    bb2 = LZ.bbox([(x - s * 5, y - s * 5), (x + s * 5, y + s * 5)], 4)
    if bb2 is None: return
    g = LZ.ell(bb2, (x, y), s * 3.5, s * 3.5)
    over('valle_luz', bb2[0], bb2[1], hexc('#f6d24a'), blur(g, s * 1.5) * 0.5 * a)
    c = LZ.ell(bb2, (x, y), s * 0.9, s * 0.9)
    over('valle_luz', bb2[0], bb2[1], hexc('#fff3b8'), blur(c, 0.8) * 0.95 * a)
    LZ.contour('valle_luz', bb2, c, color='#e0a030', alpha=0.6 * a, width=0.8, broken=0)
r3 = np.random.default_rng(12)
for (x, y) in HOUSES:
    for _ in range(r3.integers(1, 4)): spark(x + r3.normal(0, 40), y + r3.normal(0, 35), r3.uniform(4, 7), r3.uniform(0.6, 1))
for path in (viejo, ramal):
    for _ in range(14):
        p = path[r3.integers(0, len(path))]; spark(p[0] + r3.normal(0, 8), p[1] + r3.normal(0, 8), r3.uniform(3.5, 6), r3.uniform(0.6, 1))
for _ in range(16):    # luciernagas que suben hacia las copas desde la roca
    t = r3.uniform(0.05, 1); spark(RS[0] + 900 * t + r3.normal(0, 60), RS[1] - 700 * t + r3.normal(0, 60), 6.0 * (1 - 0.5 * t), 1 - 0.5 * t)
tick('luces')

# ================= salpicaduras =================
for (cx, cy, rad, n, sd) in [(300, 2250, 160, 40, 1), (2950, 2250, 200, 50, 2), (2400, 180, 150, 34, 3), (1900, 1500, 120, 18, 4)]:
    LZ.splat('salpicaduras', cx, cy, rad, n, sd, size=(1.5, 7), alpha=0.6)
LZ.margen(keep=('papel',), pad=0)
tick('salpicaduras')

prev = LZ.compose()
prev.save(f'{OUT}/keyart_maestro.png')
prev.resize((W // 4, H // 4), Image.LANCZOS).save(f'{OUT}/keyart_maestro_miniatura.jpg', quality=88)
os.makedirs(f'{OUT}/capas_maestro', exist_ok=True)
LZ.export_ora(f'{OUT}/keyart_maestro.ora', 'yssa_keyart', prev, f'{OUT}/capas_maestro')
tick('maestro exportado')

# ================= capsulas =================
FONT = '/usr/share/fonts/truetype/freefont/FreeSerifItalic.ttf'
TITLE = (700, 600)    # centro de la zona tranquila (piedra con sol) en el maestro
CAPS = [  # nombre, tamano, recorte en el maestro (x0, y0, ancho), ancho del titulo (fraccion), lineas
    ('capsula_cabecera', (920, 430), (150, 180, 2950), 0.44, ['¿Y si fuéramos', 'árboles?']),
    ('capsula_pequena', (462, 174), (150, 230, 2950), 0.58, ['¿Y si fuéramos', 'árboles?']),
    ('capsula_principal', (1232, 706), (100, 80, 3000), 0.42, ['¿Y si fuéramos', 'árboles?']),
    ('capsula_vertical', (748, 896), (200, 40, 2000), 0.80, ['¿Y si fuéramos', 'árboles?']),
    ('fondo_pagina', (1438, 810), (40, 300, 3120), 0, []),
]

def crop_layer(rgb, a, x0, y0, cw, ch, size):
    pm = np.dstack([rgb[y0:y0 + ch, x0:x0 + cw] * a[y0:y0 + ch, x0:x0 + cw, None], a[y0:y0 + ch, x0:x0 + cw]])
    im = Image.fromarray((np.clip(pm, 0, 1) * 255 + 0.5).astype(np.uint8), 'RGBA').resize(size, Image.LANCZOS)
    arr = np.asarray(im, np.float32) / 255; al = arr[..., 3]
    return np.where(al[..., None] > 1e-3, arr[..., :3] / np.maximum(al[..., None], 1e-3), 1.0), al

meta = {}
for name, (cw_, ch_), (x0, y0, w0), tfrac, lines in CAPS:
    h0 = int(round(w0 * ch_ / cw_)); h0 = min(h0, H - y0)
    corder = ORDER + (['titulo_halo', 'titulo', 'titulo_salpicaduras'] if lines else [])
    cb = dict(BLEND); cb.update({'titulo': 'svg:src-over'})
    C = Lienzo(cw_, ch_, corder, cb, seed=29)
    for n in ORDER:
        if n == 'papel':
            C.papel(); continue
        C.L[n][0], C.L[n][1] = crop_layer(L[n][0], L[n][1], x0, y0, w0, h0, (cw_, ch_))
    if lines:
        k = cw_ / w0
        tw = cw_ * tfrac
        # tamano de letra para que la linea mas larga mida tw
        fs = 100; f = ImageFont.truetype(FONT, fs)
        fs = int(fs * tw / f.getlength(max(lines, key=len))); f = ImageFont.truetype(FONT, fs)
        lh = fs * 1.02; th = lh * len(lines)
        tcx = (TITLE[0] - x0) * k; tcy = (TITLE[1] - y0) * k
        tcx = float(np.clip(tcx, tw / 2 + cw_ * 0.05, cw_ - tw / 2 - cw_ * 0.05))
        tcy = float(np.clip(tcy, th / 2 + ch_ * 0.07, ch_ - th / 2 - ch_ * 0.07))
        mk = Image.new('L', (cw_, ch_), 0); dr = ImageDraw.Draw(mk)
        for i, ln in enumerate(lines):
            lw = f.getlength(ln)
            off = (-0.12 if i == 0 else 0.12) * tw * 0.5      # escalonado: la segunda linea baja a la derecha
            dr.text((tcx - lw / 2 + off, tcy - th / 2 + i * lh), ln, font=f, fill=255)
        m = np.asarray(mk, np.float32) / 255
        cbb = (0, 0, cw_, ch_)
        sw = max(1.0, fs / 40)
        # lavado de papel bajo el titulo: aclara lo que hay detras para que se lea siempre
        back = smooth(blur(m, fs * 0.45), 0.02, 0.18)
        C.L['titulo_halo'] = [np.ones((ch_, cw_, 3), np.float32) * hexc('#fffaf0'), np.zeros((ch_, cw_), np.float32)]
        if cw_ >= 700: C.halo('titulo_halo', cbb, np.clip(blur(m, sw * 3) * 3, 0, 1), seed=7, amt=0.5 if cw_ >= 700 else 0.3, spread=fs * (0.35 if cw_ >= 700 else 0.18),
               colors=['#f6d24a', '#9ed9c8', '#f7b6c2'], inside=0.0)
        rgb, al, _ = C.wash(cbb, m, hexc('#5a3220'), opacity=0.95, warp=sw * 0.6, soft=0.6, edge=0.9, rim=sw, gran=0.05, var=0.25, bloom=0.0)
        C.over('titulo', 0, 0, rgb, np.clip(al * 1.2, 0, 1))
        if cw_ >= 700:
            ys_, xs_ = np.nonzero(m > 0.5); bot = ys_.max()
            pick = [(float(xs_[i]), float(ys_[i])) for i in np.random.default_rng(3).choice(len(xs_), 40) if ys_[i] > bot - fs * 0.15][:4]
            C.drips('titulo_salpicaduras', pick, 5, colors=['#f6d24a', '#9ed9c8', '#f7b6c2'], length=(fs * 0.25, fs * 0.6), width=(sw * 0.8, sw * 1.4), alpha=0.5)
            C.splat('titulo_salpicaduras', tcx + tw * 0.45, tcy - th * 0.35, fs * 0.6, 18, 9, size=(sw * 0.6, sw * 2.2), alpha=0.6)
        # el lavado de papel va en titulo_halo como src-over suave
        C.blend['titulo_halo'] = 'svg:multiply'
        pap = back * 0.55
        rgbp, ap = C.L['titulo_halo']
        C.L['papel_titulo'] = [np.ones((ch_, cw_, 3), np.float32) * hexc(PAPEL), pap]
        C.order = ORDER + ['papel_titulo', 'titulo_halo', 'titulo', 'titulo_salpicaduras']
        C.blend['papel_titulo'] = 'svg:src-over'
    pv = C.compose()
    pv.save(f'{OUT}/{name}.png')
    C.export_ora(f'{OUT}/{name}.ora', name, pv)
    meta[name] = dict(tamano=[cw_, ch_], recorte_maestro=[x0, y0, w0, h0], titulo=' / '.join(lines) or None)
    tick(name)
json.dump(meta, open(f'{OUT}/capsulas.json', 'w'), ensure_ascii=False, indent=1)
tick('listo')
