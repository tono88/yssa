"""El narrador en 3D, medido sobre su dibujo 2D (art/svg/narrador_cuerpo.svg): «el viajero no cambia».
Escala: 2758 unidades del dibujo = 1,75 m. Mismos colores que el dibujo (chaqueta ocre, camisa crema,
pantalón azul, zapatos café, barba y pelo castaños, reloj de bolsillo en la mano derecha).
"""
import bpy, bmesh, math
from mathutils import Vector, Matrix
from lib3d import *

K = 1.75 / 2758
def P(x2d, y2d, prof=0.0):
    """punto del dibujo 2D (x, y en unidades del svg) -> metros; prof>0 = hacia atrás"""
    return ((x2d - 700) * K, prof, (2962 - y2d) * K)

COL = dict(piel='#d9a582', ropa='#c19a5b', solapa='#d2ad70', camisa='#efdcae', pant='#7d96bb', zap='#7a4a2e',
           suela='#4a2e20', pelo='#5e3e28', barba='#5a3a26', cinto='#4a3020', oro='#e2b456', esfera='#f7f0dc',
           iris='#6a4a2c', labio='#b06a5a')

def _mats():
    # pelo y barba con poca luz: si no, la cara iluminada se blanquea y desde arriba parece calvo
    return {k: toon('n_' + k, v, luz_f=0.2 if k in ('pelo', 'barba') else 0.5) for k, v in COL.items()}

