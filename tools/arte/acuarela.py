"""Bocetos en acuarela de los circulos 0-2, v3.1 (mismo modelo 3D, distinta camara).
Estilo de la referencia de Ana: papel blanco, aguadas transparentes con borde de pigmento, halos pastel,
salpicaduras, goteos y contorno fino sepia. Camara con perspectiva real.
Uso: python3 acuarela.py <circulo 0|1|2> <carpeta_salida> [detalle]
Genera capas PNG, un .ora (OpenRaster, abre por capas en Krita/GIMP) y una vista previa.
"""
import sys, os, math
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL

W, H = 1600, 1000
CIRC = int(sys.argv[1])
OUT = sys.argv[2]
DETALLE = len(sys.argv) > 3 and sys.argv[3] == 'detalle'
os.makedirs(OUT, exist_ok=True)

# --- camara con perspectiva: inclinacion desde la vertical, px/m en el blanco, distancia, giro ----------
CAM = {0: dict(p=0.0, S=430, T=(0.3, -0.55, 1.0), D=60.0, roll=7.0, abst=0.9),
       1: dict(p=20.0, S=150, T=(0.3, -1.5, 0.5), D=7.0, roll=0.0, abst=0.5),
       2: dict(p=45.0, S=135, T=(0.5, -1.2, 0.6), D=10.0, roll=0.0, abst=0.2)}[CIRC]
if DETALLE:
    CAM.update(S=300, T=(0.6, -0.7, 0.7), D=4.2)
P = math.radians(CAM['p']); S = CAM['S']; cosP, sinP = math.cos(P), math.sin(P)
FWD = np.array([0.0, -sinP, -cosP]); UPV = np.array([0.0, -cosP, sinP])
CAMPOS = np.array(CAM['T'], float) - FWD * CAM['D']
F = S * CAM['D']
CR, SR = math.cos(math.radians(CAM['roll'])), math.sin(math.radians(CAM['roll']))
_cp = CAMPOS.tolist(); _fw = FWD.tolist(); _up = UPV.tolist()

def _cam(x, y, z):
    vx, vy, vz = x - _cp[0], y - _cp[1], z - _cp[2]
    return vx, vy * _up[1] + vz * _up[2], vy * _fw[1] + vz * _fw[2]

def proj(x, y, z):
    xc, yc, zc = _cam(x, y, z); zc = max(zc, 0.05)
    u, v = xc * F / zc, -yc * F / zc
    return (800 + u * CR - v * SR, 500 + u * SR + v * CR)

def ppm(x, y, z):  # pixeles por metro en ese punto
    return F / max(_cam(x, y, z)[2], 0.05)

def zcam(x, y, z): return _cam(x, y, z)[2]

def depth(x, y, z):  # mayor = mas cerca de la camara
    return -_cam(x, y, z)[2] + y * 1e-4

# --- lienzo y capas -------------------------------------------------------------------------------------
ORDER = ['papel', 'suelo', 'valle', 'luz', 'sombras', 'mobiliario', 'halos', 'figuras', 'tinta', 'rostros', 'valle_luz', 'salpicaduras', 'rotulo']
BLEND = {'papel': 'svg:src-over', 'rotulo': 'svg:src-over', 'rostros': 'svg:src-over', 'valle_luz': 'svg:screen'}
LZ = Lienzo(W, H, ORDER, BLEND, seed=CIRC + 1)
L = LZ.L; over = LZ.over; knockout = LZ.knockout
N_LOW, N_MID, GRAIN = LZ.N_LOW, LZ.N_MID, LZ.GRAIN
OBJ_LAYERS = ['mobiliario', 'figuras', 'tinta', 'rostros']
FLOOR_LAYERS = ['suelo', 'valle', 'luz', 'sombras']
capm, polym = LZ.cap, LZ.poly
def bbox_of(pts, pad): return LZ.bbox(pts, pad)

def wash(bb, m, color, **kw):
    a = CAM['abst']
    kw.setdefault('warp', 2.5 + 4 * a); kw.setdefault('soft', 1.1 + 1.5 * a)
    return LZ.wash(bb, m, color, **kw)

# --- objetos 3D ------------------------------------------------------------------------------------------
objects = []
def C(a, b, r): return ('cap', a, b, r)

PALETTE = dict(
    ropa=['#7f9a4e', '#c98a5a', '#c7a25e', '#8fae7a', '#d0705e', '#b08a4e', '#7fa7c9', '#c79a62', '#4f93c2', '#d07890'],
    pelo=['#5a3a24', '#7a4f30', '#8a5a36', '#9a6a44', '#4a3020', '#b07a4a', '#c98a52', '#c9c0b0'],
    bufanda=['#e0603a', '#f0b040', '#4f93c2', '#d07890', '#f2c84a'],
    piel=['#f0c4a0', '#e0ad86', '#c99470', '#f2cfae', '#a8714f', '#f6d6b8'])

def nrm(v):
    v = np.asarray(v, np.float64); return v / (np.linalg.norm(v) + 1e-9)

def head_parts(c, R, f, pelo, piel, hair_style=0):
    """cabeza grande de caricatura: piel + casquete de pelo (se recorta en 2D con flequillo, deja libre la cara)"""
    f = nrm(f); up = np.array([0, 0, 1.0])
    parts = [('piel', piel, [C(tuple(c), tuple(np.asarray(c) + up * 0.01), R)]),
             ('pelo_cap', pelo, [C(tuple(c), tuple(np.asarray(c) + up * 0.01), R)], dict(c=np.asarray(c), R=R, f=f))]
    if hair_style == 1:  # mono
        bun = np.asarray(c) - f * 0.8 * R + up * 0.7 * R
        parts.append(('pelo', pelo, [C(tuple(bun), tuple(bun + up * 0.01), 0.42 * R)]))
    return parts

