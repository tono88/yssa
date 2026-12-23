"""El borde poniente (región Mixta «borde_poniente» de valle.ron, círculo 1), parte cenital, en una hoja aparte del mapa
del Valle con el mismo estilo y la misma escala (1 px = 0,2 mm). Se llega desde la carpintería por el puente de tablones
que tiende Aron (puerta puente_de_la_carpinteria): entra por el levante de esta hoja.

Levante: la llegada, el taller de Arno (maderas, sierras) y el hospital. Una cuerda con postes, la línea de la cuadrilla
(puerta linea_de_la_cuadrilla), separa la tala del resto. Poniente: la tala, con tocones, troncos tumbados, la máquina
alquilada, los tres sitios de los captadores y la rama enorme cortada que entra por arriba y sale del cuadro (sin punta
a la vista, sin rojo ni piel: es la cámara natural bajo_la_rama). En un rincón, el tablón de muescas (secreto).
Uso: python3 borde_poniente.py <carpeta_salida>   (mismas salidas que meseta.py)
"""
import sys, os, math
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from estilo import Lienzo, hexc, mix, smooth

W, H = 2048, 1280
MM = 0.2
OUT = sys.argv[1]; os.makedirs(OUT, exist_ok=True)
ORDER = ['papel', 'suelo', 'caminos', 'sombras', 'rincones', 'edificios', 'rama', 'tinta', 'salpicaduras', 'etiquetas']
LZ = Lienzo(W, H, ORDER, {'papel': 'svg:src-over', 'etiquetas': 'svg:src-over'}, seed=41)
L = LZ.L; over = LZ.over
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
rng = np.random.default_rng(41)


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


BLOCK = []


def house(x, y, w, h, roof, rot=0.0, ink=0.7):
    ca, sa = math.cos(rot), math.sin(rot)
    def R(dx, dy): return (x + dx * ca - dy * sa, y + dx * sa + dy * ca)
    polyp('sombras', [R(-w / 2 + 8, -h / 2 + 8), R(w / 2 + 8, -h / 2 + 8), R(w / 2 + 8, h / 2 + 10), R(-w / 2 + 8, h / 2 + 10)], '#a99cc8', opacity=0.3, pad=6)
    polyp('edificios', [R(-w / 2, -h / 2), R(w / 2, -h / 2), R(w / 2, 0), R(-w / 2, 0)], mix(roof, '#ffffff', 0.25), opacity=0.65, pad=6, bloom=0.2, reserve=0.3, ink=ink)
    polyp('edificios', [R(-w / 2, 0), R(w / 2, 0), R(w / 2, h / 2), R(-w / 2, h / 2)], mix(roof, '#5a2a20', 0.15), opacity=0.7, pad=6, bloom=0.2, ink=ink)
    BLOCK.append(('poly', [R(-w / 2, -h / 2), R(w / 2, -h / 2), R(w / 2, h / 2), R(-w / 2, h / 2)]))


LZ.papel()
# suelo: la piedra porosa del Valle viejo, más gastada hacia la tala (polvo de serrín)
polyp('suelo', [(0, 0), (W, 0), (W, H), (0, H)], '#e9e1d2', opacity=0.55, reserve=0.3, bloom=0.4)
ellp('suelo', (620, 700), 560, 420, '#e6cfa8', opacity=0.4, bloom=0.5)          # serrín de la tala
for k in range(60):                                                              # poros de la piedra
    x, y = rng.uniform(40, W - 160), rng.uniform(40, H - 40)
    if (260 < x < 1000 and 330 < y < 1080) or (1180 < x < 1800 and 200 < y < 480) or (1420 < x < 1820 and 880 < y < 1160): continue
    r_ = rng.uniform(6, 22)
    ellp('suelo', (x, y), r_, r_ * rng.uniform(0.7, 1.0), '#8f8578', opacity=0.45, pad=4)

# la zanja de levante y el puente de tablones (llegada desde la carpintería)
ZX = 1900
zanja = [(ZX + 30 * math.sin(y / 170.0), y) for y in range(0, H + 1, 40)]
linep('suelo', zanja, 46, '#6e5a5a', opacity=0.6, ink=0.4)
BLOCK.append(('poly', [(ZX - 60, 0), (ZX + 60, 0), (ZX + 60, H), (ZX - 60, H)]))
PY = 640
for q in range(7):
    y = PY - 54 + q * 18
    polyp('edificios', [(ZX - 80, y), (ZX + 80, y + 3), (ZX + 80, y + 15), (ZX - 80, y + 12)], '#c49a62', ink=0.6, opacity=0.85, pad=4)
