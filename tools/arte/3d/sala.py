"""Lámina de referencia del 3D pastel (#70): la sala completa vista desde la mesa (la escala del Valle).
Público sentado con el cuerpo de persona-árbol (t=0 persona, t=1 árbol), sillas, ventanas con franjas de sol,
mesa con la hoja del Valle en primer plano y el narrador a escala humana como referencia aparte.
Uso: python3 sala.py [sala|arbol]   ->  /tmp/sala.png, /tmp/persona_arbol.png
"""
import bpy, math, random, sys
from mathutils import Vector
from lib3d import *

ROPA = ['#c9a6c8', '#9fc3d6', '#e7c08f', '#b7cfa4', '#e9a99b', '#a9b4dc', '#d8c3a0', '#8fb8b0', '#e3d38a', '#c7b2e0']
PIELES = ['#f0c6a4', '#d9a582', '#b98563', '#8d5d43', '#f3d2b8', '#c99470']
PELOS = ['#4a3020', '#7a5236', '#2e2420', '#b88a5a', '#d9c39a', '#8a8a8a', '#5e3e28']
PANT = ['#7d96bb', '#6f7f99', '#9a8a74', '#5f6f7f', '#8a9a7a', '#a58b8b']
CORTEZA = '#9b7b62'; HOJA = '#9cc49a'; HOJA2 = '#bcd7a2'

def mezcla(a, b, t): return mixh(a, b, max(0.0, min(1.0, t)))

