"""Percepción del narrador al atrasarse (canon de Ana: «fantasmas cerca, insectos lejos»), en el modelo 3D nuevo.
Primero se renderizan cuadros base (vista del mapa, caminando a la derecha) y luego se montan en Python las mismas hojas
que usa el juego (estelas_*, enjambres_*, noa_estelas_*, con los mismos nombres, filas y JSON), más sus versiones de
perfil (estelas_perfil_*, enjambres_perfil_*, noa_estelas_perfil_*) a partir de las hojas de perfil del elenco.
Uso: python3 percepcion3d.py base <pid> <pose> <ruta>    (un cuadro: pose = caminar_1..4 | reposo | noa)
     python3 percepcion3d.py montar <salida>
"""
import sys, os, math, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image, ImageFilter, ImageEnhance

VISTA = 'mapa'
VECINO = dict(altura=1.72, ancho=1.0, cadera=1.02, hombro=1.0, cabeza=1.0, ropa='#c9a46a', pant='#6a5a48', piel='#d8a888',
              pelo='#3a2a20', estilo='corto', ojo='#3b2a1e', zap='#4e3a2e', mandibula=0.34, nariz=1.0, labio='#b87a6a',
              ancho_cara=1.02, largo_cara=1.0, pestanas=False, ojos=0.95, semilla=501)


def base(pid, pose, ruta):
    import bpy, anim as A, poses as P, personaje3d as PJ
    from lib3d import escena, sol, relleno, camara, render
    from mancha import mancha_capa
    import sprites3d as S
    escena(*((600, 900) if VISTA == 'perfil' else (512, 512)), linea=0); bpy.context.scene.render.film_transparent = True
    if pose == 'reposo' or pose == 'noa':
        fr = A.respirar()[0]; PJ.POSE = dict(fr['nodos']); PJ.CABEZA = fr['cabeza']
    else:
        PJ.POSE = dict(P.POSES[pose]); PJ.CABEZA = (0, 0, 0)
    if PJ.ELENCO[pid].get('brazos') == 'noa':
        PJ.POSE = {k: v for k, v in PJ.POSE.items() if not 4 <= k <= 9}
    antes = set(bpy.data.objects)
    PJ.personaje(pid, rotz=0.0 if VISTA == 'perfil' else S.DIRS['derecha'])
    if pose == 'noa':   # Noa sola: solo su manta y su cabeza, a la altura del suelo
        for o in bpy.data.objects:
            if o not in antes and 'noa' not in o.name.lower(): o.hide_render = True
    if VISTA == 'perfil':   # la misma cámara que pose_pj.py (hojas de perfil del elenco)
        sol((-0.6, -0.3, -0.75), 3.2); relleno(0.5); camara((-6, 0, 0.98), (0, 0, 0.98), orto=2.3)
        render(ruta); mancha_capa(ruta, ruta, 0.6, semilla=50, fondo=False); return
    sol((-0.45, 0.6, -0.75), 3.2); relleno(0.5)
    cam = camara((0, -4.2, 6.0), (0, 0, 0.85), orto=1.75)
    pies = S.proyectar_origen(cam, 512, 512)
    render(ruta)
    mancha_capa(ruta, ruta, 0.6, semilla=50, fondo=False)
    S.alinear(ruta, pies, S.PIES, 512)


# ---------------------------------------------------------------- montaje
def cargar(ruta, f):
    im = Image.open(ruta).convert('RGBA')
    return im.resize((round(im.width * f), round(im.height * f)), Image.LANCZOS)


def tinte(im, col, k):
    """lleva el color hacia `col` (estela cálida) conservando el alfa"""
    a = np.asarray(im, np.float32).copy(); c = np.array(col, np.float32)
    a[..., :3] = a[..., :3] * (1 - k) + c * k
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), 'RGBA')


def alfa(im, k):
    a = np.asarray(im, np.float32).copy(); a[..., 3] *= k
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), 'RGBA')


def aguar(im, k):
    """más aguado: desatura, aclara y suaviza"""
    im = ImageEnhance.Color(im).enhance(1 - 0.6 * k)
    a = np.asarray(im, np.float32).copy(); a[..., :3] = a[..., :3] + (250 - a[..., :3]) * 0.45 * k
    return Image.fromarray(a.clip(0, 255).astype(np.uint8), 'RGBA').filter(ImageFilter.GaussianBlur(0.6 * k))


CALIDO = (236, 186, 140)
CELDA = (192, 128); ANCLA = (144, 123)


