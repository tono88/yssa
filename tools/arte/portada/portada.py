"""Las láminas de la portada y de la llegada al Valle, en planos sueltos.

Uso: python3 portada.py <carpeta de trabajo> <carpeta de los png> [plano…]
Hacen falta node con playwright y Pillow; si está pngquant, los png pesan la
cuarta parte.

Cada plano es un SVG con capas de Inkscape (se retoca ahí) y sale como PNG con
transparencia. El motor los coloca a distintas honduras (`portada.rs`) y la
cámara entra entre ellos. Acuarela en mancha suelta, sin contornos.

Lo que se ve es lo que ve la gente del Valle: grandes árboles. Nada dice qué
son: ni caras, ni manos, ni el borde de nada.
"""
import math, os, random, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from estilo_svg import PALETA as P, capa, copa_hojas, curva, mancha, svg
import pintados

W, H = 1920, 1200
AQUI = os.path.dirname(os.path.abspath(__file__))


def m(d, col, op=1.0, extra=''):
    return f'<path d="{d}" fill="{col}" opacity="{op}" {extra}/>'


def trazo(d, col, w, op=.6):
    return f'<path d="{d}" fill="none" stroke="{col}" stroke-width="{w}" stroke-linecap="round" opacity="{op}"/>'


def g(filtro, dentro, mezcla=None, op=1.0):
    st = f'mix-blend-mode:{mezcla};' if mezcla else ''
    return f'<g filter="url(#{filtro})" style="{st}opacity:{op}">{dentro}</g>'


def grad(id_, paradas, vertical=True):
    x2, y2 = ('0', '1') if vertical else ('1', '0')
    s = ''.join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in paradas)
    return f'<linearGradient id="{id_}" x1="0" y1="0" x2="{x2}" y2="{y2}">{s}</linearGradient>'


def cielo():
    r = random.Random(4)
    defs = grad('gc', [(0, '#cdbfcb', 1), (.3, '#ead9c4', 1), (.6, '#fbecc6', 1), (1, '#f3dcae', 1)])
    defs += ('<radialGradient id="sol" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#fff9e2" stop-opacity="1"/>'
             '<stop offset=".45" stop-color="#ffefc0" stop-opacity=".7"/><stop offset="1" stop-color="#ffefc0" stop-opacity="0"/></radialGradient>')
    c = f'<rect width="{W}" height="{H}" fill="url(#gc)"/>'
    cols = ['#cdb6e6', '#f4b6b0', '#a9d8e8', '#f6e39a', '#d9a85b', '#b9e3c6', '#8c7fa8']
    ag = ''.join(m(mancha(r.uniform(-50, W + 50), r.uniform(-50, 620), r.uniform(180, 420), r.uniform(90, 230), .3, rnd=r),
                   r.choice(cols), r.uniform(.14, .32)) for _ in range(20))
    c = capa('Papel y luz', c, 'normal') + capa('Aguadas', g('aguada-xl', ag), 'multiply', .8)
    c += capa('Claro', f'<ellipse cx="960" cy="560" rx="900" ry="620" fill="url(#sol)"/>', 'normal')
    return c, defs


