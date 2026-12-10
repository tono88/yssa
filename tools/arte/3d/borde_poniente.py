"""Región mixta: el borde poniente (#69), de perfil. A la izquierda, el hospital de lonas; el puente de la carpintería
sobre una zanja, al que le faltan tablones (madera_y_espera); el taller de Arno en dos alturas; la línea de la cuadrilla
(cuerda con banderas) y, a la derecha, la rama: un tronco enorme tumbado, de corteza con bandas, con andamios, sierras
y el corte con resina ámbar. Nada humano legible.
Tres capas a 54,86 px por metro. Uso: python3 borde_poniente.py -> /tmp/poniente_{fondo,juego,frente}.png
"""
import bpy, math, random, sys, json
from mathutils import Vector
from lib3d import *
from grietas import cuerda, capa, roca, ruido_contorno

def m(n, c, luz_f=0.5): return toon('bp_' + n, c, luz_f=luz_f)
PPU = 1920 / 35; ZC = 9.0
def px(x, z): return [round(960 + x * PPU), round(540 - (z - ZC) * PPU)]

def escena_poniente():
    escena(1920, 1080, linea=0); bpy.context.scene.render.film_transparent = True
    rnd = random.Random(61)
    fondo, juego, frente = [], [], []
    geo = dict(px_por_metro=PPU, nota='Px de la imagen 1920x1080 (y hacia abajo).', macizo=[], plataformas=[], escalas=[], puertas=[])
    tierra = m('tierra', '#b89a78'); tierra2 = m('tierra2', '#a3866a'); madera = m('madera', '#a08060'); madera_o = m('madera_o', '#7a5a44')
    lona = m('lona', '#e6d6b8'); lona2 = m('lona2', '#d4a58a'); corteza = m('corteza', '#9c8574', 0.2); corteza2 = m('corteza2', '#87705f', 0.15)
    canamo = m('canamo', '#c9b07a'); hierro = m('hierro', '#6e6460'); resina = plano('bp_resina', '#e2a94e')
    SUELO = 3.0
    # fondo: cielo de la tarde (el poniente), lomas lejanas y otras ramas tumbadas, pálidas
    fondo.append(roca('cielo', [(-18, -2), (18, -2), (18, 21), (-18, 21)], 12, 1, plano('bp_cielo', '#f3e3c8')))
    fondo.append(roca('franja', [(-18, 9), (18, 9), (18, 12.5), (-18, 12.5)], 11.5, 1, plano('bp_franja', '#f6dcb4')))
    fondo.append(roca('lomas', ruido_contorno([(-18, -2), (18, -2), (18, 5.5), (9, 6.4), (0, 5.2), (-9, 6.8), (-18, 5.6)], rnd, 0.3), 10, 1, plano('bp_lomas', '#e3cfae')))
    for x, z, r in ((-9, 7.2, 1.6), (12, 6.8, 1.2)):
        o = cilindro('rama_lejos', (x, 10.5, z), r, 26, plano('bp_rama_lejos', '#d9c3a6'), rot=(0, math.pi / 2, 0.08)); o.visible_shadow = False; fondo.append(o)
    # suelo con la zanja del puente
    zanja = (-13.0, -9.8)
    for a, b in ((-18.5, zanja[0]), (zanja[1], 18.5)):
        pts = ruido_contorno([(a, -2.5), (b, -2.5), (b, SUELO), (a, SUELO)], rnd, 0.0)
        pts = [(x, z + (rnd.uniform(-0.08, 0.08) if z == SUELO and -18 < x < 18 else 0)) for x, z in pts]
        juego.append(roca('suelo', pts, 0, 3, tierra)); geo['macizo'].append([px(x, z) for x, z in pts])
        juego.append(caja('hierba', ((a + b) / 2, -1.2, SUELO + 0.08), (b - a, 0.6, 0.18), m('hierba', '#a9bd8a'), 0.05))
    juego.append(roca('fondo_zanja', [(zanja[0], -2.5), (zanja[1], -2.5), (zanja[1], -0.8), (zanja[0], -0.8)], 0.8, 1.2, tierra2))
    # el puente de la carpintería: dos caballetes, largueros y solo algunos tablones (faltan: se tienden con madera_y_espera)
    for x in zanja:
        juego.append(caja('caballete', (x, -0.8, SUELO - 0.6), (0.25, 0.25, 1.6), madera_o))
    juego.append(caja('larguero', ((zanja[0] + zanja[1]) / 2, -0.5, SUELO - 0.05), (zanja[1] - zanja[0] + 0.6, 0.12, 0.12), madera_o))
    juego.append(caja('larguero', ((zanja[0] + zanja[1]) / 2, -1.6, SUELO - 0.05), (zanja[1] - zanja[0] + 0.6, 0.12, 0.12), madera_o))
    for k, x in enumerate([zanja[0] + 0.3 + i * 0.36 for i in range(9)]):
        if k in (2, 3, 4, 6): continue   # huecos
        juego.append(caja('tablon', (x, -1.05, SUELO + 0.05), (0.3, 1.3, 0.08), madera))
    juego.append(caja('pila_tablones', (-8.6, -1.0, SUELO + 0.25), (1.2, 0.8, 0.5), madera))
    geo['puertas'].append(dict(id='puente_de_la_carpinteria', x0=px(zanja[0], 0)[0], x1=px(zanja[1], 0)[0], y=px(0, SUELO)[1]))
    # el hospital: dos lonas tendidas sobre palos, catres y un farol
    for x, w, c in ((-16.6, 3.0, lona), (-14.6, 2.0, lona2)):
        for dx in (-w / 2, w / 2):
            juego.append(cilindro('palo', (x + dx, -0.3, SUELO + 1.1), 0.05, 2.2, madera))
        bpy.ops.mesh.primitive_cylinder_add(vertices=3, radius=w * 0.62, depth=2.0, location=(x, -0.3, SUELO + 1.6), rotation=(math.pi / 2, 0, math.pi / 2))
        t = bpy.context.object; t.rotation_euler = (math.pi / 2, 0, 0); t.scale = (1.0, 0.7, 1.0); t.data.materials.append(c); juego.append(t)
        juego.append(caja('catre', (x, -1.0, SUELO + 0.35), (w * 0.7, 0.6, 0.1), m('manta', '#c98a5a'), 0.03))
    juego.append(caja('cruz', (-16.6, -1.4, SUELO + 1.9), (0.5, 0.03, 0.14), m('rojo', '#d4574a')))
    juego.append(caja('cruz', (-16.6, -1.4, SUELO + 1.9), (0.14, 0.03, 0.5), m('rojo', '#d4574a')))
    # el taller de Arno: dos alturas, escalera de mano, banco, controlador de corte en la pared
    tx0, tx1 = -6.8, -1.2
    for x in (tx0, tx1):
        juego.append(caja('poste', (x, -0.6, SUELO + 2.6), (0.25, 0.25, 5.2), madera_o))
    juego.append(caja('piso', ((tx0 + tx1) / 2, -0.6, SUELO + 2.7), (tx1 - tx0 + 0.3, 2.4, 0.25), madera))
    geo['plataformas'].append(px(tx0, SUELO + 2.82) + px(tx1 + 0.15, SUELO + 2.82))
    juego.append(caja('tejado', ((tx0 + tx1) / 2, -0.6, SUELO + 5.4), (tx1 - tx0 + 1.2, 2.6, 0.2), m('teja', '#b8704e'), rot=(0, 0.08, 0)))
    geo['plataformas'].append(px(tx0 - 0.4, SUELO + 5.5) + px(tx1 + 0.6, SUELO + 5.5))
    juego.append(caja('pared_taller', ((tx0 + tx1) / 2, 0.9, SUELO + 2.6), (tx1 - tx0, 0.1, 5.2), m('tabla_fondo', '#c9a882')))
    for k in range(int((2.7) / 0.35)):
        juego.append(caja('peldano', (tx1 - 0.6, -1.4, SUELO + 0.2 + k * 0.35), (0.6, 0.05, 0.05), madera))
    for dx in (-0.3, 0.3): juego.append(caja('larguero_e', (tx1 - 0.6 + dx, -1.4, SUELO + 1.4), (0.06, 0.06, 2.9), madera))
    geo['escalas'].append(dict(x=px(tx1 - 0.6, 0)[0], y_arriba=px(0, SUELO + 2.85)[1], y_abajo=px(0, SUELO)[1]))
    juego.append(caja('banco', (-4.6, -0.8, SUELO + 0.5), (2.2, 0.8, 0.1), madera)); juego.append(caja('banco_pata', (-4.6, -0.8, SUELO + 0.25), (2.0, 0.6, 0.5), madera_o))
    juego.append(caja('controlador', (-3.4, 0.8, SUELO + 1.5), (0.7, 0.2, 0.9), m('verde', '#8fb8b0'), 0.04))
    juego.append(cilindro('dial', (-3.4, 0.65, SUELO + 1.65), 0.16, 0.05, m('laton', '#d9a84e'), rot=(math.pi / 2, 0, 0)))
    for k in range(3): juego.append(cilindro('herramienta', (-5.8 + k * 0.4, 0.75, SUELO + 4.0), 0.03, 0.7, hierro))
    # la línea de la cuadrilla: cuerda con banderas entre dos estacas (no se pasa mientras cortan)
    for x in (0.6, 1.6):
        juego.append(cilindro('estaca', (x, -1.2, SUELO + 0.6), 0.06, 1.2, madera))
    juego += cuerda((0.6, -1.2, SUELO + 1.1), (1.6, -1.2, SUELO + 1.1), comba=0.08, r=0.02, mat=canamo)
    for k in range(3): juego.append(caja('bandera', (0.8 + k * 0.3, -1.22, SUELO + 0.95), (0.14, 0.02, 0.18), m('rojo', '#d4574a')))
    geo['puertas'].append(dict(id='linea_de_la_cuadrilla', x=px(1.1, 0)[0], y_suelo=px(0, SUELO)[1]))
    # la rama: tumbada de x=3 hasta fuera de cuadro; corteza con bandas; un corte con resina; andamios y sierras
    RZ, RR = SUELO + 3.4, 3.4
    juego.append(cilindro('rama', (14.0, 0.6, RZ), RR, 22, corteza, rot=(0, math.pi / 2, 0), seg=48))
    juego.append(esfera('rama_punta', (3.0, 0.6, RZ), RR, corteza, esc=(0.45, 1, 1)))
    for i, x in enumerate((7.5, 11.0, 15.5)):
        juego.append(cilindro(f'banda_{i}', (x, 0.6, RZ), RR + 0.08, 1.0, m(f'banda_{i}', ['#c7b3d6', '#a9c3d9', '#e2c79e'][i], 0.3), rot=(0, math.pi / 2, 0), seg=48))
    for k in range(14):   # vetas de corteza
        x = rnd.uniform(4.0, 18); a = rnd.uniform(-0.9, 0.9)
        juego.append(caja('veta', (x, 0.6 - math.cos(a) * RR - 0.02, RZ + math.sin(a) * RR), (rnd.uniform(1.2, 3), 0.08, 0.1), corteza2, 0.03))
    geo['macizo'].append([px(3.0 + RR * 0.45 * math.cos(t), RZ + RR * math.sin(t)) for t in [i * math.pi / 8 for i in range(4, 13)]] +
                         [px(18.5, RZ - RR), px(18.5, RZ + RR)])
    # el corte: una muesca con resina ámbar que gotea
    juego.append(esfera('corte', (9.3, -2.85, RZ + 1.2), 0.75, m('corte', '#e9d3a8'), esc=(0.6, 0.15, 1.1)))
    for k in range(3): juego.append(esfera('resina', (9.15 + k * 0.15, -2.95, RZ + 0.3 - k * 0.35), 0.1, resina, esc=(0.8, 0.5, 1.6)))
    # andamio de la cuadrilla contra la rama, con su plataforma y la sierra de dos mangos colgada
    for x in (6.0, 8.4):
        juego.append(caja('pie_andamio', (x, -3.4, SUELO + 2.2), (0.18, 0.18, 4.4), madera_o))
    juego.append(caja('plataforma', (7.2, -3.4, SUELO + 4.3), (2.8, 0.9, 0.15), madera)); geo['plataformas'].append(px(5.8, SUELO + 4.38) + px(8.6, SUELO + 4.38))
    juego.append(caja('sierra', (7.2, -3.6, SUELO + 3.5), (2.2, 0.03, 0.25), hierro, 0.01))
    for dx in (-1.15, 1.15): juego.append(cilindro('mango', (7.2 + dx, -3.6, SUELO + 3.5), 0.05, 0.4, madera))
    for k in range(int(4.3 / 0.38)):
        juego.append(caja('peldano_a', (6.0, -3.55, SUELO + 0.3 + k * 0.38), (0.5, 0.05, 0.05), madera))
    geo['escalas'].append(dict(x=px(6.0, 0)[0], y_arriba=px(0, SUELO + 4.4)[1], y_abajo=px(0, SUELO)[1]))
    juego.append(caja('cuña', (4.6, -3.2, SUELO + 0.3), (0.8, 0.5, 0.6), madera, rot=(0, 0.3, 0)))
    # primer plano: cañas y una lona suelta en los bordes
    for k in range(14):
        x = rnd.choice([-1, 1]) * rnd.uniform(14.5, 17.5)
        o = esfera('cana', (x, -6.5, SUELO - 1 + rnd.uniform(0, 1.5)), 0.12, m('cana', '#b9b07a'), esc=(0.4, 0.4, 9)); o.rotation_euler = (0, rnd.uniform(-0.2, 0.3), 0)
        frente.append(o)
    frente.append(roca('tierra_frente', ruido_contorno([(-18.5, -2.5), (18.5, -2.5), (18.5, -0.6), (-18.5, -0.2)], rnd, 0.2), -6, 1, m('frente', '#8a6a52')))
    if '--con-figura' in sys.argv:
        from narrador3d import narrador
        juego.append(narrador(loc=(-0.5, -1.4, SUELO), rotz=math.pi / 2))
    capas = dict(fondo=capa(fondo, 'fondo'), juego=capa(juego, 'juego'), frente=capa(frente, 'frente'))
    sol((-0.5, 0.35, -0.75), 2.9); relleno(0.5)
    camara((0, -40, ZC), (0, 0, ZC), orto=35)
    json.dump(geo, open('/tmp/poniente_geometria.json', 'w'), indent=1)
    for nom in capas:
        for k, c in capas.items(): c.hide_render = (k != nom)
        render(f'/tmp/poniente_{nom}.png')

if __name__ == '__main__':
    escena_poniente()
