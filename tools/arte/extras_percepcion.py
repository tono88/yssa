"""Encargos del playtest de percepcion (estilo de sprites vigente):
1) Noa: bebe sola y en brazos de Clara (reposo, 2 cuadros) y su estela de fantasma.
2) Narrador de espaldas en alta resolucion (256 y 512 px) para el primer plano de la mirada.
3) Destello de silueta para dentro de los enjambres: una figura apenas insinuada, 3 cuadros.
Uso: python3 extras_percepcion.py <carpeta_salida>
"""
import sys, os, math, json
import numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
from estilo import Lienzo, hexc, blur

OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
src = open(os.path.join(HERE, 'sprites.py')).read().split('ANIMS = []')[0]
_argv = sys.argv; sys.argv = [sys.argv[0], '/tmp/_spr']; G = {'__file__': os.path.join(HERE, 'sprites.py')}
exec(compile(src, 'sprites_base', 'exec'), G); sys.argv = _argv
draw, CH, FEET, Frame0, down = G['draw'], G['CH'], G['FEET'], G['Frame'], G['down']

def hd(K):
    """el mismo dibujo pintado K veces mas grande (no se amplia: se repinta con mas pixeles)"""
    class FrameK(Frame0):
        def __init__(self):
            self.LZ = Lienzo(256 * K, 256 * K, ['papel', 'cuerpo', 'rostro', 'tinta'], {'papel': 'svg:src-over', 'rostro': 'svg:src-over'}, seed=4)
            self.sil = np.zeros((256 * K, 256 * K), np.float32)
        def shape(self, kind, data):
            S = lambda p: (p[0] * K, p[1] * K)
            if kind == 'c': a, b, r = data; return Frame0.shape(self, 'c', (S(a), S(b), r * K))
            if kind == 'e':
                c, rx, ry = data[:3]; rot = data[3] if len(data) > 3 else 0.0
                return Frame0.shape(self, 'e', (S(c), rx * K, ry * K, rot))
            return Frame0.shape(self, 'p', [S(p) for p in data])
        def paint(self, col, shapes, **kw):
            for key, dv in (('warp', 1.6), ('soft', 0.8), ('rim', 2.0)):
                kw[key] = kw.get(key, dv) * K
            LZ = self.LZ; orig = LZ.contour
            LZ.contour = lambda layer, bb, m, **a: orig(layer, bb, m, **{**a, 'width': a.get('width', 1.0) * K, 'warp': a.get('warp', 1.2) * K})
            try: Frame0.paint(self, col, shapes, **kw)
            finally: LZ.contour = orig
    return FrameK


def to_img(fr, size):
    return Image.fromarray((down(fr, size) * 255 + 0.5).astype(np.uint8), 'RGBA')

