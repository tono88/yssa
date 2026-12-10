"""Personajes del elenco en 3D (mismo sistema que el narrador: esqueleto de metabolas, cabeza definida
de lib3d.cabeza, tres manchas y luego mancha suelta). Misma interfaz que narrador3d para anim.py:
POSE (desplazamientos por nodo), CABEZA (cabeceo, giro, subida), NODOS, y personaje(id).
"""
import bpy, math, random
from mathutils import Vector
from lib3d import *

POSE = None
NODOS = []
CABEZA = (0.0, 0.0, 0.0)
EXTRA = {}       # banderas de gesto por personaje (p. ej. guerrero en la mano de Ari)

ELENCO = {
    'clara': dict(altura=1.68, ancho=0.94, cadera=1.08, hombro=0.92, cabeza=1.0, ropa='#d0705e', pant='#8a7262', piel='#e0b08c',
                  pelo='#5c3a24', estilo='medio', mono=True, lados=True, pestanas=True, ojo='#4a3424', zap='#6e4a36', bufanda='#d0a640', mandibula=0.4, nariz=0.82, labio='#c07a6e', ancho_cara=0.95, ojos=1.12,
                  brazos='noa', semilla=3),
    'ari': dict(altura=1.16, ancho=0.8, cadera=0.95, hombro=0.88, cabeza=1.06, ropa='#7fb3d8', pant='#c8b08a', piel='#d8ab86',
                pelo='#3d2b1d', estilo='corto', ojo='#3b2a1e', zap='#8a4a3a', mandibula=0.16, nariz=0.65, labio='#c98070',
                ancho_cara=1.1, largo_cara=0.9, pestanas=False, ojos=1.3, nino=True, semilla=5),
}

def _nodos(p):
    f = p['altura'] / 1.75; w = p['ancho']; hs = p['hombro']; hc = p['cadera']
    nino = p.get('nino', False)
    # en un niño el tronco es más largo respecto a las piernas
    zc, zw, zp, zn, zs = (0.98, 1.17, 1.33, 1.47, 1.42) if not nino else (0.92, 1.13, 1.30, 1.44, 1.39)
    n = [
        (0, 0, zc * f, 0.125 * w * hc, 0.09 * w),
        (0, 0, zw * f, 0.105 * w, 0.085 * w),
        (0, 0, zp * f, 0.122 * w * hs, 0.094 * w),
        (0, 0, zn * f, 0.068 * w, 0.058 * w),
        (-0.165 * w * hs, 0, zs * f, 0.046 * w, 0.048 * w),
        (-0.19 * w * hs, 0, (zs - 0.3) * f, 0.039 * w, 0.039 * w),
        (-0.18 * w * hs, 0, (zs - 0.54) * f, 0.032 * w, 0.03 * w),
        (0.165 * w * hs, 0, zs * f, 0.046 * w, 0.048 * w),
        (0.19 * w * hs, 0, (zs - 0.3) * f, 0.039 * w, 0.039 * w),
        (0.18 * w * hs, 0, (zs - 0.54) * f, 0.032 * w, 0.03 * w),
        (-0.08 * w * hc, 0, (zc - 0.12) * f, 0.076 * w, 0.076 * w),
        (-0.085 * w * hc, 0, 0.48 * f, 0.06 * w, 0.06 * w),
        (-0.08 * w, 0, 0.08 * f, 0.048 * w, 0.048 * w),
        (0.08 * w * hc, 0, (zc - 0.12) * f, 0.076 * w, 0.076 * w),
        (0.085 * w * hc, 0, 0.48 * f, 0.06 * w, 0.06 * w),
        (0.08 * w, 0, 0.08 * f, 0.048 * w, 0.048 * w),
    ]
    if p.get('brazos') == 'noa':   # sostiene a Noa contra el pecho
        n[5] = (-0.17 * w, -0.1, (zs - 0.3) * f, *n[5][3:]); n[6] = (-0.05 * w, -0.2, (zs - 0.24) * f, *n[6][3:])
        n[8] = (0.17 * w, -0.1, (zs - 0.26) * f, *n[8][3:]); n[9] = (0.04 * w, -0.21, (zs - 0.16) * f, *n[9][3:])
    return n, zc * f, (zn * f)

