"""Animaciones de reposo (#77): respirar en bucle y gestos sueltos, en vistas de perfil y cenital,
renderizadas del mismo modelo y pasadas a mancha suelta. Una tira PNG por animación y vista + un .ron.
Uso: python3 anim.py narrador [salida]
"""
import sys, os, math, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import narrador3d as N
import personaje3d as PJ
from lib3d import *
from mancha import mancha_capa
from crayon import crayon_capa
from PIL import Image

def s(t): return math.sin(2 * math.pi * t)

def respirar(n=8):
    """ciclo de 4 s: el pecho sube y se ensancha un 2,5 %, los hombros acompañan, la cabeza apenas"""
    out = []
    for k in range(n):
        b = 0.5 - 0.5 * math.cos(2 * math.pi * k / n)
        out.append(dict(nodos={2: (0, 0, 0.007 * b, 1 + 0.03 * b), 3: (0, 0, 0.008 * b), 4: (0, 0, 0.008 * b), 7: (0, 0, 0.008 * b),
                               1: (0, 0, 0.003 * b, 1 + 0.012 * b)}, cabeza=(0.0, 0.0, 0.007 * b), dur=0.5))
    return out

def mirar_reloj():
    """saca el reloj, baja la mirada, lo guarda (gesto de 3,2 s)"""
    curva = [0, 0.35, 0.75, 1, 1, 1, 0.6, 0.2]
    out = []
    for k, a in enumerate(curva):
        out.append(dict(nodos={8: (0.02 * a, -0.12 * a, 0.2 * a), 9: (-0.1 * a, -0.24 * a, 0.42 * a)}, cabeza=(0.32 * a, 0.0, 0.0),
                        reloj=a > 0.3, dur=[0.25, 0.25, 0.3, 0.9, 0.6, 0.3, 0.3, 0.3][k]))
    return out

def acomodarse():
    """carga el peso en la otra pierna y se tira de la chaqueta (2,4 s)"""
    curva = [0, 0.5, 1, 1, 0.6, 0.2]
    out = []
    for k, a in enumerate(curva):
        out.append(dict(nodos={0: (0.025 * a, 0, -0.008 * a), 1: (0.015 * a, 0, 0), 10: (0.02 * a, 0, -0.01 * a), 13: (0.02 * a, 0, -0.01 * a),
                               11: (0.0, -0.03 * a, 0.0), 6: (0.03 * a, -0.05 * a, 0.1 * a), 9: (-0.03 * a, -0.05 * a, 0.1 * a),
                               5: (0.01 * a, -0.02 * a, 0.04 * a), 8: (-0.01 * a, -0.02 * a, 0.04 * a)},
                        cabeza=(0.0, -0.12 * a, 0.0), dur=0.4))
    return out

def mecer():
    """Clara mece a Noa: los brazos van y vienen y la cabeza acompaña (3,2 s, se puede encadenar)"""
    out = []
    for k in range(8):
        a = math.sin(2 * math.pi * k / 8)
        out.append(dict(nodos={5: (0.03 * a, 0, 0.012 * a), 6: (0.04 * a, 0, 0.02 * a), 8: (0.03 * a, 0, -0.012 * a), 9: (0.04 * a, 0, -0.02 * a),
                               0: (0.008 * a, 0, 0), 1: (0.01 * a, 0, 0)}, cabeza=(0.12, 0.08 * a, 0), dur=0.4))
    return out

def mirar_a_noa():
    curva = [0, 0.5, 1, 1, 0.6, 0.2]
    return [dict(nodos={}, cabeza=(0.38 * a, 0.25 * a, -0.01 * a), dur=[0.3, 0.3, 0.8, 0.6, 0.3, 0.3][k]) for k, a in enumerate(curva)]