def pegar(celda, im, pies, dx=0):
    """pega `im` (con los pies en `pies`) para que sus pies caigan en el ancla, desplazado dx en x"""
    celda.alpha_composite(im, (round(ANCLA[0] - pies[0] + dx), round(ANCLA[1] - pies[1])))


def fantasma(fr, k, n_poses, paso, calidez, alfa_p):
    """cuadro k del caminar con n_poses de más detrás, cada una más aguada"""
    c = Image.new('RGBA', CELDA, (0, 0, 0, 0)); im, pies = fr[k % len(fr)]
    for j in range(n_poses, 0, -1):
        f_, p_ = fr[(k - j) % len(fr)]
        g = alfa(tinte(aguar(f_, 0.4 + 0.15 * j), CALIDO, calidez * (0.3 + 0.12 * j)), max(0.12, 0.55 - 0.12 * j))
        pegar(c, g, p_, -paso * j)
    pegar(c, alfa(tinte(im, CALIDO, calidez * 0.15), alfa_p), pies)
    return c


def quieto(fr_r, k):
    c = Image.new('RGBA', CELDA, (0, 0, 0, 0)); im, pies = fr_r
    pegar(c, alfa(tinte(aguar(im, 1.0), CALIDO, 0.45), 0.55 if k == 0 else 0.42), pies)
    return c


def puntos(c, cx, cy, n, rng, r=(1.5, 3.0), col=(250, 214, 120), ala=True, spread=(18, 26)):
    from PIL import ImageDraw
    lay = Image.new('RGBA', c.size, (0, 0, 0, 0)); d = ImageDraw.Draw(lay)
    for _ in range(n):
        x, y = cx + rng.normal(0, spread[0]), cy + rng.normal(0, spread[1]); rr = rng.uniform(*r)
        d.ellipse([x - rr * 2.2, y - rr * 2.2, x + rr * 2.2, y + rr * 2.2], fill=col + (50,))
        if ala:
            d.ellipse([x - rr * 2.4, y - rr * 1.6, x - rr * 0.3, y], fill=(255, 255, 255, 120))
            d.ellipse([x + rr * 0.3, y - rr * 1.6, x + rr * 2.4, y], fill=(255, 255, 255, 120))
        d.ellipse([x - rr, y - rr, x + rr, y + rr], fill=col + (235,))
    c.alpha_composite(lay.filter(ImageFilter.GaussianBlur(0.4)))


def a_enjambre(fr_r, k, rng):
    """el fantasma se deshace en puntos de luz (3 cuadros, sin bucle)"""
    c = Image.new('RGBA', CELDA, (0, 0, 0, 0)); im, pies = fr_r
    pegar(c, alfa(aguar(im, 0.6 + 0.2 * k), [0.6, 0.3, 0.0][k]), pies)
    cy = ANCLA[1] - 50
    puntos(c, ANCLA[0] + 4 * k, cy, [6, 14, 18][k], rng, spread=(10 + 8 * k, 22 + 4 * k))
    return c


def hoja(filas, nombres, fps, bucle, salida, nombre, nota, celda=CELDA, ancla=ANCLA, ancla_key='ancla_pies'):
    cols = 4
    for tam, f in ((128, 1.0), (64, 0.5)):
        cw, ch = round(celda[0] * f), round(celda[1] * f)
        H = Image.new('RGBA', (cw * cols, ch * len(filas)), (0, 0, 0, 0))
        for r, fila in enumerate(filas):
            for k, im in enumerate(fila):
                H.alpha_composite(im.resize((cw, ch), Image.LANCZOS) if f != 1 else im, (k * cw, r * ch))
        H.save(os.path.join(salida, f'{nombre}_{tam}.png'))
        js = {'celda': [cw, ch], ancla_key: [round(ancla[0] * f), round(ancla[1] * f)], 'columnas': cols,
              'animaciones': {n: dict(fila=r, cuadros=len(filas[r]), fps=fps[r], bucle=bucle[r]) for r, n in enumerate(nombres)}, 'nota': nota}
        json.dump(js, open(os.path.join(salida, f'{nombre}_{tam}.json'), 'w'), ensure_ascii=False, indent=1)
    prev = Image.new('RGBA', (celda[0] * cols, celda[1] * len(filas)), (252, 249, 242, 255))
    H = Image.open(os.path.join(salida, f'{nombre}_128.png')); prev.alpha_composite(H)
    prev.convert('RGB').save(os.path.join(salida, f'{nombre}_vista_previa.png'))


