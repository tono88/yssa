"""Las láminas de las cinemáticas de paso de círculo y de los logros.

Uso: python3 cinematicas.py <carpeta de trabajo> <carpeta de los png> [lámina…]
Hace falta lo mismo que para `../portada/portada.py`, de donde salen los
troncos, las copas, las casas y la manera de pintar.

Cada lámina es un SVG con capas de Inkscape y sale como PNG. Las coloca y las
mueve `cinematicas.rs`. Acuarela en mancha suelta, sin contornos.

Hasta el círculo 2 se ve lo que ve la gente del Valle: grandes árboles. Lo que
son se empieza a ver en el círculo 3, en pastel. El narrador es siempre el
mismo.
"""
import math, os, random, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
PORTADA = os.path.join(AQUI, '..', 'portada')
sys.path.insert(0, PORTADA)
from estilo_svg import capa, curva, mancha, svg  # noqa: E402
import pintados  # noqa: E402
import portada as po  # noqa: E402
from portada import H, W, arbol, casa, copas, g, grad, m, trazo, ventanas  # noqa: E402

PIEL = pintados.PIEL


def rect(col, op=1.0, y=0, h=H):
    return f'<rect x="-40" y="{y}" width="{W + 80}" height="{h}" fill="{col}" opacity="{op}"/>'


def aguadas(r, cols, n, y0, y1, op=(.14, .32), rx=(180, 420), ry=(80, 220)):
    s = ''.join(m(mancha(r.uniform(-50, W + 50), r.uniform(y0, y1), r.uniform(*rx), r.uniform(*ry), .3, rnd=r), r.choice(cols), r.uniform(*op)) for _ in range(n))
    return capa('Aguadas', g('aguada-xl', s), 'multiply', .85)


def resplandor(id_, col, paradas=((0, 1), (.4, .55), (1, 0))):
    return f'<radialGradient id="{id_}">' + ''.join(f'<stop offset="{o}" stop-color="{col}" stop-opacity="{a}"/>' for o, a in paradas) + '</radialGradient>'


# --- gente, siempre de espaldas ------------------------------------------------

def figura(x, y, s, ropa, ropa_o, bajo, bajo_o, pelo, pelo_o, largo=False, brazos='abajo', falda=False, piel=PIEL, bufanda=None, sombra=True):
    """Una persona de espaldas con las medidas del narrador (400 px a escala 1)."""
    p, t = pintados._m, pintados._pin
    som = p('M-46,-8 C-10,-14 30,-14 48,-6 C110,18 190,44 236,62 C200,70 150,66 96,52 C40,38 -20,20 -46,-8 Z', '#6b5a86', .6) if sombra else ''
    base = ''
    if falda:
        base += p('M-36,-196 C-50,-140 -60,-90 -62,-62 C-30,-50 34,-50 62,-64 C58,-100 48,-146 36,-196 Z', bajo)
        base += p('M-26,-66 L-24,-12 L-8,-12 L-6,-62 Z M8,-62 L10,-12 L26,-12 L28,-66 Z', piel)
    else:
        base += p('M-40,-190 C-42,-130 -41,-70 -39,-14 L-15,-12 C-13,-70 -8,-122 -2,-152 C4,-122 9,-70 13,-16 L37,-18 C40,-74 42,-130 40,-190 Z', bajo)
    base += p('M-10,-336 C-36,-334 -55,-322 -59,-298 C-63,-260 -61,-220 -57,-180 C-30,-172 30,-172 55,-182 C59,-222 61,-262 57,-298 C53,-322 34,-334 12,-336 Z', ropa)
    izq = {'abajo': ('M-52,-314 C-64,-290 -72,-250 -78,-214 C-80,-202 -84,-190 -86,-182 L-72,-176 C-68,-190 -64,-206 -60,-224 C-55,-256 -48,-286 -44,-302 Z', 'M-88,-184 C-92,-172 -86,-164 -78,-166 C-72,-168 -72,-176 -74,-182 Z'),
           'arriba': ('M-40,-324 C-66,-330 -84,-352 -96,-388 L-80,-394 C-70,-366 -54,-346 -28,-340 Z', 'M-100,-386 C-108,-400 -104,-414 -94,-416 C-84,-416 -78,-404 -80,-392 Z')}
    der = {'abajo': ('M52,-314 C64,-290 72,-250 78,-214 C80,-202 84,-190 86,-182 L72,-176 C68,-190 64,-206 60,-224 C55,-256 48,-286 44,-302 Z', 'M88,-184 C92,-172 86,-164 78,-166 C72,-168 72,-176 74,-182 Z'),
           'arriba': ('M40,-324 C66,-330 84,-352 96,-388 L80,-394 C70,-366 54,-346 28,-340 Z', 'M100,-386 C108,-400 104,-414 94,-416 C84,-416 78,-404 80,-392 Z')}
    bi, bd = brazos if isinstance(brazos, tuple) else (brazos, brazos)
    for d, mano in (izq[bi], der[bd]):
        base += p(d, ropa) + p(mano, piel)
    base += p('M-7,-348 L9,-348 L10,-330 L-8,-330 Z', piel)
    if largo:
        base += p('M-25,-368 C-27,-392 -11,-403 4,-403 C23,-403 31,-390 29,-368 C32,-340 34,-306 26,-280 C10,-272 -12,-272 -24,-282 C-31,-310 -28,-342 -25,-368 Z', pelo)
    else:
        base += p('M-23,-368 C-25,-390 -11,-401 4,-401 C21,-401 29,-389 27,-368 C26,-354 18,-344 4,-343 C-10,-344 -22,-354 -23,-368 Z', pelo)
        base += p('M-24,-364 C-28,-366 -29,-356 -25,-352 Z M28,-364 C32,-366 33,-356 29,-352 Z', piel)
    base += p('M-40,-16 C-46,-10 -44,-2 -30,-1 C-18,0 -12,-6 -14,-14 Z M14,-18 C10,-10 14,-2 28,-2 C42,-2 44,-10 38,-18 Z', bajo_o)
    if bufanda:
        base += p('M-24,-346 C-10,-338 14,-338 28,-346 C32,-334 28,-326 22,-324 C6,-318 -10,-318 -22,-326 C-28,-332 -28,-340 -24,-346 Z', bufanda)
        base += p('M8,-326 C16,-300 18,-262 12,-226 L32,-228 C36,-264 32,-302 24,-328 Z', bufanda)
    osc = p('M16,-334 C38,-328 52,-318 56,-298 C60,-260 59,-222 55,-184 C42,-180 32,-178 22,-178 C30,-220 32,-272 16,-334 Z', ropa_o, .5)
    osc += p('M8,-400 C22,-398 29,-386 27,-368 C26,-354 18,-344 8,-343 C16,-358 18,-382 8,-400 Z', pelo_o, .55)
    if not falda:
        osc += p('M-2,-152 C4,-122 9,-70 13,-16 L24,-16 C22,-70 18,-124 10,-164 Z M28,-188 C34,-130 36,-74 34,-18 L37,-18 C40,-74 42,-130 40,-190 Z', bajo_o, .6)
    pin = t('M0,-326 C0,-280 2,-230 0,-184', ropa_o, 3, .35) + t('M-44,-250 C-34,-236 -24,-228 -10,-224', ropa_o, 3, .3)
    luz = t('M-50,-300 C-44,-312 -30,-322 -14,-326', '#fff6df', 5, .6)
    return pintados._grupo(x, y, s, som, base, osc, pin, luz)