def hair_cap_mask(bb, info, seed, full=False):
    """pelo visto desde la camara: disco de la cabeza por encima de una linea de flequillo en zigzag"""
    c, R, f = info['c'], info['R'], info['f']
    up = np.array([0, 0, 1.0]); rgt = nrm(np.cross(f, up)); u3 = nrm(np.cross(rgt, f))
    p0 = np.array(proj(*c)); pu = np.array(proj(*(c + u3 * R))) - p0; pr = np.array(proj(*(c + rgt * R))) - p0
    Rp = R * ppm(*c)
    x0, y0, w, h = bb
    yy, xx = np.mgrid[y0:y0 + h, x0:x0 + w].astype(np.float32)
    dx, dy = xx - p0[0], yy - p0[1]
    disc = np.clip(Rp * 1.07 - np.hypot(dx - pu[0] * 0.05, dy - pu[1] * 0.05) + 0.5, 0, 1)
    nu = max(np.hypot(*pu), 1e-3); nr = max(np.hypot(*pr), 1e-3)
    a_up = (dx * pu[0] + dy * pu[1]) / (nu * nu)     # 1 = coronilla en direccion "arriba" de la cara
    a_rt = (dx * pr[0] + dy * pr[1]) / (nr * nr)
    ph = (seed % 7) * 0.4
    fringe = 0.34 - 0.1 * np.abs(np.sin(a_rt * 7.5 + ph)) + 0.12 * a_rt ** 2
    if full or nu < 0.25 * Rp:  # vista casi desde la coronilla: todo es pelo
        return disc
    return disc * np.clip((a_up - fringe) * Rp * 0.6, 0, 1)

def person_seated(x, y, s=1.0, scarf=None, clap=False, point=False, seed=0, expr='atento', look=(0.0, 1.0, 0.05)):
    r = np.random.default_rng(seed)
    ropa = r.choice(PALETTE['ropa']); pelo = r.choice(PALETTE['pelo']); piel = r.choice(PALETTE['piel'])
    pant = r.choice(['#6f86a8', '#8a7262', '#7a8a9a'])
    def P3(dx, dy, dz): return (x + dx * s, y + dy * s, dz * s)
    parts = []
    for sx in (-0.1, 0.1):
        parts.append(('pant', pant, [C(P3(sx, -0.02, 0.48), P3(sx, 0.38, 0.5), 0.08), C(P3(sx, 0.38, 0.5), P3(sx, 0.42, 0.06), 0.065)]))
    parts.append(('ropa', ropa, [C(P3(0, -0.04, 0.56), P3(0, -0.03, 0.8), 0.17), C(P3(-0.13, -0.03, 0.84), P3(0.13, -0.03, 0.84), 0.09)]))
    if scarf:
        parts.append(('bufanda', scarf, [C(P3(-0.12, 0.0, 0.88), P3(0.12, 0.0, 0.88), 0.06), C(P3(0.07, 0.06, 0.86), P3(0.09, 0.1, 0.62), 0.045)]))
    for sx in (-1, 1):
        if clap:
            arm = [C(P3(sx * 0.17, -0.03, 0.82), P3(sx * 0.19, 0.1, 0.66), 0.055), C(P3(sx * 0.19, 0.1, 0.66), P3(sx * 0.04, 0.27, 0.8), 0.05)]
            hand = [C(P3(sx * 0.04, 0.27, 0.8), P3(sx * 0.03, 0.3, 0.86), 0.055)]
        elif point and sx == 1:
            arm = [C(P3(0.17, -0.03, 0.82), P3(0.24, 0.22, 0.92), 0.055), C(P3(0.24, 0.22, 0.92), P3(0.28, 0.52, 1.02), 0.05)]
            hand = [C(P3(0.28, 0.52, 1.02), P3(0.29, 0.62, 1.05), 0.04)]
        else:
            arm = [C(P3(sx * 0.17, -0.03, 0.82), P3(sx * 0.21, 0.05, 0.6), 0.055), C(P3(sx * 0.21, 0.05, 0.6), P3(sx * 0.1, 0.3, 0.55), 0.05)]
            hand = [C(P3(sx * 0.1, 0.3, 0.55), P3(sx * 0.09, 0.34, 0.56), 0.055)]
        parts.append(('brazo', ropa, arm)); parts.append(('mano', piel, hand))
    c = np.array(P3(0, 0.0, 1.1)); R = 0.2 * s
    parts += head_parts(c, R, look, pelo, piel, hair_style=int(r.random() < 0.3))
    return parts, dict(c=c, R=R, f=nrm(look), expr=expr, skin=piel, hair=pelo)

def person_standing(x, y, z0, body=(0, 1, 0), look=(0, 1, 0.1), s=1.0, raise_hand=False, lean_x=0.0, seed=0, expr='atento'):
    r = np.random.default_rng(seed)
    ropa = r.choice(PALETTE['ropa']); pelo = r.choice(PALETTE['pelo']); piel = r.choice(PALETTE['piel'])
    bx, by = body[0], body[1]
    def P3(dx, dy, dz):
        return (x + (dx * by + dy * bx) * s + lean_x * dz, y + (dy * by - dx * bx) * s, z0 + dz * s)
    parts = []
    for sx in (-0.1, 0.1):
        parts.append(('pant', '#6f86a8', [C(P3(sx, 0, 0.05), P3(sx * 0.9, 0, 0.78), 0.075)]))
    parts.append(('ropa', ropa, [C(P3(0, 0, 0.84), P3(0, 0, 1.22), 0.18), C(P3(-0.15, 0, 1.26), P3(0.15, 0, 1.26), 0.1)]))
    parts.append(('brazo', ropa, [C(P3(-0.2, 0, 1.24), P3(-0.24, 0.03, 0.95), 0.055), C(P3(-0.24, 0.03, 0.95), P3(-0.22, 0.08, 0.72), 0.05)]))
    parts.append(('mano', piel, [C(P3(-0.22, 0.08, 0.72), P3(-0.22, 0.1, 0.68), 0.055)]))
    if raise_hand:
        parts.append(('brazo', ropa, [C(P3(0.2, 0, 1.24), P3(0.38, 0.06, 1.46), 0.055), C(P3(0.38, 0.06, 1.46), P3(0.44, 0.1, 1.72), 0.05)]))
        hx, hy, hz = 0.44, 0.1, 1.78
        fing = [C(P3(hx, hy, hz), P3(hx, hy, hz + 0.02), 0.065)]
        for k, ang in enumerate(np.linspace(-1.3, 1.1, 5)):
            L_ = 0.11 if k else 0.08
            fing.append(C(P3(hx + 0.03 * math.sin(ang), hy, hz + 0.03), P3(hx + L_ * 1.25 * math.sin(ang), hy + 0.01, hz + 0.03 + L_ * 1.25 * math.cos(ang)), 0.024))
        parts.append(('mano', piel, fing))
    else:
        parts.append(('brazo', ropa, [C(P3(0.2, 0, 1.24), P3(0.24, 0.03, 0.95), 0.055), C(P3(0.24, 0.03, 0.95), P3(0.22, 0.08, 0.72), 0.05)]))
        parts.append(('mano', piel, [C(P3(0.22, 0.08, 0.72), P3(0.22, 0.1, 0.68), 0.055)]))
    c = np.array(P3(0, 0.0, 1.5)); R = 0.21 * s
    parts += head_parts(c, R, look, pelo, piel, hair_style=1 if seed == 11 else 0)
    return parts, dict(c=c, R=R, f=nrm(look), expr=expr, skin=piel, hair=pelo)