def arbol(r, x, ancho, pie, col, osc, bandas=(), copa=None, cae=0.0, arriba=-80):
    """Un gran árbol: tronco que se abre en dos apoyos y se pierde arriba."""
    a = ancho / 2
    al = pie - arriba
    def eje(t):  # t: 0 arriba, 1 abajo
        return x + cae * (1 - t) * al + math.sin(t * 5 + x) * ancho * .05
    izq, der = [], []
    for i in range(9):
        t = i / 8 * .72
        k = 1 + .10 * math.sin(i * 1.7 + x) + (.0 if t < .5 else (t - .5) * .5)
        izq.append((eje(t) - a * k, arriba + al * t)); der.append((eje(t) + a * k, arriba + al * t))
    yh = arriba + al * .80
    # Los dos apoyos, con un claro entre ellos.
    pies = [(x + a * 1.35, arriba + al * .88), (x + a * 1.45, pie), (x + a * .55, pie + ancho * .06), (x + a * .30, arriba + al * .90),
            (x, yh), (x - a * .34, arriba + al * .90), (x - a * .62, pie + ancho * .05), (x - a * 1.55, pie), (x - a * 1.35, arriba + al * .88)]
    d = curva(der + pies + izq[::-1], True)
    tronco = m(d, col)
    lado = [(eje(i / 8 * .72) + a * .25, arriba + al * i / 8 * .72) for i in range(9)]
    sombra = m(curva(lado + [(x + a * .5, yh), (x + a * .7, pie)] + pies[1::-1] + der[::-1], True), osc, .55)
    vet = ''
    for _ in range(int(9 + ancho / 14)):
        t0 = r.uniform(0, .6); t1 = min(.76, t0 + r.uniform(.08, .3)); o = r.uniform(-.85, .85) * a
        vet += trazo(curva([(eje(t0) + o, arriba + al * t0), (eje((t0 + t1) / 2) + o + r.uniform(-6, 6), arriba + al * (t0 + t1) / 2), (eje(t1) + o, arriba + al * t1)]),
                     osc, max(1.5, ancho * r.uniform(.008, .022)), r.uniform(.25, .5))
    b = ''
    for t, alto, c in bandas:
        y = arriba + al * t; e = eje(t); k = a * 1.13
        b += m(curva([(e - k, y), (e, y + ancho * .07), (e + k, y - 2), (e + k, y + alto), (e, y + alto + ancho * .08), (e - k, y + alto + 2)], True), c, .85)
    return tronco, sombra, vet, b


def copas(r, y, alto, cols, n, tam):
    s = ''
    for i in range(n):
        x = (i + r.uniform(.1, .9)) * W / n
        rr = r.uniform(.7, 1.25) * tam
        s += m(copa_hojas(x, y + r.uniform(-alto, alto), rr * 1.35, r.randint(8, 13), .13, r, ry=rr * .8), r.choice(cols), r.uniform(.5, .85))
    return s


def lejos():
    r = random.Random(11)
    T = S = V = ''
    for x, w, cae in [(90, 70, .01), (300, 92, -.01), (505, 62, .0), (690, 84, .02), (1180, 66, -.02), (1345, 90, .015), (1545, 74, 0), (1790, 96, -.01)]:
        t, s, v, _ = arbol(r, x, w, 770 + r.uniform(-14, 10), r.choice(['#bcaec0', '#c4b3b4', '#b6adc2']), '#948aa8', cae=cae)
        T += t; S += s; V += v
    c = capa('Copas lejanas', g('aguada-g', copas(r, 40, 70, ['#b9c3a8', '#c5c5b4', '#c7b8c9', '#cfc79f'], 13, 135)), 'normal', .8)
    c = capa('Troncos', g('aguada-s', T) + g('aguada-s', S, 'multiply') + g('pincel-seco', V, 'multiply', .7), 'normal', .8) + c
    # La bruma se come los pies.
    defs = grad('br', [(0, '#fbecc6', 0), (.75, '#fbecc6', .85), (1, '#fbecc6', 0)])
    return c + capa('Bruma', f'<rect y="470" width="{W}" height="420" fill="url(#br)"/>', 'normal'), defs


def medio():
    r = random.Random(23)
    T = S = V = B = ''
    for x, w, cae, bandas in [(215, 176, .012, [(.40, 34, '#c4623f'), (.47, 12, '#e9a94b')]),
                              (1490, 150, -.015, [(.36, 40, '#6f8aa6')]),
                              (1760, 210, .008, [(.52, 26, '#b9707c'), (.57, 44, '#7d9c8a')])]:
        t, s, v, b = arbol(r, x, w, 806, r.choice(['#a08474', '#98806f']), '#5f4a55', bandas, cae=cae)
        T += t; S += s; V += v; B += b
    hojas = copas(r, 6, 60, ['#93a276', '#a9a76f', '#8a9a80', '#b3a86a'], 11, 150)
    luz = copas(r, 70, 50, ['#e4d487', '#d7dca0'], 9, 60)
    c = capa('Troncos', g('pincel', T) + g('aguada-m', S, 'multiply') + g('pincel-seco', V, 'multiply'), 'normal')
    c += capa('Bandas de color', g('aguada-s', B), 'multiply', .9)
    c += capa('Copas', g('pastel-suelto-g', hojas), 'normal', .94) + capa('Hojas con luz', g('aguada-m', luz), 'normal', .55)
    defs = grad('br2', [(0, '#fbecc6', 0), (.8, '#f8e6bd', .6), (1, '#f8e6bd', 0)])
    return c + capa('Bruma', f'<rect y="600" width="{W}" height="230" fill="url(#br2)"/>', 'normal'), defs