linep('edificios', [(ZX - 80, PY - 62), (ZX + 80, PY - 58)], 3, '#d9b26a', opacity=0.8, pad=3, bloom=0)
linep('edificios', [(ZX - 80, PY + 72), (ZX + 80, PY + 76)], 3, '#d9b26a', opacity=0.8, pad=3, bloom=0)

# caminos
ROAD = '#e2c28a'
c_llegada = [(W, PY + 10), (ZX + 80, PY + 8), (ZX - 80, PY + 8), (1700, 640), (1500, 650), (1250, 660), (1120, 690)]
c_taller = [(1500, 650), (1520, 520), (1540, 400)]
c_hosp = [(1500, 650), (1520, 790), (1560, 900)]
for r_ in (c_llegada, c_taller, c_hosp):
    linep('caminos', r_, 14, ROAD, opacity=0.55, ink=0.25, edge=0.6)

# el taller de Arno: nave abierta con maderas apiladas, caballetes y la sierra grande
TX, TY = 1560, 330
house(TX, TY, 230, 120, '#b08a5a', rot=0.03)
for q in range(6): linep('edificios', [(TX - 330, TY - 30 + q * 11), (TX - 150, TY - 34 + q * 11)], 6, '#a8804e', opacity=0.7, pad=4)   # tablones apilados, al poniente de la nave
for (sx, sy) in ((TX + 140, TY + 40), (TX + 160, TY + 90)):
    ellp('edificios', (sx, sy), 20, 20, '#c4c9d0', ink=0.6, opacity=0.85, pad=4)                                   # sierras de disco
    ellp('edificios', (sx, sy), 5, 5, '#6e6460', opacity=0.85, pad=3, bloom=0)

# el hospital: casa larga de techo verde pálido, con un patio de camillas y un huerto de hierbas
HX, HY = 1580, 990
house(HX, HY, 260, 130, '#9ac2a8', rot=-0.02)
polyp('caminos', [(HX - 140, HY + 80), (HX + 140, HY + 80), (HX + 140, HY + 150), (HX - 140, HY + 150)], '#eadcc0', opacity=0.6, ink=0.3)
for q in range(4): house(HX - 100 + q * 64, HY + 116, 40, 16, '#f2ead8', ink=0.35)                                  # camillas al sol
polyp('rincones', [(HX + 150, HY - 60), (HX + 220, HY - 60), (HX + 220, HY + 40), (HX + 150, HY + 40)], '#c6e07a', opacity=0.45)

# la línea de la cuadrilla: postes y cuerda de norte a sur; solo un paso, vigilado
LX = 1100
postes = [(LX + 20 * math.sin(y / 140.0), y) for y in range(-50, H + 90, 90)]   # de borde a borde: solo se pasa por el hueco
GAP = (660, 720)   # el paso entre la cuadrilla
for (x, y) in postes:
    ellp('edificios', (x, y), 9, 9, '#8a6a48', ink=0.6, opacity=0.9, pad=4, bloom=0)
for a, b in zip(postes[:-1], postes[1:]):
    if GAP[0] - 50 < (a[1] + b[1]) / 2 < GAP[1] + 50: continue
    linep('edificios', [a, b], 2.5, '#d9b26a', opacity=0.85, pad=3, bloom=0)
    BLOCK.append(('poly', [(a[0] - 6, a[1]), (a[0] + 6, a[1]), (b[0] + 6, b[1]), (b[0] - 6, b[1])]))
for k_ in range(3): ellp('rincones', (LX + 40, GAP[0] - 40 + k_ * 50), 12, 9, '#e6b05a', opacity=0.7, pad=4)          # cascos de la cuadrilla

# la tala: tocones, troncos tumbados, la máquina alquilada, tres sitios para captadores
for k in range(9):
    x, y = rng.uniform(280, 980), rng.uniform(560, 1150)
    ellp('edificios', (x, y), 26, 24, '#a08060', ink=0.6, opacity=0.85, pad=4)
    for rr in (18, 10): ellp('edificios', (x, y), rr, rr * 0.9, '#e8d6b0', opacity=0.7, pad=3, bloom=0)
    BLOCK.append(('ell', (x, y, 24, 22)))
