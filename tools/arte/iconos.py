"""Iconos de interfaz en acuarela y pagina del cuaderno de Ilse (fondo de las fichas).
En la interfaz si se permiten salpicaduras y goteos (guia de estilo), pero los iconos chicos van limpios.
Uso: python3 iconos.py <carpeta_salida>
"""
import sys, os, math, json
import numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
src = open(os.path.join(HERE, 'sprites.py')).read()
src = src[:src.index('# ---------------------------------------------------------------------------------------------------------\nCH = {')]
_argv = sys.argv; sys.argv = [sys.argv[0], '/tmp']; exec(compile(src, 'sprites_base', 'exec')); sys.argv = _argv
from estilo import Lienzo, hexc, mix, blur, smooth, SEPIA, PASTEL
OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)

def ficha():
    F = Frame(); c = (128, 132); rot = -0.08
    def R(dx, dy): return (c[0] + dx * math.cos(rot) - dy * math.sin(rot), c[1] + dx * math.sin(rot) + dy * math.cos(rot))
    F.paint('#f3e6c8', [('p', [R(-92, -68), R(92, -68), R(92, 68), R(-92, 68)])], reserve=0.7, opacity=0.5)
    F.line([R(-62, -60), R(-62, 62)], 1.6, col='#d0705e', op=0.8, layer='rostro')
    for k in range(5): F.line([R(-86, -36 + k * 22), R(86, -36 + k * 22)], 1.2, col='#8fc7e8', op=0.7, layer='rostro')
    rr = np.random.default_rng(3)
    for k in range(3):  # letra de Ilse: trazos sueltos
        y = -40 + k * 22; x = -54
        pts = []
        for t in range(14):
            pts.append(R(x + t * 9, y + 4 * math.sin(t * 1.7 + k) + rr.uniform(-1.5, 1.5)))
        F.line(pts, 1.5, col=SEPIA, op=0.85, layer='rostro')
    F.dot(R(76, -52), 7, 7, '#5a4050', op=0.8)              # agujero del cordel
    F.paint('#c9a46a', [('c', (R(76, -52), (150, 30), 2.4)), ('c', ((150, 30), (176, 18), 2.4))], ink=0.4, reserve=0)
    return F

def nudo():
    F = Frame()
    pts = [(20 + t * 216, 150 + 26 * math.sin(t * math.pi * 2) * (1 - abs(t - 0.5))) for t in np.linspace(0, 1, 30)]
    F.paint('#c9a46a', [('c', (a, b, 11)) for a, b in zip(pts[:-1], pts[1:])], ink=0.7, reserve=0.3)
    F.paint('#b08a4e', [('e', ((128, 146), 42, 34, 0.3))], ink=0.85, reserve=0.4)
    loop = [(128 + 34 * math.cos(t) * (1 + 0.3 * math.cos(2 * t)), 146 + 26 * math.sin(2 * t)) for t in np.linspace(0, 2 * math.pi, 24)]
    F.line(loop, 2.2, col=SEPIA, op=0.8, layer='rostro')
    for x in (60, 196): F.line([(x - 6, 150 + 26 * math.sin((x - 20) / 216 * 2 * math.pi) - 6), (x + 6, 150 + 26 * math.sin((x - 20) / 216 * 2 * math.pi) + 6)], 1.4, col=SEPIA, op=0.6, layer='rostro')
    return F

def aviso():
    F = Frame()
    F.paint('#f4a27a', [('e', ((140, 120), 78, 74))], reserve=0.6, opacity=0.6, bloom=0.6)
    F.paint('#f2704f', [('p', [(70, 150), (30, 170), (74, 176)])], reserve=0.2)   # pico hacia el margen
    F.paint(INK, [('p', [(130, 66), (150, 66), (146, 138), (134, 138)])], ink=0, layer='rostro', opacity=0.9, reserve=0, solid=False)
    F.dot((140, 162), 11, 11, INK, op=0.92)
    return F

