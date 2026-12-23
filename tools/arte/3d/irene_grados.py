"""Irene por grados (círculos 2 a 5): lámina de progresión de una sola persona de la sala, vista desde el Valle (de abajo
arriba), para validar con Ana el lenguaje de «la piel llega por grados» antes de hacer a Ada, Nora, Tomás y Rubén.
  2: tronco con bandas de color y una banda tibia; nada humano.
  3: el tronco se abre en dos ramas (hombros) que salen del cuadro; dos bandas tibias; la corteza se entibia.
  4: ya es una persona, en un solo tono de sombra; la piel apenas asoma en cara y manos, sin rasgos.
  5: Irene entera: cara con rasgos, manos, ropa, el vaso de agua.
NO es material público (enseña el giro).
Uso: python3 irene_grados.py <circulo> <ruta.png>    (un proceso por círculo: bpy muere en renders largos)
"""
import sys, os, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import personaje3d as PJ
from lib3d import escena, sol, relleno, camara, render, cilindro, esfera, caja, toon, plano
from mancha import mancha

PJ.ELENCO['irene'] = dict(altura=1.68, ancho=0.94, cadera=1.04, hombro=0.94, cabeza=1.0, ropa='#3f5a73', pant='#6a5644', piel='#e6b896',
                          pelo='#6a3a24', estilo='largo', lados=True, ojo='#4a3424', zap='#4e3a2e', mandibula=0.36, nariz=0.9, labio='#c07a6e',
                          ancho_cara=0.96, largo_cara=1.02, pestanas=True, ojos=1.05, semilla=401)
circ, ruta = int(sys.argv[1]), sys.argv[2]
escena(1000, 1400, linea=0); bpy.context.scene.render.film_transparent = False

CORTEZA = '#c4b09c'; TIBIA = '#e8cdb8'; TIBIA2 = '#e9c4a6'
BANDAS = ['#a9c3d9', '#c7b3d6', '#e2c79e']
# el suelo de la sala, lejos: la vemos desde abajo, así que solo un plano pálido al fondo
caja('suelo', (0, 0, -0.02), (8, 8, 0.04), toon('suelo_s', '#d7cdbb'))
caja('fondo', (0, 4, 2), (10, 0.1, 6), toon('muro_s', '#e6ddd0'))

if circ == 2:
    cilindro('tronco', (0, 0, 2.0), 0.2, 4.0, toon('corteza', CORTEZA), seg=48)
    for z, col, h in ((0.45, BANDAS[0], 0.12), (0.95, BANDAS[1], 0.1), (1.5, TIBIA, 0.1)):
        cilindro('banda', (0, 0, z), 0.205, h, toon('b' + col, col), seg=48)
elif circ == 3:
    cilindro('tronco', (0, 0, 1.0), 0.21, 2.0, toon('corteza', '#c9b5a0'), seg=48)
    # se abre en dos ramas desiguales, alto, y las dos salen del cuadro (nada de una Y simétrica que parezca brazos)
    for a, r_, z0 in ((0.12, 0.17, 1.85), (-0.42, 0.11, 1.7)):
        L_ = 3.0
        cilindro('rama', (math.sin(a) * L_ / 2, 0, z0 + math.cos(a) * L_ / 2), r_, L_, toon('corteza3', '#c9b5a0'), rot=(0, a, 0), seg=40)
    cilindro('banda_rama', (math.sin(-0.42) * 0.5, 0, 1.7 + math.cos(-0.42) * 0.5), 0.115, 0.08, toon('tibia2', TIBIA2), rot=(0, -0.42, 0), seg=40)
    for z, col, h in ((0.4, BANDAS[0], 0.12), (0.85, TIBIA, 0.11), (1.15, BANDAS[2], 0.08)):
        cilindro('banda', (0, 0, z), 0.215, h, toon('b' + col, col), seg=48)
else:
    PJ.POSE = {}
    if circ == 5:   # sostiene el vaso con las dos manos, a la altura de la cintura
        PJ.POSE = {5: (0.02, -0.08, 0.1), 6: (0.08, -0.18, 0.26), 8: (-0.02, -0.08, 0.1), 9: (-0.08, -0.18, 0.26)}
    antes = set(bpy.data.objects)
    PJ.personaje('irene')
    nuevos = [o for o in bpy.data.objects if o not in antes]
    bpy.context.view_layer.update()
    RASGOS = ('aleta', 'arco', 'ceja', 'iris', 'labio', 'ojo', 'parpado', 'pestana', 'puente', 'punta')
    if circ == 4:   # en sombra, un solo tono; la piel apenas asoma (cara, cuello, manos) y sin rasgos
        sombra = toon('sombra4', '#9a9096'); piel4 = toon('piel4', '#c4a596')
        for o in nuevos:
            if o.type != 'MESH': continue
            n_ = o.name.lower()
            if any(k in n_ for k in RASGOS): o.hide_render = True; continue
            es_piel = any(k in n_ for k in ('cabeza', 'cuello', 'oreja', 'mano'))
            for i_ in range(len(o.data.materials)): o.data.materials[i_] = piel4 if es_piel else sombra
    else:           # el vaso de agua, entre las dos manos
        manos = [o.matrix_world.translation for o in nuevos if o.name.startswith('mano')]
        c = sum(manos, manos[0] * 0) / len(manos)
        cilindro('vaso', (c.x, c.y - 0.03, c.z + 0.06), 0.035, 0.11, plano('vaso', '#d8ecf2'))
        cilindro('agua', (c.x, c.y - 0.03, c.z + 0.04), 0.032, 0.06, plano('agua', '#a9cfe0'))
sol((0.3, -0.5, -0.6), 3.0); relleno(0.6)
if len(sys.argv) > 3:   # detalle de la cara (para valorar los rasgos), un poco desde abajo
    camara((0.12, -0.9, 1.35), (0, 0, 1.5), lente=50)
else:
    camara((0.15, -1.75, 0.1), (0, 0, 1.02), lente=24)   # desde abajo, como la ve el Valle
render(ruta)
mancha(ruta, ruta, 1.0, semilla=91)