def guerrero():
    """Ari saca el guerrero rojo del bolsillo, lo mira y lo guarda (3 s)"""
    curva = [0, 0.4, 0.8, 1, 1, 1, 0.5, 0.1]
    return [dict(nodos={8: (-0.02 * a, -0.1 * a, 0.14 * a), 9: (-0.1 * a, -0.18 * a, 0.36 * a)}, cabeza=(0.3 * a, -0.1 * a, 0),
                 extra={'guerrero': a > 0.5}, dur=[0.25, 0.25, 0.25, 0.6, 0.5, 0.5, 0.3, 0.3][k]) for k, a in enumerate(curva)]

def balancearse():
    """Ari se balancea de talones a puntas, impaciente (2,4 s)"""
    out = []
    for k in range(6):
        a = math.sin(2 * math.pi * k / 6)
        up = 0.02 * max(0, a)
        out.append(dict(nodos={i: (0, -0.01 * a, up) for i in range(12)} | {13: (0, -0.01 * a, up), 14: (0, -0.01 * a, up)},
                        cabeza=(-0.05 * a, 0, up), dur=0.4))
    return out

def palpar_bolsillo():
    """el narrador se toca el bolsillo del reloj, dos golpecitos, sin sacarlo (2 s)"""
    curva = [0, 0.6, 1, 0.8, 1, 0.8, 0.4]
    golpe = [0, 0, 0, 1, 0, 1, 0]
    return [dict(nodos={8: (-0.02 * a, -0.04 * a, 0.03 * a), 9: (-0.05 * a, -0.08 * a, 0.09 * a + 0.015 * g)}, cabeza=(0.1 * a, -0.05 * a, 0),
                 dur=[0.3, 0.25, 0.25, 0.2, 0.25, 0.25, 0.3][k]) for k, (a, g) in enumerate(zip(curva, golpe))]

def mecer_a_compas():
    """Clara mece a Noa al ritmo de cuatro tiempos que lleva siempre: cuatro balanceos, el primero más marcado,
    y dos dedos que golpean la manta en cada tiempo (3,2 s, en bucle)"""
    out = []
    for k in range(8):
        a = math.sin(2 * math.pi * k / 8) * (1.25 if k < 2 else 1.0)
        t = 1 if k % 2 == 0 else 0
        out.append(dict(nodos={5: (0.03 * a, 0, 0.012 * a), 6: (0.04 * a, 0, 0.02 * a), 8: (0.03 * a, 0, -0.012 * a), 9: (0.04 * a, 0, -0.02 * a),
                               0: (0.008 * a, 0, 0), 1: (0.01 * a, 0, 0)}, cabeza=(0.12, 0.08 * a, 0), extra={'dedos': t}, dur=0.4))
    return out

def noa_mano():
    """Noa abre y cierra la mano en el aire, mira un punto vacío y de pronto se ríe (Clara quieta, 3 s)"""
    pasos = [(0, 0, 0), (0.6, 1, 0), (1, 0, 0), (1, 1, 0), (1, 0, 0), (0.8, 1, 0.02), (0.5, 1, 0.03), (0, 0, 0)]
    return [dict(nodos={}, cabeza=(0.2, 0.1, 0), extra={'noa_mano': (sb, ab), 'noa_cabeza': nz},
                 dur=[0.3, 0.3, 0.35, 0.35, 0.5, 0.4, 0.5, 0.3][k]) for k, (sb, ab, nz) in enumerate(pasos)]

def cordel():
    """Ari enrolla y desenrolla el cordel y cuenta los nudos con el pulgar, mirando las manos (3,2 s)"""
    out = []
    for k in range(8):
        a = min(1, k / 2) if k < 6 else (8 - k) / 3
        g = 2 * math.pi * k / 8
        out.append(dict(nodos={5: (0.02 * a, -0.05 * a, 0.08 * a), 6: (0.07 * a, -0.15 * a, 0.2 * a),
                               8: (-0.02 * a, -0.05 * a, 0.08 * a), 9: (-0.07 * a + 0.02 * math.cos(g) * a, -0.15 * a, 0.22 * a + 0.02 * math.sin(g) * a)},
                        cabeza=(0.32 * a, 0.05 * math.sin(g) * a, 0), extra={'cordel': k}, dur=0.4))
    return out