CASAS = []


def casas(r):
    if CASAS:
        return CASAS
    techos = ['#b5513c', '#c4704a', '#5d7fae', '#7f8150', '#a8464a', '#c88f55', '#6d6f9a']
    intentos = 0
    while len(CASAS) < 44 and intentos < 9000:
        intentos += 1
        y = 800 + 250 * r.random() ** 1.25
        f = (y - 730) / 200  # más cerca, más grande
        cx = 960 + r.gauss(0, 380)
        w = (40 + 34 * r.random()) * (.55 + f * .75)
        if not 250 < cx < 1670 or any(abs(cx - a[0]) < (w + a[2]) * .56 and abs(y - a[1]) < max(w, a[2]) * 1.15 for a in CASAS):
            continue
        # El camino queda libre.
        if abs(cx - camino(y)) < w * .62 + 8 + f * 12:
            continue
        CASAS.append((cx, y, w, r.choice(techos), r.random()))
    CASAS.sort(key=lambda c: c[1])
    return CASAS


def camino(y):
    t = (y - 780) / 420
    return 985 + math.sin(t * 4.2) * 130 * (.35 + t) - 150 * t * t


def ventanas(c):
    x, y, w, _, k = c
    al = w * .52
    n = 2 if w < 62 else 3
    hueco = w * .15
    for i in range(n):
        yield x - w * .36 + (w * .72 - hueco) * i / (n - 1), y - al * .72, hueco, hueco * 1.15


def casa(r, c):
    x, y, w, techo, k = c
    al = w * .52; tej = w * .42; v = w * .10
    pared = r.choice(['#efdfbf', '#ead2ac', '#e6d6c4', '#f1e3c9'])
    j = lambda s=1.5: r.uniform(-s, s)
    cuerpo = m(f'M{x-w/2+j()},{y} L{x-w/2+j()},{y-al} L{x+w/2+j()},{y-al+j()} L{x+w/2+j()},{y+j()} Z', pared)
    cuerpo += m(f'M{x-w/2-v},{y-al+2} L{x-w*.36+j()},{y-al-tej} L{x+w*.38+j()},{y-al-tej+j()} L{x+w/2+v},{y-al+3} Z', techo)
    if k > .55:
        cuerpo += m(f'M{x+w*.18},{y-al-tej*.7} l0,{-tej*.75} l{w*.1},0 l0,{tej*.8} Z', '#a9745a')
    som = m(f'M{x+w*.12},{y} L{x+w*.16},{y-al} L{x+w/2},{y-al} L{x+w/2},{y} Z', '#7f6a92', .35)
    som += m(f'M{x-w/2-v},{y-al+2} L{x+w/2+v},{y-al+3} L{x+w/2},{y-al+al*.16} L{x-w/2},{y-al+al*.16} Z', '#6b5a76', .4)
    som += m(f'M{x+w*.05},{y-al-tej*.1} L{x+w*.12},{y-al-tej} L{x+w*.38},{y-al-tej} L{x+w/2+v},{y-al+3} Z', '#5a3a4a', .28)
    som += m(f'M{x-w/2},{y-2} L{x+w/2},{y-2} L{x+w*1.05},{y+w*.16} L{x-w*.1},{y+w*.13} Z', '#6b5a86', .42)
    det = ''.join(m(f'M{a},{b} h{c_} v{d} h{-c_} Z', '#7a5a48', .85) for a, b, c_, d in ventanas(c))
    det += m(f'M{x-w*.07},{y} v{-al*.5} h{w*.14} v{al*.5} Z', '#6e4a35', .9) if w < 62 else ''
    for i in range(3):
        yy = y - al - tej * (.25 + .25 * i); e = w * (.5 - .045 * i)
        det += trazo(f'M{x-e},{yy} L{x+e},{yy+j()}', '#5a2f2a', max(.8, w * .012), .28)
    return cuerpo, som, det


