"""Piezas 3D de las cámaras (#70), en tonos planos para el cel shading pastel del juego y en lámina de mancha suelta.
Regla de las primeras cámaras: nada humano legible. Solo corteza, bandas y superficies; la piel no aparece.

  hueco_del_grande (círculo 0, natural): el tronco que respira. Pared de corteza curva con bandas de color que suben
      y bajan, el cordel atado con nudos a las alturas de los registros, estacas, el terreno sembrado.
  terraza_alta (círculo 1, natural): desde la terraza de Joel, lejos, una superficie enorme baja pegada a una
      extremidad (corteza con bandas), se apoya y se levanta. El captador en su trípode y las cuerdas de las rutas.

Uso: python3 camaras3d.py <id> <carpeta> [--con-figura]
Sale: <id>_lamina.png (mancha suelta; terraza_alta da tres, una por mirada) y <id>_<pieza>.glb por pieza.
"""
import sys, os, math, random
import bpy
from mathutils import Vector
from lib3d import *
from mancha import mancha
from grietas import cuerda

M = {}
def m(n, c, luz_f=0.5):
    if n not in M: M[n] = toon('c_' + n, c, luz_f=luz_f)
    return M[n]

def anillo_corteza(c, r, z0, z1, mat, n=40, rnd=None, prof=0.35, a0=-math.pi * 0.95, a1=-math.pi * 0.05):
    """vetas verticales de corteza alrededor de un tronco (solo en la mitad que se ve)"""
    objs = []
    for i in range(n):
        a = a0 + (a1 - a0) * i / (n - 1) + (rnd.uniform(-0.02, 0.02) if rnd else 0)
        h = (z1 - z0) * (rnd.uniform(0.55, 1.0) if rnd else 1)
        zc = z0 + h / 2 + (rnd.uniform(0, z1 - z0 - h) if rnd else 0)
        p = Vector((c[0] + math.cos(a) * r, c[1] + math.sin(a) * r, zc))
        o = caja('veta', p, (prof, rnd.uniform(0.35, 0.8) if rnd else 0.5, h), mat, 0.12, rot=(0, 0, a))
        objs.append(o)
    return objs

def hueco_del_grande(out, figura):
    escena(1920, 1080, linea=0)
    rnd = random.Random(30)
    piezas = dict(tronco=[], bandas=[], suelo=[], cordel=[], brotes=[])
    C = (8.0, 48.0); R = 40.0
    corteza = m('corteza', '#a58a74', 0.2); corteza2 = m('corteza2', '#977b67', 0.12)
    t = cilindro('tronco', (C[0], C[1], 40), R, 80, corteza, seg=160); piezas['tronco'].append(t)
    piezas['tronco'] += anillo_corteza(C, R + 0.05, 0, 60, corteza2, n=110, rnd=rnd, prof=0.18, a0=-math.pi / 2 - 0.75, a1=-math.pi / 2 + 0.75)
    # otros troncos lejos, pálidos, para la escala
    for x, y, r in ((70, 170, 22), (-75, 150, 18), (20, 260, 26)):
        piezas['tronco'].append(cilindro('tronco_lejos', (x, y, 40), r, 80, m('lejos', '#d8cec2', 0.3), seg=64))
        for i in range(3):
            piezas['tronco'].append(cilindro('banda_lejos', (x, y, 8 + i * 9), r + 0.2, 2.0, m(f'banda_lejos{i}', ['#dcd2e4', '#d3e0ea', '#ece0cc'][i], 0.3), seg=64))
    # pliegues del pie, como raíces anchas (no dedos): lomos bajos que se abren al suelo
    for k in range(7):
        a = -math.pi / 2 - 0.3 + k * 0.1 + rnd.uniform(-0.01, 0.01)
        p = Vector((C[0] + math.cos(a) * (R + 0.6), C[1] + math.sin(a) * (R + 0.6), 0.4))
        piezas['tronco'].append(esfera('lomo', p, 1.2, corteza, esc=(1.0, 2.4, 0.5)))
        piezas['tronco'][-1].rotation_euler = (0, 0, a)
    # bandas de color: anillos un poco más anchos que el tronco; respiran (suben y bajan) en el juego
    cols = ['#c7b3d6', '#a9c3d9', '#e2c79e', '#b5cfae', '#d9a9a0']
    z = 3.2
    for i in range(9):
        h = rnd.uniform(1.0, 2.2)
        b = cilindro(f'banda_{i}', (C[0], C[1], z + h / 2), R + 0.25, h, m(f'banda_{i}', cols[i % len(cols)]), seg=96)
        piezas['bandas'].append(b); z += h + rnd.uniform(1.6, 3.4)
    # suelo: el terreno base del árbol, sembrado
    piezas['suelo'].append(caja('suelo', (0, 10, -0.5), (90, 70, 1), m('tierra', '#c9b08e'), 0.2))
    for k in range(9):
        x = -14 + k * 3.1
        piezas['suelo'].append(caja('surco', (x, -4, 0.02), (0.6, 22, 0.12), m('surco', '#a8906c'), 0.05, rot=(0, 0, 0.08)))
        for j in range(6):
            piezas['brotes'].append(esfera('brote', (x + rnd.uniform(-0.2, 0.2), -12 + j * 3.4 + rnd.uniform(-0.5, 0.5), 0.18),
                                           rnd.uniform(0.06, 0.1), m('brote', '#9cbf86'), esc=(1, 1, 1.8)))
    # el cordel del narrador atado al tronco: estacas en el suelo y nudos a las alturas de los registros
    XC = 0.0; yf = C[1] - math.sqrt(R * R - (XC - C[0]) ** 2) - 0.15
    canamo = m('canamo', '#d9b26a')
    piezas['cordel'] += cuerda((XC, yf, 0.0), (XC, yf, 6.8), comba=0.0, r=0.035, mat=canamo)
    for zz in (0.9, 1.7, 2.9, 4.4, 6.2):
        piezas['cordel'].append(esfera('nudo', (XC, yf - 0.03, zz), 0.11, m('nudo', '#b98c46')))
        piezas['cordel'].append(caja('clavija', (XC + 0.15, yf - 0.05, zz), (0.35, 0.08, 0.06), m('clavija', '#7a5a44'), 0.01))
    for x in (XC - 1.2, XC + 1.4):
        piezas['cordel'].append(cilindro('estaca', (x, yf - 0.9, 0.35), 0.07, 0.8, m('clavija', '#7a5a44')))
        piezas['cordel'] += cuerda((x, yf - 0.9, 0.7), (XC, yf, 1.6), comba=0.15, r=0.025, mat=canamo)
    if figura:
        import narrador3d
        narrador3d.narrador(loc=(XC - 1.6, yf - 2.2, 0), rotz=math.pi * 0.1)
    sol((0.35, 0.55, -0.55), 3.2); relleno(0.55)
    camara((-5.0, -9.0, 1.6), (1.5, 8.0, 5.2), lente=24)
    r = f'{out}/hueco_del_grande_lamina.png'; render(r); mancha(r, r, 1.0, semilla=31)
    for k, v in piezas.items():
        a_gltf(v, f'{out}/hueco_del_grande_{k}.glb')

