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
                  brazos='noa', falda='#8a7262', postura={2: (0, 0.035, 0), 3: (0, 0.03, 0)}, semilla=3),
    'ari': dict(altura=1.16, ancho=0.8, cadera=0.95, hombro=0.88, cabeza=1.06, ropa='#7fb3d8', pant='#c8b08a', piel='#d8ab86',
                pelo='#3d2b1d', estilo='corto', ojo='#3b2a1e', zap='#8a4a3a', mandibula=0.16, nariz=0.65, labio='#c98070',
                ancho_cara=1.1, largo_cara=0.9, pestanas=False, ojos=1.3, nino=True, revuelto=True, mochila='#c9a04a',
                postura={2: (0, -0.015, 0), 3: (0, -0.035, 0.005)}, semilla=5),
    # Joel: el hermano; ropa de obra, cinturón de herramientas y un rollo de cuerda al hombro (rutas y cuerdas)
    'joel': dict(altura=1.8, ancho=1.12, cadera=1.0, hombro=1.18, cabeza=0.98, ropa='#d98a46', pant='#5f6f8a', piel='#d3a27e',
                 pelo='#4a3020', estilo='corto', ojo='#3b2a1e', zap='#5e4232', mandibula=0.42, nariz=1.08, labio='#b07466',
                 ancho_cara=1.02, largo_cara=1.04, pestanas=False, ojos=0.95, cinturon='#6a4a34', cuerda_hombro=True, sombrero='#8a6a44',
                 postura={2: (0, -0.04, 0), 3: (0, -0.07, -0.01), 4: (0, -0.03, 0), 7: (0, -0.03, 0), 11: (0, -0.03, -0.01), 14: (0, -0.03, -0.01)}, semilla=7),
    # Edda: la vecina mayor; pelo blanco recogido, blusa malva, falda y chal ocre, algo encorvada
    'edda': dict(altura=1.58, ancho=0.98, cadera=1.1, hombro=0.9, cabeza=1.1, ropa='#9a6ab0', pant='#6f5a7a', piel='#ecc2a0',
                 pelo='#e2ddd4', estilo='recogido', mono=True, ojo='#4a3a30', zap='#5a4438', mandibula=0.34, nariz=0.95, labio='#b98078',
                 ancho_cara=1.0, largo_cara=0.98, pestanas=False, ojos=0.85, falda='#6f5a7a', chal='#e0aa58', mayor=1.0, encorvada=0.05, semilla=11),
    # Orla: la madre de Clara; cocinera que calcula precios en voz alta; delantal sobre vestido verde oliva, pelo canoso recogido
    'orla': dict(altura=1.6, ancho=1.06, cadera=1.15, hombro=0.96, cabeza=1.0, ropa='#7c8a5a', pant='#6a5a48', piel='#dcae8a',
                 pelo='#9a8f86', estilo='recogido', mono=True, ojo='#4a3424', zap='#6a4a36', mandibula=0.3, nariz=0.9, labio='#c07a6e',
                 ancho_cara=1.06, largo_cara=0.96, pestanas=True, ojos=0.95, falda='#6a5a48', delantal='#efe4cc', mayor=0.7, cesto='#c49a5a',
                 postura={0: (0, -0.02, 0), 1: (0, -0.02, 0), 2: (0, 0.02, 0), 3: (0, 0.03, 0), 5: (-0.04, 0, 0.02), 6: (-0.07, 0, 0.04)}, semilla=13),
    # Mara: unos 50 años, la más corpulenta; pelo gris muy corto, camisa verde, pantalón azul, chaleco ocre de trabajo
    'mara': dict(altura=1.7, ancho=1.16, cadera=1.08, hombro=1.08, cabeza=1.0, ropa='#6f8f6a', pant='#6f86a8', piel='#a8714f',
                 pelo='#c9c0b0', estilo='corto', ojo='#3a281c', zap='#4e3a2e', mandibula=0.36, nariz=1.0, labio='#8a5448',
                 ancho_cara=1.06, largo_cara=1.0, pestanas=False, ojos=0.82, rapado=True, mayor=0.8, chaleco='#a87a3a',
                 postura={2: (0, -0.02, 0.01), 4: (-0.02, 0.03, 0.01), 7: (0.02, 0.03, 0.01), 5: (-0.04, 0.02, 0), 8: (0.04, 0.02, 0), 6: (-0.05, 0, 0), 9: (0.05, 0, 0),
                          11: (-0.03, 0, 0), 12: (-0.05, 0, 0), 14: (0.03, 0, 0), 15: (0.05, 0, 0)}, semilla=17),

    # Ilse: archivista; delgada y alta, cara estrecha, lentes redondos, melena oscura, blusa verde con cuello claro
    'ilse': dict(altura=1.76, ancho=0.86, cadera=1.0, hombro=0.92, cabeza=0.98, ropa='#7f9a4e', pant='#6f86a8', piel='#c99470',
                 pelo='#3a2a20', estilo='largo', lados=True, ojo='#3a281c', zap='#4e3a2e', mandibula=0.42, nariz=0.88, labio='#a86a5e',
                 ancho_cara=0.9, largo_cara=1.06, pestanas=True, ojos=1.0, lentes='redondos', legajos='#e8dcc0',
                 postura={3: (0, -0.05, -0.01), 2: (0, -0.02, 0), 4: (0.02, -0.02, -0.01), 7: (-0.02, -0.02, -0.01), 5: (0.03, 0, 0), 6: (0.04, 0, 0.02)}, semilla=19),
    # Emil: el físico, el más alto; pelo revuelto castaño claro, abrigo largo color tabaco sobre camisa clara, anillo
    'emil': dict(altura=1.88, ancho=0.92, cadera=0.98, hombro=1.0, cabeza=0.98, ropa='#c79a62', pant='#7a6a5a', piel='#f0c4a0',
                 pelo='#9a6a44', estilo='corto', revuelto=True, ojo='#4a6a7a', zap='#5a4030', mandibula=0.4, nariz=1.04, labio='#c08070',
                 ancho_cara=0.98, largo_cara=1.04, pestanas=False, ojos=0.95, falda='#c79a62', falda_hasta=0.5, peto='#e8cf9a', bufanda='#4a6a7a', bufanda_larga=True,
                 postura={2: (0, 0.02, 0), 3: (0, 0.025, 0), 5: (-0.03, 0.01, 0.05), 6: (0.05, -0.02, 0.12), 8: (0.03, 0.01, 0.05), 9: (-0.05, -0.02, 0.12)}, semilla=23),
    # vecino: un extraño cualquiera del Valle (percepción: fantasmas y enjambres); no es un personaje con nombre
    'vecino': dict(altura=1.72, ancho=1.0, cadera=1.02, hombro=1.0, cabeza=1.0, ropa='#c9a46a', pant='#6a5a48', piel='#d8a888',
                   pelo='#3a2a20', estilo='corto', ojo='#3b2a1e', zap='#4e3a2e', mandibula=0.34, nariz=1.0, labio='#b87a6a',
                   ancho_cara=1.02, largo_cara=1.0, pestanas=False, ojos=0.95, semilla=501),
    # Bruno: el encargado que quiere aceptarlo todo; ancho, lentes cuadrados, pelo negro corto, camisa malva
    'bruno': dict(altura=1.74, ancho=1.12, cadera=1.06, hombro=1.04, cabeza=1.0, ropa='#8a6f9a', pant='#4f5a6a', piel='#e0ad86',
                  pelo='#2e2219', estilo='corto', ojo='#3b2a1e', zap='#3e3430', mandibula=0.3, nariz=1.0, labio='#b87a6a',
                  ancho_cara=1.06, largo_cara=0.98, pestanas=False, ojos=1.0, lentes='cuadrados', tablilla=True,
                  postura={3: (0, 0.0, 0.015), 4: (0, 0, 0.02), 7: (0, 0, 0.02), 8: (-0.02, -0.1, 0.12), 9: (-0.13, -0.2, 0.32)}, semilla=29),
    # --- gente del guion que aún no tenía dibujo (pedido de programación, 2026-12-23) ---
    # Vera: la prima; 24 años, dirige un observatorio; melena oscura a media altura, chaqueta azul tinta con cuello claro, libreta
    'vera': dict(altura=1.66, ancho=0.9, cadera=1.02, hombro=0.94, cabeza=1.0, ropa='#3f5a7a', pant='#5a5048', piel='#c99470',
                 pelo='#2a1e18', estilo='medio', lados=True, ojo='#3a281c', zap='#3e3430', mandibula=0.3, nariz=0.86, labio='#b8706a',
                 ancho_cara=0.95, largo_cara=1.02, pestanas=True, ojos=1.05, legajos='#e8dcc0',
                 postura={2: (0, -0.01, 0.01), 3: (0, -0.015, 0.01)}, semilla=31),
    # Niko: estudiante flaco y amable que diseñó la baliza; muy alto y delgado, pelo revuelto claro, jersey mostaza, mochila
    'niko': dict(altura=1.86, ancho=0.82, cadera=0.96, hombro=0.92, cabeza=0.98, ropa='#c9a24a', pant='#4f5a6a', piel='#f0c8a4',
                 pelo='#b98a52', estilo='corto', revuelto=True, ojo='#4a6a7a', zap='#5a4030', mandibula=0.26, nariz=1.0, labio='#c08070',
                 ancho_cara=0.9, largo_cara=1.08, pestanas=False, ojos=1.05, mochila='#6a7a5a', lentes='redondos',
                 postura={2: (0, 0.02, 0), 3: (0, 0.04, -0.005)}, semilla=33),
    # Ivo: el muchacho que se queda apartado (gimnasio de Ivo, el regreso); adolescente, sudadera granate, hombros caídos
    'ivo': dict(altura=1.62, ancho=0.86, cadera=0.96, hombro=0.9, cabeza=1.02, ropa='#8a3e46', pant='#3f4a5a', piel='#b07a58',
                pelo='#1e1612', estilo='corto', revuelto=True, ojo='#2e2018', zap='#e8e2d6', mandibula=0.24, nariz=0.86, labio='#9a5e52',
                ancho_cara=0.96, largo_cara=1.0, pestanas=False, ojos=1.1, nino=True,
                postura={3: (0, -0.02, -0.01), 4: (0.01, 0, -0.025), 7: (-0.01, 0, -0.025)}, semilla=35),
    # Arno: el de la máquina de tala del borde poniente; fornido, pelo gris rapado, mono de trabajo y cinturón de herramientas
    'arno': dict(altura=1.78, ancho=1.18, cadera=1.04, hombro=1.14, cabeza=1.0, ropa='#7a6a4a', pant='#7a6a4a', piel='#c98e68',
                 pelo='#8a8580', estilo='corto', ojo='#3a281c', zap='#4e3a2e', mandibula=0.46, nariz=1.1, labio='#a86a5e',
                 ancho_cara=1.06, largo_cara=1.0, pestanas=False, ojos=0.9, cinturon='#5a4030', mayor=0.4, semilla=37),
    # Elin: descendiente de Ari, doscientos veinte años después (no va a material público); joven adulta, pelo castaño trenzado
    'elin': dict(altura=1.64, ancho=0.9, cadera=1.04, hombro=0.92, cabeza=1.0, ropa='#e0a070', pant='#6a7a8a', piel='#d8ab86',
                 pelo='#5a3a24', estilo='largo', lados=True, ojo='#3b2a1e', zap='#6e4a36', mandibula=0.3, nariz=0.82, labio='#c07a6e',
                 ancho_cara=1.02, largo_cara=0.98, pestanas=True, ojos=1.12, bufanda='#7fb3d8', semilla=39),
    # Leira: investigadora del observatorio (el regreso); mediana edad, pelo rojizo recogido, abrigo largo verde botella
    'leira': dict(altura=1.7, ancho=0.94, cadera=1.06, hombro=0.94, cabeza=1.0, ropa='#3e6a5a', pant='#4e4a52', piel='#ecc2a0',
                  pelo='#a85a34', estilo='recogido', mono=True, ojo='#4a6a5a', zap='#3e3430', mandibula=0.36, nariz=0.94, labio='#b87468',
                  ancho_cara=0.96, largo_cara=1.04, pestanas=True, ojos=1.0, falda='#3e6a5a', falda_hasta=0.5, mayor=0.3, semilla=41),
    # Noa: la pequeña de la casa; cuando no va en brazos, apenas camina
    'noa': dict(altura=0.82, ancho=0.72, cadera=1.0, hombro=0.82, cabeza=1.25, ropa='#f0d8a8', pant='#f0d8a8', piel='#ecc2a0',
                pelo='#7a5236', estilo='corto', ojo='#3b2a1e', zap='#d0705e', mandibula=0.1, nariz=0.55, labio='#d08a7a',
                ancho_cara=1.15, largo_cara=0.86, pestanas=False, ojos=1.4, nino=True, semilla=43),
    # Kai: hermano de Clara, repara aparatos; pelo oscuro con coleta corta, camisa de cuadros roja apagada, cinturón con herramientas
    'kai': dict(altura=1.76, ancho=1.0, cadera=1.0, hombro=1.04, cabeza=1.0, ropa='#a8524a', pant='#4f5a6a', piel='#d8a07a',
                pelo='#3a2418', estilo='medio', ojo='#3b2a1e', zap='#4e3a2e', mandibula=0.4, nariz=0.96, labio='#b07466',
                ancho_cara=1.0, largo_cara=1.02, pestanas=False, ojos=0.98, cinturon='#6a4a34', semilla=45),
    # Aron: el carpintero que leía el Libro; mayor, delantal de cuero sobre camisa crema, pelo blanco
    'aron': dict(altura=1.72, ancho=1.04, cadera=1.02, hombro=1.02, cabeza=1.0, ropa='#e2d4b4', pant='#5a4a3a', piel='#d3a27e',
                 pelo='#ecebe6', estilo='corto', ojo='#3a281c', zap='#4e3a2e', mandibula=0.42, nariz=1.08, labio='#a86a5e',
                 ancho_cara=1.02, largo_cara=1.04, pestanas=False, ojos=0.9, delantal='#8a5a38', mayor=1.0, encorvada=0.03, semilla=47),
    # Erik: el padre del narrador; se sienta de lado, como listo para levantarse; chaqueta gris, mayor
    'erik': dict(altura=1.76, ancho=0.94, cadera=0.98, hombro=0.98, cabeza=0.98, ropa='#6a6a70', pant='#4a4a50', piel='#e0b08c',
                 pelo='#c8c2b8', estilo='corto', ojo='#3b2a1e', zap='#3e3430', mandibula=0.42, nariz=1.04, labio='#b07466',
                 ancho_cara=0.98, largo_cara=1.06, pestanas=False, ojos=0.95, mayor=0.9,
                 postura={2: (0.015, 0, 0), 3: (0.02, 0, 0)}, semilla=49),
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
    # cuerpo más definido pero natural (Ana, 2026-12-23): pecho y cadera con fondo, cintura algo más estrecha
    for i_, (fx, fy) in {0: (1.0, 1.1), 1: (0.94, 1.0), 2: (1.0, 1.18)}.items():
        x_, y_, z_, rx_, ry_ = n[i_][:5]; n[i_] = (x_, y_, z_, rx_ * fx, ry_ * fy, *n[i_][5:])
    if p.get('encorvada'):   # la espalda se curva: hombros y cuello adelante y abajo
        e = p['encorvada']
        for i in (2, 3, 4, 7):
            x, y, z, *r = n[i]; n[i] = (x, y - e * (1.4 if i == 3 else 1.0), z - e * 0.4, *r)
    if p.get('brazos') == 'noa':   # sostiene a Noa contra el pecho
        n[5] = (-0.17 * w, -0.1, (zs - 0.3) * f, *n[5][3:]); n[6] = (-0.05 * w, -0.2, (zs - 0.24) * f, *n[6][3:])
        n[8] = (0.17 * w, -0.1, (zs - 0.26) * f, *n[8][3:]); n[9] = (0.04 * w, -0.21, (zs - 0.16) * f, *n[9][3:])
    for i, (dx, dy, dz) in p.get('postura', {}).items():   # postura propia: silueta reconocible de cada uno
        x, y, z, *r = n[i]; n[i] = (x + dx, y + dy, z + dz, *r)
    return n, zc * f, (zn * f)

