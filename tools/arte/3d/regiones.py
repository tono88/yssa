"""Hoja de regiones del Valle (#69): identidad de cada una de las 11 regiones de assets/progresion/valle.ron
(paleta de 5 manchas, materiales, luz y motivos), con una viñeta en mancha suelta por región.
Uso: python3 regiones.py salida_dir
"""
import sys, os, math, random, json
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
from mancha import mancha

F = '/mnt/project-files/arte/identidad-steam/fuentes/'
REG = [
 dict(id='barrios', nombre='Los barrios', vista='Cenital', pal=['#f1e3cc', '#e7c08f', '#c98a7a', '#9cb48e', '#8fa6c9'],
      mat='Cal, teja, madera pintada, huertos, ropa tendida', luz='Mañana cálida, sombras cortas',
      mot='Tejados en mosaico, patios, el cuaderno de casa', forma='casas'),
 dict(id='lindero_y_terreno', nombre='Lindero y terreno', vista='Cenital', pal=['#f3ead2', '#b7cfa4', '#9cc49a', '#c9a06a', '#d4574a'],
      mat='Hierba, tierra removida, estacas, el cordel rojo de Ari', luz='Abierta, sin techo de copas',
      mot='Surcos, el arbolito con su estaca, nudos', forma='campo'),
 dict(id='carpinteria_y_viejo_camino', nombre='Carpintería y viejo camino', vista='Cenital', pal=['#e9d3a8', '#cfa577', '#a08060', '#a9c4b0', '#7a5a44'],
      mat='Tablones, serrín, vigas, comedor de paso', luz='Dorada y polvorienta, por rendijas',
      mot='Pilas de madera, andamios, el puente del poniente', forma='tablas'),
 dict(id='estacion_y_ramal_sur', nombre='Estación y ramal sur', vista='Cenital', pal=['#e8dcc2', '#8fb8c8', '#6f8fa6', '#b8704e', '#9ec4b0'],
      mat='Tubería de cobre, óxido, cardenillo, agua quieta', luz='Reflejos fríos sobre el agua',
      mot='Depósitos, compuertas, el tablero que se reinicia', forma='agua'),
 dict(id='galerias_viejas', nombre='Galerías viejas', vista='Perfil', pal=['#8a6e5a', '#5e4a40', '#d09a4e', '#f2c86e', '#6d7f8a'],
      mat='Roca húmeda, manos de ocre, escritura en la pared', luz='Solo la lámpara: un halo ámbar',
      mot='Lumbreras, la mano ocre, nivel inundado', forma='galeria'),
 dict(id='instituto_y_archivo', nombre='Instituto y archivo', vista='Mixta', pal=['#efe6d8', '#d9cfb8', '#4f6a8a', '#a08a6a', '#b5b8c0'],
      mat='Papel, legajos, tinta azul, metal de laboratorio', luz='Blanca y pareja; abajo, bombillas',
      mot='Estanterías, la escalera del archivo, el montacargas', forma='archivo'),
 dict(id='salon', nombre='El salón (bajo las copas)', vista='Cenital', pal=['#ece2f0', '#c7b2e0', '#9c8fc4', '#f2d48a', '#bcd7a2'],
      mat='Suelo de vetas, sombra de copas, bandas de color', luz='Franjas doradas que se corren',
      mot='Hileras de troncos, el mirador, la luz que se mueve', forma='salon'),
 dict(id='grietas_del_norte', nombre='Grietas del norte', vista='Perfil', pal=['#d9d4ca', '#a9a6a0', '#7d8a96', '#c9b07a', '#b8704e'],
      mat='Piedra en terrazas, cuerda de cáñamo, poleas, musgo', luz='Cenital, que cae por la grieta',
      mot='Pasarelas de cuerda, poleas de Mara, la bomba vieja', forma='grieta'),
 dict(id='borde_norte', nombre='Borde norte', vista='Perfil', pal=['#f6f2ea', '#dfe6ec', '#a9b4dc', '#8a8a8a', '#6f7f99'],
      mat='Cornisa pálida, viento, vacío', luz='Fría y lateral, mucho cielo',
      mot='La cornisa, marcas de paso, el borde del mundo', forma='cornisa'),
 dict(id='borde_poniente', nombre='Borde poniente', vista='Mixta', pal=['#f4e1d6', '#e9a99b', '#d98a6a', '#c9a06a', '#cfe3d6'],
      mat='Tocones cortados, serrín rosado, hospital encalado', luz='Atardecer rosado, sombras largas',
      mot='La cuadrilla de Arno, la rama que se recoge', forma='poniente'),
 dict(id='meseta', nombre='La meseta', vista='Cenital', pal=['#fdf8ec', '#f3e3b0', '#e7c08f', '#c4c9d0', '#b0a4c8'],
      mat='Llano alto, metal plateado de la cápsula', luz='Total, casi sin sombra',
      mot='La cápsula, el horizonte que es un borde', forma='meseta'),
]

