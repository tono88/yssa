"""Las láminas y los objetos de «Lo que prometí».

Uso: python3 promesas.py <carpeta de trabajo> <carpeta de los png> [lámina…]
Hace falta lo mismo que para `portada/portada.py`, de donde salen los filtros
de acuarela y la manera de pintar.

Cada lámina es un SVG con capas de Inkscape de 1440 × 900: el juego usa los
1280 × 720 del centro y lo demás es margen. Los objetos van todos en una hoja,
`objetos.png`, y sus recortes en `objetos.ron`, que se escribe aquí. Los
coloca y los mueve `promesas.rs`. Mancha suelta, sin contornos.
"""
import os, random, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
PORTADA = os.path.join(AQUI, 'portada')
sys.path.insert(0, PORTADA)
from estilo_svg import capa, curva, mancha, svg  # noqa: E402
from portada import g, m, trazo  # noqa: E402

W, H = 1440, 900


def rect(x, y, w, h, col, op=1.0):
    return m(f'M{x},{y} h{w} v{h} h{-w} Z', col, op)


def pliego(d, col='#fbf4e2', manchas_='#e2c49a'):
    """Papel: casi liso, con el agua muy clara por encima."""
    return m(d, col) + g('aguada-m', m(d, manchas_, .3)) + g('aguada-xs', m(d, col, .35))


def elip(x, y, rx, ry, col, op=1.0):
    return f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{col}" opacity="{op}"/>'


def grad(id_, a, b, c=None):
    medio = f'<stop offset=".55" stop-color="{c}"/>' if c else ''
    return f'<linearGradient id="{id_}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{a}"/>{medio}<stop offset="1" stop-color="{b}"/></linearGradient>'


def halo(id_, col, op=.9):
    return f'<radialGradient id="{id_}">' + ''.join(f'<stop offset="{i / 8}" stop-color="{col}" stop-opacity="{op * (1 - i / 8) ** 1.7:.3f}"/>' for i in range(9)) + '</radialGradient>'


def manchas(r, cols, n, caja, tam=(90, 260), op=(.14, .34)):
    x0, y0, x1, y1 = caja
    s = ''.join(m(mancha(r.uniform(x0, x1), r.uniform(y0, y1), r.uniform(*tam), r.uniform(tam[0] * .5, tam[1] * .55), .3, rnd=r), r.choice(cols), r.uniform(*op)) for _ in range(n))
    return capa('Aguadas', g('aguada-g', s), 'multiply', .9)


def ventana(x, y, w, h, luz='#fff1c4'):
    s = rect(x - 16, y - 16, w + 32, h + 32, '#9a7350') + rect(x, y, w, h, luz)
    s += trazo(f'M{x + w / 2},{y} V{y + h} M{x},{y + h * .52} H{x + w}', '#9a7350', 11, .95)
    return s


def haz(d, col='#fff0bd', op=.5):
    return f'<g filter="url(#difuso)"><path d="{d}" fill="{col}" opacity="{op}"/></g>'


def tablas(r, y0, y1, col, n=7):
    s = ''
    for i in range(n):
        y = y0 + (y1 - y0) * i / n
        s += trazo(f'M-30,{y + r.uniform(-3, 3):.0f} C400,{y + r.uniform(-7, 7):.0f} 1000,{y + r.uniform(-7, 7):.0f} {W + 30},{y:.0f}', col, r.uniform(2, 6), r.uniform(.3, .6))
    return s


# --- láminas ---------------------------------------------------------------------

def cocina():
    """La cocina de Orla: la lumbre, las repisas y la mañana en la ventana."""
    r = random.Random(3)
    c = capa('Pared', rect(-20, -20, W + 40, H + 40, 'url(#p)'), 'normal') + manchas(r, ['#e8a86a', '#d98a5a', '#f2cf8a', '#c9a0a0'], 20, (0, 0, W, 560))
    c += capa('Ventana', g('aguada-s', ventana(150, 110, 230, 230)) * 2, 'normal')
    rep = rect(560, 196, 760, 18, '#8a5f42') + rect(620, 330, 640, 16, '#8a5f42')
    x = 590
    while x < 1290:
        w = r.uniform(34, 62); h = r.uniform(50, 104)
        rep += m(f'M{x},{196} v{-h * .7:.0f} q{w / 2:.0f},{-h * .5:.0f} {w:.0f},0 v{h * .7:.0f} Z', r.choice(['#b9604a', '#7f9a6a', '#d9a94f', '#6f8aa6', '#c98a70', '#8d7a9c']), .95)
        x += w + r.uniform(12, 30)
    x = 650
    while x < 1230:
        w = r.uniform(26, 44)
        rep += trazo(f'M{x:.0f},346 v{r.uniform(26, 44):.0f}', '#6d4a3a', 4, .9) + elip(x, 346 + r.uniform(50, 62), w * .5, w * .62, r.choice(['#b98a5a', '#8a6a5a', '#a8a08c']), .95)
        x += w + r.uniform(30, 60)
    c += capa('Repisas', g('aguada-s', rep) * 2, 'normal')
    fog = rect(-30, 640, W + 60, 300, '#a9654a') + rect(-30, 612, W + 60, 44, '#d3a07a')
    lad = ''.join(rect(i * 132 + (j % 2) * 66 - 80 + r.uniform(-4, 4), 668 + j * 62, r.uniform(108, 122), 50, r.choice(['#8f4f3e', '#b9735a', '#9a5a48', '#c08468']), r.uniform(.4, .75)) for j in range(4) for i in range(13))
    c += capa('Fogón', g('aguada-m', fog) * 2 + g('aguada-s', lad), 'normal')
    boc = ''.join(m(f'M{x - 92},900 V760 C{x - 88},700 {x + 88},700 {x + 92},760 V900 Z', '#4a2a2a') + elip(x, 850, 70, 60, '#ff9a4a', .85) + elip(x, 868, 44, 36, '#ffd98a', .95) for x in (420, 720, 1020))
    c += capa('Lumbre', g('aguada-s', boc) * 2, 'normal')
    return c + haz('M150,110 L380,110 L900,760 L420,760 Z'), grad('p', '#f3d9ae', '#dba982')