def sentado(x, y, s, ropa, ropa_o, pantalon, pelo, pelo_o, largo=False):
    """Sentado en el suelo, de espaldas; `y` es el suelo."""
    p, t = pintados._m, pintados._pin
    som = p('M-70,-6 C-20,-16 50,-14 76,-6 C140,12 200,30 236,44 C190,54 120,46 70,34 C10,24 -50,12 -70,-6 Z', '#6b5a86', .6)
    base = p('M-56,-3 C-70,-6 -80,-18 -76,-30 C-60,-46 -40,-52 0,-52 C40,-52 62,-46 78,-30 C82,-18 72,-6 58,-2 C30,4 -30,4 -56,-3 Z', pantalon)
    base += p('M-10,-210 C-36,-208 -55,-196 -59,-172 C-63,-134 -62,-84 -56,-34 C-30,-24 30,-24 55,-36 C61,-86 62,-136 57,-172 C53,-196 34,-208 12,-210 Z', ropa)
    base += p('M-52,-190 C-70,-160 -80,-120 -78,-84 C-70,-66 -56,-54 -40,-46 L-34,-60 C-50,-74 -58,-92 -58,-110 C-54,-140 -46,-162 -42,-178 Z M52,-190 C70,-160 80,-120 78,-84 C70,-66 56,-54 40,-46 L34,-60 C50,-74 58,-92 58,-110 C54,-140 46,-162 42,-178 Z', ropa)
    base += p('M-7,-222 L9,-222 L10,-204 L-8,-204 Z', PIEL)
    if largo:
        base += p('M-25,-242 C-27,-266 -11,-277 4,-277 C23,-277 31,-264 29,-242 C32,-214 34,-180 26,-154 C10,-146 -12,-146 -24,-156 C-31,-184 -28,-216 -25,-242 Z', pelo)
    else:
        base += p('M-23,-242 C-25,-264 -11,-275 4,-275 C21,-275 29,-263 27,-242 C26,-228 18,-218 4,-217 C-10,-218 -22,-228 -23,-242 Z', pelo) + p('M-24,-238 C-28,-240 -29,-230 -25,-226 Z M28,-238 C32,-240 33,-230 29,-226 Z', PIEL)
    osc = p('M16,-208 C38,-202 52,-192 56,-172 C60,-134 60,-80 55,-36 C42,-30 32,-28 22,-28 C30,-80 32,-146 16,-208 Z', ropa_o, .5) + p('M8,-274 C22,-272 29,-260 27,-242 C26,-228 18,-218 8,-217 C16,-232 18,-256 8,-274 Z', pelo_o, .55)
    pin = t('M0,-200 C0,-150 2,-90 0,-36', ropa_o, 3, .4)
    luz = t('M-50,-174 C-44,-186 -30,-196 -14,-200', '#fff6df', 5, .7)
    return pintados._grupo(x, y, s, som, base, osc, pin, luz)


NARRADOR = dict(ropa='#b48238', ropa_o='#6e4a1f', bajo='#5f7fa8', bajo_o='#3a2a22', pelo='#4a2f1d', pelo_o='#24150c')
ARI = dict(ropa='#8db7da', ropa_o='#4f7ba6', bajo='#cdb894', bajo_o='#5a3a28', pelo='#6d4529', pelo_o='#3e2716')
CLARA = dict(ropa='#d0705a', ropa_o='#86382e', bajo='#7a5470', bajo_o='#4a2c3c', pelo='#5e3a26', pelo_o='#2f1c12', largo=True, falda=True)


# --- piezas sueltas del paisaje ------------------------------------------------

def suelo(r, y, cols, base, n=18):
    pts = [(i * W / 10, y + r.uniform(-12, 12)) for i in range(-1, 12)]
    d = curva(pts) + f' L{W + 260},{H + 120} L-260,{H + 120} Z'
    ag = ''.join(m(mancha(r.uniform(-50, W), r.uniform(y + 30, H), r.uniform(120, 320), r.uniform(20, 60), .25, rnd=r), r.choice(cols), r.uniform(.22, .45)) for _ in range(n))
    return capa('Suelo', g('aguada-g', m(d, base)) * 2, 'normal') + capa('Suelo, aguadas', g('aguada-g', ag), 'multiply', .85)


def hierba(r, y, h, n=420, alto=(14, 40), hueco=None, cols=('#5f7a42', '#7f9a55', '#93a14e', '#4f6b44', '#a89a4c')):
    s = ''
    for _ in range(n):
        x = r.uniform(-60, W + 60); yy = y + r.random() ** 1.5 * h
        if hueco and hueco[0] < x < hueco[1]:
            continue
        a = r.uniform(*alto) * (.7 + (yy - y) / max(h, 1) * .8); dx = r.uniform(-.35, .5) * a
        s += trazo(f'M{x:.0f},{yy:.0f} Q{x + dx * .2:.0f},{yy - a * .6:.0f} {x + dx:.0f},{yy - a:.0f}', r.choice(cols), r.uniform(2, 4.4), r.uniform(.55, .9))
    return capa('Hierba', g('pincel-seco', s), 'normal')


def bosque(r, sitios, cols, osc, pie, **k):
    T = S = V = ''
    for x, w, cae in sitios:
        t, s, v, _ = arbol(r, x, w, pie + r.uniform(-8, 8), r.choice(cols), osc, cae=cae, **k)
        T += t; S += s; V += v
    return capa('Troncos', g('pincel', T) * 2 + g('aguada-m', S, 'multiply') + g('pincel-seco', V, 'multiply'), 'normal')


# --- 1. Ari escucha (círculo 0) -------------------------------------------------

def escucha():
    r = random.Random(101)
    t, s, v, _ = arbol(r, 1330, 760, 1000, '#96765f', '#4f3a3f', cae=-.02, arriba=-160)
    vet = v
    for _ in range(60):
        x = 1330 + r.uniform(-.85, .85) * 380; y = r.uniform(-100, 860)
        vet += m(mancha(x, y, r.uniform(8, 26), r.uniform(40, 130), .25, rnd=r), '#3f2a2c', r.uniform(.08, .22))
    c = capa('El grande', g('pincel', t) * 2 + g('aguada-m', s, 'multiply') + g('pincel-seco', vet, 'multiply'), 'normal')
    c += suelo(r, 960, ['#4f6b44', '#8c7fa8', '#c07a4a', '#8b8a4a'], '#a99a5c')
    som = m(mancha(1420, 1010, 620, 46, .15, rnd=r), '#5a4a72', .5)
    c += capa('Sombra del grande', g('aguada-m', som), 'multiply')
    gente = figura(880, 1052, .86, **NARRADOR, brazos=('abajo', 'arriba'))
    gente += figura(1016, 1046, .54, **ARI, brazos='arriba')
    return c + capa('Padre e hijo', gente, 'normal') + hierba(r, 1010, 170, 520), ''


def arbolito():
    """El brote de Ari, con el cordel de los nudos."""
    r = random.Random(12)
    s = ''; x, y, alto = 960, 1100, 900
    s += trazo(f'M{x},{y} Q{x - 26},{y - alto * .5:.0f} {x + 14},{y - alto}', '#7a5a42', 26, .95)
    for i in range(8):
        t = .30 + .66 * i / 7; lado = -1 if i % 2 else 1; l = alto * (.42 - .28 * (t - .3))
        y0 = y - alto * t
        s += trazo(f'M{x - 8},{y0:.0f} q{lado * l * .5:.0f},{-l * .18:.0f} {lado * l:.0f},{-l * .62:.0f}', '#7a5a42', 12, .95)
        for k in (.35, .55, .78, 1.02):
            for _ in range(2):
                s += m(mancha(x + lado * l * k + r.uniform(-24, 24), y0 - l * .62 * k ** 1.3 - r.uniform(0, 40), r.uniform(44, 66), r.uniform(26, 38), .2, 9, rot=-.6 * lado, rnd=r), r.choice(['#7f9a55', '#9bb55f', '#b9c25e', '#6f8a4e']), .92)
    s += m(mancha(x + 14, y - alto - 30, 34, 56, .15, 9, rnd=r), '#a9c065', .95)
    cor = trazo(f'M{x + 40},{y} C{x + 58},{y - 200} {x + 40},{y - 420} {x + 52},{y - 640}', '#b8432f', 8, .95)
    for i in range(5):
        cor += m(mancha(x + 48 + r.uniform(-4, 4), y - 90 - 125 * i, 15, 13, .2, 9, rnd=r), '#a8382a', 1)
    return capa('Brote', g('pincel-seco', s), 'normal') + capa('Cordel', g('pincel-seco', cor), 'normal'), ''


