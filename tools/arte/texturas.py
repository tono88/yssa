"""Texturas pintadas en mosaico para la vista 3D (pedido del PM para el prototipo).
Truco para que repitan sin costura: el ruido del lienzo es periodico (periodo T) y se pinta en un lienzo
de 3T x 3T; cada pincelada se repite en las copias desplazadas que tocan el bloque central, y el bloque
central es la textura. Como el ruido es el mismo en todas las copias, las orillas casan exactamente.
Uso: python3 texturas.py <carpeta_salida>
Salida: <nombre>_1024.png y _512.png (color, opaco), <nombre>_mosaico.jpg (2x2 para revisar costuras).
"""
import sys, os, math
import numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import estilo
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL, PAPEL

OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
T = 1024

class Mosaico(Lienzo):
    """lienzo de 3T con ruido de periodo T"""
    def vnoise(self, scale, seed):
        n = max(2, int(round(T / scale)))
        g = np.random.default_rng(seed).random((n, n)).astype(np.float32)
        big = np.tile(g, (5, 5))
        im = Image.fromarray((big * 255).astype(np.uint8)).resize((5 * T, 5 * T), Image.BICUBIC)
        a = np.asarray(im, np.float32)[T:4 * T, T:4 * T] / 255.0
        return a[:self.H, :self.W]

def wrap_blur(a, r):
    """desenfoque que respeta el mosaico (lo usa el papel)"""
    big = np.tile(a, (3, 3)); return blur(big, r)[T:2 * T, T:2 * T]

def nuevo(order, seed, blend=None):
    LZ = Mosaico(3 * T, 3 * T, order, blend or {'papel': 'svg:src-over'}, seed=seed)
    return LZ

def copies(pts, ext, fullx=False):
    """desplazamientos (dx, dy) en los que la forma toca el bloque central"""
    xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
    out = []
    for dx in ((0,) if fullx else (0, T, 2 * T)):
        for dy in (0, T, 2 * T):
            if (fullx or (min(xs) + dx - ext < 2 * T and max(xs) + dx + ext > T)) and min(ys) + dy - ext < 2 * T and max(ys) + dy + ext > T:
                out.append((dx, dy))
    return out

def P(LZ, layer, kind, data, col, ext=20, ink=0.0, inkw=1.0, fullx=False, **kw):
    """fullx: la forma ya cubre todo el ancho del lienzo de 3T con un trazo periodico; solo se copia en y"""
    """pinta una forma (en coordenadas de la textura, 0..T) en todas las copias necesarias"""
    d = dict(opacity=0.55, warp=3, soft=1.2, edge=0.85, rim=2.5, gran=0.08, var=0.25, reserve=0.0, bloom=0.3); d.update(kw)
    if kind == 'e': c, rx, ry, rot = data; pts = [(c[0] - rx, c[1] - ry), (c[0] + rx, c[1] + ry)]
    elif kind == 'l': pts, w = data
    else: pts = data
    for dx, dy in copies(pts, ext + 40, fullx):
        q = [(x + dx, y + dy) for x, y in pts]
        bb = LZ.bbox(q, ext)
        if bb is None: continue
        if kind == 'e': m = LZ.ell(bb, (c[0] + dx, c[1] + dy), rx, ry, rot)
        elif kind == 'l':
            m = np.zeros((bb[3], bb[2]), np.float32)
            for a, b in zip(q[:-1], q[1:]): m = np.maximum(m, LZ.cap(bb, a, b, w))
        else: m = LZ.poly(bb, q)
        rgb, al, _ = LZ.wash(bb, m, hexc(col), **d)
        LZ.over(layer, bb[0], bb[1], rgb, al)
        if ink: LZ.contour('tinta', bb, m, alpha=ink, width=inkw, broken=0.2)

def full(LZ, layer, col, **kw):
    """aguada pareja de fondo en todo el lienzo (el ruido periodico la hace repetible)"""
    d = dict(opacity=0.5, warp=6, soft=3, edge=0.3, rim=6, gran=0.12, var=0.4, bloom=0.6); d.update(kw)
    m = np.ones((LZ.H, LZ.W), np.float32)
    rgb, al, _ = LZ.wash((0, 0, LZ.W, LZ.H), m, hexc(col), **d)
    LZ.over(layer, 0, 0, rgb, al)

def save(LZ, name):
    LZ.papel()
    img = LZ.compose().crop((T, T, 2 * T, 2 * T))
    img.save(f'{OUT}/{name}_1024.png')
    img.resize((512, 512), Image.LANCZOS).save(f'{OUT}/{name}_512.png')
    m = Image.new('RGB', (2 * T, 2 * T))
    for i in (0, 1):
        for j in (0, 1): m.paste(img, (i * T, j * T))
    m.resize((T, T), Image.LANCZOS).save(f'{OUT}/{name}_mosaico.jpg', quality=88)
    print(name, flush=True)

def walk(r, x, y, ang, n, step, turn):
    pts = [(x, y)]
    for _ in range(n):
        ang += r.normal(0, turn); x += step * math.cos(ang); y += step * math.sin(ang); pts.append((x, y))
    return pts

