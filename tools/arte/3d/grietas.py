"""Región de muestra de perfil (#69): las grietas del norte, en tres capas (fondo, plano de juego, primer plano)
con terrazas, pasarelas de cuerda, poleas de Mara y la bomba vieja. Arriba se ve la boca, el mismo umbral
que en el mapa cenital (anillo de piedras y banderola roja), con la cuerda que baja.
Uso: python3 grietas.py [--con-figura]  [--solo=juego,pasarela]  ->  /tmp/grietas_{fondo,juego,frente,torno,lianas,pasarela}.png (con alfa)
La capa de juego sale sin narrador (el juego pone el suyo); --con-figura lo pinta para láminas.
La cuerda del torno de la derecha va en su propia capa (torno), alineada con las demás, para moverla aparte.
"""
import bpy, math, random, sys
from mathutils import Vector
from lib3d import *
from narrador3d import narrador

def m(n, c): return toon('g_' + n, c)

def cuerda(a, b, comba=0.6, r=0.03, mat=None, tablas=False):
    a, b = Vector(a), Vector(b); objs = []
    n = 14
    pts = [a.lerp(b, t / n) + Vector((0, 0, -comba * 4 * (t / n) * (1 - t / n))) for t in range(n + 1)]
    cu = bpy.data.curves.new('cuerda', 'CURVE'); cu.dimensions = '3D'; cu.bevel_depth = r
    sp = cu.splines.new('POLY'); sp.points.add(n)
    for i, p in enumerate(pts): sp.points[i].co = (*p, 1)
    o = bpy.data.objects.new('cuerda', cu); link(o); cu.materials.append(mat); objs.append(o)
    if tablas:
        for p in pts[1:-1]:
            objs.append(caja('tabla', p + Vector((0, 0, -0.05)), (0.22, 0.7, 0.06), m('tabla', '#b08a5e'), 0.01))
    return objs

def capa(objs, nombre):
    col = bpy.data.collections.new(nombre); bpy.context.scene.collection.children.link(col)
    for o in objs:
        for c in o.users_collection: c.objects.unlink(o)
        col.objects.link(o)
        for ch in o.children_recursive:
            for c in ch.users_collection: c.objects.unlink(ch)
            col.objects.link(ch)
    return col

def roca(nombre, pts2d, y, grosor, mat):
    """placa de roca de perfil a partir de un contorno (x,z), extruida en y"""
    vs = [(x, y - grosor / 2, z) for x, z in pts2d] + [(x, y + grosor / 2, z) for x, z in pts2d]
    n = len(pts2d)
    faces = [list(range(n))[::-1], list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)]
    o = malla(nombre, vs, faces, mat, suave=False)
    b = o.modifiers.new('bisel', 'BEVEL'); b.width = 0.25; b.segments = 3
    return o

def ruido_contorno(pts, rnd, a=0.35):
    return [(x + rnd.uniform(-a, a), z + rnd.uniform(-a, a)) for x, z in pts]