def add_person(pf, layer='figuras', key=False):
    parts, face = pf
    allp = [pt for pp_ in parts for c in pp_[2] for pt in (c[1], c[2])]
    if min(zcam(*p) for p in allp) < 1.0: return  # demasiado cerca de la camara
    d = np.mean([depth(*p) for p in allp])
    objects.append(dict(kind='person', depth=d, parts=parts, layer=layer, face=face, key=key))

def add_box(x0_, x1_, y0_, y1_, z0_, z1_, color, layer='mobiliario', faces=('top', 'front'), dshift=0.0, shade_front=0.82, kind='box'):
    polys = []
    if 'top' in faces:
        polys.append((0, color, [proj(x0_, y0_, z1_), proj(x1_, y0_, z1_), proj(x1_, y1_, z1_), proj(x0_, y1_, z1_)], 1.0))
    if 'front' in faces and sinP > 0.01:
        polys.append((0, color, [proj(x0_, y1_, z0_), proj(x1_, y1_, z0_), proj(x1_, y1_, z1_), proj(x0_, y1_, z1_)], shade_front))
    d = max(depth(x0_, y1_, z1_), depth(x0_, y0_, z1_)) + dshift
    objects.append(dict(kind=kind, depth=d, polys=polys, layer=layer))

# --- escena: la camara mira desde la mesa (donde esta la capsula) hacia el publico ---------------------------
YW = -5.0
WOOD = '#d6a878'
wall = [(0, '#f0dcc0', [proj(-9, YW - 0.25, 0), proj(12, YW - 0.25, 0), proj(12, YW - 0.25, 3.8), proj(-9, YW - 0.25, 3.8)], 0.95)]
for wx in (-3.6, -0.9, 1.8, 4.5):  # ventanas altas: papel en blanco (reserva)
    wall.append((0, 'RESERVA', [proj(wx, YW - 0.24, 2.2), proj(wx + 1.5, YW - 0.24, 2.2), proj(wx + 1.5, YW - 0.24, 3.4), proj(wx, YW - 0.24, 3.4)], 1.0))
objects.append(dict(kind='box', depth=-99, layer='mobiliario', polys=wall))
EXPR = ['atento', 'sonrisa', 'atento', 'sonrisa', 'asombro', 'sueno', 'risa', 'susurro']
for row in range(5):
    for k in range(11):
        sid = row * 20 + k
        yr = -4.2 + row * 1.0; xs = -3.1 + k * 0.62; sj = 1.0
        if CIRC == 0:  # en el Valle no hay hileras: rocas y copas sueltas, de tamanos distintos
            jr = np.random.default_rng(sid + 500)
            xs += jr.uniform(-0.2, 0.2); yr += jr.uniform(-0.18, 0.18); sj = jr.uniform(0.78, 1.32)
            if jr.random() < 0.12: continue
        elif CIRC == 1:  # todavia no es una cuadricula: se insinua el orden, no se afirma
            jr = np.random.default_rng(sid + 700)
            xs += jr.uniform(-0.09, 0.09); yr += jr.uniform(-0.08, 0.08); sj = jr.uniform(0.9, 1.12)
        add_box(xs - 0.25 * sj, xs + 0.25 * sj, yr - 0.24, yr - 0.18, 0.47, 0.78, '#c9966a', dshift=-0.4, kind='respaldo')
        add_box(xs - 0.24 * sj, xs + 0.24 * sj, yr - 0.18 * sj, yr + 0.2 * sj, 0.42, 0.47, '#d4a274', dshift=-0.35, kind='asiento')
        if (row, k) in ((4, 1), (2, 7), (1, 3), (0, 9), (3, 10)):
            continue
        child = (row, k) == (4, 6)  # Irene, primera fila, senala la mesa
        rr = np.random.default_rng(sid)
        scarf = rr.choice(PALETTE['bufanda']) if rr.random() < 0.3 else None
        clap = CIRC >= 2 and rr.random() < 0.5
        expr = 'asombro' if child else (('risa' if rr.random() < 0.5 else 'sonrisa') if clap else rr.choice(EXPR))
        lx = rr.uniform(-0.15, 0.15)
        if expr == 'susurro': lx = 0.7 if k < 10 else -0.7
        look = (0.0, 1.0, 0.12) if child else (lx, 1.0, 0.04)
        if CIRC >= 2:  # miran hacia la mesa, donde esta la camara: la cara queda de frente, no hacia el techo
            tc = nrm(CAMPOS - np.array([xs, yr, 1.1])); look = tuple(nrm(nrm(look) * 0.5 + tc * 0.5))
        s_ = (0.72 if child else rr.uniform(0.94, 1.05)) * (sj if CIRC <= 1 else 1.0)
        add_person(person_seated(xs, yr, s=s_, scarf=scarf, clap=clap, point=child, seed=sid, expr=expr, look=look), key=child)