def enjambres(fr_v, salida, nombre, rng, persona_alto):
    """vecino, grupo y multitud por círculo: c1 personas pequeñas y nerviosas con dobles cortados; c2 luciérnagas que
    avanzan a tirones; c3 nube que tiembla"""
    C = (128, 128); AN = (64, 100)
    filas, nombres, fps = [], [], []
    for c_ in (1, 2, 3):
        for caso, n in (('vecino', 1), ('grupo', 4), ('multitud', 11)):
            fila = []
            pos = [(rng.normal(0, 8 + 6 * n ** 0.6), rng.normal(0, 3 + 2 * n ** 0.6)) for _ in range(n)]
            for k in range(4):
                c = Image.new('RGBA', C, (0, 0, 0, 0))
                if c_ == 1:
                    f = persona_alto / 110 * (0.55 if n > 1 else 0.75)
                    for j, (px, py) in enumerate(pos):
                        im, pies = fr_v[(k + j) % len(fr_v)]
                        im = im.resize((round(im.width * f), round(im.height * f)), Image.LANCZOS); pies = (pies[0] * f, pies[1] * f)
                        jx, jy = rng.uniform(-2.5, 2.5), rng.uniform(-1.5, 1.5)
                        dob = alfa(aguar(im, 0.5), 0.35)   # el doble cortado, un poco detrás
                        c.alpha_composite(dob.crop((0, 0, dob.width, int(dob.height * 0.6))), (round(AN[0] + px - pies[0] - 4 + jx), round(AN[1] + py - pies[1] + jy)))
                        c.alpha_composite(im, (round(AN[0] + px - pies[0] + jx), round(AN[1] + py - pies[1] + jy)))
                elif c_ == 2:
                    for px, py in pos:
                        puntos(c, AN[0] + px + 3 * k, AN[1] - 30 + py * 0.6 - 4 * math.sin(k * 1.7 + px), 1, rng, r=(2.0, 3.2), spread=(1.5, 1.5))
                else:
                    puntos(c, AN[0], AN[1] - 44, 10 + 3 * n, rng, r=(1.0, 2.2), ala=False, spread=(9 + 2.5 * n ** 0.6, 7 + 1.5 * n ** 0.6), col=(246, 208, 140))
                fila.append(c)
            filas.append(fila); nombres.append(f'{caso}_c{c_}'); fps.append({1: 10, 2: 6, 3: 12}[c_])
    cols = 4
    for tam, f in ((128, 1.0), (64, 0.5)):
        cw = round(C[0] * f)
        H = Image.new('RGBA', (cw * cols, cw * len(filas)), (0, 0, 0, 0))
        for r, fila in enumerate(filas):
            for k, im in enumerate(fila): H.alpha_composite(im.resize((cw, cw), Image.LANCZOS) if f != 1 else im, (k * cw, r * cw))
        H.save(os.path.join(salida, f'{nombre}_{tam}.png'))
        json.dump({'celda': [cw, cw], 'ancla': [round(AN[0] * f), round(AN[1] * f)], 'columnas': cols,
                   'animaciones': {n: dict(fila=r, cuadros=4, fps=fps[r], bucle=True) for r, n in enumerate(nombres)},
                   'nota': 'Opción B para extraños y multitudes lejanas (Ana: fantasmas cerca, insectos lejos), desde el modelo 3D. c1: personas pequeñas y nerviosas con dobles cortados; c2: luciérnagas que avanzan a tirones hacia la derecha (voltear en x para la izquierda; mover el sprite un paso por ciclo); c3: nube que tiembla sobre la luz más cercana (el ancla es el suelo bajo la nube). Nada en el círculo 0.'},
                  open(os.path.join(salida, f'{nombre}_{tam}.json'), 'w'), ensure_ascii=False, indent=1)
    prev = Image.new('RGBA', (C[0] * cols, C[1] * len(filas)), (60, 56, 70, 255))
    prev.alpha_composite(Image.open(os.path.join(salida, f'{nombre}_128.png'))); prev.convert('RGB').save(os.path.join(salida, f'{nombre}_vista_previa.png'))


