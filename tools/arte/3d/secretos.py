"""Secretos de sala (#76): piezas pequeñas de perfil, en mancha suelta, sin halo, a la escala de las capas de perfil
(54,86 px por metro @1x). Cada pieza sale con su id como nombre: <id>.png (@1x) y <id>@2x.png, con alfa.
El encuadre es fijo y el ancla es el punto (0, 0) del mundo (pie de la pieza, o el clavo en las de pared): va en
secretos.ron junto con el tamaño. Nada se lee como objeto humano de la sala: todo es de la gente del Valle.
Uso: python3 secretos.py <salida> [id ...]
"""
import sys, os, math, random, json
import bpy
from mathutils import Vector
from lib3d import *
from mancha import mancha_capa
from grietas import cuerda
from PIL import Image

PPU = 1920 / 35
M = {}
def t(n, c):
    if n not in M: M[n] = toon(n, c)
    return M[n]

MADERA = '#a8835a'; MADERA2 = '#8f6e4c'; PIEDRA = '#a69e92'; PIEDRA2 = '#8b847a'; CANAMO = '#d9b26a'; TRAZO = '#5a4a3e'


def raya(c, largo, grueso=0.035, ang=0.0, col=TRAZO, n='raya'):
    """trazo plano sobre la pared (de cara a la cámara)"""
    return caja(n, c, (largo, 0.01, grueso), plano('c_' + n + col, col), rot=(0, ang, 0))


def cordel_de_otro():
    """en la repisa alta: un clavo grande en la roca y dos cordeles oscuros (uno largo con muchos nudos pequeños y
    otro corto) que destacan sobre la pared clara; la repisa de piedra debajo y una sombra que los separa del fondo"""
    o = [caja('repisa_c', (0.0, -0.06, -1.22), (0.75, 0.22, 0.09), t('piedra2', PIEDRA2), 0.03),
         cilindro('clavo', (0, -0.06, 0), 0.03, 0.14, t('hierro', '#4e4a46'), rot=(math.pi / 2, 0, 0)),
         esfera('cabeza_clavo', (0, -0.13, 0), 0.05, t('hierro', '#4e4a46'), esc=(1, 0.4, 1))]
    o += cuerda((0.0, -0.09, -0.02), (0.05, -0.09, -1.12), comba=0.0, r=0.02, mat=t('cordel_osc', '#8a5a2e'))
    for k in range(14):
        o.append(esfera('nudo', (0.004 * k, -0.09, -0.12 - k * 0.07), 0.032, t('nudo_osc', '#6e4424')))
    o += cuerda((0.03, -0.08, -0.02), (-0.08, -0.08, -0.45), comba=0.0, r=0.02, mat=t('cordel_rojo', '#a8503a'))
    for z in (-0.2, -0.36):
        o.append(esfera('nudo_c', (-0.035 + z * 0.1, -0.08, z), 0.034, t('nudo_rojo', '#7e3426')))
    return o, (-0.45, -1.35, 0.45, 0.15)


