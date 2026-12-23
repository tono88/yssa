"""Tres propuestas de logotipo en acuarela para «¿Y si fuéramos árboles?» (pedido del PM, para que Ana elija).
Letra a mano: cada letra se pinta suelta, con giro, salto de linea base y tamano un poco distintos,
relleno de aguada con flores, contorno sepia, halo pastel y goteos.
A «Copa»: dos lineas escalonadas; detras de «árboles» una copa vista desde arriba.
B «Anillos»: tres lineas centradas dentro de los anillos de un tronco cortado.
C «Raíz»: una linea en versalitas sobre una raya de suelo de la que cuelgan raices.
Cada una tiene version en una linea para la capsula pequena (462x174).
Fuentes base OFL (Caveat, Kalam, Amatic SC) en tools/arte/fuentes/; el trazo final se deforma a mano.
Uso: python3 logotipo.py <carpeta_fuentes> <carpeta_salida> [<keyart_maestro.png> <capsulas.json>]
"""
import sys, os, math, json
import numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL, PAPEL

FD, OUT = sys.argv[1], sys.argv[2]; os.makedirs(OUT, exist_ok=True)
ORDER = ['papel', 'adorno', 'halo', 'relleno', 'tinta', 'salpicaduras']
BLEND = {'papel': 'svg:src-over'}

def font(name, size, weight=None):
    f = ImageFont.truetype(os.path.join(FD, name), size)
    if weight:
        try: f.set_variation_by_axes([weight])
        except Exception: pass
    return f

def glyph_masks(LZ, text, f, x, y, seed, jitter=1.0):
    """pinta letra por letra con temblor de mano; devuelve [(mascara, bbox)] y el ancho"""
    r = np.random.default_rng(seed); out = []; drift = 0.0
    for i, ch in enumerate(text):
        adv = f.getlength(ch)
        cx = x + f.getlength(text[:i]) + drift          # posicion con el espaciado real de la fuente
        if ch == ' ': continue
        s = f.size; pad = int(s * 0.6)
        im = Image.new('L', (int(adv + 2 * pad), int(s * 1.6 + 2 * pad)), 0)
        ImageDraw.Draw(im).text((pad, pad), ch, font=f, fill=255)
        rot = r.normal(0, 2.5 * jitter); sc = 1 + r.normal(0, 0.035 * jitter)
        im = im.rotate(rot, resample=Image.BICUBIC, center=(pad + adv / 2, pad + s * 0.7))
        if abs(sc - 1) > 1e-3: im = im.resize((int(im.width * sc), int(im.height * sc)), Image.BICUBIC)
        dy = r.normal(0, 0.035 * s * jitter)
        x0 = int(cx - pad - (pad + adv / 2) * (sc - 1)); y0 = int(y - pad + dy - (pad + s * 0.7) * (sc - 1))   # escala desde el centro
        m = np.zeros((LZ.H, LZ.W), np.float32)
        a = np.asarray(im, np.float32) / 255
        xs, ys = max(0, x0), max(0, y0); xe, ye = min(LZ.W, x0 + a.shape[1]), min(LZ.H, y0 + a.shape[0])
        m[ys:ye, xs:xe] = a[ys - y0:ye - y0, xs - x0:xe - x0]
        out.append(m); drift += r.normal(0, 0.012 * jitter) * f.size
    return out, f.getlength(text) + drift

def measure(text, f): return f.getlength(text)