def nudo():
    """Joel sube el cordel al pecho, hace el nudo y lo aprieta de un tirón con los dos brazos abiertos (3,2 s).
    Amplio a propósito: tiene que leerse a 75 px en el mapa (tester 2, build f64bf03)."""
    out = []
    for k, a in enumerate(ida(8, 2, 2)):
        tiron = 1.0 if k in (3, 5) else 0.0      # dos tirones: los codos se abren y los hombros suben
        junto = 1.0 - tiron
        out.append(dict(nodos={2: (0, -0.02 * a, 0.01 * tiron), 3: (0, -0.03 * a, 0.025 * tiron),
                               4: (-0.02 * tiron, 0, 0.03 * tiron), 7: (0.02 * tiron, 0, 0.03 * tiron),
                               5: ((0.03 * junto - 0.1 * tiron) * a, -0.12 * a, 0.14 * a), 6: ((0.1 * junto - 0.16 * tiron) * a, -0.24 * a, 0.36 * a),
                               8: ((-0.03 * junto + 0.1 * tiron) * a, -0.12 * a, 0.14 * a), 9: ((-0.1 * junto + 0.16 * tiron) * a, -0.24 * a, 0.36 * a)},
                        cabeza=(0.28 * a, 0.0, 0), extra={'nudo': 1 if k in (3, 4, 5) else 0}, dur=[0.35, 0.35, 0.4, 0.3, 0.4, 0.3, 0.5, 0.6][k]))
    return out

def mirar_marcas():
    """Joel se apoya con el hombro en la pared y mira hacia arriba, a las marcas (3 s)"""
    curva = [0, 0.5, 1, 1, 1, 0.6, 0.2]
    return [dict(nodos={i: (0.03 * a * (1 if i < 10 else 0.4), 0, 0) for i in range(10)} | {4: (0.06 * a, 0, 0.02 * a), 5: (0.07 * a, 0, 0.02 * a), 6: (0.07 * a, 0, 0.02 * a)},
                 cabeza=(-0.35 * a, 0.0, 0.0), dur=[0.3, 0.3, 0.6, 0.6, 0.5, 0.4, 0.3][k]) for k, a in enumerate(curva)]

def ida(n, sube=2, baja=3):
    """curva de gesto: sube en `sube` cuadros, se queda y vuelve en `baja`"""
    return [min(1, k / sube) if k < n - baja else (n - k) / (baja + 1) for k in range(n)]

def alisar_mantel():
    """Edda, la otra mano en jarras, se inclina y alisa el mantel con la palma en dos barridas largas (3,2 s).
    Amplio a propósito: inclinación clara, barrido de lado a lado y codo en la cadera (tester 2, build f64bf03)."""
    out = []
    for k, a in enumerate(ida(8)):
        b = math.sin(2 * math.pi * k / 4) * a
        out.append(dict(nodos={0: (0, -0.03 * a, 0), 2: (0, -0.08 * a, -0.03 * a), 3: (0, -0.12 * a, -0.05 * a),
                               4: (0, -0.08 * a, -0.04 * a), 7: (0, -0.08 * a, -0.04 * a),
                               5: (-0.2 * a, 0.0, 0.12 * a), 6: (0.05 * a, 0.0, 0.14 * a),
                               8: (0.06 * a + 0.12 * b, -0.3 * a, 0.12 * a), 9: (0.04 * a + 0.34 * b, -0.55 * a, 0.3 * a)},
                        cabeza=(0.35 * a, 0.0, 0.06 * b), dur=0.4))
    return out

