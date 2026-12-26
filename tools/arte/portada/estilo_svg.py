"""Estilo compartido: filtros de acuarela en SVG puro (editables en Inkscape),
paleta y utilidades de formas orgánicas."""
import math, random

PALETA = {
    # tierra y papel
    'papel': '#fbf6ec', 'papel_sombra': '#efe4d0',
    'ocre': '#d9a85b', 'ocre_claro': '#ecd3a1', 'siena': '#c07a4a', 'terracota': '#c4623f',
    'tierra': '#a8774e', 'umbra': '#5a3a26', 'sepia': '#3d2618',
    # verdes apagados
    'salvia': '#9bb07a', 'musgo': '#6f8a4e', 'oliva': '#8b8a4a', 'verde_hondo': '#4f6b44',
    # frescos y sombras
    'violeta_sombra': '#8c7fa8', 'azul_pizarra': '#6f8aa6', 'azul_vaquero': '#7d9cc4',
    # luz
    'oro': '#f2c46a', 'oro_palido': '#f8e2a8', 'miel': '#e9a94b',
    # pastel de halos (referencia de Ana)
    'halo_rosa': '#f4b6b0', 'halo_lila': '#cdb6e6', 'halo_cielo': '#a9d8e8', 'halo_menta': '#b9e3c6', 'halo_limon': '#f6e39a',
}

def _f(id_, scale, mott_f, edge_r, edge_blur, body=0.5, edge=0.95, seed=3, freq=None, mott=(1.3, 1.45)):
    freq = freq or (0.42 / max(scale, 1))
    return f'''<filter id="{id_}" x="-20%" y="-20%" width="140%" height="140%" color-interpolation-filters="sRGB">
 <feTurbulence type="fractalNoise" baseFrequency="{freq:.4f}" numOctaves="4" seed="{seed}" result="n1"/>
 <feDisplacementMap in="SourceGraphic" in2="n1" scale="{scale}" xChannelSelector="R" yChannelSelector="G" result="d"/>
 <feGaussianBlur in="d" stdDeviation="{max(scale/40,0.4):.2f}" result="d2"/>
 <feMorphology in="d2" operator="erode" radius="{edge_r}" result="er"/>
 <feGaussianBlur in="er" stdDeviation="{edge_blur}" result="erb"/>
 <feComposite in="d2" in2="erb" operator="out" result="edge"/>
 <feTurbulence type="fractalNoise" baseFrequency="{mott_f}" numOctaves="3" seed="{seed+4}" result="n2"/>
 <feColorMatrix in="n2" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -{mott[0]} {mott[1]}" result="mott"/>
 <feComposite in="d2" in2="mott" operator="in" result="body"/>
 <feTurbulence type="fractalNoise" baseFrequency="1.3" numOctaves="1" seed="2" result="n3"/>
 <feColorMatrix in="n3" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -0.9 1.25" result="gran"/>
 <feComposite in="body" in2="gran" operator="in" result="body2"/>
 <feComponentTransfer in="body2" result="bodyA"><feFuncA type="linear" slope="{body}"/></feComponentTransfer>
 <feComponentTransfer in="edge" result="edgeA"><feFuncA type="linear" slope="{edge}"/></feComponentTransfer>
 <feMerge><feMergeNode in="bodyA"/><feMergeNode in="edgeA"/></feMerge>
</filter>'''