def rincon():
    """La sala de Orla, con la lámpara baja y los libros de Clara abiertos."""
    r = random.Random(5)
    c = capa('Pared', rect(-20, -20, W + 40, H + 40, 'url(#p)'), 'normal') + manchas(r, ['#b98a9c', '#8c7fa8', '#d9a07a', '#a98a7a'], 22, (0, 0, W, H))
    sue = rect(-30, 690, W + 60, 240, '#8a6660')
    alf = elip(720, 800, 620, 96, '#b0705e', .95) + elip(720, 800, 520, 74, '#d9a07a', .8) + elip(720, 800, 400, 54, '#b98a9c', .7)
    c += capa('Suelo', g('aguada-m', sue) * 2 + g('aguada-s', alf), 'normal')
    mes = rect(1010, 520, 380, 26, '#7a5240') + rect(1040, 540, 22, 190, '#7a5240') + rect(1340, 540, 22, 190, '#7a5240')
    mes += m('M1090,516 L1190,486 L1200,512 Z M1200,512 L1206,484 L1306,510 Z', '#f5ead0') + trazo('M1112,508 L1186,489 M1118,512 L1190,496 M1216,492 L1290,508 M1214,500 L1280,512', '#8a7a8c', 3, .8)
    mes += rect(1316, 470, 60, 16, '#6f8aa6') + rect(1310, 486, 66, 16, '#b9604a') + rect(1318, 502, 56, 16, '#7f9a6a')
    mes += trazo('M1040,520 V430', '#5a3a30', 9, .95) + m('M990,432 L1090,432 L1066,366 L1014,366 Z', '#f0b45a')
    c += capa('Mesa de estudiar', g('aguada-s', mes) * 2, 'normal')
    sil = m('M170,300 C150,290 380,290 366,306 L380,640 L150,640 Z', '#9a5f58') + m('M130,560 C200,540 360,540 420,566 L420,700 L130,700 Z', '#b3736a') + m('M104,500 C130,480 160,490 164,540 L160,720 L108,720 Z M392,500 C420,480 446,490 448,540 L444,720 L396,720 Z', '#8a5250')
    c += capa('Sillón', g('aguada-s', sil) * 2, 'normal')
    return c + capa('Luz', '<ellipse cx="1040" cy="470" rx="620" ry="470" fill="url(#l)"/><ellipse cx="720" cy="560" rx="460" ry="360" fill="url(#l)" opacity=".6"/>', 'normal'), grad('p', '#7f6a8c', '#a87c78') + halo('l', '#ffdc9a', .62)


def suelo():
    """El suelo de la casa de Orla, visto desde arriba, con el papel de Ari."""
    r = random.Random(7)
    c = capa('Tablas', rect(-20, -20, W + 40, H + 40, '#c4936a') + g('pincel-seco', tablas(r, 0, H, '#8a5f46', 9)), 'normal') + manchas(r, ['#a8704c', '#e2b98a', '#9a7a86'], 22, (0, 0, W, H))
    som = m('M560,96 L1302,72 L1322,824 L574,840 Z', '#6b4a52', .45)
    pap = pliego('M546,80 L1290,58 L1306,806 L560,824 Z')
    c += capa('Papel', g('aguada-m', som) + pap, 'normal')
    cera = ''
    for x, y, a, col in [(120, 760, -24, '#c4503c'), (210, 806, 12, '#4f7a9c'), (330, 742, -50, '#6f9a52'), (420, 818, 8, '#e9b23f'), (1352, 700, 70, '#8a5a9c'), (1376, 420, 100, '#3f3a4a')]:
        cera += f'<g transform="translate({x},{y}) rotate({a})">' + rect(-52, -11, 92, 22, col) + m('M40,-11 L62,0 L40,11 Z', col) + rect(-34, -12, 30, 24, '#f7ead0', .8) + '</g>'
    tor = ''.join(f'<g transform="translate({x},{y}) rotate({a})">' + elip(0, 0, 13, 11, '#8d8a92') + trazo(f'M8,2 C22,{b} 34,6 44,{-b}', '#7a7680', 8, .95) + '</g>' for x, y, a, b in [(96, 120, 20, 10), (150, 180, 70, -8), (70, 230, -30, 9), (190, 104, 120, 5)])
    c += capa('Ceras y tornillos torcidos', g('aguada-xs', cera + tor) * 2, 'normal')
    return c + haz('M-60,-60 L420,-60 L900,960 L200,960 Z', op=.4), ''