def valle():
    r = random.Random(7)
    def suelo(y, amp, col, op, fase):
        pts = [(i * W / 12, y + math.sin(i * .9 + fase) * amp + r.uniform(-6, 6)) for i in range(-1, 14)]
        return m(curva(pts)[0:] + f' L{W+200},{H+80} L-200,{H+80} Z', col, op)
    base = suelo(786, 12, '#e9cf9c', 1, 0)
    ag = suelo(842, 16, '#dcb87c', .5, 2) + suelo(935, 20, '#cfae78', .45, 4) + suelo(1050, 26, '#b99a68', .5, 1)
    for _ in range(26):
        y = 820 + 330 * r.random(); f = (y - 740) / 260
        ag += m(mancha(r.uniform(0, W), y, 170 * f + 60, 26 * f + 12, .25, rnd=r), r.choice(['#9bb07a', '#8c7fa8', '#d9a85b', '#c07a4a', '#b9c78a', '#cdb6e6']), r.uniform(.16, .34))
    # Los sembrados, en franjas: se siembra donde está la luz.
    sem = ''
    for cx, cy, w, h, col in [(520, 858, 210, 26, '#8fa35c'), (1395, 866, 230, 28, '#9aa95a'), (1290, 1010, 280, 48, '#7f9a55'), (560, 1022, 300, 50, '#a3a656'), (1540, 960, 190, 34, '#b7a75a'), (330, 940, 170, 32, '#7f9a5e')]:
        sem += m(f'M{cx-w*.42},{cy-h} L{cx+w*.42},{cy-h*.9} L{cx+w*.5},{cy+h} L{cx-w*.52},{cy+h*.9} Z', col, .55)
        for i in range(7):
            t = i / 6; sem += trazo(f'M{cx-w*.42+w*.84*t},{cy-h} L{cx-w*.52+w*1.02*t},{cy+h*.92}', '#55713a', 1.4 + h * .05, .5)
    ys = [784 + i * 34 for i in range(14)]
    izq = [(camino(y) - (3 + (y - 780) * .085), y) for y in ys]; der = [(camino(y) + (3 + (y - 780) * .085), y) for y in ys]
    cam = m(curva(izq + der[::-1], True), '#f6e6c2', .95)
    ramal = trazo(curva([(camino(900), 900), (760, 912), (600, 905), (420, 925), (180, 915), (-40, 935)]), '#f4e2ba', 11, .8)
    ramal += trazo(curva([(camino(948), 948), (1190, 940), (1370, 925), (1560, 935), (1780, 915), (1960, 922)]), '#f4e2ba', 13, .8)
    ace = trazo(curva([(-40, 868), (260, 880), (520, 893), (760, 872), (1000, 884), (1260, 893), (1540, 880), (1980, 900)]), '#8fb6c6', 6, .75)
    grieta = m(curva([(1430, 806), (1530, 800), (1640, 812), (1800, 806), (1960, 818), (1960, 832), (1800, 820), (1640, 826), (1520, 812)], True), '#6a5150', .65)
    C = S = D = ''
    arbolitos = ''
    for c in casas(r):
        a, b, d = casa(r, c); C += a; S += b; D += d
    tr = som = ''
    for _ in range(74):
        y = 806 + 300 * r.random(); f = (y - 730) / 200; x = r.uniform(40, W - 40)
        if any(abs(x - q[0]) < q[2] * .8 and -q[2] * .3 < y - q[1] < q[2] * 1.1 for q in CASAS) or abs(x - camino(y)) < 14 + 14 * f:
            continue
        s = r.uniform(9, 19) * (.45 + f * .8)
        tr += trazo(f'M{x},{y} L{x+s*.05},{y-s*1.3}', '#7a5a42', max(1.2, s * .16), .9)
        for dx, dy, k in [(0, -2.1, 1), (-.55, -1.6, .72), (.6, -1.65, .7)]:
            tr += m(mancha(x + dx * s, y + dy * s, s * k, s * k * .85, .16, 10, rnd=r), r.choice(['#7f9a55', '#93a95f', '#6f8a4e', '#b3a653', '#c98f56']), .92)
        som += m(mancha(x + s * .9, y + 1, s * 1.3, s * .22, .15, 9, rnd=r), '#6b5a86', .35)
    tapa = f'<g filter="url(#asienta)">{suelo(800, 12, "#ecd6a8", 1, 0)}</g>'  # nada se ve a través
    c = capa('Suelo', tapa + g('aguada-g', base) + g('aguada-g', base), 'normal') + capa('Aguadas', g('aguada-g', ag), 'multiply', .9)
    c += capa('Grieta y acequia', g('aguada-s', grieta) + g('pincel', ace), 'multiply') + capa('Sembrados', g('aguada-s', sem), 'multiply')
    c += capa('Caminos', g('pincel', cam + ramal), 'normal') + capa('Sombras', g('aguada-s', som), 'multiply')
    c += capa('Casas', g('aguada-xs', C) + g('aguada-xs', C) + g('aguada-xs', S, 'multiply') + g('pincel-seco', D, 'multiply'), 'normal')
    c += capa('Arbolitos', g('pincel', tr), 'normal')
    return c, '<filter id="asienta"><feGaussianBlur stdDeviation="4"/></filter>'