def ink_word(LZ, masks, cols, seed, halo=True, halo_cols=None, sw=1.0):
    """relleno de aguada (color que pasa de una letra a otra), contorno sepia y halo"""
    full = (0, 0, LZ.W, LZ.H)
    r = np.random.default_rng(seed)
    allm = np.zeros((LZ.H, LZ.W), np.float32)
    for i, m in enumerate(masks):
        ys, xs = np.nonzero(m > 0.02)
        if len(xs) == 0: continue
        bb = (max(0, xs.min() - 20), max(0, ys.min() - 20), 0, 0)
        bb = (bb[0], bb[1], min(LZ.W, xs.max() + 20) - bb[0], min(LZ.H, ys.max() + 20) - bb[1])
        mm = m[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]]
        t = i / max(1, len(masks) - 1)
        u = t * (len(cols) - 1); j = int(min(u, len(cols) - 2)) if len(cols) > 1 else 0
        c = cols[j] if len(cols) == 1 else np.asarray(cols[j]) * (1 - (u - j)) + np.asarray(cols[j + 1]) * (u - j)
        c = np.asarray(c) * (1 + r.normal(0, 0.05))
        rgb, al, _ = LZ.wash(bb, mm, np.clip(c, 0, 1), opacity=0.9, warp=1.2 * sw, soft=0.7, edge=1.0, rim=2.2 * sw, gran=0.06, var=0.35, bloom=0.35, reserve=0.25)
        LZ.over('relleno', bb[0], bb[1], rgb, al)
        LZ.contour('tinta', bb, mm, alpha=0.75, width=1.1 * sw, broken=0.12)
        allm = np.maximum(allm, m)
    if halo:
        ys, xs = np.nonzero(allm > 0.02)
        pad = int(60 * sw)
        bb = (max(0, xs.min() - pad), max(0, ys.min() - pad), 0, 0)
        bb = (bb[0], bb[1], min(LZ.W, xs.max() + pad) - bb[0], min(LZ.H, ys.max() + pad) - bb[1])
        mm = blur(allm[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]], 2 * sw)
        LZ.halo('halo', bb, np.clip(mm * 2, 0, 1), seed=seed, amt=0.45, spread=22 * sw, colors=halo_cols, inside=0.0)
    return allm

def drips_under(LZ, m, n, seed, sw, cols):
    ys, xs = np.nonzero(m > 0.5)
    if len(xs) == 0: return
    r = np.random.default_rng(seed); bot = {}
    for x, y in zip(xs, ys): bot[x] = max(bot.get(x, 0), y)
    keys = sorted(bot); pts = []
    for _ in range(n * 6):
        x = keys[r.integers(0, len(keys))]
        if bot[x] > np.percentile(list(bot.values()), 60): pts.append((float(x), float(bot[x]) - 2))
        if len(pts) >= n: break
    LZ.drips('salpicaduras', pts, seed, colors=cols, length=(18 * sw, 60 * sw), width=(1.4 * sw, 2.6 * sw), alpha=0.55)

def export(LZ, name, crop=True):
    """PNG transparente reconstruido exacto sobre blanco, mas vista previa sobre papel"""
    LZ.papel()
    prev = LZ.compose()
    pa = LZ.L['papel'][1].copy(); LZ.L['papel'][1][:] = 0
    LZ.L['papel'][0][:] = 1
    comp = np.asarray(LZ.compose(), np.float32) / 255
    a = np.zeros((LZ.H, LZ.W), np.float32)
    for n in ORDER[1:]: a = 1 - (1 - a) * (1 - LZ.L[n][1])
    a = np.clip(a, 0, 1)
    rgb = np.where(a[..., None] > 1e-3, (comp - (1 - a[..., None])) / np.maximum(a[..., None], 1e-3), 1)
    rgba = np.dstack([np.clip(rgb, 0, 1), a])
    ys, xs = np.nonzero(a > 0.01)
    box = (max(0, xs.min() - 20), max(0, ys.min() - 20), min(LZ.W, xs.max() + 21), min(LZ.H, ys.max() + 21)) if crop else (0, 0, LZ.W, LZ.H)
    Image.fromarray((rgba * 255 + 0.5).astype(np.uint8), 'RGBA').crop(box).save(f'{OUT}/{name}.png')
    prev.crop(box).save(f'{OUT}/{name}_papel.jpg', quality=90)
    LZ.L['papel'][1][:] = pa; LZ.papel()
    LZ.export_ora(f'{OUT}/{name}.ora', name, prev)
    print(name, flush=True)

GREEN = [hexc('#4f7a3a'), hexc('#6f9a3e'), hexc('#9cc46a'), hexc('#c49a3a')]
WARM = [hexc('#6e4128'), hexc('#8a4f3a'), hexc('#b0603e')]
BLUE = [hexc('#4f6a9a'), hexc('#4f93a2'), hexc('#6f9a3e')]