def enderezar_silla():
    """Edda se inclina y endereza una silla que ya estaba derecha: las dos manos adelante y abajo, un tirón pequeño (3 s)"""
    out = []
    for k, a in enumerate(ida(7, 2, 2)):
        t = 0.03 if k in (3, 4) else 0.0
        out.append(dict(nodos={2: (0, -0.06 * a, -0.03 * a), 3: (0, -0.09 * a, -0.04 * a), 4: (0, -0.06 * a, -0.03 * a), 7: (0, -0.06 * a, -0.03 * a),
                               5: (0.02 * a, -0.14 * a, 0.0), 6: (0.05 * a, -0.3 * a + t, 0.1 * a), 8: (-0.02 * a, -0.14 * a, 0.0), 9: (-0.05 * a, -0.3 * a + t, 0.1 * a)},
                        cabeza=(0.35 * a, 0.0, -0.02 * a), dur=[0.35, 0.35, 0.5, 0.35, 0.5, 0.4, 0.35][k]))
    return out

def contar_dedos():
    """Orla cuenta con los dedos contra el pulgar, las manos juntas delante del pecho; mueve los labios (3,2 s)"""
    out = []
    for k, a in enumerate(ida(8)):
        out.append(dict(nodos={5: (0.03 * a, -0.1 * a, 0.08 * a), 6: (0.12 * a, -0.2 * a, 0.3 * a), 8: (-0.03 * a, -0.1 * a, 0.08 * a), 9: (-0.12 * a, -0.2 * a, 0.32 * a)},
                        cabeza=(0.18 * a, -0.1 * a, 0.0), extra={'contar': (k % 4) if a > 0.5 else -1}, dur=0.4))
    return out

def oler_olla():
    """Orla se inclina sobre la olla, levanta la tapa con la derecha y huele, con los ojos medio cerrados (3 s)"""
    out = []
    for k, a in enumerate(ida(7, 2, 2)):
        tapa = 1.0 if 2 <= k <= 4 else 0.0
        out.append(dict(nodos={2: (0, -0.05 * a, -0.02 * a), 3: (0, -0.08 * a, -0.03 * a), 4: (0, -0.04 * a, -0.02 * a), 7: (0, -0.04 * a, -0.02 * a),
                               5: (0.01 * a, -0.1 * a, 0.05 * a), 6: (0.03 * a, -0.24 * a, 0.18 * a),
                               8: (-0.02 * a, -0.12 * a, 0.08 * a + 0.05 * tapa), 9: (-0.05 * a, -0.26 * a, 0.22 * a + 0.1 * tapa)},
                        cabeza=(0.28 * a, 0.0, -0.02 * a), dur=[0.3, 0.3, 0.6, 0.6, 0.5, 0.4, 0.3][k]))
    return out

def escuchar_pared():
    """Mara apoya la palma abierta en la pared y escucha con la cabeza ladeada (3,6 s)"""
    out = []
    for k, a in enumerate(ida(8, 2, 2)):
        out.append(dict(nodos={8: (-0.02 * a, -0.16 * a, 0.2 * a), 9: (-0.03 * a, -0.32 * a, 0.48 * a), 0: (0, -0.02 * a, 0), 3: (0, -0.02 * a, 0)},
                        cabeza=(0.05 * a, -0.15 * a, 0.0, 0.28 * a), dur=[0.3, 0.3, 0.6, 0.6, 0.6, 0.5, 0.4, 0.3][k]))
    return out

def brazos_cruzados():
    """Mara cruza los brazos y carga el peso en una pierna (2,8 s)"""
    out = []
    for k, a in enumerate(ida(7, 2, 2)):
        out.append(dict(nodos={5: (0.01 * a, -0.1 * a, 0.08 * a), 6: (0.2 * a, -0.16 * a, 0.3 * a), 8: (-0.01 * a, -0.1 * a, 0.1 * a), 9: (-0.2 * a, -0.18 * a, 0.33 * a),
                               0: (0.02 * a, 0, -0.006 * a), 10: (0.02 * a, 0, -0.01 * a), 13: (0.02 * a, 0, -0.01 * a)},
                        cabeza=(-0.05 * a, 0.08 * a, 0.0), dur=0.4))
    return out