# --- 2. Los relojes (0 → 1) ------------------------------------------------------

def reloj():
    """El reloj viejo: caja rayada y cristal empañado en una esquina."""
    r = random.Random(7); cx, cy, R = 960, 660, 430
    circ = lambda rr, dx=0, dy=0, i=.012: mancha(cx + dx, cy + dy, rr, rr, i, 30, rnd=r)
    c = m(circ(R + 66), '#a8834c') + m(circ(R + 34), '#d9b676') + m(circ(R + 8), '#8a6638')
    c += m(f'M{cx - 46},{cy - R - 150} h92 v96 h-92 Z', '#b48f55') + f'<circle cx="{cx}" cy="{cy - R - 178}" r="70" fill="none" stroke="#a8834c" stroke-width="22"/>'
    osc = m(f'M{cx + 40},{cy - R - 60} A{R + 62},{R + 62} 0 0 1 {cx + 60},{cy + R + 60} A{R + 30},{R + 30} 0 0 0 {cx + 40},{cy - R - 60} Z', '#5a3a26', .45)
    for _ in range(26):
        a = r.uniform(0, 6.28); d = r.uniform(R + 14, R + 58); l = r.uniform(20, 70)
        osc += trazo(f'M{cx + math.cos(a) * d:.0f},{cy + math.sin(a) * d:.0f} l{r.uniform(-l, l):.0f},{r.uniform(-8, 8):.0f}', '#4a2f1d', 2, .4)
    esf = m(circ(R - 6), '#fbf0d6')
    marcas = ''
    for i in range(60):
        a = i * math.pi / 30; l = 46 if i % 5 == 0 else 16
        p0, p1 = R - 44, R - 44 - l
        marcas += trazo(f'M{cx + math.sin(a) * p0:.1f},{cy - math.cos(a) * p0:.1f} L{cx + math.sin(a) * p1:.1f},{cy - math.cos(a) * p1:.1f}', '#4a2f1d', 12 if i % 15 == 0 else 8 if i % 5 == 0 else 3, .85)
    vaho = ''.join(m(mancha(cx + 210 + r.uniform(-70, 90), cy + 210 + r.uniform(-60, 80), r.uniform(60, 130), r.uniform(50, 100), .3, rnd=r), '#ffffff', .30) for _ in range(9))
    vaho += trazo(f'M{cx - 330},{cy - 150} A{R - 60},{R - 60} 0 0 1 {cx - 120},{cy - 345}', '#ffffff', 26, .7)
    return (capa('Caja', g('aguada-s', c) * 2 + g('aguada-s', osc, 'multiply'), 'normal') + capa('Esfera', g('aguada-s', esf) * 2, 'normal')
            + capa('Aguadas', g('aguada-g', m(circ(R - 60, -60, 70, .2), '#d9b27a', .30)), 'multiply') + capa('Horas', g('pincel-seco', marcas), 'normal') + capa('Cristal', g('aguada-m', vaho), 'normal')), ''


def manecilla():
    s = m('M948,660 L956,140 L960,96 L964,140 L972,660 C972,690 948,690 948,660 Z', '#3d2618')
    return capa('Manecilla', g('pincel-seco', s) * 2, 'normal'), ''


def sala():
    """La gran cavidad: la luz de las aberturas altas y el suelo de vetas."""
    r = random.Random(203)
    defs = grad('gs', [(0, '#a592a8', 1), (.35, '#d8bfae', 1), (.62, '#f6e0b4', 1), (1, '#eccf98', 1)])
    defs += resplandor('luz_s', '#fff4cf')
    c = capa('Papel y luz', rect('url(#gs)'), 'normal') + aguadas(r, ['#cdb6e6', '#f4b6b0', '#a9d8e8', '#d9a85b', '#8c7fa8'], 22, -20, 700)
    ab = ''.join(m(f'M{x},{y} l{w},{-14} l{-26},{h} l{-w},{16} Z', '#fff6d8', .9) for x, y, w, h in [(180, 70, 120, 330), (400, 50, 120, 330), (620, 34, 118, 320)])
    c += capa('Aberturas altas', g('aguada-m', ab) + f'<ellipse cx="450" cy="230" rx="620" ry="420" fill="url(#luz_s)" opacity=".75"/>', 'normal')
    fondo = bosque(r, [(1010, 58, 0)], ['#b7a3b4'], '#8a7d9c', 706, arriba=60)
    piso = m(f'M-40,712 L{W + 40},704 L{W + 40},{H + 40} L-40,{H + 40} Z', '#e2c48f')
    vet = ''.join(trazo(f'M{960 + (x - 960) * .32:.0f},712 L{x:.0f},{H + 20}', r.choice(['#b58a5a', '#c9a06a', '#9a7a70']), r.uniform(2, 7), r.uniform(.25, .5)) for x in range(-2400, 4400, 150))
    plat = m('M800,694 L1222,690 L1266,738 L760,742 Z', '#c9a7a0') + m('M760,742 L1266,738 L1264,764 L764,768 Z', '#8a6f86')
    c += capa('Suelo de vetas', g('aguada-m', piso) * 2 + g('pincel-seco', vet, 'multiply'), 'normal') + capa('Plataforma', g('aguada-s', plat) * 2, 'normal') + fondo
    c += capa('Rayo', f'<g filter="url(#difuso)"><path d="M200,120 L760,60 L1500,1200 L560,1200 Z" fill="#fff0bd" opacity=".45"/></g>', 'normal')
    return c, defs


def hilera_lejos():
    r = random.Random(211)
    sitios = [(120 + i * 212 + r.uniform(-14, 14), r.uniform(70, 96), (960 - (120 + i * 212)) * -.00004) for i in range(9)]
    c = bosque(r, sitios, ['#b09aa6', '#a89398', '#bba294'], '#77688a', 850, arriba=-60)
    c += capa('Copas', g('aguada-g', copas(r, 20, 40, ['#b9c3a8', '#c7b8c9', '#cfc79f'], 13, 120)), 'normal', .92)
    return c, ''


def hilera_cerca():
    r = random.Random(223)
    sitios = [(60, 210, .01), (520, 180, .015), (1420, 186, -.012), (1850, 220, -.012)]
    c = bosque(r, sitios, ['#94776a', '#8b7168'], '#4f3c4c', 1030)
    c += capa('Copas', g('pastel-suelto-g', copas(r, -10, 46, ['#93a276', '#a9a76f', '#8a9a80', '#b3a86a'], 10, 170)), 'normal', .96)
    return c, ''