# ---------------- A «Copa» ----------------
def logo_A(oneline=False):
    W, H = (3000, 700) if oneline else (2400, 1300)
    LZ = Lienzo(W, H, ORDER, BLEND, seed=41)
    f1 = font('Caveat.ttf', 230 if oneline else 300, 700); f2 = font('Caveat.ttf', 230 if oneline else 430, 700)
    sw = (230 if oneline else 330) / 230
    if oneline:
        w1 = measure('¿Y si fuéramos ', f1); w2 = measure('árboles?', f2); x = (W - w1 - w2) / 2; y = 170
        cxy = (x + w1 + w2 * 0.45, y + 170); crx, cry = w2 * 0.62, 250
    else:
        w1 = measure('¿Y si fuéramos', f1); w2 = measure('árboles?', f2)
        x = 140; y = 110; x2 = W - w2 - 140; y2 = 470
        cxy = (x2 + w2 * 0.5, y2 + 270); crx, cry = w2 * 0.6, 330
    # copa vista desde arriba detras de «árboles»
    bb = (0, 0, W, H); r = np.random.default_rng(3)
    cm = LZ.ell(bb, cxy, crx * 0.8, cry * 0.75)
    for _ in range(14):
        a = r.uniform(0, 2 * math.pi)
        cm = np.maximum(cm, LZ.ell(bb, (cxy[0] + crx * 0.7 * math.cos(a), cxy[1] + cry * 0.7 * math.sin(a)), crx * 0.28, cry * 0.32))
    rgb, al, _ = LZ.wash(bb, cm, hexc('#c6e07a'), opacity=0.45, warp=10, soft=4, edge=1.0, rim=6, gran=0.05, var=0.35, bloom=0.7, reserve=0.5)
    LZ.over('adorno', 0, 0, rgb, al)
    LZ.halo('adorno', bb, cm, seed=5, amt=0.3, spread=40, colors=['#9ed9c8', '#f6d24a', '#c6e07a'], inside=0.1)
    if oneline:
        m1, _ = glyph_masks(LZ, '¿Y si fuéramos ', f1, x, y, 11)
        m2, _ = glyph_masks(LZ, 'árboles?', f2, x + w1, y, 12)
    else:
        m1, _ = glyph_masks(LZ, '¿Y si fuéramos', f1, x, y, 11)
        m2, _ = glyph_masks(LZ, 'árboles?', f2, x2, y2, 12)
    a1 = ink_word(LZ, m1, WARM, 21, halo_cols=['#f7b6c2', '#f4a27a', '#f6d24a'], sw=sw)
    a2 = ink_word(LZ, m2, GREEN, 22, halo_cols=['#c6e07a', '#9ed9c8', '#f6d24a'], sw=sw)
    drips_under(LZ, a2, 5, 31, sw, ['#c6e07a', '#9ed9c8', '#f6d24a'])
    LZ.splat('salpicaduras', cxy[0] + crx * 0.9, cxy[1] - cry * 0.8, 120 * sw, 26, 7, size=(2 * sw, 7 * sw), alpha=0.6)
    export(LZ, 'A_copa_linea' if oneline else 'A_copa')

