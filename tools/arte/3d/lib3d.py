"""Cel shading pastel para el círculo de los árboles (issue #70).
Materiales de 3 tonos (luz, medio, sombra lavanda), contorno sepia con Freestyle,
cuerpos orgánicos con el modificador Skin (esqueleto de vértices con radios) + subdivisión.
Uso desde otros scripts: from lib3d import *
"""
import bpy, math, bmesh
from mathutils import Vector

SEPIA = '#4a3428'          # mismo contorno que el lápiz del 2D
LAVANDA = '#9d8fc4'        # las sombras tiran a lavanda, nunca a gris ni negro
CREMA = '#fff4dc'          # la luz tira a crema cálida
PAPEL = '#f6efe2'
LUZ_SCREEN = '#ffe2b4'     # la luz se suma en «trama» cálida: aclara sin agrisar los oscuros
SOMBRA_MULT = '#bdb0dc'    # la sombra multiplica por lavanda: conserva el tono y lo enfría

def lin(h):
    h = h.lstrip('#'); c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c] + [1.0]

def mixh(a, b, t):
    a = a.lstrip('#'); b = b.lstrip('#')
    ca = [int(a[i:i + 2], 16) for i in (0, 2, 4)]; cb = [int(b[i:i + 2], 16) for i in (0, 2, 4)]
    return '#' + ''.join('%02x' % round(x + (y - x) * t) for x, y in zip(ca, cb))

def darken(h, k):
    h = h.lstrip('#'); return '#' + ''.join('%02x' % round(int(h[i:i + 2], 16) * k) for i in (0, 2, 4))