def tazas():
    """La mesa de Emil desde arriba: papeles, números y cercos de taza."""
    r = random.Random(11)
    c = capa('Mesa', rect(-20, -20, W + 40, H + 40, '#8f6650') + g('pincel-seco', tablas(r, 0, H, '#5f3f38', 12)), 'normal') + manchas(r, ['#6d4a50', '#b98a62', '#5a5470'], 20, (0, 0, W, H))
    pap = ''
    for _ in range(17):
        x, y, a = r.uniform(120, W - 160), r.uniform(120, H - 120), r.uniform(-28, 28)
        w, h = r.uniform(150, 240), r.uniform(180, 260)
        s = rect(-w / 2 + 8, -h / 2 + 10, w, h, '#4a3540', .35) + rect(-w / 2, -h / 2, w, h, r.choice(['#f6ecd4', '#efe2c4', '#f9f2e0', '#dfe4de']))
        k = r.random()
        if k < .4:
            s += trazo('M' + ' L'.join(f'{-w * .4 + i * w * .1:.0f},{r.uniform(-20, 40):.0f}' for i in range(9)), '#b5564a', 4, .7) + trazo(f'M{-w * .4:.0f},{h * .3:.0f} H{w * .38:.0f} M{-w * .4:.0f},{h * .3:.0f} V{-h * .3:.0f}', '#5a5470', 3, .6)
        elif k < .75:
            s += trazo(' '.join(f'M{-w * .4:.0f},{-h * .38 + i * 22:.0f} h{r.uniform(.4, .78) * w:.0f}' for i in range(int(h * .74 / 22))), '#6a6078', 3, .5)
        else:
            s += ''.join(f'<circle cx="{r.uniform(-w * .1, w * .1):.0f}" cy="{r.uniform(-20, 20):.0f}" r="{q}" fill="none" stroke="#4f6b44" stroke-width="4" opacity=".55"/>' for q in (22, 38, 55, 73))
        pap += f'<g transform="translate({x:.0f},{y:.0f}) rotate({a:.0f})">{s}</g>'
    c += capa('Papeles', pap + g('aguada-xs', pap, op=.5), 'normal')
    cer = ''.join(f'<circle cx="{r.uniform(160, W - 160):.0f}" cy="{r.uniform(150, H - 150):.0f}" r="{r.uniform(34, 42):.0f}" fill="none" stroke="#7a4a34" stroke-width="{r.uniform(4, 8):.0f}" opacity=".4"/>' for _ in range(9))
    return c + capa('Cercos', g('aguada-xs', cer), 'multiply'), ''


def bomba():
    """La estación de bombeo: el muro, los tubos y la bomba que sí falla."""
    r = random.Random(13)
    c = capa('Muro', rect(-20, -20, W + 40, H + 40, 'url(#p)'), 'normal') + manchas(r, ['#4f7a82', '#7f8aa0', '#a8b09a', '#5a5470', '#c9a07a'], 26, (0, 0, W, H))
    t = ''
    for x in (240, 480, 720, 960, 1200):
        t += rect(x - 26, -30, 52, 760, '#b07a4c') + rect(x - 20, -30, 13, 760, '#e0b27a', .85) + rect(x + 12, -30, 12, 760, '#7a4e3c', .7)
        for y in (110, 600):
            t += rect(x - 38, y, 76, 34, '#8a5a40') + elip(x - 24, y + 17, 6, 6, '#e0b27a') + elip(x + 24, y + 17, 6, 6, '#e0b27a')
    t += rect(-30, 690, W + 60, 74, '#a56f48') + rect(-30, 700, W + 60, 16, '#dba970', .85) + rect(-30, 742, W + 60, 18, '#704636', .7)
    c += capa('Tubos', g('aguada-s', t) * 2, 'normal')
    sue = rect(-30, 800, W + 60, 130, '#4d5a62') + ''.join(m(mancha(r.uniform(60, W - 60), r.uniform(836, 880), r.uniform(60, 160), r.uniform(8, 18), .2, rnd=r), '#a9d0d0', .5) for _ in range(9))
    return c + capa('Suelo mojado', g('aguada-m', sue) * 2, 'normal') + haz('M980,-40 L1440,-40 L1000,940 L520,940 Z', '#e9f0d0', .3), grad('p', '#8aa3a0', '#5f7480')


def papeles():
    """Una mesa del archivo, entre legajos hasta el techo."""
    r = random.Random(17)
    c = capa('Fondo', rect(-20, -20, W + 40, H + 40, '#6d5650'), 'normal') + manchas(r, ['#4a3a48', '#8a6a5a', '#5a5470'], 14, (0, 0, W, 460))
    s = ''
    for f in range(3):
        y = 150 + f * 150
        x = -10
        while x < W + 20:
            w, h = r.uniform(20, 52), r.uniform(76, 122)
            s += rect(x, y - h, w, h, r.choice(['#c9a577', '#b0855a', '#9a6a52', '#8d8a6a', '#a8757a', '#76809a', '#d9c090']), .95)
            if r.random() < .4:
                s += rect(x + w * .2, y - h * .6, w * .6, h * .2, '#f1e4c6', .9)
            x += w + (r.uniform(20, 60) if r.random() < .1 else r.uniform(1, 5))
        s += rect(-30, y, W + 60, 18, '#5a3c34')
    c += capa('Legajos', g('aguada-xs', s) * 2, 'normal')
    mes = m(f'M-30,500 L{W + 30},492 L{W + 30},{H + 30} L-30,{H + 30} Z', '#a87650')
    c += capa('Mesa', g('aguada-m', mes) * 2 + g('pincel-seco', tablas(r, 520, H, '#6d4638', 7)), 'normal')
    lam = trazo('M720,-20 V70', '#3a2a30', 7, .95) + m('M600,132 C620,66 820,66 840,132 Z', '#4f7a5a') + elip(720, 134, 96, 12, '#fff3cf')
    return c + capa('Lámpara', g('aguada-xs', lam) * 2 + '<ellipse cx="720" cy="480" rx="820" ry="480" fill="url(#l)"/>', 'normal'), halo('l', '#ffe2a0', .5)


