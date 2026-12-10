"""Un solo narrador en todas las vistas («el viajero no cambia»): los sprites del mapa cenital y el narrador de
espaldas de la sala salen del mismo modelo 3D que el de perfil (narrador3d.py), en mancha suelta.

Sustituye, con el mismo formato e índices, las filas del narrador en personajes_128/64.png (reposo y caminar en
cuatro direcciones, gesto_mira_reloj) y las hojas narrador_espaldas_256/512.png.

Uso: python3 sprites3d.py cuadro <anim> <dir> <k> <ruta>     (un cuadro a 512 px, alineado: pies en 256,468)
     python3 sprites3d.py espaldas <k> <ruta>                (un cuadro de espaldas a 1024 px, pies en 512,984)
     python3 sprites3d.py montar <hoja128_vieja> <salida_dir> (une los cuadros de /tmp/sp3d en las hojas)
"""
import sys, os, math, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

DIRS = dict(abajo=0.0, arriba=math.pi, izquierda=-math.pi / 2, derecha=math.pi / 2)
ANIMS = [('reposo', 'abajo', 2), ('caminar', 'abajo', 4), ('reposo', 'arriba', 2), ('caminar', 'arriba', 4),
         ('reposo', 'izquierda', 2), ('caminar', 'izquierda', 4), ('reposo', 'derecha', 2), ('caminar', 'derecha', 4),
         ('gesto_mira_reloj', 'abajo', 2)]
PIES = (256, 468)          # en el cuadro de trabajo de 512 (=> 64,117 en 128 y 32,58 en 64)

def pose(anim, k):
    import anim as A, poses as P
    if anim == 'reposo':
        fr = A.respirar()[[0, 4][k]]; return fr['nodos'], fr['cabeza'], False
    if anim == 'caminar':
        return P.POSES[f'caminar_{k + 1}'], (0, 0, 0), False
    fr = A.mirar_reloj()[[2, 4][k]]; return fr['nodos'], fr['cabeza'], fr['reloj']

def proyectar_origen(cam, w, h):
    import bpy
    from bpy_extras.object_utils import world_to_camera_view
    from mathutils import Vector
    bpy.context.view_layer.update()
    co = world_to_camera_view(bpy.context.scene, cam, Vector((0, 0, 0)))
    return co.x * w, (1 - co.y) * h

def alinear(ruta, pies, destino, tam):
    """mueve el cuadro para que los pies caigan en `destino` y añade la sombra de contacto"""
    im = Image.open(ruta).convert('RGBA'); w, h = im.size
    out = Image.new('RGBA', (tam, tam), (0, 0, 0, 0))
    sombra = Image.new('RGBA', (tam, tam), (0, 0, 0, 0)); d = ImageDraw.Draw(sombra)
    rx, ry = tam * 0.11, tam * 0.028
    d.ellipse((destino[0] - rx, destino[1] - ry, destino[0] + rx, destino[1] + ry), fill=(150, 130, 175, 90))
    sombra = sombra.filter(ImageFilter.GaussianBlur(tam / 160))
    out.alpha_composite(sombra)
    lay = Image.new('RGBA', (tam, tam), (0, 0, 0, 0))
    lay.paste(im, (round(destino[0] - pies[0]), round(destino[1] - pies[1])), im)
    out.alpha_composite(lay); out.save(ruta)

FAMILIA = {   # filas de la hoja vieja que se sustituyen: (fila, anim de anim.py, cuadros elegidos)
    'clara': [(9, 'respirar', [0, 4]), (10, 'mecer_a_compas', [1, 5])],
    'ari': [(11, 'respirar', [0, 4]), (12, 'cordel', [2, 4])],
    'edda': [(13, 'respirar', [0, 4]), (14, 'alisar_mantel', [1, 3])],   # reposo_abajo (52) y gesto_en_jarras (56): alisa el mantel
    'mara': [(19, 'respirar', [0, 4]), (20, 'escuchar_pared', [2, 4])],   # reposo_abajo (76) y gesto_brazos_cruzados (80): escucha la pared
    'joel': [(21, 'respirar', [0, 4]), (22, 'nudo', [3, 4])],
    'ilse': [(15, 'respirar', [0, 4]), (16, 'cuadrar_legajos', [2, 3])],   # gesto_acomoda_lentes (64): cuadra los legajos
    'emil': [(17, 'respirar', [0, 4]), (18, 'taza_vacia', [1, 3])],   # gesto_bebe (72): la taza vacía
    'bruno': [(23, 'respirar', [0, 4]), (24, 'saludar', [2, 3])],   # gesto_senala_lista (96): saluda a nadie   # reposo_abajo (84) y gesto_hombros (88): el nudo
}

