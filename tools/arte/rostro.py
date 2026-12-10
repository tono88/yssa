"""Rostros mas realistas para los SVG de personaje (feedback de Ana, 2026-12-07 14:32):
cara con forma definida (sien, pomulo, angulo de mandibula, menton), expresion neutra, poco rubor.
rostro(p) devuelve las capas de la cara como texto SVG; arma(...) junta pelo y ropa de un SVG anterior.
Uso: python3 rostro.py  (rehace svg/narrador_busto.svg y svg/ilse_busto.svg a partir de *_v1.svg)
"""
import re, os
HERE = os.path.dirname(os.path.abspath(__file__))

def M(x, y, cx=500): return f'{x:.1f},{y:.1f}'

def mirror_path(d, cx=500):
    """refleja un path absoluto (solo M, C, L, l) respecto de x = cx"""
    out = []
    for tok in re.findall(r'[MCLZlmc]|-?[0-9.]+,-?[0-9.]+|-?[0-9.]+', d):
        if ',' in tok:
            x, y = map(float, tok.split(','))
            out.append(f'{2 * cx - x:.1f},{y:.1f}' if not out or out[-1] not in ('l', 'm', 'c') else f'{-x:.1f},{y:.1f}')
        else:
            out.append(tok)
    s = ' '.join(out)
    return s

def both(d): return d + ' ' + mirror_path(d)

