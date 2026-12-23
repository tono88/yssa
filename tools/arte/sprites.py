"""Sprites de juego para la vista cenital del Valle (pedido de programacion, via PM).
Regla de la guia: sin halo ni salpicaduras; aguada con borde, blanco reservado y contorno sepia.
Cada cuadro se pinta a 256 px en su propio lienzo (mismo ruido en todos: la acuarela no 'hierve')
y se reduce a 128 y 64. El cuerpo es opaco: acuarela sobre papel recortado.
Uso: python3 sprites.py <carpeta_salida>
"""
import sys, os, math, json
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA

OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
FS = 256          # tamano de trabajo de cada cuadro
FEET = 246        # linea de los pies (ancla del sprite)
INK = '#2a1810'

class Frame:
    def __init__(self):
        self.LZ = Lienzo(FS, FS, ['papel', 'cuerpo', 'rostro', 'tinta'], {'papel': 'svg:src-over', 'rostro': 'svg:src-over'}, seed=4)
        self.sil = np.zeros((FS, FS), np.float32)
    def shape(self, kind, data):
        LZ = self.LZ
        if kind == 'c':
            a, b, r = data; bb = LZ.bbox([a, b], r + 6); return bb, (LZ.cap(bb, a, b, r) if bb else None)
        if kind == 'e':
            c, rx, ry = data[:3]; rot = data[3] if len(data) > 3 else 0.0
            bb = LZ.bbox([(c[0] - rx, c[1] - ry), (c[0] + rx, c[1] + ry)], 6); return bb, (LZ.ell(bb, c, rx, ry, rot) if bb else None)
        pts = data; bb = LZ.bbox(pts, 6); return bb, (LZ.poly(bb, pts) if bb else None)
    def paint(self, col, shapes, ink=0.85, layer='cuerpo', opacity=0.62, reserve=0.55, solid=True, **kw):
        """pinta varias formas como una sola aguada; el contorno sepia rodea el conjunto"""
        LZ = self.LZ
        pts = []
        for k, d in shapes:
            bb, m = self.shape(k, d)
            if bb: pts += [(bb[0], bb[1]), (bb[0] + bb[2], bb[1] + bb[3])]
        if not pts: return
        bb = LZ.bbox(pts, 2)
        m = np.zeros((bb[3], bb[2]), np.float32)
        for k, d in shapes:
            b2, m2 = self.shape(k, d)
            if b2 is None: continue
            x0, y0 = b2[0] - bb[0], b2[1] - bb[1]
            m[y0:y0 + b2[3], x0:x0 + b2[2]] = np.maximum(m[y0:y0 + b2[3], x0:x0 + b2[2]], m2)
        d = dict(opacity=opacity, warp=1.6, soft=0.8, edge=0.9, rim=2.0, gran=0.06, var=0.2, reserve=reserve, bloom=0.25)
        d.update(kw)
        rgb, al, mw = LZ.wash(bb, m, hexc(col), **d)
        if layer == 'cuerpo':
            LZ.knockout(['cuerpo', 'tinta'], bb[0], bb[1], np.clip(m * 1.4, 0, 1))
        LZ.over(layer, bb[0], bb[1], rgb, al)
        if ink: LZ.contour('tinta', bb, m, alpha=ink, width=1.25, broken=0.0, warp=0.6)
        if solid: self.sil[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]] = np.maximum(self.sil[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]], m)
    def line(self, pts, w, col=INK, op=0.9, layer='rostro'):
        self.paint(col, [('c', (a, b, w)) for a, b in zip(pts[:-1], pts[1:])], ink=0, layer=layer, opacity=op, reserve=0, edge=0.3, rim=1, bloom=0, var=0.05, warp=0.4, soft=0.5, solid=False)
    def dot(self, c, rx, ry, col, op=0.95, layer='rostro', **kw):
        d = dict(ink=0, layer=layer, opacity=op, reserve=0, edge=0.6, rim=1, bloom=0, var=0.05, warp=0.4, soft=0.5, solid=False); d.update(kw)
        self.paint(col, [('e', (c, rx, ry))], **d)
    def rgba(self):
        LZ = self.LZ; LZ.papel(color='#fffdf8')
        comp = np.asarray(LZ.compose(), np.float32) / 255
        a = np.clip(blur(self.sil, 0.8) * 1.6, 0, 1)            # opaco por dentro, borde suave
        tin = LZ.L['tinta'][1]; a = np.maximum(a, np.clip(tin * 1.2, 0, 1))
        return np.dstack([comp, a])