def tonos(base):  # referencia para la guía (los mismos que calcula toon)
    """las tres manchas de cada material: luz, medio, sombra"""
    h = lambda c: [int(c.lstrip('#')[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    b, l, s = h(base), h(LUZ_SCREEN), h(SOMBRA_MULT)
    luz = [x + (1 - (1 - x) * (1 - y) - x) * 0.5 for x, y in zip(b, l)]
    som = [x * y for x, y in zip(b, s)]
    f = lambda c: '#' + ''.join('%02x' % round(v * 255) for v in c)
    return f(luz), base, f(som)

def escena(w=1920, h=1080, linea=1.6, fondo=PAPEL):
    # YSSA_LINEA=<grosor> fuerza el contorno (personajes en crayón: el filtro crayon.py lo vuelve trazo de cera)
    import os
    if os.environ.get('YSSA_LINEA'): linea = float(os.environ['YSSA_LINEA']) * w / 600
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = 'BLENDER_EEVEE'
    sc.render.resolution_x, sc.render.resolution_y = w, h
    sc.render.film_transparent = False
    sc.view_settings.view_transform = 'Standard'
    sc.view_settings.look = 'None'
    try:
        sc.eevee.taa_render_samples = int(os.environ.get('YSSA_MUESTRAS', 16))
    except Exception:
        pass
    world = bpy.data.worlds.new('mundo'); sc.world = world; world.use_nodes = True
    bg = world.node_tree.nodes['Background']; bg.inputs[0].default_value = lin(fondo); bg.inputs[1].default_value = 1.0
    # contorno sepia, fino, que adelgaza con la distancia
    sc.render.use_freestyle = linea > 0
    if linea <= 0:
        return sc
    sc.render.line_thickness_mode = 'ABSOLUTE'
    sc.render.line_thickness = linea
    vl = sc.view_layers[0]; fs = vl.freestyle_settings
    fs.crease_angle = math.radians(128)
    ls = fs.linesets[0] if fs.linesets else fs.linesets.new('contorno')
    ls.select_by_visibility = True; ls.select_by_edge_types = True
    ls.select_silhouette = ls.select_border = ls.select_crease = True
    ls.select_contour = True
    st = ls.linestyle or bpy.data.linestyles.new('sepia')
    ls.linestyle = st
    st.color = lin(os.environ.get('YSSA_LINEA_COLOR', SEPIA))[:3]; st.thickness = linea; st.alpha = 0.9
    st.caps = 'ROUND'
    m = st.thickness_modifiers.new('lejos', 'DISTANCE_FROM_CAMERA')
    m.range_min, m.range_max = 2.0, 40.0; m.value_min, m.value_max = 1.4, 0.35
    m.mapping = 'LINEAR'; m.blend = 'MULTIPLY'
    t_ = st.geometry_modifiers.new('temblor', 'PERLIN_NOISE_1D'); t_.amplitude = 0.35; t_.frequency = 6   # trazo de lápiz, no de regla
    return sc

UMBRAL = (0.45, 1.05)   # luz difusa (sol+ambiente) donde se pasa de sombra a medio y de medio a luz

def toon(nombre, base, zonas=(), umbral=UMBRAL, luz_f=0.5):
    """material de 3 tonos (luz crema, medio, sombra lavanda), con color base por zonas del objeto.
    zonas: [(color, [(eje, op, valor), ...])] en coordenadas del objeto; eje en x,y,z,ax (|x|); op '<' o '>'.
    Las zonas no necesitan cortar la malla: los bordes salen limpios aunque la malla sea gruesa."""
    if nombre in bpy.data.materials:
        return bpy.data.materials[nombre]
    m = bpy.data.materials.new(nombre); m.use_nodes = True; m['base'] = base   # para exportar a glTF
    nt = m.node_tree; N = nt.nodes; Lk = nt.links
    for n in list(N): N.remove(n)
    def rgb(c):
        n = N.new('ShaderNodeRGB'); n.outputs[0].default_value = lin(c); return n.outputs[0]
    def mixc(a, b, f, tipo='MIX'):
        n = N.new('ShaderNodeMix'); n.data_type = 'RGBA'; n.blend_type = tipo
        if isinstance(f, float): n.inputs[0].default_value = f
        else: Lk.new(f, n.inputs[0])
        Lk.new(a, n.inputs[6]); Lk.new(b, n.inputs[7]); return n.outputs[2]
    def math_(op, a, b):
        n = N.new('ShaderNodeMath'); n.operation = op
        for i, v in enumerate((a, b)):
            if isinstance(v, (int, float)): n.inputs[i].default_value = v
            else: Lk.new(v, n.inputs[i])
        return n.outputs[0]
    base_out = rgb(base)
    if zonas:
        tc = N.new('ShaderNodeTexCoord'); sep = N.new('ShaderNodeSeparateXYZ'); Lk.new(tc.outputs['Object'], sep.inputs[0])
        ejes = dict(x=sep.outputs[0], y=sep.outputs[1], z=sep.outputs[2]); ejes['ax'] = math_('ABSOLUTE', sep.outputs[0], 0)
        for col, conds in zonas:
            f = None
            for eje, op, v in conds:
                if isinstance(eje, dict):   # combinación lineal, p. ej. {'ax': 1, 'z': -0.4}
                    acc = None
                    for k_, w_ in eje.items():
                        t_ = math_('MULTIPLY', ejes[k_], w_)
                        acc = t_ if acc is None else math_('ADD', acc, t_)
                    src = acc
                else:
                    src = ejes[eje]
                c = math_('LESS_THAN' if op == '<' else 'GREATER_THAN', src, v)
                f = c if f is None else math_('MULTIPLY', f, c)
            base_out = mixc(base_out, rgb(col), f)
    luz = mixc(base_out, rgb(LUZ_SCREEN), luz_f, 'SCREEN')
    sombra = mixc(base_out, rgb(SOMBRA_MULT), 1.0, 'MULTIPLY')
    dif = N.new('ShaderNodeBsdfDiffuse'); dif.inputs[0].default_value = (1, 1, 1, 1)
    s2r = N.new('ShaderNodeShaderToRGB'); bw = N.new('ShaderNodeRGBToBW')
    Lk.new(dif.outputs[0], s2r.inputs[0]); Lk.new(s2r.outputs[0], bw.inputs[0])
    s1 = math_('GREATER_THAN', bw.outputs[0], umbral[0]); s2 = math_('GREATER_THAN', bw.outputs[0], umbral[1])
    col = mixc(mixc(sombra, base_out, s1), luz, s2)
    em = N.new('ShaderNodeEmission'); Lk.new(col, em.inputs[0])
    out = N.new('ShaderNodeOutputMaterial'); Lk.new(em.outputs[0], out.inputs[0])
    m.diffuse_color = lin(base)
    return m

def plano(nombre, color):
    """material sin sombreado (ojos, cejas, detalles pintados)"""
    m = bpy.data.materials.get(nombre)
    if m: return m
    m = bpy.data.materials.new(nombre); m.use_nodes = True; m['base'] = color; m['sin_luz'] = True
    N = m.node_tree.nodes
    for n in list(N): N.remove(n)
    out = N.new('ShaderNodeOutputMaterial'); em = N.new('ShaderNodeEmission'); em.inputs[0].default_value = lin(color)
    m.node_tree.links.new(em.outputs[0], out.inputs[0]); return m

def sol(direc=(-0.5, 0.35, -0.8), energia=4.0, color=CREMA, angulo=0.0):
    d = bpy.data.lights.new('sol', 'SUN'); d.energy = energia; d.color = lin(color)[:3]; d.angle = math.radians(angulo)
    for k, v in (('shadow_filter_radius', 0.0), ('use_shadow_jitter', False), ('shadow_jitter_overblur', 0.0)):
        if hasattr(d, k): setattr(d, k, v)
    o = bpy.data.objects.new('sol', d); bpy.context.scene.collection.objects.link(o)
    o.rotation_euler = Vector(direc).to_track_quat('-Z', 'Y').to_euler(); return o

def relleno(energia=0.5, fondo=PAPEL):
    """luz ambiente suave (el lado en sombra no se hunde); la cámara sigue viendo el fondo de papel"""
    nt = bpy.context.scene.world.node_tree; N = nt.nodes
    for n in list(N): N.remove(n)
    out = N.new('ShaderNodeOutputWorld'); lp = N.new('ShaderNodeLightPath')
    a = N.new('ShaderNodeBackground'); a.inputs[0].default_value = (1, 1, 1, 1); a.inputs[1].default_value = energia
    b = N.new('ShaderNodeBackground'); b.inputs[0].default_value = lin(fondo); b.inputs[1].default_value = 1.0
    mx = N.new('ShaderNodeMixShader')
    nt.links.new(lp.outputs['Is Camera Ray'], mx.inputs[0]); nt.links.new(a.outputs[0], mx.inputs[1]); nt.links.new(b.outputs[0], mx.inputs[2])
    nt.links.new(mx.outputs[0], out.inputs[0])

def camara(pos, mira, lente=35, orto=None):
    c = bpy.data.cameras.new('cam'); c.lens = lente
    if orto: c.type = 'ORTHO'; c.ortho_scale = orto
    o = bpy.data.objects.new('cam', c); bpy.context.scene.collection.objects.link(o)
    o.location = pos; o.rotation_euler = (Vector(mira) - Vector(pos)).to_track_quat('-Z', 'Y').to_euler()
    bpy.context.scene.camera = o; return o

def link(o, col=None):
    (col or bpy.context.scene.collection).objects.link(o); return o

def malla(nombre, verts, faces, mat=None, suave=True):
    me = bpy.data.meshes.new(nombre); me.from_pydata(verts, [], faces); me.update()
    o = bpy.data.objects.new(nombre, me); link(o)
    if mat: me.materials.append(mat)
    if suave:
        for p in me.polygons: p.use_smooth = True
    return o

def caja(nombre, c, s, mat, bisel=0.0, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cube_add(location=c, rotation=rot); o = bpy.context.object; o.name = nombre
    o.scale = (s[0] / 2, s[1] / 2, s[2] / 2); bpy.ops.object.transform_apply(scale=True)
    o.data.materials.append(mat)
    if bisel:
        b = o.modifiers.new('bisel', 'BEVEL'); b.width = bisel; b.segments = 2
    return o

def esfera(nombre, c, r, mat, esc=(1, 1, 1), seg=24):
    bpy.ops.mesh.primitive_uv_sphere_add(location=c, radius=r, segments=seg, ring_count=seg // 2)
    o = bpy.context.object; o.name = nombre; o.scale = esc; o.data.materials.append(mat)
    bpy.ops.object.shade_smooth(); return o

def cilindro(nombre, c, r, h, mat, rot=(0, 0, 0), seg=24):
    bpy.ops.mesh.primitive_cylinder_add(location=c, radius=r, depth=h, rotation=rot, vertices=seg)
    o = bpy.context.object; o.name = nombre; o.data.materials.append(mat); bpy.ops.object.shade_smooth(); return o

def piel(nombre, nodos, aristas, mats=None, sub=2, zonas=None, suavizar=0):
    """cuerpo orgánico: nodos = [(x,y,z,radio_x,radio_y)], aristas = [(i,j)].
    zonas: función(centro_cara)->índice de material para vestir por regiones."""
    me = bpy.data.meshes.new(nombre); me.from_pydata([n[:3] for n in nodos], aristas, []); me.update()
    o = bpy.data.objects.new(nombre, me); link(o)
    sk = o.modifiers.new('piel', 'SKIN'); sk.branch_smoothing = 1.0
    if suavizar:   # suavizar la malla gruesa antes de subdividir redondea hombros y caderas
        sm = o.modifiers.new('suave', 'SMOOTH'); sm.factor = 0.8; sm.iterations = suavizar
    o.modifiers.new('sub', 'SUBSURF').levels = sub
    o.modifiers['sub'].render_levels = sub
    for v, n in zip(me.skin_vertices[0].data, nodos):
        v.radius = (n[3], n[4] if len(n) > 4 else n[3])
    me.skin_vertices[0].data[0].use_root = True
    bpy.context.view_layer.objects.active = o; o.select_set(True)
    for mod in list(o.modifiers):
        bpy.ops.object.modifier_apply(modifier=mod.name)
    o.select_set(False)
    if mats:
        for m in mats: o.data.materials.append(m)
        if zonas:
            for p in o.data.polygons: p.material_index = zonas(p.center)
    for p in o.data.polygons: p.use_smooth = True
    return o

RES_CARNE = 0.006
def carne(nombre, nodos, aristas, mats=None, res=None, paso=0.25):
    """volumen orgánico con metabolas: nodos = [(x,y,z,rx,ry)], aristas = [(i,j)].
    Cada hueso se llena de elipsoides que se funden; un objeto por familia (brazos y piernas aparte
    para que no se peguen al torso). Radio calibrado: la superficie sale al 71 % del radio del elemento."""
    res = res or RES_CARNE
    mb = bpy.data.metaballs.new(nombre); mb.resolution = res; mb.render_resolution = res; mb.threshold = 0.6
    o = bpy.data.objects.new(nombre, mb); link(o)
    for i, j in aristas:
        a, b = nodos[i], nodos[j]
        A, B = Vector(a[:3]), Vector(b[:3]); L = (B - A).length
        ra = (a[3], a[4] if len(a) > 4 else a[3]); rb = (b[3], b[4] if len(b) > 4 else b[3])
        k = max(2, int(L / (paso * min(ra[0], rb[0], ra[1], rb[1]))) + 1)
        for t in range(k + 1):
            f = t / k; rx = ra[0] + (rb[0] - ra[0]) * f; ry = ra[1] + (rb[1] - ra[1]) * f; R = max(rx, ry)
            e = mb.elements.new(type='ELLIPSOID'); e.co = A.lerp(B, f); e.radius = R / 0.71; e.stiffness = 2.0
            e.size_x = rx / R; e.size_y = ry / R; e.size_z = 1.0
    bpy.context.view_layer.objects.active = o
    for x in bpy.context.selected_objects: x.select_set(False)
    o.select_set(True)
    bpy.ops.object.convert(target='MESH'); m = bpy.context.object; m.name = nombre
    if mats:
        for mt in mats: m.data.materials.append(mt)
    for p in m.data.polygons: p.use_smooth = True
    m.select_set(False)
    return m

def render(ruta):
    sc = bpy.context.scene; sc.render.filepath = ruta; sc.render.image_settings.file_format = 'PNG'
    bpy.ops.render.render(write_still=True)
    import os
    if os.environ.get('YSSA_IDS'):   # segunda pasada plana (sin sol, luz igual por todas partes): cada zona de color
        render_ids(ruta[:-4] + '_ids.png')   # sale en un tono liso; crayon.py saca de ahí las líneas

def render_ids(ruta):
    sc = bpy.context.scene
    for o in sc.objects:
        if o.type == 'LIGHT': o.hide_render = True
    bg = sc.world.node_tree.nodes['Background']; antes = bg.inputs[1].default_value; bg.inputs[1].default_value = 0.75   # cae en el tono medio del toon: el color propio de la zona
    try: m_ = sc.eevee.taa_render_samples; sc.eevee.taa_render_samples = 4
    except Exception: m_ = None
    sc.render.filepath = ruta; bpy.ops.render.render(write_still=True)
    if m_: sc.eevee.taa_render_samples = m_
    bg.inputs[1].default_value = antes
    for o in sc.objects:
        if o.type == 'LIGHT': o.hide_render = False

def cabeza(nombre, hc, piel_hex, pelo_hex, rnd, ojo='#4a3424', estilo='corto', ancho=1.0, largo=1.0,
           mandibula=0.30, nariz=1.0, labio='#b8756a', lados=False, pestanas=False, mono=False, ojos=1.0):
    """Cabeza con forma definida (no balón): sienes planas, pómulos, mandíbula que se cierra,
    mentón, nuca; arco de las cejas que hace sombra sobre los ojos, nariz con aletas, párpado
    superior (mirada neutra), labios, orejas y pelo en casco con mechones. Devuelve la lista de objetos.
    Medidas en metros alrededor de hc (centro del cráneo)."""
    import bmesh as _bm
    objs = [cilindro(nombre + '_cuello', hc + Vector((0, 0.01, -0.13)), 0.042, 0.12, toon(nombre + '_piel', piel_hex))]
    mp = toon(nombre + '_piel', piel_hex); mpe = toon(nombre + '_pelo', pelo_hex, luz_f=0.18)
    mso = toon(nombre + '_piel_sombra', darken(piel_hex, 0.86))
    bpy.ops.mesh.primitive_uv_sphere_add(location=(0, 0, 0), radius=1, segments=40, ring_count=26)
    h = bpy.context.object; h.name = nombre + '_cabeza'
    bm = _bm.new(); bm.from_mesh(h.data)
    for v in bm.verts:
        x, y, z = v.co
        if y < 0 and -1.0 < z < 0.0:   # cara llena por delante en la mitad baja: de perfil, boca y nariz se apoyan en la cara
            r = math.sqrt(max(1e-6, 1 - z * z)); c = math.sqrt(max(0.0, 1 - (x / r) ** 2))
            f = 1.0 if z > -0.8 else max(0.0, (1 + z) / 0.2)
            y = -max(-y, f * c)
        sx, sy, sz = 0.078 * ancho, 0.1, 0.112 * largo
        if z < 0:
            t = -z
            sx *= 1 - mandibula * t ** 1.5            # la mandíbula se cierra hacia el mentón
            sy *= 1 - 0.16 * t
        if 0.05 < z < 0.6: sx *= 1 - 0.07 * (1 - abs(y))   # sienes algo planas
        if -0.35 < z < 0.05 and y < -0.3: sx *= 1.05       # pómulos
        if y > 0.2 and z > -0.2: sy *= 1.08                 # nuca
        X, Y, Z = x * sx, y * sy, z * sz
        if y < -0.5 and z < -0.65: Y -= 0.012               # mentón adelante
        if y < -0.6 and z > 0.25: Y += 0.008 * (z - 0.25)   # frente que se va hacia atrás
        v.co = Vector((X, Y, Z))
    bm.to_mesh(h.data); bm.free(); h.location = hc
    h.data.materials.append(mp); bpy.ops.object.shade_smooth(); objs.append(h)
    fy = -0.1  # plano de la cara
    # arco de las cejas: una repisa suave que da sombra a los ojos
    objs.append(esfera(nombre + '_arco', hc + Vector((0, fy + 0.014, 0.03)), 0.05, mp, esc=(1.35 * ancho, 0.32, 0.26)))
    # ojos hundidos bajo el arco: blanco pequeño, iris, párpado superior
    for s in (-1, 1):
        c = hc + Vector((s * 0.031 * ancho, fy + 0.012, 0.008))
        objs.append(esfera(nombre + '_ojo', c, 0.013 * ojos, plano(nombre + '_blanco', '#f4ece0'), esc=(1.35, 0.5, 0.75)))
        objs.append(esfera(nombre + '_iris', c + Vector((0, -0.006, -0.001)), 0.0075 * ojos, plano(nombre + '_iris', ojo), esc=(1, 0.5, 1.1)))
        pa = esfera(nombre + '_parpado', c + Vector((0, -0.002, 0.0085 * ojos)), 0.0145 * ojos, mso, esc=(1.4, 0.6, 0.45)); objs.append(pa)
        ce = esfera(nombre + '_ceja', c + Vector((s * 0.002, -0.006, 0.029)), 0.019, plano(nombre + '_ceja', darken(pelo_hex, 0.8)), esc=(1.3, 0.3, 0.22))
        ce.rotation_euler = (0, s * -0.15, 0); objs.append(ce)
        objs.append(esfera(nombre + '_oreja', hc + Vector((s * 0.079 * ancho, 0.006, -0.008)), 0.026, mp, esc=(0.4, 0.75, 1.2)))
    # nariz: puente, punta y aletas
    pu = esfera(nombre + '_puente', hc + Vector((0, fy - 0.004, -0.012)), 0.014 * nariz, mp, esc=(0.75, 0.9, 2.2))
    pu.rotation_euler = (math.radians(-14), 0, 0); objs.append(pu)
    objs.append(esfera(nombre + '_punta', hc + Vector((0, fy - 0.006 * nariz, -0.036)), 0.011 * nariz, mp, esc=(1.05, 1, 0.9)))
    for s in (-1, 1):
        objs.append(esfera(nombre + '_aleta', hc + Vector((s * 0.012 * nariz, fy - 0.004, -0.042)), 0.008 * nariz, mso, esc=(1, 0.9, 0.8)))
    # boca neutra
    objs.append(esfera(nombre + '_labio_sup', hc + Vector((0, fy + 0.004, -0.062)), 0.018, plano(nombre + '_labio', darken(labio, 0.85)), esc=(1.25, 0.35, 0.22)))
    objs.append(esfera(nombre + '_labio_inf', hc + Vector((0, fy + 0.006, -0.07)), 0.016, toon(nombre + '_labio_t', labio), esc=(1.15, 0.38, 0.3)))
    # pelo: casco recortado por la línea del nacimiento, con relieve de mechones
    p = h.copy(); p.data = h.data.copy(); link(p); p.name = nombre + '_pelo'
    bm = _bm.new(); bm.from_mesh(p.data)
    largo_atras = {'corto': -0.06, 'medio': -0.07, 'largo': -0.16, 'recogido': -0.02}[estilo]
    def fuera(v):
        x, y, z = v.co
        if y < -0.04: return z < 0.05 + 0.25 * max(0.0, abs(x) - 0.04) - 0.6 * min(0.0, y + 0.04) * 0.0 - (0.0 if estilo != 'largo' else -0.01)
        return z < largo_atras + (0.04 if y < 0.03 else 0.0)
    kill = [v for v in bm.verts if fuera(v)]
    for v in bm.verts: v.co *= 1.07 + 0.03 * max(0.0, v.co.z) / 0.12
    _bm.ops.delete(bm, geom=kill, context='VERTS'); bm.to_mesh(p.data); bm.free()
    p.data.materials.clear(); p.data.materials.append(mpe)
    p.modifiers.new('grosor', 'SOLIDIFY').thickness = 0.016
    tx = bpy.data.textures.get('mechones') or bpy.data.textures.new('mechones', 'CLOUDS'); tx.noise_scale = 0.025
    d = p.modifiers.new('mechones', 'DISPLACE'); d.texture = tx; d.strength = 0.01
    objs.append(p)
    if estilo == 'largo':   # melena que cae por detrás de los hombros
        objs.append(esfera(nombre + '_melena', hc + Vector((0, 0.035, -0.1)), 0.09, mpe, esc=(1.05, 0.7, 1.5)))
    if estilo == 'recogido' or mono:
        objs.append(esfera(nombre + '_mono', hc + Vector((0, 0.1, 0.05)), 0.05, mpe, esc=(1.1, 1, 0.95)))
    if lados:   # mechones que enmarcan la cara
        for s_ in (-1, 1):
            o = esfera(nombre + '_lado', hc + Vector((s_ * 0.064 * ancho, -0.05, -0.03)), 0.028, mpe, esc=(0.5, 0.7, 2.9))
            o.rotation_euler = (0.15, s_ * 0.12, 0); objs.append(o)
    if pestanas:
        for s_ in (-1, 1):
            c = hc + Vector((s_ * 0.031 * ancho, fy + 0.006, 0.0135))
            objs.append(esfera(nombre + '_pestana', c, 0.0145, plano(nombre + '_pest', darken(pelo_hex, 0.6)), esc=(1.45, 0.45, 0.14)))
    for i in range(6):   # mechones del flequillo
        x = -0.05 + i * 0.02
        bpy.ops.mesh.primitive_cone_add(vertices=8, radius1=0.016, radius2=0.002, depth=0.045,
                                        location=hc + Vector((x * ancho, fy + 0.014 + abs(x) * 0.3, 0.068)))
        c = bpy.context.object; c.rotation_euler = (math.radians(198 + rnd.uniform(-6, 6)), math.radians(-22 + rnd.uniform(-8, 8)), 0)
        c.scale = (1, 0.45, 1); c.data.materials.append(mpe); bpy.ops.object.shade_smooth(); objs.append(c)
    return objs


def a_gltf(objs, ruta):
    """Exporta objetos a .glb para el juego: cada material toon pasa a un material estándar con su color base
    (el juego le pone su cel shading pastel encima); curvas y modificadores se aplican en malla."""
    bpy.ops.object.select_all(action='DESELECT')
    sel = []
    for o in objs:
        for x in [o] + list(o.children_recursive):
            if x.type == 'CURVE':
                bpy.context.view_layer.objects.active = x; x.select_set(True)
                bpy.ops.object.convert(target='MESH'); x.select_set(False)
            sel.append(x)
    cache = {}
    for x in sel:
        if x.type != 'MESH': continue
        for i, ms in enumerate(x.material_slots):
            mt = ms.material
            if mt is None or 'base' not in mt.keys(): continue
            if mt.name not in cache:
                g = bpy.data.materials.new('gl_' + mt.name); g.use_nodes = True
                b = g.node_tree.nodes.get('Principled BSDF')
                b.inputs['Base Color'].default_value = lin(mt['base']); b.inputs['Roughness'].default_value = 1.0
                if mt.get('sin_luz'):
                    b.inputs['Emission Color'].default_value = lin(mt['base']); b.inputs['Emission Strength'].default_value = 1.0
                cache[mt.name] = g
            ms.material = cache[mt.name]
    for x in sel: x.select_set(True)
    bpy.ops.export_scene.gltf(filepath=ruta, export_format='GLB', use_selection=True, export_apply=True, export_yup=True)
    bpy.ops.object.select_all(action='DESELECT')