TY = 0.7
add_box(-1.3, 1.3, TY, TY + 0.65, 0.72, 0.77, '#d9a66e', dshift=0.3)
for lx in (-1.25, 1.25):
    for ly in (TY + 0.05, TY + 0.6):
        objects.append(dict(kind='person', depth=depth(lx, ly, 0.3) - 0.01, layer='mobiliario', face=None, key=False,
                            parts=[('madera', '#a8774e', [C((lx, ly, 0.0), (lx, ly, 0.72), 0.035)])]))
CAPSULA = (0.9, TY + 0.08, 0.775)
add_box(-3.6, 3.6, 1.8, 3.6, 0, 0.3, '#c99a6a', dshift=-0.5)
add_person(person_standing(0.4, 2.1, 0.3, body=(0, -1, 0), look=(0.45, 0.75, 0.2), raise_hand=True, seed=11, expr='sonrisa'), key=True)
add_person(person_standing(-4.4, -4.3, 0.0, body=(1, 0.4, 0), look=(0.6, 0.8, 0.1), lean_x=-0.07, seed=99, expr='sueno'))

# --- papel blanco ----------------------------------------------------------------------------------------
LZ.papel()

# --- suelo en perspectiva: tablones que convergen; las juntas son las grietas del Valle ------------------------
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
X0, Y0 = xx - 800, yy - 500
u = X0 * CR + Y0 * SR; v = -X0 * SR + Y0 * CR
dz = FWD[2] + (-v / F) * UPV[2]
valid = dz < -1e-4
t = np.where(valid, -CAMPOS[2] / np.where(valid, dz, -1), 1e3)
fx = CAMPOS[0] + t * (u / F)
fy = CAMPOS[1] + t * (FWD[1] + (-v / F) * UPV[1])
ppf = F / np.maximum(t, 0.05)  # px por metro en el piso
PW = 0.3
plank = np.floor(fy / PW); frac = fy / PW - plank
joint = np.exp(-((np.minimum(frac, 1 - frac) * PW * ppf + (N_MID - 0.5) * 1.2) ** 2) / 2.0)
off = (np.sin(plank * 12.9898) * 43758.5453) % 1.0 * 2.4
ends = 0.6 * np.exp(-((((fx + off) % 2.4) - 1.2) * ppf) ** 2 / 2.0)
uu = fx * 0.82 + fy * 0.57
light = np.clip(1 - np.abs(((uu / 2.3) % 1.0) - 0.5) / 0.17, 0, 1) ** 0.7
floor_m = (valid & (fy > YW)).astype(np.float32)
light = blur(light, 6) * floor_m
# aguada de madera clara: la luz de las ventanas queda como papel en blanco
wood_n = 0.5 + 0.5 * np.sin(fx * 9 + N_MID * 14 + plank * 3.1)
rgb, al, _ = LZ.wash((0, 0, W, H), floor_m, hexc(WOOD), opacity=0.5, warp=6, soft=2, edge=0.4, rim=4, gran=0.08, var=0.35, bloom=0.5)
L['suelo'][0][:] = rgb * (0.94 + 0.08 * wood_n[..., None]); L['suelo'][1][:] = al * (1 - 0.85 * light)
jm = np.clip(np.maximum(joint, ends) * floor_m, 0, 1)
over('suelo', 0, 0, hexc(SEPIA), jm * (0.32, 0.5, 0.48)[CIRC])
L['luz'][0][:] = hexc('#f6d24a')[None, None, :]; L['luz'][1][:] = np.clip(light * 0.22 * (0.8 + 0.4 * GRAIN), 0, 1) * floor_m

# --- el Valle: casas, caminos y cultivos en las juntas --------------------------------------------------
vr = np.random.default_rng(21)
def fp(x, y): return proj(x, y, 0)
def tiny(pts, col, op=0.85, layer='valle'):
    bb = bbox_of(pts, 3)
    if bb is None: return
    m = polym(bb, pts)
    rgb, a_, _ = LZ.wash(bb, m, hexc(col), opacity=op, warp=0.6, soft=0.5, edge=0.6, rim=1, gran=0.05, var=0.15, bloom=0)
    over(layer, bb[0], bb[1], rgb, a_)
def line3(a3, b3, wm, col, op=0.6):
    a, b = proj(*a3), proj(*b3)
    bb = bbox_of([a, b], 4)
    if bb is None: return
    w = max(0.6, wm * ppm(a3[0], a3[1], 0))
    m = capm(bb, a, b, w)
    rgb, a_, _ = LZ.wash(bb, m, hexc(col), opacity=op, warp=1, soft=0.7, edge=0.3, rim=1, gran=0.1, var=0.1, bloom=0)
    over('valle', bb[0], bb[1], rgb, a_)

