"""Piezas sueltas de las grietas del norte para el salto y la vuelta de la cámara (#69, #67), en capas de
1920×1080 alineadas con las de grietas.py (misma cámara, misma luz, misma mancha):
  pasarela_rota     la pasarela de abajo, partida en el centro: un hueco de ~1,9 m que se salta
  pasarela_rehecha  la misma pasarela rehecha por Joel mientras el narrador miraba: tablas nuevas, cuerda clara, nudos
  huella_nudo       un nudo nuevo en la estaca junto al torno, en la terraza de Joel
  huella_marcas     marcas nuevas en la pared, encima de la terraza de Joel (palotes de colores de las rutas)
Uso: python3 grietas_pasarela.py <salida>   (escribe capa_2d_<pieza>.png y pasarela.json)"""
import bpy, math, random, sys, os, json
from mathutils import Vector
from lib3d import *
from grietas import cuerda, capa, m
from mancha import mancha_capa

A, B, COMBA = Vector((-5.0, -0.3, 6.65)), Vector((4.4, -0.3, 8.45)), 0.9
HA, HB = Vector((-5.0, -0.6, 7.6)), Vector((4.4, -0.6, 9.4))
CORTE = (0.40, 0.60)

def punto(a, b, t, comba):
    return a.lerp(b, t) + Vector((0, 0, -comba * 4 * t * (1 - t)))

def tramo(a, b, comba, t0, t1, r, mat, caida=0.0, lado=0, tablas=None, n=8):
    """cuerda de a a b solo entre t0 y t1; caida hunde el extremo roto (lado -1: el final; 1: el principio)"""
    pts = []
    for i in range(n + 1):
        t = t0 + (t1 - t0) * i / n; p = punto(a, b, t, comba)
        s = i / n if lado < 0 else 1 - i / n
        pts.append(p + Vector((0, 0, -caida * s ** 3)))
    cu = bpy.data.curves.new('cuerda', 'CURVE'); cu.dimensions = '3D'; cu.bevel_depth = r
    sp = cu.splines.new('POLY'); sp.points.add(n)
    for i, p in enumerate(pts): sp.points[i].co = (*p, 1)
    o = bpy.data.objects.new('cuerda', cu); link(o); cu.materials.append(mat); objs = [o]
    if tablas:
        for p in pts[1:-1] if lado == 0 else (pts[1:] if lado < 0 else pts[:-1]):
            objs.append(caja('tabla', p + Vector((0, 0, -0.07)), (0.3, 0.7, 0.12), tablas(), 0.01))
    return objs, pts

def colgajo(p, largo, mat, r=0.035, dx=0.15):
    return cuerda(p, p + Vector((dx, 0, -largo)), comba=0.0, r=r, mat=mat)