def filtros():
    return '\n'.join([
        _f('aguada-xl', 90, 0.0028, 4, 8, body=0.55, seed=3),
        _f('aguada-g', 46, 0.0055, 3, 5, seed=5),
        _f('aguada-m', 20, 0.011, 2, 3, body=0.62, seed=9),
        _f('aguada-s', 7, 0.03, 1, 1.6, body=0.72, edge=1.0, seed=13),
        _f('aguada-xs', 2.5, 0.08, 0.6, 0.8, body=0.82, edge=1.0, seed=17),
        _f('pincel', 6, 0.05, 1.2, 2.2, body=0.88, edge=1.0, seed=23, freq=0.06, mott=(0.9, 1.35)),
        _f('pincel-seco', 3, 0.12, 0.6, 1.0, body=0.8, edge=1.0, seed=29, freq=0.15, mott=(1.6, 1.5)),
        # mancha suelta pastel (3D de los árboles): borde húmedo y desflecado, sin contorno
        _f('pastel-suelto', 16, 0.02, 1.5, 4, body=0.9, edge=0.5, seed=31, freq=0.025, mott=(0.7, 1.3)),
        _f('pastel-suelto-g', 34, 0.008, 2.5, 7, body=0.9, edge=0.45, seed=37, freq=0.012, mott=(0.7, 1.3)),
        _f('pastel-suelto-xl', 80, 0.003, 4, 14, body=0.9, edge=0.45, seed=41, freq=0.004, mott=(0.7, 1.3)),
        _f('tinta-aguada', 2.0, 0.012, 0.8, 1.2, body=0.95, edge=1.0, seed=19, mott=(0.55, 1.2)),
        '''<filter id="halo" x="-40%" y="-40%" width="180%" height="180%" color-interpolation-filters="sRGB">
 <feTurbulence type="fractalNoise" baseFrequency="0.006" numOctaves="3" seed="21" result="n"/>
 <feDisplacementMap in="SourceGraphic" in2="n" scale="120" xChannelSelector="R" yChannelSelector="B" result="d"/>
 <feGaussianBlur in="d" stdDeviation="22" result="b"/>
 <feMorphology in="d" operator="erode" radius="3" result="e"/><feGaussianBlur in="e" stdDeviation="9" result="eb"/>
 <feComposite in="d" in2="eb" operator="out" result="borde"/>
 <feComponentTransfer in="borde" result="borde2"><feFuncA type="linear" slope="0.45"/></feComponentTransfer>
 <feComponentTransfer in="b" result="b2"><feFuncA type="linear" slope="0.6"/></feComponentTransfer>
 <feMerge><feMergeNode in="b2"/><feMergeNode in="borde2"/></feMerge>
</filter>''',
        '''<filter id="papel" x="0" y="0" width="100%" height="100%">
 <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="11" result="t"/>
 <feDiffuseLighting in="t" surfaceScale="0.9" lighting-color="#fffdf7" result="l"><feDistantLight azimuth="120" elevation="66"/></feDiffuseLighting>
 <feComposite in="l" in2="SourceGraphic" operator="in"/>
</filter>''',
        '''<filter id="papel-fibra" x="0" y="0" width="100%" height="100%">
 <feTurbulence type="fractalNoise" baseFrequency="0.004 0.012" numOctaves="4" seed="31" result="t"/>
 <feColorMatrix in="t" type="matrix" values="0 0 0 0 0.93  0 0 0 0 0.89  0 0 0 0 0.82  0 0 0 -1.2 0.75"/>
 <feComposite in2="SourceGraphic" operator="in"/>
</filter>''',
        '''<filter id="lapiz" x="-5%" y="-5%" width="110%" height="110%">
 <feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="2" seed="4" result="t"/>
 <feDisplacementMap in="SourceGraphic" in2="t" scale="1.6" xChannelSelector="R" yChannelSelector="G" result="d"/>
 <feColorMatrix in="t" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -2 1.9" result="g"/>
 <feComposite in="d" in2="g" operator="in"/>
</filter>''',
        '''<filter id="brillo" x="-200%" y="-200%" width="500%" height="500%">
 <feGaussianBlur in="SourceGraphic" stdDeviation="9" result="b1"/>
 <feGaussianBlur in="SourceGraphic" stdDeviation="2" result="b2"/>
 <feMerge><feMergeNode in="b1"/><feMergeNode in="b1"/><feMergeNode in="b2"/><feMergeNode in="SourceGraphic"/></feMerge>
</filter>''',
        '''<filter id="difuso" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="40"/></filter>''',
    ])

def capa(nombre, contenido, modo='multiply', opacidad=1.0, extra=''):
    ident = 'capa_' + ''.join(c if c.isalnum() else '_' for c in nombre.lower())
    st = f'mix-blend-mode:{modo}' if modo != 'normal' else ''
    if opacidad < 1: st += f';opacity:{opacidad}'
    return (f'<g inkscape:groupmode="layer" inkscape:label="{nombre}" id="{ident}" '
            f'style="{st}" {extra}>\n{contenido}\n</g>')

def svg(w, h, cuerpo, viewbox=None, defs=''):
    vb = viewbox or f'0 0 {w} {h}'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
            f'xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" '
            f'xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" '
            f'width="{w}" height="{h}" viewBox="{vb}">\n<defs>\n{filtros()}\n{defs}\n</defs>\n{cuerpo}\n</svg>\n')

# ---------- formas ----------
def _catmull(pts, cerrado=True):
    n = len(pts); d = f'M{pts[0][0]:.1f},{pts[0][1]:.1f}'
    rng = range(n) if cerrado else range(n - 1)
    for i in rng:
        p0 = pts[(i - 1) % n] if (cerrado or i > 0) else pts[0]
        p1 = pts[i]; p2 = pts[(i + 1) % n]
        p3 = pts[(i + 2) % n] if (cerrado or i + 2 < n) else pts[-1]
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        d += f' C{c1[0]:.1f},{c1[1]:.1f} {c2[0]:.1f},{c2[1]:.1f} {p2[0]:.1f},{p2[1]:.1f}'
    return d + (' Z' if cerrado else '')

def curva(pts, cerrado=False):
    return _catmull(pts, cerrado)

def mancha(cx, cy, rx, ry, irreg=0.18, n=14, rot=0.0, rnd=random):
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n
        r = 1 + rnd.uniform(-irreg, irreg)
        x, y = math.cos(a) * rx * r, math.sin(a) * ry * r
        ca, sa = math.cos(rot), math.sin(rot)
        pts.append((cx + x * ca - y * sa, cy + x * sa + y * ca))
    return _catmull(pts)

def copa_hojas(cx, cy, r, lobulos=11, prof=0.12, rnd=random, ry=None):
    """Contorno festoneado tipo copa vista desde arriba."""
    ry = ry or r; pts = []
    n = lobulos * 4
    for i in range(n):
        a = 2 * math.pi * i / n
        k = 1 - prof * (0.5 + 0.5 * math.cos(a * lobulos)) + rnd.uniform(-0.03, 0.03)
        pts.append((cx + math.cos(a) * r * k, cy + math.sin(a) * ry * k))
    return _catmull(pts)