def pared():
    """La pared de la grieta, con sus terrazas, pasarelas y marcas de agua."""
    r = random.Random(19)
    c = capa('Roca', rect(-20, -20, W + 40, H + 40, 'url(#p)'), 'normal') + manchas(r, ['#a86a52', '#d9a07a', '#8c6f8a', '#e2bb8a', '#7a5a62'], 40, (0, 0, W, H), (100, 320), (.18, .42))
    v = ''.join(trazo(curva([(x, -20), (x + r.uniform(-40, 40), 240), (x + r.uniform(-60, 60), 520), (x + r.uniform(-70, 70), 930)]), r.choice(['#7a4e4a', '#e8c49a', '#8a6478']), r.uniform(4, 16), r.uniform(.22, .5)) for x in range(-20, W + 40, 62))
    c += capa('Vetas', g('pincel-seco', v), 'normal')
    ter = ''
    for x, y, w in [(-40, 330, 250), (-40, 600, 200), (1230, 240, 260), (1270, 520, 220)]:
        ter += rect(x, y, w, 26, '#6d463e') + rect(x + 24, y - 120, w - 60, 122, r.choice(['#d9b48a', '#c98f70', '#b9a08a'])) + rect(x + w * .4, y - 74, 38, 72, '#5a3a40') + rect(x + w * .4 + 52, y - 90, 30, 32, '#ffd98a')
    cu = trazo('M210,346 C420,420 520,300 640,330 M1230,256 C1100,330 1010,210 900,250', '#6d463e', 6, .5)
    c += capa('Terrazas', g('aguada-s', ter) * 2 + g('pincel', cu), 'normal')
    lin = trazo(f'M-20,742 C400,728 900,752 {W + 20},738', '#b5463c', 9, .75)
    sue = m(f'M-30,800 C300,776 1100,784 {W + 30},804 V{H + 40} H-30 Z', '#7a5550')
    return c + capa('La línea roja', g('pincel-seco', lin), 'normal') + capa('Suelo', g('aguada-m', sue) * 2, 'normal') + haz('M900,-40 L1500,-40 L900,940 L300,940 Z', op=.35), grad('p', '#e0b088', '#a87062')


def silla():
    """El comedor de Edda por la mañana, con la mesa arrimada."""
    r = random.Random(23)
    c = capa('Pared', rect(-20, -20, W + 40, H + 40, 'url(#p)'), 'normal') + manchas(r, ['#e2b96a', '#c9d0a0', '#d99a7a', '#b9a0b0'], 20, (0, 0, W, 600))
    c += capa('Ventana', g('aguada-s', ventana(940, 110, 300, 270)) * 2, 'normal')
    cua = rect(180, 150, 150, 120, '#9a7350') + rect(194, 164, 122, 92, '#dfe4d0') + m('M194,256 C220,210 250,220 270,236 C290,214 306,220 316,256 Z', '#7f9a6a') + rect(390, 190, 96, 120, '#9a7350') + rect(402, 202, 72, 96, '#f0d2b0')
    c += capa('Cuadros', g('aguada-xs', cua) * 2, 'normal')
    sue = m(f'M-30,640 L{W + 30},632 V{H + 40} H-30 Z', '#c08a62')
    c += capa('Suelo', g('aguada-m', sue) * 2 + g('pincel-seco', tablas(r, 660, H, '#8a5a44', 5)), 'normal')
    mes = rect(-40, 430, 330, 34, '#8a5a40') + rect(230, 460, 30, 260, '#8a5a40') + m('M-40,424 L300,424 L312,520 C250,540 200,510 140,528 C80,544 20,516 -40,530 Z', '#f3e6cc') + elip(90, 424, 60, 12, '#b9604a') + elip(210, 424, 44, 10, '#6f8aa6')
    c += capa('Mesa', g('aguada-s', mes) * 2, 'normal')
    return c + haz('M940,110 L1240,110 L1000,900 L500,900 Z', op=.55), grad('p', '#f4e2b4', '#e6bf92')


def mesa():
    """La comida del domingo. La gente la pone el juego, detrás del mantel."""
    r = random.Random(29)
    c = capa('Pared', rect(-20, -20, W + 40, H + 40, 'url(#p)'), 'normal') + manchas(r, ['#e2a96a', '#d98a70', '#f2cf8a', '#b98aa0'], 26, (0, 0, W, 640))
    c += capa('Ventana', g('aguada-s', ventana(560, 70, 320, 190)) * 2, 'normal')
    rep = rect(150, 190, 260, 16, '#8a5f42') + ''.join(elip(x, 160, 22, 28, col) for x, col in [(190, '#b9604a'), (250, '#e2c49a'), (310, '#6f8aa6'), (370, '#7f9a6a')])
    c += capa('Repisa', g('aguada-xs', rep) * 2, 'normal')
    return c + haz('M560,70 L880,70 L1240,760 L300,760 Z', op=.6), grad('p', '#f6dfae', '#d99a76')


