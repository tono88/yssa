"""Hojas de personaje del Valle (issue #15): cuerpo de frente + 3 expresiones, en acuarela, por capas.
Uso: python3 hojas.py <carpeta_salida>
"""
import sys, os, io, math, zipfile, textwrap
import numpy as np
from PIL import Image, ImageDraw, ImageFont

W, H = 2400, 1460
OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL

ORDER = ['papel', 'halos', 'cuerpos', 'rostros', 'objetos', 'tinta', 'salpicaduras', 'texto']
BLEND = {'papel': 'svg:src-over', 'rostros': 'svg:src-over', 'texto': 'svg:src-over'}
LZ = Lienzo(W, H, ORDER, BLEND, seed=3)
L = LZ.L; N_MID = LZ.N_MID
over = LZ.over
def bb_of(pts, pad): return LZ.bbox(pts, pad)
cap, ell, poly = LZ.cap, LZ.ell, LZ.poly

class Group:
    """acumula formas de un mismo material y las pinta como una sola aguada con contorno sepia fino"""
    def __init__(self, layer, color, ink=True, ink_a=0.75, halo=None, **kw):
        self.layer, self.color, self.ink, self.ink_a, self.halo, self.kw, self.shapes = layer, color, ink, ink_a, halo, kw, []
        self.lines = []
    def line(self, pts, w): self.lines.append((pts, w)); return self
    def update(self, **kw): self.kw.update(kw); return self
    def c(self, a, b, r): self.shapes.append(('c', a, b, r)); return self
    def e(self, cc, rx, ry, rot=0.0): self.shapes.append(('e', cc, rx, ry, rot)); return self
    def p(self, pts): self.shapes.append(('p', pts)); return self
    def mask(self, pad=40):
        pts = []
        for s in self.shapes:
            if s[0] == 'c': pts += [s[1], s[2]]
            elif s[0] == 'e': pts += [(s[1][0] - s[2], s[1][1] - s[3]), (s[1][0] + s[2], s[1][1] + s[3])]
            else: pts += s[1]
        bb = bb_of(pts, pad)
        m = np.zeros((bb[3], bb[2]), np.float32)
        for s in self.shapes:
            if s[0] == 'c': m = np.maximum(m, cap(bb, s[1], s[2], s[3]))
            elif s[0] == 'e': m = np.maximum(m, ell(bb, s[1], s[2], s[3], s[4]))
            else: m = np.maximum(m, poly(bb, s[1]))
        return bb, m
    def paint(self):
        if not self.shapes: return
        pad = 40 if not self.halo else 40 + 2.5 * self.halo[1]
        bb, m = self.mask(pad)
        if self.halo:
            LZ.halo('halos', bb, m, seed=self.halo[0], amt=self.halo[2], spread=self.halo[1], colors=self.halo[3])
        kw = dict(opacity=0.62, warp=3, soft=1.3, edge=0.85, rim=2.5, gran=0.1, var=0.3, reserve=0.0, bloom=0.3)
        kw.update(self.kw)
        rgb, al, mw = LZ.wash(bb, m, hexc(self.color), **kw)
        if self.layer == 'cuerpos':  # lo nuevo tapa la tinta de lo que queda detras
            LZ.knockout(['tinta', 'cuerpos'], bb[0], bb[1], np.clip(mw * 1.3, 0, 1) * 0.88)
        over(self.layer, bb[0], bb[1], rgb, al)
        if self.ink:
            LZ.contour('tinta', bb, m, alpha=self.ink_a, width=1.1, broken=0.08)
        for pts, w in self.lines:  # mechones: trazos sepia sueltos
            lm = np.zeros_like(m)
            for a_, b_ in zip(pts[:-1], pts[1:]): lm = np.maximum(lm, cap(bb, a_, b_, w))
            rgb, al, _ = LZ.wash(bb, lm, hexc(SEPIA), opacity=0.55, warp=0.8, soft=0.6, edge=0.3, rim=1, gran=0.05, var=0.1, bloom=0)
            over('tinta', bb[0], bb[1], rgb, al)