def personaje(pid, loc=(0, 0, 0), rotz=0.0):
    p = ELENCO[pid]; rnd = random.Random(p['semilla'])
    n, zcad, zcue = _nodos(p)
    if POSE:
        def ap(i, nd):
            x, y, z, *r = nd; q = tuple(POSE.get(i, (0, 0, 0)))
            if p.get('falda') and p.get('falda_hasta', 0.3) < 0.45 and 10 <= i <= 15:   # con falda larga el paso es corto y la rodilla no sale de la tela
                q = tuple(v * 0.45 for v in q[:3]) + tuple(q[3:])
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
    if p.get('cinturon'):   # cinturón con bolsas de herramientas y un martillo colgado
        bpy.ops.mesh.primitive_torus_add(location=(0, 0, zcad + 0.02), major_radius=0.13 * p['ancho'] * p['cadera'], minor_radius=0.022)
        t = bpy.context.object; t.scale = (1.0, 0.78, 1.0); t.data.materials.append(toon(pid + '_cinto', p['cinturon'])); cuerpo.append(t)
        for sx in (-1, 1):
            cuerpo.append(caja('bolsa', (sx * 0.12 * p['ancho'], -0.06, zcad - 0.06), (0.07, 0.05, 0.1), toon(pid + '_cinto', p['cinturon']), 0.01))
        cuerpo.append(cilindro('martillo', (0.15 * p['ancho'], 0.02, zcad - 0.12), 0.012, 0.2, toon('hierro_pj', '#6e6460')))
    if p.get('cuerda_hombro'):   # correa fina en bandolera y el rollo de cuerda colgado atrás, a la cadera izquierda (se ve de perfil)
        bpy.ops.mesh.primitive_torus_add(location=(0.0, 0.0, (zcue + zcad) / 2 + 0.06), major_radius=0.2, minor_radius=0.011)
        t = bpy.context.object; t.scale = (1.45, 0.64, 1.0); t.rotation_euler = (0, -0.9, 0); t.data.materials.append(toon('correa_pj', '#8a6a48')); cuerpo.append(t)
        for r_, dx in ((0.085, 0.0), (0.078, 0.012), (0.072, -0.01)):   # tres vueltas del rollo
            bpy.ops.mesh.primitive_torus_add(location=(-0.17 * p['ancho'] + dx * 0.3, 0.07 + dx, zcad - 0.02), major_radius=r_, minor_radius=0.016)
            t = bpy.context.object; t.rotation_euler = (0, math.pi / 2, 0); t.scale = (1.0, 1.0, 0.85); t.data.materials.append(toon('cuerda_pj', '#c9b07a')); cuerpo.append(t)
    if 'nudo' in EXTRA:   # un trozo de cuerda en la mano derecha, con el nudo hecho (1) o deshecho (0)
        c = Vector(n[9][:3]) + Vector((0, -0.03, -0.03))
        cuerpo.append(cilindro('cabo', c + Vector((0, 0, -0.06)), 0.01, 0.16, toon('cuerda_pj', '#c9b07a')))
        cuerpo.append(esfera('nudo', c, 0.012 + 0.014 * EXTRA['nudo'], toon('cuerda_pj', '#c9b07a')))
    if p.get('mochila'):   # mochila pequeña a la espalda: bulto propio en la silueta
        mm_ = toon(pid + '_mochila', p['mochila'])
        cuerpo.append(caja('mochila', (n[2][0], n[2][1] + 0.12 * p['ancho'] + 0.05, (zcue + zcad) / 2 + 0.06), (0.2 * p['ancho'], 0.11, 0.24), mm_, 0.03))
        cuerpo.append(caja('tapa_mochila', (n[2][0], n[2][1] + 0.12 * p['ancho'] + 0.06, (zcue + zcad) / 2 + 0.16), (0.21 * p['ancho'], 0.12, 0.06), toon(pid + '_tapa_m', darken(p['mochila'], 0.85)), 0.02))
    # objetos que cambian la silueta (tester 2: a 30-75 px el elenco se distinguía solo por el color)
    if p.get('cesto') and n[6][2] < zcue - 0.12:   # al trepar con esa mano lo guarda   # Orla: cesto de mimbre colgado de la mano, con asa
        h = Vector(n[6][:3]); mc = toon(pid + '_cesto', p['cesto'])
        cuerpo.append(cilindro('cesto', h + Vector((-0.04, -0.01, -0.16)), 0.11, 0.14, mc, seg=20))
        cuerpo.append(cilindro('cesto_borde', h + Vector((-0.04, -0.01, -0.09)), 0.118, 0.025, toon(pid + '_cesto2', darken(p['cesto'], 0.8)), seg=20))
        bpy.ops.mesh.primitive_torus_add(location=tuple(h + Vector((-0.04, -0.01, -0.06))), major_radius=0.085, minor_radius=0.01, rotation=(math.pi / 2, 0, math.pi / 2))
        t = bpy.context.object; t.scale = (1.0, 1.0, 1.0); t.data.materials.append(mc); cuerpo.append(t)
        cuerpo.append(esfera('pan', h + Vector((-0.04, -0.01, -0.07)), 0.06, toon('pan_pj', '#e0b878'), esc=(1.3, 0.9, 0.6)))
    if p.get('chaleco'):   # Mara: chaleco de trabajo grueso, abultado sobre el pecho y la espalda
        c = (Vector(n[2][:3]) * 0.6 + Vector(n[1][:3]) * 0.4)
        for sx in (-1, 1):   # abierto por delante: dos paneles gruesos y la camisa en medio
            cuerpo.append(esfera('chaleco', c + Vector((sx * 0.075 * p['ancho'], 0.005, 0.02)), 0.12 * p['ancho'], toon(pid + '_chaleco', p['chaleco']), esc=(0.85, 1.02, 1.75)))
        for sx in (-1, 1):
            cuerpo.append(caja('bolsillo', c + Vector((sx * 0.085 * p['ancho'], -0.118 * p['ancho'], -0.08)), (0.07, 0.02, 0.07), toon(pid + '_chaleco2', darken(p['chaleco'], 0.82)), 0.01))
    if p.get('legajos') and n[6][2] < zcue - 0.12:   # al trepar con esa mano lo guarda   # Ilse: un fajo de legajos atados, sujeto con la mano contra el costado
        h = Vector(n[6][:3])
        cuerpo.append(caja('legajos', h + Vector((0.0, -0.02, 0.12)), (0.05, 0.24, 0.3), toon(pid + '_legajos', p['legajos']), 0.01))
        cuerpo.append(caja('cinta_legajos', h + Vector((0.0, -0.02, 0.12)), (0.056, 0.246, 0.02), toon('cinta_leg', '#b05a48'), 0.0))
    if p.get('tablilla') and n[9][2] < zcue - 0.12:   # al trepar con esa mano lo guarda   # Bruno: la tablilla con la lista, siempre por delante del pecho
        h = Vector(n[9][:3])
        cuerpo.append(caja('tablilla', h + Vector((-0.04, -0.03, 0.06)), (0.2, 0.015, 0.27), toon('tablilla', '#a07a4e'), 0.01, rot=(-0.35, 0, 0)))
        cuerpo.append(caja('lista', h + Vector((-0.04, -0.042, 0.05)), (0.16, 0.005, 0.2), toon('lista', '#f2ead8'), 0.0, rot=(-0.35, 0, 0)))
    if p.get('bufanda'):
        bpy.ops.mesh.primitive_torus_add(location=(0, 0.0, zcue + 0.03), major_radius=0.062 * p['ancho'], minor_radius=0.028)
        t = bpy.context.object; t.scale = (1.15, 1.05, 0.9); t.data.materials.append(toon(pid + '_bufanda', p['bufanda'])); cuerpo.append(t)
        if p.get('bufanda_larga'):   # Emil: las dos puntas caen largas por delante
            for sx, l in ((-1, 0.42), (1, 0.34)):
                cuerpo.append(caja('punta_bufanda', (n[2][0] + sx * 0.04, n[2][1] - 0.1 * p['ancho'] - 0.02, zcue - l / 2), (0.06, 0.025, l), toon(pid + '_bufanda', p['bufanda']), 0.01))
    if p.get('falda'):   # falda acampanada de la cadera a media pierna, centrada entre las caderas de la pose
        W = p['ancho'] * p['cadera']; cx = (Vector(n[10][:3]) + Vector(n[13][:3])) / 2; largo = zcad - p.get('falda_hasta', 0.3) * p['altura'] / 1.75
        r_ab, r_ar = 0.21 * W, 0.135 * W
        bpy.ops.mesh.primitive_cone_add(vertices=32, radius1=r_ab, radius2=r_ar, depth=largo, location=(cx.x, cx.y, zcad + 0.02 - largo / 2))
        t = bpy.context.object; t.scale = (1.0, 0.82, 1.0); bpy.ops.object.shade_smooth()
        t.data.materials.append(toon(pid + '_falda', p['falda'])); cuerpo.append(t)
        if p.get('delantal'):   # el faldón del delantal va pegado a la falda por delante, con su misma caída
            yt, yb = -r_ar * 0.82 - 0.012, -r_ab * 0.82 - 0.012; la = largo * 0.85
            d = caja('delantal_falda', (cx.x, (yt + yb) / 2 - 0.004, zcad + 0.02 - la / 2), (0.27 * W, 0.012, la), toon(pid + '_delantal', p['delantal']), 0.01,
                     rot=(-math.atan2(yt - yb, largo), 0, 0)); cuerpo.append(d)
    if p.get('delantal'):   # peto y cinta a la cintura
        y0 = -0.1 * p['ancho'] - 0.006; alto = (zcue - 0.1) - (zcad + 0.02)
        cuerpo.append(caja('delantal_peto', (0, y0, zcad + 0.02 + alto / 2), (0.15 * p['ancho'], 0.012, alto), toon(pid + '_delantal', p['delantal']), 0.01))
        bpy.ops.mesh.primitive_torus_add(location=(0, 0, zcad + 0.03), major_radius=0.13 * p['ancho'] * p['cadera'], minor_radius=0.012)
        t = bpy.context.object; t.scale = (1.0, 0.82, 1.0); t.data.materials.append(toon(pid + '_delantal', p['delantal'])); cuerpo.append(t)
    if p.get('peto') and not p.get('delantal'):   # camisa o cuello claro por delante (abrigo abierto, blusa)
        cuerpo.append(caja('peto', (0, -0.098 * p['ancho'] - 0.004, zcue - 0.13), (0.1 * p['ancho'], 0.012, 0.22), toon(pid + '_peto', p['peto']), 0.01))
    if p.get('chal'):   # chal: una capa corta en cono que cae del cuello sobre hombros y brazos
        h = Vector(n[3][:3]); alto = 0.3 * p['altura'] / 1.75
        bpy.ops.mesh.primitive_cone_add(vertices=40, radius1=0.27 * p['ancho'], radius2=0.205 * p['ancho'], depth=alto, location=(h.x, h.y + 0.01, h.z - alto / 2 - 0.0))
        t = bpy.context.object; t.scale = (1.0, 0.72, 1.0); t.rotation_euler = (0.12, 0, 0); bpy.ops.object.shade_smooth()
        t.data.materials.append(toon(pid + '_chal', p['chal'])); cuerpo.append(t)
        cuerpo.append(esfera('chal_hombros', h + Vector((0, 0.01, -0.005)), 0.205 * p['ancho'], toon(pid + '_chal', p['chal']), esc=(1.0, 0.72, 0.32)))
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
    if EXTRA.get('contar', -1) >= 0:   # dedos que tocan el pulgar uno a uno (Orla cuenta)
        d = Vector(n[9][:3]) + Vector((-0.03, -0.03, 0.03))
        for j in range(4):
            arriba = 0.0 if j == EXTRA['contar'] else 0.012
            cuerpo.append(esfera('dedo', d + Vector((0.011 * j - 0.016, 0, arriba)), 0.009, toon(pid + '_piel', p['piel']), esc=(0.8, 0.8, 1.8)))
    if EXTRA.get('taza'):   # la taza de Emil en la mano derecha
        c = Vector(n[9][:3]) + Vector((-0.02, -0.04, 0.02))
        cuerpo.append(cilindro('taza', c, 0.035, 0.08, toon('taza', '#e8e0d0')))
        cuerpo.append(esfera('asa', c + Vector((0.04, 0, 0)), 0.018, toon('taza', '#e8e0d0'), esc=(0.6, 0.4, 1.1)))
    if EXTRA.get('anillo'):   # el anillo «Conjetura» en la izquierda, que gira con el pulgar de la derecha
        c = Vector(n[6][:3]) + Vector((0.0, -0.035, -0.05))
        cuerpo.append(esfera('anillo', c, 0.013, toon('anillo', '#d9a84e'), esc=(1.3, 1.3, 0.6)))
    if EXTRA.get('legajos'):   # Ilse cuadra los legajos: un fajo entre las dos manos
        c = (Vector(n[6][:3]) + Vector(n[9][:3])) / 2 + Vector((0, -0.03, -0.02))
        cuerpo.append(caja('legajos', c, (max(0.12, (Vector(n[6][:3]) - Vector(n[9][:3])).length - 0.06), 0.16, 0.05), toon('legajos', '#efe6cf'), 0.005))
        cuerpo.append(caja('carpeta', c + Vector((0, 0, -0.03)), (max(0.12, (Vector(n[6][:3]) - Vector(n[9][:3])).length - 0.05), 0.17, 0.012), toon('carpeta', '#a8744a'), 0.003))
    if EXTRA.get('libreta'):   # la libreta de encargos de Bruno, abierta en la izquierda
        c = Vector(n[6][:3]) + Vector((0.02, -0.06, 0.0))
        cuerpo.append(caja('libreta', c, (0.11, 0.08, 0.015), toon('libreta', '#d9cdb0'), 0.003, rot=(0.6, 0, 0)))
    if EXTRA.get('guerrero'):   # el guerrero rojo de Ari en la mano derecha
        c = Vector(n[9][:3]) + Vector((0, -0.04, 0.0))
        cuerpo.append(esfera('guerrero', c, 0.025, toon('guerrero', '#c8463a'), esc=(0.8, 0.7, 1.6)))
    # cabeza sobre un pivote en el cuello para los gestos
    hs = p['cabeza']
    hcz = zcue + 0.135 * hs + 0.01
    cab = cabeza(pid, Vector((0, 0, 0)), p['piel'], p['pelo'], rnd, ojo=p['ojo'], estilo=p['estilo'],
                 ancho=p.get('ancho_cara', 1.0), largo=p.get('largo_cara', 1.0), mandibula=p['mandibula'], nariz=p['nariz'], labio=p['labio'],
                 lados=p.get('lados', False), ojos=p.get('ojos', 1.0), pestanas=p.get('pestanas', False), mono=p.get('mono', False))
    # montura de tono medio: en crayón una montura negra se lee como gafas de sol (2026-12-23)
    if p.get('lentes'):   # monturas finas delante de los ojos, puente y patillas
        ac = p.get('ancho_cara', 1.0); mm = plano(pid + '_montura', '#6e5646'); cuadr = p['lentes'] == 'cuadrados'
        for sx in (-1, 1):
            bpy.ops.mesh.primitive_torus_add(location=(sx * 0.031 * ac, -0.104, 0.008), major_radius=0.02, minor_radius=0.0021,
                                            major_segments=4 if cuadr else 24, minor_segments=6, rotation=(math.pi / 2, math.pi / 4 if cuadr else 0, 0))
            t = bpy.context.object; t.data.materials.append(mm); cab.append(t)
            cab.append(cilindro(pid + '_patilla', Vector((sx * 0.066 * ac, -0.06, 0.012)), 0.0025, 0.1, mm, rot=(math.pi / 2, 0, 0)))
        cab.append(cilindro(pid + '_puente_l', Vector((0, -0.106, 0.012)), 0.0025, 0.022, mm, rot=(0, math.pi / 2, 0)))
    if p.get('revuelto'):   # mechones sueltos que se levantan sobre la coronilla
        mpe = toon(pid + '_pelo', p['pelo'], luz_f=0.18)
        for j in range(9):
            a = rnd.uniform(0, 2 * math.pi); r_ = rnd.uniform(0.03, 0.075)
            me = esfera(pid + '_mechon', Vector((r_ * math.cos(a) * 0.85, r_ * math.sin(a) + 0.01, 0.1 + rnd.uniform(-0.005, 0.01))), 0.028, mpe, esc=(0.7, 0.7, 1.2))
            me.rotation_euler = (rnd.uniform(-0.6, 0.6), rnd.uniform(-0.6, 0.6), 0); cab.append(me)
    if p.get('sombrero'):   # ala ancha y copa baja: la silueta de Joel se reconoce de lejos
        ms = toon(pid + '_sombrero', p['sombrero'])
        cab.append(cilindro(pid + '_ala', Vector((0, 0.005, 0.085)), 0.165, 0.014, ms, seg=32))
        cab.append(cilindro(pid + '_copa', Vector((0, 0.008, 0.125)), 0.098, 0.075, ms, seg=32))
        cab.append(cilindro(pid + '_cinta', Vector((0, 0.008, 0.098)), 0.1, 0.018, toon(pid + '_cinta_s', '#5e4232'), seg=32))
    # surco suave: junto a la boca no debe leerse como bigote (crayón, 2026-12-23)
    if p.get('mayor'):   # años: ojeras, surcos junto a la boca y patas de gallo (más marcados con mayor)
        k = p['mayor']; sur = plano(pid + '_surco', darken(p['piel'], 0.86)); oje = toon(pid + '_ojera', darken(p['piel'], 0.88))
        ac = p.get('ancho_cara', 1.0); cz = (hcz - zcue) / hs * 0 
        for sx in (-1, 1):
            cab.append(esfera(pid + '_ojera', Vector((sx * 0.031 * ac, -0.094, -0.012)), 0.014, oje, esc=(1.3, 0.35, 0.45)))
            su = esfera(pid + '_surco', Vector((sx * 0.026 * ac, -0.093, -0.055)), 0.022, sur, esc=(0.1 + 0.04 * k, 0.3, 0.6)); su.rotation_euler = (0, sx * 0.35, 0); cab.append(su)
            for j in (-1, 1):
                pg = esfera(pid + '_pata', Vector((sx * 0.06 * ac, -0.072, 0.006 + j * 0.006)), 0.01, sur, esc=(1.2, 0.3, 0.12 * k + 0.05)); pg.rotation_euler = (0, sx * j * 0.3, 0); cab.append(pg)
    piv = bpy.data.objects.new(pid + '_cuello', None); link(piv)
    raiz = bpy.data.objects.new(pid, None); link(raiz)
    piv.location = (n[3][0], n[3][1], zcue + CABEZA[2]); piv.rotation_euler = (CABEZA[0], CABEZA[3] if len(CABEZA) > 3 else 0, CABEZA[1]); piv.parent = raiz
    piv.scale = (hs,) * 3
    for o in cab:
        o.parent = piv; o.location = o.location + Vector((0, 0, (hcz - zcue) / hs))
    for o in cuerpo: o.parent = raiz
    raiz.location = loc; raiz.rotation_euler = (0, 0, rotz)
    return raiz