def escena_grietas():
    escena(1920, 1080, linea=0)
    sc = bpy.context.scene; sc.render.film_transparent = True
    rnd = random.Random(8)
    piedra = m('piedra', '#b8977a'); piedra2 = m('piedra2', '#a07e66'); lejos = m('lejos', '#dcc6a6'); musgo = m('musgo', '#9cb48e')
    canamo = m('canamo', '#c9b07a'); oxido = m('oxido', '#b8704e'); madera = m('madera', '#a08060')
    fondo, juego, frente, torno, lianas, pasarela = [], [], [], [], [], []
    # ---- fondo: la pared lejana de la grieta y la luz que cae
    fondo.append(roca('pared_lejana', [(-17, -1), (17, -1), (17, 18), (-17, 18)], 12, 1, lejos))
    for i in range(6):
        z = 2 + i * 2.6; x0 = rnd.uniform(-15, 5)
        fondo.append(caja('terraza_lejana', (x0 + 4, 10.5, z), (rnd.uniform(4, 9), 1.5, 0.35), m('lejos2', '#cdb595'), 0.1))
    fondo.append(caja('luz', (0.5, 9, 9), (3.2, 0.1, 22), plano('g_luz', '#f6e2b0'), rot=(0, 0.1, 0)))
    # ---- plano de juego (y=0): dos paredes con terrazas, pasarelas, poleas, bomba vieja
    izq = ruido_contorno([(-17, -1), (-7, -1), (-7.5, 2.2), (-5, 2.4), (-5.3, 6.4), (-8.6, 6.6), (-8.2, 10.2), (-4.6, 10.4), (-5.0, 14.6), (-7, 15.0), (-6.4, 18), (-17, 18)], rnd, 0.2)
    der = ruido_contorno([(17, -1), (6.8, -1), (7.3, 3.8), (4.4, 4.0), (4.8, 8.2), (8.4, 8.4), (7.6, 12.4), (4.2, 12.6), (4.8, 16.2), (6.5, 16.4), (6.2, 18), (17, 18)], rnd, 0.2)
    juego.append(roca('pared_izq', izq, 0, 3, piedra)); juego.append(roca('pared_der', der, 0, 3, piedra2))
    juego.append(caja('suelo', (0, 0, -1.2), (40, 3, 0.6), m('suelo', '#8e7460'), 0.1))
    for x, z, w in ((-6.2, 2.3, 2.6), (-6.9, 6.5, 3.4), (-6.4, 10.3, 3.6), (5.8, 3.9, 2.8), (6.6, 8.3, 3.6), (5.9, 12.5, 3.4)):
        juego.append(caja('repisa', (x, -0.2, z), (w, 3.0, 0.5), m('repisa', '#d8c8a8'), 0.1))
        for k in range(3):
            juego.append(esfera('musgo', (x + rnd.uniform(-w / 2, w / 2), -0.9, z + 0.15), rnd.uniform(0.2, 0.35), musgo, esc=(1.6, 1, 0.5)))
    # estratos de la roca: vetas que sobresalen un poco y dan textura a las paredes
    for k in range(26):
        lado = -1 if k % 2 else 1; z = rnd.uniform(0, 17.5)
        x = lado * rnd.uniform(9, 15)
        juego.append(caja('estrato', (x, -1.55, z), (rnd.uniform(1.5, 5), 0.1, rnd.uniform(0.12, 0.3)), m('estrato' + str(lado), '#a4836a' if lado < 0 else '#8c6e5a'), 0.04))
    for k in range(0):
        juego.append(esfera('musgo_pared', (rnd.choice([-1, 1]) * rnd.uniform(7.5, 12), -1.6, rnd.uniform(1, 17)), rnd.uniform(0.3, 0.6), musgo, esc=(1.5, 0.3, 1)))
    # pasarelas de cuerda de Joel entre terrazas
    # la de abajo (la que lleva a la cámara) va en capa propia: entera, rota o rehecha (grietas_pasarela.py)
    pasarela += cuerda((-5.0, -0.3, 6.65), (4.4, -0.3, 8.45), comba=0.9, r=0.035, mat=canamo, tablas=True)
    juego += cuerda((-4.6, -0.3, 10.45), (4.2, -0.3, 12.65), comba=0.7, r=0.035, mat=canamo, tablas=True)
    pasarela += cuerda((-5.0, -0.6, 7.6), (4.4, -0.6, 9.4), comba=0.9, r=0.02, mat=canamo)
    # poleas de Mara: rueda, cuerda vertical y cesta
    for x, z in ((-4.8, 14.8), (4.6, 16.4)):
        bpy.ops.mesh.primitive_torus_add(location=(x + 0.4, -0.6, z), major_radius=0.45, minor_radius=0.08, rotation=(math.pi / 2, 0, 0))
        t = bpy.context.object; t.data.materials.append(oxido); juego.append(t)
        juego.append(caja('brazo', (x - 0.2, -0.6, z + 0.1), (1.6, 0.2, 0.2), madera, 0.03))
        if x > 0:   # el torno de la derecha une las dos terrazas: pieza suelta
            torno += cuerda((x + 0.85, -0.6, z), (x + 0.85, -0.6, 8.75), comba=0.0, r=0.025, mat=canamo)
            torno.append(caja('gancho', (x + 0.85, -0.6, 8.68), (0.16, 0.08, 0.14), oxido, 0.03))
        else:
            juego += cuerda((x + 0.85, -0.6, z), (x + 0.85, -0.6, z - 6.5), comba=0.0, r=0.025, mat=canamo)
    juego.append(caja('cesta', (-3.95, -0.6, 8.0), (0.8, 0.8, 0.6), m('cesta', '#c9a06a'), 0.08))
    # la bomba vieja en el fondo de la grieta
    juego.append(cilindro('tanque', (1.8, 0, 0.6), 1.0, 1.6, oxido))
    juego.append(cilindro('tubo', (1.8, 0, 3.6), 0.18, 5, m('cobre', '#c98a5a')))
    juego.append(caja('palanca', (0.4, -0.2, 1.9), (2.8, 0.18, 0.18), madera, 0.03, rot=(0, -0.35, 0)))
    juego.append(cilindro('codo', (0.9, -0.2, 0.3), 0.15, 1.0, m('cobre', '#c98a5a'), rot=(0, math.pi / 2, 0)))
    # la boca arriba: el mismo umbral que en el mapa (anillo de piedras y banderola)
    for i in range(9):
        juego.append(esfera('piedra_boca', (-3.8 + i * 0.95, -0.3, 17.6 + rnd.uniform(-0.1, 0.1)), 0.42, m('piedra_boca', '#b9b2a4'), esc=(1.2, 1, 0.7)))
    juego.append(cilindro('poste', (3.2, -0.3, 18.6), 0.08, 1.8, madera))
    juego.append(caja('banderola', (3.7, -0.3, 19.2), (0.9, 0.05, 0.5), m('tela', '#d4574a'), 0.02))
    juego += cuerda((-0.5, -0.6, 17.8), (-0.6, -0.6, 10.6), comba=0.0, r=0.03, mat=canamo)
    # el narrador, para la escala, en la pasarela de abajo
    if '--con-figura' in sys.argv:
        juego.append(narrador(loc=(-1.5, -0.3, 6.5), rotz=math.pi / 2))
    # ---- primer plano: rocas oscuras y cuerdas que cuelgan cerca de la cámara
    frente.append(roca('roca_frente_izq', ruido_contorno([(-17, -1.5), (-11, -1.5), (-12.5, 3.5), (-10.6, 8), (-13, 18.5), (-17, 18.5)], rnd, 0.3), -6, 1, m('frente', '#7a5e4e')))
    frente.append(roca('roca_frente_der', ruido_contorno([(17, -1.5), (11.5, -1.5), (12.2, 5), (10.8, 11), (12.5, 18.5), (17, 18.5)], rnd, 0.3), -6, 1, m('frente2', '#6c5446')))
    for x in (-10.2, 9.8, 10.6):
        frente += cuerda((x, -6.5, 18.5), (x + 0.2, -6.5, rnd.uniform(9, 13)), comba=0.0, r=0.05, mat=m('canamo_osc', '#8a7a5a'))
    # ---- vida: agua que baja por la pared del fondo (estática), helechos en las repisas y lianas en capa propia
    v = random.Random(81)
    agua = m('agua', '#a9cbd6'); hoja = m('hoja', '#94b47c'); hoja2 = m('hoja2', '#b3c98f')
    for k in range(3):   # hilo de agua en la pared lejana, con su poza abajo
        fondo.append(caja('agua', (-2.2 + k * 0.18, 11.3, 9.0), (0.12, 0.1, 18), agua))
    fondo.append(esfera('poza', (-2.0, 11.2, 0.0), 1.6, agua, esc=(1.6, 0.4, 0.25)))
    for x, z, w in ((-6.2, 2.3, 2.6), (-6.9, 6.5, 3.4), (-6.4, 10.3, 3.6), (5.8, 3.9, 2.8), (6.6, 8.3, 3.6), (5.9, 12.5, 3.4)):
        for k in range(2):   # helechos en el borde de la repisa
            cx = x + (w / 2 - 0.3) * (1 if x < 0 else -1) * v.uniform(0.4, 1.0); base = Vector((cx, -1.5, z + 0.25))
            for h in range(5):
                a = -0.9 + h * 0.45
                o = esfera('fronda', base + Vector((math.sin(a) * 0.3, 0, 0.25 + 0.1 * math.cos(a))), 0.09, hoja if h % 2 else hoja2, esc=(0.8, 0.5, 3.2))
                o.rotation_euler = (0, a, 0); juego.append(o)
        # lianas: cuelgan del borde de cada repisa (capa propia para que el juego las mezca)
        for k in range(v.randint(1, 2)):
            x0 = x + v.uniform(-w / 2 + 0.3, w / 2 - 0.3); largo = v.uniform(1.6, 3.4)
            pts = [Vector((x0 + 0.15 * math.sin(t * 1.3), -1.85, z - 0.25 - largo * t / 10)) for t in range(11)]
            cu = bpy.data.curves.new('liana', 'CURVE'); cu.dimensions = '3D'; cu.bevel_depth = 0.03
            sp = cu.splines.new('POLY'); sp.points.add(10)
            for i, p in enumerate(pts): sp.points[i].co = (*p, 1)
            o = bpy.data.objects.new('liana', cu); link(o); cu.materials.append(m('tallo', '#7f9a68')); lianas.append(o)
            for i, p in enumerate(pts[1:], 1):
                lado = 1 if i % 2 else -1
                hj = esfera('hoja_liana', p + Vector((0.14 * lado, -0.05, 0)), 0.09, hoja if i % 3 else hoja2, esc=(1.6, 0.4, 0.8))
                hj.rotation_euler = (0, 0.5 * lado, 0); lianas.append(hj)
    capas = dict(fondo=capa(fondo, 'fondo'), juego=capa(juego, 'juego'), frente=capa(frente, 'frente'), torno=capa(torno, 'torno'),
                 lianas=capa(lianas, 'lianas'), pasarela=capa(pasarela, 'pasarela'))
    sol((-0.35, 0.25, -0.9), 3.4); relleno(0.5)
    camara((0, -40, 9.4), (0, 0, 9.4), orto=35)
    solo = next((a.split('=')[1].split(',') for a in sys.argv if a.startswith('--solo=')), None)
    for nom in ('fondo', 'juego', 'frente', 'torno', 'lianas', 'pasarela'):
        if solo and nom not in solo: continue
        for k, c in capas.items(): c.hide_render = (k != nom)
        render(f'/tmp/grietas_{nom}.png')

if __name__ == '__main__':
    escena_grietas()
