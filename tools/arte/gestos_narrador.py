"""Gestos del narrador al tocar las cosas y al pasar por los sitios (Ana, 2026-12-24).

Salen del mismo modelo 3D y del mismo crayón que su reposo y su andar, que viven en la
rama de arte (tools/arte/3d). Cada gesto se escribe diciendo adónde van las manos, cuánto
se inclina el cuerpo y adónde mira; los codos y las rodillas se calculan solos.

  tiras   assets/arte/personajes/narrador/gestos/<vista>_<gesto>.png y gestos.ron
  andares assets/arte/valle/narrador_perfil/narrador_andar_<modo>_200x300.png: el mismo paso
          con otra cosa en el cuerpo (rozando las matas, mirando arriba, encogido de frío)

Uso (pip install bpy pillow numpy scipy; en Linux, libegl1):
  ARTE3D=<rama de arte>/tools/arte/3d python3 gestos_narrador.py cuadros <carpeta> [parte/partes]
  ARTE3D=... python3 gestos_narrador.py montar <carpeta> <assets>
«cuadros» se salta lo que ya está hecho; borra el cuadro para repetirlo.
"""
import json, math, os, sys

os.environ.setdefault('YSSA_IDS', '1')
os.environ.setdefault('YSSA_MUESTRAS', '8')
sys.path.insert(0, os.environ.get('ARTE3D', os.path.join(os.path.dirname(os.path.abspath(__file__)), '3d')))

# --- el cuerpo ---------------------------------------------------------------
# Reposo de cada nodo del esqueleto de narrador3d con los brazos sueltos, en metros
# (x a su izquierda negativa, delante = -y).
K = 1.75 / 2758
def _p(x, y): return ((x - 700) * K, 0.0, (2962 - y) * K)
REPOSO = {0: _p(700, 1640), 1: _p(700, 1320), 2: _p(700, 1030), 3: _p(700, 830), 4: _p(520, 905), 5: _p(468, 1290), 6: _p(478, 1548),
          7: _p(880, 905), 8: _p(932, 1290), 9: _p(922, 1548), 10: _p(622, 1780), 11: _p(618, 2220), 12: _p(629, 2820),
          13: _p(778, 1780), 14: _p(782, 2220), 15: _p(771, 2820)}
CUELLO = _p(700, 700)
BRAZO = (0.257, 0.17); PIERNA = (0.283, 0.385)

def _menos(a, b): return tuple(i - j for i, j in zip(a, b))
def _mas(a, b, k=1.0): return tuple(i + j * k for i, j in zip(a, b))
def _punto(a, b): return sum(i * j for i, j in zip(a, b))
def _largo(a): return math.sqrt(_punto(a, a))

def codo(a, b, largos, hacia):
    """la articulación entre a y b, doblada hacia donde se diga; b se acerca si no llega"""
    l1, l2 = largos; d = _menos(b, a); n = _largo(d) or 1e-6; u = tuple(i / n for i in d)
    alcance = (l1 + l2) * 0.995
    if n > alcance:   # el brazo da un poco de sí, como en su dibujo de trepar
        da = min(n / alcance, 1.15); l1 *= da; l2 *= da; n = min(n, alcance * da); b = _mas(a, u, n)
    c = (l1 * l1 + n * n - l2 * l2) / (2 * n); h = math.sqrt(max(0.0, l1 * l1 - c * c))
    p = _menos(hacia, tuple(_punto(hacia, u) * i for i in u)); m = _largo(p) or 1.0
    return _mas(_mas(a, u, c), p, h / m), b