def tela(nombre, c, w, d, mat, rnd):
    """superficie enorme y blanda que cae sobre la punta de la extremidad: una cúpula baja en el centro y bordes
    que cuelgan con pliegues irregulares. Sin lóbulos repetidos (que no se lea nada parecido a dedos)."""
    n = 48; vs = []; fs = []
    fase = [rnd.uniform(0, 6.28) for _ in range(3)]
    for i in range(n + 1):
        for j in range(n + 1):
            u, v = i / n - 0.5, j / n - 0.5
            r = math.hypot(u, v); a = math.atan2(v, u)
            pl = (0.9 * math.sin(a * 5 + fase[0]) + 0.6 * math.sin(a * 9 + fase[1]) + 0.4 * math.sin(a * 13 + fase[2])) * r * 2.2
            z = 5.0 * math.exp(-(r / 0.16) ** 2) - 16 * r * r + pl
            vs.append((c[0] + u * w, c[1] + v * d, c[2] + z))
    for i in range(n):
        for j in range(n):
            q = i * (n + 1) + j; fs.append([q, q + n + 1, q + n + 2, q + 1])
    o = malla(nombre, vs, fs, mat)
    sm = o.modifiers.new('grosor', 'SOLIDIFY'); sm.thickness = 0.3
    return o

def terraza_alta(out, figura):
    rnd = random.Random(40)
    instantes = [(0, 30.0), (1, 12.0), (2, -6.5)]   # tres miradas: lejos arriba, bajando, apoyada en la llanura
    for k, zt in instantes:
        escena(1920, 1080, linea=0); M.clear()
        piezas = dict(terraza=[], rutas=[], captador=[], superficie=[], extremidad=[], lejos=[])
        roca = m('roca', '#b4ada2'); roca2 = m('roca2', '#8f97a3'); canamo = m('canamo', '#d9b26a'); madera = m('madera', '#a08060')
        # la terraza de Joel en primer plano, al borde de la grieta
        piezas['terraza'].append(caja('terraza', (0, -2, -0.6), (14, 9, 1.2), roca, 0.35))
        piezas['terraza'].append(caja('borde', (0, 2.3, -0.4), (14, 0.9, 0.9), roca2, 0.3))
        for i in range(8):
            piezas['terraza'].append(esfera('guijarro', (rnd.uniform(-6, 6), rnd.uniform(-5, 1.5), 0.05), rnd.uniform(0.2, 0.45), roca2, esc=(1.3, 1, 0.6)))
        # el captador: trípode, tubo de latón y copa, mirando a lo lejos
        for a in (0, 2.1, 4.2):
            piezas['captador'].append(cilindro('pie_tripode', (1.5 + 0.35 * math.cos(a), -0.6 + 0.35 * math.sin(a), 0.6), 0.03, 1.3, madera,
                                               rot=(0.25 * math.sin(a), -0.25 * math.cos(a), 0)))
        piezas['captador'].append(cilindro('tubo', (1.5, -0.35, 1.35), 0.08, 0.8, m('laton', '#d9a84e'), rot=(1.35, 0, 0)))
        piezas['captador'].append(esfera('copa', (1.5, 0.1, 1.45), 0.22, m('metal', '#c4c9d0'), esc=(1, 0.5, 1)))
        # las rutas de Joel: postes al borde y cuerdas que se van hacia lo lejos (más rutas que gente)
        for i, x in enumerate((-5.5, -3.2, -1.0, 3.6, 5.8)):
            piezas['rutas'].append(cilindro('poste', (x, 2.2, 0.6), 0.09, 1.4, madera))
            piezas['rutas'].append(caja('marca', (x, 2.1, 1.15), (0.28, 0.05, 0.18), m(f'marca_{i % 3}', ['#d4574a', '#7fb3d8', '#e2b456'][i % 3]), 0.01))
            piezas['rutas'] += cuerda((x, 2.2, 1.2), (x * 3.5 + rnd.uniform(-4, 4), 60, rnd.uniform(-3, 4)), comba=1.5, r=0.03, mat=canamo)
        # lejos: otras terrazas y la llanura de vetas, en tonos fríos y lavados
        for i in range(7):
            piezas['lejos'].append(caja('terraza_lejos', (rnd.uniform(-60, 60), rnd.uniform(50, 90), rnd.uniform(-8, 2)),
                                        (rnd.uniform(10, 25), 6, 1.5), m('lejos', '#c5c9d3'), 0.4))
        piezas['lejos'].append(caja('llanura', (0, 600, -12), (3000, 3000, 2), m('llanura', '#d7cdbb'), 0.5))
        for i in range(14):
            piezas['lejos'].append(caja('veta_llanura', (rnd.uniform(-150, 150), rnd.uniform(60, 190), -10.9), (rnd.uniform(30, 90), 0.8, 0.1),
                                        m('veta_l', '#c4b79f'), rot=(0, 0, rnd.uniform(-0.1, 0.1))))
        # la extremidad: un tronco ladeado que baja de arriba, con bandas; nada de dedos ni piel
        cx, cy = -6.0, 95.0
        eje = Vector((math.sin(-0.25), 0, math.cos(-0.25))); centro = Vector((cx - 10, cy, zt + 44))
        ext = cilindro('extremidad', centro, 7.5, 80, m('corteza_e', '#9c8574', 0.15), rot=(0, -0.25, 0), seg=48)
        piezas['extremidad'].append(ext)
        pie = centro - 40 * eje
        for i in range(4):
            piezas['extremidad'].append(cilindro(f'banda_e{i}', pie + (12 + i * 9) * eje,
                                                 7.8, 2.6, m(f'banda_e{i}', ['#c7b3d6', '#a9c3d9', '#e2c79e', '#b5cfae'][i]), rot=(0, -0.25, 0), seg=48))
        # la superficie enorme pegada al extremo: cubre el final de la extremidad por completo
        piezas['superficie'].append(tela('superficie', (cx, cy, zt + 2), 64, 46, m('superficie', '#b9c4dc'), random.Random(44)))
        if figura and k == 0:
            import narrador3d
            narrador3d.narrador(loc=(-1.0, -1.5, 0.0), rotz=math.pi * 0.95)
        sol((0.3, 0.6, -0.6), 3.2); relleno(0.55)
        cam_ = camara((0.0, -10.5, 3.0), (-2.0, 60, 10.0), lente=22); cam_.data.clip_end = 6000
        r = f'{out}/terraza_alta_lamina_{k + 1}.png'; render(r); mancha(r, r, 1.0, semilla=41)
        if k == 0:
            for nom in ('terraza', 'rutas', 'captador', 'lejos', 'extremidad', 'superficie'):
                a_gltf(piezas[nom], f'{out}/terraza_alta_{nom}.glb')

LX = [-8.0, -4.0, 0.0, 4.0, 8.0]   # las cinco lumbreras, como en la demo «La mano ocre»

def mano_plana(nombre, c, s, mat, plano_xy=True, rot=0.0):
    """mano de ocre estampada (de la gente del Valle): palma y cinco dedos planos en abanico"""
    objs = []
    def pieza(n, dx, dy, r, esc, ang):
        if plano_xy:
            x = dx * math.cos(rot) - dy * math.sin(rot); y = dx * math.sin(rot) + dy * math.cos(rot)
            o = esfera(n, (c[0] + x, c[1] + y, c[2]), r, mat, esc=(esc[0], esc[1], 0.04)); o.rotation_euler = (0, 0, ang + rot)
        else:
            x = dx * math.cos(rot) - dy * math.sin(rot); z = dx * math.sin(rot) + dy * math.cos(rot)
            o = esfera(n, (c[0] + x, c[1], c[2] + z), r, mat, esc=(esc[0], 0.04, esc[1])); o.rotation_euler = (0, -(ang + rot), 0)
        objs.append(o)
    pieza(nombre + '_palma', 0, 0, 0.34 * s, (0.9, 1.0), 0)
    for f in range(5):
        an = (f - 2) * 0.36
        largo = [0.62, 0.9, 1.0, 0.92, 0.72][f]
        dx = math.sin(an) * 0.52 * s; dy = math.cos(an) * 0.52 * s + (-0.12 * s if f in (0, 4) else 0)
        pieza(nombre + f'_dedo{f}', dx, dy, 0.24 * s * largo, (0.36, 1.0), -an)
    return objs

