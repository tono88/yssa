"""Región mixta: el instituto y el archivo, en corte de perfil (#69). Tres capas como las grietas y las galerías,
a la misma escala (54,86 px por metro). La planta baja (sala de lectura, puerta del laboratorio) y tres sótanos de
legajos unidos por la escalera del archivo (la boca: solo baja quien sabe qué busca) y el hueco del montacargas.
En el tercer sótano, la trampilla del sótano de la cámara.
Uso: python3 archivo.py [--con-figura] -> /tmp/archivo_{fondo,juego,frente}.png y /tmp/archivo_geometria.json
"""
import bpy, math, random, sys, json
from mathutils import Vector
from lib3d import *
from grietas import cuerda, capa, roca, ruido_contorno

def m(n, c, luz_f=0.5): return toon('ar_' + n, c, luz_f=luz_f)

PPU = 1920 / 35; ZC = 9.3
def px(x, z): return [round(960 + x * PPU), round(540 - (z - ZC) * PPU)]

def escena_archivo():
    escena(1920, 1080, linea=0); bpy.context.scene.render.film_transparent = True
    rnd = random.Random(33)
    fondo, juego, frente = [], [], []
    geo = dict(px_por_metro=PPU, nota='Px de la imagen 1920x1080 (y hacia abajo). Losas y muros macizos del plano de juego.',
               macizo=[], escalones=[], escalas=[], puertas=[])
    madera = m('madera', '#8a6448'); madera_c = m('madera_c', '#b08a62'); piedra = m('piedra', '#a88a70'); losa = m('losa', '#9a7a62')
    yeso = m('yeso', '#dcc6a2'); yeso_s = m('yeso_s', '#bf9f80'); luz = plano('ar_luz', '#f6e2b0'); latón = m('laton', '#d9a84e')
    legajos = [m('leg1', '#c98a5a'), m('leg2', '#b8704e'), m('leg3', '#a9b48e'), m('leg4', '#d8b878'), m('leg5', '#9a8aa8')]
    # --- niveles: planta baja y tres sótanos; losas entre ellos (z0, z1) y huecos (x, ancho) por losa
    TECHO = 18.2
    losas = [(-1.0, 0.4), (3.8, 4.6), (8.0, 8.8), (12.2, 13.0)]
    niveles = [(0.4, 3.8, 'sotano_3'), (4.6, 8.0, 'sotano_2'), (8.8, 12.2, 'sotano_1'), (13.0, TECHO - 0.4, 'planta_baja')]
    huecos = {1: [(-12.0, 2.6), (14.0, 2.0)], 2: [(-12.0, 2.6), (14.0, 2.0)], 3: [(-12.0, 2.6), (14.0, 2.0)]}
    # fondo: el exterior arriba, el yeso cálido de la planta baja y el más oscuro de los sótanos, ventanas con luz
    fondo.append(roca('cielo', [(-18, TECHO), (18, TECHO), (18, 21), (-18, 21)], 9, 1, m('cielo', '#efe6d2')))
    fondo.append(roca('pared_pb', [(-18, 12.6), (18, 12.6), (18, TECHO), (-18, TECHO)], 8, 1, yeso))
    fondo.append(roca('pared_sot', [(-18, -1), (18, -1), (18, 12.6), (-18, 12.6)], 8, 1, yeso_s))
    for x in (-6.0, 0.0, 6.0):   # ventanales altos de la sala de lectura
        o = caja('ventana', (x, 7.4, 15.9), (2.2, 0.1, 3.2), luz); o.visible_shadow = False; fondo.append(o)
        fondo.append(caja('parteluz', (x, 7.3, 15.9), (0.12, 0.1, 3.2), madera_c)); fondo.append(caja('travesano', (x, 7.3, 16.4), (2.2, 0.1, 0.12), madera_c))
    for k in range(20):   # manchas de humedad abajo
        o = esfera('humedad', (rnd.uniform(-17, 17), 7.4, rnd.uniform(0, 11.5)), rnd.uniform(0.4, 1.1), plano('ar_hum', '#b0927a'),
                   esc=(rnd.uniform(0.8, 1.6), 0.05, rnd.uniform(0.8, 1.5))); o.visible_shadow = False; fondo.append(o)
    # estanterías de legajos contra el fondo de cada nivel (en el plano de juego, detrás del narrador)
    for z0, z1, nom in niveles:
        alto = (z1 - z0) - (0.6 if nom != 'planta_baja' else 1.4)
        for x0 in range(-15, 16, 4):
            libres = [(-12.0, 2.6), (14.0, 2.0)] + ([(10.6, 1.6)] if nom == 'planta_baja' else [])
            if any(abs(x0 + 1.5 - hx) < hw / 2 + 1.6 for hx, hw in libres): continue
            juego.append(caja('estante_lado', (x0, 0.8, z0 + alto / 2), (0.15, 0.6, alto), madera))
            juego.append(caja('estante_lado', (x0 + 3.0, 0.8, z0 + alto / 2), (0.15, 0.6, alto), madera))
            n = int(alto / 0.75)
            for f in range(n + 1):
                zf = z0 + 0.1 + f * (alto - 0.1) / n
                juego.append(caja('balda', (x0 + 1.5, 0.8, zf), (3.1, 0.6, 0.07), madera))
                if f < n:   # legajos de lomo, de alturas y colores distintos; algún hueco
                    xx = x0 + 0.15
                    while xx < x0 + 2.85:
                        w = rnd.uniform(0.12, 0.3)
                        if rnd.random() > 0.08:
                            h = rnd.uniform(0.35, 0.6)
                            juego.append(caja('legajo', (xx + w / 2, 0.75, zf + 0.04 + h / 2), (w * 0.9, 0.5, h), rnd.choice(legajos)))
                        xx += w
        if nom == 'planta_baja':   # mesas de lectura con lámparas de pantalla verde
            for x in (-4.0, 3.0):
                juego.append(caja('mesa', (x, -0.4, z0 + 0.8), (3.2, 1.0, 0.12), madera_c))
                for dx in (-1.4, 1.4):
                    juego.append(caja('pata', (x + dx, -0.4, z0 + 0.4), (0.1, 0.1, 0.8), madera))
                juego.append(cilindro('pie_lampara', (x + 0.8, -0.5, z0 + 1.05), 0.03, 0.4, latón))
                juego.append(esfera('pantalla', (x + 0.8, -0.5, z0 + 1.28), 0.2, m('verde', '#7fa58a'), esc=(1.3, 1, 0.55)))
                juego.append(caja('cuaderno', (x - 0.6, -0.5, z0 + 0.88), (0.6, 0.4, 0.04), m('papel', '#f4ead6')))
    # losas (macizas: colisión) con sus huecos
    for i, (z0, z1) in enumerate(losas):
        xs = [-18.5] + sum([[x - w / 2, x + w / 2] for x, w in sorted(huecos.get(i, []))], []) + [18.5]
        for t in range(0, len(xs), 2):
            pts = [(xs[t], z0), (xs[t + 1], z0), (xs[t + 1], z1), (xs[t], z1)]
            juego.append(roca(f'losa_{i}_{t}', pts, 0, 3, losa)); geo['macizo'].append([px(x, z) for x, z in pts])
            juego.append(caja('canto', ((xs[t] + xs[t + 1]) / 2, -1.55, z1 - 0.06), (xs[t + 1] - xs[t], 0.05, 0.12), m('canto', '#c9ab88')))
    # muros exteriores y techo
    for pts in ([(-18.5, -1), (-16.6, -1), (-16.6, TECHO), (-18.5, TECHO)], [(16.6, -1), (18.5, -1), (18.5, TECHO), (16.6, TECHO)],
                [(-18.5, TECHO), (18.5, TECHO), (18.5, TECHO + 0.5), (-18.5, TECHO + 0.5)]):
        juego.append(roca('muro', pts, 0, 3, piedra)); geo['macizo'].append([px(x, z) for x, z in pts])
    juego.append(caja('cornisa', (0, -0.3, TECHO + 0.7), (37.5, 3.2, 0.3), m('teja', '#b8704e'), 0.05))
    # la escalera del archivo: tramos en zigzag por el hueco de la izquierda; arriba, la boca (piedras y banderola)
    for i in range(3):
        zb, zt = losas[i][1], losas[i + 1][1]
        n = 12; sentido = 1 if i % 2 else -1
        for s in range(n):
            x = -12.0 + sentido * (-1.15 + 2.3 * s / (n - 1)); z = zb + (zt - zb) * (s + 0.5) / n
            juego.append(caja('peldano', (x, -0.6, z), (0.45, 1.2, 0.12), madera_c))
            juego.append(caja('contrahuella', (x - sentido * 0.2, -1.21, z - 0.12), (0.05, 0.02, 0.26), madera))
            geo['escalones'].append(px(x - 0.22, z + 0.06) + px(x + 0.22, z + 0.06))
        ang = math.atan2(zt - zb, 2.3) * sentido
        juego.append(caja('zanca', (-12.0, -1.25, (zb + zt) / 2 - 0.15), (math.hypot(2.3, zt - zb) + 0.3, 0.06, 0.22), madera, rot=(0, -ang, 0)))
        juego.append(caja('barandilla', (-12.0, -1.3, (zb + zt) / 2 + 0.85), (math.hypot(2.3, zt - zb), 0.05, 0.06), madera, rot=(0, -ang, 0)))
    for i in range(4):
        juego.append(esfera('piedra_boca', (-13.4 + i * 0.95, -1.4, 13.05), 0.26, m('piedra_boca', '#b9b2a4'), esc=(1.2, 1, 0.6)))
    juego.append(cilindro('poste', (-10.3, -0.5, 13.9), 0.06, 1.8, madera))
    juego.append(caja('banderola', (-9.9, -0.5, 14.5), (0.7, 0.05, 0.4), m('tela', '#d4574a'), 0.02))
    # el montacargas: hueco a la derecha con cables, jaula y torno arriba (lleva a la meseta más adelante)
    for dx in (-0.6, 0.6):
        juego += cuerda((14.0 + dx, -0.8, TECHO - 0.2), (14.0 + dx, -0.8, 0.6), comba=0.0, r=0.03, mat=m('cable', '#6e6460'))
    jz = 5.2
    for dx in (-0.85, 0.85):
        juego.append(caja('jaula_lado', (14.0 + dx, -0.5, jz + 1.1), (0.08, 0.08, 2.2), m('hierro', '#6e6460')))
    for dz in (0.0, 2.2):
        juego.append(caja('jaula_suelo', (14.0, -0.5, jz + dz), (1.8, 1.0, 0.1), m('hierro', '#6e6460')))
    juego.append(cilindro('torno', (14.0, -0.6, TECHO - 0.5), 0.35, 1.6, m('hierro', '#6e6460'), rot=(0, math.pi / 2, 0)))
    geo['montacargas'] = dict(x=px(14.0, 0)[0], y_arriba=px(0, 13.0)[1], y_abajo=px(0, 0.4)[1], jaula_y_suelo=px(0, jz)[1])
    # puertas: laboratorio (planta baja, cerrada hasta el círculo 1) y la trampilla del sótano de la cámara
    def puerta(x, z, nombre, color):
        juego.append(caja('jamba', (x - 0.7, -0.9, z + 1.2), (0.22, 0.4, 2.4), madera))
        juego.append(caja('jamba', (x + 0.7, -0.9, z + 1.2), (0.22, 0.4, 2.4), madera))
        juego.append(caja('dintel', (x, -0.9, z + 2.45), (1.6, 0.45, 0.22), madera))
        juego.append(caja('hoja', (x, -0.8, z + 1.15), (1.2, 0.1, 2.3), m(nombre, color), 0.02))
        juego.append(cilindro('pomo', (x + 0.4, -0.95, z + 1.1), 0.07, 0.06, latón, rot=(math.pi / 2, 0, 0)))
        geo['puertas'].append(dict(id=nombre, x=px(x, 0)[0], y_suelo=px(0, z)[1], ancho=round(1.4 * PPU), alto=round(2.4 * PPU)))
    puerta(10.6, 13.0, 'puerta_del_laboratorio', '#8fa6c9')
    juego.append(caja('rotulo', (10.6, -1.0, 15.9), (1.3, 0.05, 0.35), m('rotulo', '#f4ead6')))
    juego.append(caja('trampilla', (6.0, -0.6, 0.44), (2.0, 1.6, 0.08), m('trampilla', '#7a5a44'), 0.02))
    for dx in (-0.7, 0.7): juego.append(caja('herraje', (6.0 + dx, -0.6, 0.5), (0.25, 1.2, 0.04), m('hierro', '#6e6460')))
    juego.append(cilindro('argolla', (6.0, -0.9, 0.52), 0.12, 0.03, latón))
    geo['puertas'].append(dict(id='sotano_de_la_camara', tipo='trampilla', x=px(6.0, 0)[0], y_suelo=px(0, 0.4)[1], ancho=round(2.0 * PPU)))
    # escaleras de mano corredizas en las estanterías (subir a los legajos altos)
    for x, (z0, z1, _) in ((-6.5, niveles[0]), (2.5, niveles[1]), (-1.5, niveles[2]), (7.0, niveles[3])):
        h = (z1 - z0) - 0.3
        for dx in (-0.3, 0.3):
            juego.append(caja('larguero', (x + dx, -1.7, z0 + h / 2), (0.07, 0.07, h), madera_c, rot=(0, 0.08, 0)))
        for k in range(int(h / 0.35)):
            juego.append(caja('peldano_e', (x + 0.04 * k / 3, -1.72, z0 + 0.3 + k * 0.35), (0.6, 0.05, 0.05), madera_c))
        geo['escalas'].append(dict(x=px(x, 0)[0], y_arriba=px(0, z0 + h)[1], y_abajo=px(0, z0)[1]))
    # luz: bombillas colgadas en los sótanos (frente cálido) y goteo
    for x, z in ((-3.0, 12.2), (8.0, 8.0), (-7.0, 3.8)):
        juego += cuerda((x, -1.0, z), (x, -1.0, z - 0.9), comba=0.0, r=0.015, mat=m('cable', '#6e6460'))
        juego.append(esfera('bombilla', (x, -1.0, z - 1.0), 0.13, plano('ar_bombilla', '#fff0b8')))
    # primer plano: columnas en los bordes, tuberías bajo las losas y la silueta de una lámpara cerca
    for x in (-17.2, 17.2):
        frente.append(caja('columna', (x, -5, 9), (0.9, 0.6, 20), m('columna', '#7a5e4e'), 0.05))
    for z0, z1 in losas[1:]:
        frente.append(cilindro('tuberia', (0, -3.0, z0 - 0.3), 0.12, 37, m('tubo', '#8a6a58'), rot=(0, math.pi / 2, 0)))
    if '--con-figura' in sys.argv:
        from narrador3d import narrador
        juego.append(narrador(loc=(-2.0, -0.3, 8.8), rotz=math.pi / 2))
    capas = dict(fondo=capa(fondo, 'fondo'), juego=capa(juego, 'juego'), frente=capa(frente, 'frente'))
    sol((-0.3, 0.35, -0.9), 2.8); relleno(0.5)
    camara((0, -40, ZC), (0, 0, ZC), orto=35)
    json.dump(geo, open('/tmp/archivo_geometria.json', 'w'), indent=1)
    for nom in ('fondo', 'juego', 'frente'):
        for k, c in capas.items(): c.hide_render = (k != nom)
        render(f'/tmp/archivo_{nom}.png')

if __name__ == '__main__':
    escena_archivo()