def pose(der=None, izq=None, echado=0.0, baja=0.0, lado=0.0, cabeza=(0, 0), talones=0.0, a=1.0, paso=None):
    """Desplazamiento de cada nodo. `der`/`izq`: adónde va cada muñeca (None = cuelga); `echado`: radianes
    hacia delante; `baja`: metros que bajan las caderas; `a`: cuánto del gesto se ha hecho (0 a 1)."""
    ang = echado * a; cad = REPOSO[0]; n = {}
    base = paso or {}
    def cuerpo(p):
        x, y, z = _menos(p, cad); c, s = math.cos(ang), math.sin(ang)
        return (cad[0] + x + lado * a * (0.4 + max(0, z)), cad[1] + y * c - z * s + 0.35 * baja * a, cad[2] + y * s * 0 + z * c - baja * a + talones * a)
    for i in (0, 1, 2, 3, 4, 7, 10, 13):
        q = cuerpo(REPOSO[i]); n[i] = _mas(_menos(q, REPOSO[i]), base.get(i, (0, 0, 0)))
    for h, c, m, quiere, s in ((4, 5, 6, izq, -1), (7, 8, 9, der, 1)):
        hombro = _mas(REPOSO[h], n[h])
        cuelga = _mas(REPOSO[m], n[h] if baja * a > 0.02 or ang else base.get(m, (0, 0, 0)))
        if quiere is None:
            if paso: n[c] = base.get(c, (0, 0, 0)); n[m] = base.get(m, (0, 0, 0)); continue
            destino = cuelga; dobla = (s * 0.1, 0.5, 0)
        else:
            # la mano va en arco: por delante del cuerpo, no a través de él
            destino = tuple(i + (j - i) * a for i, j in zip(cuelga, quiere)); destino = _mas(destino, (s * 0.03, -0.05, 0), math.sin(math.pi * a))
            dobla = (s * 0.8 * a, 0.5, -0.6)
        if quiere is None and not ang and not baja: n[c] = n[h]; n[m] = n[h]; continue
        q, destino = codo(hombro, destino, BRAZO, dobla)
        n[c] = _menos(q, REPOSO[c]); n[m] = _menos(destino, REPOSO[m])
    if paso:
        for i in (10, 11, 12, 13, 14, 15): n[i] = base.get(i, (0, 0, 0))
    else:
        for h, r, t in ((10, 11, 12), (13, 14, 15)):
            if baja * a < 0.004: n[r] = (0, 0, talones * a); n[t] = (0, 0, talones * a * 0.8); continue
            q, _ = codo(_mas(REPOSO[h], n[h]), REPOSO[t], PIERNA, (REPOSO[h][0] * 0.6, -1, 0)); n[r] = _menos(q, REPOSO[r])
    # la cabeza va con el cuello
    cu = cuerpo(CUELLO); d = _mas(_menos(cu, CUELLO), base.get(3, (0, 0, 0)))
    return dict(nodos=n, cabeza=(cabeza[0] * a + ang * 0.5, cabeza[1] * a), cuello=d, baja=baja * a)

def tramo(curva, durs, **k):
    """un gesto que va y vuelve: `curva` dice cuánto se ha hecho en cada cuadro"""
    return [dict(pose(a=a, **{c: (v[i] if isinstance(v, list) else v) for c, v in k.items()}), dur=d) for i, (a, d) in enumerate(zip(curva, durs))]

def con(cuadros, **k):
    for i, c in enumerate(cuadros):
        for q, v in k.items(): c[q] = v[i] if isinstance(v, (list, tuple)) else v
    return cuadros

# --- los gestos ----------------------------------------------------------------
IDA7 = [0.35, 0.8, 1, 1, 1, 0.6, 0.2]
IDA8 = [0.35, 0.8, 1, 1, 1, 1, 0.6, 0.2]

def tocar():
    """la palma sobre la cosa, un instante más de lo que hace falta"""
    q = [(0.13, -0.4, 1.12)] * 3 + [(0.13, -0.41, 1.1), (0.12, -0.41, 1.07), (0.13, -0.36, 1.08), (0.13, -0.3, 1.0)]
    return tramo(IDA7, [0.12, 0.12, 0.4, 0.35, 0.45, 0.16, 0.16], der=q, echado=0.1, cabeza=(0.2, 0))

def abrir_puerta():
    """busca el pomo, empuja con el hombro y pasa"""
    q = [(0.12, -0.36, 1.02)] * 2 + [(0.12, -0.4, 1.0), (0.12, -0.41, 0.97), (0.1, -0.44, 1.02), (0.1, -0.44, 1.06)]
    return tramo([0.4, 0.9, 1, 1, 1, 0.8], [0.09, 0.09, 0.14, 0.12, 0.16, 0.14], der=q, echado=[0.04, 0.05, 0.05, 0.1, 0.2, 0.2], cabeza=(0.16, 0))