for k in range(5):
    x, y, a = rng.uniform(320, 960), rng.uniform(600, 1150), rng.uniform(0, math.pi)
    p0, p1 = (x - 120 * math.cos(a), y - 120 * math.sin(a)), (x + 120 * math.cos(a), y + 120 * math.sin(a))
    linep('edificios', [p0, p1], 15, '#8f7460', ink=0.6, opacity=0.85)
    ellp('edificios', p1, 13, 13, '#e8d6b0', opacity=0.8, pad=3, bloom=0)
MQX, MQY = 820, 560   # la máquina alquilada: cuerpo amarillo, cabina, brazo y hoja
house(MQX, MQY, 150, 90, '#d4a040', rot=0.1)
house(MQX - 40, MQY - 6, 60, 50, '#b88a3a', rot=0.1, ink=0.5)
linep('edificios', [(MQX + 70, MQY + 10), (MQX + 170, MQY - 30)], 10, '#b88a3a', ink=0.5, opacity=0.85)
ellp('edificios', (MQX + 180, MQY - 34), 22, 10, '#c4c9d0', ink=0.6, opacity=0.85, rot=-0.4)
CAPT = [(420, 760), (600, 860), (780, 800)]
for (cx, cy) in CAPT:
    ellp('caminos', (cx, cy), 34, 30, '#f1e8d6', opacity=0.6, ink=0.3)
    for a in (0, 2.1, 4.2):
        linep('edificios', [(cx, cy), (cx + 22 * math.cos(a), cy + 22 * math.sin(a))], 3, '#a08060', opacity=0.85, pad=3, bloom=0)
    ellp('edificios', (cx, cy), 7, 7, '#d9a84e', ink=0.5, opacity=0.9, pad=3, bloom=0)

# la rama: entra por arriba, baja en diagonal y acaba en el corte (madera clara con anillos), cerca del suelo de la tala.
# Gruesa y larga; el otro extremo sale del cuadro (regla: nunca una punta redondeada a la vista)
R0, R1 = (-120, -260), (520, 420)   # de fuera del cuadro hasta el corte
ang = math.atan2(R1[1] - R0[1], R1[0] - R0[0]); nx_, ny_ = -math.sin(ang), math.cos(ang); RW = 150
ramap = [(R0[0] + nx_ * RW, R0[1] + ny_ * RW), (R1[0] + nx_ * RW, R1[1] + ny_ * RW), (R1[0] - nx_ * RW, R1[1] - ny_ * RW), (R0[0] - nx_ * RW, R0[1] - ny_ * RW)]
polyp('sombras', [(x + 40, y + 50) for x, y in ramap], '#8f97b8', opacity=0.45)
polyp('rama', ramap, '#9c8574', ink=0.6, opacity=0.9, bloom=0.3)
for k in range(22):                                   # vetas de corteza a lo largo
    t, o = rng.uniform(0.0, 0.95), rng.uniform(-0.85, 0.85)
    px, py = R0[0] + (R1[0] - R0[0]) * t + nx_ * RW * o, R0[1] + (R1[1] - R0[1]) * t + ny_ * RW * o
    L_ = rng.uniform(40, 120)
    linep('rama', [(px, py), (px + L_ * math.cos(ang), py + L_ * math.sin(ang))], 4, '#8c7666', opacity=0.6, pad=4, bloom=0)
cols = ['#c7b3d6', '#a9c3d9', '#e2c79e', '#b5cfae']
for i in range(4):                                    # las bandas de color, cerca del corte
    t = 0.86 - i * 0.12
    bx, by = R0[0] + (R1[0] - R0[0]) * t, R0[1] + (R1[1] - R0[1]) * t
    q = [(bx + nx_ * RW - 14 * math.cos(ang), by + ny_ * RW - 14 * math.sin(ang)), (bx + nx_ * RW + 14 * math.cos(ang), by + ny_ * RW + 14 * math.sin(ang)),
         (bx - nx_ * RW + 14 * math.cos(ang), by - ny_ * RW + 14 * math.sin(ang)), (bx - nx_ * RW - 14 * math.cos(ang), by - ny_ * RW - 14 * math.sin(ang))]
    polyp('rama', q, cols[i], opacity=0.75, pad=4, bloom=0.1)