def mantel():
    """Lo que va delante de la gente: la mesa puesta."""
    r = random.Random(31)
    s = pliego(f'M-30,560 C300,540 1140,540 {W + 30},560 V{H + 40} H-30 Z', '#f6ead2', '#e0b89a')
    som = ''.join(m(f'M{x},640 C{x + 20},740 {x - 12},820 {x + 10},{H + 40} L{x + 60},{H + 40} C{x + 40},820 {x + 52},740 {x + 34},640 Z', r.choice(['#d9c0a8', '#c9b0b8']), .4) for x in range(-10, W, 150))
    fr = trazo(f'M-30,640 C300,626 1140,626 {W + 30},640 M-30,662 C300,648 1140,648 {W + 30},662', '#b5564a', 7, .75)
    pl = ''
    for i, x in enumerate([200, 330, 460, 590, 850, 980, 1110, 1240, 720]):
        pl += elip(x, 598, 66, 17, '#d9b8a4') + elip(x, 594, 60, 14, '#fffaf0')
        if i != 8:
            pl += elip(x, 590, 36, 9, r.choice(['#d98a4a', '#9ab06a', '#c4623f', '#e9b85a']))
    pl += m('M440,560 h76 l-8,-46 h-60 Z M930,564 h92 c4,-60 -96,-60 -92,0 Z', '#b9604a') + m('M620,566 c-10,-40 60,-52 84,-22 c26,-20 70,0 58,24 Z', '#d9a05a') + elip(790, 556, 22, 20, '#6f8aa6')
    return capa('Mantel', s + g('aguada-s', som, 'multiply') + g('pincel-seco', fr), 'normal') + capa('Platos', g('aguada-xs', pl) * 2, 'normal'), ''


# --- objetos ---------------------------------------------------------------------

def olla(col, osc, luz):
    s = m('M34,72 C30,190 60,226 140,226 C220,226 250,190 246,72 Z', col) + m('M200,76 C214,150 200,206 150,224 C226,224 250,186 246,74 Z', osc, .7)
    s += m('M6,100 C-6,84 10,72 40,82 L42,112 Z M274,100 C286,84 270,72 240,82 L238,112 Z', osc)
    s += elip(140, 72, 108, 26, osc) + elip(140, 74, 94, 19, '#e3a862') + elip(118, 72, 34, 7, '#f7d79a')
    return g('aguada-s', s) * 2 + g('pincel', trazo('M62,112 C62,160 70,190 92,206', luz, 9, .7))


def vapor():
    r = random.Random(2)
    return g('aguada-s', ''.join(m(mancha(80 + r.uniform(-22, 22), 80 + r.uniform(-22, 22), r.uniform(30, 44), r.uniform(26, 40), .2, rnd=r), '#fff8ea', .5) for _ in range(5)))


def espuma():
    r = random.Random(4)
    s = ''.join(elip(30 + i * 19, 46 + r.uniform(-8, 6), r.uniform(15, 24), r.uniform(14, 22), r.choice(['#fff4dc', '#f6dcae', '#fbe8c6'])) for i in range(12))
    return g('aguada-xs', s + m('M40,50 C36,90 56,116 52,136 C70,120 62,80 70,54 Z M176,52 C182,90 170,110 180,126 C196,104 194,80 200,54 Z', '#f6dcae')) * 2


def cuchara():
    return g('aguada-xs', m('M20,18 C10,34 14,62 30,68 C46,64 50,36 40,18 C34,8 26,8 20,18 Z', '#a8714a') + m('M25,60 L37,60 L44,250 L30,252 Z', '#b98254')) * 2 + g('pincel', trazo('M33,70 L38,240', '#e2b888', 4, .7))


def noa():
    """Noa de espaldas a quien mira, envuelta en la manta de rayas de Orla."""
    s = m('M36,214 C30,120 110,84 220,84 C350,84 430,130 432,214 C430,276 340,300 226,300 C110,300 40,280 36,214 Z', '#e9d3b0')
    ray = ''.join(m(f'M{x},{92 + abs(x - 236) * .09:.0f} C{x + 26},150 {x + 24},230 {x + 4},{298 - abs(x - 236) * .1:.0f} L{x + 34},{296 - abs(x - 220) * .1:.0f} C{x + 54},230 {x + 54},150 {x + 32},{90 + abs(x - 220) * .1:.0f} Z', col, .9) for x, col in [(150, '#c4623f'), (214, '#6f8aa6'), (278, '#d9a94f'), (342, '#7f9a6a')])
    cab = elip(96, 156, 76, 72, '#e3ae8a') + m('M22,150 C20,90 70,70 112,80 C160,92 176,130 168,156 C140,128 80,120 60,150 C50,170 30,176 22,150 Z', '#5a3a30') + elip(78, 184, 18, 11, '#e08f78', .7)
    ojo = trazo('M50,166 q12,10 24,2', '#4a2a26', 5, .95) + trazo('M44,198 q8,6 15,0', '#a85a4a', 4, .9)
    man = elip(168, 210, 24, 19, '#e3ae8a')
    return g('aguada-s', s) * 2 + g('aguada-s', ray) + g('aguada-xs', cab + man) * 2 + g('pincel', ojo)


