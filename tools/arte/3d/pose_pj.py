"""Una pose de perfil (poses.py) para un personaje del elenco, con la misma cámara que el narrador de perfil.
Uso: python3 pose_pj.py <pid> <pose> -> /tmp/n3d_pose_<pose>.png"""
import sys, json, bpy
import personaje3d as PJ
from lib3d import escena, sol, relleno, camara, render
pid, n = sys.argv[1], sys.argv[2]
escena(600, 900, linea=0); bpy.context.scene.render.film_transparent = True
PJ.POSE = {int(k): tuple(v) for k, v in json.load(open(sys.argv[3] if len(sys.argv) > 3 else '/tmp/pose.json')).items()}
if PJ.ELENCO[pid].get('brazos') == 'noa':   # Clara no suelta a Noa: los brazos no siguen la pose
    PJ.POSE = {k: v for k, v in PJ.POSE.items() if not 4 <= k <= 9}
PJ.personaje(pid)
import os, math
g_ = math.radians(float(os.environ.get('YSSA_GIRO', 0)))   # gira cámara y sol alrededor del personaje: 0 perfil, 90 frente, -90 espaldas
def _r(x, y): return (x * math.cos(g_) - y * math.sin(g_), x * math.sin(g_) + y * math.cos(g_))
sol((*_r(-0.6, -0.3), -0.75), 3.2); relleno(0.5)
camara((*_r(-6, 0), 0.98), (0, 0, 0.98), orto=2.3)
render(f'/tmp/pj_{pid}_pose_{n}.png' if len(sys.argv) > 3 else f'/tmp/n3d_pose_{n}.png')