def mirador():
    """El mirador de Emil: la barandilla, la cámara, las tazas y ellos dos."""
    r = random.Random(229)
    d = m(f'M-60,1010 C300,990 700,1000 980,1016 L1010,1250 L-60,1250 Z', '#a08a78')
    ag = ''.join(m(mancha(r.uniform(0, 980), r.uniform(1040, 1190), r.uniform(80, 220), r.uniform(16, 40), .25, rnd=r), r.choice(['#5a4a72', '#7a5a48', '#c07a4a']), r.uniform(.25, .45)) for _ in range(14))
    bar = trazo('M-40,840 C300,828 700,836 990,850', '#5e463c', 13, .95) + trazo('M-40,922 C300,912 700,918 994,930', '#5e463c', 8, .9)
    for x in range(20, 1000, 160):
        bar += trazo(f'M{x},{838 + r.uniform(-4, 4):.0f} L{x + 3},1024', '#5e463c', 11, .95)
    cam = trazo('M770,1050 L812,790 M812,790 L872,1050 M812,790 L818,1050', '#3d2f38', 9, .95)
    cam += m('M752,716 L862,710 L866,792 L756,796 Z', '#4a4250') + m('M862,726 L904,716 L906,784 L864,776 Z', '#2f2a3a')
    mesa = trazo('M96,960 L300,956', '#7a5a42', 16, .95) + trazo('M120,962 L112,1060 M282,960 L290,1060', '#7a5a42', 9, .95)
    for x in (130, 196, 262):
        mesa += m(f'M{x - 16},{924} h32 l-4,32 h-24 Z', r.choice(['#e9e0cc', '#b9707c', '#6f8aa6']))
    gente = figura(420, 1070, .82, **NARRADOR)
    gente += figura(566, 1066, .88, ropa='#c7a24c', ropa_o='#7c5f22', bajo='#6a6272', bajo_o='#3a3040', pelo='#7a5232', pelo_o='#3a2414', brazos=('abajo', 'arriba'))
    c = capa('Repisa', g('aguada-m', d) * 2 + g('aguada-g', ag, 'multiply'), 'normal') + capa('Aparatos', g('pincel', cam + mesa) * 2, 'normal')
    return c + capa('Emil y el narrador', gente, 'normal') + capa('Barandilla', g('pincel', bar), 'normal'), ''


# --- 3. El aplauso (1 → 2) --------------------------------------------------------

def sotano():
    """El sótano a medianoche: una lámpara, la cámara de ensayos y el narrador."""
    r = random.Random(307)
    defs = resplandor('lamp', '#ffd98a', ((0, .95), (.35, .5), (1, 0))) + resplandor('bri', '#ffe9b0')
    muro = rect('#4d4258') + ''.join(m(mancha(r.uniform(0, W), r.uniform(0, 900), r.uniform(200, 420), r.uniform(120, 260), .3, rnd=r), r.choice(['#2f2a3f', '#6a4f56', '#5a4a72']), .4) for _ in range(16))
    lad = ''
    for f in range(13):
        for i in range(12):
            if r.random() < .55:
                x = i * 172 + (f % 2) * 86 - 60 + r.uniform(-6, 6); y = 40 + f * 72 + r.uniform(-4, 4)
                lad += m(f'M{x},{y} h{r.uniform(140, 158):.0f} v54 h-150 Z', r.choice(['#7a5a5a', '#6a5068', '#8a6a5a', '#5a4a62']), r.uniform(.25, .55))
    piso = m(f'M-40,900 L{W + 40},892 L{W + 40},{H + 40} L-40,{H + 40} Z', '#6e5a5c')
    c = capa('Muro', rect('#4d4258') + g('aguada-g', muro) * 2, 'normal') + capa('Ladrillo', g('aguada-s', lad), 'normal') + capa('Suelo', g('aguada-g', piso) * 2, 'normal')
    apa = m('M690,930 L1230,930 L1266,1010 L654,1010 Z', '#4a3c4c') + m('M720,800 L1200,800 L1230,936 L690,936 Z', '#8a6f5a')
    apa += m('M760,330 C780,280 1140,280 1160,330 L1150,372 L770,372 Z', '#9a7c5a') + m('M770,770 L1150,770 L1166,812 L754,812 Z', '#9a7c5a')
    apa += trazo('M1160,820 C1330,840 1380,980 1560,960 C1720,944 1760,1010 1960,1000', '#2f2634', 14, .9) + trazo('M760,820 C600,850 560,960 380,950', '#2f2634', 12, .9)
    vid = m('M790,372 L1130,372 L1130,770 L790,770 Z', '#cfe0dc', .55) + trazo('M820,392 L820,750', '#ffffff', 14, .6) + trazo('M1106,400 L1106,740', '#ffffff', 6, .5)
    sed = m('M800,690 C880,660 1040,668 1120,686 L1122,766 L798,766 Z', '#f0c987', .95)
    c += capa('Cámara de ensayos', g('aguada-s', apa) * 2 + g('aguada-s', vid) + g('aguada-s', sed), 'normal')
    lamp = trazo('M1420,-20 L1420,150', '#2a2230', 6, .95) + m('M1356,206 C1370,150 1470,150 1484,206 Z', '#a8553c')
    c += capa('Lámpara', g('pincel', lamp) + '<ellipse cx="1420" cy="230" rx="46" ry="26" fill="#fff3cf"/>', 'normal')
    c += capa('Luz', '<ellipse cx="1420" cy="330" rx="640" ry="560" fill="url(#lamp)" opacity=".55"/><ellipse cx="960" cy="600" rx="420" ry="420" fill="url(#bri)" opacity=".7"/>', 'normal')
    return c + capa('Narrador', figura(520, 1120, 1.12, **NARRADOR), 'normal'), defs


def anillo():
    s = '<circle cx="960" cy="600" r="470" fill="none" stroke="#ffe0a0" stroke-width="46"/><circle cx="960" cy="600" r="420" fill="none" stroke="#f4b6b0" stroke-width="16" opacity=".6"/>'
    return capa('Onda', f'<g filter="url(#suave)">{g("aguada-m", s)}</g>', 'normal'), '<filter id="suave" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="9"/></filter>'


# --- 4. La Fiesta de la Luz (círculo 2) --------------------------------------------

def noche():
    """El Valle de noche bajo la bóveda: los grandes, oscuros, y las casas."""
    r = random.Random(401)
    defs = grad('gn', [(0, '#1f2140', 1), (.4, '#3a3560', 1), (.72, '#7a5a78', 1), (.86, '#c08a72', 1), (1, '#5a4458', 1)])
    c = capa('Papel y noche', rect('url(#gn)'), 'normal') + aguadas(r, ['#4a4a80', '#6a4a72', '#2f3560', '#a86a78'], 20, 0, 760, (.2, .45))
    c += bosque(r, [(140, 150, .01), (430, 96, 0), (700, 74, .01), (1230, 80, -.01), (1500, 110, 0), (1800, 170, -.01)], ['#4a4468', '#433c5e', '#544a6c'], '#221f3a', 830)
    c += capa('Copas', g('aguada-g', copas(r, 20, 60, ['#2f3a50', '#3a3f5e', '#4a4468'], 13, 160)), 'normal', .95)
    C = S = D = V = ''
    for _ in range(60):
        x = r.uniform(-20, W + 20); y = r.uniform(836, 930); w = r.uniform(66, 120) * (.6 + (y - 830) / 130)
        q = (x, y, w, r.choice(['#7a4a58', '#5a5a80', '#8a5a50', '#5f5a62']), r.random())
        a, b, d = casa(r, q); C += a; S += b; D += d
        for a, b, w_, h in ventanas(q):
            if r.random() < .75:
                V += m(f'M{a},{b} h{w_} v{h} h{-w_} Z', r.choice(['#ffd777', '#ffe6a0', '#ffc75e']))
    tinte = '<filter id="tarde"><feColorMatrix type="matrix" values=".62 0 0 0 .02  0 .54 0 0 .03  0 0 .66 0 .12  0 0 0 1 0"/></filter>'
    c += capa('Casas', f'<g filter="url(#tarde)">{g("aguada-xs", C) * 2 + g("aguada-xs", S, "multiply")}</g>', 'normal') + capa('Ventanas', g('brillo', V), 'normal')
    pl = m(f'M-40,930 C500,900 1400,900 {W + 40},930 L{W + 40},{H + 40} L-40,{H + 40} Z', '#8a6a68')
    luz = ''.join(m(mancha(r.uniform(200, 1700), r.uniform(960, 1150), r.uniform(120, 300), r.uniform(18, 50), .25, rnd=r), '#f2b870', r.uniform(.2, .45)) for _ in range(14))
    return c + capa('Plaza', g('aguada-g', pl) * 2 + g('aguada-g', luz), 'normal'), defs + tinte