def mano_ocre(out, figura):
    """La cámara de la mano ocre (círculo 1, natural): la sala baja de las galerías con cinco lumbreras en la bóveda.
    Solo una se abre a la vez; la columna de luz cruza la sala en lo que dura una vela. Junto a la primera y la
    última, manos ocre en el suelo. Nada humano legible: las manos son estampas de la gente del Valle."""
    rnd = random.Random(52)
    estados = [(0, 0), (1, 2), (2, None)]   # lámina: qué lumbrera está abierta (None: a oscuras, con la vela)
    for k, abierta in estados:
        escena(1920, 1080, linea=0); M.clear()
        piezas = dict(sala=[], lumbreras=[], tapas=[], haces=[], placas=[], manos_ocre=[], escritura=[], vela=[], salida=[])
        suelo = m('suelo', '#b8a88e'); pared = m('pared', '#c4b296'); techo = m('techo', '#8f8272'); lado = m('lado', '#a89a86')
        madera = m('madera', '#b08a5a'); ocre = plano('c_ocre', '#d8843a'); ocre_p = plano('c_ocre_pared', '#c9772e')
        S = piezas['sala']
        S.append(caja('suelo', (0, -1.0, -0.3), (26, 12, 0.6), suelo, 0.05))
        S.append(caja('pared_fondo', (0, 4.4, 3.2), (26, 0.4, 8.0), pared, 0.05))
        for sx in (-1, 1):
            S.append(caja('pared_lado', (sx * 12.6, 0.7, 3.2), (1.2, 7.0, 8.0), lado, 0.1))
        # bóveda con cinco huecos de 2,3 m: tiras delante y detrás, y tramos entre huecos
        S.append(caja('techo_frente', (0, -1.975, 6.9), (26, 1.65, 0.7), techo, 0.05))
        S.append(caja('techo_fondo', (0, 2.675, 6.9), (26, 3.05, 0.7), techo, 0.05))
        bordes = [-13.0] + sum([[x - 1.15, x + 1.15] for x in LX], []) + [13.0]
        for a, b in zip(bordes[0::2], bordes[1::2]):
            S.append(caja('techo_tramo', ((a + b) / 2, 0, 6.9), (b - a, 2.3, 0.7), techo, 0.02))
        for i in range(14):   # piedras sueltas y bultos del suelo, para que no sea un plano
            S.append(esfera('piedra', (rnd.uniform(-12, 12), rnd.uniform(-5.5, 3.5), 0.02), rnd.uniform(0.15, 0.35), m('piedra', '#a69e92'), esc=(1.4, 1.1, 0.45)))
        for i, x in enumerate(LX):
            L = piezas['lumbreras']
            for dx, dy, w, d in ((-1.25, 0, 0.2, 2.7), (1.25, 0, 0.2, 2.7), (0, -1.25, 2.7, 0.2), (0, 1.25, 2.7, 0.2)):
                L.append(caja(f'marco_{i}', (x + dx, dy, 6.5), (w, d, 0.24), m('marco', '#9a8c78'), 0.03))
            L.append(cilindro(f'poste_{i}', (x, -1.6, 0.65), 0.08, 1.3, madera))
            L.append(esfera(f'perilla_{i}', (x, -1.6, 1.4), 0.2, m('perilla', '#d8ccba')))
            L += cuerda((x, -1.6, 1.4), (x, -0.3, 6.4), comba=0.05, r=0.025, mat=m('cuerda', '#c9a060'))
            abierta_i = (abierta == i)
            piezas['tapas'].append(caja(f'tapa_{i}', (x + (2.45 if abierta_i else 0), 0, 6.44), (2.4, 2.4, 0.16), madera, 0.03))
            haz = caja(f'haz_{i}', (x, 0, 3.25), (2.1, 2.1, 6.5), plano(f'c_haz_{i}', '#fff3a8'), 0.0)
            piezas['haces'].append(haz)
            if not abierta_i and k < 2: haz.hide_render = True
            if k == 2: haz.hide_render = True
            piezas['placas'].append(cilindro(f'placa_{i}', (x, 0, 0.05), 1.15, 0.1, plano('c_placa_luz', '#fff3a8') if abierta_i else m('placa', '#8f8270')))
        # manos ocre del suelo junto a la primera y la última lumbrera: laten como señal en el juego
        piezas['manos_ocre'] += mano_plana('mano_suelo_0', (LX[0] - 1.9, -0.9, 0.03), 0.62, ocre, rot=0.2)
        piezas['manos_ocre'] += mano_plana('mano_suelo_4', (LX[4] + 1.9, -0.9, 0.03), 0.62, ocre, rot=-0.2)
        # la pared del fondo: estampas de manos y escritura de la gente del Valle
        piezas['escritura'] += mano_plana('mano_pared', (0.0, 4.18, 3.4), 0.9, ocre_p, plano_xy=False)
        for j in range(9):
            piezas['escritura'] += mano_plana(f'mano_pared{j}', (rnd.uniform(-11, 11), 4.18, rnd.uniform(1.6, 5.4)), rnd.uniform(0.35, 0.6), ocre_p, plano_xy=False, rot=rnd.uniform(-0.4, 0.4))
        for j in range(26):
            x0, z0 = rnd.uniform(-11.5, 11.5), rnd.uniform(1.2, 5.8)
            piezas['escritura'] += cuerda((x0, 4.17, z0), (x0 + 0.55, 4.17, z0 + rnd.uniform(-0.1, 0.1)), comba=-0.08, r=0.025, mat=plano('c_escritura', '#5a3a2a' if j % 4 else '#f0e0c8'))
        # la vela de Orla, junto a la salida
        V = piezas['vela']
        V.append(cilindro('plato', (-11.2, -3.0, 0.04), 0.32, 0.06, m('plato', '#c9b08a')))
        V.append(cilindro('cera', (-11.2, -3.0, 0.55), 0.17, 1.0, m('cera', '#fff6e0')))
        V.append(esfera('llama', (-11.2, -3.0, 1.18), 0.14, plano('c_llama', '#ffd23a'), esc=(0.8, 0.8, 1.4)))
        piezas['salida'].append(caja('_', (0, 0, -50), (0.01, 0.01, 0.01), techo))   # marcador vacío para no exportar nada si falta
        bpy.ops.mesh.primitive_torus_add(location=(-10, -4, 0.06), major_radius=0.85, minor_radius=0.09)
        t = bpy.context.object; t.data.materials.append(plano('c_aro', '#ffb7a0')); piezas['salida'] = [t]
        if figura and k == 0:
            import narrador3d
            narrador3d.narrador(loc=(-6.0, -2.4, 0.0), rotz=math.pi * 0.6)
        sol((0.3, 0.5, -0.7), 2.6 if k < 2 else 1.2); relleno(0.6 if k < 2 else 0.35)
        if k == 2:
            bpy.ops.object.light_add(type='POINT', location=(-11.2, -3.2, 1.6)); bpy.context.object.data.energy = 400; bpy.context.object.data.color = (1.0, 0.85, 0.6)
        cam_ = camara((0.0, -6.6, 2.9), (0.0, 4.0, 2.9), lente=13)
        r = f'{out}/mano_ocre_lamina_{k + 1}.png'; render(r); mancha(r, r, 1.0, semilla=53)
        if k == 0:
            for hz in piezas['haces']: hz.hide_render = False
            for nom, objs in piezas.items():
                a_gltf(objs, f'{out}/mano_ocre_{nom}.glb')