def down(fr, size):
    a = fr[..., 3:4]; pm = np.concatenate([fr[..., :3] * a, a], -1)       # alfa premultiplicado para reducir sin bordes oscuros
    im = Image.fromarray((pm * 255 + 0.5).astype(np.uint8), 'RGBA').resize((size, size), Image.LANCZOS)
    arr = np.asarray(im, np.float32) / 255
    al = arr[..., 3:4]; rgb = np.where(al > 1e-3, arr[..., :3] / np.maximum(al, 1e-3), 0)
    return np.concatenate([np.clip(rgb, 0, 1), al], -1)


# ---------------------------------------------------------------------------------------------------------
CH = {
    'narrador': dict(piel='#c99470', pelo='#5a3a24', estilo='corto', ropa='#b08a4e', detalle='#e6cf9a', pant='#6f86a8', esc=1.05, ancho=1.22,
                     rasgos=dict(barba=True, cejas=1.8, ojos=0.85), gesto='mira_reloj'),
    'clara': dict(piel='#e0ad86', pelo='#7a4a2a', estilo='mono', ropa='#d0705e', pant='#8a7262', bufanda='#f2c84a', esc=0.97, ancho=0.95, gesto='saluda'),
    'ari': dict(piel='#e0ad86', pelo='#5a3a24', estilo='nino', ropa='#4f93c2', pant='#a07a52', esc=0.66, ancho=0.95, cabeza=1.25, gesto='estira_cordel'),
    'edda': dict(piel='#f0c4a0', pelo='#d8d2c8', estilo='mono', ropa='#9a6ab0', falda='#6f5a7a', chal='#e6b05a', esc=0.88, ancho=1.05,
                 rasgos=dict(arrugas=True, ojos=0.8), gesto='en_jarras'),
    'ilse': dict(piel='#c99470', pelo='#3a2a20', estilo='melena', ropa='#7f9a4e', detalle='#eadfc4', pant='#6f86a8', esc=1.06, ancho=0.82,
                 rasgos=dict(lentes='redondos'), gesto='acomoda_lentes'),
    'emil': dict(piel='#f0c4a0', pelo='#9a6a44', estilo='revuelto', ropa='#c79a62', detalle='#e8cf9a', pant='#7a6a5a', esc=1.12, ancho=0.9, abrigo=True, gesto='bebe'),
    'mara': dict(piel='#a8714f', pelo='#c9c0b0', estilo='rapado', ropa='#6f8f6a', detalle='#e0a03a', pant='#6f86a8', esc=0.95, ancho=1.18,
                 rasgos=dict(arrugas=True, ojos=0.78, cejas=1.3), gesto='brazos_cruzados'),
    'joel': dict(piel='#d8a27a', pelo='#4a3020', estilo='revuelto', ropa='#e08a3a', pant='#5f6f8a', cinto=True, esc=1.0, ancho=1.05, gesto='hombros'),
    'bruno': dict(piel='#e0ad86', pelo='#2e2219', estilo='corto', ropa='#8a6f9a', detalle='#eadfc4', pant='#4f5a6a', esc=1.0, ancho=1.12,
                  rasgos=dict(lentes='cuadrados'), gesto='senala_lista'),
}

def body_geom(c, bob=0.0):
    h = 222 * c['esc']; r = 0.2 * h * c.get('cabeza', 1.0) if c['esc'] > 0.8 else 0.27 * h * c.get('cabeza', 1.0) / 1.25
    if c['esc'] < 0.8: r = 0.3 * h
    w = 0.36 * h * c['ancho'] if c['esc'] > 0.8 else 0.5 * h * c['ancho']
    hip = FEET - 0.3 * h - bob; sh = FEET - 0.58 * h - bob
    head = (128, sh - 0.82 * r)
    return h, r, w, hip, sh, head