def rostro(p):
    """p: dict con piel, iris, cejas_col, labio, tw (sien), cw (pomulo), jw (mandibula), kw (menton), mandibula_y,
    ojo_sep, ojo_w, ojo_h, ceja_grosor, nariz (largo), labios (ancho), barba (bool), pecas (bool), lentes (bool)"""
    c = 500
    tw, cw, jw, kw, jy = p['tw'], p['cw'], p['jw'], p['kw'], p.get('mandibula_y', 612)
    # --- contorno de la cara (lado izquierdo, despues espejo) ---
    L = f'M 500,250 C {c - tw * 0.55},250 {c - tw},300 {c - tw},390 C {c - tw},440 {c - cw - 4},470 {c - cw},508 ' \
        f'C {c - cw + 2},556 {c - jw - 6},{jy - 22} {c - jw},{jy} C {c - jw + 20},{jy + 40} {c - kw - 12},{jy + 74} {c - kw},{jy + 84} ' \
        f'C {c - kw * 0.5},{jy + 91} {c - 8},{jy + 92} 500,{jy + 92}'
    Rr = mirror_path(L).replace('M 500.0,250.0', '').strip()
    pts = re.findall(r'-?[0-9.]+,-?[0-9.]+', Rr)
    # reconstruir el lado derecho al reves para cerrar la forma
    segs = re.findall(r'C ([^C]+)', L)
    right = []
    prev = '500,250'
    chain = [('500,250', None)]
    # forma completa: izquierda + derecha invertida
    nums = [tuple(map(float, q.split(','))) for q in re.findall(r'-?[0-9.]+,-?[0-9.]+', L)]
    start, rest = nums[0], nums[1:]
    beziers = [rest[i:i + 3] for i in range(0, len(rest), 3)]
    pts_chain = [start] + [b[2] for b in beziers]
    rev = []
    for i in range(len(beziers) - 1, -1, -1):
        b = beziers[i]; p0 = pts_chain[i]
        rev.append(((2 * c - b[1][0], b[1][1]), (2 * c - b[0][0], b[0][1]), (2 * c - p0[0], p0[1])))
    face = L + ' ' + ' '.join(f'C {a[0]:.1f},{a[1]:.1f} {b_[0]:.1f},{b_[1]:.1f} {e[0]:.1f},{e[1]:.1f}' for a, b_, e in rev) + ' Z'
    face_line_l = f'M {c - tw},420 C {c - tw},440 {c - cw - 4},470 {c - cw},508 C {c - cw + 2},556 {c - jw - 6},{jy - 22} {c - jw},{jy} ' \
                  f'C {c - jw + 20},{jy + 40} {c - kw - 12},{jy + 74} {c - kw},{jy + 84} C {c - kw * 0.5},{jy + 91} {c - 8},{jy + 92} 500,{jy + 92}'
    # --- ojos ---
    s, w, h = p['ojo_sep'], p['ojo_w'], p['ojo_h']
    ey = 470
    xi, xo = c - s + w / 2, c - s - w / 2          # comisura interna y externa (izquierda)
    up = f'M {xo},{ey - 2} C {xo + w * 0.2},{ey - h} {xi - w * 0.25},{ey - h * 1.05} {xi},{ey + 3}'
    lo = f'M {xo},{ey} C {xo + w * 0.25},{ey + h * 0.62} {xi - w * 0.3},{ey + h * 0.66} {xi},{ey + 3}'
    white = f'M {xo},{ey - 2} C {xo + w * 0.2},{ey - h} {xi - w * 0.25},{ey - h * 1.05} {xi},{ey + 3} C {xi - w * 0.3},{ey + h * 0.66} {xo + w * 0.25},{ey + h * 0.62} {xo},{ey - 2} Z'
    crease = f'M {xo + w * 0.08},{ey - h * 0.72} C {xo + w * 0.3},{ey - h * 1.32} {xi - w * 0.2},{ey - h * 1.36} {xi - w * 0.05},{ey - h * 0.85}'
    under = f'M {xo + w * 0.15},{ey + h * 0.95} C {xo + w * 0.4},{ey + h * 1.25} {xi - w * 0.3},{ey + h * 1.22} {xi - w * 0.1},{ey + h * 0.95}'
    ir = h * 0.62; icx = c - s + 1; icy = ey - h * 0.12
    # --- cejas (forma que se afina hacia afuera) ---
    bg = p['ceja_grosor']; by = ey - h * 1.75
    brow = f'M {xi + 4},{by + 6} C {xi - w * 0.3},{by - 6} {xo + w * 0.1},{by - 12} {xo - 8},{by + 2} C {xo + w * 0.15},{by - 12 + bg} {xi - w * 0.3},{by - 6 + bg} {xi + 2},{by + 6 + bg} Z'
    # --- nariz ---
    nl = p['nariz']; ny = ey + nl                      # punta
    nose_side = f'M {c - 13},{ey + nl * 0.35} C {c - 14},{ey + nl * 0.55} {c - 16},{ny - 22} {c - 20},{ny - 8}'
    tip = f'M {c - 22},{ny - 6} C {c - 16},{ny + 8} {c - 6},{ny + 10} {c},{ny + 6} C {c + 6},{ny + 10} {c + 16},{ny + 8} {c + 22},{ny - 6}'
    alar = f'M {c - 24},{ny - 14} C {c - 34},{ny - 4} {c - 32},{ny + 8} {c - 20},{ny + 8}'
    nostril = f'M {c - 13},{ny + 4} C {c - 10},{ny + 8} {c - 5},{ny + 8} {c - 4},{ny + 4}'
    # --- boca neutra ---
    mw = p['labios'] / 2; my = ny + p.get('boca_dist', 46)
    bow = f'M {c - mw},{my} C {c - mw * 0.6},{my - 8} {c - 14},{my - 11} {c},{my - 5} C {c + 14},{my - 11} {c + mw * 0.6},{my - 8} {c + mw},{my}'
    seam = f'M {c - mw - 2},{my + 1} C {c - mw * 0.5},{my + 5} {c + mw * 0.5},{my + 5} {c + mw + 2},{my + 1}'
    lower = f'M {c - mw + 4},{my + 2} C {c - mw * 0.5},{my + 20} {c + mw * 0.5},{my + 20} {c + mw - 4},{my + 2} C {c + mw * 0.5},{my + 6} {c - mw * 0.5},{my + 6} {c - mw + 4},{my + 2} Z'
    upperf = f'M {c - mw},{my} C {c - mw * 0.6},{my - 8} {c - 14},{my - 11} {c},{my - 5} C {c + 14},{my - 11} {c + mw * 0.6},{my - 8} {c + mw},{my} C {c + mw * 0.5},{my + 4} {c - mw * 0.5},{my + 4} {c - mw},{my} Z'
    lower_edge = f'M {c - mw * 0.45},{my + 17} C {c - 10},{my + 21} {c + 10},{my + 21} {c + mw * 0.45},{my + 17}'
    phil = f'M {c - 7},{ny + 12} L {c - 9},{my - 8} M {c + 7},{ny + 12} L {c + 9},{my - 8}'
    naso = f'M {c - 30},{ny + 2} C {c - mw - 12},{ny + 20} {c - mw - 14},{my - 6} {c - mw - 8},{my + 8}'
    chin = f'M {c - 16},{jy + 66} C {c - 6},{jy + 71} {c + 6},{jy + 71} {c + 16},{jy + 66}'
    cheek = f'M {c - cw + 22},{ey + 50} C {c - cw + 34},{ey + 70} {c - cw + 46},{ey + 82} {c - cw + 62},{ey + 88}'
    # --- orejas ---
    ex = c - cw + 4
    ear = f'M {ex},{ey - 10} C {ex - 24},{ey - 22} {ex - 34},{ey + 10} {ex - 30},{ey + 36} C {ex - 26},{ey + 62} {ex - 12},{ey + 78} {ex + 4},{ey + 74} Z'
    ear_l = f'M {ex},{ey - 10} C {ex - 24},{ey - 22} {ex - 34},{ey + 10} {ex - 30},{ey + 36} C {ex - 26},{ey + 62} {ex - 12},{ey + 78} {ex + 4},{ey + 74}'
    ear_in = f'M {ex - 8},{ey + 6} C {ex - 20},{ey + 12} {ex - 20},{ey + 40} {ex - 8},{ey + 52}'
    neck = f'M {c - 58},{jy + 40} C {c - 56},{jy + 90} {c - 58},{jy + 120} {c - 62},{jy + 140} C {c - 30},{jy + 160} {c + 30},{jy + 160} {c + 62},{jy + 140} C {c + 58},{jy + 120} {c + 56},{jy + 90} {c + 58},{jy + 40} Z'
    neck_l = f'M {c - 58},{jy + 60} C {c - 56},{jy + 90} {c - 58},{jy + 120} {c - 62},{jy + 140} M {c + 58},{jy + 60} C {c + 56},{jy + 90} {c + 58},{jy + 120} {c + 62},{jy + 140}'

    g = {}
    g['piel'] = f'<g id="piel" inkscape:groupmode="layer" fill="{p["piel"]}">\n  <path d="{neck}"/>\n  <path d="{ear}"/><path d="{mirror_path(ear)}"/>\n  <path d="{face}"/>\n</g>'
    g['mejillas'] = f'<g id="mejillas" inkscape:groupmode="layer" fill="#e8a090">\n  <ellipse cx="{c - cw + 62}" cy="{ey + 78}" rx="44" ry="22"/><ellipse cx="{c + cw - 62}" cy="{ey + 78}" rx="44" ry="22"/>\n</g>'
    sh_r = f'M {c + tw - 10},400 C {c + cw - 6},470 {c + cw - 8},540 {c + jw + 2},{jy} C {c + jw - 20},{jy + 40} {c + kw + 10},{jy + 74} {c + kw - 4},{jy + 86} C {c + jw - 30},{jy + 30} {c + cw - 40},540 {c + tw - 26},430 Z'
    sock = f'M {xo - 6},{ey - h * 0.6} C {xo + w * 0.2},{ey - h * 1.6} {xi - w * 0.2},{ey - h * 1.6} {xi + 6},{ey - h * 0.5} C {xi - w * 0.3},{ey - h * 1.1} {xo + w * 0.3},{ey - h * 1.1} {xo - 6},{ey - h * 0.6} Z'
    under_nose = f'M {c - 22},{ny + 6} C {c - 10},{ny + 16} {c + 10},{ny + 16} {c + 22},{ny + 6} C {c + 10},{ny + 12} {c - 10},{ny + 12} {c - 22},{ny + 6} Z'
    under_lip = f'M {c - mw * 0.45},{my + 20} C {c - 10},{my + 30} {c + 10},{my + 30} {c + mw * 0.45},{my + 20} C {c + 10},{my + 24} {c - 10},{my + 24} {c - mw * 0.45},{my + 20} Z'
    jaw_sh = f'M {c - jw + 8},{jy + 30} C {c - kw},{jy + 96} {c + kw},{jy + 96} {c + jw - 8},{jy + 30} L {c + 58},{jy + 110} C {c + 20},{jy + 124} {c - 20},{jy + 124} {c - 58},{jy + 110} Z'
    nose_sh = f'M {c + 10},{ey + 10} C {c + 16},{ey + nl * 0.5} {c + 22},{ny - 20} {c + 24},{ny - 6} C {c + 14},{ny - 16} {c + 8},{ey + nl * 0.5} {c + 6},{ey + 10} Z'
    g['sombras'] = (f'<g id="sombras" inkscape:groupmode="layer" fill="#8a5a48">\n  <path d="{sh_r}"/>\n  <path d="{sock}"/><path d="{mirror_path(sock)}"/>\n'
                    f'  <path d="{under_nose}"/>\n  <path d="{under_lip}"/>\n  <path d="{jaw_sh}"/>\n  <path d="{nose_sh}"/>\n'
                    f'\n</g>')
    g['boca'] = f'<g id="boca" inkscape:groupmode="layer">\n  <path fill="{p["labio"]}" d="{upperf}"/>\n  <path fill="{p.get("labio_inf", p["labio"])}" d="{lower}"/>\n</g>'
    g['ojos'] = f'<g id="ojos" inkscape:groupmode="layer" fill="#f8f2ea">\n  <path d="{white}"/><path d="{mirror_path(white)}"/>\n</g>'
    g['iris'] = (f'<g id="iris" inkscape:groupmode="layer">\n  <defs><clipPath id="cl"><path d="{white}"/></clipPath><clipPath id="cr"><path d="{mirror_path(white)}"/></clipPath></defs>\n'
                 f'  <g clip-path="url(#cl)"><circle cx="{icx}" cy="{icy}" r="{ir}" fill="{p["iris"]}"/><circle cx="{icx}" cy="{icy}" r="{ir * 0.45}" fill="#14100c"/>'
                 f'<path fill="#00000040" d="M {xo},{ey - 4} C {xo + w * 0.2},{ey - h} {xi - w * 0.25},{ey - h * 1.05} {xi},{ey + 1} L {xi},{ey - h} L {xo},{ey - h} Z"/></g>\n'
                 f'  <g clip-path="url(#cr)"><circle cx="{2 * c - icx}" cy="{icy}" r="{ir}" fill="{p["iris"]}"/><circle cx="{2 * c - icx}" cy="{icy}" r="{ir * 0.45}" fill="#14100c"/></g>\n</g>')
    g['cejas'] = f'<g id="cejas" inkscape:groupmode="layer" fill="{p["cejas_col"]}">\n  <path d="{brow}"/><path d="{mirror_path(brow)}"/>\n</g>'
    hi = f'<circle cx="{icx - ir * 0.35}" cy="{icy - ir * 0.4}" r="{ir * 0.26}"/><circle cx="{2 * c - icx - ir * 0.35}" cy="{icy - ir * 0.4}" r="{ir * 0.26}"/>' \
         f'<circle cx="{icx + ir * 0.4}" cy="{icy + ir * 0.35}" r="{ir * 0.1}"/><circle cx="{2 * c - icx + ir * 0.4}" cy="{icy + ir * 0.35}" r="{ir * 0.1}"/>'
    g['brillos'] = f'<g id="brillos" inkscape:groupmode="layer" fill="#ffffff">\n  {hi}\n  <path d="M {c - 2},{ny - 30} C {c},{ny - 16} {c + 3},{ny - 8} {c + 2},{ny - 2} C {c - 2},{ny - 10} {c - 4},{ny - 18} {c - 2},{ny - 30} Z"/>\n</g>'
    lines = [
        (3.2, both(face_line_l.split(' C ', 0)[0] if False else face_line_l)),
        (3.0, both(ear_l)), (2.0, both(ear_in)),
        (4.2, both(up)), (1.8, both(lo)), (1.6, both(crease)), (1.2, both(under)),
        (2.0, both(f'M {xo},{ey - 2} l -7,-3')),
        (2.0, nose_side), (2.6, tip), (2.0, both(alar)), (2.0, both(nostril)),
        (2.8, seam), (1.8, bow), (1.6, lower_edge), (0.9, both(f'M {c - mw - 10},{my - 18} C {c - mw - 12},{my - 8} {c - mw - 10},{my} {c - mw - 6},{my + 6}')), (1.4, chin), (1.2, both(cheek)),
        (2.8, neck_l),
    ]
    if p.get('pecas'):
        r_ = __import__('random').Random(3)
        dots = ''.join(f'<circle cx="{cx_ + r_.uniform(-26, 26):.1f}" cy="{ey + 62 + r_.uniform(-14, 14):.1f}" r="{r_.uniform(1.6, 2.6):.1f}"/>' for cx_ in (c - cw + 70, c + cw - 70) for _ in range(7))
        dots += ''.join(f'<circle cx="{c + r_.uniform(-16, 16):.1f}" cy="{ey + nl * 0.6 + r_.uniform(-6, 6):.1f}" r="1.6"/>' for _ in range(4))
        g['pecas'] = f'<g id="pecas" inkscape:groupmode="layer" fill="#8a5038">{dots}</g>'
    if p.get('barba'):
        bx = c - cw + 8
        beard = (f'M {bx},{ey + 10} C {bx},{ey + 90} {c - jw - 2},{jy} {c - jw + 10},{jy + 30} C {c - kw - 10},{jy + 90} {c - 20},{jy + 106} {c},{jy + 108} '
                 f'C {c + 20},{jy + 106} {c + kw + 10},{jy + 90} {c + jw - 10},{jy + 30} C {c + jw + 2},{jy} {2 * c - bx},{ey + 90} {2 * c - bx},{ey + 10} '
                 f'C {2 * c - bx - 10},{ey + 80} {c + mw + 30},{my - 20} {c + mw + 10},{my + 14} C {c + mw},{my + 40} {c + 20},{my + 46} {c},{my + 46} '
                 f'C {c - 20},{my + 46} {c - mw},{my + 40} {c - mw - 10},{my + 14} C {c - mw - 30},{my - 20} {bx + 10},{ey + 80} {bx},{ey + 10} Z')
        must = (f'M {c - mw - 8},{my + 2} C {c - mw},{my - 16} {c - 18},{ny + 12} {c},{ny + 16} C {c + 18},{ny + 12} {c + mw},{my - 16} {c + mw + 8},{my + 2} '
                f'C {c + mw * 0.5},{my - 6} {c + 12},{my - 10} {c},{my - 6} C {c - 12},{my - 10} {c - mw * 0.5},{my - 6} {c - mw - 8},{my + 2} Z')
        g['barba'] = f'<g id="barba" inkscape:groupmode="layer" fill="{p["barba_col"]}">\n  <path d="{beard}"/>\n  <path d="{must}"/>\n</g>'
        hairs = ' '.join(f'M {x},{y} l {dx},{dy}' for x, y, dx, dy in [(c - cw + 30, ey + 80, 3, 12), (c - jw + 4, jy - 10, 4, 12), (c - jw + 26, jy + 34, 4, 12), (c - kw - 6, jy + 70, 3, 12), (c - 18, jy + 92, 0, 12)])
        lines += [(1.4, both(hairs)), (2.4, both(f'M {bx},{ey + 10} C {bx},{ey + 90} {c - jw - 2},{jy} {c - jw + 10},{jy + 30} C {c - kw - 10},{jy + 90} {c - 20},{jy + 106} {c},{jy + 108}')),
                  (1.4, ' '.join(f'M {c + dx},{my - 6 - abs(dx) * 0.1} l {dx * 0.06:.1f},7' for dx in (-36, -24, -12, 12, 24, 36)))]
    if p.get('lentes'):
        rl = w * 0.78
        def circ(cx_, cy_, rx_, ry_): return f'M {cx_ - rx_},{cy_} A {rx_},{ry_} 0 1 0 {cx_ + rx_},{cy_} A {rx_},{ry_} 0 1 0 {cx_ - rx_},{cy_}'
        lines += [(3.0, circ(c - s, ey - 2, rl, rl * 0.86) + ' ' + circ(c + s, ey - 2, rl, rl * 0.86)),
                  (3.0, f'M {c - s + rl},{ey - 8} C {c - 8},{ey - 18} {c + 8},{ey - 18} {c + s - rl},{ey - 8} M {c - s - rl},{ey - 8} L {c - cw + 4},{ey - 14} M {c + s + rl},{ey - 8} L {c + cw - 4},{ey - 14}')]
    body = '\n'.join(f'  <path stroke-width="{sw}" d="{d}"/>' for sw, d in lines)
    g['lineas'] = f'<g id="lineas" inkscape:groupmode="layer" fill="none" stroke="#3a2418" stroke-linecap="round" stroke-linejoin="round">\n{body}\n</g>'
    return g