def reloj_humano():
    F = Frame()
    F.paint('#e6b05a', [('e', ((128, 146), 92, 92))], reserve=0.7, opacity=0.65)
    F.paint('#d9a046', [('e', ((128, 38), 16, 13)), ('c', ((128, 48), (128, 58), 7))], reserve=0.4)   # corona del reloj de bolsillo
    F.paint('#fffaf0', [('e', ((128, 146), 74, 74))], ink=0.6, reserve=0.3, opacity=0.4)
    for k in range(12):
        a = k / 12 * 2 * math.pi
        F.line([(128 + 62 * math.sin(a), 146 - 62 * math.cos(a)), (128 + 70 * math.sin(a), 146 - 70 * math.cos(a))], 2.2 if k % 3 == 0 else 1.2, col=SEPIA, op=0.85, layer='rostro')
    # atrasa nueve minutos
    m = (60 - 9) / 60 * 2 * math.pi; hh = (11 + 51 / 60) / 12 * 2 * math.pi
    F.line([(128, 146), (128 + 56 * math.sin(m), 146 - 56 * math.cos(m))], 2.4, op=0.95, layer='rostro')
    F.line([(128, 146), (128 + 36 * math.sin(hh), 146 - 36 * math.cos(hh))], 3.4, op=0.95, layer='rostro')
    F.dot((128, 146), 6, 6, '#d0705e', op=0.95)
    return F

def reloj_valle():
    F = Frame()
    F.paint('#9ed9c8', [('e', ((128, 136), 100, 100))], reserve=0.6, opacity=0.55, bloom=0.6)
    a0, a1 = -2.2, -1.2   # la columna de luz: una cuna dorada que se corre al poniente
    wedge = [(128, 136)] + [(128 + 96 * math.cos(t), 136 + 96 * math.sin(t)) for t in np.linspace(a0, a1, 10)]
    F.paint('#f6d24a', [('p', wedge)], ink=0.5, reserve=0.4, opacity=0.7)
    for k in range(40):  # generaciones
        a = k / 40 * 2 * math.pi
        F.line([(128 + 84 * math.cos(a), 136 + 84 * math.sin(a)), (128 + (94 if k % 5 == 0 else 89) * math.cos(a), 136 + (94 if k % 5 == 0 else 89) * math.sin(a))], 1.2, col=SEPIA, op=0.7, layer='rostro')
    F.paint('#d9653f', [('p', [(116, 142), (140, 142), (140, 128), (128, 118), (116, 128)])], ink=0.8, reserve=0.3)   # una casita del Valle al centro
    F.line([(128, 136), (128 + 70 * math.cos(-1.7), 136 + 70 * math.sin(-1.7))], 2.0, op=0.7, layer='rostro')
    return F