INK = '#2a1810'
def rasgos(cx, cy, r, rs, lw, R):
    """lo que distingue a cada personaje: lentes, arrugas de los 50, ojeras"""
    if rs.get('arrugas'):
        g = Group('rostros', '#8a4a32', **R(opacity=0.55))
        for sx in (-1, 1):
            ox = cx + sx * 0.62 * r
            for k in range(3):  # patas de gallo
                g.c((ox, cy + (k - 1) * 0.06 * r), (ox + sx * 0.12 * r, cy + (k - 1) * 0.1 * r), lw * 0.5)
            pts = [(cx + sx * (0.2 + 0.05 * t), cy + (0.3 + 0.18 * t) * r) for t in np.linspace(0, 1, 5)]  # surco de la nariz a la boca
            pts = [(cx + sx * (0.22 + 0.06 * t) * r, cy + (0.3 + 0.16 * t) * r) for t in np.linspace(0, 1, 5)]
            for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 0.55)
            pts = [(cx + sx * 0.36 * r + t * 0.13 * r, cy + 0.2 * r + 0.03 * r * (1 - t * t)) for t in np.linspace(-1, 1, 5)]  # bolsas bajo los ojos
            for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 0.45)
        for k in (0, 1):  # frente
            pts = [(cx + t * 0.32 * r, cy - (0.6 + 0.08 * k) * r + 0.03 * r * t * t) for t in np.linspace(-1, 1, 6)]
            for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 0.45)
        g.paint()
    if rs.get('lentes'):
        g = Group('rostros', '#5a3a2a', **R(opacity=0.85))
        for sx in (-1, 1):
            pts = [(cx + sx * 0.36 * r + 0.27 * r * math.cos(t), cy + 0.03 * r + 0.25 * r * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 22)]
            for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 0.9)
            g.c((cx + sx * 0.63 * r, cy - 0.02 * r), (cx + sx * 0.95 * r, cy - 0.1 * r), lw * 0.8)
        g.c((cx - 0.1 * r, cy - 0.02 * r), (cx + 0.1 * r, cy - 0.02 * r), lw * 0.8)
        g.paint()
        for sx in (-1, 1):  # brillo del cristal
            Group('rostros', '#8fc7e8', **R(opacity=0.18)).e((cx + sx * 0.36 * r, cy + 0.03 * r), 0.25 * r, 0.23 * r).paint()