def reloj_pared(pref, c, r, piezas, nom_mat):
    """esfera de reloj con agujas sueltas (el juego las gira): devuelve nada, añade a piezas['relojes']"""
    piezas['relojes'].append(cilindro(f'{pref}_caja', c, r, 0.12, m('reloj_caja', '#b08a5a'), rot=(math.pi / 2, 0, 0)))
    piezas['relojes'].append(cilindro(f'{pref}_esfera', (c[0], c[1] - 0.07, c[2]), r * 0.86, 0.02, m('reloj_esfera', '#f4ead6'), rot=(math.pi / 2, 0, 0)))
    for h in range(12):
        a = h / 12 * 2 * math.pi
        piezas['relojes'].append(caja(f'{pref}_marca', (c[0] + math.sin(a) * r * 0.72, c[1] - 0.09, c[2] + math.cos(a) * r * 0.72), (0.03, 0.01, 0.07 if h % 3 else 0.12), plano('c_marca', '#3a2e28'), rot=(0, a, 0)))
    piezas['agujas'].append(caja(f'{pref}_aguja_hora', (c[0], c[1] - 0.1, c[2] + r * 0.22), (0.05, 0.01, r * 0.44), plano('c_aguja', '#3a2e28')))
    piezas['agujas'].append(caja(f'{pref}_aguja_minuto', (c[0] + r * 0.32, c[1] - 0.11, c[2]), (r * 0.64, 0.01, 0.035), plano('c_aguja', '#3a2e28')))


def escala_valle(c, giro=0.0):
    """Referencia de escala del Valle junto a un mueble (regla del tester 2): una tabla apoyada, un rollo de cordel y un
    cordel con nudos colgando. Así el mueble se lee del Valle, no de la sala."""
    x, y, z = c; o = []
    t = caja('tabla_escala', (x, y, z + 0.55), (0.28, 0.04, 1.1), m('tabla_e', '#b08a5a'), 0.01, rot=(0.25, 0, giro)); o.append(t)
    bpy.ops.mesh.primitive_torus_add(location=(x + 0.45, y - 0.1, z + 0.07), major_radius=0.2, minor_radius=0.06, major_segments=32, minor_segments=8)
    r = bpy.context.object; r.name = 'rollo_cordel'; r.data.materials.append(m('canamo', '#d9b26a')); o.append(r)
    o += cuerda((x + 0.45, y - 0.1, z + 0.12), (x + 0.75, y - 0.35, z + 0.02), comba=0.02, r=0.015, mat=m('canamo', '#d9b26a'))
    return o

def camara_del_laboratorio(out, figura):
    """La cámara del laboratorio (círculo 1, construida, factor 1): una cabina de acoplamiento en el laboratorio de Emil.
    Dentro y fuera, los gemelos: reloj, reacción y levadura. Se descartan cable, humedad y enchufe.
    Por dentro no se ve nada distinto: por eso hacen falta dos relojes. Todo es de la gente del Valle."""
    rnd = random.Random(61)
    escena(1920, 1080, linea=0); M.clear()
    piezas = dict(sala=[], cabina=[], puerta=[], mesas=[], relojes=[], agujas=[], reacciones=[], levaduras=[], masas=[], cable=[], higrometros=[], enchufe=[], escala=[])
    S = piezas['sala']
    S.append(caja('suelo', (0, -3, -0.1), (14, 16, 0.2), m('suelo_lab', '#d9c4a0'), 0.02))
    S.append(caja('pared_fondo', (0, 5.0, 2.0), (14, 0.2, 4.0), m('pared_lab', '#f0e2c6'), 0.02))
    S.append(caja('pared_izq', (-7.0, 0, 2.0), (0.2, 10, 4.0), m('pared_lab2', '#e6d4b4'), 0.02))
    S.append(caja('zocalo', (0, 4.85, 0.25), (14, 0.12, 0.5), m('zocalo', '#c49a6c'), 0.01))
    for x in (-3.5, 3.5):   # ventanas altas con luz pálida
        S.append(caja('ventana', (x, 4.88, 2.9), (1.8, 0.05, 1.1), plano('c_ventana', '#f6efd2')))
        S.append(caja('marco_v', (x, 4.86, 2.9), (2.0, 0.06, 1.3), m('marco_v', '#9a8a74'), 0.02))
    S.append(caja('estante', (-5.5, 4.6, 1.6), (2.4, 0.5, 0.06), m('madera_lab', '#b08a5a'), 0.01))
    for k in range(6):
        S.append(cilindro('frasco', (-6.4 + k * 0.36, 4.6, 1.78), 0.1, 0.3, m(f'frasco{k % 3}', ['#c7d9d3', '#e2d3b4', '#d6c7e0'][k % 3])))
    # la cabina: un cilindro de chapa con puerta, ojo de buey y remaches; dentro una repisa con el gemelo de dentro
    C = (2.6, 2.0); R = 1.7
    bpy.ops.mesh.primitive_cylinder_add(vertices=64, radius=R, depth=2.8, location=(C[0], C[1], 1.4))
    cab = bpy.context.object; cab.name = 'cabina'
    sol_ = cab.modifiers.new('grosor', 'SOLIDIFY'); sol_.thickness = 0.08
    bpy.ops.mesh.primitive_cube_add(location=(C[0], C[1] - R, 1.15), scale=(0.55, 0.6, 1.1))
    hueco = bpy.context.object; bo = cab.modifiers.new('puerta', 'BOOLEAN'); bo.object = hueco; bo.operation = 'DIFFERENCE'
    bpy.context.view_layer.objects.active = cab
    for md in list(cab.modifiers): bpy.ops.object.modifier_apply(modifier=md.name)
    bpy.data.objects.remove(hueco)
    cab.data.materials.append(m('chapa', '#b9c4b4')); bpy.ops.object.shade_smooth(); piezas['cabina'].append(cab)
    piezas['cabina'].append(cilindro('techo_cabina', (C[0], C[1], 2.85), R + 0.08, 0.12, m('chapa2', '#86999e')))
    for k in range(16):
        a = k / 16 * 2 * math.pi
        if abs(math.sin(a) + 1) < 0.2: continue
        piezas['cabina'].append(esfera('remache', (C[0] + math.cos(a) * (R + 0.04), C[1] + math.sin(a) * (R + 0.04), 2.5), 0.04, m('remache', '#6e7f84')))
    piezas['cabina'].append(cilindro('ojo_de_buey', (C[0] + 1.2, C[1] - 1.22, 1.9), 0.3, 0.1, m('laton', '#d9a84e'), rot=(math.pi / 2, 0, -0.8)))
    piezas['puerta'].append(caja('puerta', (C[0] - 0.62, C[1] - R - 0.35, 1.15), (0.06, 1.1, 2.2), m('chapa', '#b9c4b4'), 0.02, rot=(0, 0, 0.5)))
    piezas['puerta'].append(cilindro('pomo_puerta', (C[0] - 0.3, C[1] - R - 0.75, 1.15), 0.05, 0.12, m('laton', '#d9a84e'), rot=(0, math.pi / 2, 0.5)))
    # mesas: la de fuera, junto a la pared; la de dentro, una repisa en la cabina
    ME = piezas['mesas']
    for nom, c, w in (('mesa_fuera', (-2.6, 1.4, 0.9), 2.2), ('repisa_dentro', (C[0], C[1] + 0.9, 0.9), 1.6)):
        ME.append(caja(nom, c, (w, 0.8, 0.07), m('madera_lab', '#b08a5a'), 0.01))
        for dx in (-w / 2 + 0.1, w / 2 - 0.1):
            ME.append(caja(nom + '_pata', (c[0] + dx, c[1], 0.45), (0.07, 0.6, 0.9), m('madera_lab', '#b08a5a'), 0.01))
    # los gemelos: reloj, reacción y levadura, fuera y dentro
    for pref, (mx, my) in (('fuera', (-2.6, 1.4)), ('dentro', (C[0], C[1] + 0.9))):
        reloj_pared(f'reloj_{pref}', (mx - 0.55, my - 0.1, 1.25), 0.28, piezas, 'reloj')
        piezas['reacciones'].append(esfera(f'matraz_{pref}', (mx + 0.05, my, 1.08), 0.14, m('vidrio', '#d9ecef')))
        piezas['reacciones'].append(cilindro(f'cuello_{pref}', (mx + 0.05, my, 1.27), 0.04, 0.18, m('vidrio', '#d9ecef')))
        piezas['reacciones'].append(esfera(f'liquido_{pref}', (mx + 0.05, my - 0.02, 1.04), 0.11, m('liquido', '#e8a8b8'), esc=(1, 1, 0.7)))
        piezas['levaduras'].append(cilindro(f'cuenco_{pref}', (mx + 0.55, my, 1.0), 0.2, 0.14, m('cuenco', '#c98a5a')))
        piezas['masas'].append(esfera(f'masa_{pref}', (mx + 0.55, my, 1.08), 0.17, m('masa', '#f0dcb4'), esc=(1, 1, 0.55)))
        piezas['higrometros'].append(cilindro(f'higrometro_{pref}', (mx + 0.95, my + 0.25, 1.06), 0.09, 0.05, m('laton', '#d9a84e'), rot=(1.2, 0, 0)))
    piezas['escala'] += escala_valle((-1.2, 1.1, 0.0))
    # el cable: de la cabina al enchufe de la pared (lo que se descarta)
    piezas['enchufe'].append(caja('enchufe', (-0.6, 4.88, 0.45), (0.22, 0.06, 0.3), m('enchufe', '#efe9dc'), 0.02))
    piezas['cable'] += cuerda((C[0] - 0.6, C[1] + 1.4, 0.05), (-0.6, 4.84, 0.4), comba=-0.05, r=0.025, mat=m('cable', '#4a4a52'))
    if figura:
        import narrador3d
        narrador3d.narrador(loc=(0.2, -1.2, 0.0), rotz=math.pi * 0.85)
    sol((0.3, 0.6, -0.7), 3.6, color='#fff1d6'); relleno(0.75)
    camara((-4.6, -4.6, 2.3), (0.9, 2.3, 1.1), lente=19)
    r = f'{out}/camara_del_laboratorio_lamina.png'; render(r); mancha(r, r, 1.0, semilla=62)
    for nom, objs in piezas.items():
        if objs: a_gltf(objs, f'{out}/camara_del_laboratorio_{nom}.glb')