def perro(fase=0.0, oreja=0.0):
    """el perro de tres patas echado, mirando a la izquierda; fase 0-1 respira; oreja 0-1 levanta la de arriba"""
    pelo = t('perro', '#c9a06a'); pelo2 = t('perro2', '#a07a4a'); osc = t('perro_osc', '#4a3426')
    s = 1.0 + 0.045 * math.sin(fase * 2 * math.pi)
    o = [esfera('lomo', (0.05, 0, 0.17), 0.24, pelo, esc=(1.55, 0.95, 0.72 * s)),
         esfera('pecho', (-0.25, 0, 0.17), 0.17, pelo, esc=(1.0, 0.95, 1.0 * s)),
         esfera('cabeza_perro', (-0.47, 0, 0.27), 0.11, pelo, esc=(1.1, 1, 0.95)),
         esfera('hocico', (-0.6, 0, 0.24), 0.06, pelo2, esc=(1.3, 0.9, 0.8)),
         esfera('trufa', (-0.67, -0.02, 0.255), 0.022, osc),
         esfera('ojo_perro', (-0.53, -0.09, 0.3), 0.014, plano('ojo_p', '#2a2018')),
         # patas: las dos de delante estiradas, una de atrás doblada; la otra de atrás falta
         esfera('pata_d1', (-0.5, -0.06, 0.05), 0.045, pelo2, esc=(2.6, 1, 0.8)),
         esfera('pata_d2', (-0.46, 0.08, 0.05), 0.045, pelo2, esc=(2.4, 1, 0.8)),
         esfera('pata_t', (0.25, -0.12, 0.07), 0.08, pelo, esc=(1.6, 0.6, 0.9)),
         esfera('pie_t', (0.08, -0.14, 0.04), 0.04, pelo2, esc=(1.8, 0.8, 0.7)),
         cilindro('cola', (0.42, 0.02, 0.1), 0.025, 0.28, pelo2, rot=(0, 1.9, 0))]
    # orejas: la de abajo caída; la de arriba se levanta
    o.append(esfera('oreja_b', (-0.43, 0.06, 0.33), 0.05, pelo2, esc=(0.6, 0.35, 1.2)))
    e = esfera('oreja_a', (-0.44, -0.06, 0.34 + 0.05 * oreja), 0.05, pelo2, esc=(0.6, 0.35, 1.2 + 0.4 * oreja))
    e.rotation_euler = (0, -0.9 + 0.8 * oreja, 0); o.append(e)
    return o


def rincon_base():
    o = []
    rnd = random.Random(7)
    manta = t('manta', '#8fa3b8'); manta2 = t('manta2', '#7b8fa6')
    for k in range(7):   # manta arrugada: bultos aplastados
        o.append(esfera('manta', (-0.55 + k * 0.17 + rnd.uniform(-0.03, 0.03), rnd.uniform(-0.05, 0.1), 0.04 + rnd.uniform(0, 0.03)),
                        0.15, manta if k % 2 else manta2, esc=(1.3, 1.6, 0.6)))
    o.append(caja('borde_manta', (0.55, -0.12, 0.05), (0.22, 0.02, 0.08), t('franja', '#d9c27a'), 0.01, rot=(0, 0.3, 0)))
    # el zapato de niño, sin par, ladeado
    o.append(caja('suela', (0.72, -0.18, 0.025), (0.16, 0.07, 0.03), t('suela', '#5a4636'), 0.01))
    o.append(esfera('zapato', (0.7, -0.18, 0.06), 0.06, t('zapato', '#b86a4a'), esc=(1.35, 0.6, 0.7)))
    o.append(cilindro('boca_zapato', (0.66, -0.18, 0.1), 0.03, 0.01, plano('c_boca_z', '#3e2e24')))
    return o


def raya_sin_nombre():
    o = []
    rnd = random.Random(11)
    # rayas a alturas de niño, cada una con su marca al lado (signos, no letras)
    for k, z in enumerate((0.62, 0.71, 0.78, 0.86, 0.93, 1.02, 1.08)):
        o.append(raya((0, 0, z), 0.32 + rnd.uniform(-0.04, 0.04), n=f'raya{k}'))
        o.append(raya((0.24, 0, z + 0.01), 0.06, 0.03, ang=0.8, n=f'marca{k}a'))
        o.append(raya((0.27, 0, z), 0.05, 0.03, ang=-0.7 + 0.3 * k, n=f'marca{k}b'))
    # la raya sola, aparte, sin marca
    o.append(raya((-0.7, 0, 0.98), 0.3, col='#6e5a48', n='raya_sola'))
    # repisa con flores secas debajo de la raya sola
    o.append(caja('repisa', (-0.7, -0.08, 0.55), (0.42, 0.16, 0.04), t('madera', MADERA), 0.01))
    o.append(cilindro('jarrito', (-0.72, -0.08, 0.63), 0.045, 0.12, t('barro', '#c48a5a')))
    for k in range(5):
        a = -0.35 + k * 0.17
        tallo = cilindro('tallo', (-0.72 + 0.09 * math.sin(a), -0.08, 0.75 + 0.06 * math.cos(a)), 0.006, 0.16, t('tallo', '#8a8a5a'), rot=(0, a, 0))
        o.append(tallo)
        o.append(esfera('flor_seca', (-0.72 + 0.17 * math.sin(a), -0.08, 0.82 + 0.06 * math.cos(a)), 0.028,
                        t(f'flor{k % 3}', ['#c9a0a8', '#d6c08a', '#b0a0c0'][k % 3]), esc=(1, 1, 0.8)))
    return o, (-1.05, 0.0, 0.45, 1.25)


