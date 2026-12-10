"""Región de perfil: el borde norte (#69). Una cornisa a lo largo de un acantilado, por encima de una neblina sin
fondo (no se enseña qué hay abajo: en los círculos 0 y 1 nunca se ve el borde de la mesa). Algo pasa de vez en cuando
(«llega, ocurre, se va»): una sombra que barre la pared, en capa propia para que el juego la mueva. Refugios donde
esperar, argollas para tender cuerda en los tramos rotos y un poste con las marcas de las pasadas.
Tres capas + sombra, a 54,86 px por metro. Uso: python3 borde_norte.py -> /tmp/borde_{fondo,juego,frente,sombra}.png
"""
import bpy, math, random, sys, json
from mathutils import Vector
from lib3d import *
from grietas import cuerda, capa, roca, ruido_contorno

def m(n, c, luz_f=0.5): return toon('bn_' + n, c, luz_f=luz_f)
PPU = 1920 / 35; ZC = 9.0
def px(x, z): return [round(960 + x * PPU), round(540 - (z - ZC) * PPU)]

def escena_borde():
    escena(1920, 1080, linea=0); bpy.context.scene.render.film_transparent = True
    rnd = random.Random(52)
    fondo, juego, frente, sombra = [], [], [], []
    geo = dict(px_por_metro=PPU, nota='Px de la imagen 1920x1080. Roca maciza; cornisas = suelo; tramos rotos = se cruzan con cuerda.',
               macizo=[], tramos_rotos=[], refugios=[], argollas=[])
    roca_c = m('roca', '#b39478'); roca_o = m('roca_o', '#8f7462'); hierba = m('hierba', '#a9bd8a'); hierba2 = m('hierba2', '#c4c98e')
    hierro = m('hierro', '#6e6460'); madera = m('madera', '#a08060'); canamo = m('canamo', '#c9b07a')
    # fondo: neblina cálida sin fondo, en bandas muy lavadas, y la pared lejana del otro lado apenas insinuada
    fondo.append(roca('niebla', [(-18, -2), (18, -2), (18, 21), (-18, 21)], 12, 1, plano('bn_niebla', '#f1e6d3')))
    for k in range(7):
        o = caja('banda_niebla', (rnd.uniform(-6, 6), 11, 1 + k * 1.4), (40, 0.1, rnd.uniform(0.6, 1.2)), plano('bn_niebla2', '#ede2cf'))
        o.visible_shadow = False; fondo.append(o)
    fondo.append(roca('otra_pared', ruido_contorno([(9, 9), (18, 9), (18, 20), (11, 20), (10, 15)], rnd, 0.4), 10, 1, plano('bn_lejos', '#e2d0b6')))
    # plano de juego: la roca sube en escalones hacia la derecha (cada escalón es una cornisa) y por debajo se vacía:
    # a la derecha la roca vuela sobre la neblina. Dos tramos rotos (simas) se cruzan con cuerda.
    pasos = [(-18.5, 2.0), (-13.6, 5.0), (-7.2, 8.0), (-0.8, 10.6), (6.8, 13.4), (13.2, 16.0)]   # (x donde empieza, altura)
    def techo(x):
        z = pasos[0][1]
        for xp, zp in pasos:
            if x >= xp: z = zp
        return z
    def fondo_roca(x): return -2.5 if x < -2 else -2.5 + (x + 2) * 0.68
    rotos = [(-4.6, -2.8), (2.2, 3.8)]
    cortes = [-18.5] + sum([[a_, b_] for a_, b_ in rotos], []) + [18.5]
    for t in range(0, len(cortes), 2):
        xa, xb = cortes[t], cortes[t + 1]
        xs = sorted(set([xa, xb] + [xp for xp, _ in pasos if xa < xp < xb] + [xp - 0.001 for xp, _ in pasos if xa < xp - 0.001 < xb]))
        arriba = []
        for x in xs:
            arriba.append((x, techo(x)))
        # aristas de escalón verticales: antes de cada xp, la altura del escalón anterior
        top = []
        for x, z in arriba:
            top.append((x + rnd.uniform(-0.05, 0.05) if xa < x < xb else x, z + rnd.uniform(-0.06, 0.06)))
        n = max(2, int((xb - xa) / 1.5))
        abajo = [(xb - (xb - xa) * k / n, fondo_roca(xb - (xb - xa) * k / n) + (rnd.uniform(-0.3, 0.3) if 0 < k < n else 0)) for k in range(n + 1)]
        pts = top + abajo
        juego.append(roca('acantilado', pts, 0, 3, roca_c if t % 4 == 0 else roca_o)); geo['macizo'].append([px(x, z) for x, z in pts])
        for x0_, z0_ in [(x, z) for x, z in arriba]:
            pass
    for k in range(60):   # estratos: vetas en la cara de la roca para que no sea un bloque liso
        x = rnd.uniform(-18, 18); z = rnd.uniform(-2, 15.5); w = rnd.uniform(0.8, 2.6)
        if any(a_ - 0.2 < x + d < b_ + 0.2 for a_, b_ in rotos for d in (-w / 2, w / 2)): continue
        if not all(fondo_roca(x + d) + 0.35 < z < techo(x + d) - 0.45 for d in (-w / 2, 0, w / 2)): continue
        juego.append(caja('estrato', (x, -1.53, z), (w, 0.05, rnd.uniform(0.06, 0.16)), m('estrato', '#9b7c66'), 0.02, rot=(0, rnd.uniform(-0.06, 0.06), 0)))
    for xa, xb in rotos:
        z = techo(xa - 0.01)
        geo['tramos_rotos'].append(dict(x0=px(xa, z)[0], x1=px(xb, z)[0], y=px(0, z)[1]))
        for x in (xa - 0.3, xb + 0.3):   # argollas a cada lado de la sima
            bpy.ops.mesh.primitive_torus_add(location=(x, -1.9, techo(x) + 0.9), major_radius=0.18, minor_radius=0.04, rotation=(math.pi / 2, 0, 0))
            t_ = bpy.context.object; t_.data.materials.append(hierro); juego.append(t_)
            juego.append(cilindro('estaca', (x, -1.9, techo(x) + 0.4), 0.05, 0.8, hierro))
            geo['argollas'].append(px(x, techo(x) + 0.9))
        juego += cuerda((xa - 0.3, -1.95, z + 0.9), (xa + 0.1, -1.95, z - 1.6), comba=0.1, r=0.03, mat=canamo)   # la vieja, rota
    # labios de cornisa y hierba doblada por el viento en cada escalón
    for i, (xp, zp) in enumerate(pasos):
        xq = pasos[i + 1][0] if i + 1 < len(pasos) else 18.5
        for a_, b_ in [(xp, xq)]:
            segs = [(a_, b_)]
            for ra, rb in rotos:
                segs = sum([[(u, min(v, ra)), (max(u, rb), v)] if u < ra and v > rb else [(u, v)] for u, v in segs], [])
            for u, v in segs:
                if v - u < 0.3: continue
                juego.append(caja('labio', ((u + v) / 2, -1.55, zp - 0.12), (v - u, 0.5, 0.3), m('labio', '#c9ab88'), 0.06))
                for k in range(int((v - u) / 0.9)):
                    x = u + 0.4 + k * 0.9 + rnd.uniform(-0.2, 0.2)
                    for h in range(3):
                        o = esfera('brizna', (x + h * 0.08, -1.9, zp + 0.2), 0.04, hierba if h % 2 else hierba2, esc=(0.6, 0.6, 5)); o.rotation_euler = (0, 0.5, 0)
                        juego.append(o)
    # refugios: nichos excavados donde esperar a que pase (una manta, una lámpara apagada, marcas en la pared)
    for xr, z in ((-7.2, 5.0), (6.8, 10.6), (13.2, 13.4)):   # al pie de cada contrahuella, excavados en la roca del escalón de arriba
        x = xr + 0.8
        juego.append(esfera('nicho', (x, -1.56, z + 0.85), 0.75, plano('bn_nicho', '#6e5848'), esc=(1.0, 0.05, 1.1)))
        juego.append(caja('manta', (x - 0.1, -1.8, z + 0.08), (0.8, 0.5, 0.12), m('manta', '#c98a5a'), 0.04))
        juego.append(cilindro('farol', (x + 0.35, -1.8, z + 0.2), 0.1, 0.3, m('laton', '#d9a84e')))
        geo['refugios'].append(dict(x=px(x, 0)[0], y_suelo=px(0, z)[1], ancho=round(2.2 * PPU)))
    # el poste de las pasadas: palotes tallados en grupos de cinco
    juego.append(cilindro('poste', (-5.5, -1.9, 8.9), 0.12, 1.8, madera))
    for g in range(4):
        for k in range(5 if g < 3 else 2):
            z = 8.4 + g * 0.3
            if k < 4: juego.append(caja('palote', (-5.6 + k * 0.05, -2.05, z), (0.02, 0.02, 0.2), m('tinta', '#4a3a30')))
            else: juego.append(caja('tachon', (-5.53, -2.05, z), (0.24, 0.02, 0.02), m('tinta', '#4a3a30'), rot=(0, 0.6, 0)))
    # la sombra que barre (capa propia): una franja ancha y blanda, oblicua; el juego la pasa de izquierda a derecha
    o = caja('sombra', (0, -2.2, 10), (7, 0.1, 30), plano('bn_sombra', '#5a4a5e'), rot=(0, 0.35, 0)); o.visible_shadow = False; sombra.append(o)
    # primer plano: matas de hierba y una roca en las esquinas, cuerdas tendidas cerca
    frente.append(roca('roca_frente', ruido_contorno([(-18.5, -2.5), (-12, -2.5), (-13.5, 0.6), (-18.5, 1.6)], rnd, 0.3), -6, 1, m('frente', '#7a5e4e')))
    frente.append(roca('roca_frente2', ruido_contorno([(12.5, 20), (18.5, 20), (18.5, 17.5), (15.5, 18.2)], rnd, 0.3), -6, 1, m('frente', '#7a5e4e')))
    for k in range(10):
        x = rnd.choice([-1, 1]) * rnd.uniform(12, 17); z = rnd.uniform(-1.5, 1) if x < 0 else rnd.uniform(17, 19)
        for h in range(6):   # mata de briznas finas inclinadas por el viento
            o = esfera('brizna_f', (x + h * 0.12, -6.5, z + 0.2), 0.12, hierba if h % 2 else hierba2, esc=(0.3, 0.3, 4.5)); o.rotation_euler = (0, 0.35 + 0.08 * h, 0)
            frente.append(o)
    if '--con-figura' in sys.argv:
        from narrador3d import narrador
        juego.append(narrador(loc=(-9.0, -1.4, 5.0), rotz=math.pi / 2))
    capas = dict(fondo=capa(fondo, 'fondo'), juego=capa(juego, 'juego'), frente=capa(frente, 'frente'), sombra=capa(sombra, 'sombra'))
    sol((-0.5, 0.35, -0.8), 2.8); relleno(0.5)
    camara((0, -40, ZC), (0, 0, ZC), orto=35)
    json.dump(geo, open('/tmp/borde_geometria.json', 'w'), indent=1)
    for nom in capas:
        for k, c in capas.items(): c.hide_render = (k != nom)
        render(f'/tmp/borde_{nom}.png')

if __name__ == '__main__':
    escena_borde()
