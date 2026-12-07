"""Hoja de exploracion: como ve el narrador a su propia gente cuando se atrasa (circulos 1, 2 y 3).
Regla de Ana: el narrador no cambia (mismo dibujo, misma escala); cambia su percepcion.
A «fantasmas»: estelas translucidas en acuarela muy aguada, siluetas que titilan, calidas.
B «insectos»: enjambre, luciernagas, vuelo nervioso alrededor de la luz.
Escena de prueba: Clara con Noa en la baranda del mirador, Ari con su cordel y un vecino que pasa.
Tambien: sprites de estela (opcion A) a 64 y 128 px para programacion.
Uso: python3 percepcion.py <carpeta_salida>
"""
import sys, os, math, json
import numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL

OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
src = open(os.path.join(HERE, 'sprites.py')).read().split('ANIMS = []')[0]
_argv = sys.argv; sys.argv = [sys.argv[0], '/tmp/_spr']; G = {'__file__': os.path.join(HERE, 'sprites.py')}
exec(compile(src, 'sprites_base', 'exec'), G); sys.argv = _argv
draw, CH, FEET = G['draw'], G['CH'], G['FEET']
CALIDO = hexc('#f6dcb0')

PW, PH = 820, 600
ORDER = ['papel', 'escena', 'luz', 'gente', 'narrador', 'tinta', 'rotulo']
BLEND = {'papel': 'svg:src-over', 'gente': 'svg:src-over', 'narrador': 'svg:src-over', 'rotulo': 'svg:src-over'}

def paste(LZ, layer, fr, x, y, sc=1.0, alpha=1.0, tint=None, tint_k=0.0, soft=0.0):
    """pega un cuadro RGBA (256) con los pies en (x, y)"""
    S = int(256 * sc)
    a = fr[..., 3:4]; pm = np.concatenate([fr[..., :3] * a, a], -1)
    im = Image.fromarray((pm * 255 + 0.5).astype(np.uint8), 'RGBA').resize((S, S), Image.LANCZOS)
    arr = np.asarray(im, np.float32) / 255; al = arr[..., 3]
    rgb = np.where(al[..., None] > 1e-3, arr[..., :3] / np.maximum(al[..., None], 1e-3), 1)
    if tint is not None: rgb = rgb * (1 - tint_k) + tint[None, None, :] * tint_k
    if soft: al = blur(al, soft)
    x0, y0 = int(x - S / 2), int(y - FEET * sc)
    xs, ys = max(0, x0), max(0, y0); xe, ye = min(LZ.W, x0 + S), min(LZ.H, y0 + S)
    if xe <= xs or ye <= ys: return
    LZ.over(layer, xs, ys, np.clip(rgb[ys - y0:ye - y0, xs - x0:xe - x0], 0, 1), np.clip(al[ys - y0:ye - y0, xs - x0:xe - x0] * alpha, 0, 1))

def glow(LZ, layer, x, y, r, col='#f6d24a', a=0.5):
    bb = LZ.bbox([(x - r * 2, y - r * 2), (x + r * 2, y + r * 2)], 4)
    if bb is None: return
    LZ.over(layer, bb[0], bb[1], hexc(col), blur(LZ.ell(bb, (x, y), r, r), r * 0.5) * a)

