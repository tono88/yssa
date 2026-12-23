"""Región de perfil: galerías viejas (#69). Tres capas como las grietas del norte.
Roca húmeda en túneles a varios niveles, lumbreras por donde baja una columna de luz, manos de ocre y
escritura en las paredes, nivel inundado abajo, la boca del túnel arriba a la izquierda y el halo ámbar
de la lámpara alrededor del narrador. Uso: python3 galerias.py [--con-figura] -> /tmp/galerias_{fondo,juego,frente,agua_alta,agua_baja,palanca,balsa,senal}.png
"""
import bpy, math, random, sys
from mathutils import Vector
from lib3d import *
from narrador3d import narrador
from grietas import cuerda, capa, roca, ruido_contorno
from camaras3d import mano_plana

def m(n, c): return toon('ga_' + n, c)

SUELOS = []   # contornos (x, z) de la roca del plano de juego, para colisiones

def px(x, z, ppu=1920 / 35, zc=10.0):
    return [round(960 + x * ppu), round(540 - (z - zc) * ppu)]

def escena_galerias():
    escena(1920, 1080, linea=0)
    bpy.context.scene.render.film_transparent = True
    rnd = random.Random(21)
    roca_c = m('roca', '#8a6e5a'); roca_o = m('roca_o', '#5e4a40'); ocre = plano('ga_ocre', '#c98a4a'); tinta = plano('ga_tinta', '#3e3330')
    agua = m('agua', '#6d7f8a'); madera = m('madera', '#a08060'); luz = plano('ga_luz', '#f2dca0')
    fondo, juego, frente = [], [], []
    roca_a = m('roca_a', '#6f5848'); roca_b = m('roca_b', '#7f6757'); musgo = m('musgo', '#9cb48e')
    SUELO = 18.0
    # fondo: la pared del fondo de las galerías, clara y cálida (contrasta con la roca del plano de juego),
    # y arriba el exterior; columnas de luz que bajan de las lumbreras
    fondo.append(roca('pared', [(-18, -2), (18, -2), (18, SUELO), (-18, SUELO)], 8, 1, m('pared', '#c7a88b')))
    fondo.append(roca('cielo', [(-18, SUELO), (18, SUELO), (18, 21), (-18, 21)], 9, 1, m('cielo', '#efe6d2')))
    for k in range(26):   # manchas de humedad en la pared del fondo (planas, sin sombra: que no parezcan repisas)
        o = esfera('humedad', (rnd.uniform(-17, 17), 7.4, rnd.uniform(0, 17)), rnd.uniform(0.5, 1.3), plano('ga_humedad', '#bb9c80'),
                   esc=(rnd.uniform(0.8, 1.6), 0.05, rnd.uniform(0.9, 1.8)))
        o.visible_shadow = False; fondo.append(o)
    for x, z0, z1 in ((-3.5, 6.4, 9.6), (6.0, 11.8, 15.0)):
        o = caja('columna_luz', (x, 7, (z0 + z1) / 2 - 1.2), (1.3, 0.1, z1 - z0 + 2.6), luz); o.visible_shadow = False; fondo.append(o)
    # plano de juego: cuatro bandas de roca con tres galerías entre ellas; las bandas se cortan donde hay pozos,
    # lumbreras o la boca, y algunos tapones cierran galerías (laberinto: se vuelve con habilidades)
    bandas = [(-2.0, 1.0), (4.2, 6.4), (9.6, 11.8), (15.0, SUELO)]
    cortes = {1: [(-9.0, 1.6)], 2: [(8.5, 1.6), (-3.5, 1.2)], 3: [(-13.4, 1.8), (6.0, 1.2)]}
    for i, (z0, z1) in enumerate(bandas):
        xs = [-18.5] + sum([[x - w / 2, x + w / 2] for x, w in sorted(cortes.get(i, []))], []) + [18.5]
        for t in range(0, len(xs), 2):
            xa, xb = xs[t], xs[t + 1]; n = max(2, int((xb - xa) / 1.6))
            arriba = [(xa + (xb - xa) * k / n, z1 + (rnd.uniform(-0.3, 0.3) if (0 < k < n and i < 3) else 0)) for k in range(n + 1)]
            abajo = [(xb - (xb - xa) * k / n, z0 + (rnd.uniform(-0.35, 0.15) if (0 < k < n and i) else 0)) for k in range(n + 1)]
            r_ = roca(f'roca_{i}_{t}', arriba + abajo, 0, 3, roca_a if i % 2 else roca_b); r_.modifiers['bisel'].width = 0.04   # sin canto oscuro (tester 2)
            juego.append(r_); SUELOS.append(('roca', arriba + abajo))
        if i == 3:   # hierba y musgo en el borde de arriba
            juego.append(caja('hierba', (0, -0.2, SUELO + 0.1), (37, 3.1, 0.3), musgo, 0.1))
    for x, z0, z1 in ((14.6, 6.4, 9.6), (-15.6, 11.8, 15.0)):   # tapones de roca
        pts = ruido_contorno([(x - 1.2, z0), (x + 1.4, z0), (x + 1.2, z1), (x - 1.0, z1)], rnd, 0.2)
        r_ = roca('tapon', pts, 0, 3, roca_a); r_.modifiers['bisel'].width = 0.04; juego.append(r_); SUELOS.append(('tapon', pts))
    # escalas en los pozos
    for x, z0, z1 in ((-9.0, 4.2, 6.4), (8.5, 9.6, 11.8)):
        for k in range(int((z1 - z0 + 1.6) / 0.35)):
            juego.append(caja('peldano', (x, -1.6, z0 - 0.6 + k * 0.35), (1.0, 0.08, 0.06), madera))
        for dx in (-0.5, 0.5):
            juego.append(caja('larguero', (x + dx, -1.6, (z0 + z1) / 2 + 0.2), (0.08, 0.08, z1 - z0 + 1.6), madera))
    # manos de ocre y escritura sobre la pared clara (en el plano de juego, delante del fondo)
    for z0, h in ((1.0, 3.2), (6.4, 3.2), (11.8, 3.2)):
        for k in range(4):
            x = rnd.uniform(-14, 14); z = z0 + rnd.uniform(1.0, h - 0.8)
            if z0 == 1.0 and x > 12: x -= 6   # la orilla de la cámara lleva su propia mano
            juego.extend(mano_plana('mano_ocre', (x, -1.45, z), rnd.uniform(0.42, 0.55), ocre, plano_xy=False, rot=rnd.uniform(-0.4, 0.4)))
        for k in range(3):
            x = rnd.uniform(-14, 14); z = z0 + rnd.uniform(1.2, h - 0.5)
            for l in range(3):
                for c in range(rnd.randint(4, 8)):
                    juego.append(caja('signo', (x + c * 0.18, -1.47, z - l * 0.26), (0.1, 0.01, rnd.choice([0.06, 0.12, 0.17])), tinta))
    # nivel inundado (tramo de la mano ocre): el agua va en capas propias (alta y baja) para que el juego la suba y la baje
    AX0, AX1, ALTA, BAJA = -1.5, 11.8, 2.9, 1.45
    agua_alta, agua_baja, palanca, balsa, senal = [], [], [], [], []
    for lista, zs in ((agua_alta, ALTA), (agua_baja, BAJA)):
        lista.append(caja('agua', ((AX0 + AX1) / 2, -0.2, (1.0 + zs) / 2), (AX1 - AX0, 3.2, zs - 1.0), agua))
        lista.append(caja('agua_brillo', ((AX0 + AX1) / 2, -1.65, zs - 0.02), (AX1 - AX0 - 0.4, 0.02, 0.06), plano('ga_brillo', '#dfe9ee')))
    # la mancha: hasta dónde sube el agua (Mara: «mira la pared, no el agua»)
    juego.append(caja('mancha_humeda', ((AX0 + AX1) / 2, -1.44, (1.0 + ALTA + 0.25) / 2), (AX1 - AX0, 0.01, ALTA + 0.25 - 1.0), plano('ga_mancha_h', '#a99a92')))
    juego.append(caja('mancha_linea', ((AX0 + AX1) / 2, -1.46, ALTA + 0.25), (AX1 - AX0, 0.01, 0.09), plano('ga_mancha_l', '#5a6a7a')))
    # la bomba vieja en la orilla izquierda: cuerpo y caño en la capa de juego, palanca aparte (gira en su eje)
    BX = -3.2
    juego.append(cilindro('bomba_cuerpo', (BX, -0.6, 1.0 + 0.6), 0.32, 1.2, m('bomba', '#6a7a8a')))
    juego.append(cilindro('bomba_tapa', (BX, -0.6, 2.25), 0.36, 0.1, m('bomba2', '#55626e')))
    juego.append(cilindro('bomba_cano', (BX + 1.0, -0.6, 1.9), 0.09, 2.0, m('cobre', '#b8704e'), rot=(0, math.pi / 2, 0)))
    juego.append(cilindro('bomba_bajada', (AX0 + 0.25, -0.6, 1.45), 0.09, 0.9, m('cobre', '#b8704e')))
    EJE = (BX, -0.75, 2.3)
    palanca.append(caja('palanca', (BX, -0.75, 2.3 + 0.65), (0.1, 0.1, 1.3), m('palanca', '#8a5a2c'), 0.02))
    palanca.append(esfera('pomo', (BX, -0.75, 2.3 + 1.32), 0.11, m('pomo', '#e05a5a')))
    palanca.append(esfera('eje', EJE, 0.08, m('bomba2', '#55626e')))
    # la balsa de Mara, sobre el agua alta (el juego la mueve en x y la sube y baja con el agua)
    BAX = 2.5
    for t, yy in enumerate((-1.0, -0.45, 0.1)):   # troncos a lo largo, atados: de perfil se lee como plataforma
        balsa.append(cilindro('tronco_balsa', (BAX, yy, ALTA + 0.1 + 0.03 * (t % 2)), 0.17, 2.4, m('balsa' if t != 1 else 'balsa2', '#a8783e' if t != 1 else '#94683a'), rot=(0, math.pi / 2, 0)))
    for dx in (-0.8, 0.0, 0.8):
        balsa.append(caja('atadura', (BAX + dx, -1.2, ALTA + 0.1), (0.07, 0.04, 0.4), m('canamo', '#c9b07a')))
        balsa.append(cilindro('pertiga', (BAX + 0.6, -1.0, ALTA + 1.2), 0.04, 2.6, madera, rot=(0, 0.3, 0)))
    # la cámara de la mano ocre en la otra orilla: hueco oscuro natural en la roca y una mano ocre grande que late
    CX = 13.4
    juego.append(esfera('hueco_camara', (CX, -1.4, 2.45), 1.05, plano('ga_hueco', '#2e2440'), esc=(0.95, 0.05, 1.35)))
    juego.append(esfera('borde_hueco', (CX, -1.38, 2.45), 1.25, m('borde_hueco', '#9a7a6a'), esc=(0.95, 0.04, 1.35)))
    senal.extend(mano_plana('mano_camara', (CX + 1.65, -1.5, 2.5), 0.7, plano('ga_ocre_vivo', '#d8843a'), plano_xy=False, rot=0.1))
    senal.append(caja('mano_suelo', (CX + 1.6, -1.6, 1.03), (0.7, 0.02, 0.06), plano('ga_ocre_vivo', '#d8843a')))
    # la boca arriba a la izquierda: el mismo umbral (anillo de piedras, poste, banderola) y la cuerda que baja
    for i in range(5):
        juego.append(esfera('piedra_boca', (-15.3 + i * 0.95 + (1.9 if i > 1 else 0), -0.3, SUELO + 0.3), 0.36, m('piedra_boca', '#b9b2a4'), esc=(1.2, 1, 0.7)))
    juego.append(cilindro('poste', (-10.9, -0.3, SUELO + 0.9), 0.08, 1.8, madera))
    juego.append(caja('banderola', (-10.4, -0.3, SUELO + 1.5), (0.9, 0.05, 0.5), m('tela', '#d4574a'), 0.02))
    juego += cuerda((-13.4, -0.6, SUELO + 0.3), (-13.4, -0.6, 11.8), comba=0.0, r=0.03, mat=m('canamo', '#c9b07a'))
    # una puerta de paso cerrada en la galería del medio (se abre con una habilidad más adelante)
    juego.append(caja('jamba', (12.0, -0.4, 7.6), (0.25, 0.4, 2.4), madera, 0.03))
    juego.append(caja('jamba', (13.3, -0.4, 7.6), (0.25, 0.4, 2.4), madera, 0.03))
    juego.append(caja('dintel', (12.65, -0.4, 8.9), (1.7, 0.45, 0.25), madera, 0.03))
    juego.append(caja('hoja', (12.65, -0.3, 7.6), (1.1, 0.1, 2.3), m('hoja_p', '#8fa6c9'), 0.02))
    juego.append(cilindro('candado', (12.65, -0.45, 7.3), 0.09, 0.06, m('oro', '#e2b456'), rot=(math.pi / 2, 0, 0)))
    # el narrador con la lámpara en la galería del medio, y su halo ámbar (solo en láminas)
    if '--con-figura' in sys.argv:
        juego.append(narrador(loc=(-1.0, -0.3, 6.4), rotz=math.pi / 2))
        juego.append(esfera('halo', (-0.8, 0.6, 7.3), 1.6, plano('ga_halo', '#e9b86a'), esc=(1.1, 0.05, 1.0)))
        juego.append(esfera('lampara', (-0.75, -0.65, 7.25), 0.09, plano('ga_llama', '#fff0b8')))
    # primer plano: solo en los bordes, para no tapar el juego: dos marcos de entibado y roca oscura en las esquinas
    for x in (-16.2, 16.0):
        for z0 in (1.0, 6.4, 11.8):
            frente.append(caja('poste_e', (x, -5, z0 + 1.6), (0.45, 0.45, 3.2), m('viga', '#6e5240'), 0.05))
            frente.append(caja('dintel_e', (x + (0.9 if x < 0 else -0.9), -5, z0 + 3.1), (2.4, 0.45, 0.4), m('viga', '#6e5240'), 0.05))
    frente.append(roca('esquina_i', ruido_contorno([(-18.5, -2.5), (-12, -2.5), (-13.5, 0.2), (-18.5, 1.6)], rnd, 0.3), -6, 1, m('frente', '#4e3e36')))
    frente.append(roca('esquina_d', ruido_contorno([(18.5, -2.5), (14.5, -2.5), (16.0, 0.2), (18.5, 0.9)], rnd, 0.3), -6, 1, m('frente', '#4e3e36')))
    for x in (-7.2, -1.8, 3.2, 10.4):   # estalactitas bajo la roca del techo, fuera de los pozos
        for z in (9.6, 15.0):
            if rnd.random() < 0.6:
                bpy.ops.mesh.primitive_cone_add(vertices=8, radius1=rnd.uniform(0.2, 0.35), radius2=0.02, depth=rnd.uniform(0.6, 1.2),
                                                location=(x + rnd.uniform(-1, 1), -2.0, z - 0.4), rotation=(math.pi, 0, 0))
                c = bpy.context.object; c.data.materials.append(m('estalac', '#5e4a40')); bpy.ops.object.shade_smooth(); frente.append(c)
    import json
    geo = dict(px_por_metro=1920 / 35, nota='Contornos en px de la imagen 1920x1080 (y hacia abajo). Roca maciza del plano de juego.',
               roca=[dict(tipo=t, puntos=[px(x, z) for x, z in p]) for t, p in SUELOS],
               escalas=[dict(x=px(x, 0)[0], y_arriba=px(0, z1 + 1.0)[1], y_abajo=px(0, z0 - 0.6)[1]) for x, z0, z1 in ((-9.0, 4.2, 6.4), (8.5, 9.6, 11.8))],
               cuerda_boca=dict(x=px(-13.4, 0)[0], y_arriba=px(0, SUELO + 0.3)[1], y_abajo=px(0, 11.8)[1]),
               puerta_cerrada=dict(x=px(12.65, 0)[0], y_suelo=px(0, 6.4)[1], ancho=round(1.3 * 1920 / 36), alto=round(2.4 * 1920 / 36)),
               agua=dict(x0=px(AX0, 0)[0], x1=px(AX1, 0)[0], y_superficie_alta=px(0, ALTA)[1], y_superficie_baja=px(0, BAJA)[1], y_mancha=px(0, ALTA + 0.25)[1]),
               bomba=dict(x=px(BX, 0)[0], y_suelo=px(0, 1.0)[1], eje_palanca=px(EJE[0], EJE[2]), nota_palanca='la capa de la palanca está vertical; gira sobre eje_palanca (-0,9 rad agua baja, +0,9 agua alta)'),
               balsa=dict(x_centro=px(BAX, 0)[0], y_linea_de_agua=px(0, ALTA)[1], ancho=round(2.4 * 1920 / 35), nota='dibujada sobre el agua alta: moverla en x y bajarla con el agua'),
               camara_mano_ocre=dict(x=px(CX, 0)[0], y_suelo=px(0, 1.0)[1], mano=px(CX + 1.65, 2.5)))
    json.dump(geo, open('/tmp/galerias_geometria.json', 'w'), indent=1)
    capas = dict(fondo=capa(fondo, 'fondo'), juego=capa(juego, 'juego'), frente=capa(frente, 'frente'), agua_alta=capa(agua_alta, 'agua_alta'),
                 agua_baja=capa(agua_baja, 'agua_baja'), palanca=capa(palanca, 'palanca'), balsa=capa(balsa, 'balsa'), senal=capa(senal, 'senal'))
    sol((-0.25, 0.3, -0.92), 2.8); relleno(0.45)
    camara((0, -40, 10.0), (0, 0, 10.0), orto=35)   # misma escala que las grietas: el narrador mide lo mismo en todo el Valle
    for nom in capas:
        for k, c in capas.items(): c.hide_render = (k != nom)
        render(f'/tmp/galerias_{nom}.png')

if __name__ == '__main__':
    escena_galerias()
