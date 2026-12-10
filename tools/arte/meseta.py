"""La meseta y la cápsula (región cenital «meseta» de valle.ron), en una hoja aparte del mapa del Valle, con el mismo
estilo y la misma escala (1 px = 0,2 mm). Se llega por el montacargas desde el instituto. La meseta es una llanura
alta, lisa y pálida, sin vetas, que acaba en un borde que cae; arriba, el campamento del instituto y la cápsula en su
cerco. Nada se lee como objeto humano.
Uso: python3 meseta.py <carpeta_salida>   (mismas salidas que mapa.py: bevy/fondo.png, zonas.png, colision.png,
zonas.ron con zonas, rutas y puertas, y vista previa)
"""
import sys, os, math
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from estilo import Lienzo, hexc, mix, smooth

W, H = 2048, 1280
MM = 0.2
OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
ORDER = ['papel', 'suelo', 'caminos', 'sombras', 'rincones', 'edificios', 'tinta', 'salpicaduras', 'etiquetas']
LZ = Lienzo(W, H, ORDER, {'papel': 'svg:src-over', 'etiquetas': 'svg:src-over'}, seed=23)
L = LZ.L; over = LZ.over
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)


def paint(layer, bb, m, col, ink=0.0, **kw):
    if bb is None or m.max() < 0.01: return
    d = dict(opacity=0.55, warp=3, soft=1.2, edge=0.85, rim=2.5, gran=0.08, var=0.25, reserve=0.0, bloom=0.3); d.update(kw)
    rgb, al, mw = LZ.wash(bb, m, hexc(col), **d); over(layer, bb[0], bb[1], rgb, al)
    if ink: LZ.contour('tinta', bb, m, alpha=ink, width=1.1, broken=0.1)


def polyp(layer, pts, col, pad=12, **kw):
    bb = LZ.bbox(pts, pad)
    if bb is not None: paint(layer, bb, LZ.poly(bb, pts), col, **kw)


def ellp(layer, c, rx, ry, col, rot=0.0, pad=12, **kw):
    bb = LZ.bbox([(c[0] - rx, c[1] - ry), (c[0] + rx, c[1] + ry)], pad + max(rx, ry) * 0.2)
    if bb is not None: paint(layer, bb, LZ.ell(bb, c, rx, ry, rot), col, **kw)


def linep(layer, pts, w, col, pad=10, **kw):
    bb = LZ.bbox(pts, w + pad)
    if bb is None: return
    m = np.zeros((bb[3], bb[2]), np.float32)
    for a, b in zip(pts[:-1], pts[1:]): m = np.maximum(m, LZ.cap(bb, a, b, w))
    paint(layer, bb, m, col, **kw)


LZ.papel()
# la meseta: llanura lisa, con el borde irregular que cae; fuera, la caída en sombra fría
borde = [(160 + 60 * math.sin(t * 3.1), 0) for t in [0]]
cx, cy = 1040, 640
pts = [(cx + 900 * math.cos(t) * (1 + 0.05 * math.sin(5 * t)), cy + 560 * math.sin(t) * (1 + 0.06 * math.cos(3 * t)))
       for t in np.linspace(0, 2 * math.pi, 40, endpoint=False)]
bb_ = LZ.bbox([(x + 26, y + 30) for x, y in pts] + pts, 40)
paint('sombras', bb_, np.clip(LZ.poly(bb_, [(x + 26, y + 30) for x, y in pts]) - LZ.poly(bb_, pts), 0, 1), '#8f97b8', opacity=0.45)
polyp('suelo', pts, '#efe4cf', ink=0.5, opacity=0.7, reserve=0.25, bloom=0.4)
meseta_m = np.asarray(Image.new('L', (W, H), 0).copy())
im = Image.new('L', (W, H), 0); ImageDraw.Draw(im).polygon(pts, fill=255); meseta_m = np.asarray(im) > 0

# el montacargas: plataforma de tablones en el borde poniente, con su pescante y la cuerda que baja
MX, MY = 230, 660
polyp('edificios', [(MX - 60, MY - 50), (MX + 60, MY - 50), (MX + 60, MY + 50), (MX - 60, MY + 50)], '#b89468', ink=0.7, opacity=0.8)
for q in range(5): linep('edificios', [(MX - 55, MY - 40 + q * 20), (MX + 55, MY - 40 + q * 20)], 2, '#8a6e50', opacity=0.6, pad=4, bloom=0)
linep('edificios', [(MX - 70, MY - 60), (MX - 120, MY - 90)], 6, '#7d8a90', ink=0.4, opacity=0.8)          # pescante
linep('edificios', [(MX - 120, MY - 90), (MX - 150, MY + 10)], 2, '#d9b26a', opacity=0.8, pad=4, bloom=0)   # cuerda