def bug(LZ, x, y, s, ang, a=1.0):
    """luciernaga: cuerpo con luz y dos alas de acuarela"""
    glow(LZ, 'luz', x, y, s * 3, a=0.45 * a)
    for sgn in (-1, 1):
        wx, wy = x + math.cos(ang + sgn * 1.9) * s * 1.4, y + math.sin(ang + sgn * 1.9) * s * 1.4
        bb = LZ.bbox([(wx - s * 2, wy - s * 2), (wx + s * 2, wy + s * 2)], 3)
        if bb is None: continue
        m = LZ.ell(bb, (wx, wy), s * 1.4, s * 0.7, ang + sgn * 1.9)
        rgb, al, _ = LZ.wash(bb, m, hexc('#cfe6f0'), opacity=0.45 * a, warp=0.6, soft=0.6, edge=0.9, rim=1, bloom=0)
        LZ.over('gente', bb[0], bb[1], rgb, al)
        LZ.contour('tinta', bb, m, alpha=0.35 * a, width=0.7, broken=0)
    bb = LZ.bbox([(x - s * 2, y - s * 2), (x + s * 2, y + s * 2)], 3)
    if bb is None: return
    m = LZ.ell(bb, (x, y), s * 0.9, s * 0.55, ang)
    LZ.over('gente', bb[0], bb[1], hexc('#fff3b8'), blur(m, 0.6) * a)
    LZ.contour('tinta', bb, m, color='#c08a30', alpha=0.6 * a, width=0.8, broken=0)

def fondo(LZ, lamp=False):
    LZ.papel()
    full = (0, 0, PW, PH)
    yy, xx = np.mgrid[0:PH, 0:PW].astype(np.float32)
    rgb, al, _ = LZ.wash(full, smooth(yy, 200, 260), hexc('#c9bfae'), opacity=0.35, warp=6, soft=3, edge=0.4, rim=6, bloom=0.5)
    LZ.over('escena', 0, 0, rgb, al)
    # baranda del mirador: dos largueros y postes
    for y0, h in ((196, 14), (232, 10)):
        bb = (0, y0 - 10, PW, h + 20); m = np.zeros((bb[3], bb[2]), np.float32); m[10:10 + h, 20:PW - 20] = 1
        rgb, al, _ = LZ.wash(bb, m, hexc('#9a7258'), opacity=0.65, warp=2, soft=1, edge=0.8, rim=2, bloom=0.2, reserve=0.4)
        LZ.over('escena', bb[0], bb[1], rgb, al); LZ.contour('tinta', bb, m, alpha=0.6, width=1, broken=0.1)
    for x in range(70, PW - 40, 150):
        bb = (x - 10, 180, 20, 80); m = np.zeros((80, 20), np.float32); m[8:74, 5:15] = 1
        rgb, al, _ = LZ.wash(bb, m, hexc('#8a6448'), opacity=0.7, warp=1, soft=0.8, edge=0.8, rim=1.5, bloom=0)
        LZ.over('escena', bb[0], bb[1], rgb, al); LZ.contour('tinta', bb, m, alpha=0.6, width=1, broken=0.1)
    # mas alla de la baranda: la llanura y una luz (farol del mirador)
    glow(LZ, 'luz', 640, 110, 26, a=0.55); glow(LZ, 'luz', 640, 110, 9, col='#fff3b8', a=0.9)
    bb = (632, 116, 16, 70); m = np.zeros((70, 16), np.float32); m[:, 6:10] = 1
    rgb, al, _ = LZ.wash(bb, m, hexc('#6e4128'), opacity=0.7, warp=0.5, soft=0.6, edge=0.6, rim=1, bloom=0)
    LZ.over('escena', bb[0], bb[1], rgb, al)

def narrador(LZ):   # siempre igual: de espaldas, abajo a la izquierda, mirando la escena
    paste(LZ, 'narrador', draw(CH['narrador'], 'arriba', idle=0).rgba(), 110, 590, 0.95)

POS = dict(clara=(330, 262), ari=(560, 380), vecino=(220, 420))
VEC = CH['joel']
FR = {
    'clara_q': draw(CH['clara'], 'abajo', gesto='saluda', g_frame=0).rgba(),
    'clara_q2': draw(CH['clara'], 'abajo', idle=1).rgba(),
    'ari': [draw(CH['ari'], 'abajo', gesto='estira_cordel', g_frame=i).rgba() for i in (0, 1)],
    'ari_c': [draw(CH['ari'], 'derecha', fase=f).rgba() for f in range(4)],
    'vec': [draw(VEC, 'derecha', fase=f).rgba() for f in range(4)],
}