def accionar():
    """levanta la mano al tablero, elige y baja la llave"""
    q = [(0.1, -0.36, 1.36)] * 2 + [(0.08, -0.38, 1.4), (0.12, -0.38, 1.4), (0.12, -0.39, 1.27), (0.12, -0.36, 1.24), (0.13, -0.3, 1.1)]
    return tramo(IDA7, [0.1, 0.12, 0.2, 0.22, 0.26, 0.16, 0.14], der=q, echado=0.05, cabeza=[(-0.08, 0)] * 4 + [(0.05, 0)] * 3)

def recoger():
    """dobla las rodillas, toma algo del suelo y se levanta mirándolo"""
    q = [(0.1, -0.3, 0.6), (0.08, -0.34, 0.32), (0.06, -0.36, 0.2), (0.1, -0.36, 0.2), (0.08, -0.35, 0.22), (0.1, -0.3, 0.7), (0.1, -0.26, 1.08), (0.12, -0.2, 1.0)]
    i = [None, (-0.12, -0.2, 0.5), (-0.12, -0.22, 0.44), (-0.12, -0.22, 0.44), (-0.12, -0.22, 0.44), None, None, None]
    return tramo([0.45, 0.85, 1, 1, 1, 0.6, 1, 0.35], [0.12, 0.12, 0.2, 0.22, 0.2, 0.14, 0.3, 0.16], der=q, izq=i,
                 echado=[0.45] * 5 + [0.4, 0.0, 0.0], baja=[0.34] * 5 + [0.3, 0.0, 0.0], cabeza=[(0.2, 0)] * 6 + [(0.35, 0)] * 2)

def anotar():
    """el cuaderno en una mano y el lápiz en la otra; una mirada a la cosa antes de cerrar"""
    d = [(0.03, -0.24, 1.1), (0.03, -0.24, 1.1), (-0.02, -0.25, 1.12), (0.03, -0.25, 1.12), (-0.01, -0.25, 1.1), (0.04, -0.25, 1.1), (0.03, -0.24, 1.09), (0.05, -0.2, 1.05)]
    c = [(0.3, 0)] * 6 + [(-0.02, 0.25), (0.1, 0)]
    return con(tramo(IDA8, [0.14, 0.16, 0.24, 0.24, 0.24, 0.24, 0.5, 0.16], der=d, izq=(-0.07, -0.24, 1.06), cabeza=c),
               cuaderno=[False, True, True, True, True, True, True, False])

def a_la_boca():
    """prueba lo que lleva en la mano y lo saborea"""
    q = [(0.08, -0.24, 1.2), (0.05, -0.23, 1.38), (0.03, -0.21, 1.46), (0.03, -0.21, 1.46), (0.08, -0.25, 1.2), (0.1, -0.24, 1.1), (0.1, -0.2, 1.05)]
    return tramo(IDA7, [0.15, 0.15, 0.3, 0.35, 0.4, 0.2, 0.18], der=q, cabeza=[(0.1, 0), (0, 0), (-0.12, 0), (-0.14, 0), (0.12, 0), (0.1, 0), (0, 0)])

def trabajar():
    """las dos manos en lo suyo, la vista en ellas"""
    g = [2 * math.pi * k / 8 for k in range(8)]
    d = [(0.05 + 0.035 * math.cos(x), -0.31, 1.04 + 0.03 * math.sin(x)) for x in g]
    i = [(-0.05 + 0.02 * math.cos(x + 2.6), -0.3, 1.03 + 0.02 * math.sin(x + 2.6)) for x in g]
    return tramo([0.4, 0.9, 1, 1, 1, 1, 0.9, 0.35], [0.14, 0.16, 0.18, 0.18, 0.18, 0.18, 0.2, 0.16], der=d, izq=i, echado=0.1, cabeza=(0.3, 0))

def mirar_arriba():
    """la mano de visera, la cabeza atrás: lo de arriba"""
    return tramo([0.35, 0.8, 1, 1, 1, 0.7, 0.25], [0.18, 0.2, 0.6, 0.8, 0.5, 0.24, 0.2], der=(0.075, -0.13, 1.63), echado=-0.07,
                 cabeza=[(-0.3, 0), (-0.38, 0), (-0.42, 0.1), (-0.42, 0.18), (-0.4, 0.0), (-0.2, 0), (0, 0)])