def _cabeza(M, col):
    objs = []
    hc = Vector(P(700, 455))
    bpy.ops.mesh.primitive_uv_sphere_add(location=hc, radius=1, segments=40, ring_count=24)
    h = bpy.context.object; h.name = 'cabeza'
    bm = bmesh.new(); bm.from_mesh(h.data)
    for v in bm.verts:   # forma definida: sienes, pómulos, mandíbula y mentón (no óvalo)
        x, y, z = v.co
        sx = 0.094; sy = 0.105; sz = 0.128
        if z < 0:
            t = -z
            sx *= 1 - 0.30 * t ** 1.6           # la mandíbula se cierra hacia el mentón
            sy *= 1 - 0.18 * t
        if z > 0.2 and z < 0.55: sx *= 1.02     # pómulos
        v.co = Vector((x * sx, y * sy - (0.012 if z < -0.6 else 0), z * sz))
    bm.to_mesh(h.data); bm.free(); h.location = hc
    h.data.materials.append(M['piel']); bpy.ops.object.shade_smooth(); objs.append(h)
    # barba: casco sobre la mitad baja y la cara inferior
    b = h.copy(); b.data = h.data.copy(); link(b); b.name = 'barba'
    bm = bmesh.new(); bm.from_mesh(b.data)
    kill = [v for v in bm.verts if v.co.z > 0.012 or (v.co.y < -0.05 and v.co.z > -0.045) or v.co.y > 0.02]   # la barba no rodea la nuca
    for v in bm.verts:
        v.co *= 1.06
    bmesh.ops.delete(bm, geom=kill, context='VERTS'); bm.to_mesh(b.data); bm.free()
    b.data.materials.clear(); b.data.materials.append(M['barba'])
    sol_ = b.modifiers.new('grosor', 'SOLIDIFY'); sol_.thickness = 0.008; objs.append(b)
    # bigote
    for s in (-1, 1):
        o = esfera('bigote', hc + Vector((s * 0.022, -0.103, -0.052)), 0.03, M['barba'], esc=(1.1, 0.35, 0.33))
        o.rotation_euler = (0, s * 0.35, 0); objs.append(o)
    # pelo: casco que baja en mechones sobre la frente y las sienes
    import random; rnd = random.Random(5)
    p = h.copy(); p.data = h.data.copy(); link(p); p.name = 'pelo'
    bm = bmesh.new(); bm.from_mesh(p.data)
    lim = lambda v: 0.06 - 1.0 * max(0.0, v.co.y) - 0.25 * max(0.0, abs(v.co.x) - 0.06)
    kill = [v for v in bm.verts if v.co.z < lim(v) and not (v.co.y > 0.0 and v.co.z > -0.07)]   # el pelo cubre la nuca (vista de espaldas)
    for v in bm.verts:
        v.co *= 1.07 + 0.025 * max(0.0, v.co.z) / 0.128
    bmesh.ops.delete(bm, geom=kill, context='VERTS'); bm.to_mesh(p.data); bm.free()
    p.data.materials.clear(); p.data.materials.append(M['pelo'])
    p.modifiers.new('grosor', 'SOLIDIFY').thickness = 0.018
    tx = bpy.data.textures.new('mechones', 'CLOUDS'); tx.noise_scale = 0.03
    d = p.modifiers.new('mechones', 'DISPLACE'); d.texture = tx; d.strength = 0.012
    objs.append(p)
    for i in range(8):   # flequillo: mechones que caen sobre la frente, peinados hacia un lado
        x = -0.062 + i * 0.018
        bpy.ops.mesh.primitive_cone_add(vertices=10, radius1=0.017, radius2=0.0015, depth=0.055,
                                        location=hc + Vector((x, -0.095 + abs(x) * 0.3, 0.07 + rnd.uniform(-0.004, 0.004))))
        c = bpy.context.object; c.rotation_euler = (math.radians(196 + rnd.uniform(-6, 6)), math.radians(-24 + rnd.uniform(-8, 8)), 0)
        c.scale = (1, 0.45, 1); c.data.materials.append(M['pelo']); bpy.ops.object.shade_smooth(); objs.append(c)
    # orejas
    for s in (-1, 1):
        o = esfera('oreja', hc + Vector((s * 0.093, 0.0, 0.0)), 0.028, M['piel'], esc=(0.45, 0.8, 1.15)); objs.append(o)
    # nariz
    bpy.ops.mesh.primitive_cone_add(vertices=12, radius1=0.013, radius2=0.005, depth=0.04, location=hc + Vector((0, -0.11, -0.012)))
    n = bpy.context.object; n.rotation_euler = (math.radians(-62), 0, 0); n.data.materials.append(M['piel'])
    bpy.ops.object.shade_smooth(); objs.append(n)
    # ojos: blanco, iris, pupila y brillo (sin sombreado, como en el dibujo)
    for s in (-1, 1):
        c = hc + Vector((s * 0.037, -0.097, 0.016))
        objs.append(esfera('ojo', c, 0.021, plano('n_ojo', '#fbf6ec'), esc=(1.25, 0.5, 0.62)))
        objs.append(esfera('iris', c + Vector((0, -0.008, 0)), 0.012, plano('n_iris', COL['iris']), esc=(1, 0.45, 1)))
        objs.append(esfera('pupila', c + Vector((0, -0.0115, 0)), 0.006, plano('n_pupila', '#2a1a12'), esc=(1, 0.4, 1)))
        objs.append(esfera('brillo', c + Vector((s * -0.004, -0.0135, 0.005)), 0.0032, plano('n_brillo', '#ffffff'), esc=(1, 0.4, 1)))
        ce = esfera('ceja', c + Vector((s * 0.002, -0.005, 0.03)), 0.021, plano('n_ceja', '#4a3020'), esc=(1.25, 0.3, 0.26))
        ce.rotation_euler = (0, s * -0.12, 0); objs.append(ce)
    pu = esfera('puente', hc + Vector((0, -0.106, -0.008)), 0.016, M['piel'], esc=(0.75, 0.9, 2.2)); pu.rotation_euler = (math.radians(-14), 0, 0); objs.append(pu)
    for s in (-1, 1):
        objs.append(esfera('aleta', hc + Vector((s * 0.014, -0.104, -0.04)), 0.009, toon('n_piel_sombra', darken(COL['piel'], 0.86))))
    # arco de las cejas y párpados: la cara deja de ser un balón
    objs.append(esfera('arco', hc + Vector((0, -0.092, 0.036)), 0.055, M['piel'], esc=(1.3, 0.3, 0.26)))
    for s in (-1, 1):
        objs.append(esfera('parpado', hc + Vector((s * 0.037, -0.098, 0.026)), 0.021, toon('n_piel_sombra', darken(COL['piel'], 0.86)), esc=(1.3, 0.55, 0.42)))
    # labio inferior asomando bajo el bigote
    objs.append(esfera('labio', hc + Vector((0, -0.099, -0.072)), 0.022, M['labio'], esc=(1.1, 0.3, 0.32)))
    # cuello
    objs.append(cilindro('cuello', Vector(P(700, 740)), 0.054, 0.14, M['piel']))
    cu = cilindro('cuello_chaqueta', Vector(P(700, 820)), 0.07, 0.05, M['ropa']); cu.scale = (1.15, 0.9, 1); objs.append(cu)
    return objs