def montar(salida):
    os.makedirs(salida, exist_ok=True)
    rng = np.random.default_rng(7)
    BASE = '/tmp/perc3d'
    PERF = '/home/claude/yssa/assets/arte/valle/elenco_perfil'
    vistas = {}
    # mapa: cuadros de 512 con pies en (256, 468) -> a 128 px de celda (x0,25)
    vistas['mapa'] = lambda pid, pose: (cargar(f'{BASE}/{pid}_{pose}.png', 0.25), (64, 117))
    # perfil: hojas de 600x900 (pies en 300, 860) a la escala de juego de perfil (54,86 px/m; 900 px = 2,3 m)
    fp = 54.86 * 2.3 / 900
    def perfil(pid, pose):
        p = f'{PERF}/{pid}/{pid}_perfil_{pose}.png' if pid != 'vecino' else f'{BASE}/perfil/vecino_perfil_{pose}.png'
        return cargar(p, fp), (300 * fp, 860 * fp)
    vistas['perfil'] = perfil
    for vista, cuadro in vistas.items():
        suf = '' if vista == 'mapa' else '_perfil'
        frs = {pid: [cuadro(pid, f'caminar_{i}') for i in (1, 2, 3, 4)] for pid in ('clara', 'ari', 'vecino')}
        rep = {pid: cuadro(pid, 'reposo') for pid in ('clara', 'ari', 'vecino')}
        paso = 16 if vista == 'mapa' else 14
        filas, nombres = [], []
        for pid in ('clara', 'ari', 'vecino'):
            filas.append([fantasma(frs[pid], k, 1, paso, 0.3, 1.0) for k in range(4)]); nombres.append(f'{pid}_c1_caminar_derecha')
            filas.append([fantasma(frs[pid], k, 3, paso, 0.45, 1.0) for k in range(4)]); nombres.append(f'{pid}_c2_caminar_derecha')
            filas.append([quieto(rep[pid], k) for k in range(2)]); nombres.append(f'{pid}_c3_quieto')
        for pid in ('clara', 'ari', 'vecino'):
            for v, (cal, n_) in enumerate(((0.2, 2), (0.5, 3), (0.85, 4)), 1):
                filas.append([fantasma(frs[pid], k, n_, paso, cal, 1.0) for k in range(4)]); nombres.append(f'{pid}_c2_vinculo{v}')
            filas.append([a_enjambre(rep[pid], k, rng) for k in range(3)]); nombres.append(f'{pid}_fantasma_a_enjambre')
        fps = [2 if n.endswith('quieto') else (6 if n.endswith('enjambre') else 8) for n in nombres]
        bucle = [not n.endswith('enjambre') for n in nombres]
        hoja(filas, nombres, fps, bucle, salida, 'estelas' + suf,
             'Opción A (fantasmas; Clara —siempre con Noa—, Ari y Noa siempre), desde el modelo 3D. *_c2_vinculo1-3: calidez y largo de estela según el vínculo. *_fantasma_a_enjambre: sin bucle, cuando un personaje con nombre baja de vínculo 3; después enjambres. La pose actual está en el ancla; las viejas quedan atrás, a la izquierda. Para caminar a la izquierda, voltear en x. Nada en el círculo 0.' + (' Vista de perfil, a 54,86 px por metro.' if suf else ''))
        # Noa: sola (siempre fantasma) y Clara con Noa
        if vista == 'mapa':
            noa = cuadro('clara', 'noa')
        else:
            noa = (cargar(f'{BASE}/perfil/noa_perfil.png', fp), (300 * fp, 860 * fp))
        im_, p_ = noa   # Noa sola en su manta, en el suelo: se recorta por encima de la sombra y se apoya en el ancla
        im_ = im_.crop((0, 0, im_.width, int(p_[1] - 6 * (1 if vista == 'mapa' else 0.5)))); bb_ = im_.getbbox()
        noa = (im_, ((bb_[0] + bb_[2]) / 2, bb_[3] - 2))
        nfil = [[quieto(noa, k % 2) if k % 2 else fantasma([noa], 0, 0, 0, 0.3, 0.6) for k in range(4)],
                [fantasma(frs['clara'], k, 1, paso, 0.3, 1.0) for k in range(4)],
                [fantasma(frs['clara'], k, 3, paso, 0.45, 1.0) for k in range(4)],
                [quieto(rep['clara'], k) for k in range(2)]]
        hoja(nfil, ['noa_sola_c2', 'clara_con_noa_c1_caminar_derecha', 'clara_con_noa_c2_caminar_derecha', 'clara_con_noa_c3_quieto'],
             [2, 8, 8, 2], [True] * 4, salida, 'noa_estelas' + suf, 'Estela de fantasma de Noa (siempre fantasma), desde el modelo 3D. Mismo formato que estelas_*.')
        enjambres(frs['vecino'], salida, 'enjambres' + suf, rng, 110 if vista == 'mapa' else 92)


if __name__ == '__main__':
    if sys.argv[1] == 'base':
        VISTA = sys.argv[5] if len(sys.argv) > 5 else 'mapa'
        base(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        montar(sys.argv[2])