def ventanas_encendidas():
    r = random.Random(7)
    s = ''
    for c in casas(random.Random(7)) if not CASAS else CASAS:
        for a, b, w, h in ventanas(c):
            if r.random() < .8:
                s += m(f'M{a},{b} h{w} v{h} h{-w} Z', r.choice(['#ffd777', '#ffe6a0', '#ffc75e']))
    return capa('Ventanas', g('brillo', s), 'normal'), ''


def loma():
    """De donde se mira: el narrador y Ari, de espaldas, con el arbolito."""
    r = random.Random(31)
    pts = [(-120, 1010), (120, 985), (330, 960), (520, 968), (720, 1010), (930, 1070), (1150, 1110), (1400, 1105), (1650, 1070), (1860, 1035), (2060, 1020)]
    d = curva(pts) + f' L2060,{H+160} L-120,{H+160} Z'
    ag = ''.join(m(mancha(r.uniform(-50, W), r.uniform(1080, 1230), r.uniform(120, 300), r.uniform(30, 70), .25, rnd=r), r.choice(['#4f6b44', '#8c7fa8', '#c07a4a', '#8b8a4a', '#6f8a4e']), r.uniform(.25, .5)) for _ in range(18))
    def suelo_en(x):
        for (a, b), (c, e) in zip(pts, pts[1:]):
            if a <= x <= c:
                return b + (e - b) * (x - a) / (c - a)
        return 1100
    hierba = flores = ''
    for _ in range(520):
        x = r.uniform(-60, W + 60); y = suelo_en(x) + r.random() ** 1.6 * 170 + 4
        h = r.uniform(16, 44) * (.7 + (y - 960) / 260); dx = r.uniform(-.35, .5) * h
        hierba += trazo(f'M{x:.0f},{y:.0f} Q{x+dx*.2:.0f},{y-h*.6:.0f} {x+dx:.0f},{y-h:.0f}', r.choice(['#5f7a42', '#7f9a55', '#93a14e', '#4f6b44', '#a89a4c']), r.uniform(2, 4.6), r.uniform(.6, .95))
        if r.random() < .10 and not 330 < x < 620:
            flores += m(mancha(x + dx, y - h, 6, 5.5, .25, 8, rnd=r), r.choice(['#d8603f', '#f2c46a', '#cdb6e6', '#f4b6b0', '#fff4dc']), .95)
    # El arbolito de Ari.
    ax, ay = 598, 985
    br = trazo(f'M{ax},{ay} Q{ax-4},{ay-60} {ax+3},{ay-122}', '#7a5a42', 5, .95)
    for t, l, s in [(.42, 34, 1), (.55, 32, -1), (.7, 30, 1), (.82, 24, -1), (1, 16, 1)]:
        y0 = ay - 122 * t; br += trazo(f'M{ax},{y0:.0f} q{s*l*.5},{-l*.25} {s*l},{-l*.7}', '#7a5a42', 2.6, .95)
        for k in (.55, 1):
            br += m(mancha(ax + s * l * k, y0 - l * .7 * k, 10, 6.5, .2, 8, rot=-.6 * s, rnd=r), r.choice(['#7f9a55', '#9bb55f', '#b9c25e']), .95)
    gente = pintados.narrador(455, 992, .62) + pintados.ari(522, 994, .62)
    c = capa('Loma', g('aguada-g', m(d, '#a99a5c')) + g('aguada-g', m(d, '#9b9256')), 'normal') + capa('Aguadas', g('aguada-g', ag), 'multiply', .85)
    c += capa('Familia', gente, 'normal') + capa('Arbolito', g('pincel-seco', br), 'normal')
    c += capa('Hierba', g('pincel-seco', hierba), 'normal') + capa('Flores', g('aguada-xs', flores), 'normal')
    return c, ''