# ---------------- B «Anillos» ----------------
def logo_B(oneline=False):
    if oneline:
        W, H = 3000, 700; LZ = Lienzo(W, H, ORDER, BLEND, seed=42)
        f = font('Kalam-Bold.ttf', 220); t = '¿Y si fuéramos árboles?'
        w = measure(t, f); x = (W - w) / 2; y = 150
        # anillo pequeno haciendo de punto: tres anillos en el centro de la o
        c = (x + w + 190, y + 190)
    else:
        W, H = 2000, 2000; LZ = Lienzo(W, H, ORDER, BLEND, seed=42)
        c = (W / 2, H / 2)
    bb = (0, 0, W, H)
    R0 = 120 if oneline else 900
    disc = LZ.ell(bb, c, R0, R0 * 0.95)
    rgb, al, _ = LZ.wash(bb, disc, hexc('#e8c48e'), opacity=0.35, warp=8, soft=4, edge=1.0, rim=8, gran=0.08, var=0.3, bloom=0.6, reserve=0.4)
    LZ.over('adorno', 0, 0, rgb, al)
    rr = np.random.default_rng(9)
    k = 0; rad = R0
    while rad > R0 * 0.12:
        ring = np.clip(LZ.ell(bb, (c[0] + rr.normal(0, 4), c[1] + rr.normal(0, 4)), rad, rad * 0.95 * rr.uniform(0.98, 1.02)), 0, 1)
        LZ.contour('adorno', bb, ring, color=SEPIA, alpha=0.35 if k else 0.7, width=1.2 if k else 1.8, broken=0.25)
        if k in (2, 5, 8):  # bandas de color, como las bufandas de los troncos
            band = np.clip(ring - LZ.ell(bb, c, rad * 0.93, rad * 0.88), 0, 1)
            rgb, al, _ = LZ.wash(bb, band, hexc(['#d0705e', '#4f93c2', '#e6b05a'][k // 3]), opacity=0.5, warp=4, soft=2, edge=0.9, rim=3, bloom=0.4)
            LZ.over('adorno', 0, 0, rgb, al)
        rad *= rr.uniform(0.84, 0.9); k += 1
    LZ.halo('adorno', bb, disc, seed=8, amt=0.3, spread=50 if not oneline else 14, colors=['#f6d24a', '#9ed9c8', '#f7b6c2'], inside=0.05)
    if oneline:
        m, _ = glyph_masks(LZ, t, f, x, y, 13)
        al_ = ink_word(LZ, m, BLUE[:2] + WARM[:1] + GREEN[:2], 23, halo_cols=['#8fc7e8', '#9ed9c8', '#c6e07a'], sw=1.0)
    else:
        lines = [('¿Y si', 250), ('fuéramos', 290), ('árboles?', 340)]
        yy = c[1] - 560; allm = []
        for i, (t, s) in enumerate(lines):
            f = font('Kalam-Bold.ttf', s); w = measure(t, f)
            m, _ = glyph_masks(LZ, t, f, c[0] - w / 2, yy, 13 + i); allm += m
            yy += s * 1.08
        al_ = ink_word(LZ, allm, [hexc('#4f6a9a'), hexc('#4f93a2'), hexc('#6e4128'), hexc('#6f9a3e'), hexc('#4f7a3a')], 23,
                       halo_cols=['#8fc7e8', '#9ed9c8', '#c6e07a'], sw=1.3)
        drips_under(LZ, al_, 5, 32, 1.3, ['#8fc7e8', '#c6e07a'])
        LZ.splat('salpicaduras', c[0] + 760, c[1] - 700, 140, 26, 8, size=(2.5, 8), alpha=0.6)
    export(LZ, 'B_anillos_linea' if oneline else 'B_anillos')

# ---------------- C «Raíz» ----------------
def logo_C(oneline=True):
    W, H = (3200, 900) if oneline else (2200, 1400)
    LZ = Lienzo(W, H, ORDER, BLEND, seed=43)
    f = font('AmaticSC-Bold.ttf', 330 if oneline else 380)
    if oneline:
        rows = [('¿Y SI FUÉRAMOS ÁRBOLES?', 120)]
    else:
        rows = [('¿Y SI FUÉRAMOS', 120), ('ÁRBOLES?', 560)]
    allm = []; ground = []
    for i, (t, y) in enumerate(rows):
        w = measure(t, f); x = (W - w) / 2
        m, _ = glyph_masks(LZ, t, f, x, y, 14 + i, jitter=0.8); allm += m
        ground.append((x - 60, x + w + 60, y + f.getbbox(t)[3] + 14))
    al_ = ink_word(LZ, allm, [hexc('#6e4128'), hexc('#8a6a3a'), hexc('#6f9a3e'), hexc('#4f7a3a')], 24,
                   halo_cols=['#f6d24a', '#c6e07a', '#f4a27a'], sw=1.4)
    # raya de suelo bajo la ultima linea y raices que cuelgan (el Valle mira desde abajo)
    x0, x1, gy = ground[-1]
    pts = [(x, gy + 6 * math.sin(x / 90) + 3 * math.sin(x / 23)) for x in np.linspace(x0, x1, 60)]
    bb = LZ.bbox(pts, 30); m = np.zeros((bb[3], bb[2]), np.float32)
    for a, b in zip(pts[:-1], pts[1:]): m = np.maximum(m, LZ.cap(bb, a, b, 7))
    rgb, al, _ = LZ.wash(bb, m, hexc('#8a6a3a'), opacity=0.75, warp=2, soft=1, edge=0.9, rim=2, bloom=0.3)
    LZ.over('adorno', bb[0], bb[1], rgb, al)
    r = np.random.default_rng(17)
    for _ in range(16):
        sx = r.uniform(x0 + 80, x1 - 80); sy = gy + 5; ang = math.pi / 2 + r.normal(0, 0.35); L = r.uniform(60, 190)
        path = [(sx, sy)]
        for k in range(6):
            ang += r.normal(0, 0.25); path.append((path[-1][0] + L / 6 * math.cos(ang), path[-1][1] + L / 6 * math.sin(ang)))
        bb = LZ.bbox(path, 16); m = np.zeros((bb[3], bb[2]), np.float32)
        for k, (a, b) in enumerate(zip(path[:-1], path[1:])): m = np.maximum(m, LZ.cap(bb, a, b, 4.5 * (1 - k / 7)))
        rgb, al, _ = LZ.wash(bb, m, hexc('#9a7258'), opacity=0.7, warp=1, soft=0.8, edge=0.9, rim=1.5, bloom=0.1)
        LZ.over('adorno', bb[0], bb[1], rgb, al)
        LZ.contour('tinta', bb, m, alpha=0.4, width=0.9, broken=0.2)
    # tres luces del Valle entre las raices
    for i in range(5):
        px, py = r.uniform(x0 + 100, x1 - 100), gy + r.uniform(60, 160)
        bb = LZ.bbox([(px - 40, py - 40), (px + 40, py + 40)], 4)
        LZ.over('halo', bb[0], bb[1], hexc('#f6d24a'), blur(LZ.ell(bb, (px, py), 18, 18), 8) * 0.5)
        LZ.over('relleno', bb[0], bb[1], hexc('#fff3b8'), blur(LZ.ell(bb, (px, py), 6, 6), 1) * 0.9)
    LZ.splat('salpicaduras', x1 - 40, rows[0][1] + 20, 130, 26, 9, size=(2.5, 8), alpha=0.6)
    export(LZ, 'C_raiz_linea' if oneline else 'C_raiz')

for fn in (logo_A, logo_B, logo_C):
    fn(False); fn(True)

# ---------------- pruebas sobre las capsulas ----------------
if len(sys.argv) > 4:
    master = Image.open(sys.argv[3]).convert('RGB'); caps = json.load(open(sys.argv[4]))
    sheet = Image.new('RGB', (920 * 3 + 40, 430 + 174 + 30), 'white')
    for j, base in enumerate(('A_copa', 'B_anillos', 'C_raiz')):
        for k, (cap, var, frac, pos) in enumerate([('capsula_cabecera', base, 0.46, (0.27, 0.36)), ('capsula_pequena', base + '_linea', 0.9, (0.5, 0.42))]):
            (cw, ch), (x0, y0, w0, h0) = caps[cap]['tamano'], caps[cap]['recorte_maestro']
            bg = master.crop((x0, y0, x0 + w0, y0 + h0)).resize((cw, ch), Image.LANCZOS).convert('RGBA')
            veil = Image.new('RGBA', (cw, ch), (253, 251, 246, 70)); bg.alpha_composite(veil)
            lg = Image.open(f'{OUT}/{var}.png')
            s = min(cw * frac / lg.width, ch * 0.8 / lg.height); lg = lg.resize((int(lg.width * s), int(lg.height * s)), Image.LANCZOS)
            px = int(np.clip(cw * pos[0] - lg.width / 2, 8, cw - lg.width - 8)); py = int(np.clip(ch * pos[1] - lg.height / 2, 6, ch - lg.height - 6))
            bg.alpha_composite(lg, (px, py))
            bg.convert('RGB').save(f'{OUT}/prueba_{cap}_{base}.png')
            sheet.paste(bg.convert('RGB'), (j * 940, 0 if k == 0 else 450))
    sheet.save(f'{OUT}/comparacion_logotipos.png')
    print('pruebas', flush=True)
