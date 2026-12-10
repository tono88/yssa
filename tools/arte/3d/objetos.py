"""Objetos reconocibles del Valle (#69), modelados en 3D y pintados en mancha suelta:
puertas (paso cerrado / abierto), la boca (umbral único de cambio de vista), cámara natural y construida,
los cinco instrumentos, el punto de guardado (banco del cuaderno). Uso: python3 objetos.py -> /tmp/objetos.png
"""
import bpy, math
from mathutils import Vector
from lib3d import *

def grupo(objs, loc):
    r = bpy.data.objects.new('g', None); link(r)
    for o in objs: o.parent = r
    r.location = loc; return r

M = {}
def m(n, c):
    if n not in M: M[n] = toon('o_' + n, c)
    return M[n]

def puerta(abierta):
    o = []
    o.append(caja('jamba', (-0.55, 0, 0.6), (0.16, 0.2, 1.2), m('madera', '#a08060'), 0.03))
    o.append(caja('jamba', (0.55, 0, 0.6), (0.16, 0.2, 1.2), m('madera', '#a08060'), 0.03))
    o.append(caja('dintel', (0, 0, 1.25), (1.4, 0.24, 0.16), m('madera', '#a08060'), 0.03))
    if abierta:
        h = caja('hoja', (-0.42, -0.4, 0.55), (0.06, 0.8, 1.05), m('hoja_p', '#8fa6c9'), 0.02); o.append(h)
        o.append(caja('umbral', (0, -0.05, 0.01), (0.9, 0.5, 0.02), m('luz', '#f6e3a8')))
    else:
        o.append(caja('hoja', (0, 0, 0.55), (0.94, 0.08, 1.05), m('hoja_p', '#8fa6c9'), 0.02))
        o.append(caja('tabla', (0, -0.06, 0.55), (1.0, 0.04, 0.14), m('madera2', '#7a5a44'), 0.01))
        o.append(cilindro('candado', (0, -0.1, 0.4), 0.07, 0.05, m('oro', '#e2b456'), rot=(math.pi / 2, 0, 0)))
    return o

def boca():
    """El umbral único: un agujero ovalado en el suelo, con anillo de piedras, una cuerda que baja
    y una banderola de tela. Siempre igual en todo el Valle; al cruzarlo la vista gira de cenital a perfil."""
    o = []
    o.append(esfera('hueco', (0, 0, 0.0), 0.62, m('oscuro', '#4a3c4a'), esc=(1.2, 0.85, 0.06)))
    import random; rnd = random.Random(2)
    for i in range(14):
        a = 2 * math.pi * i / 14
        o.append(esfera('piedra', (math.cos(a) * 0.78, math.sin(a) * 0.56, 0.05), rnd.uniform(0.09, 0.13), m('piedra', '#b9b2a4'), esc=(1.2, 1, 0.6)))
    o.append(cilindro('poste', (0.6, 0.45, 0.45), 0.04, 0.9, m('madera', '#a08060')))
    o.append(caja('banderola', (0.75, 0.45, 0.78), (0.28, 0.02, 0.18), m('tela', '#d4574a'), 0.01))
    o.append(cilindro('cuerda', (0.2, 0.05, -0.1), 0.015, 0.5, m('canamo', '#c9b07a'), rot=(0.3, 0.4, 0)))
    return o

def camara_natural():
    o = [esfera('tronco', (0, 0.1, 0.7), 0.55, m('corteza', '#9b7b62'), esc=(1, 0.8, 1.4))]
    o.append(esfera('hueco', (0, -0.33, 0.45), 0.28, m('oscuro', '#4a3c4a'), esc=(0.9, 0.5, 1.2)))
    o.append(esfera('brillo', (0, -0.4, 0.5), 0.08, plano('o_brillo', '#fff2c0')))
    for i in range(3):
        o.append(esfera('raiz', (-0.4 + i * 0.4, -0.25, 0.06), 0.18, m('corteza', '#9b7b62'), esc=(1.2, 1.5, 0.4)))
    # vetas de corteza, dos muñones de rama y musgo arriba: que se lea tronco hueco, no huevo
    for i, x in enumerate((-0.42, -0.2, 0.22, 0.44)):
        o.append(esfera('veta', (x, -0.22 - 0.08 * (abs(x) < 0.3), 0.75 + 0.1 * (i % 2)), 0.07, m('corteza2', '#7e6250'), esc=(0.6, 0.6, 6.5)))
    o.append(cilindro('muñon', (0.5, 0.05, 1.25), 0.08, 0.4, m('corteza', '#9b7b62'), rot=(0, 0.9, 0)))
    o.append(cilindro('muñon', (-0.46, 0.05, 1.05), 0.06, 0.3, m('corteza', '#9b7b62'), rot=(0, -1.0, 0)))
    o.append(esfera('musgo', (0, 0.05, 1.42), 0.34, m('musgo', '#9cb48e'), esc=(1.2, 1, 0.45)))
    return o