def personaje(pid, loc=(0, 0, 0), rotz=0.0):
    p = ELENCO[pid]; rnd = random.Random(p['semilla'])
    n, zcad, zcue = _nodos(p)
    if POSE:
        def ap(i, nd):
            x, y, z, *r = nd; q = tuple(POSE.get(i, (0, 0, 0)))
            k = q[3] if len(q) > 3 else 1.0
            return (x + q[0], y + q[1], z + q[2], *[v * k for v in r])
        n = [ap(i, nd) for i, nd in enumerate(n)]
    NODOS[:] = n
    zonas = [(p['pant'], [('z', '<', zcad - 0.02)])]
    mt = [toon(pid + '_ropa', p['ropa'], zonas)]
    grupos = dict(torso=[(0, 1), (1, 2), (2, 3), (3, 4), (3, 7), (0, 10), (0, 13)], bi=[(4, 5), (5, 6)], bd=[(7, 8), (8, 9)],
                  pi=[(10, 11), (11, 12)], pd=[(13, 14), (14, 15)])
    cuerpo = [carne(f'{pid}_{g}', n, a, [toon(pid + '_ropa', p['ropa'])] if g in ('bi', 'bd') else
                    ([toon(pid + '_pant', p['pant'])] if g in ('pi', 'pd') else mt)) for g, a in grupos.items()]
    mp = toon(pid + '_piel', p['piel']); mz = toon(pid + '_zap', p['zap'])
    for i in (6, 9):
        cuerpo.append(esfera('mano', Vector(n[i][:3]) + Vector((0, -0.01, -0.05)), 0.042 * p['ancho'], mp, esc=(0.75, 0.9, 1.1)))
    for i in (12, 15):
        c = Vector(n[i][:3]) + Vector((0, -0.04, -0.045))
        cuerpo.append(esfera('zapato', c, 0.058 * p['ancho'], mz, esc=(0.75, 1.7, 0.6)))
    if p.get('bufanda'):
        bpy.ops.mesh.primitive_torus_add(location=(0, 0.0, zcue + 0.03), major_radius=0.062 * p['ancho'], minor_radius=0.028)
        t = bpy.context.object; t.scale = (1.15, 1.05, 0.9); t.data.materials.append(toon(pid + '_bufanda', p['bufanda'])); cuerpo.append(t)
    if p.get('brazos') == 'noa':
        c = (Vector(n[6][:3]) + Vector(n[9][:3])) / 2 + Vector((0.0, 0.03, 0.07))
        m_ = esfera('noa_manta', c, 0.1, toon('noa_manta', '#f2e3c4'), esc=(1.45, 0.8, 0.85)); m_.rotation_euler = (0, 0.25, 0); cuerpo.append(m_)
        nz = EXTRA.get('noa_cabeza', 0.0)   # Noa echa la cabeza atrás cuando se ríe
        cuerpo += [esfera('noa_cabeza', c + Vector((-0.13 - 0.4 * nz, -0.01, 0.07 + nz)), 0.06, toon('noa_piel', '#ecc4a4')),
                   esfera('noa_pelo', c + Vector((-0.15 - 0.4 * nz, 0.01, 0.1 + nz)), 0.045, toon('noa_pelo', '#8a6a4a'), esc=(1.15, 1, 0.65))]
        if 'noa_mano' in EXTRA:   # la mano de Noa en el aire, abierta (1) o cerrada (0)
            sube, abre = EXTRA['noa_mano']
            mc = c + Vector((0.02, -0.08, 0.06 + 0.08 * sube))
            cuerpo.append(esfera('noa_mano', mc, 0.018 + 0.01 * abre, toon('noa_piel', '#ecc4a4'), esc=(1 + 0.4 * abre, 0.7, 1 + 0.3 * abre)))
            cuerpo.append(cilindro('noa_brazo', (c + mc) / 2 + Vector((0, 0, -0.01)), 0.016, (mc - c).length * 0.9, toon('noa_manta', '#f2e3c4'),
                                   rot=(0.5, 0, 0)))
        if 'dedos' in EXTRA:   # dos dedos de Clara marcan cuatro tiempos sobre la manta
            d = Vector(n[9][:3]) + Vector((-0.04, -0.03, 0.02 + 0.025 * EXTRA['dedos']))
            for k in (0, 1):
                cuerpo.append(esfera('dedo', d + Vector((0.012 * k, 0, 0)), 0.011, mp, esc=(0.8, 0.8, 1.8)))
    if EXTRA.get('cordel'):   # el cordel de Ari entre las manos, con sus nudos (los cuenta con el pulgar)
        a = Vector(n[6][:3]) + Vector((0, -0.03, -0.04)); b = Vector(n[9][:3]) + Vector((0, -0.03, -0.04))
        vuelta = EXTRA['cordel']
        pts = [a.lerp(b, t / 10) + Vector((0, -0.01, -0.05 * 4 * (t / 10) * (1 - t / 10))) for t in range(11)]
        cu = bpy.data.curves.new('cordel', 'CURVE'); cu.dimensions = '3D'; cu.bevel_depth = 0.006
        sp = cu.splines.new('POLY'); sp.points.add(10)
        for i, q in enumerate(pts): sp.points[i].co = (*q, 1)
        o = bpy.data.objects.new('cordel', cu); link(o); cu.materials.append(toon('cordel', '#d9b26a')); cuerpo.append(o)
        for i in (2, 4, 6, 8):
            cuerpo.append(esfera('nudo', pts[(i + vuelta) % 10], 0.012, toon('cordel_nudo', '#b98c46')))
        # cabo enrollado en la mano derecha
        cuerpo.append(esfera('ovillo', b + Vector((0, 0, 0.01)), 0.022 + 0.004 * (vuelta % 2), toon('cordel', '#d9b26a'), esc=(1, 1, 0.8)))
    if EXTRA.get('guerrero'):   # el guerrero rojo de Ari en la mano derecha
        c = Vector(n[9][:3]) + Vector((0, -0.04, 0.0))
        cuerpo.append(esfera('guerrero', c, 0.025, toon('guerrero', '#c8463a'), esc=(0.8, 0.7, 1.6)))
    # cabeza sobre un pivote en el cuello para los gestos
    hs = p['cabeza']
    hcz = zcue + 0.135 * hs + 0.01
    cab = cabeza(pid, Vector((0, 0, 0)), p['piel'], p['pelo'], rnd, ojo=p['ojo'], estilo=p['estilo'],
                 ancho=p.get('ancho_cara', 1.0), largo=p.get('largo_cara', 1.0), mandibula=p['mandibula'], nariz=p['nariz'], labio=p['labio'],
                 lados=p.get('lados', False), ojos=p.get('ojos', 1.0), pestanas=p.get('pestanas', False), mono=p.get('mono', False))
    piv = bpy.data.objects.new(pid + '_cuello', None); link(piv)
    raiz = bpy.data.objects.new(pid, None); link(raiz)
    piv.location = (0, 0, zcue + CABEZA[2]); piv.rotation_euler = (CABEZA[0], 0, CABEZA[1]); piv.parent = raiz
    piv.scale = (hs,) * 3
    for o in cab:
        o.parent = piv; o.location = o.location + Vector((0, 0, (hcz - zcue) / hs))
    for o in cuerpo: o.parent = raiz
    raiz.location = loc; raiz.rotation_euler = (0, 0, rotz)
    return raiz