def hx(h): h = h.lstrip('#'); return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))

def blob(d, cx, cy, rx, ry, col, rnd, n=26):
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n; r = 1 + rnd.uniform(-0.18, 0.18)
        pts.append((cx + math.cos(a) * rx * r, cy + math.sin(a) * ry * r))
    d.polygon(pts, fill=col)

def vineta(r, W=600, H=400, seed=0):
    rnd = random.Random(seed)
    P = [hx(c) for c in r['pal']]
    im = Image.new('RGB', (W, H), P[0]); d = ImageDraw.Draw(im)
    f = r['forma']
    if f == 'casas':
        for i in range(7): blob(d, rnd.uniform(0, W), rnd.uniform(0, H), rnd.uniform(50, 110), rnd.uniform(40, 80), P[3], rnd)
        for i in range(14):
            x, y = rnd.uniform(30, W - 60), rnd.uniform(30, H - 60)
            d.rectangle((x, y, x + 52, y + 40), fill=P[rnd.choice([1, 2, 4])]); d.rectangle((x, y + 26, x + 52, y + 40), fill=P[0])
    elif f == 'campo':
        for i in range(9): d.polygon([(0, 40 + i * 44), (W, 10 + i * 44), (W, 34 + i * 44), (0, 62 + i * 44)], fill=P[1 + i % 3])
        d.line([(80, 300), (250, 180), (420, 240), (560, 120)], fill=P[4], width=5)
        blob(d, 300, 210, 40, 34, P[2], rnd)
    elif f == 'tablas':
        for i in range(10):
            x, y = rnd.uniform(0, W - 200), rnd.uniform(0, H - 30)
            d.rectangle((x, y, x + rnd.uniform(120, 260), y + 22), fill=P[rnd.choice([1, 2, 4])])
        blob(d, 470, 300, 80, 60, P[3], rnd)
    elif f == 'agua':
        blob(d, 300, 220, 230, 130, P[1], rnd); blob(d, 280, 230, 150, 80, P[2], rnd)
        for y in (60, 340): d.rectangle((0, y, W, y + 16), fill=P[3])
        for x in (120, 470): blob(d, x, 70, 40, 40, P[4], rnd)
    elif f == 'galeria':
        d.rectangle((0, 0, W, H), fill=P[1])
        blob(d, 300, 220, 260, 120, P[0], rnd)
        blob(d, 250, 230, 90, 70, P[3], rnd); blob(d, 250, 230, 40, 34, (255, 236, 190), rnd)
        for x in (420, 470): blob(d, x, 180, 16, 26, P[2], rnd)
        d.rectangle((0, 330, W, H), fill=P[4])
    elif f == 'archivo':
        for i in range(6): d.rectangle((40 + i * 92, 40, 40 + i * 92 + 70, 300), fill=P[1])
        for i in range(6):
            for j in range(8): d.rectangle((46 + i * 92, 50 + j * 31, 46 + i * 92 + rnd.uniform(30, 58), 50 + j * 31 + 20), fill=P[rnd.choice([2, 3, 4])])
        d.rectangle((0, 320, W, H), fill=P[3])
    elif f == 'salon':
        for i in range(5): d.polygon([(i * 140 - 60, 0), (i * 140 + 30, 0), (i * 140 + 170, H), (i * 140 + 80, H)], fill=P[3])
        for i in range(6): blob(d, rnd.uniform(0, W), rnd.uniform(0, H), rnd.uniform(60, 100), rnd.uniform(50, 80), P[rnd.choice([1, 2, 4])], rnd)
    elif f == 'grieta':
        d.polygon([(0, 0), (220, 0), (180, 120), (240, 220), (190, H), (0, H)], fill=P[2])
        d.polygon([(W, 0), (380, 0), (420, 140), (360, 260), (410, H), (W, H)], fill=P[1])
        for y, x0, x1 in ((120, 180, 420), (250, 235, 362)): d.line([(x0, y), ((x0 + x1) / 2, y + 22), (x1, y)], fill=P[3], width=4)
        for y in (90, 200, 320): d.rectangle((0, y, 150, y + 14), fill=P[3])
        blob(d, 470, 330, 30, 30, P[4], rnd); d.line([(470, 0), (470, 300)], fill=P[3], width=3)
    elif f == 'cornisa':
        d.rectangle((0, 0, W, 240), fill=P[1])
        d.polygon([(0, 260), (W, 210), (W, H), (0, H)], fill=P[3]); d.polygon([(0, 252), (W, 202), (W, 222), (0, 272)], fill=P[0])
        for i in range(5): d.line([(60 + i * 110, 230 - i * 9), (75 + i * 110, 215 - i * 9)], fill=P[4], width=4)
    elif f == 'poniente':
        d.rectangle((0, 0, W, 200), fill=P[1])
        for i in range(7): blob(d, 50 + i * 85, 280 + rnd.uniform(-20, 20), 30, 18, P[3], rnd)
        d.rectangle((430, 120, 560, 230), fill=P[4]); blob(d, 160, 140, 120, 40, P[2], rnd)
    elif f == 'meseta':
        d.rectangle((0, 250, W, H), fill=P[1]); blob(d, 300, 260, 70, 40, P[3], rnd); blob(d, 300, 245, 40, 24, P[4], rnd)
    return im