# el campamento del instituto: tres casetas, cajas y cables por el suelo
for (hx, hy, w, h, c) in ((560, 420, 130, 80, '#9ac2a8'), (700, 360, 100, 70, '#e6b05a'), (520, 900, 120, 80, '#7fa8c2')):
    polyp('sombras', [(hx - w / 2 + 8, hy - h / 2 + 8), (hx + w / 2 + 8, hy - h / 2 + 8), (hx + w / 2 + 8, hy + h / 2 + 10), (hx - w / 2 + 8, hy + h / 2 + 10)], '#a99cc8', opacity=0.3)
    polyp('edificios', [(hx - w / 2, hy - h / 2), (hx + w / 2, hy - h / 2), (hx + w / 2, hy), (hx - w / 2, hy)], mix(c, '#ffffff', 0.25), opacity=0.65, ink=0.6)
    polyp('edificios', [(hx - w / 2, hy), (hx + w / 2, hy), (hx + w / 2, hy + h / 2), (hx - w / 2, hy + h / 2)], mix(c, '#5a2a20', 0.15), opacity=0.7, ink=0.6)
for (bx, by) in ((640, 520), (660, 545), (620, 560), (470, 980)):
    polyp('edificios', [(bx - 14, by - 10), (bx + 14, by - 10), (bx + 14, by + 10), (bx - 14, by + 10)], '#a3835a', ink=0.5, opacity=0.75, pad=4)
ruta = [(MX + 60, MY), (420, 640), (640, 620), (900, 640), (1180, 650), (1380, 650)]
linep('caminos', ruta, 12, '#e2c28a', opacity=0.5, ink=0.2)
linep('caminos', [(560, 460), (560, 620)], 8, '#e2c28a', opacity=0.45)
linep('caminos', [(520, 860), (520, 640)], 8, '#e2c28a', opacity=0.45)
for k in range(3):   # cables del campamento a la cápsula
    linep('edificios', [(620 + k * 8, 470), (900, 560 + k * 10), (1340, 620 + k * 12)], 2, '#4a4a52', opacity=0.55, pad=4, bloom=0)

# la cápsula: esfera de chapa con la portilla a levante, en un cerco de postes, sobre su losa
CX, CY = 1480, 640
ellp('caminos', (CX, CY), 190, 150, '#e4dccb', ink=0.5, opacity=0.6)
for k in range(16):
    a = k / 16 * 2 * math.pi
    if abs(a - math.pi) < 0.25: continue   # hueco del cerco hacia el camino
    ellp('edificios', (CX + 175 * math.cos(a), CY + 138 * math.sin(a)), 7, 7, '#7d8a90', ink=0.5, opacity=0.85, pad=4, bloom=0)
ellp('sombras', (CX + 18, CY + 22), 92, 88, '#8f97b8', opacity=0.4)
ellp('edificios', (CX, CY), 88, 88, '#c9d4cd', ink=0.85, opacity=0.85, reserve=0.35)
ellp('edificios', (CX - 22, CY - 26), 40, 30, '#eef3ef', opacity=0.6, bloom=0)      # brillo
ellp('edificios', (CX + 62, CY), 22, 30, '#d9a84e', ink=0.7, opacity=0.9, bloom=0)   # aro de la portilla
ellp('edificios', (CX + 62, CY), 13, 20, '#5a6a78', opacity=0.85, bloom=0)
ellp('edificios', (CX - 80, CY), 16, 22, '#6e4128', ink=0.7, opacity=0.85, bloom=0)  # escotilla de entrada, a poniente
LZ.splat('salpicaduras', 1800, 300, 140, 12, seed=31, alpha=0.5)
LZ.splat('salpicaduras', 260, 1100, 120, 10, seed=32, alpha=0.5)

# zonas, colisión y puertas
ZONES = [dict(id='meseta', nombre='La meseta', forma='fondo', datos=[], nota='toda la llanura alta'),
         dict(id='capsula', nombre='La cápsula', forma='ellipse', datos=[CX, CY, 195, 155], nota='dentro del cerco')]
walk = meseta_m.copy()
blk = Image.new('L', (W, H), 0); dr = ImageDraw.Draw(blk)
for (hx, hy, w, h, c) in ((560, 420, 130, 80, 0), (700, 360, 100, 70, 0), (520, 900, 120, 80, 0)):
    dr.rectangle([hx - w / 2, hy - h / 2, hx + w / 2, hy + h / 2], fill=255)