# ---- cabeza -------------------------------------------------------------------------------------------------
def hair(F, c, cx, cy, r, view, layer_front=True):
    col = c['pelo']; st = c['estilo']
    rr = np.random.default_rng(abs(hash(st)) % 1000)
    if view == 'arriba':  # de espaldas: el pelo cubre la cabeza
        sh = [('e', ((cx, cy - 0.06 * r), 1.05 * r, 1.0 * r))]
        if st == 'melena': sh.append(('e', ((cx, cy + 0.45 * r), 1.08 * r, 0.75 * r)))
        if st == 'mono': sh.append(('e', ((cx, cy - 0.55 * r), 0.42 * r, 0.38 * r)))
        if st == 'revuelto':
            for a in np.linspace(-2.8, -0.35, 7): sh.append(('c', ((cx + 0.8 * r * math.cos(a), cy + 0.8 * r * math.sin(a)), (cx + 1.15 * r * math.cos(a + 0.2), cy + 1.15 * r * math.sin(a + 0.2)), 0.14 * r)))
        F.paint(col, sh, reserve=0.7); return
    side = view in ('izquierda', 'derecha'); sgn = -1 if view == 'izquierda' else 1
    if side:
        sh = [('p', [(cx + 1.06 * r * math.cos(t) - sgn * 0.08 * r, cy - 0.05 * r + 1.02 * r * math.sin(t)) for t in
                     (np.linspace(math.pi * 1.05, 2 * math.pi + 0.55, 18) if sgn > 0 else np.linspace(-0.05, -math.pi - 0.55, 18))] +
                    [(cx - sgn * 0.1 * r, cy - 0.35 * r), (cx + sgn * 0.55 * r, cy - 0.42 * r), (cx + sgn * 0.85 * r, cy - 0.5 * r)])]
        if st == 'melena': sh.append(('e', ((cx - sgn * 0.45 * r, cy + 0.35 * r), 0.6 * r, 0.75 * r)))
        if st == 'mono': sh.append(('e', ((cx - sgn * 0.85 * r, cy - 0.55 * r), 0.36 * r, 0.33 * r)))
    else:
        arc = [(cx + 1.07 * r * math.cos(t), cy - 0.05 * r + 1.0 * r * math.sin(t)) for t in np.linspace(math.pi + 0.3, 2 * math.pi - 0.3, 18)]
        zz = []; n = 5; xs = np.linspace(0.95, -0.95, 2 * n + 1)
        for k, xk in enumerate(xs):
            if k % 2 == 0: zz.append((cx + xk * r, cy - (0.52 - 0.1 * abs(xk)) * r))
            else: zz.append((cx + xk * r, cy - (0.3 + rr.uniform(0, 0.06) - 0.05 * abs(xk)) * r))
        sh = [('p', arc + zz)]
        if st == 'melena': sh += [('c', ((cx - 0.97 * r, cy - 0.4 * r), (cx - 0.95 * r, cy + 0.75 * r), 0.2 * r)), ('c', ((cx + 0.97 * r, cy - 0.4 * r), (cx + 0.95 * r, cy + 0.75 * r), 0.2 * r))]
        if st == 'mono': sh.append(('e', ((cx + 0.62 * r, cy - 0.92 * r), 0.36 * r, 0.33 * r)))
        if st == 'corto': sh += [('c', ((cx + s * 0.93 * r, cy - 0.5 * r), (cx + s * 0.96 * r, cy - 0.12 * r), 0.13 * r)) for s in (-1, 1)]
    if st == 'revuelto':
        for a in np.linspace(-2.7, -0.45, 7): sh.append(('c', ((cx + 0.75 * r * math.cos(a), cy - 0.35 * r + 0.75 * r * math.sin(a)), (cx + 1.12 * r * math.cos(a + 0.25), cy - 0.35 * r + 1.12 * r * math.sin(a + 0.25)), 0.14 * r)))
    if st == 'nino': sh.append(('c', ((cx + 0.1 * r, cy - 1.0 * r), (cx + 0.26 * r, cy - 1.25 * r), 0.08 * r)))
    if st == 'rapado':
        sh = [('p', [(cx + 1.02 * r * math.cos(t), cy - 0.05 * r + 0.98 * r * math.sin(t)) for t in np.linspace(math.pi + 0.35, 2 * math.pi - 0.35, 18)] +
               [(cx + 0.85 * r, cy - 0.55 * r), (cx - 0.85 * r, cy - 0.55 * r)])] if not side else sh
    F.paint(col, sh, reserve=0.8)