# ---------------- follaje de copa ----------------
def follaje():
    LZ = nuevo(['papel', 'fondo', 'hojas', 'luces', 'tinta'], 61)
    full(LZ, 'fondo', '#9cc46a', opacity=0.55)
    r = np.random.default_rng(1)
    cols = ['#4f7a3a', '#5f8a3e', '#6f9a3e', '#9cc46a', '#c6e07a', '#8fbf8a', '#3f6a4e']
    for _ in range(900):
        x, y = r.uniform(0, T), r.uniform(0, T); s = r.uniform(12, 34); a = r.uniform(0, math.pi)
        # sombra abajo, luz arriba: el color depende un poco de la altura dentro de cada racimo
        P(LZ, 'hojas', 'e', ((x, y), s, s * r.uniform(0.45, 0.7), a), r.choice(cols), ext=8, opacity=0.55, warp=2, soft=1, rim=2, bloom=0.2, reserve=0.3)
    for _ in range(160):
        x, y = r.uniform(0, T), r.uniform(0, T); s = r.uniform(5, 12)
        P(LZ, 'luces', 'e', ((x, y), s, s * 0.7, r.uniform(0, 3)), r.choice(['#f6d24a', '#c6e07a', '#9ed9c8']), ext=6, opacity=0.6, warp=1, soft=0.8, bloom=0)
    for _ in range(40):
        x, y = r.uniform(0, T), r.uniform(0, T)
        P(LZ, 'hojas', 'l', (walk(r, x, y, r.uniform(0, 6.3), 4, 22, 0.3), 2.2), '#6e4128', ext=8, opacity=0.35, bloom=0)
    save(LZ, 'follaje')

# ---------------- corteza y corteza con bandas ----------------
def corteza(bandas):
    LZ = nuevo(['papel', 'fondo', 'vetas', 'bandas', 'tinta'], 62 + bandas)
    full(LZ, 'fondo', '#b08a62', opacity=0.6)
    r = np.random.default_rng(2)
    for _ in range(170):   # surcos verticales que se abren y se juntan
        x, y = r.uniform(0, T), r.uniform(0, T)
        pts = walk(r, x, y, math.pi / 2 + r.normal(0, 0.05), 8, r.uniform(30, 60), 0.08)
        P(LZ, 'vetas', 'l', (pts, r.uniform(2, 6)), r.choice(['#7a5238', '#8f6446', '#6e4128', '#c49a72']), ext=10, opacity=r.uniform(0.3, 0.6), bloom=0.1, warp=2)
    for _ in range(60):    # placas claras de la corteza
        x, y = r.uniform(0, T), r.uniform(0, T)
        P(LZ, 'vetas', 'e', ((x, y), r.uniform(10, 22), r.uniform(40, 90), r.normal(0, 0.05)), '#d7b48a', ext=10, opacity=0.4, reserve=0.6)
    if bandas:   # bufandas y ropa: bandas horizontales de color que dan la vuelta al tronco (repiten en u y en v)
        y = 60
        for col, h in [('#d0705e', 150), ('#4f93c2', 90), ('#e6b05a', 120), ('#9a6ab0', 70)]:
            top = [(x, y + 10 * math.sin(2 * math.pi * x / T * 2) + 6 * math.sin(2 * math.pi * x / T * 5)) for x in np.linspace(-40, 3 * T + 40, 90)]
            bot = [(x, yy + h) for x, yy in reversed(top)]
            P(LZ, 'bandas', 'p', top + bot, col, ext=16, ink=0.6, fullx=True, opacity=0.72, reserve=0.0, bloom=0.5)
            for k in range(int(T / 64)):   # pliegues y rayas del tejido
                x = k * 64 + r.uniform(0, 30)
                P(LZ, 'bandas', 'l', ([(x, y + 8), (x + r.uniform(-10, 10), y + h - 8)], 2), mix(col, '#2a1810', 0.35), ext=6, opacity=0.4, bloom=0)
            y += h + r.uniform(60, 110)
    save(LZ, 'corteza_bandas' if bandas else 'corteza')

# ---------------- roca de los asientos ----------------
def roca():
    LZ = nuevo(['papel', 'fondo', 'manchas', 'poros', 'tinta'], 64)
    full(LZ, 'fondo', '#b9b3a6', opacity=0.55, var=0.5)
    r = np.random.default_rng(3)
    for _ in range(70):
        x, y = r.uniform(0, T), r.uniform(0, T); s = r.uniform(50, 160)
        P(LZ, 'manchas', 'e', ((x, y), s, s * r.uniform(0.5, 0.9), r.uniform(0, 3)), r.choice(['#a99f90', '#c9bfae', '#b7a9b0', '#d8cdb8', '#b7a99a']), ext=30, opacity=0.22, warp=8, soft=3, bloom=0.7, reserve=0.5)
    for _ in range(260):
        x, y = r.uniform(0, T), r.uniform(0, T); s = r.uniform(3, 14)
        P(LZ, 'poros', 'e', ((x, y), s, s * r.uniform(0.6, 1), r.uniform(0, 3)), r.choice(['#8a8070', '#9d93a8', '#7a7064']), ext=6, opacity=0.55, warp=1, soft=0.8, bloom=0, ink=0.25)
    for _ in range(10):    # grietas finas de tinta
        x, y = r.uniform(0, T), r.uniform(0, T)
        P(LZ, 'poros', 'l', (walk(r, x, y, r.uniform(0, 6.3), 9, 24, 0.5), 1.4), SEPIA, ext=6, opacity=0.45, bloom=0, edge=0.3)
    save(LZ, 'roca')