POSE = None
NODOS = []
CABEZA = (0.0, 0.0, 0.0)   # cabeceo, giro (rad) y subida (m) de la cabeza
RELOJ = False

def _cuerpo(M):
    # esqueleto en el plano del dibujo; prof = profundidad (negativo = hacia la cámara)
    n = [
        (*P(700, 1640), 0.125, 0.09),          # 0 cadera (raíz)
        (*P(700, 1320), 0.112, 0.088),            # 1 cintura
        (*P(700, 1030), 0.125, 0.098),           # 2 pecho
        (*P(700, 830), 0.07, 0.06),            # 3 base del cuello
        (*P(520, 905), 0.048, 0.05),            # 4 hombro izq
        (*P(468, 1290), 0.04, 0.04),            # 5 codo izq
        (*P(478, 1548), 0.034, 0.03),           # 6 muñeca izq
        (*P(880, 905), 0.048, 0.05),            # 7 hombro der
        (*P(954, 1290, 0.02), 0.04, 0.04),    # 8 codo der
        (*P(830, 1452, -0.11), 0.034, 0.03),    # 9 muñeca der (adelante, sostiene el reloj)
        (*P(622, 1780), 0.078, 0.078),           # 10 cadera izq
        (*P(618, 2220), 0.062, 0.062),          # 11 rodilla izq
        (*P(629, 2820), 0.05, 0.05),            # 12 tobillo izq
        (*P(778, 1780), 0.078, 0.078),           # 13 cadera der
        (*P(786, 2220, -0.03), 0.062, 0.062),   # 14 rodilla der (relajada)
        (*P(818, 2820), 0.05, 0.05),            # 15 tobillo der
    ]
    # cuerpo más definido pero natural (Ana, 2026-12-23): pecho y cadera con fondo, cintura algo más estrecha
    for i_, (fx, fy) in {0: (1.0, 1.1), 1: (0.94, 1.0), 2: (1.0, 1.18)}.items():
        x_, y_, z_, rx_, ry_ = n[i_][:5]; n[i_] = (x_, y_, z_, rx_ * fx, ry_ * fy, *n[i_][5:])
    e = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (3, 7), (7, 8), (8, 9), (0, 10), (10, 11), (11, 12), (0, 13), (13, 14), (14, 15)]
    if POSE is not None:   # pose de juego: brazo derecho suelto (simétrico al izquierdo) y desplazamientos por nodo
        for a, b in ((8, 5), (9, 6), (14, 11), (15, 12)):
            n[a] = (-n[b][0], n[b][1], n[b][2], *n[b][3:])
        def _ap(i, nd):
            x, y, z, *r = nd; p = tuple(POSE.get(i, (0, 0, 0))) + (1.0,)
            k = p[3] if len(p) > 4 else 1.0
            return (x + p[0], y + p[1], z + p[2], *[v * k for v in r])
        n = [_ap(i, nd) for i, nd in enumerate(n)]
    NODOS[:] = n
    zh = P(0, 1664)[2]; zb = P(0, 1540)[2]; zp = P(0, 1580)[2]; zcu = P(0, 800)[2]; z1110 = P(0, 1110)[2]
    zonas = [
        (COL['pant'], [('z', '<', zh), ('ax', '<', 0.2)]),                       # piernas bajo el faldón
        (COL['pant'], [('z', '<', zp), ('ax', '<', 0.055), ('y', '<', 0)]),        # bragueta en la abertura
        (COL['cinto'], [('z', '>', zp), ('z', '<', zb), ('ax', '<', 0.06), ('y', '<', 0)]),
        (COL['camisa'], [('z', '>', zb), ('z', '<', zcu), ('ax', '<', 0.043), ('y', '<', -0.02)]),
        (COL['solapa'], [('z', '>', z1110), ('z', '<', zcu), ('ax', '>', 0.04), ({'ax': 1, 'z': -0.28}, '<', 0.045 - 0.28 * z1110), ('y', '<', -0.02)]),
    ]
    mt = [toon('n_cuerpo', COL['ropa'], zonas)]
    grupos = dict(torso=[(0, 1), (1, 2), (2, 3), (3, 4), (3, 7), (0, 10), (0, 13)], brazo_i=[(4, 5), (5, 6)], brazo_d=[(7, 8), (8, 9)],
                  pierna_i=[(10, 11), (11, 12)], pierna_d=[(13, 14), (14, 15)])
    return [carne('cuerpo_' + g, n, a, mt) for g, a in grupos.items()]