def noa(LZ, x, y, a=1.0, tint_k=0.0):   # Noa en brazos: un bultito con cara
    bb = LZ.bbox([(x - 24, y - 24), (x + 24, y + 24)], 4)
    m = LZ.ell(bb, (x, y), 20, 15, 0.3)
    rgb, al, _ = LZ.wash(bb, m, hexc(mix('#f7b6c2', '#fffaf0', tint_k)), opacity=0.7 * a, warp=1, soft=0.8, edge=0.8, rim=1.5, bloom=0.2)
    LZ.over('gente', bb[0], bb[1], rgb, al)
    m2 = LZ.ell(bb, (x - 8, y - 6), 9, 9)
    rgb, al, _ = LZ.wash(bb, m2, hexc(mix('#f0c4a0', '#fffaf0', tint_k)), opacity=0.8 * a, warp=0.6, soft=0.6, edge=0.8, rim=1, bloom=0)
    LZ.over('gente', bb[0], bb[1], rgb, al)
    LZ.contour('tinta', bb, np.maximum(m, m2), alpha=0.5 * a, width=0.8, broken=0.1)

# ---------------- opcion A: fantasmas ----------------
def ghost_trail(LZ, frames, x, y, dx, n, a0, tk, soft, sc=0.62):
    """la misma persona en varias poses a la vez: la mas vieja mas aguada"""
    for i in range(n):
        t = i / max(1, n - 1)                       # 0 = pose mas vieja
        fr = frames[i % len(frames)]
        paste(LZ, 'gente', fr, x + dx * (i - n + 1), y, sc, alpha=a0 + (1 - a0) * t ** 1.5, tint=CALIDO, tint_k=tk * (1 - t) + 0.15, soft=soft * (1 - t) + 0.3)

def panel_A(c):
    LZ = Lienzo(PW, PH, ORDER, BLEND, seed=40 + c); fondo(LZ)
    cx, cy = POS['clara']; ax, ay = POS['ari']; vx, vy = POS['vecino']
    if c == 1:   # un poco rapidos: una pose de mas detras, apenas aguada
        ghost_trail(LZ, [FR['clara_q2'], FR['clara_q']], cx, cy, 10, 2, 0.35, 0.3, 1.5)
        ghost_trail(LZ, FR['ari'], ax, ay, 18, 2, 0.35, 0.3, 1.5)
        ghost_trail(LZ, FR['vec'], vx, vy, 40, 3, 0.3, 0.35, 2)
        noa(LZ, cx + 16, cy - 70)
    elif c == 2:  # tres o cuatro poses a la vez, cada una mas aguada
        ghost_trail(LZ, [FR['clara_q2'], FR['clara_q'], FR['clara_q2']], cx, cy, 14, 3, 0.16, 0.6, 3)
        ghost_trail(LZ, FR['ari_c'], ax, ay, 46, 4, 0.12, 0.65, 3.5)
        ghost_trail(LZ, FR['vec'], vx + 120, vy, 70, 4, 0.1, 0.7, 4)
        noa(LZ, cx + 16, cy - 70, a=0.7, tint_k=0.3)
    else:        # solo deja silueta quien se queda quieto mucho tiempo; lo demas es una estela calida
        paste(LZ, 'gente', FR['clara_q2'], cx, cy, 0.62, alpha=0.42, tint=CALIDO, tint_k=0.75, soft=2.5)
        noa(LZ, cx + 16, cy - 70, a=0.35, tint_k=0.7)
        for (x0, y0, x1, y1, w) in ((ax - 160, ay - 30, ax + 120, ay - 50, 18), (vx - 60, vy - 40, vx + 380, vy - 70, 22)):
            pts = [(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t + 10 * math.sin(t * 9)) for t in np.linspace(0, 1, 30)]
            bb = LZ.bbox(pts, w + 20); m = np.zeros((bb[3], bb[2]), np.float32)
            for p, q in zip(pts[:-1], pts[1:]): m = np.maximum(m, LZ.cap(bb, p, q, w))
            rgb, al, _ = LZ.wash(bb, blur(m, 6), hexc('#f4c98a'), opacity=0.35, warp=6, soft=4, edge=0.4, rim=6, bloom=0.8)
            LZ.over('gente', bb[0], bb[1], rgb, al)
    narrador(LZ)
    return LZ