def face(cx, cy, r, ex, skin, brow_col='#5a3420', eye_col='#8a5130', rs=None):
    """rostro de frente segun la referencia de Ana: ojos grandes y brillantes, mejillas en mancha,
    pecas, nariz rosada y sonrisa abierta. ex: ojos, grande, cejas, alza, boca, mirada, pecas"""
    rs = rs or {}
    eo = ex.get('ojos', 'abiertos'); big = ex.get('grande', 1.0) * rs.get('ojos', 1.0); gx, gy = ex.get('mirada', (0, 0))
    R = lambda **kw: dict(ink=False, warp=0.8, soft=0.7, edge=0.6, rim=1.2, gran=0.05, var=0.12, bloom=0, **kw)
    # mejillas: manchas humedas que florecen
    for sx in (-1, 1):
        Group('rostros', '#f2704f', **R(opacity=0.42)).update(warp=3, soft=3.2, edge=1.0, rim=3, bloom=0.6).e((cx + sx * 0.55 * r, cy + 0.3 * r), 0.21 * r, 0.16 * r).paint()
    if ex.get('pecas', True) and rs.get('pecas', True):
        rr = np.random.default_rng(int(cx * 3 + cy))
        g = Group('rostros', '#b4613a', **R(opacity=0.7))
        for sx in (-1, 1):
            for k in range(6):
                g.e((cx + sx * (0.34 + rr.uniform(0, 0.24)) * r, cy + (0.12 + rr.uniform(0, 0.14)) * r), 0.018 * r, 0.016 * r)
        g.paint()
    lw = max(1.6, 0.034 * r)
    for sx in (-1, 1):
        exx, eyy = cx + sx * 0.36 * r, cy + 0.02 * r
        er = 0.23 * r * big
        if eo in ('abiertos', 'medio'):
            Group('rostros', '#ffffff', **R(opacity=0.96)).e((exx, eyy), er * 0.95, er * 1.1).paint()
            ix, iy = exx + gx * er * 0.3, eyy + gy * er * 0.3 + 0.08 * er
            Group('rostros', eye_col, **R(opacity=0.95)).update(edge=1.0, rim=2).e((ix, iy), er * 0.82, er * 0.92).paint()
            Group('rostros', '#3b2214', **R(opacity=0.5)).e((ix, iy - er * 0.35), er * 0.7, er * 0.38).paint()  # sombra del parpado
            Group('rostros', INK, **R(opacity=0.95)).e((ix, iy + er * 0.04), er * 0.38, er * 0.42).paint()
            Group('rostros', '#ffffff', **R(opacity=0.98)).update(edge=0).e((ix + 0.28 * er, iy - 0.3 * er), er * 0.22, er * 0.24).paint()
            Group('rostros', '#ffffff', **R(opacity=0.9)).update(edge=0).e((ix - 0.26 * er, iy + 0.3 * er), er * 0.1, er * 0.1).paint()
            # linea de pestanas arriba (gruesa) y abajo (suave)
            g = Group('rostros', INK, **R(opacity=0.92))
            pts = [(exx + er * 1.08 * math.cos(a), eyy - er * 1.15 * math.sin(a)) for a in np.linspace(math.pi * 0.88, math.pi * 0.1, 10)]
            if sx < 0: pts = pts[::-1]
            for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 1.15)
            o = pts[-1] if sx > 0 else pts[0]
            g.c(o, (o[0] + sx * 0.25 * er, o[1] - 0.18 * er), lw * 0.8)
            g.paint()
            g = Group('rostros', '#7a4a32', **R(opacity=0.0))
            pts = [(exx + er * 0.95 * math.cos(a), eyy + er * 1.05 * math.sin(a)) for a in np.linspace(0.5, math.pi - 0.5, 6)]
            for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 0.6)
            g.paint()
            if eo == 'medio':  # parpado cansado
                Group('rostros', skin, **R(opacity=0.97)).p([(exx - er * 1.25, eyy - er * 1.5), (exx + er * 1.25, eyy - er * 1.5), (exx + er * 1.25, eyy - er * 0.05), (exx - er * 1.25, eyy - er * 0.05)]).paint()
                Group('rostros', INK, **R(opacity=0.9)).c((exx - er * 1.05, eyy - er * 0.05), (exx + er * 1.05, eyy - er * 0.05), lw).paint()
        else:
            k = 1 if eo == 'feliz' else -1
            g = Group('rostros', INK, **R(opacity=0.92))
            pts = [(exx + t * er, eyy + k * (-0.55 * er) * (1 - t * t)) for t in np.linspace(-1, 1, 9)]
            for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 1.1)
            g.paint()
        bl, br = ex.get('cejas', (0, 0))
        ang = bl if sx < 0 else br
        bxc, byc = exx, eyy - 0.4 * r - ex.get('alza', 0) * r
        g = Group('rostros', brow_col, **R(opacity=0.85))
        pts = [(bxc + t * 0.17 * r * math.cos(ang), byc - t * 0.17 * r * math.sin(ang) * (-sx) - 0.04 * r * (1 - t * t)) for t in np.linspace(-1, 1, 6)]
        for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 1.1 * rs.get('cejas', 1.0))
        g.paint()
    rasgos(cx, cy, r, rs, lw, R)
    # nariz: punta rosada y un trazo suave
    Group('rostros', '#f2875f', **R(opacity=0.55)).update(soft=1.6, bloom=0.3).e((cx, cy + 0.22 * r), 0.1 * r * rs.get('nariz', 1.0), 0.075 * r * rs.get('nariz', 1.0)).paint()
    g = Group('rostros', '#8a4a32', **R(opacity=0.6))
    pts = [(cx + t * 0.07 * r * rs.get('nariz', 1.0), cy + 0.27 * r + 0.02 * r * (1 - t * t)) for t in np.linspace(-1, 1, 5)]
    for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw * 0.6)
    g.paint()
    mt = ex.get('boca', 'sonrisa'); my = cy + 0.48 * r
    if mt in ('sonrisa', 'risa'):  # boca abierta con dientes
        wdt = (0.3 if mt == 'sonrisa' else 0.36) * r; dep = (0.2 if mt == 'sonrisa' else 0.28) * r
        up = [(cx + t * wdt, my - 0.07 * r * t * t) for t in np.linspace(-1, 1, 12)]
        lo = [(cx + t * wdt, my - 0.07 * r * t * t + dep * (1 - t * t) ** 0.8) for t in np.linspace(1, -1, 12)]
        Group('rostros', '#8f2f2a', **R(opacity=0.95)).p(up + lo).paint()
        Group('rostros', '#e2786c', **R(opacity=0.8)).e((cx, my + dep * 0.75), wdt * 0.45, dep * 0.25).paint()
        teeth = [(cx + t * wdt * 0.92, my - 0.07 * r * t * t + 0.01 * r) for t in np.linspace(-1, 1, 10)]
        teeth += [(cx + t * wdt * 0.85, my - 0.05 * r * t * t + dep * 0.38) for t in np.linspace(1, -1, 10)]
        Group('rostros', '#ffffff', **R(opacity=0.97)).update(edge=0.2).p(teeth).paint()
        g = Group('rostros', INK, **R(opacity=0.85))
        for a_, b_ in zip(up[:-1], up[1:]): g.c(a_, b_, lw * 0.9)
        for a_, b_ in zip(lo[:-1], lo[1:]): g.c(a_, b_, lw * 0.6)
        for sx in (-1, 1):  # hoyuelos
            g.c((cx + sx * wdt * 1.0, my - 0.08 * r), (cx + sx * wdt * 1.12, my - 0.02 * r), lw * 0.6)
        g.paint()
    elif mt in ('neutra', 'triste', 'torcida', 'suave'):
        d = {'neutra': 0.0, 'triste': -0.08, 'torcida': 0.05, 'suave': 0.07}[mt] * r
        wdt = 0.2 * r if mt != 'neutra' else 0.13 * r
        g = Group('rostros', '#7a2b25', **R(opacity=0.92))
        pts = [(cx + t * wdt, my + d * (1 - t * t) + (0.05 * r * t if mt == 'torcida' else 0)) for t in np.linspace(-1, 1, 9)]
        for a_, b_ in zip(pts[:-1], pts[1:]): g.c(a_, b_, lw)
        g.paint()
    elif mt == 'o':
        Group('rostros', '#8f2f2a', **R(opacity=0.95)).e((cx, my + 0.04 * r), 0.08 * r, 0.1 * r).paint()
        Group('rostros', INK, **R(opacity=0.5)).e((cx, my - 0.03 * r), 0.06 * r, 0.02 * r).paint()