def cuadro_pj(pid, fila, k, ruta):
    import bpy, anim as A, personaje3d as PJ
    from lib3d import escena, sol, relleno, camara, render
    from mancha import mancha_capa
    _, an, idx = [f for f in FAMILIA[pid] if f[0] == fila][0]
    fr = A.ANIMS_DE[pid][an][0]()[idx[k]]
    escena(512, 512, linea=0); bpy.context.scene.render.film_transparent = True
    PJ.POSE = dict(fr['nodos']); PJ.CABEZA = fr.get('cabeza', (0, 0, 0)); PJ.EXTRA = fr.get('extra', {})
    PJ.personaje(pid)
    sol((-0.45, 0.6, -0.75), 3.2); relleno(0.5)
    cam = camara((0, -4.2, 6.0), (0, 0, 0.85), orto=1.75)
    pies = proyectar_origen(cam, 512, 512)
    render(ruta)
    mancha_capa(ruta, ruta, 0.6, semilla=50 + k % 2, fondo=False)
    alinear(ruta, pies, PIES, 512)

def cuadro(anim, dire, k, ruta, espaldas=False):
    import bpy, narrador3d as N
    from lib3d import escena, sol, relleno, camara, render
    from mancha import mancha_capa
    tam = 1024 if espaldas else 512
    escena(tam, tam, linea=0); bpy.context.scene.render.film_transparent = True
    nodos, cab, reloj = pose(anim, k)
    N.POSE = dict(nodos); N.CABEZA = cab; N.RELOJ = reloj
    N.narrador(rotz=math.pi if espaldas else DIRS[dire])
    if espaldas:   # como lo ve la sala: de espaldas, un poco desde arriba
        sol((0.85, 0.2, -0.5), 3.2); relleno(0.5)   # luz de lado: el pelo no se blanquea
        cam = camara((0, -5.0, 1.9), (0, 0, 0.95), orto=2.05)
    else:          # la misma cámara cenital que las hojas de reposo (anim.VISTAS['cenital'])
        sol((-0.45, 0.6, -0.75), 3.2); relleno(0.5)
        cam = camara((0, -4.2, 6.0), (0, 0, 0.85), orto=1.75)
    pies = proyectar_origen(cam, tam, tam)
    render(ruta)
    mancha_capa(ruta, ruta, 0.6, semilla=50 + k % 2, fondo=False)
    alinear(ruta, pies, (512, 984) if espaldas else PIES, tam)

def reducir(im, tam):
    """reducción con alfa premultiplicado (sin halo oscuro en el borde)"""
    a = np.asarray(im, np.float32) / 255; rgb = a[..., :3] * a[..., 3:4]
    p = Image.fromarray((np.concatenate([rgb, a[..., 3:4]], -1) * 255).astype(np.uint8), 'RGBA').resize((tam, tam), Image.LANCZOS)
    b = np.asarray(p, np.float32) / 255; al = np.clip(b[..., 3:4], 1e-4, 1)
    return Image.fromarray((np.concatenate([np.clip(b[..., :3] / al, 0, 1), b[..., 3:4]], -1) * 255).astype(np.uint8), 'RGBA')

def montar(vieja128, salida):
    os.makedirs(salida, exist_ok=True)
    for tam in (128, 64):
        base = Image.open(vieja128.replace('128', str(tam))).convert('RGBA')
        for fila, (anim, dire, n) in enumerate(ANIMS):
            for c in range(4):   # borra la fila vieja entera
                base.paste(Image.new('RGBA', (tam, tam), (0, 0, 0, 0)), (c * tam, fila * tam))
            for k in range(n):
                im = Image.open(f'/tmp/sp3d/{anim}_{dire}_{k}.png')
                base.paste(reducir(im, tam), (k * tam, fila * tam))
        for pid, filas in FAMILIA.items():
            for fila, an, idx in filas:
                if not os.path.exists(f'/tmp/sp3d/{pid}_{fila}_0.png'): continue
                for c in range(4):
                    base.paste(Image.new('RGBA', (tam, tam), (0, 0, 0, 0)), (c * tam, fila * tam))
                for k in range(len(idx)):
                    base.paste(reducir(Image.open(f'/tmp/sp3d/{pid}_{fila}_{k}.png'), tam), (k * tam, fila * tam))
        base.save(os.path.join(salida, f'personajes_{tam}.png'))
    for tam in (512, 256):
        hoja = Image.new('RGBA', (tam * 2, tam), (0, 0, 0, 0))
        for k in range(2):
            hoja.paste(reducir(Image.open(f'/tmp/sp3d/espaldas_{k}.png'), tam), (k * tam, 0))
        hoja.save(os.path.join(salida, f'narrador_espaldas_{tam}.png'))

if __name__ == '__main__':
    if sys.argv[1] == 'cuadro':
        cuadro(sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5])
    elif sys.argv[1] == 'familia':
        cuadro_pj(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5])
    elif sys.argv[1] == 'espaldas':
        cuadro('reposo', 'arriba', int(sys.argv[2]), sys.argv[3], espaldas=True)
    elif sys.argv[1] == 'montar':
        montar(sys.argv[2], sys.argv[3])
