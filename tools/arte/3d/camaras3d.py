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
        suelo = m('suelo', '#8676a6'); pared = m('pared', '#9a8ab8'); techo = m('techo', '#6a5a8a'); lado = m('lado', '#75659a')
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
            S.append(esfera('piedra', (rnd.uniform(-12, 12), rnd.uniform(-5.5, 3.5), 0.02), rnd.uniform(0.15, 0.35), m('piedra', '#a496c0'), esc=(1.4, 1.1, 0.45)))
        for i, x in enumerate(LX):
            L = piezas['lumbreras']
            for dx, dy, w, d in ((-1.25, 0, 0.2, 2.7), (1.25, 0, 0.2, 2.7), (0, -1.25, 2.7, 0.2), (0, 1.25, 2.7, 0.2)):
                L.append(caja(f'marco_{i}', (x + dx, dy, 6.5), (w, d, 0.24), m('marco', '#8a7aa8'), 0.03))
            L.append(cilindro(f'poste_{i}', (x, -1.6, 0.65), 0.08, 1.3, madera))
            L.append(esfera(f'perilla_{i}', (x, -1.6, 1.4), 0.2, m('perilla', '#d8ccba')))
            L += cuerda((x, -1.6, 1.4), (x, -0.3, 6.4), comba=0.05, r=0.025, mat=m('cuerda', '#c9a060'))
            abierta_i = (abierta == i)
            piezas['tapas'].append(caja(f'tapa_{i}', (x + (2.45 if abierta_i else 0), 0, 6.44), (2.4, 2.4, 0.16), madera, 0.03))
            haz = caja(f'haz_{i}', (x, 0, 3.25), (2.1, 2.1, 6.5), plano(f'c_haz_{i}', '#fff3a8'), 0.0)
            piezas['haces'].append(haz)
            if not abierta_i and k < 2: haz.hide_render = True
            if k == 2: haz.hide_render = True
            piezas['placas'].append(cilindro(f'placa_{i}', (x, 0, 0.05), 1.15, 0.1, plano('c_placa_luz', '#fff3a8') if abierta_i else m('placa', '#6a5a8a')))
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

if __name__ == '__main__':
    cid, out = sys.argv[1], sys.argv[2]; os.makedirs(out, exist_ok=True)
    fig = '--con-figura' in sys.argv
    dict(hueco_del_grande=hueco_del_grande, terraza_alta=terraza_alta, mano_ocre=mano_ocre)[cid](out, fig)
