"""Hoja del narrador de perfil (#69): renderiza las poses de poses.py con narrador3d y monta
narrador_perfil_<pose>.png (600x900), la hoja de 8 cuadros y la versión de 200x300.
Uso: python3 perfil_hoja.py <salida> [personaje]   (sin personaje: el narrador)"""
import sys, os, json, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from poses import POSES
from mancha import mancha_capa
from PIL import Image
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
pid = sys.argv[2] if len(sys.argv) > 2 else 'narrador'
fr = []
for n, p in POSES.items():
    json.dump({str(k): v for k, v in p.items()}, open('/tmp/pose.json' if pid == 'narrador' else f'/tmp/pose_{pid}.json', 'w'))
    if pid == 'narrador':
        subprocess.run(['python3', 'narrador3d.py', f'pose_{n}'], cwd=os.path.dirname(os.path.abspath(__file__)), capture_output=True)
    else:
        subprocess.run(['python3', 'pose_pj.py', pid, n, f'/tmp/pose_{pid}.json'], cwd=os.path.dirname(os.path.abspath(__file__)), capture_output=True)
    r = os.path.join(out, f'{pid}_perfil_{n}.png')
    mancha_capa(f'/tmp/n3d_pose_{n}.png' if pid == 'narrador' else f'/tmp/pj_{pid}_pose_{n}.png', r, 0.6, semilla=50, fondo=False)
    fr.append(Image.open(r)); print(n, flush=True)
h = Image.new('RGBA', (600 * len(fr), 900))
for k, im in enumerate(fr): h.paste(im, (k * 600, 0))
h.save(os.path.join(out, f'{pid}_perfil_hoja.png'))
h.resize((200 * len(fr), 300), Image.LANCZOS).save(os.path.join(out, f'{pid}_perfil_hoja_200x300.png'))