def vaso_boca_arriba():
    o = [caja('repisa_v', (0, 0, 0.6), (1.1, 0.22, 0.05), t('madera', MADERA), 0.01)]
    for x in (-0.45, 0.45):
        o.append(caja('escuadra', (x, 0.05, 0.5), (0.04, 0.1, 0.18), t('madera2', MADERA2), 0.01))
    for k, x in enumerate((-0.42, -0.25, -0.08, 0.26, 0.43)):   # boca abajo
        o.append(cilindro('vaso', (x, 0, 0.69), 0.055, 0.13, t(f'vaso{k % 2}', ['#c9b49a', '#b8a58c'][k % 2])))
        o.append(cilindro('culo_vaso', (x, 0, 0.757), 0.045, 0.01, t('culo', '#a8957c')))
    # el de boca arriba, lleno: algo más claro y con el agua asomando
    o.append(cilindro('vaso_arriba', (0.09, 0, 0.69), 0.058, 0.13, t('vaso_a', '#d6c4a8')))
    o.append(cilindro('agua', (0.09, 0, 0.752), 0.05, 0.008, plano('c_agua', '#a9cfe0')))
    o.append(cilindro('borde_agua', (0.09, -0.05, 0.75), 0.05, 0.012, plano('c_agua2', '#d8eef5'), rot=(math.pi / 2, 0, 0)))
    return o, (-0.65, 0.35, 0.65, 0.85)


def atril_de_piedra():
    piedra = t('piedra', PIEDRA)
    o = [caja('pie_atril', (0, 0, 0.22), (0.3, 0.3, 0.44), piedra, 0.04),
         caja('tapa_atril', (0, 0, 0.5), (0.52, 0.4, 0.09), t('piedra2', PIEDRA2), 0.03, rot=(0, -0.35, 0)),
         caja('base_atril', (0, 0, 0.03), (0.5, 0.42, 0.06), t('piedra2', PIEDRA2), 0.02)]
    for k in range(7):   # la hilera de puntos grabados en el canto de la tapa
        x = -0.21 + k * 0.07
        o.append(esfera('punto', (x, -0.205, 0.5 + x * 0.365), 0.012, plano('c_punto', '#4e4840'), esc=(1, 0.3, 1)))
    return o, (-0.45, -0.05, 0.45, 0.75)


def frascos_de_edda():
    o = []
    vidrio = ['#c7dccf', '#d9d0b0', '#cfc4dc']
    for k, x in enumerate((-0.42, -0.27, -0.12, 0.03, 0.18)):
        h = 0.16 + 0.03 * (k % 2)
        o.append(cilindro('frasco', (x, 0, h / 2), 0.055, h, t(f'vidrio{k % 3}', vidrio[k % 3])))
        o.append(cilindro('tapa_frasco', (x, 0, h + 0.012), 0.05, 0.025, t('tapa_f', '#9a7a5a')))
        o.append(caja('etiqueta_f', (x, -0.057, h * 0.5), (0.07, 0.004, 0.045), plano('c_etq', '#f4ecd8')))
        o.append(caja('fecha_f', (x, -0.06, h * 0.5), (0.05, 0.003, 0.008), plano('c_fecha', '#6a5a4a')))
    # el apartado: más a la derecha, ladeado
    x = 0.5; h = 0.17
    f = cilindro('frasco_aparte', (x, 0, h / 2), 0.055, h, t('vidrio_a', '#e0c9b0')); f.rotation_euler = (0, 0.12, 0); o.append(f)
    o.append(cilindro('tapa_aparte', (x + 0.01, 0, h + 0.012), 0.05, 0.025, t('tapa_f', '#9a7a5a')))
    o.append(caja('etiqueta_a', (x, -0.057, h * 0.5), (0.07, 0.004, 0.045), plano('c_etq', '#f4ecd8')))
    o.append(caja('fecha_a', (x, -0.06, h * 0.5), (0.05, 0.003, 0.008), plano('c_fecha', '#6a5a4a')))
    return o, (-0.6, -0.03, 0.7, 0.3)