def hair(cx, cy, r, style, col):
    """pelo: devuelve (grupo_detras, grupo_delante). El flequillo termina sobre las cejas."""
    hs = int(cx * 7 + cy) % 997
    col = mix(col, '#d08a52', 0.3)
    back = Group('cuerpos', col, opacity=0.5, reserve=0.7, bloom=0.4, var=0.12, gran=0.04)
    front = Group('cuerpos', col, opacity=0.55, reserve=0.95, bloom=0.4, var=0.12, gran=0.04, halo=(hs, max(12, 0.5 * r), 0.75, HALO_COLS))
    rr = np.random.default_rng(hs)
    def top(ry=0.45, n=6):
        # casquete que sigue el craneo y termina en un flequillo de mechones en punta
        a0, a1 = math.pi + 0.3, 2 * math.pi - 0.3
        arc = [(cx + 1.07 * r * math.cos(t), cy - 0.05 * r + 1.0 * r * math.sin(t)) for t in np.linspace(a0, a1, 24)]
        if n == 0:
            front.p(arc + [(cx + 0.9 * r, cy - 0.5 * r), (cx - 0.9 * r, cy - 0.5 * r)])
        else:
            zz = []; xs = np.linspace(0.95, -0.95, 2 * n + 1)
            for k, xk in enumerate(xs):
                if k % 2 == 0: zz.append((cx + xk * r, cy - (0.55 - 0.1 * abs(xk)) * r))
                else: zz.append((cx + xk * r + rr.uniform(-0.06, 0.06) * r, cy - (0.3 + rr.uniform(0, 0.08) - 0.05 * abs(xk)) * r))
            front.p(arc + zz)
        for k in range(4):  # trazos de mechon desde la coronilla
            x0_ = rr.uniform(-0.5, 0.5); a_ = (cx + x0_ * 0.6 * r, cy - 1.0 * r)
            b_ = (cx + x0_ * r + rr.uniform(-0.1, 0.1) * r, cy - 0.55 * r)
            mid = ((a_[0] + b_[0]) / 2 + 0.08 * r, (a_[1] + b_[1]) / 2)
            front.line([a_, mid, b_], max(1.0, 0.018 * r))
    if style == 'corto':
        top()
        for sx in (-1, 1): front.c((cx + sx * 0.93 * r, cy - 0.55 * r), (cx + sx * 0.96 * r, cy - 0.15 * r), 0.13 * r)
    elif style == 'recogido':
        back.e((cx + 0.6 * r, cy - 0.98 * r), 0.4 * r, 0.36 * r)
        top()
        front.c((cx - 0.97 * r, cy - 0.5 * r), (cx - 0.92 * r, cy + 0.4 * r), 0.15 * r).c((cx + 0.97 * r, cy - 0.5 * r), (cx + 0.94 * r, cy + 0.3 * r), 0.13 * r)
    elif style == 'nino':
        top()
        front.c((cx + 0.1 * r, cy - 1.08 * r), (cx + 0.28 * r, cy - 1.32 * r), 0.07 * r)
    elif style == 'melena':
        back.e((cx, cy + 0.15 * r), 1.16 * r, 1.06 * r)
        top()
    elif style == 'revuelto':
        top()
        for k, a in enumerate(np.linspace(-2.7, -0.45, 8)):
            front.c((cx + 0.75 * r * math.cos(a), cy - 0.45 * r + 0.75 * r * math.sin(a)), (cx + 1.2 * r * math.cos(a + 0.25), cy - 0.45 * r + 1.2 * r * math.sin(a + 0.25)), 0.13 * r)
    elif style == 'rapado':
        top(0.36, n=0)
        for sx in (-1, 1): front.c((cx + sx * 0.92 * r, cy - 0.5 * r), (cx + sx * 0.95 * r, cy - 0.15 * r), 0.1 * r)
    return back, front