def aro():
    return g('aguada-xs', '<circle cx="90" cy="90" r="70" fill="none" stroke="#fff3d0" stroke-width="13"/>') * 2


GRIS, GRIS_O = '#ffffff', '#b9b4bc'


# Como el lápiz del estilo, con más sitio alrededor: los trazos sueltos no
# cuentan para el tamaño del filtro.
CERA = '''<filter id="cera" x="-40%" y="-60%" width="180%" height="220%">
 <feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="2" seed="4" result="t"/>
 <feDisplacementMap in="SourceGraphic" in2="t" scale="2.4" xChannelSelector="R" yChannelSelector="G" result="d"/>
 <feColorMatrix in="t" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -1.6 1.9" result="g"/>
 <feComposite in="d" in2="g" operator="in"/>
</filter>'''


def cera(d, col=GRIS, borde=GRIS_O):
    """A la cera, como dibuja un niño: relleno a rayas. Se tiñe en el juego."""
    id_ = f'c{abs(hash(d)) % 10 ** 8}'
    ray = ''.join(trazo(f'M{x},-20 L{x - 190},420', borde, 6, .55) for x in range(0, 720, 15))
    return g('cera', f'<clipPath id="{id_}"><path d="{d}"/></clipPath>' + m(d, col) + f'<g clip-path="url(#{id_})">{ray}</g>' + f'<path d="{d}" fill="none" stroke="{borde}" stroke-width="9" stroke-linejoin="round"/>')


def cuerpo(i):
    return cera(['M60,300 C40,160 70,50 170,46 C280,42 310,160 292,302 C250,330 240,296 214,310 C186,330 170,300 142,314 C110,332 90,300 60,300 Z',
                 'M176,30 L214,80 L262,60 L270,116 L326,130 L300,180 L330,230 L280,250 L268,306 L212,288 L176,326 L140,288 L84,306 L72,250 L22,230 L52,180 L26,130 L82,116 L90,60 L138,80 Z',
                 'M36,180 C30,90 110,44 176,44 C250,44 326,92 318,180 L300,316 L250,316 L240,262 L116,262 L104,316 L54,316 Z'][i])


def boca(i):
    return g('cera', [trazo('M16,24 C50,74 130,74 164,24', '#5a2a30', 11, 1),
                       m('M14,22 H166 V62 H14 Z', '#5a2a30') + m('M22,24 l14,24 l14,-24 Z M54,24 l14,24 l14,-24 Z M86,24 l14,24 l14,-24 Z M118,24 l14,24 l14,-24 Z', '#fffaf0'),
                       elip(90, 42, 34, 32, '#5a2a30') + elip(90, 56, 20, 14, '#d9706a')][i])


def brazos(i):
    d = ['M130,120 C70,100 40,60 20,20 M390,120 C450,100 480,60 500,20 M20,20 l-12,-14 M20,20 l6,-18 M500,20 l12,-14 M500,20 l-6,-18',
         'M130,90 C80,90 60,130 30,120 M130,130 C80,140 70,180 34,176 M390,90 C440,90 460,130 490,120 M390,130 C440,140 450,180 486,176',
         'M130,110 C60,120 60,190 90,226 M390,110 C460,120 460,190 430,226'][i]
    fin = [elip(20, 20, 17, 17, GRIS) + elip(500, 20, 17, 17, GRIS), '', m('M66,214 h48 l-8,34 h-34 Z M406,214 h48 l-8,34 h-34 Z', GRIS)][i]
    return '<g transform="translate(0,24)">' + g('cera', f'<path d="{d}" fill="none" stroke="{GRIS_O}" stroke-width="27" stroke-linecap="round"/><path d="{d}" fill="none" stroke="{GRIS}" stroke-width="16" stroke-linecap="round"/>' + fin) + '</g>'


def ojo():
    return g('cera', elip(34, 34, 29, 29, '#fffdf6') + '<circle cx="34" cy="34" r="29" fill="none" stroke="#3a2a36" stroke-width="6"/>' + elip(37, 37, 12, 13, '#2f2230'))


def taza(col, osc, dentro):
    s = m('M94,40 C132,30 136,80 96,78 L92,66 C116,66 114,48 92,52 Z', osc) + elip(56, 58, 48, 46, osc) + elip(56, 54, 48, 45, col) + elip(56, 54, 36, 33, osc, .8) + elip(56, 56, 32, 29, dentro)
    return g('aguada-xs', s) * 2 + g('pincel', trazo('M36,44 q10,-14 24,-12', '#fff6e2', 5, .8))


def otra(i):
    s = [m('M18,30 H98 V104 H18 Z', '#3f4a62') + elip(58, 66, 27, 27, '#23263a') + elip(50, 58, 9, 7, '#8fa0c0', .8),
         elip(58, 62, 44, 43, '#b98a5a') + elip(58, 62, 34, 33, '#6a4636') + trazo('M40,70 L20,22 M52,74 L48,10 M66,72 L84,14 M74,64 L106,34', '#d9a94f', 9, 1) + trazo('M52,74 L48,10', '#b5564a', 9, 1),
         m('M20,60 C18,28 50,14 78,22 C108,32 110,74 88,94 C60,110 24,98 20,60 Z', '#9a938c') + m('M34,54 C42,36 64,30 80,38 C70,46 50,50 34,54 Z', '#d3ccc0')][i]
    return g('aguada-xs', s) * 2