ICONS = [('ficha', ficha), ('nudo', nudo), ('aviso', aviso), ('reloj_humano', reloj_humano), ('reloj_valle', reloj_valle)]
frames = [(n, f().rgba()) for n, f in ICONS]
meta = {}
for size in (128, 64, 32):
    sheet = np.zeros((size, size * len(frames), 4), np.float32)
    for i, (n, fr) in enumerate(frames):
        sheet[:, i * size:(i + 1) * size] = down(fr, size)
        im = Image.fromarray((down(fr, size) * 255 + 0.5).astype(np.uint8), 'RGBA'); im.save(os.path.join(OUT, f'icono_{n}_{size}.png'))
    Image.fromarray((sheet * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(OUT, f'iconos_{size}.png'))
    meta[str(size)] = dict(imagen=f'iconos_{size}.png', cuadro=[size, size], iconos={n: [i * size, 0, size, size] for i, (n, _) in enumerate(frames)})
with open(os.path.join(OUT, 'iconos.json'), 'w', encoding='utf-8') as f: json.dump(meta, f, ensure_ascii=False, indent=1)
with open(os.path.join(OUT, 'iconos.ron'), 'w', encoding='utf-8') as f:
    f.write('// Iconos de interfaz: una fila por tamano, indice = posicion en la lista. Tambien sueltos: icono_<nombre>_<tamano>.png\n')
    f.write('Iconos(tamanos: [128, 64, 32], nombres: [%s])\n' % ', '.join('"%s"' % n for n, _ in frames))

# ---- pagina del cuaderno de Ilse ---------------------------------------------------------------------------
PW, PH = 1024, 1448
LZ = Lienzo(PW, PH, ['papel', 'manchas', 'rayas', 'tinta', 'texto', 'salpicaduras'], {'papel': 'svg:src-over', 'texto': 'svg:src-over'}, seed=21)
LZ.papel(color='#f8f0dc')
yy, xx = np.mgrid[0:PH, 0:PW].astype(np.float32)
rules = (np.abs(((yy - 210) % 46) - 0) < 1.2) * (yy > 200) * (yy < PH - 60)
LZ.over('rayas', 0, 0, hexc('#8fc7e8'), blur(rules.astype(np.float32), 0.7) * 0.55)
LZ.over('rayas', 0, 0, hexc('#d0705e'), blur((np.abs(xx - 150) < 1.5).astype(np.float32), 0.7) * 0.6)
for y in (300, 724, 1148):  # perforaciones de la carpeta
    bb = LZ.bbox([(60 - 22, y - 22), (60 + 22, y + 22)], 6); m = LZ.ell(bb, (60, y), 18, 18)
    rgb, al, _ = LZ.wash(bb, m, hexc('#c9b8a0'), opacity=0.6, edge=1.0, rim=2, bloom=0); LZ.over('manchas', bb[0], bb[1], rgb, al)
    LZ.contour('tinta', bb, m, alpha=0.5, width=1.0)
# aro de cafe y una flor de agua en una esquina
bb = LZ.bbox([(700, 1150), (960, 1400)], 10)
ring = np.clip(LZ.ell(bb, (830, 1275), 110, 104) - LZ.ell(bb, (830, 1275), 98, 92), 0, 1)
rgb, al, _ = LZ.wash(bb, ring, hexc('#b08a5a'), opacity=0.35, warp=4, soft=2, edge=1.0, rim=3, bloom=0.4); LZ.over('manchas', bb[0], bb[1], rgb, al)
bb = LZ.bbox([(780, 20), (1020, 260)], 10)
LZ.halo('manchas', bb, LZ.ell(bb, (900, 120), 60, 50) * 0.5, seed=8, amt=0.3, spread=30, colors=['#9ed9c8', '#f6d24a', '#b9a3dc'], inside=0.6)
# clip de la carpeta
bb = LZ.bbox([(430, 0), (560, 120)], 6)
m = np.clip(LZ.cap(bb, (470, 10), (470, 95), 14) - LZ.cap(bb, (470, 18), (470, 88), 8) + LZ.cap(bb, (500, 10), (500, 70), 12) - LZ.cap(bb, (500, 16), (500, 64), 7), 0, 1)
rgb, al, _ = LZ.wash(bb, m, hexc('#9aa3ae'), opacity=0.7, edge=1.0, rim=1.5, bloom=0); LZ.over('manchas', bb[0], bb[1], rgb, al); LZ.contour('tinta', bb, m, alpha=0.6, width=1.0)
LZ.splat('salpicaduras', 940, 1380, 70, 10, seed=4, size=(1.2, 3.5), alpha=0.5)
LZ.drips('salpicaduras', [(990, 230), (975, 210)], seed=5, length=(30, 70), alpha=0.35, colors=['#9ed9c8', '#b9a3dc'])
txt = Image.new('RGBA', (PW, PH), (0, 0, 0, 0)); dr = ImageDraw.Draw(txt)
fH = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 30)
fS = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 24)
dr.text((176, 110), 'año · lugar · observador · fenómeno · palabras exactas', font=fH, fill=(74, 46, 32, 230))
dr.text((176, 150), '«Si escribes lo que crees que vieron, ya no sabemos lo que vieron.»', font=fS, fill=(110, 70, 50, 200))
ta = np.asarray(txt, np.float32) / 255; LZ.L['texto'][0][:] = ta[..., :3]; LZ.L['texto'][1][:] = ta[..., 3]
LZ.margen(keep=('papel', 'texto'), pad=0)
page = LZ.compose(); page.save(os.path.join(OUT, 'cuaderno_pagina.png'))
page.resize((PW // 2, PH // 2), Image.LANCZOS).save(os.path.join(OUT, 'cuaderno_pagina_512.png'))
LZ.export_ora(os.path.join(OUT, 'cuaderno_pagina.ora'), 'cuaderno_pagina', page)
with open(os.path.join(OUT, 'cuaderno_pagina.ron'), 'w', encoding='utf-8') as f:
    f.write('// Pagina del cuaderno de Ilse (fondo de las fichas). Renglones cada 46 px desde y=210; margen rojo en x=150.\n')
    f.write('Pagina(imagen: "cuaderno_pagina.png", tamano: (%d, %d), area_fichas: (176, 200, %d, %d), renglon: 46, primer_renglon: 210, margen_x: 150)\n' % (PW, PH, PW - 40, PH - 80))
# vista previa de iconos sobre la pagina
pv = page.copy().convert('RGBA')
for i, (n, fr) in enumerate(frames):
    ic = Image.fromarray((down(fr, 128) * 255 + 0.5).astype(np.uint8), 'RGBA'); pv.alpha_composite(ic, (190 + i * 150, 260))
    ic = Image.fromarray((down(fr, 64) * 255 + 0.5).astype(np.uint8), 'RGBA'); pv.alpha_composite(ic, (222 + i * 150, 420))
    ic = Image.fromarray((down(fr, 32) * 255 + 0.5).astype(np.uint8), 'RGBA'); pv.alpha_composite(ic, (238 + i * 150, 510))
pv.convert('RGB').save(os.path.join(OUT, 'iconos_vista_previa.png'))
print('ok')