def figure(cx, gy, d):
    """cuerpo de frente. d: escala, cabeza, ancho, colores, pelo, prop, pose"""
    s = d['escala']; hr = d['cabeza'] * s; wd = d['ancho'] * s
    hip_y = gy - 230 * s; sh_y = gy - 430 * s; head_c = (cx, sh_y - hr * 0.95)
    back, front = hair(head_c[0], head_c[1], hr, d['pelo'], d['color_pelo'])
    if back.shapes: back.paint()
    # piernas y zapatos
    pg = Group('cuerpos', d['pantalon'], opacity=0.48, reserve=0.7, var=0.12, bloom=0.25)
    for sx in (-1, 1): pg.c((cx + sx * 0.22 * wd, hip_y), (cx + sx * 0.26 * wd, gy - 30 * s), 0.17 * wd)
    pg.p([(cx - 0.42 * wd, hip_y - 20 * s), (cx + 0.42 * wd, hip_y - 20 * s), (cx + 0.4 * wd, hip_y + 40 * s), (cx - 0.4 * wd, hip_y + 40 * s)])
    pg.paint()
    zg = Group('cuerpos', '#5a3a2a', opacity=0.6)
    for sx in (-1, 1): zg.e((cx + sx * 0.3 * wd, gy - 14 * s), 0.22 * wd, 0.1 * wd)
    zg.paint()
    # torso
    tg = Group('cuerpos', d['ropa'], opacity=0.55, reserve=0.85, bloom=0.3, var=0.14)
    tg.p([(cx - 0.5 * wd, sh_y), (cx + 0.5 * wd, sh_y), (cx + 0.46 * wd, hip_y + 10 * s), (cx - 0.46 * wd, hip_y + 10 * s)])
    tg.e((cx, sh_y + 10 * s), 0.52 * wd, 0.12 * wd)
    if d.get('abrigo'): tg.p([(cx - 0.5 * wd, hip_y), (cx + 0.5 * wd, hip_y), (cx + 0.55 * wd, hip_y + 80 * s), (cx - 0.55 * wd, hip_y + 80 * s)])
    tg.paint()
    if d.get('detalle_ropa'):
        Group('cuerpos', d['detalle_ropa'], opacity=0.8).p([(cx - 0.12 * wd, sh_y + 5 * s), (cx + 0.12 * wd, sh_y + 5 * s), (cx + 0.08 * wd, hip_y), (cx - 0.08 * wd, hip_y)]).paint()
    if d.get('bufanda'):
        Group('cuerpos', d['bufanda']).e((cx, sh_y + 4 * s), 0.3 * wd, 0.09 * wd).c((cx + 0.15 * wd, sh_y + 10 * s), (cx + 0.2 * wd, sh_y + 110 * s), 0.07 * wd).paint()
    # brazos
    pose = d.get('pose', 'abajo'); ag = Group('cuerpos', d['ropa'], opacity=0.55, reserve=0.7, bloom=0.3, var=0.14); hands = []
    shL, shR = (cx - 0.5 * wd, sh_y + 20 * s), (cx + 0.5 * wd, sh_y + 20 * s)
    def arm(sh, el, hd): ag.c(sh, el, 0.14 * wd); ag.c(el, hd, 0.13 * wd); hands.append(hd)
    if pose == 'cruzados':
        arm(shL, (cx - 0.55 * wd, sh_y + 120 * s), (cx + 0.3 * wd, sh_y + 135 * s)); arm(shR, (cx + 0.55 * wd, sh_y + 120 * s), (cx - 0.3 * wd, sh_y + 150 * s))
    elif pose == 'sostiene':
        arm(shL, (cx - 0.62 * wd, sh_y + 130 * s), (cx - 0.2 * wd, sh_y + 160 * s)); arm(shR, (cx + 0.62 * wd, sh_y + 130 * s), (cx + 0.2 * wd, sh_y + 160 * s))
    elif pose == 'taza':
        arm(shL, (cx - 0.6 * wd, sh_y + 120 * s), (cx - 0.62 * wd, hip_y)); arm(shR, (cx + 0.66 * wd, sh_y + 110 * s), (cx + 0.5 * wd, sh_y + 40 * s))
    elif pose == 'cordel':
        arm(shL, (cx - 0.62 * wd, sh_y + 90 * s), (cx - 0.85 * wd, sh_y + 30 * s)); arm(shR, (cx + 0.62 * wd, sh_y + 90 * s), (cx + 0.85 * wd, sh_y + 30 * s))
    else:
        arm(shL, (cx - 0.6 * wd, sh_y + 120 * s), (cx - 0.62 * wd, hip_y + 10 * s)); arm(shR, (cx + 0.6 * wd, sh_y + 120 * s), (cx + 0.62 * wd, hip_y + 10 * s))
    ag.paint()
    hg = Group('cuerpos', d['piel'], opacity=0.5)
    for hd in hands: hg.e(hd, 0.13 * wd, 0.12 * wd)
    hg.paint()
    # cabeza
    head(head_c[0], head_c[1], hr, d, neck=(0.12 * wd, sh_y))
    front.paint()
    face(head_c[0], head_c[1], hr, d['cara'], d['piel'], brow_col=mix(d['color_pelo'], SEPIA, 0.4), eye_col=d.get('ojos', '#8a5130'), rs=d.get('rasgos'))
    return dict(head=head_c, hr=hr, hands=hands, sh_y=sh_y, hip_y=hip_y, wd=wd, s=s)

def head(cx, cy, r, d, neck=None):
    g = Group('cuerpos', d['piel'], opacity=0.5, bloom=0.2, var=0.2)
    if neck: g.c((cx, neck[1] - 0.3 * r), (cx, neck[1] + 10), neck[0])
    for sx in (-1, 1): g.e((cx + sx * 0.97 * r, cy + 0.08 * r), 0.17 * r, 0.24 * r)
    fx_, fy_ = d.get('rasgos', {}).get('cara', (1.0, 1.0))
    g.e((cx, cy), r * fx_, r * 0.95 * fy_).e((cx, cy + 0.35 * r * fy_), 0.8 * r * fx_ ** 1.5, 0.62 * r * fy_)
    g.paint()
    if d.get('rasgos', {}).get('barba'):  # sombra de barba de dos dias
        Group('cuerpos', '#7a8494', ink=False, opacity=0.3, soft=3, edge=0.5, bloom=0.5).e((cx, cy + 0.55 * r * fy_), 0.6 * r * fx_, 0.32 * r).paint()
    # veladura de sombra bajo el pelo y en el cuello, del lado contrario a la luz
    Group('cuerpos', mix(d['piel'], '#c0634a', 0.35), ink=False, opacity=0.28, soft=5, edge=0.6, bloom=0.4).e((cx + 0.35 * r, cy - 0.45 * r), 0.75 * r, 0.3 * r).e((cx + 0.6 * r, cy + 0.2 * r), 0.25 * r, 0.45 * r).paint()
    for sx in (-1, 1):
        Group('cuerpos', '#f08a6a', ink=False, opacity=0.35, soft=1.5).e((cx + sx * 0.97 * r, cy + 0.1 * r), 0.07 * r, 0.12 * r).paint()