def _manos(M):
    objs = []
    if POSE is not None:   # puños sencillos en las muñecas; el reloj va en el bolsillo
        for i in (6, 9):
            objs.append(esfera('mano', Vector(NODOS[i][:3]) + Vector((0, 0, -0.06)), 0.045, M['piel'], esc=(0.75, 0.9, 1.15)))
        if RELOJ:   # el reloj de bolsillo en la mano derecha, con la esfera hacia la cara
            c = Vector(NODOS[9][:3]) + Vector((0, -0.03, -0.02))
            objs.append(cilindro('reloj', c, 0.03, 0.014, M['oro'], rot=(math.radians(-50), 0, 0)))
            objs.append(cilindro('esfera', c + Vector((0, -0.006, 0.006)), 0.024, 0.004, plano('n_esfera', COL['esfera']), rot=(math.radians(-50), 0, 0)))
        return objs
    # mano izquierda colgando: palma y dedos algo curvos
    w = Vector(P(478, 1560))
    nod = [(*(w + Vector((0, 0, 0))), 0.024, 0.014), (*(w + Vector((0, -0.004, -0.06))), 0.03, 0.014)]
    ar = [(0, 1)]
    for i, dx in enumerate((-0.02, -0.007, 0.007, 0.019)):
        a = len(nod); L = (0.05, 0.058, 0.055, 0.044)[i]
        nod += [(*(w + Vector((dx, -0.006, -0.075))), 0.009, 0.008), (*(w + Vector((dx * 1.05, -0.016, -0.075 - L * 0.6))), 0.008, 0.007),
                (*(w + Vector((dx * 1.08, -0.024, -0.075 - L))), 0.007, 0.006)]
        ar += [(1, a), (a, a + 1), (a + 1, a + 2)]
    a = len(nod); nod += [(*(w + Vector((0.026, -0.022, -0.035))), 0.011, 0.01), (*(w + Vector((0.03, -0.04, -0.07))), 0.009, 0.008)]
    ar += [(1, a), (a, a + 1)]
    objs.append(piel('mano_izq', nod, ar, [M['piel']], sub=1))
    # mano derecha: sostiene el reloj delante del cinturón
    w = Vector(P(830, 1452, -0.11))
    reloj_c = w + Vector((-0.06, -0.02, -0.03))
    nod = [(*w, 0.024, 0.016), (*(w + Vector((-0.04, -0.01, -0.02))), 0.032, 0.015)]
    ar = [(0, 1)]
    for i, dz in enumerate((0.012, -0.004, -0.02, -0.034)):
        a = len(nod)
        nod += [(*(w + Vector((-0.07, -0.0, dz - 0.02))), 0.009, 0.008), (*(w + Vector((-0.095, -0.02, dz - 0.024))), 0.008, 0.007),
                (*(w + Vector((-0.09, -0.04, dz - 0.026))), 0.007, 0.006)]
        ar += [(1, a), (a, a + 1), (a + 1, a + 2)]
    a = len(nod); nod += [(*(w + Vector((-0.04, -0.035, 0.012))), 0.011, 0.01), (*(w + Vector((-0.07, -0.05, 0.006))), 0.009, 0.008)]
    ar += [(1, a), (a, a + 1)]
    objs.append(piel('mano_der', nod, ar, [M['piel']], sub=1))
    r = cilindro('reloj', reloj_c + Vector((0, -0.032, 0)), 0.026, 0.012, M['oro'], rot=(math.pi / 2, 0, 0)); objs.append(r)
    objs.append(cilindro('esfera', reloj_c + Vector((0, -0.039, 0)), 0.02, 0.002, plano('n_esfera', COL['esfera']), rot=(math.pi / 2, 0, 0)))
    objs.append(cilindro('corona', reloj_c + Vector((0, -0.032, 0.03)), 0.005, 0.01, M['oro']))
    # cadena hasta el bolsillo (curva)
    cu = bpy.data.curves.new('cadena', 'CURVE'); cu.dimensions = '3D'; cu.bevel_depth = 0.0025
    sp = cu.splines.new('BEZIER'); sp.bezier_points.add(1)
    a0 = reloj_c + Vector((0, -0.03, 0.035)); a1 = Vector(P(780, 1330, -0.1))
    sp.bezier_points[0].co = a0; sp.bezier_points[0].handle_left = a0; sp.bezier_points[0].handle_right = a0 + Vector((0.01, -0.02, 0.06))
    sp.bezier_points[1].co = a1; sp.bezier_points[1].handle_left = a1 + Vector((0, -0.03, -0.06)); sp.bezier_points[1].handle_right = a1
    co = bpy.data.objects.new('cadena', cu); link(co); cu.materials.append(M['oro']); objs.append(co)
    return objs