def bajo_la_rama(out, figura):
    """Bajo la rama (círculo 1, natural, borde poniente): una rama enorme cortada baja en diagonal sobre el sitio de la
    tala; en el juego se recoge sola del lugar del corte. Corte de madera clara, sin rojo ni piel; ninguna forma de dedos.
    En el suelo: tocones, troncos, la máquina alquilada y tres sitios para los captadores."""
    rnd = random.Random(71)
    escena(1920, 1080, linea=0); M.clear()
    piezas = dict(rama=[], bandas=[], corte=[], suelo=[], tala=[], maquina=[], captadores=[], lejos=[])
    corteza = m('corteza_r', '#9c8574', 0.15); corteza2 = m('corteza_r2', '#8c7666', 0.12)
    eje = Vector((math.sin(0.55), -0.35, -math.cos(0.55))).normalized()
    punta = Vector((2.0, 30.0, 6.0))           # el corte, cerca del suelo
    centro = punta - eje * 45
    rot = eje.to_track_quat('Z', 'Y').to_euler()
    r_ = cilindro('rama', centro, 6.0, 90, corteza, seg=64); r_.rotation_euler = rot; piezas['rama'].append(r_)
    for i in range(26):   # vetas de corteza a lo largo
        a = rnd.uniform(0, 2 * math.pi); d = rnd.uniform(5, 80)
        u_ = eje.cross(Vector((0, 0, 1))).normalized(); w_ = eje.cross(u_).normalized()
        v = caja('veta_r', punta - eje * d + (u_ * math.cos(a) + w_ * math.sin(a)) * 5.95, (0.4, 0.4, rnd.uniform(3, 9)), corteza2, 0.1)
        v.rotation_euler = rot
        piezas['rama'].append(v)
    cols = ['#c7b3d6', '#a9c3d9', '#e2c79e', '#b5cfae']
    for i in range(4):
        b = cilindro(f'banda_r{i}', punta - eje * (9 + i * 7), 6.15, 2.4, m(f'banda_r{i}', cols[i]), seg=64); b.rotation_euler = rot; piezas['bandas'].append(b)
    # el corte: madera clara con anillos, un poco hundido; nada rojo
    for k, (rr, c) in enumerate(((5.9, '#e8d6b0'), (4.2, '#dcc59a'), (2.6, '#e8d6b0'), (1.0, '#cdb58a'))):
        d = cilindro(f'anillo_corte{k}', punta + eje * (0.02 + 0.01 * k), rr, 0.05, plano(f'c_corte{k}', c), seg=64); d.rotation_euler = rot; piezas['corte'].append(d)
    # el suelo de la tala y la máquina
    piezas['suelo'].append(caja('suelo', (0, 20, -0.5), (140, 120, 1), m('tierra_p', '#c9b08e'), 0.2))
    for k in range(7):
        x, y = rnd.uniform(-14, 14), rnd.uniform(-6, 12)
        piezas['tala'].append(cilindro('tocon', (x, y, 0.35), rnd.uniform(0.5, 0.9), 0.7, m('tocon', '#a08060')))
        piezas['tala'].append(cilindro('tocon_corte', (x, y, 0.71), 0.45, 0.02, plano('c_tocon', '#e8d6b0')))
    for k in range(5):
        t = cilindro('tronco_tumbado', (rnd.uniform(-12, 12), rnd.uniform(-4, 10), 0.4), 0.4, rnd.uniform(4, 7), m('tronco_t', '#8f7460'), rot=(math.pi / 2, 0, rnd.uniform(0, 3.14)))
        piezas['tala'].append(t)
    MQ = piezas['maquina']
    MQ.append(caja('maquina_cuerpo', (6.0, 6.0, 1.0), (3.2, 2.0, 1.6), m('maquina', '#d4a040'), 0.15))
    MQ.append(caja('maquina_cabina', (5.2, 6.0, 2.3), (1.4, 1.6, 1.2), m('maquina2', '#b88a3a'), 0.1))
    for dx in (-1.2, 1.2):
        for dy in (-1.0, 1.0):
            MQ.append(cilindro('rueda', (6.0 + dx, 6.0 + dy, 0.45), 0.45, 0.3, m('rueda', '#3e3a36'), rot=(math.pi / 2, 0, 0)))
    MQ.append(caja('maquina_brazo', (8.2, 6.0, 2.6), (3.6, 0.3, 0.3), m('maquina2', '#b88a3a'), 0.05, rot=(0, -0.5, 0)))
    MQ.append(caja('maquina_hoja', (9.8, 6.0, 3.6), (0.1, 1.0, 1.0), m('hoja_m', '#c4c9d0'), 0.02))
    # tres sitios para los captadores (el puzle): trípodes con tubo de latón, apuntando a la rama
    for i, (x, y) in enumerate(((-4.0, 2.0), (0.5, 0.0), (5.0, 2.5))):
        for a in (0, 2.1, 4.2):
            piezas['captadores'].append(cilindro(f'pie_captador_{i}', (x + 0.3 * math.cos(a), y + 0.3 * math.sin(a), 0.55), 0.03, 1.2, m('madera', '#a08060'),
                                                 rot=(0.25 * math.sin(a), -0.25 * math.cos(a), 0)))
        piezas['captadores'].append(cilindro(f'tubo_captador_{i}', (x, y + 0.2, 1.25), 0.07, 0.7, m('laton', '#d9a84e'), rot=(1.1, 0, 0)))
    for x, y, r in ((-60, 120, 14), (55, 140, 18), (-10, 180, 22)):
        piezas['lejos'].append(cilindro('tronco_lejos', (x, y, 200), r, 400, m('lejos_p', '#d8cec2', 0.3), seg=48))
    if figura:
        import narrador3d
        narrador3d.narrador(loc=(-1.5, -3.0, 0.0), rotz=math.pi * 0.95)
    sol((0.35, 0.5, -0.6), 3.0); relleno(0.55)
    cam_ = camara((-3.0, -16.0, 2.2), (1.0, 20.0, 9.0), lente=22); cam_.data.clip_end = 2000
    r = f'{out}/bajo_la_rama_lamina.png'; render(r); mancha(r, r, 1.0, semilla=72)
    for nom, objs in piezas.items():
        a_gltf(objs, f'{out}/bajo_la_rama_{nom}.glb')