def cuadrar_legajos():
    """Ilse golpea el canto de los legajos contra la mesa para cuadrarlos: dos golpes secos (3 s)"""
    out = []
    for k, a in enumerate(ida(8, 2, 2)):
        g = -0.04 if k in (3, 5) else 0.0
        out.append(dict(nodos={5: (0.03 * a, -0.1 * a, 0.06 * a), 6: (0.08 * a, -0.24 * a, 0.2 * a + g), 8: (-0.03 * a, -0.1 * a, 0.06 * a), 9: (-0.08 * a, -0.24 * a, 0.2 * a + g)},
                        cabeza=(0.3 * a, 0.0, 0.0), extra={'legajos': a > 0.3}, dur=[0.3, 0.3, 0.4, 0.2, 0.3, 0.2, 0.4, 0.3][k]))
    return out

def subir_mangas():
    """Ilse se sube las mangas antes de leer: la derecha tira de la izquierda y al revés (3,2 s)"""
    out = []
    for k in range(8):
        lado = 1 if k < 4 else -1; a = [0, 1, 1, 0.3, 0, 1, 1, 0.3][k]
        if lado > 0:
            nod = {5: (0.04 * a, -0.08 * a, 0.12 * a), 6: (0.1 * a, -0.14 * a, 0.28 * a), 8: (-0.04 * a, -0.1 * a, 0.12 * a), 9: (-0.2 * a, -0.16 * a, 0.3 * a)}
        else:
            nod = {8: (-0.04 * a, -0.08 * a, 0.12 * a), 9: (-0.1 * a, -0.14 * a, 0.28 * a), 5: (0.04 * a, -0.1 * a, 0.12 * a), 6: (0.2 * a, -0.16 * a, 0.3 * a)}
        out.append(dict(nodos=nod, cabeza=(0.2 * a, 0.0, 0.0), dur=0.4))
    return out

def girar_anillo():
    """Emil gira el anillo en el dedo con el pulgar, las manos juntas a la altura de la cintura (3,2 s)"""
    out = []
    for k, a in enumerate(ida(8)):
        g = 0.012 * math.sin(2 * math.pi * k / 3) * a
        out.append(dict(nodos={5: (0.02 * a, -0.08 * a, 0.04 * a), 6: (0.1 * a, -0.17 * a, 0.16 * a), 8: (-0.02 * a, -0.08 * a, 0.04 * a), 9: (-0.08 * a + g, -0.18 * a, 0.17 * a + g)},
                        cabeza=(0.22 * a, 0.06 * a, 0.0), extra={'anillo': True}, dur=0.4))
    return out

def taza_vacia():
    """Emil levanta la taza, descubre que está vacía y la vuelve a dejar exactamente sobre su marca (3,4 s)"""
    curva = [0, 0.5, 1, 1, 1, 0.6, 0.25, 0]
    out = []
    for k, a in enumerate(curva):
        mira = 0.3 if k in (3, 4) else 0.0
        out.append(dict(nodos={8: (-0.03 * a, -0.14 * a, 0.2 * a), 9: (-0.1 * a, -0.2 * a, 0.5 * a - 0.08 * mira)},
                        cabeza=(-0.15 * a + mira, 0.0, 0.0), extra={'taza': True}, dur=[0.3, 0.3, 0.4, 0.6, 0.6, 0.4, 0.4, 0.4][k]))
    return out

def saludar():
    """Bruno saluda con la mano a alguien que pasa, aunque no pase nadie (2,8 s)"""
    out = []
    for k, a in enumerate(ida(7, 2, 2)):
        b = 0.05 * math.sin(2 * math.pi * k / 2.5) * a
        out.append(dict(nodos={8: (0.05 * a, -0.06 * a, 0.3 * a), 9: (0.08 * a + b, -0.1 * a, 0.72 * a)}, cabeza=(-0.05 * a, -0.25 * a, 0.0), dur=0.4))
    return out