def familia_de_noche():
    """Clara, Ari y el narrador, de la mano, y la gente que mira hacia arriba."""
    r = random.Random(409)
    s = ''
    for x, col, osc, pelo, k in [(130, '#5f7a62', '#2f4038', '#c9c0b4', .98), (300, '#6a6a94', '#33335a', '#3a2a30', 1.04), (1560, '#a8703f', '#5a3a22', '#7a5232', 1.05), (1740, '#8a4a50', '#4a2430', '#2f2026', .96), (1420, '#8a8250', '#4a4428', '#5a3a26', .7)]:
        s += figura(x, 1190 + r.uniform(-8, 8), k, ropa=col, ropa_o=osc, bajo='#4f4a66', bajo_o='#2a2438', pelo=pelo, pelo_o='#241a24', largo=r.random() < .4)
    s += figura(800, 1200, 1.12, **CLARA) + figura(985, 1200, .70, **ARI) + figura(1150, 1200, 1.14, **NARRADOR)
    borde = '<filter id="noche" color-interpolation-filters="sRGB"><feColorMatrix type="matrix" values=".70 0 0 0 .02  0 .58 0 0 .02  0 0 .72 0 .08  0 0 0 1 0"/></filter>'
    return capa('Gente', f'<g filter="url(#noche)">{s}</g>', 'normal'), borde


def lampara():
    s = m('M900,470 C880,540 880,660 906,730 L1014,730 C1040,660 1040,540 1020,470 Z', '#ffd98a') + m('M912,452 h96 v22 h-96 Z M916,728 h88 v18 h-88 Z', '#c4623f')
    s2 = trazo('M930,480 C918,560 920,650 936,724 M960,476 L960,726 M990,480 C1002,560 1000,650 984,724', '#d98a4a', 5, .6)
    luz = f'<ellipse cx="960" cy="600" rx="420" ry="420" fill="url(#hl)"/>'
    return capa('Resplandor', luz, 'normal') + capa('Papel', g('aguada-s', s) * 2 + g('pincel-seco', s2) + '<ellipse cx="960" cy="650" rx="30" ry="52" fill="#fffbe6" opacity=".85" filter="url(#aguada-xs)"/>', 'normal'), resplandor('hl', '#ffc96a', ((0, .75), (.3, .32), (1, 0)))


# --- 5. Los días (2 → 3) ------------------------------------------------------------

def loma_de_ari():
    """La loma de la llegada, sin el narrador: Ari solo, delante del brote."""
    r = random.Random(31)
    pts = [(-120, 1010), (120, 985), (330, 960), (520, 968), (720, 1010), (930, 1070), (1150, 1110), (1400, 1105), (1650, 1070), (1860, 1035), (2060, 1020)]
    d = curva(pts) + f' L2060,{H + 160} L-120,{H + 160} Z'
    ag = ''.join(m(mancha(r.uniform(-50, W), r.uniform(1080, 1230), r.uniform(120, 300), r.uniform(30, 70), .25, rnd=r), r.choice(['#4f6b44', '#8c7fa8', '#c07a4a', '#8b8a4a', '#6f8a4e']), r.uniform(.25, .5)) for _ in range(18))
    c = capa('Loma', g('aguada-g', m(d, '#a99a5c')) * 2, 'normal') + capa('Aguadas', g('aguada-g', ag), 'multiply', .85)
    return c + capa('Ari', pintados.ari(430, 1004, .78), 'normal') + hierba(r, 1000, 180, 480, hueco=(620, 1960)) + hierba(r, 1110, 80, 260), ''


# --- 6. Se levantan (círculo 3), y la vuelta (5 → 6) ---------------------------------

def sala_pastel():
    """La misma cavidad a su tamaño: una sala con ventanas, en pastel."""
    r = random.Random(601)
    defs = grad('gp', [(0, '#e9dcf0', 1), (.5, '#fbeee4', 1), (1, '#f6dcc8', 1)]) + resplandor('lv', '#fffbe8')
    c = capa('Papel', rect('url(#gp)'), 'normal') + aguadas(r, ['#d7c6ee', '#f9d3c4', '#c6e6dc', '#cfe3f2', '#f7e6b8'], 22, 0, 1000, (.2, .42))
    v = ''.join(m(f'M{x},96 h210 v470 h-210 Z', '#d3ecf0') + m(f'M{x + 12},330 C{x + 60},290 {x + 150},300 {x + 200},340 L{x + 200},556 L{x + 12},556 Z', '#bfe0b8', .8) for x in (150, 430, 710))
    mar = ''.join(trazo(f'M{x},96 h210 v470 h-210 Z M{x + 105},96 v470', '#cbb6de', 13, .85) for x in (150, 430, 710))
    c += capa('Ventanas', g('pastel-suelto', v) + g('pincel', mar), 'normal') + '<ellipse cx="540" cy="340" rx="760" ry="480" fill="url(#lv)" opacity=".6"/>'
    pan = m('M1190,150 h560 v330 h-560 Z', '#fdf8ee') + trazo('M1190,150 h560 v330 h-560 Z', '#cbb6de', 12, .8)
    c += capa('Pantalla', g('pastel-suelto', pan), 'normal')
    c += capa('Suelo', g('pastel-suelto-g', m(f'M-60,720 L{W + 60},712 L{W + 60},{H + 60} L-60,{H + 60} Z', '#efd3c0')) * 2, 'normal')
    # Los soportes: respaldos en serie, con bordes rectos.
    s = ''
    for f, y in enumerate((800, 905, 1040)):
        a = 120 + f * 40
        for i in range(12):
            x = -80 + i * (a + 44) + f * 30
            s += m(f'M{x},{y} h{a} v{a * .7:.0f} h{-a} Z', r.choice(['#c9b4e2', '#bcd9e6', '#d6c0e6']), .75)
            s += trazo(f'M{x + 14},{y + a * .7:.0f} v{a * .5:.0f} M{x + a - 14},{y + a * .7:.0f} v{a * .5:.0f}', '#a994c6', 8, .6)
    return c + capa('Soportes', g('pastel-suelto', s), 'normal'), defs


PASTEL = [
    dict(ropa='#a9d9c6', ropa_o='#5f9f92', bajo='#b7a3d8', bajo_o='#7f6aa8', pelo='#8a6a7a', pelo_o='#5a4056', largo=True, falda=True),
    dict(ropa='#b6b4e6', ropa_o='#7a74b8', bajo='#8fb4d6', bajo_o='#5a7aa8', pelo='#6a5468', pelo_o='#40304a', bufanda='#e2685c'),
    dict(ropa='#f4c08e', ropa_o='#c9855a', bajo='#9ccdb9', bajo_o='#5f9484', pelo='#a8745a', pelo_o='#70463a', brazos=('abajo', 'arriba')),
]