def head_only(cx, cy, r, d, ex):
    back, front = hair(cx, cy, r, d['pelo'], d['color_pelo'])
    Group('cuerpos', d['ropa'], opacity=0.55, reserve=0.6).e((cx, cy + 1.3 * r), 0.95 * r, 0.45 * r).paint()
    if back.shapes: back.paint()
    head(cx, cy, r, d)
    front.paint()
    face(cx, cy, r, ex, d['piel'], brow_col=mix(d['color_pelo'], SEPIA, 0.4), eye_col=d.get('ojos', '#8a5130'), rs=d.get('rasgos'))

# --- personajes (rasgos tomados del libro) -------------------------------------------------------
EX = dict(
    sonrisa=dict(boca='sonrisa', cejas=(0.15, 0.15)), risa=dict(ojos='feliz', boca='risa', cejas=(0.2, 0.2), alza=0.04),
    asombro=dict(boca='o', cejas=(-0.15, -0.15), alza=0.1, grande=1.15), triste=dict(boca='triste', cejas=(-0.45, -0.45), mirada=(0, 0.6)),
    duda=dict(boca='torcida', cejas=(0.0, -0.35), alza=0.0, mirada=(0.6, 0)), firme=dict(boca='neutra', cejas=(0.35, 0.35), alza=-0.03),
    cansada=dict(ojos='medio', boca='neutra', cejas=(-0.1, -0.1)), curioso=dict(boca='o', grande=1.2, cejas=(-0.1, -0.1), alza=0.06, mirada=(0, -0.5)),
    serio=dict(boca='neutra', cejas=(0.1, 0.1), mirada=(-0.4, 0.2)), dormido=dict(ojos='cerrados', boca='neutra'))

CHARS = [
    dict(nombre='El narrador', rasgos=dict(cara=(1.12, 0.95), ojos=0.82, cejas=1.7, barba=True, nariz=1.45, pecas=False), halo=['#8fc7e8', '#f6d24a', '#b9a3dc'], nota='Ingeniero. Ancho y torpe, mide todo y llega tarde.\nReloj del padre (atrasa 9 min) y libreta.',
         escala=1.08, cabeza=101, ancho=240, ropa='#b08a4e', detalle_ropa='#d9b77a', pantalon='#6f86a8', piel='#c99572', pelo='corto', color_pelo='#2e2219',
         pose='sostiene', prop='libreta', cara=EX['duda'], expr=['serio', 'asombro', 'triste']),
    dict(nombre='Clara', halo=['#f7b6c2', '#f6d24a', '#9ed9c8'], nota='Terapeuta del habla. Espera sin saber cuánto.\nLa rueda de madera.',
         escala=0.98, cabeza=96, ancho=150, ropa='#d0705e', detalle_ropa=None, pantalon='#8a7262', piel='#e0b08c', pelo='recogido', color_pelo='#5c3a24',
         pose='sostiene', prop='rueda', bufanda='#d0a640', cara=EX['sonrisa'], expr=['cansada', 'risa', 'firme']),
    dict(nombre='Ari', halo=['#f6d24a', '#9ed9c8', '#f4a27a'], nota='Seis años. Mide su árbol con un cordel;\nlleva el guerrero rojo en el bolsillo.',
         escala=0.66, cabeza=126, ancho=170, ropa='#4f93c2', detalle_ropa=None, pantalon='#a07a52', piel='#d8ab86', pelo='nino', color_pelo='#3d2b1d',
         pose='cordel', prop='cordel', cara=EX['curioso'], expr=['risa', 'firme', 'triste']),
    dict(nombre='Ilse', rasgos=dict(cara=(0.88, 1.04), lentes=True, ojos=0.95), halo=['#c6e07a', '#8fc7e8', '#b9a3dc'], nota='Hermana. Analista de fallas.\n«Primero los datos. Después las ideas.»',
         escala=1.07, cabeza=88, ancho=132, ropa='#7f9a4e', detalle_ropa='#eadfc4', pantalon='#6f86a8', piel='#c99572', pelo='melena', color_pelo='#2e2219',
         pose='sostiene', prop='carpeta', cara=EX['firme'], expr=['duda', 'sonrisa', 'asombro']),
    dict(nombre='Emil', halo=['#f4a27a', '#b9a3dc', '#8fc7e8'], nota='Físico. Alto, despeinado, tazas a medio tomar.\nDibujó los círculos del tiempo.',
         escala=1.14, cabeza=96, ancho=150, ropa='#c79a62', detalle_ropa='#e8cf9a', pantalon='#7a6a5a', piel='#e0b08c', pelo='revuelto', color_pelo='#7a5a3a',
         pose='taza', prop='taza', abrigo=True, cara=EX['risa'], expr=['asombro', 'cansada', 'sonrisa']),
    dict(nombre='Mara', rasgos=dict(cara=(1.02, 1.0), ojos=0.78, arrugas=True, pecas=False, cejas=1.3, nariz=1.15), halo=['#9ed9c8', '#f6d24a', '#f7b6c2'], nota='Técnica de mantenimiento, unos 50 años.\nCicatriz de quemadura; diseñó el retorno.',
         escala=0.93, cabeza=96, ancho=195, ropa='#6f8f6a', detalle_ropa='#e0a03a', pantalon='#6f86a8', piel='#b07d5a', pelo='rapado', color_pelo='#b9b2a6',
         pose='cruzados', prop='cicatriz', cara=EX['firme'], expr=['duda', 'sonrisa', 'dormido']),
]