def tabla_suelta():
    o = [caja('tabla', (0, 0, 0.35), (0.32, 0.04, 0.7), t('madera2', MADERA2), 0.01)]
    for z in (0.12, 0.58):
        o.append(esfera('clavo_t', (0.11, -0.025, z), 0.012, t('hierro', '#6e6a66')))
    o.append(raya((-0.05, -0.025, 0.45), 0.2, 0.012, ang=1.4, col='#7a5c40', n='veta_t'))
    return o, (-0.25, -0.03, 0.25, 0.75)


def plomada_del_borde():
    o = [cilindro('estaca', (0, 0, 0.12), 0.035, 0.42, t('madera2', MADERA2), rot=(0, 0.18, 0)),
         cilindro('cabeza_estaca', (0.04, 0, 0.33), 0.045, 0.04, t('madera', MADERA), rot=(0, 0.18, 0))]
    # el cordel sale de la estaca y cae por el borde hacia la derecha, fuera del cuadro por abajo
    o += cuerda((0.04, -0.03, 0.26), (0.5, -0.03, 0.02), comba=0.05, r=0.012, mat=t('canamo', CANAMO))
    o += cuerda((0.5, -0.03, 0.02), (0.53, -0.03, -1.6), comba=0.0, r=0.012, mat=t('canamo', CANAMO))
    for k in range(9):
        o.append(esfera('nudo', (0.505 + 0.003 * k, -0.03, -0.12 - k * 0.17), 0.024, t('nudo', '#b88f4a')))
    return o, (-0.25, -1.4, 0.75, 0.5)


def nombres_del_archivero():
    o = [caja('mesa_baja', (0, 0, 0.28), (0.8, 0.4, 0.05), t('madera', MADERA), 0.01)]
    for x in (-0.33, 0.33):
        o.append(caja('pata_mb', (x, 0, 0.13), (0.05, 0.3, 0.26), t('madera2', MADERA2), 0.01))
    o.append(esfera('cojin', (0.05, 0, 0.36), 0.2, t('cojin', '#b0706a'), esc=(1.3, 1.0, 0.3)))
    o.append(esfera('cojin_gastado', (0.05, -0.02, 0.38), 0.12, t('cojin2', '#c98e82'), esc=(1.3, 1.0, 0.25)))
    # en la pared, la columna de renglones con distinta letra, y un hueco libre debajo
    rnd = random.Random(19)
    for k in range(10):
        z = 1.55 - k * 0.075
        col = ['#4a3e34', '#5a4a6a', '#3e4a5a', '#6a4a3a'][k % 4]
        g = [0.018, 0.026, 0.014, 0.022][k % 4]
        x0 = -0.2
        for j in range(rnd.randint(2, 4)):
            l = rnd.uniform(0.06, 0.16)
            o.append(raya((x0 + l / 2, 0.22, z + rnd.uniform(-0.005, 0.005)), l, g, ang=rnd.uniform(-0.05, 0.05), col=col, n=f'renglon{k}_{j}'))
            x0 += l + 0.04
    return o, (-0.55, -0.05, 0.6, 1.7)