def mano():
    s = m('M30,152 C24,110 22,90 34,76 L32,30 C32,16 48,16 50,30 L54,66 C62,56 74,58 76,68 C84,60 96,64 96,76 C106,70 114,78 112,90 L106,132 L104,156 Z', '#dca681')
    return g('aguada-xs', s + m('M24,146 L110,150 L112,196 L22,194 Z', '#5f7f9a')) * 2 + g('pincel', trazo('M55,70 L58,96 M77,72 L78,98 M96,80 L95,102', '#a86a50', 4, .7))


def marca():
    return g('cera', trazo('M10,34 L28,56 L66,10', '#fffaf0', 13, 1)) * 2


def esfera():
    s = '<circle cx="100" cy="100" r="92" fill="#8a5a40"/><circle cx="100" cy="100" r="78" fill="#f7edd6"/>'
    ray = ' '.join(f'M100,100 m{x1},{y1} L{100 + x2},{100 + y2}' for x1, y1, x2, y2 in [(-62, 0, -74, 0), (-54, -31, -64, -37), (-31, -54, -37, -64), (0, -62, 0, -74), (31, -54, 37, -64), (54, -31, 64, -37), (62, 0, 74, 0)])
    return g('aguada-xs', s) * 2 + elip(100, 100, 76, 76, '#f7edd6', .7) + g('pincel', trazo(ray, '#5a3a40', 5, .9) + trazo('M160,54 A74,74 0 0 1 174,100', '#c4503c', 9, .8))


def aguja():
    return g('aguada-xs', m('M12,8 L18,8 L22,96 L8,96 Z', '#b5463c') + elip(15, 96, 13, 13, '#4a2f38')) * 2


def papel():
    s = pliego('M8,10 L168,6 L174,226 L12,232 Z', '#ffffff', '#cfc6c0')
    ren = trazo(' '.join(f'M30,{y} h{w}' for y, w in [(96, 116), (118, 104), (140, 120), (162, 88), (184, 112), (206, 60)]), '#8d8794', 5, .55)
    return s + g('pincel-seco', ren)


def agarre():
    return g('aguada-xs', m('M8,40 C10,14 50,6 84,14 C112,20 112,50 90,60 C60,72 10,70 8,40 Z', '#8a5f58') + m('M18,32 C30,16 66,14 88,22 C80,32 40,36 18,32 Z', '#e8c8a4')) * 2


def silla_():
    """La silla de más, sin patas: se ponen aparte para que cojee."""
    s = m('M52,14 C60,2 80,4 80,18 L88,268 L56,268 Z M256,14 C248,2 228,4 228,18 L220,268 L252,268 Z', '#8a5a3e')
    s += m('M66,40 C120,26 190,26 242,40 L240,80 C190,68 120,68 68,80 Z M70,112 C120,100 190,100 238,112 L236,146 C190,136 120,136 72,146 Z', '#b07a50')
    s += m('M22,268 C80,250 230,250 286,268 L306,318 C230,340 80,340 4,318 Z', '#c9935f') + m('M4,318 C80,340 230,340 306,318 L304,340 C230,362 80,362 6,340 Z', '#8a5a3e')
    return g('aguada-s', s) * 2 + g('pincel', trazo('M40,290 C110,276 210,276 268,290 M34,306 C110,292 210,292 280,306', '#8a5a3e', 4, .5))


def pata():
    return g('aguada-xs', m('M6,4 L40,4 L34,166 L14,166 Z', '#8a5a3e') + m('M10,6 L20,6 L20,164 L15,164 Z', '#c9935f', .8)) * 2


def pliegue():
    return g('aguada-xs', m('M4,8 L84,4 L86,16 L6,20 Z', '#fbf1d9') + m('M6,17 L86,13 L86,17 L6,21 Z', '#b9a08c', .8)) * 2


def tarjeta():
    s = pliego('M20,26 C240,14 700,18 942,24 C950,160 946,360 940,492 C700,504 260,500 24,494 C12,360 14,160 20,26 Z')
    som = m('M34,40 C240,30 700,34 954,40 C962,170 958,380 950,508 C700,516 280,514 38,508 Z', '#4a3040', .45)
    r = random.Random(9)
    man = ''.join(m(mancha(r.uniform(60, 900), r.choice([r.uniform(36, 70), r.uniform(440, 480)]), r.uniform(50, 130), r.uniform(12, 30), .3, rnd=r), r.choice(['#f0c98a', '#e8b0a0', '#c9d0b0', '#c9b8d8']), r.uniform(.25, .5)) for _ in range(12))
    return g('aguada-s', som) + s + g('aguada-s', man, 'multiply')


def tachon():
    return g('pincel-seco', trazo('M8,18 C120,8 260,26 392,12', '#b5463c', 9, 1)) * 2


def cerco():
    return g('pincel-seco', '<ellipse cx="120" cy="60" rx="106" ry="46" fill="none" stroke="#fff3d0" stroke-width="10"/>') * 2


def velo():
    return '<rect x="0" y="0" width="8" height="8" fill="#ffffff"/>'