def persona(nombre, loc, rot, rnd, t=0.0, sentado=True):
    """t = cuánto se ve como árbol (0 persona, 1 árbol). Las piernas se funden en tronco, el torso y la
    cabeza se vuelven copa; el color pasa de ropa a corteza y hoja. Misma malla de huesos en los dos extremos."""
    ropa = rnd.choice(ROPA); pant = rnd.choice(PANT); pi = rnd.choice(PIELES); pe = rnd.choice(PELOS)
    h = rnd.uniform(0.95, 1.06)
    L = lambda a, b: a + (b - a) * t
    # huesos (persona sentada) -> (árbol)
    yb = 0.0
    nodos = [
        (0, yb, 0.47 * h, L(0.15, 0.1), L(0.11, 0.1)),                         # 0 pelvis
        (0, yb + 0.02, 0.72 * h, L(0.13, 0.09), L(0.1, 0.09)),                 # 1 cintura
        (0, yb + 0.03, 0.95 * h, L(0.16, 0.12), L(0.11, 0.12)),                # 2 pecho
        (0, yb + 0.03, 1.08 * h, L(0.07, 0.1), L(0.06, 0.1)),                  # 3 cuello
        (L(-0.19, -0.2), yb + 0.03, L(1.0, 1.12) * h, L(0.05, 0.09), L(0.05, 0.09)),   # 4 hombro i
        (L(-0.22, -0.34), L(yb - 0.05, 0), L(0.76, 1.3) * h, L(0.042, 0.05), L(0.042, 0.05)),  # 5 codo i -> rama
        (L(-0.1, -0.42), L(yb - 0.22, 0), L(0.62, 1.5) * h, L(0.035, 0.03), L(0.03, 0.03)),   # 6 mano i
        (L(0.19, 0.2), yb + 0.03, L(1.0, 1.12) * h, L(0.05, 0.09), L(0.05, 0.09)),
        (L(0.22, 0.32), L(yb - 0.05, 0), L(0.76, 1.34) * h, L(0.042, 0.05), L(0.042, 0.05)),
        (L(0.1, 0.44), L(yb - 0.22, 0), L(0.62, 1.48) * h, L(0.035, 0.03), L(0.03, 0.03)),
        (L(-0.1, -0.03), yb - 0.02, 0.45 * h, L(0.085, 0.1), L(0.085, 0.1)),  # 10 cadera i
        (L(-0.11, -0.04), L(yb - 0.42, 0), L(0.46, 0.25), L(0.065, 0.11), L(0.065, 0.11)),  # 11 rodilla i -> tronco
        (L(-0.11, -0.06), L(yb - 0.46, 0), 0.05, L(0.05, 0.14), L(0.05, 0.14)),  # 12 tobillo i -> raíz
        (L(0.1, 0.03), yb - 0.02, 0.45 * h, L(0.085, 0.1), L(0.085, 0.1)),
        (L(0.11, 0.04), L(yb - 0.42, 0), L(0.46, 0.25), L(0.065, 0.11), L(0.065, 0.11)),
        (L(0.11, 0.06), L(yb - 0.46, 0), 0.05, L(0.05, 0.14), L(0.05, 0.14)),
    ]
    if not sentado:
        for i in (11, 14): nodos[i] = (nodos[i][0], 0, 0.25 * h, *nodos[i][3:])
        for i in (12, 15): nodos[i] = (nodos[i][0], 0, 0.05, *nodos[i][3:])
    col_ropa = mezcla(ropa, CORTEZA, t * 1.4); col_pant = mezcla(pant, CORTEZA, t * 1.2)
    m_top = toon(f'{nombre}_ropa', col_ropa, [(col_pant, [('z', '<', 0.55 * h)])])
    m_brazo = toon(f'{nombre}_brazo', col_ropa)
    m_pierna = toon(f'{nombre}_pierna', col_pant)
    objs = [carne(f'{nombre}_torso', nodos, [(0, 1), (1, 2), (2, 3), (3, 4), (3, 7), (0, 10), (0, 13)], [m_top]),
            carne(f'{nombre}_bi', nodos, [(4, 5), (5, 6)], [m_brazo]), carne(f'{nombre}_bd', nodos, [(7, 8), (8, 9)], [m_brazo]),
            carne(f'{nombre}_pi', nodos, [(10, 11), (11, 12)], [m_pierna]), carne(f'{nombre}_pd', nodos, [(13, 14), (14, 15)], [m_pierna])]
    # cabeza y manos
    hc = Vector((0, yb + 0.02, 1.22 * h))
    m_piel = toon(f'{nombre}_piel', mezcla(pi, HOJA, t * 1.5))
    m_pelo = toon(f'{nombre}_pelo', mezcla(pe, HOJA2, t * 1.3))
    if t < 0.5:
        objs += cabeza(nombre, hc, mezcla(pi, HOJA, t * 1.5), mezcla(pe, HOJA2, t * 1.3), rnd,
                       ojo=rnd.choice(['#4a3424', '#3b4a5a', '#5a4a2a']), estilo=rnd.choice(['corto', 'corto', 'medio', 'largo', 'recogido']),
                       ancho=rnd.uniform(0.93, 1.08), largo=rnd.uniform(0.96, 1.05), mandibula=rnd.uniform(0.22, 0.36), nariz=rnd.uniform(0.85, 1.2))
    else:
        objs.append(esfera(f'{nombre}_cab', hc, 0.1, m_piel, esc=(L(0.95, 1.6), L(1.05, 1.6), L(1.22, 1.4))))
        objs.append(esfera(f'{nombre}_pelo', hc + Vector((0, 0.025, L(0.04, 0.08))), 0.11, m_pelo, esc=(L(1.0, 2.6), L(1.08, 2.4), L(1.12, 1.9))))
    if t < 0.5:
        for s, i in ((-1, 6), (1, 9)):
            objs.append(esfera(f'{nombre}_mano', Vector(nodos[i][:3]) + Vector((0, -0.04, -0.01)), 0.045, m_piel, esc=(0.7, 1.1, 0.5)))
        # sin rasgos: en mancha suelta la cara es una mancha de piel (como el storyboard)
    else:   # copa: masas de hoja alrededor de cabeza y brazos
        for k in range(int(6 * t)):
            a = rnd.uniform(0, 2 * math.pi); r = rnd.uniform(0.15, 0.35)
            objs.append(esfera('hoja', hc + Vector((math.cos(a) * r, math.sin(a) * r * 0.6, rnd.uniform(-0.05, 0.25))),
                               rnd.uniform(0.12, 0.2), toon(f'{nombre}_hoja{k%2}', [HOJA, HOJA2][k % 2])))
    raiz = bpy.data.objects.new(nombre, None); link(raiz)
    for o in objs: o.parent = raiz
    raiz.location = loc; raiz.rotation_euler = (0, 0, rot)
    return raiz

def silla(loc, rot, mat, mat2):
    s = []
    s.append(caja('asiento', (0, -0.02, 0.44), (0.46, 0.44, 0.05), mat, 0.015))
    s.append(caja('respaldo', (0, 0.2, 0.72), (0.46, 0.05, 0.5), mat, 0.015))
    for x in (-0.2, 0.2):
        for y in (-0.2, 0.18):
            s.append(cilindro('pata', (x, y, 0.21), 0.016, 0.42, mat2, seg=8))
    r = bpy.data.objects.new('silla', None); link(r)
    for o in s: o.parent = r
    r.location = loc; r.rotation_euler = (0, 0, rot); return r