def revisar_libreta():
    """Bruno abre la libreta de encargos, pasa el dedo por la lista y asiente (3,2 s)"""
    out = []
    for k, a in enumerate(ida(8)):
        d = 0.03 * (k % 3) * a
        out.append(dict(nodos={5: (0.04 * a, -0.12 * a, 0.12 * a), 6: (0.1 * a, -0.22 * a, 0.34 * a), 8: (-0.02 * a, -0.12 * a, 0.12 * a), 9: (-0.04 * a, -0.22 * a, 0.36 * a - d)},
                        cabeza=(0.35 * a + (0.06 if k == 5 else 0), 0.0, 0.0), extra={'libreta': a > 0.3}, dur=0.4))
    return out

ANIMS_DE = {
    # gestos de la biblia («Gestos de reposo»): el propio de cada uno + uno secundario; respirar siempre
    'narrador': dict(respirar=(respirar, True), mirar_reloj=(mirar_reloj, False), palpar_bolsillo=(palpar_bolsillo, False), acomodarse=(acomodarse, False)),
    'clara': dict(respirar=(respirar, True), mecer_a_compas=(mecer_a_compas, True), mirar_a_noa=(mirar_a_noa, False), noa_mano=(noa_mano, False)),
    'ari': dict(respirar=(respirar, True), cordel=(cordel, False), balancearse=(balancearse, False)),
    'joel': dict(respirar=(respirar, True), nudo=(nudo, False), mirar_marcas=(mirar_marcas, False)),
    'edda': dict(respirar=(respirar, True), alisar_mantel=(alisar_mantel, False), enderezar_silla=(enderezar_silla, False)),
    'orla': dict(respirar=(respirar, True), contar_dedos=(contar_dedos, False), oler_olla=(oler_olla, False)),
    'ilse': dict(respirar=(respirar, True), cuadrar_legajos=(cuadrar_legajos, False), subir_mangas=(subir_mangas, False)),
    'emil': dict(respirar=(respirar, True), girar_anillo=(girar_anillo, False), taza_vacia=(taza_vacia, False)),
    'bruno': dict(respirar=(respirar, True), saludar=(saludar, False), revisar_libreta=(revisar_libreta, False)),
    'mara': dict(respirar=(respirar, True), escuchar_pared=(escuchar_pared, False), brazos_cruzados=(brazos_cruzados, False)),
    # gente del guion sin dibujo hasta el 2026-12-23: gestos ya hechos que les van, a la espera de los suyos
    'vera': dict(respirar=(respirar, True), cuadrar_legajos=(cuadrar_legajos, False)),
    'niko': dict(respirar=(respirar, True), subir_mangas=(subir_mangas, False)),
    'ivo': dict(respirar=(respirar, True), balancearse=(balancearse, False)),
    'arno': dict(respirar=(respirar, True), mirar_marcas=(mirar_marcas, False)),
    'elin': dict(respirar=(respirar, True), cordel=(cordel, False)),
    'leira': dict(respirar=(respirar, True), brazos_cruzados=(brazos_cruzados, False)),
    'noa': dict(respirar=(respirar, True), balancearse=(balancearse, False)),
    'kai': dict(respirar=(respirar, True), girar_anillo=(girar_anillo, False)),
    'aron': dict(respirar=(respirar, True), alisar_mantel=(alisar_mantel, False)),
    'erik': dict(respirar=(respirar, True), acomodarse=(acomodarse, False)),
}
ANIMS = ANIMS_DE['narrador']
PERSONAJE = 'narrador'
VISTAS = dict(perfil=dict(pos=(-6, 0, 0.98), mira=(0, 0, 0.98), orto=2.3, res=(600, 900), sol=(-0.6, -0.3, -0.75)),
              cenital=dict(pos=(0, -4.2, 6.0), mira=(0, 0, 0.85), orto=2.3, res=(600, 900), sol=(-0.45, 0.6, -0.75)),
              # el mapa cenital en las otras tres direcciones (cenital = de frente, hacia abajo de la pantalla):
              # la cámara gira alrededor del personaje y la luz gira con ella, para que en pantalla venga del mismo lado
              cenital_arriba=dict(pos=(0, 4.2, 6.0), mira=(0, 0, 0.85), orto=2.3, res=(600, 900), sol=(0.45, -0.6, -0.75)),
              cenital_izquierda=dict(pos=(4.2, 0, 6.0), mira=(0, 0, 0.85), orto=2.3, res=(600, 900), sol=(-0.6, -0.45, -0.75)),
              cenital_derecha=dict(pos=(-4.2, 0, 6.0), mira=(0, 0, 0.85), orto=2.3, res=(600, 900), sol=(0.6, 0.45, -0.75)))