def gigantes():
    """Arriba, los tres como los veía el Valle; abajo, los mismos tres. En tres
    columnas de 640 y dos filas de 600, para cambiar unos por otros."""
    r = random.Random(607)
    T = P = V = ''
    for i, k in enumerate(PASTEL):
        cx = 320 + 640 * i
        # El mismo bulto, sin brazos ni cabeza que se distingan: un tronco.
        pie, al = 580, 540
        izq = [(cx - (62 + 16 * (t ** 3) - 20 * (1 - t) ** 3) - r.uniform(-4, 4), pie - al * (1 - t)) for t in [j / 7 for j in range(8)]]
        der = [(cx + (62 + 16 * (t ** 3) - 20 * (1 - t) ** 3) + r.uniform(-4, 4), pie - al * (1 - t)) for t in [j / 7 for j in range(8)]]
        T += m(curva(izq + der[::-1], True), ['#a68c86', '#9c8790', '#ab9080'][i])
        T += m(f'M{cx - 58},{pie - 440} C{cx - 20},{pie - 424} {cx + 30},{pie - 424} {cx + 60},{pie - 440} L{cx + 66},{pie - 250} C{cx + 20},{pie - 236} {cx - 30},{pie - 236} {cx - 66},{pie - 250} Z', k['ropa'], .75)
        if k.get('bufanda'):
            T += m(f'M{cx - 56},{pie - 462} h112 v34 h-112 Z', k['bufanda'], .9)
        for _ in range(16):
            x = cx + r.uniform(-54, 54); y = r.uniform(70, 430)
            V += trazo(f'M{x:.0f},{y:.0f} q{r.uniform(-8, 8):.0f},60 {r.uniform(-6, 6):.0f},{r.uniform(90, 140):.0f}', '#5a4456', r.uniform(2, 5), r.uniform(.25, .5))
        P += figura(cx, 1180, 1.34, **k, piel='#f0c2a4', sombra=False)
    return capa('Como los veía el Valle', g('pastel-suelto', T) * 2 + g('pincel-seco', V, 'multiply'), 'normal') + capa('Como son', P, 'normal'), ''


# --- 7. Me vio (3 → 4) ----------------------------------------------------------------

OJOS = [(610, 660), (1310, 660)]


def mirada():
    """De cerca, sin que quepa la cara: dos regiones brillantes y la piel."""
    r = random.Random(701)
    defs = grad('gm', [(0, '#f3b9ac', 1), (.25, '#f8d2ba', 1), (1, '#fbe0c8', 1)]) + resplandor('ir', '#8a6a4a', ((0, 1), (.7, .95), (1, .6)))
    c = capa('Papel y piel', rect('url(#gm)'), 'normal') + aguadas(r, ['#f4b6b0', '#f6cfa8', '#e9b8d0', '#cdb6e6'], 22, 0, H, (.14, .3))
    pelo = rect('#8a5a4a', 1, -60, 150)
    for _ in range(64):
        x, w, l = r.uniform(-60, W + 60), r.uniform(26, 62), r.uniform(150, 330) * (1 - .35 * math.exp(-((r.random() - .5) ** 2) * 20))
        q = x - r.uniform(20, 130)
        pelo += m(f'M{x - w},-70 L{x + w},-70 C{x + w * .8:.0f},{l * .4:.0f} {q + w * .5:.0f},{l * .8:.0f} {q:.0f},{l:.0f} C{q - w * .1:.0f},{l * .7:.0f} {x - w * .9:.0f},{l * .4:.0f} {x - w},-70 Z', r.choice(['#8a5a4a', '#a8705a', '#6f4656', '#95604c']), r.uniform(.7, .95))
    rubor = ''.join(f'<g filter="url(#difuso)"><ellipse cx="{x}" cy="990" rx="250" ry="120" fill="#ee8f88" opacity=".20"/></g>' for x in (420, 1500))
    s = b = luz = ''
    for x, y in OJOS:
        s += m(f'M{x - 236},{y + 20} C{x - 130},{y - 122} {x + 130},{y - 122} {x + 236},{y + 20} C{x + 130},{y + 124} {x - 130},{y + 124} {x - 236},{y + 20} Z', '#fffaf0')
        b += f'<circle cx="{x}" cy="{y + 6}" r="112" fill="url(#ir)"/><circle cx="{x}" cy="{y + 6}" r="60" fill="#33222c"/>'
        b += trazo(f'M{x - 240},{y + 18} C{x - 130},{y - 128} {x + 130},{y - 128} {x + 240},{y + 18}', '#7a5272', 20, .85)
        b += trazo(f'M{x - 190},{y - 150} C{x - 80},{y - 214} {x + 90},{y - 214} {x + 190},{y - 156}', '#8a5a4a', 24, .7)
        luz += f'<circle cx="{x - 30}" cy="{y - 34}" r="24" fill="#ffffff"/><circle cx="{x + 34}" cy="{y + 50}" r="14" fill="#ffe9a8"/>'
    c += capa('Rubor', rubor, 'multiply') + capa('Regiones brillantes', g('aguada-s', s) * 2 + g('aguada-s', b) * 3, 'normal') + capa('Brillos', g('aguada-xs', luz), 'normal')
    return c + capa('Fibras', g('pincel', pelo), 'normal'), defs


def parpados():
    """La película que baja sobre las dos regiones."""
    s = l = ''
    for x, y in OJOS:
        s += m(f'M{x - 252},{y + 26} C{x - 140},{y - 146} {x + 140},{y - 146} {x + 252},{y + 26} C{x + 140},{y + 140} {x - 140},{y + 140} {x - 252},{y + 26} Z', '#f6c6b0')
        l += trazo(f'M{x - 236},{y + 40} C{x - 120},{y + 128} {x + 120},{y + 128} {x + 236},{y + 40}', '#7a5272', 20, .9)
        l += trazo(f'M{x - 200},{y - 20} C{x - 90},{y - 76} {x + 90},{y - 76} {x + 200},{y - 20}', '#e09a8e', 12, .5)
    return capa('Película', g('aguada-s', s) * 3 + g('aguada-s', l), 'normal'), ''


def capsula():
    """La cápsula vista desde fuera, con la matriz de luces encendida."""
    s = m('M300,1050 C300,560 560,300 960,300 C1360,300 1620,560 1620,1050 Z', '#cfd3dc') + m('M220,1040 h1480 v110 h-1480 Z', '#8a7fa0')
    v = m('M560,980 C560,700 720,520 960,520 C1200,520 1360,700 1360,980 Z', '#6a7fa6') + m('M640,960 C640,740 760,600 960,600 L960,960 Z', '#a9c6dc', .7)
    o = m('M1100,310 C1420,360 1620,600 1620,1050 L1400,1050 C1420,700 1330,460 1100,310 Z', '#7a7296', .5)
    return capa('Cápsula', g('aguada-m', s) * 2 + g('aguada-m', o, 'multiply') + g('aguada-m', v) * 2, 'normal') + capa('Luces', g('brillo', ''.join(f'<circle cx="{x}" cy="1092" r="24" fill="#ffe9a0"/>' for x in (780, 960, 1140))), 'normal'), ''


# --- 9. Los árboles de los otros (4 → 5) ----------------------------------------------

def verdes():
    """Lo que hay detrás de las ventanas altas: verde por todas partes."""
    r = random.Random(907)
    defs = grad('gv', [(0, '#cfe9ee', 1), (.45, '#eef3cf', 1), (1, '#b9d38a', 1)]) + resplandor('sv', '#fffbe0')
    c = capa('Papel y aire', rect('url(#gv)'), 'normal') + '<ellipse cx="1180" cy="330" rx="900" ry="560" fill="url(#sv)"/>'
    lejos = ''.join(m(po.copa_hojas(r.uniform(-60, W + 60), r.uniform(420, 720), r.uniform(150, 260), r.randint(9, 13), .13, r, ry=r.uniform(110, 190)), r.choice(['#a9cf9a', '#bcd9a0', '#93c08e', '#cfe0a0']), .75) for _ in range(26))
    c += capa('Verdes de lejos', g('pastel-suelto-g', lejos), 'normal')
    T = R = ''
    hojas = ''
    for x, w, base in [(330, 150, 1080), (980, 104, 960), (1540, 176, 1100)]:
        T += m(curva([(x - w * .75, base + 20), (x - w * .5, base - 160), (x - w * .4, 460), (x - w * .34, 260), (x + w * .34, 260), (x + w * .4, 460), (x + w * .5, base - 160), (x + w * .8, base + 20)], True), '#7a5a48')
        for lado in (-1, 1):
            for y0, l in [(520, 300), (400, 340), (300, 260)]:
                R += trazo(f'M{x},{y0} q{lado * l * .45:.0f},{-l * .12:.0f} {lado * l},{-l * .62:.0f}', '#7a5a48', w * .20, .95)
        for _ in range(46):
            a, b = r.gauss(0, 1.15) * w * 1.7, r.uniform(-90, 460)
            hojas += m(po.copa_hojas(x + a, b, r.uniform(60, 120), r.randint(8, 12), .16, r, ry=r.uniform(44, 88)), r.choice(['#5f9a4e', '#79b05a', '#4f8a50', '#98c25e', '#3f7a4c', '#b6d066']), r.uniform(.7, .95))
    suelo_ = m(f'M-60,960 C500,920 1300,930 {W + 60},950 L{W + 60},{H + 60} L-60,{H + 60} Z', '#8fbf62')
    c += capa('Prado', g('aguada-g', suelo_) * 2, 'normal') + capa('Troncos', g('pincel', T + R) * 2, 'normal') + capa('Copas', g('pastel-suelto', hojas) * 2, 'normal')
    luz = ''.join(m(mancha(r.uniform(0, W), r.uniform(0, 520), r.uniform(16, 50), r.uniform(10, 30), .3, 9, rnd=r), '#f2f3b0', r.uniform(.4, .8)) for _ in range(90))
    return c + capa('Luz entre las hojas', g('aguada-s', luz), 'normal') + hierba(r, 990, 200, 600, (20, 56), cols=('#5f9a4e', '#79b05a', '#98c25e', '#4f8a50', '#cfe07a')), defs


