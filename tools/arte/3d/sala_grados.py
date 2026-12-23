"""La gente de la sala por grados (círculos 2 a 5), vista desde el Valle (de abajo arriba).
Versión «más gradual» (decisión de Ana, 2026-12-10): la persona aparece solo en el 5.
  2: tronco con bandas de color y una banda tibia; nada humano.
  3: el tronco se abre en ramas desiguales que salen del cuadro; dos bandas tibias.
  4: casi árbol: la misma horquilla, pero la corteza se ablanda (más tibia, más lisa, se inclina un poco) y las bandas
     se funden en una franja ancha del color de su ropa. Ninguna silueta humana, ningún rasgo.
  5: la persona entera, con rasgos, ropa y su objeto.
Cada persona tiene su propio árbol (grosor, bandas, horquilla) para que se reconozca de un grado al siguiente.
NO es material público (enseña el giro).
Uso: python3 sala_grados.py <id> <circulo> <ruta.png> [cara]   (un proceso por render: bpy muere en renders largos)
"""
import sys, os, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import personaje3d as PJ
from lib3d import escena, sol, relleno, camara, render, cilindro, caja, toon, plano
from mancha import mancha

SALA = {
    # Irene es una niña («la cría»; en la silla los pies no le llegan al suelo)
    'irene': dict(altura=1.3, ancho=0.82, cadera=0.98, hombro=0.88, cabeza=1.22, ropa='#3f5a73', pant='#6a5644', piel='#e6b896',
                  pelo='#6a3a24', estilo='largo', lados=True, ojo='#4a3424', zap='#4e3a2e', mandibula=0.2, nariz=0.72, labio='#c07a6e',
                  ancho_cara=0.96, largo_cara=0.98, pestanas=True, ojos=1.14, semilla=401),
    'ada': dict(altura=1.66, ancho=0.96, cadera=1.06, hombro=0.94, cabeza=1.0, ropa='#5f7a64', pant='#4e4a52', piel='#d9a888',
                pelo='#4a2e22', estilo='recogido', mono=True, ojo='#3b2a1e', zap='#3e3430', mandibula=0.38, nariz=0.95, labio='#b87468',
                ancho_cara=0.95, largo_cara=1.05, pestanas=True, ojos=1.0, semilla=402),
    'nora': dict(altura=1.62, ancho=0.92, cadera=1.04, hombro=0.92, cabeza=1.0, ropa='#8a4e5a', pant='#5a5048', piel='#c48f6c',
                 pelo='#b8b0a6', estilo='corto', ojo='#3a281c', zap='#4e3a2e', mandibula=0.34, nariz=0.92, labio='#a86a5e',
                 ancho_cara=0.98, largo_cara=1.0, pestanas=True, ojos=1.0, semilla=403),
    'tomas': dict(altura=1.76, ancho=1.1, cadera=1.04, hombro=1.06, cabeza=1.0, ropa='#53707a', pant='#53707a', piel='#b98262',
                  pelo='#d8d2c8', estilo='corto', ojo='#3a281c', zap='#3e3430', mandibula=0.44, nariz=1.08, labio='#9a6458',
                  ancho_cara=1.02, largo_cara=1.04, ojos=0.95, semilla=404),
    'ruben': dict(altura=1.8, ancho=0.9, cadera=0.98, hombro=0.98, cabeza=0.98, ropa='#b8a98e', pant='#4f5a6a', piel='#e8bc98',
                  pelo='#2e2219', estilo='corto', revuelto=True, ojo='#3b2a1e', zap='#4e3a2e', mandibula=0.36, nariz=1.0, labio='#b87a6a',
                  ancho_cara=0.94, largo_cara=1.06, ojos=1.0, semilla=405),
}
# el árbol de cada uno: radio del tronco, bandas (abajo arriba; 't' = tibia) y horquilla (ángulo, radio, altura de salida)
ARBOL = {
    'irene': dict(r=0.2, bandas=[('#a9c3d9', .45), ('#c7b3d6', .95), ('t', 1.5)], ramas=[(0.12, 0.17, 1.85), (-0.42, 0.11, 1.7)]),
    'ada':   dict(r=0.24, bandas=[('#bcd0b4', .5), ('t', 1.1), ('#e2c79e', 1.6)], ramas=[(-0.18, 0.19, 1.95), (0.5, 0.12, 1.75)]),
    'nora':  dict(r=0.22, bandas=[('#d6b0b8', .38), ('#a9c3d9', .8), ('t', 1.3)], ramas=[(0.3, 0.16, 1.8), (-0.3, 0.14, 2.05)]),
    'tomas': dict(r=0.27, bandas=[('t', .55), ('#a8c4c4', 1.25)], ramas=[(-0.08, 0.22, 2.1), (0.62, 0.1, 1.6)]),
    'ruben': dict(r=0.19, bandas=[('#e2c79e', .35), ('t', .75), ('#c7b3d6', 1.2), ('#bcd0b4', 1.7)], ramas=[(0.22, 0.15, 2.15), (-0.55, 0.09, 1.9)]),
}
TIBIA = '#e8cdb8'; TIBIA2 = '#e9c4a6'

def mezcla(a, b, t):
    ca = [int(a[i:i + 2], 16) for i in (1, 3, 5)]; cb = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return '#' + ''.join('%02x' % round(x + (y - x) * t) for x, y in zip(ca, cb))

pid, circ, ruta = sys.argv[1], int(sys.argv[2]), sys.argv[3]
cara = len(sys.argv) > 4
PJ.ELENCO.update(SALA); P = SALA[pid]; A = ARBOL[pid]
escena(1000, 1400, linea=0); bpy.context.scene.render.film_transparent = False
caja('suelo', (0, 0, -0.02), (8, 8, 0.04), toon('suelo_s', '#d7cdbb'))
caja('fondo', (0, 4, 2), (10, 0.1, 6), toon('muro_s', '#e6ddd0'))

