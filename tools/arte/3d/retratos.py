"""Retratos del cuaderno (#72, #77): busto 256x320 desde el modelo 3D en mancha suelta.
Rejilla de 4 columnas: fila 0 respirar (bucle), fila 1 el gesto del personaje. Mismo formato que el
retrato provisional del diseñador (interfaz.ron, grupo retratos).
Uso: python3 retratos.py narrador clara ari  ->  /tmp/retratos/retrato_<id>.png + retratos.ron
"""
import sys, os, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import anim
from anim import N, PJ
from lib3d import *
from mancha import mancha_capa
from PIL import Image

GESTO = {'narrador': ('mirar_reloj', [0, 2, 3, 6]), 'clara': ('mecer_a_compas', [0, 1, 2, 3]), 'ari': ('cordel', [0, 2, 4, 6]), 'joel': ('nudo', [0, 2, 4, 6])}
ALTURA_CARA = {'narrador': 1.56, 'clara': 1.58, 'ari': 1.09, 'joel': 1.6}
ORTO = {'joel': 0.78}

def render(pid, fr, ruta):
    escena(512, 640, linea=0); bpy.context.scene.render.film_transparent = True
    anim.PERSONAJE = pid
    if pid == 'narrador':
        N.POSE = dict(fr['nodos']); N.CABEZA = fr.get('cabeza', (0, 0, 0)); N.RELOJ = fr.get('reloj', False); N.narrador()
    else:
        PJ.POSE = dict(fr['nodos']); PJ.CABEZA = fr.get('cabeza', (0, 0, 0)); PJ.EXTRA = fr.get('extra', {}); PJ.personaje(pid)
    z = ALTURA_CARA[pid]
    sol((-0.45, 0.6, -0.75), 3.2); relleno(0.5)
    a = math.radians(18)
    camara((4 * math.sin(a), -4 * math.cos(a), z - 0.08), (0, 0, z - 0.12), orto=ORTO.get(pid, 0.62))
    bpy.context.scene.render.filepath = ruta; bpy.ops.render.render(write_still=True)

def retrato(pid, salida):
    resp = anim.respirar()[::2]
    g, idx = GESTO[pid]; gfr = anim.ANIMS_DE[pid][g][0](); gest = [gfr[i] for i in idx]
    hoja = Image.new('RGBA', (1024, 640), (0, 0, 0, 0))
    for fila, frs in enumerate((resp, gest)):
        for k, fr in enumerate(frs):
            r = f'/tmp/rt_{pid}_{fila}_{k}.png'
            render(pid, fr, r)
            mancha_capa(r, r, 0.5, semilla=70, fondo=False)
            hoja.paste(Image.open(r).resize((256, 320), Image.LANCZOS), (k * 256, fila * 320))
    os.makedirs(salida, exist_ok=True)
    hoja.save(os.path.join(salida, f'retrato_{pid}.png'))
    return g

if __name__ == '__main__':
    out = '/tmp/retratos'; ron = []
    for pid in sys.argv[1:]:
        g = retrato(pid, out)
        ron.append(f'''        "retrato_{pid}": {{
            "grupo": "retratos",
            "archivo": "retratos/retrato_{pid}.png",
            "archivo_2x": None,
            "tam": [1024, 640],
            "animacion": {{
                "celda": [256, 320],
                "columnas": 4,
                "respirar": {{ "fila": 0, "cuadros": 4, "fps": 2, "bucle": true }},
                "gesto_{g}": {{ "fila": 1, "cuadros": 4, "fps": 3, "bucle": false }},
            }},
            "nota": "Desde el modelo 3D en mancha suelta (tools/arte/3d/retratos.py). Respirar siempre; cada 6-12 s al azar, el gesto una vez.",
        }},''')
    open(os.path.join(out, 'retratos.ron'), 'a').write('\n'.join(ron) + '\n')