# ---------------- madera con vetas: mesa (tablones finos) y suelo (tablones anchos) ----------------
def madera(nombre, base, tablas, vcols):
    LZ = nuevo(['papel', 'fondo', 'vetas', 'juntas', 'tinta'], 65 + tablas)
    full(LZ, 'fondo', base, opacity=0.5)
    r = np.random.default_rng(4 + tablas)
    hb = T / tablas
    for k in range(tablas):
        y0 = k * hb
        tono = r.uniform(-0.12, 0.12)
        P(LZ, 'fondo', 'p', [(-40, y0 + 4), (3 * T + 40, y0 + 4), (3 * T + 40, y0 + hb - 4), (-40, y0 + hb - 4)], mix(base, '#6e4128' if tono > 0 else '#ffffff', abs(tono)), ext=10, fullx=True, opacity=0.3, warp=4, bloom=0.5)
        for _ in range(int(hb / 7)):   # vetas: ondas con periodo T a lo largo de x
            y = y0 + r.uniform(6, hb - 6); amp = r.uniform(2, 9); f = r.choice([1, 2, 3]); ph = r.uniform(0, 6.3)
            pts = [(x, y + amp * math.sin(2 * math.pi * f * x / T + ph)) for x in np.linspace(-40, 3 * T + 40, 120)]
            P(LZ, 'vetas', 'l', (pts, r.uniform(0.9, 2.2)), r.choice(vcols), ext=6, fullx=True, opacity=r.uniform(0.15, 0.35), bloom=0, edge=0.4, warp=1.5)
        for _ in range(r.integers(0, 2)):   # nudo
            x = r.uniform(0, T); y = y0 + hb * r.uniform(0.3, 0.7)
            P(LZ, 'vetas', 'e', ((x, y), r.uniform(14, 26), r.uniform(8, 14), 0), '#8a5a3a', ext=10, opacity=0.5, ink=0.4)
        # junta entre tablones
        P(LZ, 'juntas', 'l', ([(-40, y0), (3 * T + 40, y0)], 2.5), '#6e4128', ext=6, fullx=True, opacity=0.6, bloom=0, edge=0.6)
        xj = r.uniform(0, T)   # testa: un corte por tablon
        P(LZ, 'juntas', 'l', ([(xj, y0 + 3), (xj, y0 + hb - 3)], 2), '#6e4128', ext=6, opacity=0.5, bloom=0)
    save(LZ, nombre)

# ---------------- grano de papel para el postproceso ----------------
def papel():
    LZ = Mosaico(T, T, ['papel'], {'papel': 'svg:src-over'}, seed=66)
    g = LZ.GRAIN; emb = g - wrap_blur(g, 2)
    fib = np.zeros((T, T), np.float32); r = np.random.default_rng(6)
    for _ in range(900):   # fibras
        x, y = r.uniform(0, T), r.uniform(0, T); a = r.uniform(0, math.pi); L = r.uniform(6, 26)
        for t in np.linspace(0, 1, int(L)):
            fib[int(y + t * L * math.sin(a)) % T, int(x + t * L * math.cos(a)) % T] += 1
    fib = wrap_blur(fib, 0.7)
    v = 0.93 + 1.4 * emb + 0.03 * (LZ.N_LOW - 0.5) - 0.05 * np.clip(fib, 0, 1)
    v = np.clip(v, 0, 1)
    img = Image.fromarray((v * 255).astype(np.uint8), 'L')
    img.save(f'{OUT}/papel_grano_1024.png'); img.resize((512, 512), Image.LANCZOS).save(f'{OUT}/papel_grano_512.png')
    m = Image.new('L', (2 * T, 2 * T))
    for i in (0, 1):
        for j in (0, 1): m.paste(img, (i * T, j * T))
    m.resize((T, T), Image.LANCZOS).save(f'{OUT}/papel_grano_mosaico.jpg', quality=88)
    print('papel_grano', flush=True)

which = sys.argv[2:] or ['follaje', 'corteza', 'corteza_bandas', 'roca', 'madera_mesa', 'madera_suelo', 'papel']
for w in which:
    if w == 'follaje': follaje()
    elif w == 'corteza': corteza(False)
    elif w == 'corteza_bandas': corteza(True)
    elif w == 'roca': roca()
    elif w == 'madera_mesa': madera('madera_mesa', '#e8c48e', 6, ['#c99a62', '#b9844e', '#d7ab72'])
    elif w == 'madera_suelo': madera('madera_suelo', '#c99a62', 4, ['#8a5a3a', '#9a6a44', '#b9844e'])
    elif w == 'papel': papel()