def grupo(svg, gid):
    m = re.search(r'<g id="%s"[^>]*>.*?\n</g>' % gid, svg, re.S)
    return m.group(0) if m else ''

def arma(viejo, p, pelo_lineas_desde, pelo_lineas_hasta, sacar_de_pelo=(), extra_pelo=''):
    v = open(viejo).read()
    F = rostro(p)
    li = grupo(v, 'lineas')
    hair_lines = li[li.index(pelo_lineas_desde):li.index(pelo_lineas_hasta)] if pelo_lineas_desde in li else ''
    pelo = grupo(v, 'pelo')
    for frag in sacar_de_pelo:
        pelo = re.sub(r'\s*<path d="%s[^"]*"/>' % re.escape(frag), '', pelo)
    pelo = re.sub(r'\s*<!-- cejas finas -->', '', pelo)
    parts = [v[:v.index('<g id=')]]
    for gid in ('pelo_atras', 'ropa', 'camisa'):
        parts.append(grupo(v, gid))
    for gid in ('piel', 'mejillas', 'pecas', 'sombras'):
        if gid in F: parts.append(F[gid])
    parts.append(grupo(v, 'sombras_ropa'))
    for gid in ('barba', 'boca', 'ojos', 'iris', 'cejas'):
        if gid in F: parts.append(F[gid])
    parts.append(pelo)
    parts.append(F['lineas'])
    parts.append('<g id="lineas_pelo" inkscape:groupmode="layer" fill="none" stroke="#3a2418" stroke-linecap="round" stroke-linejoin="round">\n' + hair_lines + extra_pelo + '\n</g>')
    parts.append(grupo(v, 'lineas_ropa'))
    parts.append(F['brillos'])
    parts.append('</svg>\n')
    return '\n'.join(x for x in parts if x)

