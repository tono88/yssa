"""Una pose de perfil (poses.py) para un personaje del elenco, con la misma cámara que el narrador de perfil.
Uso: python3 pose_pj.py <pid> <pose> -> /tmp/n3d_pose_<pose>.png"""
import sys, json, bpy
import personaje3d as PJ
from lib3d import escena, sol, relleno, camara, render
pid, n = sys.argv[1], sys.argv[2]
escena(600, 900, linea=0); bpy.context.scene.render.film_transparent = True
PJ.POSE = {int(k): tuple(v) for k, v in json.load(open('/tmp/pose.json')).items()}
PJ.personaje(pid)
sol((-0.6, -0.3, -0.75), 3.2); relleno(0.5)
camara((-6, 0, 0.98), (0, 0, 0.98), orto=2.3)
render(f'/tmp/n3d_pose_{n}.png')