meta = {}
# ---------- 2) narrador de espaldas en alta ----------
for size, K in ((256, 2), (512, 4)):
    G['Frame'] = hd(K)
    frs = [draw(CH['narrador'], 'arriba', idle=i).rgba() for i in (0, 1)]
    G['Frame'] = Frame0
    sheet = Image.new('RGBA', (size * 2, size), (0, 0, 0, 0))
    for i, fr in enumerate(frs): sheet.paste(to_img(fr, size), (i * size, 0))
    sheet.save(f'{OUT}/narrador_espaldas_{size}.png')
    meta[f'narrador_espaldas_{size}'] = dict(celda=[size, size], ancla_pies=[size // 2, round(FEET / 256 * size)], cuadros=2, fps=2,
                                             nota='de espaldas, reposo (respira). Repintado a %d px de trabajo, no ampliado.' % (256 * K))
    print('narrador', size, flush=True)

# ---------- 1) Noa ----------
def noa_paint(F, cx, cy, s=1.0, idle=0):
    """bebe envuelto: manta rosa, carita con ojos cerrados, mechoncito"""
    b = 1 + 0.02 * idle
    F.paint('#f7b6c2', [('e', ((cx, cy + 6 * s), 24 * s, 17 * s * b, 0.25))], opacity=0.7)            # manta
    F.paint('#f2a7b4', [('e', ((cx + 12 * s, cy + 12 * s), 12 * s, 8 * s, 0.3))], opacity=0.5, ink=0.5)  # pliegue
    F.paint('#f0c4a0', [('e', ((cx - 10 * s, cy - 6 * s), 12 * s, 11 * s))], opacity=0.75)              # cabeza
    F.paint('#7a4a2a', [('e', ((cx - 13 * s, cy - 16 * s), 6 * s, 3 * s, -0.4))], opacity=0.8, ink=0.4)   # mechon
    for dx in (-15, -6):
        F.line([(cx + (dx - 2) * s, cy - 5 * s), (cx + dx * s, cy - 3.5 * s), (cx + (dx + 2) * s, cy - 5 * s)], 0.9 * s)
    F.dot((cx - 17 * s, cy - 1 * s), 2.4 * s, 1.6 * s, '#f0889a', op=0.35)
    F.dot((cx - 4 * s, cy - 1 * s), 2.4 * s, 1.6 * s, '#f0889a', op=0.35)

def clara_con_noa(idle):
    F = draw(CH['clara'], 'abajo', idle=idle)
    ys, xs = np.nonzero(F.sil > 0.5); top, bot = ys.min(), ys.max(); cx = (xs.min() + xs.max()) / 2
    cy = top + (bot - top) * 0.5
    noa_paint(F, cx + 4, cy - 4, 1.3, idle)
    F.paint(CH['clara']['ropa'], [('c', ((cx - 26, cy - 4), (cx + 14, cy + 18), 6.5))], opacity=0.7)   # brazo que la sostiene
    F.paint(CH['clara']['piel'], [('e', ((cx + 16, cy + 18), 5.5, 5))], opacity=0.75)
    return F.rgba()

def noa_sola(idle):
    F = Frame0()
    F.paint('#c9bfae', [('e', ((128, 240), 34, 8))], ink=0, opacity=0.25, solid=False, layer='cuerpo')   # sombra
    noa_paint(F, 132, 218, 1.5, idle)
    return F.rgba()

NOA = {'noa_sola_reposo': [noa_sola(i) for i in (0, 1)], 'clara_con_noa_reposo': [clara_con_noa(i) for i in (0, 1)]}
# estela de fantasma de Noa: siempre fantasma (familia). En brazos: la estela es la de Clara con Noa; sola: casi no se mueve, titila.
CAL = hexc('#f6dcb0')
def ghost(frames, n, dx, a0, tk, seed):
    LZ = Lienzo(384, 256, ['papel', 'g'], {'g': 'svg:src-over'}, seed=5); r = np.random.default_rng(seed)
    for i in range(n):
        t = i / max(1, n - 1); fr = frames[i % len(frames)]
        al = (a0 + (1 - a0) * t ** 1.5) * (1 - 0.25 * r.random() * (1 - t))
        rgb = fr[..., :3] * (1 - (tk * (1 - t) + 0.15)) + CAL * (tk * (1 - t) + 0.15)
        a = blur(fr[..., 3], 3 * (1 - t) + 0.3) * al
        x0 = int(288 + dx * (i - n + 1) - 128)
        xs, xe = max(0, x0), min(384, x0 + 256)
        LZ.over('g', xs, 0, np.clip(rgb[:, xs - x0:xe - x0], 0, 1), np.clip(a[:, xs - x0:xe - x0], 0, 1))
    rgb, a = LZ.L['g']; return np.dstack([np.clip(rgb, 0, 1), np.clip(a, 0, 1)])
clara_walk = []
for f in range(4):
    F = draw(CH['clara'], 'derecha', fase=f)
    ys, xs = np.nonzero(F.sil > 0.5); cy = ys.min() + (ys.max() - ys.min()) * 0.5; cx = (xs.min() + xs.max()) / 2
    noa_paint(F, cx + 8, cy - 4, 1.3, f % 2)
    clara_walk.append(F.rgba())
GH = {
    'noa_sola_c2': [ghost(NOA['noa_sola_reposo'][i % 2:] + NOA['noa_sola_reposo'][:i % 2], 3, 6, 0.2, 0.6, 30 + i) for i in range(4)],
    'clara_con_noa_c1_caminar_derecha': [ghost(clara_walk[f:] + clara_walk[:f], 2, 30, 0.35, 0.3, 40 + f) for f in range(4)],
    'clara_con_noa_c2_caminar_derecha': [ghost(clara_walk[f:] + clara_walk[:f], 4, 50, 0.12, 0.65, 50 + f) for f in range(4)],
}
q = [ghost([NOA['clara_con_noa_reposo'][i]], 1, 0, 1.0, 0.75, 60 + i) for i in (0, 1)]
for x in q: x[..., 3] *= 0.45
GH['clara_con_noa_c3_quieto'] = q
print('noa', flush=True)

# ---------- 3) destello de silueta en el enjambre ----------
sil_src = draw(CH['joel'], 'abajo', idle=0)
silm = blur(sil_src.sil, 2.5)
DEST = []
for k, a in enumerate((0.18, 0.45, 0.2)):
    rgb = np.ones((256, 256, 3), np.float32) * hexc('#fff3c8')
    core = np.clip(silm * 1.3, 0, 1) * a
    glow_ = blur(silm, 10) * a * 0.8
    al = np.clip(np.maximum(core, glow_), 0, 1)
    rgb = rgb * (1 - glow_[..., None] * 0.3) + hexc('#f6d24a') * glow_[..., None] * 0.3
    DEST.append(np.dstack([np.clip(rgb, 0, 1), al]))
print('destello', flush=True)

# ---------- hojas ----------
def sheet_of(anims, cw, chh, size_h, name, anchor_work, note):
    rows = list(anims.items())
    cwo, cho = round(cw / 256 * size_h), size_h
    sh = Image.new('RGBA', (4 * cwo, len(rows) * cho), (0, 0, 0, 0)); m = {}
    for r_, (an, frames) in enumerate(rows):
        for c_, fr in enumerate(frames):
            a = fr[..., 3:4]; pm = np.concatenate([fr[..., :3] * a, a], -1)
            im = Image.fromarray((pm * 255 + 0.5).astype(np.uint8), 'RGBA').resize((cwo, cho), Image.LANCZOS)
            arr = np.asarray(im, np.float32) / 255; al = arr[..., 3:4]
            rgb = np.where(al > 1e-3, arr[..., :3] / np.maximum(al, 1e-3), 0)
            sh.paste(Image.fromarray((np.concatenate([np.clip(rgb, 0, 1), al], -1) * 255 + 0.5).astype(np.uint8), 'RGBA'), (c_ * cwo, r_ * cho))
        m[an] = dict(fila=r_, cuadros=len(frames), fps=3 if 'destello' in an else 8 if 'caminar' in an else 2, bucle='destello' not in an)
    sh.save(f'{OUT}/{name}_{size_h}.png')
    json.dump(dict(celda=[cwo, cho], ancla_pies=[round(anchor_work[0] / 256 * size_h), round(anchor_work[1] / 256 * size_h)], columnas=4, animaciones=m, nota=note),
              open(f'{OUT}/{name}_{size_h}.json', 'w'), ensure_ascii=False, indent=1)
    bg = Image.new('RGBA', sh.size, (253, 251, 246, 255)); bg.alpha_composite(sh); bg.convert('RGB').save(f'{OUT}/{name}_vista_previa.png')
for s in (128, 64):
    sheet_of(NOA, 256, 256, s, 'noa', (128, FEET), 'Noa sola (bebe en su manta) y Clara con Noa en brazos, reposo. Mismo formato que personajes_*.png.')
    sheet_of(GH, 384, 256, s, 'noa_estelas', (288, FEET), 'Estela de fantasma de Noa (siempre fantasma). Mismo formato que estelas_*.png: la pose actual en el ancla, la estela atras.')
    sheet_of({'destello_silueta': DEST}, 256, 256, s, 'destello', (128, FEET), 'Destello de silueta dentro de un enjambre: 3 cuadros sin bucle (aparece, se insinua, se apaga). Ponerlo en el ancla del enjambre.')
json.dump(meta, open(f'{OUT}/narrador_espaldas.json', 'w'), ensure_ascii=False, indent=1)
print('listo')
