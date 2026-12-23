"""Pasa un dibujo vectorial de Inkscape (SVG por capas) a lapiz sobre acuarela, en el estilo de la guia.
Cada <g id> del SVG es una capa. Las capas de color se pintan como aguadas (borde de pigmento, flores,
blancos reservados); 'sombras*' son veladuras; 'mejillas' es una mancha humeda; 'lineas*' es el trazo de
lapiz (grafito con grano de papel, doble pasada suelta); 'brillos' es blanco opaco encima.
Uso: python3 lapiz.py dibujo.svg salida.png [--sin-halo] [--dpi 192]
Tambien guarda salida.ora con las capas.
"""
import sys, os, subprocess, tempfile, math, re
import numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
from estilo import Lienzo, hexc, blur, smooth, PASTEL

args = [a for a in sys.argv[1:] if not a.startswith('--')]
SVG, OUTP = args[0], args[1]
HALO = '--sin-halo' not in sys.argv
DPI = int(sys.argv[sys.argv.index('--dpi') + 1]) if '--dpi' in sys.argv else 192
GRAF = '#3b2a22'

src = open(SVG).read()
ids = re.findall(r'<g id="([^"]+)" inkscape:groupmode="layer"', src)
tmp = tempfile.mkdtemp()
# trazo mas fino que en el vector: el lapiz afina las lineas
src = re.sub(r'stroke-width="([0-9.]+)"', lambda m: 'stroke-width="%.2f"' % (float(m.group(1)) * 0.72), src)
open(f'{tmp}/d.svg', 'w').write(src); SVG = f'{tmp}/d.svg'
acts = ';'.join(f'export-id:{i};export-id-only;export-area-page;export-dpi:{DPI};export-background-opacity:0;export-filename:{tmp}/{i}.png;export-do' for i in ids)
subprocess.run(['inkscape', SVG, f'--actions={acts}'], stderr=subprocess.DEVNULL, stdout=subprocess.DEVNULL, check=True)
LAY = {i: np.asarray(Image.open(f'{tmp}/{i}.png').convert('RGBA'), np.float32) / 255 for i in ids}
H, W = next(iter(LAY.values())).shape[:2]
k = DPI / 96.0

ORDER = ['papel', 'halo', 'aguadas', 'veladuras', 'mejillas', 'grafito_suelto', 'grafito', 'brillos', 'salpicaduras']
LZ = Lienzo(W, H, ORDER, {'papel': 'svg:src-over', 'brillos': 'svg:src-over'}, seed=7)
LZ.papel()
FULL = (0, 0, W, H)