OBJETOS = {
    'tarjeta': (970, 530, tarjeta),
    'olla_0': (282, 240, lambda: olla('#b9604a', '#7f3a36', '#f0b49a')), 'olla_1': (282, 240, lambda: olla('#6f8aa6', '#45597a', '#cfe0ee')), 'olla_2': (282, 240, lambda: olla('#7f9a6a', '#4f6b4a', '#dbe6c0')),
    'noa': (460, 320, noa), 'cuerpo_0': (352, 346, lambda: cuerpo(0)), 'cuerpo_1': (352, 346, lambda: cuerpo(1)), 'cuerpo_2': (352, 346, lambda: cuerpo(2)),
    'brazos_0': (530, 290, lambda: brazos(0)), 'brazos_1': (530, 290, lambda: brazos(1)), 'brazos_2': (530, 290, lambda: brazos(2)),
    'silla': (312, 372, silla_), 'cuchara': (62, 262, cuchara), 'esfera': (204, 204, esfera), 'aguja': (32, 114, aguja), 'papel': (186, 242, papel), 'mano': (124, 204, mano),
    'pata': (46, 172, pata), 'aro': (184, 184, aro), 'vapor': (164, 164, vapor), 'espuma': (272, 146, espuma), 'cerco': (244, 124, cerco),
    'boca_0': (182, 88, lambda: boca(0)), 'boca_1': (182, 88, lambda: boca(1)), 'boca_2': (182, 88, lambda: boca(2)),
    'taza_0': (134, 112, lambda: taza('#e9dcc4', '#b39a86', '#6a3f2c')), 'taza_1': (134, 112, lambda: taza('#7d9cc4', '#4f6a92', '#7a4a30')), 'taza_2': (134, 112, lambda: taza('#cf7a62', '#92483e', '#5a3426')),
    'cosa_0': (120, 116, lambda: otra(0)), 'cosa_1': (120, 116, lambda: otra(1)), 'cosa_2': (120, 116, lambda: otra(2)),
    'agarre': (116, 76, agarre), 'marca': (78, 68, marca), 'ojo': (70, 70, ojo), 'pliegue': (92, 26, pliegue), 'tachon': (402, 34, tachon), 'velo': (8, 8, velo),
}
HOJA = 2040


def hoja_de_objetos():
    """Cada objeto en su hueco, por filas, y los recortes para el juego."""
    x = y = alto = 0
    s, ron = '', []
    for n, (w, h, f) in OBJETOS.items():
        if x + w > HOJA:
            x, y, alto = 0, y + alto + 14, 0
        s += f'<g inkscape:groupmode="layer" inkscape:label="{n}" transform="translate({x},{y})">{f()}</g>\n'
        ron.append(f'    "{n}": ({x}, {y}, {w}, {h}),')
        x, alto = x + w + 14, max(alto, h)
    return s, y + alto, '// Lo escribe tools/arte/promesas.py: dónde está cada objeto (x, y, ancho, alto).\n{\n' + '\n'.join(ron) + '\n}\n'


LAMINAS = {f.__name__: f for f in (cocina, rincon, suelo, tazas, bomba, papeles, pared, silla, mesa, mantel)}


def con_cuerpo(png):
    """La aguada deja ver lo de detrás: a los objetos se les da cuerpo, menos
    a los que son solo luz o vapor."""
    from PIL import Image
    i = Image.open(png).convert('RGBA'); a = i.getchannel('A')
    lleno = a.point(lambda v: 0 if v < 24 else min(255, round((v - 24) * 1.9)))
    x = y = alto = 0
    for n, (w, h, _) in OBJETOS.items():
        if x + w > HOJA:
            x, y, alto = 0, y + alto + 14, 0
        if n not in ('tarjeta', 'vapor', 'tachon', 'cerco', 'aro'):
            a.paste(lleno.crop((x, y, x + w, y + h)), (x, y))
        x, alto = x + w + 14, max(alto, h)
    i.putalpha(a); i.save(png)


def main():
    trabajo, salida, solo = sys.argv[1], sys.argv[2], sys.argv[3:]
    os.makedirs(trabajo, exist_ok=True); os.makedirs(salida, exist_ok=True)
    cola = []
    for n, f in LAMINAS.items():
        if solo and n not in solo:
            continue
        cuerpo_, defs = f()
        ruta = f'{trabajo}/{n}.svg'
        open(ruta, 'w').write(svg(W, H, cuerpo_, defs=defs))
        cola.append((ruta, f'{salida}/{n}.png', W, H))
    if not solo or 'objetos' in solo:
        s, alto, ron = hoja_de_objetos()
        ruta = f'{trabajo}/objetos.svg'
        open(ruta, 'w').write(svg(HOJA, alto, s, defs=CERA))
        open(f'{salida}/objetos.ron', 'w').write(ron)
        cola.append((ruta, f'{salida}/objetos.png', HOJA, alto))

    def pintar(c):
        subprocess.run(['node', f'{PORTADA}/render.js', *map(str, c)], check=True)
        if c[1].endswith('objetos.png'):
            con_cuerpo(c[1])
        if shutil.which('pngquant'):
            subprocess.run(['pngquant', '--force', '--skip-if-larger', '--quality', '80-99', '--speed', '1', '--output', c[1], c[1]])
        print(c[1], flush=True)
    with ThreadPoolExecutor(2) as ex:
        list(ex.map(pintar, cola))


if __name__ == '__main__':
    main()