for k, (rr, c) in enumerate(((1.0, '#e8d6b0'), (0.72, '#dcc59a'), (0.45, '#e8d6b0'), (0.18, '#cdb58a'))):   # el corte
    ellp('rama', R1, RW * rr * 0.38, RW * rr, c, rot=ang, opacity=0.9, pad=4, bloom=0.1, ink=0.4 if k == 0 else 0)
BLOCK.append(('poly', ramap))

# el tablón de muescas (secreto tablon_de_muescas): un tablón suelto con muescas, en el rincón sur de la tala
TBX, TBY = 230, 1150
polyp('rincones', [(TBX - 80, TBY - 12), (TBX + 80, TBY - 18), (TBX + 82, TBY + 6), (TBX - 78, TBY + 12)], '#b08a5a', ink=0.6, opacity=0.85, pad=4)
for k in range(8): linep('rincones', [(TBX - 66 + k * 18, TBY - 14), (TBX - 66 + k * 18, TBY - 4)], 2, '#6e4a30', opacity=0.85, pad=2, bloom=0)
LZ.splat('salpicaduras', 1850, 160, 140, 12, seed=43, alpha=0.5)
LZ.splat('salpicaduras', 200, 1180, 120, 10, seed=44, alpha=0.5)

# zonas, colisión y puertas
ZONES = [dict(id='borde_poniente', nombre='Borde poniente', forma='fondo', datos=[], nota='toda la hoja: la tala y la llegada'),
         dict(id='taller_arno', nombre='Taller de Arno', forma='ellipse', datos=[TX, TY + 20, 160, 110], nota=''),
         dict(id='hospital', nombre='Hospital', forma='ellipse', datos=[HX, HY + 30, 180, 120], nota='')]
walk = np.ones((H, W), bool)
blk = Image.new('L', (W, H), 0); dr = ImageDraw.Draw(blk)
for kind, d in BLOCK:
    if kind == 'ell': dr.ellipse([d[0] - d[2], d[1] - d[3], d[0] + d[2], d[1] + d[3]], fill=255)
    else: dr.polygon([tuple(p) for p in d], fill=255)
walk &= ~(np.asarray(blk) > 0)
walk[PY - 50:PY + 66, ZX - 80:W] = True    # el puente y la llegada
DOORS = [dict(zona='borde_poniente', x=W - 30, y=PY + 8, umbral=(W - 1, PY + 8), lado='E', angulo=0.0, nota='puente_de_la_carpinteria: llegada desde la carpintería'),
         dict(zona='taller_arno', x=TX - 20, y=TY + 110 + 24, umbral=(TX - 20, TY + 60), lado='S', angulo=math.pi / 2, nota='la nave del taller'),
         dict(zona='hospital', x=HX - 60, y=HY - 65 - 24, umbral=(HX - 60, HY - 65), lado='N', angulo=-math.pi / 2, nota='puerta del hospital'),
         dict(zona='borde_poniente', x=LX + 40, y=(GAP[0] + GAP[1]) // 2, umbral=(LX, (GAP[0] + GAP[1]) // 2), lado='O', angulo=math.pi,
              nota='linea_de_la_cuadrilla: el paso entre la cuadrilla (se abre con preguntar_antes_de_cortar)')]
SECRETOS = [('tablon_de_muescas', TBX, TBY)]
CAMARAS = [('bajo_la_rama', R1[0] + 120, R1[1] + 120)]
# puertas: hoja oscura en el muro, escalón claro afuera, y paso en la colisión
for dd in DOORS[1:3]:
    ux, uy = dd['umbral']; sg = 1 if dd['lado'] == 'S' else -1
    polyp('edificios', [(ux - 22, uy + sg * 2), (ux + 22, uy + sg * 2), (ux + 22, uy + sg * 20), (ux - 22, uy + sg * 20)], '#e4dccb', ink=0.6, opacity=0.85, pad=5, bloom=0)
    polyp('edificios', [(ux - 12, uy - sg * 12), (ux + 12, uy - sg * 12), (ux + 12, uy), (ux - 12, uy)], '#6e4128', ink=0.7, opacity=0.9, pad=5, bloom=0)
    walk[min(uy, dd['y']) - 12:max(uy, dd['y']) + 12, ux - 24:ux + 24] = True