def _pies(M):
    objs = []
    if POSE is not None:
        for i in (12, 15):
            c = Vector(NODOS[i][:3]) + Vector((0, -0.045, -0.04))
            objs.append(esfera('zapato', c, 0.06, M['zap'], esc=(0.75, 1.75, 0.6)))
            objs.append(esfera('suela', c + Vector((0, 0, -0.022)), 0.06, M['suela'], esc=(0.8, 1.8, 0.22)))
        return objs
    for x, s, rz in ((629, -1, 0.0), (818, 1, -0.16)):
        c = Vector(P(x, 2905, -0.045))
        z = esfera('zapato', c, 0.06, M['zap'], esc=(0.75, 1.75, 0.6)); z.rotation_euler = (0, 0, rz); objs.append(z)
        so = esfera('suela', c + Vector((0, 0, -0.022)), 0.06, M['suela'], esc=(0.8, 1.8, 0.22)); so.rotation_euler = (0, 0, rz); objs.append(so)
    return objs

def narrador(loc=(0, 0, 0), rotz=0.0, escala=1.0):
    M = _mats()
    cab = _cabeza(M, COL)
    objs = _cuerpo(M) + _manos(M) + _pies(M)
    raiz = bpy.data.objects.new('narrador', None); link(raiz)
    piv = bpy.data.objects.new('cuello', None); link(piv); piv.location = Vector(P(700, 700)) + Vector((0, 0, CABEZA[2]))
    piv.rotation_euler = (CABEZA[0], 0, CABEZA[1]); piv.parent = raiz
    for o in cab:
        o.parent = piv; o.location = o.location - Vector(P(700, 700))
    for o in objs:
        o.parent = raiz
    raiz.location = loc; raiz.rotation_euler = (0, 0, rotz); raiz.scale = (escala,) * 3
    return raiz

if __name__ == '__main__':
    import sys
    vista = sys.argv[-1] if len(sys.argv) > 1 else 'frente'
    escena(900, 1500, linea=0)
    if vista.startswith('pose_'):
        import json
        POSE = {int(k): tuple(v) for k, v in json.loads(open('/tmp/pose.json').read()).items()}
        bpy.context.scene.render.resolution_x = 600; bpy.context.scene.render.resolution_y = 900
        bpy.context.scene.render.film_transparent = True
        narrador()
        import os
        g_ = math.radians(float(os.environ.get('YSSA_GIRO', 0)))   # 0 perfil, 90 frente, -90 espaldas, ±45 diagonales
        def _r(x, y): return (x * math.cos(g_) - y * math.sin(g_), x * math.sin(g_) + y * math.cos(g_))
        sol((*_r(-0.6, -0.3), -0.75), 3.2); relleno(0.5)
        camara((*_r(-6, 0), 0.98), (0, 0, 0.98), orto=2.3)
        render(f'/tmp/n3d_{vista}.png'); sys.exit(0)
    narrador()
    if vista == 'cara':
        sol((-0.45, 0.6, -0.75), 3.2); relleno(0.3)
        bpy.context.scene.render.resolution_x = bpy.context.scene.render.resolution_y = 900
        camara((1.2, -6, 1.6), (0, 0, 1.56), orto=0.5)
    else:
        ang = dict(frente=0, tres=35, perfil=90, espalda=180)[vista]
        a = math.radians(ang); d = 6
        l = (-0.45, 0.6, -0.75); ca, sa = math.cos(a), math.sin(a)
        sol((l[0] * ca - l[1] * sa, l[0] * sa + l[1] * ca, l[2]), 3.2); relleno(0.3)
        camara((d * math.sin(a), -d * math.cos(a), 0.95), (0, 0, 0.92), orto=2.0)
    render(f'/tmp/n3d_{vista}.png')