def ventana():
    """El marco de la ventana alta, visto desde dentro; el hueco queda libre."""
    r = random.Random(911)
    x0, x1, y0, y1 = 520, 1400, 110, 960
    d = f'M-60,-60 H{W + 60} V{H + 60} H-60 Z M{x0},{y0} V{y1} H{x1} V{y0} Z'
    pared = f'<path d="{d}" fill="#e4d6ea" fill-rule="evenodd"/>'
    ag = ''.join(m(mancha(r.choice([r.uniform(-20, 420), r.uniform(1500, W)]), r.uniform(0, H), r.uniform(120, 260), r.uniform(100, 260), .3, rnd=r), r.choice(['#c9b4e2', '#f4cbbf', '#bcd9e6']), .35) for _ in range(18))
    mar = trazo(f'M{x0},{y0} H{x1} V{y1} H{x0} Z', '#a98fc4', 44, .95) + trazo(f'M960,{y0} V{y1} M{x0},{(y0 + y1) / 2:.0f} H{x1}', '#a98fc4', 24, .95)
    rep = m(f'M{x0 - 70},{y1} H{x1 + 70} L{x1 + 100},{y1 + 64} H{x0 - 100} Z', '#cbb6de')
    return capa('Pared', g('pastel-suelto', pared) * 2 + g('aguada-g', ag, 'multiply'), 'normal') + capa('Marco', g('pincel', mar + rep) * 2, 'normal'), ''


# --- 11 y 12. El patio (círculo 6) -----------------------------------------------------

def patio():
    r = random.Random(1103)
    defs = grad('ga', [(0, '#f0d9b8', 1), (.5, '#fbe9bf', 1), (1, '#eecf96', 1)])
    c = capa('Papel y luz', rect('url(#ga)'), 'normal') + aguadas(r, ['#f4b6b0', '#cdb6e6', '#d9a85b', '#a9d8e8'], 16, 0, 420)
    c += bosque(r, [(240, 80, 0), (720, 60, .01), (1500, 74, -.01)], ['#c4b0b4', '#bfaebc'], '#9a8ca8', 560, arriba=-60)
    pi = ''; so = ''
    for f in range(7):
        x = -60 + (f % 2) * 60; y = 420 + f * 66
        while x < W + 60:
            w = r.uniform(90, 190)
            pi += m(mancha(x + w / 2, y + 33, w * .50, 31, .08, 12, rnd=r), r.choice(['#c9ab8c', '#bfa08c', '#d2b795', '#b39a94', '#c7a07c']))
            if r.random() < .3:
                so += m(mancha(x + w / 2, y + 48, w * .42, 14, .15, 10, rnd=r), '#6b5a86', .22)
            x += w * .97
    c += capa('Muro', rect('#b39884', 1, 424, 480) + g('aguada-s', pi) * 2 + g('aguada-s', so, 'multiply'), 'normal')
    c += suelo(r, 880, ['#c07a4a', '#8c7fa8', '#b99a68', '#8b8a4a'], '#d8b880')
    ped = ''
    for _ in range(46):
        x = 1130 + r.gauss(0, 260); y = r.uniform(925, 1010); w = r.uniform(18, 60)
        ped += m(mancha(x, y, w, w * .5, .16, 10, rnd=r), r.choice(['#b7a094', '#a68f8c', '#cbb59c', '#94828c']), .95)
    return c + capa('Piedras', g('aguada-xs', ped) * 2, 'normal') + hierba(r, 930, 240, 170, (12, 30)), defs


def patio_gente():
    """El narrador y Elin, sentados delante del árbol que plantaron."""
    r = random.Random(1109)
    s = sentado(640, 1130, 1.18, '#b48238', '#6e4a1f', '#5f7fa8', '#4a2f1d', '#24150c')
    s += sentado(880, 1140, 1.05, '#d98a6a', '#94503c', '#7a86a8', '#6a4030', '#36201a', largo=True)
    cu = m('M985,1120 l86,-16 l12,30 l-88,18 Z', '#f6ead0') + trazo('M1000,1126 l62,-12 M1004,1136 l60,-12', '#8a7a8a', 3, .6)
    return capa('Los dos', s, 'normal') + capa('Cuaderno', g('aguada-xs', cu) * 2, 'normal'), ''


def vela():
    """La vela de Ari, corta, con su llama."""
    s = m('M880,520 C900,508 1020,508 1040,520 L1046,1120 C1000,1136 920,1136 874,1120 Z', '#f6ead0') + m('M890,520 C880,600 906,640 900,700 C890,640 872,620 876,540 Z', '#fffaf0')
    s += m('M800,1120 C880,1096 1040,1096 1120,1120 C1090,1170 830,1170 800,1120 Z', '#a98c80') + trazo('M960,516 L962,440', '#3a2a22', 14, 1)
    f = m('M960,150 C1010,270 1036,340 1010,410 C990,456 930,456 910,410 C884,340 920,260 960,150 Z', '#ffc75e') + m('M960,270 C984,330 990,370 976,410 C966,430 950,430 942,410 C930,370 942,320 960,270 Z', '#fffbe0')
    return capa('Vela', g('aguada-s', s) * 2, 'normal') + capa('Llama', g('aguada-xs', f) * 2, 'normal'), ''


def resplandor_suave():
    """La luz de una llama, o de tres destellos: se apaga del todo antes del borde."""
    return capa('Luz', '<circle cx="960" cy="600" r="590" fill="url(#rs)"/>', 'normal'), resplandor('rs', '#ffe08a', ((0, .95), (.06, .8), (.2, .42), (.45, .16), (.75, .04), (1, 0)))


def sombra():
    """La sombra del muro, que avanza por el suelo."""
    return capa('Sombra', '<g filter="url(#s8)"><path d="M-700,300 L1000,300 L1500,1260 L-700,1260 Z" fill="#5a4a7c" opacity=".5"/></g>', 'normal'), '<filter id="s8" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="16"/></filter>'