dr.ellipse([CX - 88, CY - 88, CX + 88, CY + 88], fill=255)
for k in range(16):
    a = k / 16 * 2 * math.pi
    if abs(a - math.pi) < 0.25: continue
    x, y = CX + 175 * math.cos(a), CY + 138 * math.sin(a); dr.ellipse([x - 9, y - 9, x + 9, y + 9], fill=255)
walk &= ~(np.asarray(blk) > 0)
im = Image.new('L', (W, H), 0); ImageDraw.Draw(im).rectangle([MX - 60, MY - 50, MX + 60, MY + 50], fill=255); walk |= np.asarray(im) > 0
DOORS = [dict(zona='meseta', x=MX, y=MY, umbral=(MX - 60, MY), lado='O', angulo=math.pi, interior=None, nota='montacargas: llegada desde el instituto'),
         dict(zona='capsula', x=CX - 112, y=CY, umbral=(CX - 88, CY), lado='O', angulo=math.pi, interior=None, nota='escotilla de la cápsula')]

# etiquetas
lab = Image.new('RGBA', (W, H), (0, 0, 0, 0)); d = ImageDraw.Draw(lab)
f = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 34)
for t, (x, y) in (('La meseta', (900, 820)), ('La cápsula', (1410, 820)), ('Montacargas', (150, 560))):
    d.text((x, y), t, font=f, fill=(70, 56, 44, 230))
a = np.asarray(lab, np.float32) / 255; L['etiquetas'][0][:] = a[..., :3]; L['etiquetas'][1][:] = a[..., 3]

L['tinta'][1] *= 0.12   # mancha suelta sin contorno (decisión de Ana del 8 de diciembre): la tinta queda como un susurro
prev = LZ.compose(); prev.save(os.path.join(OUT, 'meseta_vista_previa.png'))
bdir = os.path.join(OUT, 'bevy'); os.makedirs(bdir, exist_ok=True)
keep = LZ.order; LZ.order = ORDER[:ORDER.index('tinta') + 1]; LZ.compose().save(os.path.join(bdir, 'fondo.png')); LZ.order = keep
rgb, al = L['salpicaduras']; Image.fromarray((np.dstack([rgb, al]) * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(bdir, 'salpicaduras.png'))
rgb, al = L['etiquetas']; Image.fromarray((np.dstack([rgb, al]) * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(bdir, 'etiquetas.png'))
COLS = {'meseta': (120, 160, 90), 'capsula': (200, 110, 70)}
z = Image.new('RGB', (W, H), (0, 0, 0)); z.paste(COLS['meseta'], mask=Image.fromarray((meseta_m * 255).astype(np.uint8)))
ImageDraw.Draw(z).ellipse([CX - 195, CY - 155, CX + 195, CY + 155], fill=COLS['capsula']); z.save(os.path.join(OUT, 'zonas.png'))
Image.fromarray((walk * 255).astype(np.uint8), 'L').save(os.path.join(OUT, 'colision.png'))


def rs(s): return '"' + s.replace('"', '\\"') + '"'


with open(os.path.join(OUT, 'zonas.ron'), 'w', encoding='utf-8') as fo:
    fo.write('// Hoja de la meseta (región cenital «meseta» de valle.ron). Mismo formato que el mapa del Valle; negro en zonas.png = fuera de la meseta (caída).\n')
    fo.write('MapaValle(\n    tamano: (%d, %d),\n    mm_por_px: %.1f,\n    zonas: [\n' % (W, H, MM))
    for zz in ZONES:
        forma = 'Fondo' if zz['forma'] == 'fondo' else 'Elipse(cx: %d, cy: %d, rx: %d, ry: %d)' % tuple(zz['datos'])
        fo.write('        Zona(id: %s, nombre: %s, forma: %s, color: (%d, %d, %d), nota: %s),\n' % (rs(zz['id']), rs(zz['nombre']), forma, *COLS[zz['id']], rs(zz['nota'])))
    fo.write('    ],\n    rutas: [\n        Ruta(id: "camino_de_la_capsula", nombre: "Camino de la cápsula", puntos: [%s], nota: "del montacargas al cerco"),\n    ],\n    puertas: [\n'
             % ', '.join('(%d, %d)' % p for p in ruta))
    for dd in DOORS:
        fo.write('        Puerta(zona: %s, x: %d, y: %d, umbral: (%d, %d), lado: %s, angulo: %.3f, interior: None),  // %s\n'
                 % (rs(dd['zona']), dd['x'], dd['y'], *dd['umbral'], rs(dd['lado']), dd['angulo'], dd['nota']))
    fo.write('    ],\n    capas: [],\n)\n')
print('ok')