def cerca():
    """Dos grandes árboles entre los que se pasa. El centro queda libre."""
    r = random.Random(43)
    T = S = V = ''
    for x, w, cae in [(-20, 330, .02), (1950, 360, -.03)]:
        t, s, v, _ = arbol(r, x, w, 1420, '#6b5043', '#33231f', cae=cae, arriba=-120)
        T += t; S += s; V += v
        for _ in range(26):
            o = r.uniform(-.8, .8) * w / 2; y = r.uniform(-60, 1000)
            V += m(mancha(x + o, y, r.uniform(8, 20), r.uniform(30, 90), .25, rnd=r), '#2f2020', r.uniform(.12, .3))
    return capa('Troncos', g('pincel', T) + g('aguada-m', S, 'multiply') + g('pincel', V, 'multiply'), 'normal'), ''


def hojas():
    """Ramas del primer plano, desenfocadas, en las esquinas de arriba."""
    r = random.Random(57)
    s = ''
    for x0, y0, dx, n in [(-60, 60, 1, 11), (-40, -40, 1, 13), (260, -60, 1, 8), (1980, 40, -1, 12), (1960, -50, -1, 13), (1620, -70, -1, 8)]:
        l = 0; x, y = x0, y0; ang = r.uniform(.25, .75)
        for i in range(n):
            x += dx * 46 * math.cos(ang); y += 46 * math.sin(ang); ang += r.uniform(-.14, .12)
            for lado in (-1, 1):
                a = ang + lado * r.uniform(.5, 1.0); L = r.uniform(74, 120) * (1 - i / n * .45)
                ex, ey = x + dx * L * math.cos(a), y + L * math.sin(a)
                nx, ny = -(ey - y) * .26, (ex - x) * .26
                mx, my = (x + ex) / 2, (y + ey) / 2
                s += m(f'M{x:.0f},{y:.0f} Q{mx+nx:.0f},{my+ny:.0f} {ex:.0f},{ey:.0f} Q{mx-nx:.0f},{my-ny:.0f} {x:.0f},{y:.0f} Z', r.choice(['#4f6b44', '#5f7a42', '#3f5640', '#7f8a45', '#6f6a3a']), r.uniform(.8, 1))
    return capa('Hojas', f'<g filter="url(#suave)">{g("pincel", s)}</g>', 'normal'), '<filter id="suave"><feGaussianBlur stdDeviation="5"/></filter>'