VISTAS_BASE = ('perfil', 'cenital')
_vs = os.environ.get('VISTAS_SOLO')
VISTAS_A_HACER = tuple(_vs.split(',')) if _vs else VISTAS_BASE

def render_frame(fr, vista, ruta):
    V = VISTAS[vista]
    escena(*V['res'], linea=0); bpy.context.scene.render.film_transparent = True
    if PERSONAJE == 'narrador':
        N.POSE = {k: v for k, v in fr['nodos'].items()}; N.CABEZA = fr.get('cabeza', (0, 0, 0)); N.RELOJ = fr.get('reloj', False)
        N.narrador()
    else:
        PJ.POSE = {k: v for k, v in fr['nodos'].items()}; PJ.CABEZA = fr.get('cabeza', (0, 0, 0)); PJ.EXTRA = fr.get('extra', {})
        PJ.personaje(PERSONAJE)
    sol(V['sol'], 3.2); relleno(0.5)
    camara(V['pos'], V['mira'], orto=V['orto'])
    render(ruta)

def hacer(personaje, salida, solo=None):
    global ANIMS, PERSONAJE
    ANIMS = ANIMS_DE[personaje]; PERSONAJE = personaje
    os.makedirs(salida, exist_ok=True)
    ron = [f'// Animaciones de reposo de «{personaje}» (#77). Tiras horizontales de fotogramas de 600x900 con alfa;',
           '// pie en (300, 860) en perfil. dur en segundos por fotograma. Generado por tools/arte/3d/anim.py.',
           'Reposo(', f'    personaje: "{personaje}",', '    anims: [']
    for nombre, (fn, bucle) in ANIMS.items():
        frs = fn()
        for vista in VISTAS:
            if (solo and nombre not in solo) or vista not in VISTAS_A_HACER:
                if not os.path.exists(os.path.join(salida, f'{vista}_{nombre}.png')): continue
                W, H = Image.open(os.path.join(salida, f'{vista}_{nombre}.png')).size; W //= len(frs)
                ron.append(f'        Anim(nombre: "{nombre}", vista: "{vista}", archivo: "{vista}_{nombre}.png", fotogramas: {len(frs)}, '
                           f'ancho: {W}, alto: {H}, bucle: {"true" if bucle else "false"}, dur: [{", ".join(str(f["dur"]) for f in frs)}]),')
                continue
            tiras = []
            for k, fr in enumerate(frs):
                r = f'/tmp/an_{personaje}_{nombre}_{vista}_{k}.png'
                render_frame(fr, vista, r)
                crayon_capa(r, r, semilla=50 + k % 3)   # crayón (Ana, 2026-12-23); tres semillas que se alternan: el trazo vibra poco
                tiras.append(Image.open(r))
            W, H = tiras[0].size; t = Image.new('RGBA', (W * len(tiras), H))
            for k, im in enumerate(tiras): t.paste(im, (k * W, 0))
            t.save(os.path.join(salida, f'{vista}_{nombre}.png'))
            ron.append(f'        Anim(nombre: "{nombre}", vista: "{vista}", archivo: "{vista}_{nombre}.png", fotogramas: {len(frs)}, '
                       f'ancho: {W}, alto: {H}, bucle: {"true" if bucle else "false"}, dur: [{", ".join(str(f["dur"]) for f in frs)}]),')
    ron += ['    ],', ')']
    open(os.path.join(salida, 'reposo.ron'), 'w').write('\n'.join(ron) + '\n')

if __name__ == '__main__':
    hacer(sys.argv[1], sys.argv[2], sys.argv[3].split(',') if len(sys.argv) > 3 else None)