def props(cx, info, d):
    s = info['s']; hl, hr_ = info['hands'][0], info['hands'][1]
    p = d['prop']
    if p == 'libreta':
        Group('objetos', '#d9cfb4').p([(cx - 60 * s, info['sh_y'] + 110 * s), (cx + 60 * s, info['sh_y'] + 110 * s), (cx + 55 * s, info['sh_y'] + 200 * s), (cx - 55 * s, info['sh_y'] + 200 * s)]).paint()
        Group('objetos', '#b5583a').c((cx, info['sh_y'] + 112 * s), (cx, info['sh_y'] + 198 * s), 3 * s).paint()
        Group('objetos', '#c9a24a').e((hl[0] - 6 * s, hl[1] - 26 * s), 14 * s, 12 * s).paint()  # reloj
    elif p == 'rueda':
        c = (cx, info['sh_y'] + 150 * s)
        Group('objetos', '#b08458').e(c, 62 * s, 62 * s).paint(); Group('objetos', '#8a6342').e(c, 14 * s, 14 * s).paint()
        g = Group('objetos', '#8a6342', ink=False)
        for a in np.linspace(0, math.pi, 4)[:-1]: g.c((c[0] - 55 * s * math.cos(a), c[1] - 55 * s * math.sin(a)), (c[0] + 55 * s * math.cos(a), c[1] + 55 * s * math.sin(a)), 4 * s)
        g.paint()
    elif p == 'cordel':
        g = Group('objetos', '#c9a46a', ink=False, opacity=0.95)
        pts = [(hl[0] + (hr_[0] - hl[0]) * t, hl[1] + 60 * s * math.sin(math.pi * t)) for t in np.linspace(0, 1, 16)]
        for a, b in zip(pts[:-1], pts[1:]): g.c(a, b, 3.5 * s)
        g.paint()
        k = Group('objetos', '#8a6a3a', ink=False)
        for t in np.linspace(0.12, 0.88, 7):
            k.e((hl[0] + (hr_[0] - hl[0]) * t, hl[1] + 60 * s * math.sin(math.pi * t)), 7 * s, 7 * s)
        k.paint()
        gc = (cx + 0.35 * info['wd'], info['hip_y'] + 10 * s)  # guerrero rojo asomando del bolsillo
        Group('objetos', '#b2452f').e(gc, 14 * s, 24 * s).e((gc[0], gc[1] - 30 * s), 11 * s, 11 * s).paint()
        Group('objetos', '#d8b98a').c((gc[0] + 12 * s, gc[1] - 10 * s), (gc[0] + 24 * s, gc[1] - 40 * s), 5 * s).paint()
    elif p == 'carpeta':
        Group('objetos', '#8a6342').p([(cx - 70 * s, info['sh_y'] + 90 * s), (cx + 70 * s, info['sh_y'] + 90 * s), (cx + 70 * s, info['sh_y'] + 210 * s), (cx - 70 * s, info['sh_y'] + 210 * s)]).paint()
        g = Group('objetos', '#f3ead8', ink=False).p([(cx - 60 * s, info['sh_y'] + 100 * s), (cx + 60 * s, info['sh_y'] + 100 * s), (cx + 60 * s, info['sh_y'] + 200 * s), (cx - 60 * s, info['sh_y'] + 200 * s)])
        g.paint()
        t = Group('objetos', '#4a3326', ink=False, opacity=0.7)
        for k in range(4): t.c((cx - 55 * s, info['sh_y'] + (120 + 22 * k) * s), (cx + 55 * s, info['sh_y'] + (120 + 22 * k) * s), 1.5 * s)
        t.c((cx - 15 * s, info['sh_y'] + 105 * s), (cx - 15 * s, info['sh_y'] + 195 * s), 1.5 * s); t.paint()
    elif p == 'taza':
        c = (hr_[0], hr_[1] - 30 * s)
        Group('objetos', '#e8dcc3').p([(c[0] - 30 * s, c[1] - 30 * s), (c[0] + 30 * s, c[1] - 30 * s), (c[0] + 26 * s, c[1] + 30 * s), (c[0] - 26 * s, c[1] + 30 * s)]).paint()
        Group('objetos', '#e8dcc3').e((c[0] + 36 * s, c[1]), 12 * s, 16 * s).paint()
        Group('objetos', '#d0c8b8', ink=False, opacity=0.5, soft=4).c((c[0] - 6 * s, c[1] - 40 * s), (c[0] + 4 * s, c[1] - 90 * s), 6 * s).paint()
    elif p == 'cicatriz':
        a = info['hands'][0]
        Group('objetos', '#c9756a', ink=False, opacity=0.75).e((a[0] - 70 * s, a[1] - 8 * s), 26 * s, 8 * s, 0.1).paint()
        Group('objetos', '#7d776b').c((cx + 0.7 * info['wd'], info['hip_y'] - 20 * s), (cx + 0.8 * info['wd'], info['hip_y'] + 70 * s), 7 * s).e((cx + 0.7 * info['wd'], info['hip_y'] - 28 * s), 15 * s, 13 * s).paint()  # llave en el cinturon