# ---------------- opcion B: insectos ----------------
def panel_B(c):
    LZ = Lienzo(PW, PH, ORDER, BLEND, seed=60 + c); fondo(LZ)
    r = np.random.default_rng(c)
    cx, cy = POS['clara']; ax, ay = POS['ari']; vx, vy = POS['vecino']
    if c == 1:   # todavia personas, pero nerviosas: dobles cortados y rayitas de zumbido
        for name, fr, x, y in (('c', FR['clara_q2'], cx, cy), ('a', FR['ari'][0], ax, ay), ('v', FR['vec'][1], vx, vy)):
            for j in range(3):
                paste(LZ, 'gente', fr, x + r.normal(0, 4), y + r.normal(0, 3), 0.62, alpha=1.0 if j == 2 else 0.25)
            for j in range(6):
                a = r.uniform(0, 2 * math.pi); d = 70
                p = (x + d * math.cos(a) * 0.7, y - 80 + d * math.sin(a))
                bb = LZ.bbox([p, (p[0] + 8 * math.cos(a), p[1] + 8 * math.sin(a))], 4)
                if bb is None: continue
                LZ.over('tinta', bb[0], bb[1], hexc(SEPIA), LZ.cap(bb, p, (p[0] + 8 * math.cos(a), p[1] + 8 * math.sin(a)), 1.2) * 0.6)
        noa(LZ, cx + 16, cy - 70)
    elif c == 2:  # puntos que avanzan a tirones: luciernaga con rastro cortado
        for (x, y, dx, dy, n) in ((cx, cy - 60, 6, 0, 3), (ax - 140, ay - 60, 50, -6, 5), (vx - 40, vy - 60, 70, 4, 6)):
            for i in range(n):
                px, py = x + dx * i + r.normal(0, 4), y + dy * i + r.normal(0, 6)
                if i < n - 1:
                    q = (px + dx * 0.6, py + dy * 0.6)
                    bb = LZ.bbox([(px, py), q], 4)
                    if bb is None: continue
                    LZ.over('tinta', bb[0], bb[1], hexc(SEPIA), LZ.cap(bb, (px, py), q, 1.0) * 0.35)
                bug(LZ, px, py, 4 if i < n - 1 else 6, r.uniform(-0.4, 0.4), a=0.4 + 0.6 * i / max(1, n - 1))
        bug(LZ, cx + 18, cy - 76, 3, 0.3, a=0.9)   # Noa: la mas pequena, pegada
    else:        # una nube que tiembla alrededor de la luz del farol
        for i in range(70):
            a = r.uniform(0, 2 * math.pi); d = abs(r.normal(0, 55)) + 12
            bug(LZ, 640 + d * math.cos(a), 110 + d * math.sin(a) * 0.8, r.uniform(2, 4), a + 1.57, a=r.uniform(0.4, 1))
        for i in range(10):   # algunas se quedan donde estaba la baranda
            bug(LZ, cx + r.normal(0, 30), cy - 70 + r.normal(0, 20), 2.5, r.uniform(0, 3), a=0.6)
    narrador(LZ)
    return LZ