# nombre: (función, ancho del png, si lleva papel debajo de la pintura)
LAMINAS = {
    'escucha': (escucha, 1600, True), 'arbolito': (arbolito, 560, True),
    'reloj': (reloj, 1280, True), 'manecilla': (manecilla, 640, False),
    'sala': (sala, 1280, False), 'hilera_lejos': (hilera_lejos, 1280, True), 'hilera_cerca': (hilera_cerca, 1440, True), 'mirador': (mirador, 1440, True),
    'sotano': (sotano, 1440, False), 'anillo': (anillo, 640, False),
    'noche': (noche, 1440, False), 'familia_de_noche': (familia_de_noche, 1600, True), 'lampara': (lampara, 384, False),
    'loma_de_ari': (loma_de_ari, 1600, True),
    'sala_pastel': (sala_pastel, 1280, False), 'gigantes': (gigantes, 1440, True),
    'mirada': (mirada, 1280, False), 'parpados': (parpados, 1280, True), 'capsula': (capsula, 480, True),
    'verdes': (verdes, 1440, False), 'ventana': (ventana, 1280, True),
    'patio': (patio, 1440, False), 'patio_gente': (patio_gente, 1440, True), 'sombra': (sombra, 480, False), 'vela': (vela, 480, False), 'resplandor': (resplandor_suave, 480, False),
}


def foto(salida):
    """La comida del último domingo, como la tomó Clara: con los rostros del
    juego y la silla de más junto a la cabecera."""
    from PIL import Image, ImageDraw, ImageFilter
    R = os.path.join(AQUI, '..', '..', '..', 'assets', 'arte', 'retratos')
    r = random.Random(5)
    w, h = 1120, 720
    i = Image.new('RGBA', (w, h), (240, 222, 188, 255))
    fondo = Image.new('RGBA', (w, h), (0, 0, 0, 0)); d = ImageDraw.Draw(fondo)
    for _ in range(34):
        x, y, a, b = r.uniform(0, w), r.uniform(0, 420), r.uniform(60, 200), r.uniform(40, 130)
        d.ellipse((x - a, y - b, x + a, y + b), fill=r.choice([(214, 178, 128, 60), (196, 160, 170, 56), (170, 184, 160, 56), (244, 214, 150, 70)]))
    i.alpha_composite(fondo.filter(ImageFilter.GaussianBlur(26)))
    d = ImageDraw.Draw(i)
    d.rectangle((70, 60, 210, 230), fill=(250, 240, 206, 255)); d.line((140, 60, 140, 230), fill=(150, 112, 84, 255), width=8); d.rectangle((70, 60, 210, 230), outline=(150, 112, 84, 255), width=10)
    def pon(n, x, y, k):
        a = Image.open(f'{R}/retrato_{n}_web.png').convert('RGBA').crop((0, 0, 256, 320))
        a = a.crop(a.getbbox()); a = a.resize((round(a.width * k), round(a.height * k)), Image.LANCZOS)
        i.alpha_composite(a, (round(x - a.width / 2), round(y - a.height)))
    for n, x, y, k in [('kai', 300, 420, .62), ('joel', 430, 410, .66), ('orla', 560, 415, .62), ('vera', 690, 415, .62), ('arno', 830, 410, .64)]:
        pon(n, x, y, k)
    # La silla de más, junto a la cabecera: vacía.
    d.rounded_rectangle((196, 330, 296, 560), 14, fill=(150, 104, 74, 255))
    for y in (356, 404, 452):
        d.rounded_rectangle((210, y, 282, y + 26), 8, fill=(226, 200, 158, 255))
    for n, x, y, k in [('edda', 110, 560, .84), ('ilse', 400, 545, .74), ('clara', 620, 560, .80), ('ari', 850, 500, .74), ('narrador', 1010, 560, .84)]:
        pon(n, x, y, k)
    m_ = Image.new('RGBA', (w, h), (0, 0, 0, 0)); d = ImageDraw.Draw(m_)
    d.polygon([(0, 548), (w, 540), (w, h), (0, h)], fill=(236, 222, 200, 255)); d.line((0, 548, w, 540), fill=(196, 160, 130, 255), width=8)
    for x in range(-20, w, 74):
        d.line((x, 552, x - 40, h), fill=(210, 120, 104, 70), width=20)
    for x in (110, 246, 400, 620, 850, 1010):
        d.ellipse((x - 54, 596, x + 54, 632), fill=(252, 247, 236, 255), outline=(150, 160, 186, 255), width=5)
        if x != 246:
            d.ellipse((x - 30, 602, x + 30, 624), fill=r.choice([(206, 140, 84, 255), (160, 170, 96, 255), (214, 170, 96, 255)]))
    d.ellipse((480, 636, 570, 672), fill=(196, 98, 63, 255)); d.rectangle((730, 560, 754, 624), fill=(111, 138, 166, 255))
    i.alpha_composite(m_.filter(ImageFilter.GaussianBlur(1.4)))
    # Se aclara hacia los bordes, como una acuarela que no llega al canto.
    v = Image.new('L', (w, h)); ImageDraw.Draw(v).rounded_rectangle((26, 26, w - 26, h - 26), 60, fill=255)
    papel = Image.new('RGBA', (w, h), (251, 246, 236, 255)); papel.paste(i, (0, 0), v.filter(ImageFilter.GaussianBlur(20)))
    marco = Image.new('RGBA', (w + 80, h + 80), (0, 0, 0, 0)); d = ImageDraw.Draw(marco)
    d.rounded_rectangle((18, 22, w + 72, h + 74), 12, fill=(80, 60, 100, 90)); marco = marco.filter(ImageFilter.GaussianBlur(9))
    ImageDraw.Draw(marco).rounded_rectangle((10, 10, w + 62, h + 62), 8, fill=(253, 249, 240, 255)); marco.alpha_composite(papel, (36, 36))
    marco.resize((960, round(960 * (h + 80) / (w + 80))), Image.LANCZOS).save(f'{salida}/foto.png')


def recorta(png, caja):
    """Lo pequeño, sin el papel que le sobra. `caja`, en partes de la lámina."""
    from PIL import Image
    i = Image.open(png); w, h = i.size
    i.crop(tuple(round(v * (w if n % 2 == 0 else h)) for n, v in enumerate(caja))).save(png)


# Lo pequeño se pinta grande y se guarda recortado: x0, y0, x1, y1.
RECORTES = {'arbolito': (.25, .02, .75, .96), 'manecilla': (.475, .06, .525, 1.04), 'anillo': (.1875, 0, .8125, 1), 'lampara': (.25, .1, .75, .9), 'capsula': (.08, .2, .92, 1), 'reloj': (.1875, 0, .8125, 1), 'vela': (.4, .1, .6, 1), 'resplandor': (.1875, 0, .8125, 1)}
# Para que lo recortado conserve el detalle, se pinta a más tamaño.
AMPLIA = {'arbolito': 2, 'manecilla': 2, 'anillo': 1.4, 'lampara': 1.6, 'capsula': 1.2, 'reloj': 1}


def main():
    trabajo, salida, solo = sys.argv[1], sys.argv[2], sys.argv[3:]
    os.makedirs(trabajo, exist_ok=True); os.makedirs(salida, exist_ok=True)
    cola = []
    for n, (f, ancho, papel) in LAMINAS.items():
        if solo and n not in solo:
            continue
        cuerpo, defs = f()
        ancho = round(ancho * AMPLIA.get(n, 1))
        ruta = f'{trabajo}/{n}.svg'
        open(ruta, 'w').write(svg(W, H, cuerpo, defs=defs))
        cola.append((n, ruta, f'{salida}/{n}.png', ancho, papel))
    if not solo or 'foto' in solo:
        foto(salida)

    def pintar(c):
        n, ruta, png, ancho, papel = c
        subprocess.run(['node', f'{PORTADA}/render.js', ruta, png, str(ancho), str(ancho * H // W)], check=True)
        if papel:
            po.sobre_papel(png)
        if n in RECORTES:
            recorta(png, RECORTES[n])
        print(png, flush=True)
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(pintar, cola))
    if shutil.which('pngquant'):
        for png in [c[2] for c in cola] + ([f'{salida}/foto.png'] if not solo or 'foto' in solo else []):
            subprocess.run(['pngquant', '--force', '--skip-if-larger', '--quality', '70-98', '--speed', '1', '--output', png, png])


if __name__ == '__main__':
    main()