def head(F, c, cx, cy, r, view, expr='calma', blink=False):
    rs = c.get('rasgos', {})
    if view == 'arriba':
        F.paint(c['piel'], [('e', ((cx, cy), r, 0.96 * r)), ('e', ((cx - 0.97 * r, cy + 0.05 * r), 0.16 * r, 0.22 * r)), ('e', ((cx + 0.97 * r, cy + 0.05 * r), 0.16 * r, 0.22 * r))], reserve=0.2)
        hair(F, c, cx, cy, r, view); return
    side = view in ('izquierda', 'derecha'); sgn = -1 if view == 'izquierda' else 1
    if c['estilo'] == 'melena' and not side:
        F.paint(c['pelo'], [('e', ((cx, cy + 0.2 * r), 1.12 * r, 1.0 * r))], reserve=0.7)
    if side:
        F.paint(c['piel'], [('e', ((cx, cy), 0.96 * r, 0.96 * r)), ('e', ((cx + sgn * 0.85 * r, cy + 0.12 * r), 0.22 * r, 0.16 * r)),
                            ('e', ((cx - sgn * 0.15 * r, cy + 0.05 * r), 0.15 * r, 0.21 * r))], reserve=0.2)
    else:
        F.paint(c['piel'], [('e', ((cx, cy), r, 0.95 * r)), ('e', ((cx - 0.97 * r, cy + 0.08 * r), 0.16 * r, 0.22 * r)), ('e', ((cx + 0.97 * r, cy + 0.08 * r), 0.16 * r, 0.22 * r))], reserve=0.2)
    if rs.get('barba'):
        F.paint('#8a94a4', [('e', ((cx + (sgn * 0.2 * r if side else 0), cy + 0.55 * r), 0.62 * r, 0.32 * r))], ink=0, layer='rostro', opacity=0.28, reserve=0, solid=False, soft=2)
    lw = max(1.6, 0.05 * r)
    big = rs.get('ojos', 1.0); er = 0.22 * r * big
    eyes = [(cx + sgn * 0.42 * r, cy + 0.04 * r)] if side else [(cx - 0.36 * r, cy + 0.04 * r), (cx + 0.36 * r, cy + 0.04 * r)]
    for (ex, ey) in eyes:  # mejilla
        F.dot((ex + (sgn * 0.05 * r if side else (0.17 * r if ex > cx else -0.17 * r)), ey + 0.28 * r), 0.17 * r, 0.12 * r, '#f2704f', op=0.45, soft=1.5, edge=0.8)
    for (ex, ey) in eyes:
        if blink or expr == 'feliz':
            k = 1 if expr == 'feliz' and not blink else -1
            F.line([(ex + t * er, ey + k * -0.5 * er * (1 - t * t)) for t in np.linspace(-1, 1, 6)], lw)
        else:
            sq = 0.75 if side else 1.0
            F.dot((ex, ey), er * sq, er * 1.1, '#ffffff', op=0.97)
            F.dot((ex + (sgn * 0.12 * er if side else 0), ey + 0.06 * er), er * 0.8 * sq, er * 0.9, '#8a5130', op=0.97, edge=1.0)
            F.dot((ex + (sgn * 0.15 * er if side else 0), ey + 0.08 * er), er * 0.42 * sq, er * 0.48, INK, op=0.97)
            F.dot((ex + 0.28 * er, ey - 0.28 * er), er * 0.24, er * 0.24, '#ffffff', op=0.98)
            F.line([(ex + er * sq * math.cos(a), ey - er * 1.12 * math.sin(a)) for a in np.linspace(math.pi * 0.95, math.pi * 0.05, 7)], lw * 1.1)
        F.line([(ex - 0.18 * r, ey - 0.38 * r), (ex, ey - 0.42 * r), (ex + 0.18 * r, ey - 0.38 * r)], lw * rs.get('cejas', 1.0), col=mix(c['pelo'], SEPIA, 0.5), op=0.85)
    if rs.get('arrugas'):
        for (ex, ey) in eyes:
            o = 1 if ex > cx else -1
            if side: o = sgn * -1
            for k in (-1, 0, 1): F.line([(ex + o * 0.3 * r, ey + k * 0.06 * r), (ex + o * 0.42 * r, ey + k * 0.1 * r)], lw * 0.5, col='#8a4a32', op=0.6)
            F.line([(ex - 0.12 * r, ey + 0.22 * r), (ex + 0.12 * r, ey + 0.22 * r)], lw * 0.45, col='#8a4a32', op=0.5)
    if rs.get('lentes'):
        for (ex, ey) in eyes:
            if rs['lentes'] == 'redondos':
                pts = [(ex + 0.27 * r * math.cos(t) * (0.8 if side else 1), ey + 0.25 * r * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 18)]
            else:
                q = 0.26 * r; pts = [(ex - q, ey - 0.8 * q), (ex + q, ey - 0.8 * q), (ex + q, ey + 0.8 * q), (ex - q, ey + 0.8 * q), (ex - q, ey - 0.8 * q)]
            F.line(pts, lw * 0.85, col='#4a2e20')
        if not side: F.line([(cx - 0.1 * r, cy), (cx + 0.1 * r, cy)], lw * 0.8, col='#4a2e20')
    # nariz y boca
    if side:
        F.dot((cx + sgn * 0.93 * r, cy + 0.18 * r), 0.08 * r, 0.07 * r, '#f2875f', op=0.6)
        F.line([(cx + sgn * 0.55 * r, cy + 0.5 * r), (cx + sgn * 0.72 * r, cy + 0.47 * r)], lw, col='#7a2b25')
    else:
        F.dot((cx, cy + 0.22 * r), 0.09 * r, 0.07 * r, '#f2875f', op=0.6)
        if expr in ('feliz', 'sonrisa'):
            wd = 0.24 * r; up = [(cx + t * wd, cy + 0.46 * r - 0.05 * r * t * t) for t in np.linspace(-1, 1, 7)]
            lo = [(cx + t * wd, cy + 0.46 * r - 0.05 * r * t * t + 0.17 * r * (1 - t * t)) for t in np.linspace(1, -1, 7)]
            F.paint('#8f2f2a', [('p', up + lo)], ink=0, layer='rostro', opacity=0.95, reserve=0, solid=False, edge=0.5, bloom=0)
            F.line(up, lw * 0.8)
        elif expr == 'o':
            F.dot((cx, cy + 0.5 * r), 0.07 * r, 0.09 * r, '#8f2f2a')
        else:
            F.line([(cx + t * 0.15 * r, cy + 0.48 * r + 0.05 * r * (1 - t * t)) for t in np.linspace(-1, 1, 5)], lw, col='#7a2b25')
    hair(F, c, cx, cy, r, view)