def arbol(grado):
    r = A['r']
    if grado == 2:
        corteza = '#c4b09c'; cilindro('tronco', (0, 0, 2.0), r, 4.0, toon('corteza', corteza), seg=48)
        bandas = A['bandas']
        for k, (col, z) in enumerate(bandas):
            col = TIBIA if col == 't' else col
            cilindro('banda', (0, 0, z), r + 0.005, 0.11, toon('b%d' % k, col), seg=48)
        return
    # 3 y 4: horquilla. En el 4 la corteza se entibia y se alisa, el tronco se inclina un poco (no está quieto como un árbol)
    corteza = '#c9b5a0' if grado == 3 else mezcla('#c9b5a0', '#d8bfa8', 0.6)
    inc = 0.0 if grado == 3 else 0.05
    mt = toon('corteza%d' % grado, corteza)
    cilindro('tronco', (math.sin(inc) * 1.0, 0, 1.0), r + 0.01, 2.05, mt, rot=(0, inc, 0), seg=64 if grado == 4 else 48)
    for a, rr, z0 in A['ramas']:
        a += inc; L_ = 3.2
        cilindro('rama', (math.sin(inc) * z0 + math.sin(a) * L_ / 2, 0, z0 + math.cos(a) * L_ / 2), rr, L_, mt, rot=(0, a, 0), seg=40)
    a, rr, z0 = A['ramas'][1]; a += inc
    cilindro('banda_rama', (math.sin(inc) * z0 + math.sin(a) * 0.5, 0, z0 + math.cos(a) * 0.5), rr + 0.005, 0.08, toon('tibia2', TIBIA2), rot=(0, a, 0), seg=40)
    if grado == 3:
        for k, (col, z) in enumerate(A['bandas']):
            col = TIBIA if col == 't' else col
            cilindro('banda', (math.sin(inc) * z, 0, z), r + 0.015, 0.11, toon('b%d' % k, col), seg=48)
    else:
        # las bandas se funden: una franja ancha y blanda del color de su ropa, aguado, con la tibia encima
        zs = [z for _, z in A['bandas']]; z0_, z1_ = min(zs) - 0.05, max(zs) + 0.05
        franja = mezcla(P['ropa'], corteza, 0.8)
        cilindro('franja', (math.sin(inc) * (z0_ + z1_) / 2, 0, (z0_ + z1_) / 2), r + 0.015, z1_ - z0_, toon('franja', franja), rot=(0, inc, 0), seg=64)
        zt = [z for c, z in A['bandas'] if c == 't'][-1]
        cilindro('tibia', (math.sin(inc) * zt, 0, zt), r + 0.02, 0.16, toon('tibia4', TIBIA), rot=(0, inc, 0), seg=64)

def objeto(nuevos):
    manos = [o.matrix_world.translation for o in nuevos if o.name.startswith('mano')]
    c = sum(manos, manos[0] * 0) / len(manos); x, y, z = c.x, c.y - 0.03, c.z
    if pid == 'irene':   # el vaso de agua
        cilindro('vaso', (x, y, z + 0.06), 0.035, 0.11, plano('vaso', '#d8ecf2'))
        cilindro('agua', (x, y, z + 0.04), 0.032, 0.06, plano('agua', '#a9cfe0'))
    elif pid == 'ada':   # el rollo de cinta amarilla
        cilindro('cinta', (x, y - 0.02, z + 0.03), 0.06, 0.05, toon('cinta', '#e8c64a'), rot=(math.pi / 2, 0, 0))
        cilindro('hueco', (x, y - 0.05, z + 0.03), 0.028, 0.01, plano('hueco', '#8a7a5a'), rot=(math.pi / 2, 0, 0))
    elif pid == 'nora':  # libreta
        caja('libreta', (x, y - 0.02, z + 0.05), (0.15, 0.02, 0.2), toon('libreta', '#d9cbb0'), rot=(0.25, 0, 0))
    elif pid == 'tomas': # escoba, del suelo a por encima de las manos
        cilindro('palo', (x, y - 0.04, (z + 0.35) / 2), 0.015, z + 0.35, toon('palo', '#9a7a52'))
        caja('cepillo', (x, y - 0.04, 0.05), (0.3, 0.06, 0.08), toon('cepillo', '#6a5a48'))
    elif pid == 'ruben': # el paño gris, doblado
        caja('pano', (x, y - 0.02, z + 0.02), (0.2, 0.03, 0.12), toon('pano', '#9a9a98'), rot=(0.15, 0, 0.1))

if circ < 5:
    arbol(circ)
else:
    PJ.POSE = {5: (0.02, -0.08, 0.1), 6: (0.08, -0.18, 0.14), 8: (-0.02, -0.08, 0.1), 9: (-0.08, -0.18, 0.14)}
    antes = set(bpy.data.objects)
    PJ.personaje(pid)
    nuevos = [o for o in bpy.data.objects if o not in antes]
    bpy.context.view_layer.update()
    objeto(nuevos)
sol((0.3, -0.5, -0.6), 3.0); relleno(0.6)
h = P['altura']
if cara:
    camara((0.12, -0.9, h * 0.8), (0, 0, h * 0.89), lente=50)
else:
    if circ == 5: camara((0.12, -0.9 * h, 0.1), (0, 0, 0.5 * h), lente=24)   # la persona llena el cuadro como el tronco
    else: camara((0.15, -1.75, 0.1), (0, 0, 1.02), lente=24)   # desde abajo, como la ve el Valle
render(ruta)
mancha(ruta, ruta, 1.0, semilla=91)
