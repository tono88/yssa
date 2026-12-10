"""La vela de Orla en tres estados (entera, media, cabo) y apagada, para la mano del narrador y la interfaz.
Uso: python3 vela_orla.py <salida>  ->  vela_<estado>.png (256x512, con alfa, pie abajo al centro)"""
import sys, os, bpy
from lib3d import *
from mancha import mancha_capa
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
for nom, alto, llama in (('entera', 1.0, True), ('media', 0.55, True), ('cabo', 0.2, True), ('apagada', 0.55, False)):
    escena(256, 512, linea=0); bpy.context.scene.render.film_transparent = True
    cilindro('plato', (0, 0, 0.03), 0.3, 0.06, toon('plato', '#c9b08a'))
    cilindro('cera', (0, 0, 0.06 + alto / 2), 0.15, alto, toon('cera', '#fff2d8'))
    esfera('goteo', (0.13, -0.05, 0.06 + alto * 0.7), 0.04, toon('cera', '#fff2d8'), esc=(0.6, 0.6, 1.8))
    cilindro('mecha', (0, 0, 0.1 + alto), 0.012, 0.08, plano('mecha', '#3a2a20'))
    if llama:
        esfera('llama', (0, 0, 0.24 + alto), 0.08, plano('llama', '#ffd23a'), esc=(0.75, 0.75, 1.6))
        esfera('nucleo', (0, -0.03, 0.2 + alto), 0.04, plano('nucleo', '#fff6d0'), esc=(0.7, 0.7, 1.4))
    sol((-0.4, 0.5, -0.8), 3.0); relleno(0.5)
    camara((0, -5, 0.7), (0, 0, 0.7), orto=1.6)
    r = f'/tmp/vela_{nom}.png'; render(r); mancha_capa(r, os.path.join(out, f'vela_{nom}.png'), 0.6, 7, fondo=False)