# ---- cuerpo -------------------------------------------------------------------------------------------------
def draw(c, view='abajo', fase=None, gesto=None, g_frame=0, idle=0):
    """fase: None (quieto) o 0-3 (ciclo de caminar). gesto: nombre o None. idle: 0/1 respiracion."""
    F = Frame()
    bob = 0.0
    if fase is not None: bob = (2.5 if fase in (1, 3) else 0.0)
    if idle: bob = -1.5
    h, r, w, hip, sh, (hx, hy) = body_geom(c, bob)
    side = view in ('izquierda', 'derecha'); sgn = -1 if view == 'izquierda' else 1
    cx = 128
    # sombra de contacto (parte del sprite, debajo de los pies)
    F.paint('#9d8fb8', [('e', ((cx, FEET - 2), 0.42 * w + 8, 7))], ink=0, opacity=0.35, reserve=0, edge=0.3, solid=True, bloom=0)
    # piernas
    legw = 0.13 * w if c['esc'] > 0.8 else 0.15 * w
    if side:
        sw = [0.0, 0.0]
        if fase is not None: sw = {0: [0.22, -0.22], 1: [0.05, -0.05], 2: [-0.22, 0.22], 3: [-0.05, 0.05]}[fase]
        legs = []
        for k, s_ in enumerate(sw):
            fx = cx + sgn * s_ * h * 0.6; fy = FEET - 10 - (6 if abs(s_) < 0.1 and fase is not None and k == (fase // 2) else 0)
            legs.append((k, (cx, hip), (fx, fy)))
    else:
        lift = [0, 0]
        if fase is not None: lift = {0: [0, 7], 1: [0, 0], 2: [7, 0], 3: [0, 0]}[fase]
        legs = [(k, (cx + s_ * 0.22 * w, hip), (cx + s_ * 0.24 * w, FEET - 10 - lift[k])) for k, s_ in enumerate((-1, 1))]
    leg_col = c.get('falda') and c['piel'] or c['pant']
    order_legs = legs if not side else sorted(legs, key=lambda t: 0 if t[0] == 1 else 1)
    for k, a, b in order_legs:
        F.paint(leg_col if not c.get('falda') else mix(c['piel'], '#c9b8a8', 0.3), [('c', (a, b, legw))])
        F.paint('#6a4a3a', [('e', ((b[0] + (sgn * 0.06 * w if side else 0), b[1] + 3), legw * (1.5 if side else 1.25), legw * 0.75))], reserve=0.3)
    if c.get('falda'):
        F.paint(c['falda'], [('p', [(cx - 0.42 * w, hip - 0.12 * h), (cx + 0.42 * w, hip - 0.12 * h), (cx + 0.55 * w, hip + 0.16 * h), (cx - 0.55 * w, hip + 0.16 * h)] if not side else
                              [(cx - 0.3 * w, hip - 0.12 * h), (cx + 0.3 * w, hip - 0.12 * h), (cx + 0.4 * w, hip + 0.16 * h), (cx - 0.38 * w, hip + 0.16 * h)])], reserve=0.6)
    # torso
    tw = w * (0.62 if side else 1.0)
    torso = [(cx - 0.5 * tw, sh), (cx + 0.5 * tw, sh), (cx + 0.46 * tw, hip + 6), (cx - 0.46 * tw, hip + 6)]
    tsh = [('p', torso), ('e', ((cx, sh + 4), 0.52 * tw, 0.12 * tw))]
    if c.get('abrigo'): tsh.append(('p', [(cx - 0.5 * tw, hip - 4), (cx + 0.5 * tw, hip - 4), (cx + 0.56 * tw, hip + 0.14 * h), (cx - 0.56 * tw, hip + 0.14 * h)]))
    # brazos (se calculan antes para decidir que va delante)
    shL, shR = (cx - 0.48 * tw, sh + 8), (cx + 0.48 * tw, sh + 8)
    swing = 0.0
    if fase is not None: swing = {0: 1, 1: 0, 2: -1, 3: 0}[fase]
    def arm_default(s_):
        sh_ = shL if s_ < 0 else shR
        if side:
            sc_ = (cx - sgn * 0.04 * w, sh + 8)
            return sc_, (cx + sgn * swing * s_ * 0.05 * h, sh + 0.16 * h), (cx + sgn * swing * s_ * 0.13 * h, sh + 0.29 * h - idle)
        return sh_, (sh_[0] + s_ * 0.08 * w, sh + 0.16 * h), (sh_[0] + s_ * 0.06 * w, hip + 4 - swing * s_ * 6 - idle)
    arms = {s_: arm_default(s_) for s_ in (-1, 1)}
    props = []
    G = gesto
    def P(dx, dy): return (cx + dx * w, sh + dy * h)
    if G == 'mira_reloj':
        arms[-1] = (shL, P(-0.45, 0.2), P(0.05, 0.22 + 0.02 * g_frame)); arms[1] = (shR, P(0.5, 0.16), P(0.25, 0.2))
        props.append(('reloj', P(0.05, 0.22 + 0.02 * g_frame)))
    elif G == 'saluda':
        hand = P(0.75 + 0.12 * g_frame, -0.38)
        arms[1] = (shR, P(0.68, -0.05), hand)
    elif G == 'estira_cordel':
        y_ = 0.12 if g_frame == 0 else -0.1
        arms[-1] = (shL, P(-0.75, 0.1), P(-1.0, y_)); arms[1] = (shR, P(0.75, 0.1), P(1.0, y_))
        props.append(('cordel', P(-1.0, y_), P(1.0, y_)))
    elif G == 'en_jarras':
        arms[-1] = (shL, P(-0.85, 0.2), P(-0.45, 0.4)); arms[1] = (shR, P(0.85, 0.2), P(0.45, 0.4))
        if g_frame: arms[1] = (shR, P(0.6, 0.05), P(0.6, -0.15)); props.append(('dedo', P(0.6, -0.15)))
    elif G == 'acomoda_lentes':
        arms[1] = (shR, P(0.45, 0.18), (hx + 0.32 * r, hy - 0.05 * r + 2 * g_frame))
    elif G == 'bebe':
        tgt = (hx + 0.1 * r, hy + 0.55 * r) if g_frame else P(0.32, 0.12)
        arms[1] = (shR, P(0.62, 0.18), tgt); props.append(('taza', tgt))
    elif G == 'brazos_cruzados':
        arms[-1] = (shL, P(-0.55, 0.25), P(0.3, 0.27)); arms[1] = (shR, P(0.55, 0.22), P(-0.3, 0.3))
        if g_frame: arms[1] = (shR, P(0.5, 0.2), (hx + 0.2 * r, hy + 0.85 * r))
    elif G == 'hombros':
        up = 4 if g_frame else 0
        arms[-1] = (shL, P(-0.7, 0.18 - 0.02 * g_frame), P(-0.95, 0.05 - 0.06 * g_frame)); arms[1] = (shR, P(0.7, 0.18 - 0.02 * g_frame), P(0.95, 0.05 - 0.06 * g_frame))
    elif G == 'senala_lista':
        arms[-1] = (shL, P(-0.55, 0.22), P(-0.05, 0.3)); props.append(('lista', P(0.0, 0.3)))
        arms[1] = (shR, P(0.55, 0.2), P(0.1 + 0.08 * g_frame, 0.22 + 0.05 * g_frame))
    def draw_arm(s_):
        a, e, hnd = arms[s_]
        F.paint(c['ropa'], [('c', (a, e, 0.11 * w)), ('c', (e, hnd, 0.1 * w))], reserve=0.5)
        F.paint(c['piel'], [('e', (hnd, 0.1 * w, 0.095 * w))], reserve=0.1)
    if side:  # el brazo de atras, luego el torso, luego el de delante
        draw_arm(-sgn if view == 'derecha' else sgn)
    elif view == 'arriba':
        pass
    F.paint(c['ropa'], tsh, reserve=0.6)
    if c.get('detalle') and view == 'abajo':
        F.paint(c['detalle'], [('p', [(cx - 0.12 * tw, sh + 6), (cx + 0.12 * tw, sh + 6), (cx + 0.08 * tw, hip), (cx - 0.08 * tw, hip)])], ink=0.5, reserve=0.4)
    if c.get('cinto'):
        F.paint('#6a4a3a', [('c', ((cx - 0.46 * tw, hip - 4), (cx + 0.46 * tw, hip - 4), 5))], ink=0.6)
        if view != 'arriba': F.paint('#9aa3ae', [('e', ((cx + 0.3 * tw * (sgn if side else 1), hip + 4), 5, 9))], ink=0.6)
    if c.get('chal'):
        F.paint(c['chal'], [('p', [(cx - 0.6 * tw, sh - 2), (cx + 0.6 * tw, sh - 2), (cx, sh + 0.22 * h)] if view != 'arriba' else
                             [(cx - 0.6 * tw, sh - 2), (cx + 0.6 * tw, sh - 2), (cx + 0.3 * tw, sh + 0.3 * h), (cx - 0.3 * tw, sh + 0.3 * h)])], reserve=0.6)
    if c.get('bufanda') and view != 'arriba':
        F.paint(c['bufanda'], [('e', ((cx, sh + 2), 0.32 * tw, 0.09 * tw)), ('c', ((cx + 0.12 * tw, sh + 6), (cx + 0.16 * tw, sh + 0.2 * h), 0.07 * tw))])
    if view == 'arriba':
        for s_ in (-1, 1): draw_arm(s_)
        head(F, c, hx, hy, r, view); return F
    # cabeza antes que los brazos levantados, para que la mano quede delante
    head(F, c, hx, hy, r, view, expr={'saluda': 'feliz', 'hombros': 'sonrisa', 'bebe': 'calma', 'estira_cordel': 'o' if g_frame else 'feliz'}.get(G, 'sonrisa' if c is CH['clara'] else 'calma'),
         blink=(idle == 1 and G is None and fase is None))
    if side: draw_arm(sgn if view == 'derecha' else -sgn)
    else:
        for s_ in (-1, 1): draw_arm(s_)
    for p in props:
        if p[0] == 'reloj': F.paint('#e6b05a', [('e', (p[1], 7, 6))], ink=0.8, reserve=0.3)
        elif p[0] == 'cordel':
            pts = [(p[1][0] + (p[2][0] - p[1][0]) * t, p[1][1] + 14 * math.sin(math.pi * t) * (1 if g_frame == 0 else 0.2)) for t in np.linspace(0, 1, 12)]
            F.paint('#c9a46a', [('c', (a, b, 2.2)) for a, b in zip(pts[:-1], pts[1:])], ink=0.5, reserve=0)
            for t in (0.3, 0.6): F.paint('#8a6a3a', [('e', (pts[int(t * 11)], 4, 4))], ink=0.5, reserve=0)
        elif p[0] == 'taza':
            q = p[1]; F.paint('#f4f0e6', [('p', [(q[0] - 9, q[1] - 12), (q[0] + 9, q[1] - 12), (q[0] + 8, q[1] + 8), (q[0] - 8, q[1] + 8)]), ('e', ((q[0] + 11, q[1] - 2), 5, 6))], ink=0.8, reserve=0.2)
        elif p[0] == 'lista':
            q = p[1]; F.paint('#eadfc4', [('p', [(q[0] - 20, q[1] - 26), (q[0] + 20, q[1] - 26), (q[0] + 20, q[1] + 22), (q[0] - 20, q[1] + 22)])], ink=0.8, reserve=0.2)
            for k in range(4): F.line([(q[0] - 14, q[1] - 14 + k * 9), (q[0] + 14, q[1] - 14 + k * 9)], 1.0, col='#6e4128', op=0.6, layer='rostro')
        elif p[0] == 'dedo':
            F.paint(c['piel'], [('c', (p[1], (p[1][0], p[1][1] - 14), 3.5))], ink=0.7, reserve=0)
    return F

# ---------------------------------------------------------------------------------------------------------
ANIMS = []   # (personaje, animacion, [frames rgba], fps, bucle)
def add(name, anim, frames, fps, loop=True): ANIMS.append((name, anim, frames, fps, loop))
c = CH['narrador']
for view in ('abajo', 'arriba', 'izquierda', 'derecha'):
    add('narrador', f'reposo_{view}', [draw(c, view, idle=i).rgba() for i in (0, 1)], 2)
    add('narrador', f'caminar_{view}', [draw(c, view, fase=f).rgba() for f in range(4)], 8)
    print('narrador', view, flush=True)
add('narrador', 'gesto_mira_reloj', [draw(c, 'abajo', gesto='mira_reloj', g_frame=i).rgba() for i in (0, 1)], 3, False)
for name in ('clara', 'ari', 'edda', 'ilse', 'emil', 'mara', 'joel', 'bruno'):
    c = CH[name]
    add(name, 'reposo_abajo', [draw(c, 'abajo', idle=i).rgba() for i in (0, 1)], 2)
    add(name, 'gesto_' + c['gesto'], [draw(c, 'abajo', gesto=c['gesto'], g_frame=i).rgba() for i in (0, 1)], 3, c['gesto'] in ('saluda', 'estira_cordel'))
    print(name, flush=True)

# ---- hojas por tamano + recortes ------------------------------------------------------------------------------
COLS = 4
for size in (128, 64):
    rows = len(ANIMS)
    sheet = np.zeros((rows * size, COLS * size, 4), np.float32)
    meta = dict(imagen=f'personajes_{size}.png', cuadro=[size, size], ancla_pies=[size // 2, int(round(FEET * size / FS))], columnas=COLS, filas=rows, animaciones=[])
    for row, (name, anim, frames, fps, loop) in enumerate(ANIMS):
        for col, fr in enumerate(frames):
            sheet[row * size:(row + 1) * size, col * size:(col + 1) * size] = down(fr, size)
        meta['animaciones'].append(dict(personaje=name, nombre=anim, fila=row, primer_indice=row * COLS, cuadros=len(frames), fps=fps, bucle=loop,
                                        rects=[[col * size, row * size, size, size] for col in range(len(frames))]))
    Image.fromarray((sheet * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(OUT, f'personajes_{size}.png'))
    with open(os.path.join(OUT, f'personajes_{size}.json'), 'w', encoding='utf-8') as f: json.dump(meta, f, ensure_ascii=False, indent=1)
    with open(os.path.join(OUT, f'personajes_{size}.ron'), 'w', encoding='utf-8') as f:
        f.write(f'// Hoja de sprites {size} px. Rejilla de {COLS} columnas: indice = fila * {COLS} + columna (TextureAtlasLayout::from_grid).\n')
        f.write(f'// Ancla: los pies estan en ({meta["ancla_pies"][0]}, {meta["ancla_pies"][1]}) de cada cuadro. Sin halo ni salpicaduras (guia de estilo).\n')
        f.write(f'Sprites(imagen: "{meta["imagen"]}", cuadro: ({size}, {size}), columnas: {COLS}, filas: {rows}, ancla_pies: ({meta["ancla_pies"][0]}, {meta["ancla_pies"][1]}), animaciones: [\n')
        for a in meta['animaciones']:
            f.write(f'    Animacion(personaje: "{a["personaje"]}", nombre: "{a["nombre"]}", primer_indice: {a["primer_indice"]}, cuadros: {a["cuadros"]}, fps: {a["fps"]}, bucle: {str(a["bucle"]).lower()}),\n')
        f.write('])\n')
# vista previa sobre papel, a 128
prev = Image.new('RGB', (len(ANIMS) // 2 * 0 + COLS * 128 * 2 + 40, (len(ANIMS) + 1) // 2 * 128 + 40), (250, 247, 240))
sheet = Image.open(os.path.join(OUT, 'personajes_128.png'))
half = (len(ANIMS) + 1) // 2
prev.paste(sheet.crop((0, 0, COLS * 128, half * 128)), (20, 20), sheet.crop((0, 0, COLS * 128, half * 128)))
prev.paste(sheet.crop((0, half * 128, COLS * 128, len(ANIMS) * 128)), (20 + COLS * 128, 20), sheet.crop((0, half * 128, COLS * 128, len(ANIMS) * 128)))
prev.save(os.path.join(OUT, 'personajes_vista_previa.png'))
print('ok', len(ANIMS), 'animaciones')