NCL = 160 if CIRC == 0 else 300
ROOFS = ['#d9653f', '#e08a3a', '#c4503a', '#e6b05a', '#9a6ab0', '#4f93c2']
for i in range(NCL):
    if CIRC == 0:
        px_, py_ = int(vr.uniform(40, W - 40)), int(vr.uniform(40, H - 40))
        if floor_m[py_, px_] < 0.5: continue
        jx = float(fx[py_, px_]); jy = math.floor(float(fy[py_, px_]) / PW) * PW
    else:
        jx = vr.uniform(-6.5, 9.5); jy = YW + vr.integers(1, 32) * PW
    sx_, sy_ = fp(jx, jy)
    if not (0 < sx_ < W and 0 < sy_ < H): continue
    lit = light[int(sy_), int(sx_)]
    n = vr.integers(5, 13) if CIRC == 0 else vr.integers(3, 8)
    sc = (1.0, 1.9, 1.4)[CIRC]
    hx = jx - 0.08 * sc
    xs_h = []
    for j in range(n):  # casitas a lo largo de la grieta: techo a dos aguas visto desde arriba
        w_ = vr.uniform(0.012, 0.022) * sc; d_ = vr.uniform(0.009, 0.014) * sc
        side = vr.choice([-1, 1]); y1 = jy + side * vr.uniform(0.004, 0.012) * sc
        hx += w_ * vr.uniform(1.1, 1.8); xs_h.append(hx)
        roof = vr.choice(ROOFS)
        tiny([fp(hx, y1 - d_ / 2 + 0.003), fp(hx + w_, y1 - d_ / 2 + 0.003), fp(hx + w_, y1 + d_ / 2 + 0.003), fp(hx, y1 + d_ / 2 + 0.003)], '#9d8fb8', 0.35)
        tiny([fp(hx, y1 - d_ / 2), fp(hx + w_, y1 - d_ / 2), fp(hx + w_, y1), fp(hx, y1)], mix(roof, '#ffffff', 0.25))
        tiny([fp(hx, y1), fp(hx + w_, y1), fp(hx + w_, y1 + d_ / 2), fp(hx, y1 + d_ / 2)], mix(roof, '#5a2a20', 0.2))
    # camino por la grieta que une las casas, y un puente hacia la grieta vecina
    line3((jx - 0.12 * sc, jy, 0), (hx + 0.1 * sc, jy, 0), 0.0025 * sc, '#c9a46a', 0.7)
    if vr.random() < 0.5:
        bx_ = jx + vr.uniform(-0.05, 0.1); line3((bx_, jy, 0), (bx_ + vr.uniform(-0.04, 0.04), jy + vr.choice([-1, 1]) * PW, 0), 0.0018 * sc, '#b98a52', 0.5)
    if lit > 0.3 or vr.random() < 0.25:  # cultivos en surcos donde cae la luz
        cx0 = jx + vr.uniform(-0.05, 0.1); cy0 = jy + vr.choice([-1, 1]) * vr.uniform(0.04, 0.09)
        wf, hf = vr.uniform(0.04, 0.08) * sc, vr.uniform(0.025, 0.04) * sc
        tiny([fp(cx0, cy0), fp(cx0 + wf, cy0), fp(cx0 + wf, cy0 + hf), fp(cx0, cy0 + hf)], '#c6e07a', 0.25)
        for q in range(4):
            yq = cy0 + hf * (q + 0.5) / 4
            line3((cx0 + 0.004, yq, 0), (cx0 + wf - 0.004, yq, 0), 0.0012 * sc, '#6f9a3e', 0.7)

TOCAM = None
FOLLAJE = CIRC == 0          # circulo 0: copas = follaje, asientos = rocas
AMBIG = CIRC == 1            # circulo 1: troncos con bandas, copas entre hoja y pelo
ROSTROS = CIRC >= 2          # los rostros se ganan desde el circulo 2
FOLIAGE = ['#7fae5a', '#9cc46a', '#6a9e58', '#b5cf6b', '#5f9470', '#8fbf8a']
ROCK = '#b9b3a6'
BARK = '#a8825e'

def mat_style(mat, col, caps, seed):
    """devuelve el color del material en este circulo, o None si no se pinta"""
    rmax = max(c[3] for c in caps)
    if FOLLAJE:
        if mat in ('pant', 'mano', 'brazo'): return None
        if mat in ('pelo', 'ropa', 'bufanda', 'piel'): return FOLIAGE[(hash(mat) + seed) % len(FOLIAGE)]
        return col
    if AMBIG:
        if mat in ('pant', 'mano', 'brazo'): return None
        if mat == 'pelo': return mix(col, FOLIAGE[seed % len(FOLIAGE)], 0.55)
        if mat == 'piel': return mix(col, '#b5b77a', 0.55)
        if mat == 'ropa': return mix(col, BARK, 0.45)
        return col
    return col