def escena_piezas(out):
    escena(1920, 1080, linea=0); bpy.context.scene.render.film_transparent = True
    rnd = random.Random(12)
    canamo = m('canamo', '#c9b07a'); vieja = m('tabla', '#b08a5e'); madera = m('madera', '#a08060')
    nueva_c = m('canamo_nuevo', '#d29a4c'); nueva_t = m('tabla_nueva', '#c7813f'); nudo_m = m('nudo', '#c98b3e')
    piezas = dict(pasarela_rota=[], pasarela_rehecha=[], huella_nudo=[], huella_marcas=[])
    # ---- rota: dos mitades que se hunden un poco en el corte, cabos deshilachados y una tabla colgando
    rota = piezas['pasarela_rota']
    o, pi = tramo(A, B, COMBA, 0.0, CORTE[0], 0.035, canamo, caida=0.18, lado=-1, tablas=lambda: vieja); rota += o
    o, pd = tramo(A, B, COMBA, CORTE[1], 1.0, 0.035, canamo, caida=0.12, lado=1, tablas=lambda: vieja); rota += o
    rota += colgajo(pi[-1], 0.55, canamo, dx=0.12) + colgajo(pi[-1] + Vector((-0.1, 0, 0)), 0.3, canamo, dx=-0.05)
    rota += colgajo(pd[0], 0.45, canamo, dx=-0.1)
    t = caja('tabla_suelta', pd[0] + Vector((-0.05, 0, -0.62)), (0.12, 0.7, 0.34), vieja, 0.01); t.rotation_euler = (0, 0.25, 0); rota.append(t)
    rota += cuerda(pd[0] + Vector((-0.02, 0, 0)), pd[0] + Vector((-0.05, 0, -0.5)), comba=0.0, r=0.025, mat=canamo)
    # pasamanos roto: la mitad izquierda cuelga floja, la derecha cae de su anclaje
    rota += cuerda(HA, HA + Vector((2.6, 0, -2.3)), comba=0.35, r=0.02, mat=canamo)
    rota += cuerda(HB, HB + Vector((-1.9, 0, -2.0)), comba=0.3, r=0.02, mat=canamo)
    # ---- rehecha: cuerda clara, tablas nuevas más juntas (alguna vieja aprovechada), nudos en cada anclaje y pasamanos doble
    re_ = piezas['pasarela_rehecha']
    tabs = iter([nueva_t if rnd.random() > 0.25 else vieja for _ in range(40)])
    o, pts = tramo(A, B, COMBA, 0.0, 1.0, 0.045, nueva_c, tablas=lambda: next(tabs), n=20); re_ += o
    for i, p in enumerate(pts[2:-2:3]):   # ataduras: un nudo cada tres tablas
        re_.append(esfera('atadura', p + Vector((0, -0.38, -0.02)), 0.05, nudo_m))
    re_ += cuerda(HA, HB, comba=0.9, r=0.03, mat=nueva_c)
    re_ += cuerda(HA + Vector((0, 0, 0.45)), HB + Vector((0, 0, 0.45)), comba=0.85, r=0.026, mat=nueva_c)
    for p in (A, B):
        re_.append(cilindro('estaca', p + Vector((0.0, -0.45, 0.5)), 0.07, 1.4, madera))
        re_.append(esfera('nudo_anclaje', p + Vector((0.0, -0.5, 0.35)), 0.13, nudo_m, esc=(1.2, 1, 0.9)))
        re_ += colgajo(p + Vector((0.05, -0.5, 0.3)), 0.4, nueva_c, r=0.018, dx=0.08)
    # ---- huella: un nudo nuevo en una estaca junto al torno (terraza de Joel)
    nu = piezas['huella_nudo']; e = Vector((4.95, -0.5, 12.75))
    nu.append(cilindro('estaca_nudo', e + Vector((0, 0, 0.45)), 0.07, 0.9, madera))
    for i, z in enumerate((0.3, 0.42, 0.54)):   # vueltas de cuerda apretadas a la estaca
        bpy.ops.mesh.primitive_torus_add(location=e + Vector((0, 0, z)), major_radius=0.1, minor_radius=0.045)
        t = bpy.context.object; t.data.materials.append(nueva_c); t.rotation_euler = (0, 0.12 * (i - 1), 0); nu.append(t)
    nu.append(esfera('nudo_grande', e + Vector((0.1, -0.1, 0.48)), 0.1, nudo_m, esc=(1.2, 1, 1)))
    nu += colgajo(e + Vector((0.1, -0.08, 0.55)), 0.5, nueva_c, r=0.02, dx=0.2)
    nu += colgajo(e + Vector((-0.1, -0.08, 0.55)), 0.35, nueva_c, r=0.02, dx=-0.12)
    # ---- huella: palotes en la pared, sobre la terraza de Joel: tres rutas (rojo, azul, ocre) y una de carbón
    ma = piezas['huella_marcas']
    colores = ['#c8473a', '#4f8fc4', '#d39a2a', '#4a3a30']
    for fila, c in enumerate(colores):
        mat = plano(f'marca_{fila}', c); z = 15.6 - fila * 0.78; x0 = 5.5; x = x0
        n = [7, 5, 8, 3][fila]
        for k in range(n):
            if k % 5 == 4:   # el quinto tacha los cuatro anteriores
                ma.append(caja('tacha', (x - 2.5 * 0.2, -1.62, z), (1.0, 0.02, 0.08), mat, 0.0, rot=(0, -0.5, 0))); x += 0.3
            else:
                ma.append(caja('palote', (x + rnd.uniform(-0.03, 0.03), -1.62, z), (0.08, 0.02, 0.6), mat, 0.0, rot=(0, rnd.uniform(-0.1, 0.1), 0))); x += 0.2
    capas = {k: capa(v, k) for k, v in piezas.items()}
    sol((-0.35, 0.25, -0.9), 3.4); relleno(0.5)
    camara((0, -40, 9.4), (0, 0, 9.4), orto=35)
    os.makedirs(out, exist_ok=True)
    for nom in piezas:
        for k, c in capas.items(): c.hide_render = (k != nom)
        r = f'/tmp/grietas_{nom}.png'; render(r)
        mancha_capa(r, os.path.join(out, f'capa_2d_{nom}.png'), 1.0, 4, fondo=False)
    px = lambda p: [round(960 + p.x * 54.86, 1), round(540 + (p.z - 9.4) * 54.86, 1)]   # px del dibujo, y hacia arriba
    json.dump(dict(
        nota='px del dibujo con la y hacia arriba, como assets/mundo/grieta_norte.ron',
        pasarela=dict(de=px(A), a=px(B)),
        rota=dict(mitad_izquierda=dict(de=px(A), a=px(pi[-1])), mitad_derecha=dict(de=px(pd[0]), a=px(B)),
                  hueco_px=round((pd[0].x - pi[-1].x) * 54.86, 1)),
        huella_nudo=px(e + Vector((0, 0, 0.45))), huella_marcas=dict(de=px(Vector((5.3, 0, 13.0))), a=px(Vector((7.6, 0, 16.0))))),
        open(os.path.join(out, 'pasarela.json'), 'w'), indent=1)

if __name__ == '__main__':
    escena_piezas(sys.argv[1])