def rayos():
    defs = grad('ra', [(0, '#fff3c4', .85), (.6, '#ffedb4', .35), (1, '#ffedb4', 0)]) + '<filter id="muy" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="26"/></filter>'
    s = ''
    for x, a, b, op in [(180, 90, 210, .75), (470, 50, 120, .5), (820, 130, 300, .9), (1230, 60, 150, .6), (1500, 100, 230, .7)]:
        s += f'<path d="M{x},-60 L{x+a},-60 L{x+a+b*.7-420},1120 L{x-b-420},1120 Z" fill="url(#ra)" opacity="{op}"/>'
    return capa('Luz', f'<g filter="url(#muy)">{s}</g>', 'normal'), defs


def bruma():
    """Vapor de la condensación: cubre la vista y da paso al mapa."""
    r = random.Random(71)
    s = ''.join(m(mancha(r.uniform(150, W - 150), 600 + r.gauss(0, 130), r.uniform(180, 420), r.uniform(70, 170), .3, rnd=r), r.choice(['#fffaf0', '#fbf1de', '#f3ebee', '#fdf6e6']), r.uniform(.3, .6)) for _ in range(34))
    return capa('Vapor', f'<g filter="url(#difuso)">{s}</g>' + g('aguada-xl', s, op=.35), 'normal'), ''


def brotes():
    """Tres arbolitos para la dedicatoria."""
    r = random.Random(12)
    s = suelo = ''
    for x, alto in [(600, 322), (960, 350), (1310, 312)]:
        y = 900
        s += trazo(f'M{x},{y} Q{x-10},{y-alto*.5:.0f} {x+8},{y-alto}', '#7a5a42', 10, .95)
        ramas = 6
        for i in range(ramas):
            t = .38 + .60 * i / (ramas - 1); lado = -1 if i % 2 else 1; l = alto * (.42 - .25 * (t - .38))
            y0 = y - alto * t
            s += trazo(f'M{x},{y0:.0f} q{lado*l*.5:.0f},{-l*.18:.0f} {lado*l:.0f},{-l*.62:.0f}', '#7a5a42', 5, .95)
            for k in (.45, .75, 1.04):
                s += m(mancha(x + lado * l * k, y0 - l * .62 * k ** 1.3 - 8, 26, 16, .2, 9, rot=-.6 * lado, rnd=r), r.choice(['#7f9a55', '#9bb55f', '#b9c25e', '#6f8a4e']), .95)
        s += m(mancha(x + 8, y - alto - 16, 15, 25, .15, 9, rnd=r), '#a9c065', .95)
        suelo += m(mancha(x + 40, y + 6, 130, 13, .2, 10, rnd=r), '#6b5a86', .35)
    suelo += m(mancha(960, 912, 560, 26, .2, 16, rnd=r), '#d9b87e', .6)
    return capa('Suelo', g('aguada-m', suelo), 'multiply') + capa('Brotes', g('pincel-seco', s), 'normal'), ''


# nombre: (función, ancho del png). Lo que la cámara ve de cerca va más grande.
PLANOS = {
    'cielo': (cielo, 1280), 'lejos': (lejos, 1600), 'medio': (medio, 1920), 'valle': (valle, 2880), 'ventanas': (ventanas_encendidas, 1536),
    'loma': (loma, 1920), 'cerca': (cerca, 1600), 'hojas': (hojas, 1280), 'rayos': (rayos, 640), 'bruma': (bruma, 960), 'brotes': (brotes, 1200),
}


def sueltos(salida):
    """Lo pequeño: la mota de luz, las dos poses del ave y los dos logotipos."""
    from PIL import Image, ImageChops, ImageDraw, ImageFilter
    mota = Image.new('L', (64, 64))
    ImageDraw.Draw(mota).ellipse((22, 22, 42, 42), fill=255)
    mota = mota.filter(ImageFilter.GaussianBlur(7))
    o = Image.new('RGBA', mota.size, (255, 240, 190, 0)); o.putalpha(mota.point(lambda v: min(255, v * 2))); o.save(f'{salida}/mota.png')
    for n, alza in (('ave_1', -1), ('ave_2', .55)):
        i = Image.new('RGBA', (256, 160), (92, 74, 92, 0)); d = ImageDraw.Draw(i)
        for lado in (-1, 1):
            p = [(128, 84), (128 + lado * 50, 80 + alza * 38), (128 + lado * 112, 86 + alza * 20), (128 + lado * 54, 96 + alza * 24), (128, 100)]
            d.polygon(p, fill=(92, 74, 92, 215))
        d.ellipse((116, 78, 140, 108), fill=(92, 74, 92, 215))
        i.filter(ImageFilter.GaussianBlur(1.6)).resize((64, 40), Image.LANCZOS).save(f'{salida}/{n}.png')