def draw_face(fc):
    c, R, f, expr, skin = fc['c'], fc['R'], fc['f'], fc['expr'], fc['skin']
    up = np.array([0, 0, 1.0]); rgt = nrm(np.cross(f, up)); uu_ = nrm(np.cross(rgt, f))
    tocam = nrm(CAMPOS - np.asarray(c))
    def pt(ex, ey, out=1.0):
        zz = math.sqrt(max(0.0, 1 - ex * ex - ey * ey))
        n = f * zz + rgt * ex + uu_ * ey
        return np.asarray(c) + R * out * n, float(np.dot(n, tocam))
    Rp = R * ppm(*c)
    if Rp < 7: return
    bb = bbox_of([proj(*c)], Rp + 8)
    if bb is None: return
    lay = 'rostros'
    def blob(m, col, op, edge=0.5, soft=0.6, bloom=0.0):
        rgb, al, _ = LZ.wash(bb, m, hexc(col), opacity=op, warp=0.7, soft=soft, edge=edge, rim=1, gran=0.04, var=0.08, bloom=bloom)
        over(lay, bb[0], bb[1], rgb, al)
    def stroke(points, w, col, alpha=0.92):
        pp = [proj(*p) for p, vv in points if vv > 0.05]
        if not pp: return
        if len(pp) == 1: pp = pp * 2
        m = np.zeros((bb[3], bb[2]), np.float32)
        for a_, b_ in zip(pp[:-1], pp[1:]): m = np.maximum(m, capm(bb, a_, b_, w))
        blob(m, col, alpha)
    def ellipse(ex, ey, rr, col, alpha=0.95, squash=1.0, edge=0.5, soft=0.6, bloom=0.0):
        p3, vv = pt(ex, ey)
        if vv < 0.08: return
        px, py = proj(*p3); rw = rr * Rp; rh = max(0.7, rw * min(1.0, vv * 1.15) * squash)
        blob(LZ.ell(bb, (px, py), rw, rh), col, alpha, edge, soft, bloom)
    lw = max(0.8, 0.032 * Rp)
    for sx in (-1, 1):  # mejillas en mancha
        ellipse(sx * 0.55, -0.25, 0.2, '#f2704f', 0.42, 0.8, edge=1.0, soft=1.5, bloom=0.5)
    if Rp > 14:  # pecas
        for sx in (-1, 1):
            for q in range(3): ellipse(sx * (0.38 + 0.08 * q), -0.12 - 0.05 * (q % 2), 0.025, '#b4613a', 0.75)
    for sx in (-1, 1):
        ex, ey = sx * 0.35, 0.02
        if expr in ('sueno', 'risa'):
            k = -1 if expr == 'sueno' else 1
            stroke([pt(ex + t_, ey + k * 0.08 * (1 - (t_ / 0.15) ** 2)) for t_ in np.linspace(-0.15, 0.15, 7)], lw * 1.2, '#2a1810')
        else:
            big = 0.25 if expr == 'asombro' else 0.22
            ellipse(ex, ey, big, '#ffffff', 0.97, 1.1)
            ellipse(ex, ey - 0.02, big * 0.8, '#8a5130', 0.95, 1.1, edge=1.0)
            ellipse(ex, ey - 0.02, big * 0.4, '#2a1810', 0.95, 1.1)
            ellipse(ex + 0.05, ey + 0.06, big * 0.2, '#ffffff', 0.98)
            stroke([pt(ex + big * math.cos(a_), ey + big * 1.05 * math.sin(a_)) for a_ in np.linspace(math.pi * 0.9, math.pi * 0.1, 7)], lw * 1.2, '#2a1810')
        lift = 0.08 if expr == 'asombro' else 0.0
        stroke([pt(ex - 0.13, 0.33 + lift), pt(ex, 0.37 + lift), pt(ex + 0.13, 0.33 + lift)], lw * 0.9, '#6e4128', 0.85)
    ellipse(0.0, -0.12, 0.09, '#f2875f', 0.55, 0.8, soft=1.0)
    if expr in ('sonrisa', 'risa'):  # boca abierta con dientes
        wdt = 0.3 if expr == 'sonrisa' else 0.36; dep = 0.2 if expr == 'sonrisa' else 0.27
        upl = [pt(t_ * wdt, -0.36 + 0.06 * t_ * t_) for t_ in np.linspace(-1, 1, 9)]
        low = [pt(t_ * wdt, -0.36 + 0.06 * t_ * t_ - dep * (1 - t_ * t_) ** 0.8) for t_ in np.linspace(1, -1, 9)]
        poly2 = [proj(*p) for p, vv in upl + low if vv > 0.05]
        if len(poly2) > 4:
            blob(polym(bb, poly2), '#8f2f2a', 0.95)
            teeth = [proj(*p) for p, vv in [pt(t_ * wdt * 0.9, -0.37 + 0.05 * t_ * t_) for t_ in np.linspace(-1, 1, 7)] +
                     [pt(t_ * wdt * 0.8, -0.37 - dep * 0.38) for t_ in np.linspace(1, -1, 7)] if vv > 0.05]
            if len(teeth) > 4: blob(polym(bb, teeth), '#ffffff', 0.95)
            stroke(upl, lw * 0.8, '#2a1810', 0.8)
    elif expr == 'atento':
        stroke([pt(t_, -0.38 - 0.05 * (1 - (t_ / 0.16) ** 2)) for t_ in np.linspace(-0.16, 0.16, 6)], lw, '#7a2b25')
    elif expr == 'asombro':
        ellipse(0.0, -0.42, 0.1, '#8f2f2a', 0.95, 1.3)
    elif expr == 'sueno':
        stroke([pt(t_, -0.4) for t_ in np.linspace(-0.08, 0.08, 3)], lw, '#7a2b25')
    elif expr == 'susurro':
        stroke([pt(t_, -0.38 + 0.03 * t_ / 0.1) for t_ in np.linspace(-0.1, 0.1, 4)], lw, '#7a2b25')
        ellipse(0.12, -0.38, 0.05, '#8f2f2a')

# --- objetos ordenados por profundidad -------------------------------------------------------------------
objects.sort(key=lambda o: o['depth'])
shadow_m = np.zeros((H, W), np.float32)
CHAR_KW = {0: dict(opacity=0.66, edge=1.0, rim=2.5, gran=0.08, var=0.3, reserve=0.55, bloom=0.6),
           1: dict(opacity=0.68, edge=1.0, rim=2.2, gran=0.06, var=0.25, reserve=0.6, bloom=0.45),
           2: dict(opacity=0.68, edge=0.95, rim=2.0, gran=0.05, var=0.18, reserve=0.65, bloom=0.3)}[CIRC]