def colores(a):
    """separa una capa plana en sus colores (las capas vectoriales tienen pocos)"""
    al = a[..., 3]; m = al > 0.5
    q = (np.round(a[..., :3][m] * 255 / 6) * 6).astype(int)
    keys, cnt = np.unique(q[:, 0] * 65536 + q[:, 1] * 256 + q[:, 2], return_counts=True)
    out = []
    for key, c in zip(keys, cnt):
        if c < 200: continue
        col = np.array([key // 65536, (key // 256) % 256, key % 256], np.float32) / 255
        d = np.abs(a[..., :3] - col).max(-1)
        mm = al * (d < 0.06)
        out.append((col, mm))
    return out

def bbox_of(m, pad):
    ys, xs = np.nonzero(m > 0.02)
    if len(xs) == 0: return None
    x0, y0 = max(0, xs.min() - pad), max(0, ys.min() - pad)
    return (x0, y0, min(W, xs.max() + pad) - x0, min(H, ys.max() + pad) - y0)

silueta = np.zeros((H, W), np.float32); hatch = []
for i in ids:
    a = LAY[i]; al = a[..., 3]
    if i.startswith('lineas') or i == 'brillos':
        continue
    silueta = np.maximum(silueta, al)
    for col, m in colores(a):
        bb = bbox_of(m, int(30 * k))
        if bb is None: continue
        mm = m[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]]
        if i == 'mejillas':
            rgb, alp, _ = LZ.wash(bb, blur(mm, 8 * k), col, opacity=0.2, warp=6 * k, soft=4 * k, edge=0.3, rim=5 * k, gran=0.05, var=0.3, bloom=0.8)
            LZ.over('mejillas', bb[0], bb[1], rgb, alp)
        elif i.startswith('sombras'):
            rgb, alp, _ = LZ.wash(bb, mm, col, opacity=0.3, warp=3 * k, soft=2.2 * k, edge=0.35, rim=3 * k, gran=0.1, var=0.1, bloom=0.3)
            hatch.append(m)
            LZ.over('veladuras', bb[0], bb[1], rgb, alp)
        else:
            white = col.min() > 0.93
            rgb, alp, _ = LZ.wash(bb, mm, col, opacity=0.12 if white else 0.58 + 0.35 * (1 - float(col.mean())) ** 2, warp=2.5 * k, soft=1.1 * k, edge=0.4, rim=1.8 * k,
                                  gran=0.08, var=0.1, bloom=0.22, reserve=0.0 if white else 0.4)
            LZ.over('aguadas', bb[0], bb[1], rgb, alp)

# lapiz: grafito con grano de papel, presion que varia y una segunda pasada suelta
for i in ids:
    if not i.startswith('lineas'): continue
    m = LAY[i][..., 3]
    bb = bbox_of(m, int(10 * k))
    if bb is None: continue
    x0, y0, w, h = bb
    mm = m[y0:y0 + h, x0:x0 + w]
    yy, xx = np.mgrid[0:h, 0:w]
    sx = np.clip(xx + (LZ.patch(LZ.DX, bb) * 1.2 * k).astype(int), 0, w - 1)
    sy = np.clip(yy + (LZ.patch(LZ.DY, bb) * 1.2 * k).astype(int), 0, h - 1)
    mw = mm[sy, sx]
    g = LZ.patch(LZ.GRAIN, bb); pres = 0.72 + 0.4 * LZ.patch(LZ.N_LOW, bb)
    tex = np.clip(0.45 + 0.9 * (g - 0.35), 0.2, 1.0)
    LZ.over('grafito', x0, y0, hexc(GRAF), np.clip(mw * tex * pres * 0.92, 0, 1))
    # segunda pasada: el lapiz no vuelve exacto por el mismo sitio
    sx2 = np.clip(xx + (LZ.patch(LZ.DX, bb, (53, 29)) * 3.5 * k + 1.5 * k).astype(int), 0, w - 1)
    sy2 = np.clip(yy + (LZ.patch(LZ.DY, bb, (53, 29)) * 3.5 * k + 1.0 * k).astype(int), 0, h - 1)
    m2 = blur(mm, 0.6 * k)[sy2, sx2] * smooth(LZ.patch(LZ.N_MID, bb, (17, 71)), 0.45, 0.6)
    LZ.over('grafito_suelto', x0, y0, hexc(GRAF), np.clip(m2 * tex * 0.32, 0, 1))

# sombreado a lapiz: rayado diagonal suelto dentro de las sombras
if hatch:
    hm = np.clip(sum(hatch), 0, 1)
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    ph = (xx + yy * 0.9 + LZ.DX * 6 * k) / (9 * k)
    ln = np.clip(1 - np.abs(ph - np.round(ph)) * 5.5, 0, 1)
    brk = smooth(LZ.N_MID, 0.35, 0.5)
    LZ.over('grafito_suelto', 0, 0, hexc(GRAF), blur(hm, 2 * k) * ln * brk * 0.3)

if 'brillos' in LAY:
    b = LAY['brillos'][..., 3]
    LZ.over('brillos', 0, 0, np.array([1, 1, 1.0], np.float32), np.clip(blur(b, 0.6 * k), 0, 1) * 0.95)

if HALO:
    bb = bbox_of(silueta, int(90 * k))
    sm = silueta[bb[1]:bb[1] + bb[3], bb[0]:bb[0] + bb[2]]
    LZ.halo('halo', bb, blur(sm, 3 * k), seed=3, amt=0.4, spread=34 * k, colors=['#f6d24a', '#9ed9c8', '#f7b6c2'], inside=0.0)
    LZ.L['halo'][1] *= 1 - blur(silueta, 2 * k) * 0.95   # el halo se escapa hacia afuera, no mancha la cara
    ys, xs = np.nonzero(silueta > 0.5)
    LZ.splat('salpicaduras', xs.max() + 20 * k, ys.min() + 120 * k, 90 * k, 22, 4, size=(1.5 * k, 5 * k), alpha=0.6)
    LZ.splat('salpicaduras', xs.min() - 10 * k, ys.min() + 300 * k, 70 * k, 14, 5, size=(1.5 * k, 4 * k), alpha=0.55)

img = LZ.compose(); img.save(OUTP)
LZ.export_ora(os.path.splitext(OUTP)[0] + '.ora', os.path.basename(os.path.splitext(OUTP)[0]), img)
print('listo', OUTP, img.size)
