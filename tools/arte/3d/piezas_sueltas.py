"""Piezas sueltas con alfa para el juego (#69, petición de programación):
- camara_natural_perfil / camara_construida_perfil: las cámaras del Valle vistas de perfil, a la escala de las
  capas de perfil (54,86 px por metro en @1x; también @2x), apoyadas en el suelo (ancla abajo al centro).
- boca_cenital: la boca vista desde arriba para el mapa (óvalo oscuro, anillo de piedras, poste con banderola), ~110x90 px.
Uso: python3 piezas_sueltas.py <pieza> <salida_dir>
"""
import sys, math, bpy
from lib3d import *
import objetos
from mancha import mancha_capa
from PIL import Image

PPU = 1920 / 35          # px por metro en las capas de perfil (grietas.py: orto 35 a 1920 px)

def grupo(objs, esc=1.0, rotz=0.0):
    r = bpy.data.objects.new('g', None); link(r)
    for o in objs: o.parent = r
    r.scale = (esc,) * 3; r.rotation_euler = (0, 0, rotz); return r

def recortar(ruta, margen=6):
    im = Image.open(ruta); b = im.getbbox()
    im = im.crop((max(b[0] - margen, 0), max(b[1] - margen, 0), min(b[2] + margen, im.width), min(b[3] + margen, im.height)))
    im.save(ruta); return im

def perfil(nombre, fabrica, out, rotz=0.0):
    esc = 1.6; orto = 4.0; px = int(orto * PPU * 2)        # @2x
    escena(px, px, linea=0); bpy.context.scene.render.film_transparent = True
    grupo(fabrica(), esc, rotz)
    sol((0.55, 0.45, -0.7), 3.2); relleno(0.5)
    camara((0, -20, orto / 2 - 0.05), (0, 0, orto / 2 - 0.05), orto=orto)
    r = f'{out}/{nombre}@2x.png'; render(r)
    mancha_capa(r, r, 0.7, semilla=21, fondo=False)
    im = recortar(r)
    im.resize((im.width // 2, im.height // 2), Image.LANCZOS).save(f'{out}/{nombre}.png')

def boca_cenital(out):
    escena(880, 720, linea=0); bpy.context.scene.render.film_transparent = True
    objs = objetos.boca()
    for o in objs:   # el hueco no recibe luz: se lee como agujero
        if o.name.startswith('hueco'): o.data.materials.clear(); o.data.materials.append(plano('o_hueco_sin_luz', '#3e3242'))
    for o in [o for o in objs if o.name.startswith('banderola')]:
        objs.remove(o); bpy.data.objects.remove(o)
    # banderola más ancha e inclinada por el viento, para que se lea desde casi arriba
    objs.append(caja('banderola', (0.76, 0.45, 0.84), (0.3, 0.24, 0.02), objetos.m('tela', '#d4574a'), 0.01, rot=(-0.6, 0.2, 0)))
    grupo(objs)
    sol((0.4, 0.5, -0.8), 3.2); relleno(0.5)
    camara((0.12, -3.2, 9.5), (0.12, 0.1, 0), orto=2.4)   # casi cenital, como el mapa
    r = f'{out}/boca_cenital@4x.png'; render(r)
    mancha_capa(r, r, 0.7, semilla=22, fondo=False)
    im = recortar(r, 10)
    s = 110 / im.width
    im.resize((110, round(im.height * s)), Image.LANCZOS).save(f'{out}/boca_cenital.png')

if __name__ == '__main__':
    p, out = sys.argv[1], sys.argv[2]
    if p == 'boca_cenital': boca_cenital(out)
    elif p == 'camara_natural_perfil': perfil(p, objetos.camara_natural, out)
    elif p == 'camara_construida_perfil': perfil(p, objetos.camara_construida, out, rotz=0.45)