def mirar_alrededor():
    """se vuelve a un lado y al otro, sin mover los pies"""
    return tramo([0.5, 1, 1, 1, 1, 1, 0.4], [0.2, 0.55, 0.25, 0.2, 0.6, 0.25, 0.2], lado=[0.0, 0.02, 0.0, -0.01, -0.02, 0.0, 0.0],
                 cabeza=[(0, 0.35), (-0.05, 0.6), (0, 0.3), (0, -0.3), (-0.05, -0.6), (0, -0.25), (0, 0)])

def abrigarse():
    """los brazos cruzados, se frota y encoge el cuello"""
    r = [0, 0, 0.05, -0.01, 0.05, -0.01, 0, 0]
    return tramo([0.4, 0.9, 1, 1, 1, 1, 0.7, 0.25], [0.16, 0.18, 0.2, 0.2, 0.2, 0.3, 0.2, 0.18],
                 der=[(-0.12, -0.17, 1.12 + x) for x in r], izq=[(0.12, -0.19, 1.16 - x) for x in r], echado=0.09, cabeza=(0.2, 0))

def nuca():
    """se rasca la nuca: no cuadra"""
    return tramo(IDA7, [0.16, 0.18, 0.18, 0.18, 0.3, 0.2, 0.16], der=[(0.11, 0.06, 1.5 + (0.03 if k % 2 else 0)) for k in range(7)], cabeza=(0.24, 0.16))

def saludar():
    """media mano y una inclinación de cabeza"""
    q = [(0.2, -0.2, 1.36)] * 2 + [(0.18, -0.2, 1.4), (0.23, -0.2, 1.4), (0.2, -0.2, 1.38), (0.2, -0.2, 1.25), (0.18, -0.15, 1.1)]
    return tramo(IDA7, [0.12, 0.14, 0.2, 0.2, 0.26, 0.16, 0.14], der=q, cabeza=[(0, 0), (0, 0), (0.12, 0), (0.22, 0), (0.1, 0), (0, 0), (0, 0)])

def sacudirse():
    """se sacude el polvo de la manga, dos pasadas"""
    d = [(-0.05, -0.2, 1.22), (-0.1, -0.2, 1.24), (-0.1, -0.27, 1.06), (-0.1, -0.2, 1.24), (-0.1, -0.28, 1.05), (0.0, -0.24, 1.1), (0.05, -0.18, 1.05)]
    return tramo(IDA7, [0.14, 0.16, 0.14, 0.16, 0.16, 0.2, 0.16], der=d, izq=(-0.12, -0.22, 1.0), echado=0.07, cabeza=(0.26, -0.3))

def secarse_la_frente():
    """el dorso de la mano por la frente, y suelta el aire"""
    q = [(0.1, -0.2, 1.5), (0.09, -0.17, 1.6), (0.09, -0.17, 1.61), (0.02, -0.19, 1.62), (-0.03, -0.18, 1.61), (0.08, -0.24, 1.3), (0.1, -0.18, 1.1)]
    return tramo(IDA7, [0.16, 0.16, 0.18, 0.22, 0.24, 0.3, 0.2], der=q, echado=0.05, cabeza=(0.1, 0))

def mano_al_pecho():
    """la mano abierta sobre el pecho, la cabeza baja un momento"""
    return tramo([0.3, 0.7, 1, 1, 1, 0.7, 0.25], [0.24, 0.26, 0.7, 0.9, 0.6, 0.3, 0.24], der=(-0.03, -0.17, 1.24), echado=0.04, cabeza=(0.36, 0))

def mirar_la_mano():
    """algo pequeño en la palma, a la altura del pecho; lo gira y lo guarda"""
    q = [(0.05, -0.26, 1.14)] * 3 + [(0.03, -0.27, 1.17), (0.06, -0.26, 1.17), (0.04, -0.27, 1.15), (0.09, -0.16, 1.0), (0.12, -0.06, 0.95)]
    return tramo(IDA8, [0.18, 0.2, 0.5, 0.5, 0.5, 0.5, 0.24, 0.18], der=q, cabeza=(0.36, -0.06))

