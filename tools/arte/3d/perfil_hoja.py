"""Hojas de perfil (#69) en crayón (Ana, 2026-12-23): renderiza las poses de poses.py con el modelo 3D
(narrador3d o personaje3d), pasa cada cuadro a crayón al doble del tamaño de juego (400x600) y monta:
  <id>_perfil_hoja_200x300.png    8 celdas: reposo, caminar 1-4, saltar, trepar 1-2  (la que lee el motor hoy)
  <id>_perfil_hoja12_200x300.png 12 celdas: reposo, caminar 1-8, saltar, trepar 1-2  (andar en 8 tiempos)
  <id>_perfil_<pose>.png          cada cuadro a 400x600
Celdas de 200x300, pies en y 279, mirando a la derecha.
Uso: python3 perfil_hoja.py <salida> [personaje]   (sin personaje: el narrador)"""
import sys, os, json, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from poses import POSES
from crayon import crayon_capa
from PIL import Image
AQUI = os.path.dirname(os.path.abspath(__file__))
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
pid = sys.argv[2] if len(sys.argv) > 2 else 'narrador'
ORDEN12 = ['reposo'] + [f'caminar8_{k}' for k in range(1, 9)] + ['saltar', 'trepar_1', 'trepar_2']
ORDEN8 = ['reposo', 'caminar8_1', 'caminar8_3', 'caminar8_5', 'caminar8_7', 'saltar', 'trepar_1', 'trepar_2']
NOMBRE = {f'caminar8_{k}': f'caminar_{k}' for k in range(1, 9)}
cuadro = {}
for i, n in enumerate(ORDEN12):
    pj = f'/tmp/pose_{pid}_{os.getpid()}.json'
    json.dump({str(k): v for k, v in POSES[n].items()}, open('/tmp/pose.json' if pid == 'narrador' else pj, 'w'))
    if pid == 'narrador':
        r_ = subprocess.run(['python3', 'narrador3d.py', f'pose_{n}'], cwd=AQUI, capture_output=True)
        src = f'/tmp/n3d_pose_{n}.png'
    else:
        r_ = subprocess.run(['python3', 'pose_pj.py', pid, n, pj], cwd=AQUI, capture_output=True)
        src = f'/tmp/pj_{pid}_pose_{n}.png'
    if r_.returncode: sys.exit(f'falló {n}: {r_.stderr[-400:]}')   # nunca montar un render viejo
    tmp = f'/tmp/ph_{pid}_{os.getpid()}.png'
    Image.open(src).convert('RGBA').resize((400, 600), Image.LANCZOS).save(tmp)
    r = os.path.join(out, f'{pid}_perfil_{NOMBRE.get(n, n)}.png')
    crayon_capa(tmp, r, semilla=50 + i % 3, ids_src=src[:-4] + '_ids.png' if os.path.exists(src[:-4] + '_ids.png') else None)   # tres semillas que se alternan: el trazo «vibra» como dibujado a mano
    cuadro[n] = Image.open(r); print(n, flush=True)
for orden, nombre in ((ORDEN8, 'hoja'), (ORDEN12, 'hoja12')):
    h = Image.new('RGBA', (200 * len(orden), 300))
    for k, n in enumerate(orden): h.paste(cuadro[n].resize((200, 300), Image.LANCZOS), (k * 200, 0))
    h.save(os.path.join(out, f'{pid}_perfil_{nombre}_200x300.png'))
