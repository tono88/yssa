"""Hoja de andar por direcciones (Ana, 2026-12-23: «que el personaje se vea de frente, de espaldas y en diagonal»).
<id>_andar_200x300.png: 9 columnas (de pie, caminar 1-8 de poses.paso) x 5 filas:
  0 perfil mirando a la derecha · 1 de frente (anda hacia quien mira) · 2 de espaldas
  3 diagonal de frente, hacia abajo a la derecha · 4 diagonal de espaldas, hacia arriba a la derecha.
Vista a la altura de los ojos, sin picado. Celdas de 200x300, pies en y 279, en crayón como la hoja de perfil.
Uso: YSSA_IDS=1 python3 andar_hoja.py <salida> [personaje]"""
import sys, os, json, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from poses import POSES
from crayon import crayon_capa
from PIL import Image
AQUI = os.path.dirname(os.path.abspath(__file__))
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
pid = sys.argv[2] if len(sys.argv) > 2 else 'narrador'
COLS = ['reposo'] + [f'caminar8_{k}' for k in range(1, 9)]
FILAS = [('perfil', 0), ('frente', 90), ('espaldas', -90), ('diag_frente', 60), ('diag_espaldas', -60)]   # diagonales a 30° del frente: a 45° se leían como perfil
hoja = Image.new('RGBA', (200 * len(COLS), 300 * len(FILAS)))
for f, (vista, giro) in enumerate(FILAS):
    for c, n in enumerate(COLS):
        if vista != 'perfil' and n.startswith('caminar8_'): n = n.replace('caminar8_', 'caminarF8_')
        env = dict(os.environ, YSSA_GIRO=str(giro))
        pj = f'/tmp/pose_and_{pid}_{os.getpid()}.json'
        json.dump({str(k): v for k, v in POSES[n].items()}, open('/tmp/pose.json' if pid == 'narrador' else pj, 'w'))
        if pid == 'narrador':
            src = f'/tmp/n3d_pose_{n}.png'
            r = subprocess.run(['python3', 'narrador3d.py', f'pose_{n}'], cwd=AQUI, capture_output=True, env=env)
        else:
            src = f'/tmp/pj_{pid}_pose_{n}.png'
            r = subprocess.run(['python3', 'pose_pj.py', pid, n, pj], cwd=AQUI, capture_output=True, env=env)
        if r.returncode: sys.exit(f'falló {vista} {n}: {r.stderr[-400:]}')
        tmp = f'/tmp/and_{pid}_{os.getpid()}.png'
        Image.open(src).convert('RGBA').resize((400, 600), Image.LANCZOS).save(tmp)
        dst = os.path.join(out, f'{pid}_andar_{vista}_{c}.png')
        ids = src[:-4] + '_ids.png'
        crayon_capa(tmp, dst, semilla=50 + c % 3, ids_src=ids if os.path.exists(ids) else None)
        hoja.paste(Image.open(dst).resize((200, 300), Image.LANCZOS), (c * 200, f * 300))
        print(vista, n, flush=True)
    hoja.save(os.path.join(out, f'{pid}_andar_200x300.png'))