def estirarse():
    """endereza la espalda, las manos en los riñones"""
    return tramo([0.35, 0.8, 1, 1, 0.9, 0.5, 0.2], [0.2, 0.22, 0.5, 0.6, 0.3, 0.2, 0.18], der=(0.13, 0.13, 1.02), izq=(-0.13, 0.13, 1.02),
                 echado=-0.13, cabeza=[(-0.1, 0), (-0.2, 0), (-0.28, 0), (-0.28, 0.12), (-0.2, 0), (0, 0), (0, 0)], talones=0.012)

def regar():
    """inclina lo que lleva y va dejando caer el agua"""
    q = [(0.12, -0.3, 1.0)] * 2 + [(0.05, -0.36, 0.98), (0.1, -0.37, 0.96), (0.16, -0.36, 0.98), (0.12, -0.3, 1.0), (0.13, -0.2, 0.95)]
    return tramo(IDA7, [0.14, 0.16, 0.3, 0.3, 0.32, 0.18, 0.16], der=q, echado=0.2, baja=0.03, cabeza=(0.2, 0))

GESTOS = [tocar, abrir_puerta, accionar, recoger, anotar, a_la_boca, trabajar, mirar_arriba, mirar_alrededor, abrigarse, nuca, saludar,
          sacudirse, secarse_la_frente, mano_al_pecho, mirar_la_mano, estirarse, regar]

# --- los andares: el paso de siempre con otra cosa en el cuerpo -------------------
def andar(modo, k, frontal):
    from poses import paso
    p = {i: tuple(v) for i, v in paso((k - 1) / 8, frontal=frontal).items()} if k else {}
    bob = p.get(2, (0, 0, 0)); w = math.sin(4 * math.pi * (k - 1) / 8) if k else 0.0
    v = lambda x, y, z: _mas((x, y, z), bob)
    if modo == 'rozar':      # la mano abierta a un lado, a la altura de las matas, que sube y baja con ellas
        return pose(der=v(0.38, -0.12, 0.98 + 0.02 * w), cabeza=(0.14, 0.22), paso=p)
    if modo == 'mirar':      # la cabeza atrás y a un lado, los brazos siguen
        return pose(cabeza=(-0.34, 0.2), paso=p)
    if modo == 'abrigado':   # brazos cruzados, cuello encogido
        return pose(der=v(-0.11, -0.17, 1.12 + 0.01 * w), izq=v(0.11, -0.19, 1.16), cabeza=(0.2, 0), paso=p)
    raise ValueError(modo)
ANDARES = ['rozar', 'mirar', 'abrigado']
FILAS = [('perfil', 0), ('frente', 90), ('espaldas', -90), ('diag_frente', 60), ('diag_espaldas', -60)]   # las de andar_hoja.py

# --- pintar ------------------------------------------------------------------------
def camara_de(vista):
    from anim import VISTAS
    if vista in VISTAS:
        V = VISTAS[vista]; return V['pos'], V['mira'], V['sol']
    g = math.radians(dict(FILAS)[vista[6:]])
    gira = lambda x, y: (x * math.cos(g) - y * math.sin(g), x * math.sin(g) + y * math.cos(g))
    return (*gira(-6, 0), 0.98), (0, 0, 0.98), (*gira(-0.6, -0.3), -0.75)

def vestir(N, baja):
    """narrador3d pinta la ropa por alturas: al agacharse o bajar la mano, la chaqueta y las mangas
    se volverían pantalón. Aquí las alturas bajan con el cuerpo, y cada miembro lleva lo suyo."""
    from lib3d import toon, carne
    def tela(nombre, base, zonas=(), **k):
        def z(c):
            q, op, v = c
            if q == 'z': return (q, op, v - baja)
            return (q, op, v + 0.28 * baja) if isinstance(q, dict) else c
        return toon(nombre, base, [(col, [z(c) for c in cs]) for col, cs in zonas], **k)
    def miembro(nombre, n, ar, mats):
        if 'brazo' in nombre: mats = [toon('n_manga', N.COL['ropa'])]
        elif 'pierna' in nombre: mats = [toon('n_pernera', N.COL['pant'])]
        return carne(nombre, n, ar, mats)
    N.toon, N.carne = tela, miembro