# --- composicion de la hoja ----------------------------------------------------------------------
HALO_COLS = None
LZ.papel()
MX = 50; COLW = (W - 2 * MX) // 6; GY = 930
fT = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 46)
fN = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 40)
fS = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 20)
txt = Image.new('RGBA', (W, H), (0, 0, 0, 0)); td = ImageDraw.Draw(txt)
td.text((60, 40), 'Hojas de personaje · gente del Valle', font=fT, fill=(84, 52, 34, 235))
td.text((62, 96), 'Acuarela cartoon cálida: cabezas grandes, ojos con brillo, mejillas en mancha y color que se escapa al papel.', font=fS, fill=(84, 52, 34, 200))
for i, d in enumerate(CHARS):
    cx = MX + COLW * i + COLW // 2
    HALO_COLS = d['halo']
    # el agua de color detras de la figura, con goteos y salpicaduras
    hb = LZ.bbox([(cx - 230, GY - 930), (cx + 230, GY + 40)], 10)
    m = np.zeros((hb[3], hb[2]), np.float32)
    m = np.maximum(m, LZ.ell(hb, (cx, GY - 430 * d['escala'] - 2.0 * d['cabeza'] * d['escala']), 170 * d['escala'], 170 * d['escala']))
    LZ.halo('halos', hb, m * 0.6, seed=40 + i, amt=0.32, spread=34, colors=d['halo'], inside=0.12)
    LZ.splat('salpicaduras', cx, GY - 520 * d['escala'], 230, 70, seed=60 + i, colors=d['halo'] + ['#f2704f'], size=(1.2, 4.5), alpha=0.7)
    rr = np.random.default_rng(80 + i)
    LZ.drips('halos', [(cx + rr.uniform(-130, 130), GY - rr.uniform(60, 260)) for _ in range(4)], seed=90 + i, colors=d['halo'], length=(40, 150), alpha=0.45)
    Group('cuerpos', '#b9a6c9', ink=False, opacity=0.3, soft=6, edge=0.4, bloom=0.5).e((cx, GY - 6), 0.55 * d['ancho'] * d['escala'], 16).paint()
    info = figure(cx, GY, d)
    props(cx, info, d)
    for k, en in enumerate(d['expr']):
        head_only(cx - 128 + k * 128, 1088, 52, d, EX[en])
    w1 = td.textlength(d['nombre'], font=fN)
    td.text((cx - w1 / 2, 1248), d['nombre'], font=fN, fill=(84, 52, 34, 235))
    for j, line in enumerate(textwrap.wrap(d['nota'].replace('\n', ' '), 40)):
        wl = td.textlength(line, font=fS); td.text((cx - wl / 2, 1304 + 30 * j), line, font=fS, fill=(84, 52, 34, 210))
    for k, en in enumerate(d['expr']):
        wl = td.textlength(en, font=fS); td.text((cx - 128 + k * 128 - wl / 2, 1200), en, font=fS, fill=(120, 84, 60, 180))
ta = np.asarray(txt, np.float32) / 255
L['texto'][0][:] = ta[..., :3]; L['texto'][1][:] = ta[..., 3]
LZ.margen(keep=('papel', 'texto'), pad=20)
prev = LZ.compose()
base = 'hojas_personaje_valle'
prev.save(os.path.join(OUT, base + '_vista_previa.png'))
for i, d in enumerate(CHARS):  # recorte individual por personaje
    prev.crop((MX + COLW * i, 140, MX + COLW * (i + 1), 1420)).save(os.path.join(OUT, f"{base}_{i + 1}_{d['nombre'].replace(' ', '_').lower()}.png"))
ldir = os.path.join(OUT, base + '_capas'); os.makedirs(ldir, exist_ok=True)
LZ.export_ora(os.path.join(OUT, base + '.ora'), base, prev, ldir)
print('ok')