def extremidad_con_hombro(nombre, hombro, r, largo, ang, mat, bandas, seg=48, ramas=()):
    """Una extremidad-tronco con bandas, unida en una malla y con el origen en el hombro: el juego la gira en y
    alrededor de ese punto. ang = ángulo desde la vertical hacia +x (0 = arriba, pi = colgando)."""
    eje = Vector((math.sin(ang), 0, math.cos(ang)))
    rot = (0, ang, 0)
    objs = [cilindro(nombre, Vector(hombro) + eje * largo / 2, r, largo, mat, rot=rot, seg=seg)]
    for i, (d, col) in enumerate(bandas):
        objs.append(cilindro(f'{nombre}_banda{i}', Vector(hombro) + eje * d, r * 1.04, r * 0.4, m(f'{nombre}_b{i}', col), rot=rot, seg=seg))
    for k, (d, l, da, rr) in enumerate(ramas):   # ramas laterales: que se lea rama, no brazo
        a2 = ang + da; e2 = Vector((math.sin(a2), 0, math.cos(a2)))
        objs.append(cilindro(f'{nombre}_rama{k}', Vector(hombro) + eje * d + e2 * (l / 2), r * rr, l, mat, rot=(0, a2, 0), seg=24))
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs: o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]; bpy.ops.object.join()
    o = bpy.context.object; o.name = nombre
    bpy.context.scene.cursor.location = hombro; bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
    return o


def camara_grande(out, figura):
    """La cámara grande (círculo 2, construida, factor 1000), en el sótano del instituto: una plataforma de tablones
    con barandilla, el captador afinable (perilla y cinta de presión que se parte en pulsos) y, delante, las hileras.
    Al fondo, en la plataforma alzada, uno aparte que levanta una extremidad. Círculo 2: la piel llega por grados
    (una sola banda tibia en el de la plataforma), sin caras, sin dedos; la extremidad sale del cuadro."""
    for k, ang in ((0, 2.75), (1, 0.55)):     # extremidad colgando y extremidad alzada
        rnd = random.Random(81)
        escena(1920, 1080, linea=0); M.clear()
        piezas = dict(sala=[], captador=[], perilla=[], cinta=[], pulsos=[], hileras=[], plataforma=[], uno_aparte=[], extremidad=[], lejos=[], salida=[], escala=[])
        piezas['escala'] += escala_valle((3.1, 0.2, 0.0), 0.2)
        tabla = m('tabla', '#b89468'); tabla2 = m('tabla2', '#a3835a'); hierro = m('hierro', '#7d8a90'); laton = m('laton', '#d9a84e')
        S = piezas['sala']
        for i in range(11):   # tablones de la plataforma de la cámara
            S.append(caja('tablon', (-5 + i, -1.0, -0.1), (0.96, 8, 0.2), tabla if i % 2 else tabla2, 0.02))
        for x in (-5.4, 5.4):
            for y in (-4.5, -2.0, 0.5, 2.9):
                S.append(cilindro('poste_baranda', (x, y, 0.55), 0.06, 1.1, hierro))
            S.append(cilindro('baranda', (x, -0.8, 1.1), 0.05, 7.6, hierro, rot=(math.pi / 2, 0, 0)))
        S.append(cilindro('baranda_frente', (0, 2.95, 1.1), 0.05, 10.8, hierro, rot=(0, math.pi / 2, 0)))
        # el captador: trípode de hierro, tubo de latón largo, caja con perilla y la cinta de presión
        for a in (0, 2.1, 4.2):
            piezas['captador'].append(cilindro('pie_captador', (-1.2 + 0.4 * math.cos(a), 1.2 + 0.4 * math.sin(a), 0.65), 0.04, 1.4, hierro,
                                               rot=(0.25 * math.sin(a), -0.25 * math.cos(a), 0)))
        piezas['captador'].append(cilindro('tubo_captador', (-1.2, 1.6, 1.45), 0.11, 1.4, laton, rot=(1.4, 0, 0)))
        piezas['captador'].append(esfera('copa_captador', (-1.2, 2.3, 1.55), 0.3, m('metal', '#c4c9d0'), esc=(1, 0.5, 1)))
        piezas['captador'].append(caja('caja_captador', (0.6, 0.6, 0.55), (0.9, 0.6, 1.1), m('caja_c', '#8a6e50'), 0.03))
        piezas['captador'].append(cilindro('esfera_presion', (0.6, 0.29, 0.85), 0.2, 0.04, plano('c_esfera', '#f2ead8'), rot=(math.pi / 2, 0, 0)))
        piezas['perilla'].append(cilindro('perilla', (0.95, 0.27, 0.45), 0.09, 0.08, laton, rot=(math.pi / 2, 0, 0)))
        piezas['captador'] += cuerda((-1.2, 1.2, 1.3), (0.6, 0.9, 1.05), comba=0.2, r=0.02, mat=m('cable', '#4a4a52'))
        # la cinta: sale de la caja y se apoya en una mesita; los pulsos son marcas aparte (el juego las enseña al afinar)
        piezas['cinta'].append(caja('mesita_cinta', (2.0, 0.3, 0.45), (1.6, 0.6, 0.06), tabla2, 0.01))
        for dx in (-0.7, 0.7):
            piezas['cinta'].append(caja('pata_mesita', (2.0 + dx, 0.3, 0.22), (0.06, 0.5, 0.45), tabla2, 0.01))
        piezas['cinta'].append(caja('cinta', (1.95, 0.3, 0.49), (1.7, 0.18, 0.01), plano('c_cinta', '#f5efe0')))
        for j in range(9):
            h = 0.03 + 0.09 * abs(math.sin(j * 1.3))
            piezas['pulsos'].append(caja(f'pulso_{j}', (1.25 + j * 0.16, 0.3, 0.5), (0.03, 0.02 + h, 0.006), plano('c_pulso', '#4a5a7a')))
        # las hileras: troncos con bandas a los lados, más cerca y más bajos que el de la plataforma
        cols = ['#c7b3d6', '#a9c3d9', '#e2c79e', '#b5cfae']
        for fila, y in enumerate((70, 130, 190)):
            for x in (-200, -140, 140, 200):
                xx = x + rnd.uniform(-10, 10) + fila * 8
                r_ = rnd.uniform(9, 12)
                piezas['hileras'].append(cilindro('tronco_hilera', (xx, y, 400), r_, 800, m('corteza_h', '#c4b09c', 0.15), seg=40))
                for b in range(2):
                    piezas['hileras'].append(cilindro('banda_hilera', (xx, y, 55 + b * 30), r_ * 1.04, 6, m(f'banda_h{(fila + b) % 4}', cols[(fila + b + int(x)) % 4]), seg=40))
        # la plataforma alzada y uno aparte
        piezas['plataforma'].append(caja('plataforma', (0, 380, 15), (260, 110, 30), m('plataforma', '#c9b79c'), 0.5))
        piezas['plataforma'].append(caja('frente_plataforma', (0, 324.5, 15), (260, 1, 30), m('frente_p', '#b3a184'), 0.2))
        UA = piezas['uno_aparte']
        UA.append(cilindro('uno_aparte', (0, 340, 30 + 400), 28, 800, m('corteza_u', '#c9b5a0', 0.15), seg=48))
        for b, (z, col) in enumerate(((80, '#b5cfae'), (120, '#a9c3d9'), (175, '#e8cdb8'))):   # la última, tibia: primer grado de piel
            UA.append(cilindro(f'banda_u{b}', (0, 340, z), 29.2, 14, m(f'banda_u{b}', col), seg=48))
        piezas['extremidad'].append(extremidad_con_hombro('extremidad', (30, 335, 200), 18, 750, ang,
                                                          m('corteza_x', '#c9b5a0', 0.15), [(30, '#a9c3d9')],
                                                          ramas=[(90, 40, 0.9, 0.22), (130, 34, -0.85, 0.2), (175, 44, 0.8, 0.22), (215, 30, -0.9, 0.18), (250, 38, 0.95, 0.2), (300, 42, -0.8, 0.2), (345, 36, 0.85, 0.18)]))
        # lejos: muro pálido muy alto con una franja clara (sin ventanas legibles todavía)
        piezas['lejos'].append(caja('muro_lejos', (0, 900, 300), (3000, 10, 800), m('muro_l', '#dcd4c8', 0.3), 0.5))
        piezas['lejos'].append(caja('suelo_lejos', (0, 400, -1.5), (3000, 1400, 2), m('suelo_l', '#d7cdbb'), 0.5))
        piezas['salida'].append(cilindro('aro_salida', (3.5, -3.5, 0.03), 0.8, 0.06, m('aro', '#d9a84e')))
        piezas['salida'].append(cilindro('aro_hueco', (3.5, -3.5, 0.05), 0.62, 0.06, m('tabla2', '#a3835a')))
        if figura and k == 0:
            import narrador3d
            narrador3d.narrador(loc=(-2.6, -1.6, 0.0), rotz=math.pi * 0.95)
        sol((0.3, 0.6, -0.65), 3.0); relleno(0.55)
        cam_ = camara((0.8, -6.0, 2.0), (0, 380, 95), lente=16); cam_.data.clip_end = 6000
        r = f'{out}/camara_grande_lamina_{k + 1}.png'; render(r); mancha(r, r, 1.0, semilla=82)
        if k == 0:
            for nom, objs in piezas.items():
                if objs: a_gltf(objs, f'{out}/camara_grande_{nom}.glb')