def sobre_papel(png):
    """La aguada deja ver lo de detrás. La loma lleva papel debajo: si no, las
    casas se ven a través de la gente."""
    from PIL import Image
    i = Image.open(png).convert('RGBA')
    tapa = i.getchannel('A').point(lambda v: max(0, min(255, round((v - 45) * 255 / 60))))
    papel = Image.new('RGBA', i.size, (238, 222, 176, 0)); papel.putalpha(tapa)
    papel.alpha_composite(i); papel.save(png)


def sin_bordes(png):
    """La bruma se apaga hacia los lados: así no se ve dónde acaba la lámina."""
    from PIL import Image, ImageChops, ImageDraw, ImageFilter
    i = Image.open(png).convert('RGBA'); w, h = i.size; m = h // 5
    v = Image.new('L', i.size); ImageDraw.Draw(v).rounded_rectangle((m, m, w - m, h - m), m, fill=255)
    i.putalpha(ImageChops.multiply(i.getchannel('A'), v.filter(ImageFilter.GaussianBlur(m * .42)))); i.save(png)


def logo_sin_papel(entrada, salida):
    """El logotipo de Tecnodyne viene sobre blanco: el blanco pasa a transparente."""
    from PIL import Image, ImageChops
    i = Image.open(entrada).convert('RGB'); i = i.resize((i.width * 2, i.height * 2), Image.LANCZOS)
    r, g_, b = i.split(); mn = ImageChops.darker(ImageChops.darker(r, g_), b)
    a = mn.point(lambda v: 0 if v >= 238 else min(255, round((255 - v) * 255 / 250)))
    o = Image.new('RGBA', i.size); px, al, q = i.load(), a.load(), o.load()
    for y in range(i.height):
        for x in range(i.width):
            A = al[x, y]
            if A:
                q[x, y] = tuple(max(0, min(255, round((c - 255 + A) * 255 / A))) for c in px[x, y]) + (A,)
    # Sin el lema de debajo (Ana, 2026-12-25): hasta la primera franja vacía.
    c = a.point(lambda v: 255 if v > 40 else 0).getbbox()
    abajo = next(y for y in range(c[1], c[3]) if a.crop((0, y, i.width, y + 1)).getextrema()[1] <= 40)
    c = (c[0], c[1], c[2], abajo)
    o.crop((c[0] - 6, c[1] - 6, c[2] + 6, c[3] + 6)).save(salida)


def main():
    trabajo, salida, solo = sys.argv[1], sys.argv[2], sys.argv[3:]
    os.makedirs(trabajo, exist_ok=True); os.makedirs(salida, exist_ok=True)
    casas(random.Random(7))
    cola = []
    for n, (f, ancho) in PLANOS.items():
        if solo and n not in solo:
            continue
        cuerpo, defs = f()
        ruta = f'{trabajo}/{n}.svg'
        open(ruta, 'w').write(svg(W, H, cuerpo, defs=defs))
        cola.append((ruta, f'{salida}/{n}.png', ancho, ancho * H // W))
    def pintar(c):
        subprocess.run(['node', f'{AQUI}/render.js', *map(str, c)], check=True)
        print(c[1], flush=True)
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(pintar, cola))
    if not solo or 'loma' in solo:
        sobre_papel(f'{salida}/loma.png')
    if not solo or 'bruma' in solo:
        sin_bordes(f'{salida}/bruma.png')
    sueltos(salida)
    if shutil.which('pngquant'):
        for _, png, _, _ in cola:
            subprocess.run(['pngquant', '--force', '--skip-if-larger', '--quality', '70-98', '--speed', '1', '--output', png, png])


if __name__ == '__main__':
    main()