def hoja(out):
    os.makedirs(out, exist_ok=True)
    TW, TH, CAP = 600, 400, 170
    cols = 4; rows = math.ceil(len(REG) / cols)
    W = cols * TW + (cols + 1) * 40; H = 160 + rows * (TH + CAP + 40)
    sheet = Image.new('RGB', (W, H), hx('#f6efe2'))
    for i, r in enumerate(REG):
        cx, cy = 40 + (i % cols) * (TW + 40), 160 + (i // cols) * (TH + CAP + 40)
        v = vineta(r, TW, TH, seed=i); v.save('/tmp/_v.png'); mancha('/tmp/_v.png', '/tmp/_vm.png', 1.0, semilla=i)
        vm = Image.open('/tmp/_vm.png'); sheet.paste(vm, (cx, cy)); vm.save(os.path.join(out, f'region_{i + 1:02d}_{r["id"]}.png'))
    d = ImageDraw.Draw(sheet)
    ft = ImageFont.truetype(F + 'Fraunces-Display-SemiBold.ttf', 56); fn = ImageFont.truetype(F + 'Fraunces-Display-SemiBold.ttf', 30)
    fs = ImageFont.truetype(F + 'Fraunces-Text.ttf', 19); fi = ImageFont.truetype(F + 'Fraunces-Text-Italic.ttf', 19)
    sep = hx('#4a3428')
    d.text((40, 50), 'Regiones del Valle · identidad', font=ft, fill=sep)
    d.text((W - 900, 72), 'paleta de cinco manchas, materiales, luz y motivos', font=fi, fill=sep)
    for i, r in enumerate(REG):
        cx, cy = 40 + (i % cols) * (TW + 40), 160 + (i // cols) * (TH + CAP + 40) + TH + 12
        d.text((cx, cy), f'{i + 1}. {r["nombre"]}', font=fn, fill=sep)
        d.text((cx + TW - 110, cy + 8), r['vista'], font=fi, fill=sep)
        for k, c in enumerate(r['pal']):
            d.rounded_rectangle((cx + k * 46, cy + 44, cx + k * 46 + 38, cy + 72), 8, fill=hx(c))
        d.text((cx + 240, cy + 46), ' '.join(r['pal'][1:4]), font=fs, fill=sep)
        d.text((cx, cy + 82), r['mat'], font=fs, fill=sep)
        d.text((cx, cy + 106), 'Luz: ' + r['luz'], font=fi, fill=sep)
        d.text((cx, cy + 130), r['mot'], font=fs, fill=sep)
    sheet.save(os.path.join(out, 'hoja_regiones.png'))
    json.dump(REG, open(os.path.join(out, 'regiones.json'), 'w'), ensure_ascii=False, indent=1)

if __name__ == '__main__':
    hoja(sys.argv[1] if len(sys.argv) > 1 else '/tmp/regiones')