# ---------------- hoja ----------------
FONT = '/usr/share/fonts/truetype/freefont/FreeSerifItalic.ttf'
fT = ImageFont.truetype(FONT, 44); fS = ImageFont.truetype(FONT, 26); fN = ImageFont.truetype(FONT, 22)
M = 60; TOP = 150; LEFT = 290
sheet = Image.new('RGB', (LEFT + 3 * (PW + 20) + M, TOP + 2 * (PH + 70) + 170), '#fdfbf6')
d = ImageDraw.Draw(sheet)
d.text((M, 40), 'Cómo ve el narrador a su propia gente cuando se atrasa', font=fT, fill=(84, 52, 34))
d.text((M, 96), 'El narrador (abajo a la izquierda, de espaldas) es el mismo dibujo en los tres círculos. Lo que cambia es lo que mira.', font=fS, fill=(110, 70, 46))
NOTAS = {
    ('A', 1): 'Una pose de más detrás de cada uno, apenas aguada.',
    ('A', 2): 'La misma persona en tres o cuatro poses a la vez; cada una más aguada.',
    ('A', 3): 'Solo deja silueta quien se queda quieto: Clara con Noa. Los demás, una estela cálida.',
    ('B', 1): 'Todavía personas, pero nerviosas: dobles cortados y zumbido.',
    ('B', 2): 'Puntos de luz que avanzan a tirones, con alas.',
    ('B', 3): 'Una nube que tiembla alrededor del farol.',
}
for row, (opt, fn, titulo) in enumerate((('A', panel_A, 'A · Fantasmas'), ('B', panel_B, 'B · Insectos'))):
    y = TOP + row * (PH + 70)
    d.text((M, y + PH / 2 - 40), titulo, font=ImageFont.truetype(FONT, 30), fill=(84, 52, 34))
    for c in (1, 2, 3):
        LZ = fn(c); img = LZ.compose()
        x = LEFT + (c - 1) * (PW + 20)
        sheet.paste(img, (x, y))
        img.save(f'{OUT}/panel_{opt}_circulo{c}.png')
        d.text((x, y + PH + 8), f'Círculo {c}: ' + NOTAS[(opt, c)], font=fN, fill=(110, 70, 46))
        print(opt, c, flush=True)
d.text((M, sheet.height - 120), 'Recomendación: A (fantasmas). Mantiene la cara y el gesto de la familia hasta el círculo 3 y se lee como recuerdo, no como plaga.',
       font=fS, fill=(84, 52, 34))
d.text((M, sheet.height - 80), 'B funciona mejor como lectura de multitudes lejanas (aldeas, enjambres en las grietas): se puede usar para extraños y dejar A para los cercanos.',
       font=fS, fill=(110, 70, 46))