keys = []
for o in objects:
    if o['kind'] in ('box', 'respaldo', 'asiento'):
        if o['kind'] == 'respaldo' and (FOLLAJE or AMBIG): continue  # respaldos: no existen como roca
        for _, col, pts, shade in o['polys']:
            if col == 'RESERVA':
                bb = bbox_of(pts, 6)
                if bb: knockout(['mobiliario'], bb[0], bb[1], blur(polym(bb, pts), 1.5) * 0.92)
                continue
            if o['kind'] in ('respaldo', 'asiento') and (FOLLAJE or AMBIG):
                cxp = np.mean([p[0] for p in pts]); cyp = np.mean([p[1] for p in pts])
                rw = (max(p[0] for p in pts) - min(p[0] for p in pts)) * 0.55; rh = (max(p[1] for p in pts) - min(p[1] for p in pts)) * 0.6
                rr = np.random.default_rng(abs(int(cxp * 7 + cyp * 13)))
                if FOLLAJE:  # roca
                    pts = [(cxp + math.cos(t_) * rw * rr.uniform(0.7, 1.15), cyp + math.sin(t_) * rh * rr.uniform(0.7, 1.15)) for t_ in np.linspace(0, 2 * math.pi, 11)[:-1]]
                    col = ROCK
                else:  # medio roca: contorno de piedra apenas cuadrado, color de roca
                    pts = [(cxp + math.cos(t_) * rw * rr.uniform(0.82, 1.08) * (1 + 0.18 * abs(math.cos(2 * t_))), cyp + math.sin(t_) * rh * rr.uniform(0.82, 1.08) * (1 + 0.18 * abs(math.sin(2 * t_))))
                           for t_ in np.linspace(0, 2 * math.pi, 13)[:-1]]
                    col = mix(col, ROCK, 0.75)
            bb = bbox_of(pts, 10)
            if bb is None: continue
            m = polym(bb, pts)
            rgb, al, mw = wash(bb, m, hexc(col) * shade, opacity=0.5, edge=0.8, rim=2.5, gran=0.08, var=0.3, reserve=0.5, bloom=0.4)
            knockout(OBJ_LAYERS, bb[0], bb[1], mw * 0.9)
            knockout(FLOOR_LAYERS, bb[0], bb[1], mw * 0.6)
            over(o['layer'], *bb[:2], rgb, al)
            if CIRC >= 1 and o['depth'] > -50:
                LZ.contour('tinta', bb, m, alpha=0.35 + 0.15 * CIRC, width=1.0, broken=0.25)
        continue
    # personas / piezas con capsulas
    parts = []
    for pp_ in o['parts']:
        mat, col, caps = pp_[:3]
        dps = [depth(*c[1]) / 2 + depth(*c[2]) / 2 for c in caps]
        parts.append((np.mean(dps) + (0.05 if mat == 'pelo_cap' else 0), mat, col, caps, pp_[3] if len(pp_) > 3 else None))
    allpts = [c[k] for _, _, _, caps, _ in parts for c in caps for k in (1, 2)]
    sc_ = max(ppm(*p) for p in allpts)
    pts2 = [proj(*p) for p in allpts]
    bb = bbox_of(pts2, 0.3 * sc_ + 24)
    if bb is None: continue
    union = np.zeros((bb[3], bb[2]), np.float32); hairm = np.zeros_like(union)
    pseed = int(abs(o['depth']) * 1000) % 97
    for _, mat, col, caps, info in sorted(parts, key=lambda t_: t_[0]):
        col = mat_style('pelo' if mat == 'pelo_cap' else mat, col, caps, pseed)
        if col is None: continue
        if mat == 'pelo_cap':
            m = hair_cap_mask(bb, info, pseed, full=FOLLAJE or AMBIG)  # copa: el disco entero
            mat = 'pelo'
        else:
            m = np.zeros_like(union)
            for c in caps:
                a2, b2 = proj(*c[1]), proj(*c[2])
                rpx = max(c[3] * ppm(*[(c[1][q] + c[2][q]) / 2 for q in range(3)]), 0.8)
                m = np.maximum(m, capm(bb, a2, b2, rpx))
        kw = dict(CHAR_KW)
        if mat == 'piel': kw.update(reserve=0.2, bloom=0.2, var=0.12)
        if o['layer'] == 'mobiliario': kw.update(opacity=0.5, reserve=0.3)
        rgb, al, mw = wash(bb, m, hexc(col), **kw)
        knockout(OBJ_LAYERS, bb[0], bb[1], np.clip(mw * 1.3, 0, 1) * 0.9)
        knockout(FLOOR_LAYERS, bb[0], bb[1], mw * 0.7)
        over(o['layer'], bb[0], bb[1], rgb, al)
        if not FOLLAJE and o['layer'] == 'figuras':
            LZ.contour('tinta', bb, m, alpha=0.3 if AMBIG else 0.6, width=1.0, broken=0.3 if AMBIG else 0.08)
        union = np.maximum(union, m)
        if mat == 'pelo': hairm = np.maximum(hairm, m)
    for _, mat, col, caps, _ in parts:  # sombra sobre el piso (luz desde la derecha, arriba)
        if mat_style(mat, col, caps, pseed) is None: continue
        for c in caps:
            a3, b3 = c[1], c[2]
            sa = proj(a3[0] + 0.3 * a3[2], a3[1] + 0.5 * a3[2], 0); sb = proj(b3[0] + 0.3 * b3[2], b3[1] + 0.5 * b3[2], 0)
            rr_ = c[3] * ppm(a3[0], a3[1], 0)
            sbb = bbox_of([sa, sb], rr_ + 3)
            if sbb: shadow_m[sbb[1]:sbb[1] + sbb[3], sbb[0]:sbb[0] + sbb[2]] = np.maximum(shadow_m[sbb[1]:sbb[1] + sbb[3], sbb[0]:sbb[0] + sbb[2]], capm(sbb, sa, sb, rr_))
    if o['layer'] == 'figuras' and union.sum() > 30:
        if FOLLAJE:  # copas: hojas en toques, y el agua verde-amarilla que se escapa
            lr = np.random.default_rng(pseed + 5)
            ys_, xs_ = np.nonzero(union > 0.6)
            for _ in range(min(120, len(xs_) // 30 + 10)):
                i = lr.integers(0, len(xs_)); px, py = xs_[i] + bb[0], ys_[i] + bb[1]
                rr_ = lr.uniform(0.012, 0.03) * sc_
                m = capm(bb, (px, py), (px + lr.uniform(-1, 1) * rr_, py + lr.uniform(-1, 1) * rr_), rr_)
                col = lr.choice(['#5f8a3e', '#9cc46a', '#c6e07a', '#4f7a3a', '#8fbf8a', '#f6d24a'])
                rgb, al, _ = LZ.wash(bb, m, hexc(col), opacity=0.5, warp=2, soft=1.0, edge=0.8, rim=1.5, gran=0.05, bloom=0.2)
                over('figuras', bb[0], bb[1], rgb, al * union)
            LZ.halo('halos', bb, union, seed=pseed, amt=0.35, spread=0.08 * sc_, colors=['#c6e07a', '#9ed9c8', '#f6d24a'], inside=0.3)
        elif AMBIG:
            LZ.halo('halos', bb, hairm, seed=pseed, amt=0.25, spread=0.06 * sc_, colors=['#c6e07a', '#9ed9c8', '#f6d24a'], inside=0.2)
        else:
            LZ.halo('halos', bb, hairm, seed=pseed, amt=0.5 if o.get('key') else 0.3, spread=0.12 * sc_ if o.get('key') else 0.07 * sc_, inside=0.25)
        if o.get('key'): keys.append((bb, union))
    if ROSTROS and o.get('face') is not None:
        draw_face(o['face'])

# sombras frias sobre el piso (lavado lila)
srgb, sal, _ = LZ.wash((0, 0, W, H), shadow_m, hexc('#a99cc8'), opacity=(0.08, 0.1, 0.16)[CIRC], warp=4, soft=3, edge=0.5, rim=3, bloom=0.3)
L['sombras'][0][:] = srgb; L['sombras'][1][:] = sal * (L['suelo'][1] > 0.02)

# la capsula: una chispa diminuta en el borde de la mesa
cx_, cy_ = proj(*CAPSULA)
bb = bbox_of([(cx_, cy_)], 14) or (0, 0, 2, 2)
m = capm(bb, (cx_, cy_), (cx_, cy_), 3.0)
glow = blur(capm(bb, (cx_, cy_), (cx_, cy_), 7.0), 3)
over('figuras', bb[0], bb[1], hexc('#8fc7e8'), glow * 0.5)
over('figuras', bb[0], bb[1], hexc('#fffdf5'), m)
over('tinta', bb[0], bb[1], hexc('#2f4a5c'), np.clip(4 * blur(m, 1) * (1 - blur(m, 1)), 0, 1) * 0.8)

# --- la gente del Valle vista desde arriba: luz ---------------------------------------------
if CIRC >= 1:
    va = L['valle'][1] * (L['figuras'][1] < 0.3) * (L['mobiliario'][1] < 0.5)
    sp = (LZ.vnoise(2, 77) > (0.8 if CIRC == 1 else 0.8)).astype(np.float32)
    spark = blur(va * sp, 1) * 3.0
    glow = blur(va, 6 if CIRC == 1 else 9) * (1.3 if CIRC == 1 else 1.4)
    if CIRC >= 2:  # mancha gris que respira, sobre las juntas habitadas
        smudge = blur(va, 22) * 2.2
        over('valle', 0, 0, hexc('#a9a3b0'), np.clip(smudge, 0, 0.3))
    a_ = np.clip(spark + glow, 0, 1)
    L['valle_luz'][0][:] = hexc('#ffd27a')[None, None, :] * (0.85 + 0.3 * GRAIN[..., None])
    L['valle_luz'][1][:] = a_ * (0.95 if CIRC == 1 else 0.9)

# --- salpicaduras y goteos (con medida: alrededor de los personajes clave y en los bordes) ---
sr = np.random.default_rng(300 + CIRC)
for i, (kb, um) in enumerate(keys):
    ys_, xs_ = np.nonzero(um > 0.5)
    if len(xs_) == 0: continue
    cxk, cyk = xs_.mean() + kb[0], ys_.min() + kb[1] + 0.25 * (ys_.max() - ys_.min())
    LZ.splat('salpicaduras', cxk, cyk, 0.6 * max(kb[2], kb[3]), 40, seed=400 + i, size=(1.0, 3.5), alpha=0.7)
for k in range(10):  # salpicaduras sueltas cerca del margen
    ex_ = sr.choice([sr.uniform(40, 220), sr.uniform(W - 220, W - 40)]); ey_ = sr.uniform(60, H - 60)
    LZ.splat('salpicaduras', ex_, ey_, 70, 12, seed=500 + k, size=(1.0, 3.2), alpha=0.6, colors=PASTEL if CIRC else ['#c6e07a', '#9ed9c8', '#f6d24a'])
LZ.drips('salpicaduras', [(sr.uniform(80, W - 80), H - sr.uniform(60, 120)) for _ in range(7)], seed=600 + CIRC, length=(25, 70), alpha=0.45,
         colors=['#d6a878', '#c6e07a', '#9ed9c8'] if CIRC == 0 else PASTEL)

# --- rotulo ------------------------------------------------------------------------------------------------
TITLES = {0: ('Círculo 0 · El Valle', '90° · factor 1 · a escala del Valle: copas, rocas y grietas habitadas'),
          1: ('Círculo 1 · Los relojes', '70° · factor ×12 · troncos con bandas de color y copas que no se deciden'),
          2: ('Círculo 2 · El aplauso', '45° · factor ×1.000.000 · ya son personas: caras, aplausos y una niña que nos señala')}
t1, t2 = TITLES[CIRC]
if DETALLE: t1, t2 = t1 + ' · detalle', 'primera fila; abajo, la gente del Valle ya solo se ve como luz'
im = Image.new('RGBA', (W, H), (0, 0, 0, 0)); dr = ImageDraw.Draw(im)
f1 = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 40)
f2 = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 22)
w1 = dr.textlength(t1, font=f1); w2 = dr.textlength(t2, font=f2)
dr.text((W - 60 - w1, H - 112), t1, font=f1, fill=(84, 52, 34, 235)); dr.text((W - 60 - w2, H - 64), t2, font=f2, fill=(84, 52, 34, 210))
ra = np.asarray(im, np.float32) / 255
L['rotulo'][0][:] = ra[..., :3]; L['rotulo'][1][:] = ra[..., 3]

LZ.margen(keep=('papel', 'rotulo', 'salpicaduras'), pad=26)
preview = LZ.compose()
base = f'circulo{CIRC}' + ('_detalle' if DETALLE else '')
preview.save(os.path.join(OUT, f'{base}_vista_previa.png'))
ldir = os.path.join(OUT, f'{base}_capas'); os.makedirs(ldir, exist_ok=True)
LZ.export_ora(os.path.join(OUT, f'{base}.ora'), base, preview, ldir)
print('ok', base)