def sala():
    import lib3d; lib3d.RES_CARNE = 0.014
    escena(1920, 1080, linea=0)
    rnd = random.Random(29)
    suelo = toon('suelo', '#d9b893'); pared = toon('pared', '#f1e3cc'); zocalo = toon('zocalo', '#c9a98a')
    techo = toon('techo', '#efe6d8'); viga = toon('viga', '#c4a284')
    m_silla = toon('silla', '#a9c4b0'); m_pata = toon('pata', '#8b7a6a'); mesa = toon('mesa', '#cfa577')
    # habitación: 14 x 18 m, 5 m de alto; la mesa del conferenciante en y=0, el público hacia +y
    caja('suelo', (0, 7, -0.05), (14, 18, 0.1), suelo)
    caja('techo', (0, 7, 5.05), (14, 18, 0.1), techo)
    caja('fondo', (0, 16.05, 2.5), (14, 0.1, 5), pared)
    caja('zocalo_fondo', (0, 15.98, 0.5), (14, 0.06, 1.0), zocalo)
    # pared derecha con ventanas altas: el sol entra en franjas
    for i, y0 in enumerate(range(-2, 16, 3)):
        caja('pared_d', (7.05, y0 + 0.5, 2.5), (0.1, 1.0, 5), pared)          # machón
        caja('pared_d_baja', (7.05, y0 + 2.0, 0.6), (0.1, 2.0, 1.2), pared)   # antepecho
        caja('pared_d_alta', (7.05, y0 + 2.0, 4.6), (0.1, 2.0, 0.8), pared)   # dintel
        caja('marco', (7.0, y0 + 2.0, 2.6), (0.06, 0.06, 2.8), viga)         # parteluz
    caja('pared_i', (-7.05, 7, 2.5), (0.1, 18, 5), pared)
    caja('zocalo_i', (-6.98, 7, 0.5), (0.06, 18, 1.0), zocalo)
    for y in range(-1, 16, 3):
        caja('viga', (0, y, 4.85), (14, 0.25, 0.3), viga)
    # público: 7 filas en arco suave, algunos asientos vacíos
    for f in range(7):
        y = 2.4 + f * 1.05
        n = 10
        for k in range(n):
            x = (k - (n - 1) / 2) * 0.62
            yy = y + 0.04 * x * x
            rot = -math.atan2(x, 1.0 + yy) * 0.7     # todos miran a la mesa
            silla((x, yy, 0), rot, m_silla, m_pata)
            if rnd.random() < 0.78:
                persona(f'p{f}_{k}', (x, yy - 0.02, 0), rot + rnd.uniform(-0.15, 0.15), rnd, t=0.0)
    # mesa del conferenciante (el Valle vive encima)
    caja('mesa', (0, -0.6, 0.76), (2.4, 1.0, 0.05), mesa, 0.01)
    for x in (-1.1, 1.1):
        for y in (-1.0, -0.2):
            caja('pata_mesa', (x, y, 0.37), (0.06, 0.06, 0.74), mesa)
    caja('hoja_valle', (0.15, -0.55, 0.787), (0.6, 0.42, 0.004), toon('papel', '#f7efdf'))
    # el Valle: casitas diminutas sobre la hoja (escala del Valle, un millón de veces más rápido)
    vr = random.Random(3)
    for i in range(26):
        c = (0.15 + vr.uniform(-0.26, 0.26), -0.55 + vr.uniform(-0.17, 0.17), 0.792)
        caja('casa', c, (0.012, 0.01, 0.008), toon(f'casa{i%4}', ['#c98a7a', '#8fa6c9', '#b7a46a', '#9cb48e'][i % 4]))
    # luz: sol bajo entrando por las ventanas de la derecha (tarde)
    sol((-0.75, 0.3, -0.16), 3.4)
    relleno(0.5)
    camara((0.1, -0.98, 0.83), (0.0, 6.0, 1.25), lente=22)
    render('/tmp/sala.png')

def caras():
    escena(1800, 640, linea=0)
    caja('suelo', (0, 0, -0.05), (12, 4, 0.1), toon('suelo', '#d9b893'))
    for i in range(5):
        persona(f'c{i}', (-1.2 + i * 0.6, 0, 0), 0.0, random.Random(40 + i), t=0.0)
    sol((-0.5, 0.6, -0.55), 3.2); relleno(0.5)
    camara((0, -6, 1.2), (0, 0, 1.18), orto=3.2)
    render('/tmp/caras.png')

def arbol():
    escena(1800, 700, linea=0)
    rnd = random.Random(7)
    caja('suelo', (0, 0, -0.05), (12, 4, 0.1), toon('suelo', '#d9b893'))
    m_silla = toon('silla', '#a9c4b0'); m_pata = toon('pata', '#8b7a6a')
    for i, t in enumerate((0.0, 0.33, 0.66, 1.0)):
        x = -2.25 + i * 1.5
        silla((x, 0, 0), 0, m_silla, m_pata)
        persona(f'pa{i}', (x, -0.02, 0), 0, random.Random(11), t=t)
    sol((-0.5, 0.6, -0.7), 3.4); relleno(0.35)
    camara((0, -7, 1.2), (0, 0, 0.85), orto=6.2)
    render('/tmp/persona_arbol.png')

if __name__ == '__main__':
    {'sala': sala, 'arbol': arbol, 'caras': caras}[sys.argv[-1] if sys.argv[-1] in ('sala', 'arbol', 'caras') else 'sala']()