def camara_construida():
    o = [caja('caja', (0, 0, 0.45), (1.0, 0.8, 0.9), m('metal', '#c4c9d0'), 0.05)]
    o.append(cilindro('lente', (0, -0.45, 0.6), 0.18, 0.14, m('laton', '#d9a84e'), rot=(math.pi / 2, 0, 0)))
    o.append(cilindro('cristal', (0, -0.53, 0.6), 0.13, 0.02, plano('o_cristal', '#a9c4dc'), rot=(math.pi / 2, 0, 0)))
    o.append(caja('placa', (0.3, -0.41, 0.2), (0.2, 0.02, 0.1), m('laton', '#d9a84e')))
    return o

def taladro():
    o = [cilindro('cuerpo', (0, 0, 0.3), 0.12, 0.5, m('madera', '#a08060'), rot=(0, math.pi / 2, 0))]
    o.append(cilindro('broca', (0.45, 0, 0.3), 0.025, 0.4, m('acero', '#9aa3ad'), rot=(0, math.pi / 2, 0)))
    o.append(caja('mango', (-0.05, 0, 0.12), (0.1, 0.12, 0.35), m('madera2', '#7a5a44'), 0.03))
    o.append(esfera('manivela', (-0.3, 0, 0.3), 0.07, m('oro', '#e2b456')))
    return o

def registrador():
    o = [caja('caja', (0, 0, 0.2), (0.7, 0.45, 0.4), m('verde', '#8fb8b0'), 0.04)]
    o.append(cilindro('rollo', (0, -0.05, 0.43), 0.08, 0.6, m('papel', '#f7efdf'), rot=(0, math.pi / 2, 0)))
    o.append(caja('aguja', (0.1, -0.1, 0.5), (0.02, 0.2, 0.02), m('rojo', '#d4574a')))
    return o

def lampara():
    o = [cilindro('base', (0, 0, 0.06), 0.16, 0.12, m('laton', '#d9a84e'))]
    o.append(esfera('vidrio', (0, 0, 0.3), 0.15, plano('o_llama', '#f6d27a'), esc=(1, 1, 1.3)))
    o.append(cilindro('tapa', (0, 0, 0.52), 0.1, 0.06, m('laton', '#d9a84e')))
    from bpy import ops
    bpy.ops.mesh.primitive_torus_add(location=(0, 0, 0.62), major_radius=0.08, minor_radius=0.015, rotation=(math.pi / 2, 0, 0))
    t = bpy.context.object; t.data.materials.append(m('laton', '#d9a84e')); o.append(t)
    return o

def visor():
    o = [caja('marco', (0, 0, 0.3), (0.6, 0.06, 0.45), m('madera', '#a08060'), 0.02)]
    o.append(caja('placa', (0, -0.04, 0.3), (0.48, 0.02, 0.34), plano('o_placa', '#cfd9e0')))
    o.append(caja('pie', (0, 0.12, 0.05), (0.4, 0.3, 0.06), m('madera2', '#7a5a44'), 0.02))
    return o

def captador():
    o = [cilindro('tubo', (0, 0, 0.35), 0.05, 0.5, m('laton', '#d9a84e'), rot=(0.5, 0, 0))]
    o.append(esfera('copa', (0, -0.15, 0.6), 0.14, m('metal', '#c4c9d0'), esc=(1, 0.5, 1)))
    o.append(cilindro('pie', (0, 0.1, 0.05), 0.16, 0.06, m('madera2', '#7a5a44')))
    o.append(esfera('luz', (0, -0.2, 0.6), 0.05, plano('o_pulso', '#fff2c0')))
    return o

def guardado():
    """Punto de guardado: el banco del cuaderno. Un tocón con el cuaderno abierto y una vela; sentarse aquí
    es «pasar el tiempo» y guarda la partida."""
    o = [cilindro('tocon', (0, 0, 0.25), 0.32, 0.5, m('corteza', '#9b7b62'))]
    o.append(cilindro('anillos', (0, 0, 0.505), 0.3, 0.01, m('madera_c', '#e9d3a8')))
    o.append(caja('cuaderno', (-0.08, 0, 0.53), (0.34, 0.24, 0.03), m('papel', '#f7efdf')))
    o.append(caja('lomo', (-0.08, 0, 0.545), (0.02, 0.24, 0.01), m('rojo', '#d4574a')))
    o.append(cilindro('vela', (0.17, 0.1, 0.6), 0.03, 0.14, m('cera', '#f6efe2')))
    o.append(esfera('llama', (0.17, 0.1, 0.71), 0.025, plano('o_llama', '#f6d27a'), esc=(1, 1, 1.6)))
    return o

PIEZAS = [('Puerta cerrada', lambda: puerta(False)), ('Puerta abierta', lambda: puerta(True)), ('La boca (cambio de vista)', boca),
          ('Punto de guardado', guardado), ('Cámara natural', camara_natural), ('Cámara construida', camara_construida),
          ('Taladro', taladro), ('Registrador', registrador), ('Lámpara', lampara), ('Visor de placas', visor), ('Captador', captador)]

if __name__ == '__main__':
    escena(2400, 1350, linea=0)
    cols = 4
    for i, (n, f) in enumerate(PIEZAS):
        x = (i % cols) * 2.4 - 3.6; y = -(i // cols) * 2.2 + 2.2
        g = grupo(f(), (x, y, 0))
        if i >= 6: g.scale = (1.6,) * 3
    sol((-0.5, 0.7, -0.6), 3.2); relleno(0.5)
    camara((0, -9, 9), (0, 0, 0), orto=10.6)
    render('/tmp/objetos.png')