if __name__ == '__main__':
    S = os.path.join(HERE, 'svg')
    nar = dict(piel='#c99470', iris='#6a4a2c', cejas_col='#4a3020', labio='#a86454', labio_inf='#b87262', tw=146, cw=150, jw=122, kw=44, mandibula_y=606,
               ojo_sep=64, ojo_w=72, ojo_h=29, ceja_grosor=13, nariz=82, labios=96, boca_dist=44, barba=True, barba_col='#5a3a26')
    il = dict(piel='#c99470', iris='#4f7a5a', cejas_col='#3a2a20', labio='#a8604e', labio_inf='#b86e5e', tw=134, cw=138, jw=104, kw=32, mandibula_y=604,
              ojo_sep=60, ojo_w=70, ojo_h=30, ceja_grosor=8, nariz=74, labios=82, boca_dist=42, pecas=True, lentes=True)
    open(os.path.join(S, 'narrador_busto.svg'), 'w').write(arma(os.path.join(S, 'narrador_busto_v1.svg'), nar, '<!-- pelo: contorno', '\n</g>', sacar_de_pelo=('M 372,418', 'M 628,418')))
    open(os.path.join(S, 'ilse_busto.svg'), 'w').write(arma(os.path.join(S, 'ilse_busto_v1.svg'), il, '<!-- pelo -->', '<!-- cuello y ropa -->', sacar_de_pelo=("M 388,420", "M 612,420", "M 364,422")))
    print('ok')