def _descendientes(o):
    out = [o]
    for c in o.children: out += _descendientes(c)
    return out


GRANDES = [   # los de la sala para la cápsula: base del elenco, otros colores; nada que los confunda con la gente del Valle
    ('emil', dict(ropa='#5f7a9a', pant='#3e4652', pelo='#8a8a86', semilla=301)),
    ('edda', dict(ropa='#c9a36a', pant='#5a4a3a', pelo='#2e2018', semilla=302)),
    ('bruno', dict(ropa='#7a8f7a', pant='#3e3a36', pelo='#6a4a30', semilla=303)),
    ('ilse', dict(ropa='#b8616a', pant='#4f4a5a', pelo='#c9a46a', semilla=304)),
    ('mara', dict(ropa='#d8d0c0', pant='#5a6a7a', pelo='#1e1a18', semilla=305)),
    ('joel', dict(ropa='#4f6a8a', pant='#3a3a40', pelo='#3a2818', semilla=306)),
]


def capsula(out, figura):
    """La cápsula (círculos 2 a 5, construida, factor un millón), en la meseta. El interior es fijo; por la portilla
    se ve la sala, y lo que se ve cambia por círculo, por grados:
      2: troncos con una banda tibia;  3: troncos que se abren en dos ramas, dos bandas tibias, copas oscuras;
      4: los de la sala ya se leen como gente, de lejos y en sombra, sin rasgos;  5: todo: caras, manos, nombres, la ventana.
    Antes del 4 nada humano se lee. Una lámina y un juego de .glb de fuera por círculo."""
    import personaje3d
    ESC = 110.0                      # un grande mide unos 190 m del Valle
    filas = [(200, -1), (290, 1), (380, -1)]
    for circ in (2, 3, 4, 5):
        rnd = random.Random(90 + circ)
        escena(1920, 1080, linea=0); M.clear()
        piezas = dict(casco=[], portilla=[], asiento=[], mandos=[], meseta=[], fuera=[])
        piezas['asiento'] += escala_valle((0.75, -1.15, 0.1), 0.3)
        chapa = m('chapa_c', '#cdd6cf', 0.7); laton = m('laton', '#d9a84e'); hierro = m('hierro', '#7d8a90')
        # el casco: esfera de chapa con la portilla recortada hacia +y; solo se ve el borde por dentro
        bpy.ops.mesh.primitive_uv_sphere_add(radius=2.2, segments=48, ring_count=24, location=(0, 0, 1.6))
        cas = bpy.context.object; cas.name = 'casco'
        so = cas.modifiers.new('grosor', 'SOLIDIFY'); so.thickness = 0.1
        bpy.ops.mesh.primitive_cylinder_add(radius=1.25, depth=3, location=(0, 1.8, 1.9), rotation=(math.pi / 2, 0, 0))
        hueco = bpy.context.object; bo = cas.modifiers.new('portilla', 'BOOLEAN'); bo.object = hueco; bo.operation = 'DIFFERENCE'
        bpy.context.view_layer.objects.active = cas
        for md in list(cas.modifiers): bpy.ops.object.modifier_apply(modifier=md.name)
        bpy.data.objects.remove(hueco); cas.data.materials.append(chapa); bpy.ops.object.shade_smooth(); piezas['casco'].append(cas)
        bpy.ops.mesh.primitive_torus_add(location=(0, 2.0, 1.9), major_radius=1.3, minor_radius=0.09, rotation=(math.pi / 2, 0, 0), major_segments=64)
        t = bpy.context.object; t.name = 'aro_portilla'; t.data.materials.append(laton); piezas['portilla'].append(t)
        for k in range(12):
            a = k / 12 * 2 * math.pi
            piezas['portilla'].append(esfera('remache_p', (1.42 * math.cos(a), 1.98, 1.9 + 1.42 * math.sin(a)), 0.05, hierro))
        piezas['casco'].append(caja('piso_capsula', (0, 0, 0.05), (3.4, 3.4, 0.1), m('piso_c', '#8c7a64'), 0.02))
        # asiento y mandos: banco, palanca del tiempo, el reloj del padre en su soporte
        piezas['asiento'].append(caja('banco', (0, -1.3, 0.45), (1.2, 0.5, 0.1), m('tabla', '#b89468'), 0.02))
        for dx in (-0.5, 0.5):
            piezas['asiento'].append(caja('pata_banco', (dx, -1.3, 0.22), (0.08, 0.4, 0.44), m('tabla', '#b89468'), 0.01))
        piezas['mandos'].append(caja('consola', (0, 1.1, 0.75), (1.6, 0.4, 0.12), m('consola', '#8a6e50'), 0.03, rot=(-0.4, 0, 0)))
        piezas['mandos'].append(cilindro('palanca', (0.55, 1.1, 0.95), 0.03, 0.4, laton, rot=(0.4, 0, 0)))
        piezas['mandos'].append(esfera('pomo_palanca', (0.55, 1.02, 1.14), 0.06, m('pomo', '#c8463a')))
        piezas['mandos'].append(cilindro('reloj_consola', (-0.45, 1.08, 0.84), 0.13, 0.04, plano('c_esfera', '#f2ead8'), rot=(math.pi / 2 - 0.4, 0, 0)))
        # la meseta bajo la cápsula, y la llanura de la sala más allá
        piezas['meseta'].append(caja('meseta', (0, 20, -0.5), (60, 60, 1), m('meseta', '#c9b79c'), 0.3))
        piezas['meseta'].append(caja('llanura_sala', (0, 600, -30), (4000, 2000, 2), m('llanura', '#d7cdbb'), 0.5))
        F = piezas['fuera']
        tibia = '#e8cdb8'; cols = ['#c7b3d6', '#a9c3d9', '#e2c79e', '#b5cfae']
        if circ <= 3:   # sin filas: troncos sueltos, alturas y separaciones distintas, y algunos cercanos que tapan
            puestos = []
            for _ in range(400):
                if len(puestos) >= 17: break
                x = rnd.uniform(-420, 420); y = rnd.uniform(170, 470); r_ = rnd.uniform(9, 18)
                if any((x - a) ** 2 + (y - b) ** 2 < (r_ + c + 30) ** 2 for a, b, c in puestos): continue
                puestos.append((x, y, r_))
            for j, (x, y, r_) in enumerate(puestos):
                F.append(cilindro('tronco_sala', (x, y, 400), r_, 860, m('corteza_s', '#c4b09c', 0.15), seg=40))
                F.append(cilindro('banda_sala', (x, y, rnd.uniform(60, 240)), r_ * 1.04, rnd.uniform(8, 20), m(f'banda_s{j % 4}', cols[j % 4]), seg=40))
                if rnd.random() < 0.7:
                    F.append(cilindro('banda_tibia', (x, y, rnd.uniform(110, 300)), r_ * 1.04, rnd.uniform(8, 16), m('tibia', tibia), seg=40))
                if circ == 3 and rnd.random() < 0.6:   # segundo grado: otra banda tibia, a otra altura
                    F.append(cilindro('banda_tibia2', (x, y, rnd.uniform(140, 330)), r_ * 1.05, rnd.uniform(12, 24), m('tibia2', '#e9c4a6'), seg=40))
            for x, y, r_ in ((-95, 70, 24), (120, 85, 20), (260, 110, 26)):   # cercanos, sin banda tibia
                F.append(cilindro('tronco_cerca', (x, y, 400), r_, 860, m('corteza_c', '#b8a28c', 0.15), seg=48))
                F.append(cilindro('banda_cerca', (x, y, rnd.uniform(40, 120)), r_ * 1.03, 10, m('banda_s1', cols[1]), seg=48))
        else:
            for fila, (y, s_) in enumerate(filas):
                for j in range(5):
                    base, cambios = GRANDES[(j + fila * 2) % len(GRANDES)]
                    gid = f'grande_{fila}_{j}'
                    personaje3d.ELENCO[gid] = dict(personaje3d.ELENCO[base], **cambios)
                    personaje3d.ELENCO[gid].pop('brazos', None)
                    x = (j - 2) * 120 + s_ * 30 + rnd.uniform(-12, 12)
                    antes = set(bpy.data.objects)
                    raiz = personaje3d.personaje(gid, loc=(0, 0, 0), rotz=rnd.uniform(-0.3, 0.3))
                    raiz.scale = (ESC, ESC, ESC); raiz.location = (x, y, -30)
                    nuevos = [o for o in bpy.data.objects if o not in antes]
                    if circ == 4:   # de lejos y en sombra: todo el cuerpo en un solo tono, sin rasgos
                        sombra = m(f'sombra_{j % 3}', ['#8f8a96', '#9a8f86', '#868f94'][j % 3], 0.2)
                        for o in nuevos:
                            if o.type in ('MESH', 'CURVE') and o.data.materials:
                                for i_ in range(len(o.data.materials)): o.data.materials[i_] = sombra
                    else:           # el 5: la etiqueta con el nombre en el pecho (sin letra legible: renglón)
                        F.append(caja('etiqueta', (x + 8, y - 17, -30 + 1.3 * ESC * personaje3d.ELENCO[gid]['altura'] / 1.75), (22, 1, 12), plano('c_etiqueta', '#f8f4ea')))
                        F.append(caja('renglon', (x + 8, y - 17.6, -30 + 1.3 * ESC * personaje3d.ELENCO[gid]['altura'] / 1.75), (16, 0.5, 2), plano('c_renglon', '#4a5a7a')))
                    F += [o for o in nuevos if o.type in ('MESH', 'CURVE')]
                F.append(caja('respaldo_fila', (0, y - 28, -30 + 0.4 * ESC), (900, 14, 0.8 * ESC), m('respaldo', '#9a6a5a' if circ == 5 else '#7f7a80'), 0.5))
            if circ == 5:   # la ventana, al fondo
                F.append(caja('muro_sala', (0, 900, 300), (3000, 10, 900), m('muro_s', '#e6ddd0', 0.3), 0.5))
                F.append(caja('ventana_sala', (380, 893, 330), (420, 4, 260), plano('c_ventana_s', '#f6efd2')))
                F.append(caja('parteluz', (380, 890, 330), (12, 4, 260), m('marco_s', '#9a8a74')))
        if figura and circ == 2:
            import narrador3d
            narrador3d.narrador(loc=(-0.6, 0.2, 0.1), rotz=math.pi * 0.95)
        sol((0.3, 0.6, -0.65), 3.0); relleno(0.6)
        if circ == 2:   # la lámina de dentro: el casco, los mandos y la portilla
            cam_ = camara((0.0, -0.9, 1.55), (0, 2.0, 1.6), lente=16); cam_.data.clip_end = 6000
            r = f'{out}/capsula_lamina_dentro.png'; render(r); mancha(r, r, 1.0, semilla=91)
            bpy.data.objects.remove(cam_)
        for o in piezas['casco'] + piezas['portilla'] + piezas['mandos'] + piezas['asiento']: o.hide_render = True
        cam_ = camara((0.0, 1.9, 1.9), (0, 290, 105 if circ <= 3 else 165), lente=22); cam_.data.clip_end = 6000
        r = f'{out}/capsula_lamina_c{circ}.png'; render(r); mancha(r, r, 1.0, semilla=91)
        for o in piezas['casco'] + piezas['portilla'] + piezas['mandos'] + piezas['asiento']: o.hide_render = False
        nombres = ('casco', 'portilla', 'asiento', 'mandos', 'meseta') if circ == 2 else ()
        for nom in nombres: a_gltf(piezas[nom], f'{out}/capsula_{nom}.glb')
        if circ >= 4:   # de lejos no hace falta tanta malla: se aligera antes de exportar
            for o in piezas['fuera']:
                if o.type == 'MESH' and len(o.data.polygons) > 400:
                    d_ = o.modifiers.new('aligerar', 'DECIMATE'); d_.ratio = 0.08
        a_gltf(piezas['fuera'], f'{out}/capsula_fuera_c{circ}.glb')


if __name__ == '__main__':
    cid, out = sys.argv[1], sys.argv[2]; os.makedirs(out, exist_ok=True)
    fig = '--con-figura' in sys.argv
    dict(hueco_del_grande=hueco_del_grande, terraza_alta=terraza_alta, mano_ocre=mano_ocre, camara_del_laboratorio=camara_del_laboratorio, bajo_la_rama=bajo_la_rama, camara_grande=camara_grande, capsula=capsula)[cid](out, fig)