sheet.save(f'{OUT}/hoja_percepcion.png')
sheet.resize((sheet.width // 2, sheet.height // 2), Image.LANCZOS).save(f'{OUT}/hoja_percepcion_miniatura.jpg', quality=88)

def to_rgba(LZ, names):
    LZ.L['papel'][1][:] = 0; LZ.L['papel'][0][:] = 1
    comp = np.asarray(LZ.compose(), np.float32) / 255
    a = np.zeros((LZ.H, LZ.W), np.float32)
    for n in names: a = 1 - (1 - a) * (1 - LZ.L[n][1])
    rgb = np.where(a[..., None] > 1e-3, (comp - (1 - a[..., None])) / np.maximum(a[..., None], 1e-3), 1)
    return np.dstack([np.clip(rgb, 0, 1), np.clip(a, 0, 1)])


# ---------------- sprites de estela (A) ----------------
# celda de 384 x 256 de trabajo (la estela se extiende hacia atras): 192x128 y 96x64. Pies en (x=288, y=246) de trabajo.
CW, CHH = 384, 256
def cell(frames, n, dx, a0, tk, soft, flick):
    LZ = Lienzo(CW, CHH, ['papel', 'gente'], {'gente': 'svg:src-over'}, seed=5)
    r = np.random.default_rng(flick)
    for i in range(n):
        t = i / max(1, n - 1)
        fr = frames[i % len(frames)]
        al = (a0 + (1 - a0) * t ** 1.5) * (1 - 0.25 * r.random() * (1 - t))   # titilan las poses viejas
        paste(LZ, 'gente', fr, 288 + dx * (i - n + 1), 246, 1.0, alpha=al, tint=CALIDO, tint_k=tk * (1 - t) + 0.15, soft=soft * (1 - t) + 0.3)
    rgb, a = LZ.L['gente']
    return np.dstack([np.clip(rgb, 0, 1), np.clip(a, 0, 1)])
ANIM = []
for name, c in (('clara', CH['clara']), ('ari', CH['ari']), ('vecino', VEC)):
    walk = [draw(c, 'derecha', fase=f).rgba() for f in range(4)]
    for circ, (n, dx, a0, tk, soft) in ((1, (2, 30, 0.35, 0.3, 1.5)), (2, (4, 50, 0.12, 0.65, 3.5))):
        frames = [cell(walk[f:] + walk[:f], n, dx, a0, tk, soft, 10 * f + circ) for f in range(4)]
        ANIM.append((f'{name}_c{circ}_caminar_derecha', frames))
    quieto = [cell([draw(c, 'abajo', idle=i).rgba()], 1, 0, 1.0, 0.75, 2.5, i) for i in (0, 1)]
    for q in quieto: q[..., 3] *= 0.45
    ANIM.append((f'{name}_c3_quieto', quieto))
    print('estela', name, flush=True)
# grados de vinculo (canon del guion): la familia es siempre fantasma; el vinculo decide cuanto dura la estela y lo calida que es
CALIDEZ = {1: ('#efe6d6', 2, 0.25), 2: ('#f6dcb0', 3, 0.16), 3: ('#f9c98a', 4, 0.1)}   # tinte, poses, alfa de la pose mas vieja
for name, c in (('clara', CH['clara']), ('ari', CH['ari']), ('vecino', VEC)):
    walk = [draw(c, 'derecha', fase=f).rgba() for f in range(4)]
    for gr, (tinte, n, a0) in CALIDEZ.items():
        CAL = hexc(tinte)
        def cell_g(frames, flick):
            LZ = Lienzo(CW, CHH, ['papel', 'gente'], {'gente': 'svg:src-over'}, seed=5); rr = np.random.default_rng(flick)
            for i in range(n):
                t = i / max(1, n - 1); al = (a0 + (1 - a0) * t ** 1.5) * (1 - 0.25 * rr.random() * (1 - t))
                paste(LZ, 'gente', frames[i % len(frames)], 288 + 46 * (i - n + 1), 246, 1.0, alpha=al, tint=CAL, tint_k=(0.5 + 0.1 * gr) * (1 - t) + 0.12 * gr, soft=3 * (1 - t) + 0.3)
            rgb, a_ = LZ.L['gente']; return np.dstack([np.clip(rgb, 0, 1), np.clip(a_, 0, 1)])
        ANIM.append((f'{name}_c2_vinculo{gr}', [cell_g(walk[f:] + walk[:f], 50 + f) for f in range(4)]))
    # transicion fantasma -> enjambre (para personajes con nombre que pierden el vinculo): 3 cuadros, sin bucle
    quieto = draw(c, 'abajo', idle=0).rgba()
    tr = []
    for k_ in range(3):
        LZ = Lienzo(CW, CHH, ['papel', 'luz', 'gente', 'tinta'], {'papel': 'svg:src-over', 'gente': 'svg:src-over', 'luz': 'svg:src-over'}, seed=5)
        paste(LZ, 'gente', quieto, 288, 246, 1.0, alpha=[0.55, 0.28, 0.0][k_], tint=CALIDO, tint_k=0.7, soft=2.5 + k_)
        al = quieto[..., 3]; ys, xs = np.nonzero(al > 0.5); rr = np.random.default_rng(7)
        idx = rr.choice(len(xs), [6, 12, 14][k_])
        for j in idx:
            dx_, dy_ = (xs[j] - 128) * (1 + 0.5 * k_), (ys[j] - 160) * (1 + 0.15 * k_) - 28 * k_
            bug(LZ, 288 + dx_ + rr.normal(0, 3 * k_), 246 - FEET + 160 + dy_, [2.5, 3.2, 3.6][k_], rr.uniform(0, 3), a=[0.5, 0.8, 1.0][k_])
        tr.append(to_rgba(LZ, ['luz', 'gente', 'tinta']))
    ANIM.append((f'{name}_fantasma_a_enjambre', tr))

COLS = 4
for size_h in (128, 64):
    cw, chh = size_h * 3 // 2, size_h
    sheetS = Image.new('RGBA', (COLS * cw, len(ANIM) * chh), (0, 0, 0, 0)); meta = {}
    for row, (an, frames) in enumerate(ANIM):
        for col, fr in enumerate(frames):
            a = fr[..., 3:4]; pm = np.concatenate([fr[..., :3] * a, a], -1)
            im = Image.fromarray((pm * 255 + 0.5).astype(np.uint8), 'RGBA').resize((cw, chh), Image.LANCZOS)
            arr = np.asarray(im, np.float32) / 255; al = arr[..., 3:4]
            rgb = np.where(al > 1e-3, arr[..., :3] / np.maximum(al, 1e-3), 0)
            sheetS.paste(Image.fromarray((np.concatenate([np.clip(rgb, 0, 1), al], -1) * 255 + 0.5).astype(np.uint8), 'RGBA'), (col * cw, row * chh))
        meta[an] = dict(fila=row, cuadros=len(frames), fps=6 if 'enjambre' in an else 8 if ('caminar' in an or 'vinculo' in an) else 2, bucle='enjambre' not in an)
    sheetS.save(f'{OUT}/estelas_{size_h}.png')
    json.dump(dict(celda=[cw, chh], ancla_pies=[round(288 / 384 * cw), round(246 / 256 * chh)], columnas=COLS, animaciones=meta,
                   nota='Opcion A (fantasmas; Clara, Ari y Noa siempre). *_c2_vinculo1-3: grados de calidez y largo de estela segun el vinculo. *_fantasma_a_enjambre: transicion sin bucle cuando un personaje con nombre baja de vinculo 3; despues usar enjambres_*.png. La pose actual esta en el ancla; las poses viejas quedan atras, a la izquierda. Para caminar a la izquierda, voltear en x.'),
              open(f'{OUT}/estelas_{size_h}.json', 'w'), ensure_ascii=False, indent=1)
prev = Image.open(f'{OUT}/estelas_128.png'); bg = Image.new('RGBA', prev.size, (253, 251, 246, 255)); bg.alpha_composite(prev)
bg.convert('RGB').save(f'{OUT}/estelas_vista_previa.png')
print('listo')

# ---------------- sprites de enjambre (opcion B, para extranos y multitudes lejanas) ----------------
# Ana eligio «fantasmas cerca, insectos lejos». Celda cuadrada de 256 de trabajo -> 128 y 64. Centro del grupo en (128, 200).

SW = 256
def swarm_cell(kind, circ, f):
    LZ = Lienzo(SW, SW, ['papel', 'luz', 'gente', 'tinta'], {'papel': 'svg:src-over', 'gente': 'svg:src-over', 'luz': 'svg:src-over'}, seed=9)
    r = np.random.default_rng(1000 * circ + 10 * f + {'vecino': 1, 'grupo': 2, 'multitud': 3}[kind])
    n = {'vecino': 1, 'grupo': 4, 'multitud': 14}[kind]
    base = np.random.default_rng({'vecino': 1, 'grupo': 2, 'multitud': 3}[kind])
    homes = [(float(np.clip(128 + base.normal(0, 18 if n < 5 else 32), 76, 180)), float(np.clip(200 + base.normal(0, 6 if n < 5 else 14), 175, 225))) for _ in range(n)]
    if circ == 1:   # todavia personas, pequenas y nerviosas
        sc = {'vecino': 0.62, 'grupo': 0.42, 'multitud': 0.28}[kind]
        for i, (hx, hy) in enumerate(sorted(homes, key=lambda p: p[1])):
            fr = FR['vec'][(f + i) % 4] if i % 2 == 0 else draw(CH['clara'] if i % 3 else CH['ari'], 'abajo', idle=(f + i) % 2).rgba()
            jx, jy = r.normal(0, 3), r.normal(0, 2)
            paste(LZ, 'gente', fr, hx + jx - 5, hy + jy, sc, alpha=0.25)
            paste(LZ, 'gente', fr, hx + jx, hy + jy, sc, alpha=1.0)
    elif circ == 2:   # puntos de luz con alas que avanzan a tirones: el rastro marca el tiron anterior
        for i, (hx, hy) in enumerate(homes):
            step = (f + i) % 4
            x = hx - 36 + step * 24 + r.normal(0, 2); y = hy - 70 + r.normal(0, 3)
            q = (x - 20, y + r.normal(0, 3))
            bb = LZ.bbox([(x, y), q], 4)
            if bb is not None: LZ.over('tinta', bb[0], bb[1], hexc(SEPIA), LZ.cap(bb, q, (x - 6, y), 1.0) * 0.4)
            bug(LZ, x, y, 5 if n < 5 else 4, r.uniform(-0.3, 0.3), a=1.0)
    else:   # una nube que tiembla: densidad segun el grupo
        m = {'vecino': 5, 'grupo': 14, 'multitud': 40}[kind]
        for i in range(m):
            a_ = base.uniform(0, 2 * math.pi); d = abs(base.normal(0, {'vecino': 14, 'grupo': 26, 'multitud': 40}[kind])) + 6
            x = 128 + d * math.cos(a_) + r.normal(0, 3); y = 140 + d * math.sin(a_) * 0.7 + r.normal(0, 3)
            bug(LZ, x, y, r.uniform(2.4, 3.6), a_ + 1.57 + r.normal(0, 0.4), a=r.uniform(0.5, 1))
    return to_rgba(LZ, ['luz', 'gente', 'tinta'])

SWANIM = []
for circ in (1, 2, 3):
    for kind in ('vecino', 'grupo', 'multitud'):
        SWANIM.append((f'{kind}_c{circ}', [swarm_cell(kind, circ, f) for f in range(4)]))
    print('enjambre c', circ, flush=True)
for size in (128, 64):
    sheetS = Image.new('RGBA', (4 * size, len(SWANIM) * size), (0, 0, 0, 0)); meta = {}
    for row, (an, frames) in enumerate(SWANIM):
        for col, fr in enumerate(frames):
            a = fr[..., 3:4]; pm = np.concatenate([fr[..., :3] * a, a], -1)
            im = Image.fromarray((pm * 255 + 0.5).astype(np.uint8), 'RGBA').resize((size, size), Image.LANCZOS)
            arr = np.asarray(im, np.float32) / 255; al = arr[..., 3:4]
            rgb = np.where(al > 1e-3, arr[..., :3] / np.maximum(al, 1e-3), 0)
            sheetS.paste(Image.fromarray((np.concatenate([np.clip(rgb, 0, 1), al], -1) * 255 + 0.5).astype(np.uint8), 'RGBA'), (col * size, row * size))
        meta[an] = dict(fila=row, cuadros=4, fps=12 if '_c3' in an else 6 if '_c2' in an else 10, bucle=True)
    sheetS.save(f'{OUT}/enjambres_{size}.png')
    json.dump(dict(celda=[size, size], ancla=[size // 2, round(200 / 256 * size)], columnas=4, animaciones=meta,
                   nota='Opcion B para extranos y multitudes lejanas (Ana: fantasmas cerca, insectos lejos). c1: personas pequenas y nerviosas; '
                        'c2: luciernagas que avanzan a tirones hacia la derecha (voltear en x para la izquierda; mover el sprite un paso por ciclo); '
                        'c3: nube que tiembla, colocarla sobre la fuente de luz mas cercana (el ancla es el suelo bajo la nube).'),
              open(f'{OUT}/enjambres_{size}.json', 'w'), ensure_ascii=False, indent=1)
prev = Image.open(f'{OUT}/enjambres_128.png'); bg = Image.new('RGBA', prev.size, (253, 251, 246, 255)); bg.alpha_composite(prev)
bg.convert('RGB').save(f'{OUT}/enjambres_vista_previa.png')
print('enjambres listos')