def pintar(fr, vista, ruta, semilla, alto=900):
    import bpy, narrador3d as N
    from mathutils import Vector
    from bpy_extras.object_utils import world_to_camera_view as en_camara
    from lib3d import escena, sol, relleno, camara, render, caja, cilindro, plano, toon
    from crayon import crayon_capa
    from PIL import Image
    escena(600, 900, linea=0); sc = bpy.context.scene; sc.render.film_transparent = True
    N.POSE = fr['nodos']; N.CABEZA = (*fr['cabeza'], 0.0); N.RELOJ = False
    vestir(N, fr['baja']); N.narrador()
    piv = next(o for o in bpy.data.objects if o.type == 'EMPTY' and o.name.startswith('cuello')); piv.location = piv.location + Vector(fr['cuello'])
    if fr.get('cuaderno'):
        c = Vector(N.NODOS[6][:3]) + Vector((0.035, -0.05, 0.0)); r = (math.radians(35), 0, 0)
        caja('tapa', c, (0.15, 0.115, 0.014), toon('g_tapa', '#8a4b3a'), rot=r)
        caja('hojas', c + Vector((0, -0.004, 0.009)), (0.138, 0.104, 0.008), plano('g_hojas', '#f6eeda'), rot=r)
        cilindro('lapiz', Vector(N.NODOS[9][:3]) + Vector((-0.02, -0.04, -0.02)), 0.007, 0.13, plano('g_lapiz', '#4a3020'), rot=(0.7, -0.5, 0))
    pos, mira, luz = camara_de(vista); sol(luz, 3.2); relleno(0.5); camara(pos, mira, orto=2.3)
    bpy.context.view_layer.update()
    # solo se pinta el trozo donde está él: sale lo mismo y tarda mucho menos
    pts = [Vector(n[:3]) for n in N.NODOS] + [piv.location + Vector((x, y, z)) for x in (-.13, .13) for y in (-.16, .13) for z in (-.02, .34)]
    uv = [en_camara(sc, sc.camera, p) for p in pts]; mx, my = 0.15 / (2.3 * 600 / 900), 0.15 / 2.3
    sc.render.use_border = True; sc.render.use_crop_to_border = False
    sc.render.border_min_x = max(0, min(p.x for p in uv) - mx); sc.render.border_max_x = min(1, max(p.x for p in uv) + mx)
    sc.render.border_min_y = max(0, min(p.y for p in uv) - my); sc.render.border_max_y = min(1, max(p.y for p in uv) + my)
    tmp = f'/tmp/gesto_{os.getpid()}.png'; render(tmp); ids = tmp[:-4] + '_ids.png'
    if alto != 900: Image.open(tmp).convert('RGBA').resize((alto * 2 // 3, alto), Image.LANCZOS).save(tmp)
    crayon_capa(tmp, ruta, semilla=semilla, ids_src=ids)
    m = en_camara(sc, sc.camera, Vector(N.NODOS[9][:3]) + Vector((0, 0, -0.06)))
    return m.x * 600, (1 - m.y) * 900

def mediana_rapida():
    """La mediana de crayon.py, con opencv: sale igual (a un tono de 255) y pinta un 20 % antes."""
    import numpy as np, scipy.ndimage as nd
    try: import cv2
    except ImportError: return
    nd.median_filter = lambda a, t: cv2.medianBlur(np.ascontiguousarray(np.clip(a * 255 + 0.5, 0, 255).astype(np.uint8)), t).astype(np.float32) / 255

VISTAS_G = ['perfil', 'cenital', 'cenital_arriba', 'cenital_izquierda', 'cenital_derecha']

def trabajos():
    for vista in VISTAS_G[1:] + VISTAS_G[:1]:   # lo del mapa, primero
        for g in GESTOS:
            for k, fr in enumerate(g()): yield f'{vista}-{g.__name__}-{k}', fr, vista, 900, k
    for modo in ANDARES:
        for fila, _ in FILAS:
            for k in range(9): yield f'andar_{modo}-{fila}-{k}', andar(modo, k, fila != 'perfil'), 'andar_' + fila, 600, k

def cuadros(carpeta, parte='0/1', solo=None):
    os.makedirs(carpeta, exist_ok=True); mediana_rapida(); i, n = map(int, parte.split('/'))
    for j, (nombre, fr, vista, alto, k) in enumerate(t for t in trabajos() if not solo or any(s in t[0] for s in solo.split(','))):
        ruta = os.path.join(carpeta, nombre + '.png')
        if j % n != i or os.path.exists(ruta[:-4] + '.json'): continue
        mano = pintar(fr, vista, ruta, 50 + k % 3, alto)
        json.dump(mano, open(ruta[:-4] + '.json', 'w'))

# --- montar --------------------------------------------------------------------------
def montar(carpeta, assets):
    """Tiras a la escala del reposo (256 px = 1,75 m), con los pies donde los tiene su reposo."""
    from PIL import Image
    f = 256 / (1.75 * 900 / 2.3)
    salida = os.path.join(assets, 'arte/personajes/narrador/gestos'); os.makedirs(salida, exist_ok=True)
    # Dónde pisa en el cuadro de 600x900: el suelo a los pies, visto por cada cámara.
    pies = pies_de_cada_vista(assets, carpeta, f)
    ron = ['// Gestos del narrador al tocar las cosas y al pasar por los sitios. Los hace', '// tools/arte/gestos_narrador.py; misma escala que su reposo. `mano`: dónde queda la',
           '// mano derecha en cada fotograma, para lo que lleve en ella.', 'Reposo(', '    personaje: "narrador",', '    anims: [']
    for vista in VISTAS_G:
        for g in GESTOS:
            frs = g(); n = len(frs); nombre = g.__name__
            ims = [Image.open(os.path.join(carpeta, f'{vista}-{nombre}-{k}.png')) for k in range(n)]
            manos = [json.load(open(os.path.join(carpeta, f'{vista}-{nombre}-{k}.json'))) for k in range(n)]
            cajas = [i.getbbox() for i in ims]
            x0, y0, x1, y1 = min(c[0] for c in cajas) - 6, min(c[1] for c in cajas) - 6, max(c[2] for c in cajas) + 6, max(c[3] for c in cajas) + 6
            W, H = round((x1 - x0) * f), round((y1 - y0) * f); t = Image.new('RGBA', (W * n, H))
            for k, im in enumerate(ims): t.paste(im.crop((x0, y0, x1, y1)).resize((W, H), Image.LANCZOS), (k * W, 0))
            archivo = f'{vista}_{nombre}.png'; t.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(os.path.join(salida, archivo))
            px, py = pies[vista]; m = ', '.join(f'({round((a - x0) * f)}, {round((b - y0) * f)})' for a, b in manos)
            ron.append(f'        Anim(nombre: "{nombre}", vista: "{vista}", archivo: "{archivo}", fotogramas: {n}, ancho: {W}, alto: {H}, '
                       f'ancla: ({round((px - x0) * f)}, {round((py - y0) * f)}), bucle: false, dur: [{", ".join(str(c["dur"]) for c in frs)}], mano: [{m}]),')
    open(os.path.join(salida, 'gestos.ron'), 'w').write('\n'.join(ron + ['    ],', ')']) + '\n')
    for modo in ANDARES:
        h = Image.new('RGBA', (1800, 1500))
        for i, (fila, _) in enumerate(FILAS):
            for k in range(9): h.paste(Image.open(os.path.join(carpeta, f'andar_{modo}-{fila}-{k}.png')).resize((200, 300), Image.LANCZOS), (k * 200, i * 300))
        h.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(os.path.join(assets, f'arte/valle/narrador_perfil/narrador_andar_{modo}_200x300.png'))

def pies_de_cada_vista(assets, carpeta, f):
    """El borde de abajo de los zapatos es el mismo en todos los gestos que no se agachan: se ancla ahí,
    igual que empaquetar.py ancla el reposo (4 px por encima del borde, centrado)."""
    from PIL import Image
    return {v: (300, Image.open(os.path.join(carpeta, f'{v}-saludar-0.png')).getbbox()[3] - 4 / f + 0) for v in VISTAS_G}

if __name__ == '__main__':
    {'cuadros': cuadros, 'montar': montar}[sys.argv[1]](*sys.argv[2:])