# etiquetas
lab = Image.new('RGBA', (W, H), (0, 0, 0, 0)); d = ImageDraw.Draw(lab)
f = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 34)
fr = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 26)
for t, (x, y) in (('Borde poniente', (520, 1200)), ('Taller de Arno', (1460, 200)), ('Hospital', (1520, 850)), ('Puente de tablones', (1760, 560)),
                  ('La tala', (560, 980)), ('Línea de la cuadrilla', (1130, 120))):
    d.text((x, y), t, font=f, fill=(70, 56, 44, 230))
d.text((TBX - 60, TBY + 24), '· el tablón de muescas', font=fr, fill=(110, 60, 90, 220))
a = np.asarray(lab, np.float32) / 255; L['etiquetas'][0][:] = a[..., :3]; L['etiquetas'][1][:] = a[..., 3]

L['tinta'][1] *= 0.12   # mancha suelta sin contorno (decisión de Ana del 8 de diciembre)
prev = LZ.compose(); prev.save(os.path.join(OUT, 'borde_poniente_vista_previa.png'))
bdir = os.path.join(OUT, 'bevy'); os.makedirs(bdir, exist_ok=True)
keep = LZ.order; LZ.order = ORDER[:ORDER.index('tinta') + 1]; LZ.compose().save(os.path.join(bdir, 'fondo.png')); LZ.order = keep
for n_ in ('salpicaduras', 'etiquetas'):
    rgb, al = L[n_]; Image.fromarray((np.dstack([rgb, al]) * 255 + 0.5).astype(np.uint8), 'RGBA').save(os.path.join(bdir, n_ + '.png'))
COLS = {'borde_poniente': (150, 120, 90), 'taller_arno': (200, 160, 80), 'hospital': (110, 180, 150)}
z = Image.new('RGB', (W, H), COLS['borde_poniente']); zd = ImageDraw.Draw(z)
for zz in ZONES[1:]:
    cx, cy, rx, ry = zz['datos']; zd.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=COLS[zz['id']])
z.save(os.path.join(OUT, 'zonas.png'))
Image.fromarray((walk * 255).astype(np.uint8), 'L').save(os.path.join(OUT, 'colision.png'))


def rs(s): return '"' + s.replace('"', '\\"') + '"'


with open(os.path.join(OUT, 'zonas.ron'), 'w', encoding='utf-8') as fo:
    fo.write('// Hoja del borde poniente (región Mixta «borde_poniente» de valle.ron, parte cenital). Mismo formato que el mapa del Valle.\n')
    fo.write('// Secreto tablon_de_muescas en (%d, %d); cámara bajo_la_rama: se mira desde (%d, %d), junto al corte de la rama.\n' % (SECRETOS[0][1:] + CAMARAS[0][1:]))
    fo.write('MapaValle(\n    tamano: (%d, %d),\n    mm_por_px: %.1f,\n    zonas: [\n' % (W, H, MM))
    for zz in ZONES:
        forma = 'Fondo' if zz['forma'] == 'fondo' else 'Elipse(cx: %d, cy: %d, rx: %d, ry: %d)' % tuple(zz['datos'])
        fo.write('        Zona(id: %s, nombre: %s, forma: %s, color: (%d, %d, %d), nota: %s),\n' % (rs(zz['id']), rs(zz['nombre']), forma, *COLS[zz['id']], rs(zz['nota'])))
    fo.write('    ],\n    rutas: [\n')
    for rid, nom, pts, nota in (('camino_de_la_tala', 'Camino de la tala', c_llegada, 'del puente a la línea de la cuadrilla'),
                                ('camino_del_taller', 'Al taller de Arno', c_taller, ''), ('camino_del_hospital', 'Al hospital', c_hosp, '')):
        fo.write('        Ruta(id: %s, nombre: %s, puntos: [%s], nota: %s),\n' % (rs(rid), rs(nom), ', '.join('(%d, %d)' % (max(0, min(W, p[0])), p[1]) for p in pts), rs(nota)))
    fo.write('    ],\n    puertas: [\n')
    for dd in DOORS:
        fo.write('        Puerta(zona: %s, x: %d, y: %d, umbral: (%d, %d), lado: %s, angulo: %.3f, interior: None),  // %s\n'
                 % (rs(dd['zona']), dd['x'], dd['y'], *dd['umbral'], rs(dd['lado']), dd['angulo'], dd['nota']))
    fo.write('    ],\n    capas: [],\n)\n')
print('ok')