def tablon_de_muescas():
    o = [caja('tablon', (0, 0, 0.55), (0.24, 0.05, 1.2), t('madera', MADERA), 0.01, rot=(0, 0.22, 0))]
    # muescas: hondas a la izquierda (abajo del tablón), apenas rayadas a la derecha (arriba): en el canto de cara
    eje = Vector((math.sin(0.22), 0, math.cos(0.22)))
    for k in range(12):
        p = Vector((0, -0.03, 0.55)) + eje * (-0.48 + k * 0.085)
        hondo = 1.0 - k / 11
        o.append(caja('muesca', p, (0.06 + 0.1 * hondo, 0.01, 0.012 + 0.025 * hondo),
                      plano('c_muesca%d' % (k // 4), ['#4a3626', '#6a5038', '#8a6c4c'][k // 4]), rot=(0, 0.22, 0)))
    return o, (-0.35, -0.05, 0.5, 1.25)


def render_pieza(pid, objs, caja_m, out, semilla, sufijo=''):
    """caja_m = (x0, z0, x1, z1) en metros; ancla = (0,0) del mundo"""
    x0, z0, x1, z1 = caja_m
    w2 = int(round((x1 - x0) * PPU * 2)); h2 = int(round((z1 - z0) * PPU * 2))
    sc = bpy.context.scene; sc.render.resolution_x, sc.render.resolution_y = w2, h2
    sc.render.film_transparent = True
    sol((0.55, 0.45, -0.7), 3.2); relleno(0.5)
    orto = max(x1 - x0, z1 - z0)
    camara(((x0 + x1) / 2, -20, (z0 + z1) / 2), ((x0 + x1) / 2, 0, (z0 + z1) / 2), orto=orto)
    tmp = f'/tmp/sec_{pid}{sufijo}.png'; render(tmp)
    dst2 = os.path.join(out, f'{pid}{sufijo}@2x.png'); mancha_capa(tmp, dst2, 0.6, semilla, fondo=False)
    im = Image.open(dst2); im.resize((max(1, w2 // 2), max(1, h2 // 2)), Image.LANCZOS).save(os.path.join(out, f'{pid}{sufijo}.png'))
    ancla = (round(-x0 * PPU), round(z1 * PPU))
    return dict(id=pid + sufijo, ancho=w2 // 2, alto=h2 // 2, ancla=ancla)


def nueva():
    escena(64, 64, linea=0); M.clear()


def hacer(pid, out):
    filas = []
    if pid == 'rincon_del_perro':
        caja_m = (-0.85, -0.02, 0.9, 0.5)
        nueva(); filas.append(render_pieza(pid, rincon_base(), caja_m, out, 51))
        # el perro aparte: respirar (8 fotogramas, bucle) y oreja (6 fotogramas), en tiras
        for anim, n, f in (('respirar', 8, lambda k: (k / 8, 0.0)), ('oreja', 6, lambda k: (k / 8, [0, 0.6, 1, 1, 0.6, 0][k]))):
            fr = []
            for k in range(n):
                nueva(); fase, ore = f(k)
                fr.append(render_pieza('perro', perro(fase, ore), caja_m, '/tmp', 52, f'_{anim}_{k}'))
            ims = [Image.open(f"/tmp/perro_{anim}_{k}.png") for k in range(n)]
            ims2 = [Image.open(f"/tmp/perro_{anim}_{k}@2x.png") for k in range(n)]
            for lista, suf in ((ims, ''), (ims2, '@2x')):
                tira = Image.new('RGBA', (lista[0].width * n, lista[0].height))
                for k, im in enumerate(lista): tira.paste(im, (k * im.width, 0))
                tira.save(os.path.join(out, f'{pid}_perro_{anim}{suf}.png'))
            filas.append(dict(id=f'{pid}_perro_{anim}', ancho=fr[0]['ancho'], alto=fr[0]['alto'], ancla=fr[0]['ancla'], fotogramas=n,
                              bucle=anim == 'respirar', dur=[0.5] * 8 if anim == 'respirar' else [0.3, 0.2, 0.8, 0.6, 0.2, 0.3]))
        return filas
    fab = dict(cordel_de_otro=cordel_de_otro, raya_sin_nombre=raya_sin_nombre, vaso_boca_arriba=vaso_boca_arriba,
               atril_de_piedra=atril_de_piedra, frascos_de_edda=frascos_de_edda, plomada_del_borde=plomada_del_borde,
               nombres_del_archivero=nombres_del_archivero, tablon_de_muescas=tablon_de_muescas, tabla_suelta=tabla_suelta)[pid]
    nueva(); objs, caja_m = fab()
    filas.append(render_pieza(pid, objs, caja_m, out, 50 + len(pid)))
    return filas


if __name__ == '__main__':
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    ids = sys.argv[2:]
    reg = os.path.join(out, 'secretos.json')
    datos = json.load(open(reg)) if os.path.exists(reg) else {}
    for pid in ids:
        for f in hacer(pid, out): datos[f['id']] = f
    json.dump(datos, open(reg, 'w'), indent=1, ensure_ascii=False)
