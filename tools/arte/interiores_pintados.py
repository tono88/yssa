#!/usr/bin/env python3
"""Las casas por dentro, pintadas (Ana, 2026-12-23: «entrar a cada casa, que cada una tenga identidad propia»).

Usa la MISMA geometría que tools/arte/interiores.py (programación): los mismos cuartos, muebles, sitios y
cosas, así que cuartos.ron, zonas.ron y rejilla.bin no cambian. Pinta también las de los barrios (casas_de_barrio.py). Encima:
  1. a cada cuarto le añade lo que lo hace suyo (decoracion.py de este archivo: alfombras, cuadros, plantas,
     cortinas, objetos de quien vive ahí), solo en la pared del fondo, sobre los muebles o en el suelo que
     se pisa (alfombras, virutas): nada que cambie por dónde se anda;
  2. lo repinta en acuarela (la misma receta de mancha.py que los escenarios) con un trazo de lápiz sepia
     en el borde de cada cosa y las vetas finas (tablas, juntas) a lápiz.
Uso: python3 tools/arte/interiores_pintados.py assets/mapas/interiores
Comprueba que la rejilla sale idéntica a la de interiores.py sin decoración.
"""
import sys, os, math, tempfile, shutil
from pathlib import Path
import numpy as np
from PIL import Image
from scipy.ndimage import median_filter, gaussian_filter, binary_dilation

AQUI = Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI)); sys.path.insert(0, os.environ.get('ARTE3D', str(AQUI / '3d')))
import interiores as I
from mancha import mancha

SEPIA = np.array((0.36, 0.24, 0.17), np.float32)
T, R = I.tono, None
FASE = ['pared']   # la decoración se llama dos veces: 'suelo' (debajo de los muebles) y 'pared' (encima)

def en(fase):
    def deco(f):
        def g(*a, **k):
            if FASE[0] == fase: return f(*a, **k)
        return g
    return deco


# ---------------------------------------------------------------- decoración por casa
@en('suelo')
def alfombra(c, x0, y0, x1, y1, col, borde, flecos=True, redonda=False):
    """en el suelo: se pisa (no va a bultos)"""
    if redonda:
        c.e(x0, y0, x1, y1, borde, borde=False); c.e(x0 + 6, y0 + 5, x1 - 6, y1 - 5, col, borde=False)
        c.e(x0 + 16, y0 + 12, x1 - 16, y1 - 12, borde, borde=False); c.e(x0 + 22, y0 + 17, x1 - 22, y1 - 17, col, borde=False)
        return
    c.r(x0, y0, x1, y1, borde, borde=False); c.r(x0 + 5, y0 + 5, x1 - 5, y1 - 5, col, borde=False)
    for k in range(int(x0) + 14, int(x1) - 10, 18):
        c.r(k, y0 + 10, k + 6, y1 - 10, T(col, 0.9), borde=False)
    if flecos:
        for k in range(int(x0) + 2, int(x1), 5):
            c.linea([(k, y0), (k, y0 - 3)], borde); c.linea([(k, y1), (k, y1 + 3)], borde)


@en('pared')
def cuadro(c, x, w, h, fondo, dibujo=None, y=-50):
    c.r(x - w / 2 - 3, y - 3, x + w / 2 + 3, y + h + 3, I.MADERA_OSCURA)
    c.r(x - w / 2, y, x + w / 2, y + h, fondo, borde=False)
    if dibujo: dibujo(x, y, w, h)


@en('pared')
def planta_pared(c, x, maceta=(190, 110, 80), verde=(112, 150, 96)):
    """planta en un soporte de la pared (no toca el suelo)"""
    c.r(x - 9, -24, x + 9, -10, maceta)
    for dx, dy, r in ((-8, -32, 7), (0, -38, 8), (8, -31, 7), (-3, -27, 6), (5, -26, 6)):
        c.e(x + dx - r, dy - r * 0.8, x + dx + r, dy + r * 0.8, T(verde, 1 + 0.06 * (dx % 3)))


@en('pared')
def cortina(c, x, col):
    for s in (-1, 1):
        c.d.polygon([(c.ox + x + s * 18, c.oy - 54), (c.ox + x + s * 30, c.oy - 54), (c.ox + x + s * 27, c.oy - 12), (c.ox + x + s * 20, c.oy - 14)],
                    fill=col, outline=T(col, 0.75))
    c.r(x - 32, -57, x + 32, -54, I.MADERA_OSCURA)


@en('pared')
def guirnalda(c, x0, x1, y=-60, cols=None):
    cols = cols or [I.ROJO, I.AMARILLO, I.AZUL, I.VERDE]
    c.linea([(x0, y), (x1, y)], I.TINTA)
    for i, k in enumerate(range(int(x0) + 6, int(x1) - 6, 16)):
        c.d.polygon([(c.ox + k, c.oy + y), (c.ox + k + 10, c.oy + y), (c.ox + k + 5, c.oy + y + 9)], fill=cols[i % len(cols)])


@en('suelo')
def papeles_suelo(c, pts, col=I.TELA):
    for i, (x, y) in enumerate(pts):
        a = (i * 37 % 60 - 30) * math.pi / 180
        dx, dy = 9 * math.cos(a), 9 * math.sin(a)
        ex, ey = -6 * math.sin(a), 6 * math.cos(a)
        c.d.polygon([(c.ox + x - dx - ex, c.oy + y - dy - ey), (c.ox + x + dx - ex, c.oy + y + dy - ey),
                     (c.ox + x + dx + ex, c.oy + y + dy + ey), (c.ox + x - dx + ex, c.oy + y - dy + ey)], fill=col, outline=T(col, 0.8))


@en('suelo')
def virutas(c, pts):
    for x, y in pts:
        for k in range(3):
            c.d.arc((c.ox + x + k * 5 - 4, c.oy + y - 3 + (k % 2) * 3, c.ox + x + k * 5 + 4, c.oy + y + 3 + (k % 2) * 3), 200, 340,
                    fill=(214, 176, 120), width=2)


@en('pared')
def dibujos_ninos(c, x0, x1, y=-50):
    cols = [(246, 210, 74), (158, 217, 200), (244, 162, 122), (143, 199, 232), (247, 182, 194)]
    for i, k in enumerate(range(int(x0), int(x1) - 18, 24)):
        yy = y + (i % 2) * 6
        c.r(k, yy, k + 18, yy + 14, (246, 242, 230))
        c.e(k + 4, yy + 3, k + 12, yy + 11, cols[i % len(cols)], borde=False)
        c.linea([(k + 10, yy + 12), (k + 15, yy + 4)], cols[(i + 2) % len(cols)], 2)


@en('pared')
def reloj_pared(c, x, y=-48, r=10):
    c.e(x - r - 2, y - r - 2, x + r + 2, y + r + 2, I.MADERA_OSCURA)
    c.e(x - r, y - r, x + r, y + r, (240, 232, 210), borde=False)
    c.linea([(x, y), (x, y - r + 3)], I.TINTA, 2); c.linea([(x, y), (x + r - 4, y + 2)], I.TINTA)


@en('pared')
def tuberia_pared(c, x0, x1, y=-60, col=(140, 150, 154)):
    c.r(x0, y, x1, y + 6, col);
    for k in range(int(x0) + 20, int(x1), 40): c.r(k, y - 2, k + 6, y + 8, T(col, 0.8))


@en('suelo')
def mancha_suelo(c, x, y, rx, ry, col):
    c.e(x - rx, y - ry, x + rx, y + ry, col, borde=False)


def deco_casa_narrador(c):
    # vive solo, ingeniero: planos clavados, un reloj, la alfombra gastada, papeles con cuentas
    cuadro(c, 150, 46, 30, (196, 214, 226), lambda x, y, w, h: [c.linea([(x - 18, y + 8 + 6 * i), (x + 18, y + 8 + 6 * i)], (110, 140, 170)) for i in range(4)])
    reloj_pared(c, 205, -44)
    alfombra(c, 130, 214, 230, 250, (178, 120, 96), (140, 88, 72))
    papeles_suelo(c, [(108, 204), (238, 222)])


def deco_casa_edda(c):
    # la cocina de domingo: cortinas de flores, plantas, la alfombra trenzada, un cuadro de familia
    cortina(c, 70, (232, 168, 170)); cortina(c, 330, (232, 168, 170))
    planta_pared(c, 130); planta_pared(c, 270, (170, 120, 90))
    alfombra(c, 196, 214, 290, 252, (214, 176, 140), (186, 140, 112), redonda=True)
    cuadro(c, 380, 26, 20, (236, 222, 196), lambda x, y, w, h: [c.e(x - 8 + 8 * i, y + 5, x - 2 + 8 * i, y + 13, (190, 150, 120), borde=False) for i in range(3)], y=-38)


def deco_casa_orla(c):
    # la casa llena: dibujos de Ari en la pared, una alfombra donde juega, ropa y el cesto
    dibujos_ninos(c, 110, 170, -50); dibujos_ninos(c, 290, 340, -54)
    alfombra(c, 20, 200, 120, 250, (150, 186, 210), (110, 140, 170))
    if FASE[0] == 'suelo': c.e(130, 232, 152, 246, (196, 150, 90)); c.e(134, 230, 148, 236, (176, 130, 76), borde=False)   # el cesto de Orla, en el suelo


def deco_casa_emil(c):
    # el físico: cartas del cielo, papeles por el suelo, libros apilados sobre la mesa
    cuadro(c, 150, 44, 32, (52, 62, 88), lambda x, y, w, h: [c.e(x + (i * 13 % 36) - 18, y + (i * 7 % 26) + 2, x + (i * 13 % 36) - 15, y + (i * 7 % 26) + 5, (240, 230, 170), borde=False) for i in range(9)])
    cuadro(c, 255, 30, 22, (226, 216, 190), lambda x, y, w, h: c.linea([(x - 12, y + 18), (x - 4, y + 6), (x + 4, y + 12), (x + 12, y + 2)], (170, 90, 70), 2), y=-46)
    papeles_suelo(c, [(150, 150), (176, 170), (300, 226), (120, 180), (320, 150)])
    for i, col in enumerate(((140, 90, 70), (90, 110, 140), (180, 150, 90)) if FASE[0] == 'pared' else ()):
        c.r(266, 150 - 20 - i * 5, 292, 150 - 15 - i * 5, col)


def deco_archivo(c):
    # silencio y legajos: un tapete largo, un mapa del Valle enmarcado, una lámpara verde
    alfombra(c, 140, 150, 300, 176, (150, 120, 96), (118, 92, 74), flecos=False)
    cuadro(c, 345, 34, 26, (226, 214, 180), lambda x, y, w, h: [c.e(x - 12, y + 4, x + 6, y + 18, (176, 196, 150), borde=False), c.linea([(x - 14, y + 20), (x + 14, y + 6)], (150, 110, 80), 2)], y=-48)


def deco_taller(c):
    # grasa y tornillos: mancha de aceite, un engranaje dibujado, el calendario de encargos
    mancha_suelo(c, 120, 120, 26, 12, (150, 140, 128)); mancha_suelo(c, 200, 150, 14, 7, (160, 150, 136))
    cuadro(c, 155, 24, 30, (240, 232, 210), lambda x, y, w, h: [c.linea([(x - 8, y + 6 + 5 * i), (x + 8, y + 6 + 5 * i)], (150, 140, 128)) for i in range(4)], y=-48)
    if FASE[0] == 'pared': c.e(270, -50, 296, -24, (150, 156, 160)); c.e(278, -42, 288, -32, (200, 194, 186), borde=False)


def deco_carpinteria(c):
    # virutas por todo el suelo, el pasaje del Libro enmarcado, tablones apoyados en la pared
    virutas(c, [(150, 140), (196, 150), (240, 146), (118, 160), (270, 160), (180, 200), (226, 186)])
    cuadro(c, 135, 36, 26, (240, 230, 206), lambda x, y, w, h: [c.linea([(x - 12, y + 6 + 5 * i), (x + 12 - 4 * (i == 3), y + 6 + 5 * i)], (120, 90, 70)) for i in range(4)], y=-50)
    for i in (range(3) if FASE[0] == 'pared' else ()):
        c.d.polygon([(c.ox + 272 + i * 9, c.oy - 58), (c.ox + 280 + i * 9, c.oy - 58), (c.ox + 284 + i * 9, c.oy - 2), (c.ox + 276 + i * 9, c.oy - 2)],
                    fill=T(I.MADERA_CLARA, 1 - 0.06 * i), outline=I.MADERA)


def deco_estacion_bombeo(c):
    # agua: tuberías por la pared, charcos de condensación, la gota que cae
    tuberia_pared(c, 10, 400, -62)
    if FASE[0] == 'pared': c.r(30, -62, 36, -4, (140, 150, 154)); c.r(240, -62, 246, -4, (140, 150, 154))
    mancha_suelo(c, 120, 220, 22, 9, (176, 198, 208)); mancha_suelo(c, 300, 150, 16, 7, (176, 198, 208)); mancha_suelo(c, 60, 120, 12, 5, (176, 198, 208))


def deco_comedor(c):
    # el comedor del camino: banderines, plantas, manteles a cuadros, la pizarra del día
    guirnalda(c, 140, 300, -60)
    planta_pared(c, 160, (190, 110, 80)); planta_pared(c, 285, (180, 130, 90), (96, 140, 100))
    alfombra(c, 240, 232, 300, 258, (200, 120, 100), (160, 90, 76), flecos=False)


def deco_clinica(c):
    # la clínica: biombo de tela, una planta, el cartel de las manos limpias
    cortina(c, 210, (214, 226, 232))
    planta_pared(c, 280)
    cuadro(c, 150, 26, 30, (240, 236, 226), lambda x, y, w, h: [c.e(x - 6, y + 6, x + 6, y + 16, (240, 180, 160), borde=False), c.linea([(x - 8, y + 22), (x + 8, y + 22)], (150, 180, 200), 2)], y=-48)


def deco_escuela(c):
    # la escuela: dibujos de los niños, la tira de números, una alfombra de lectura
    dibujos_ninos(c, 90, 130, -52); dibujos_ninos(c, 300, 350, -52)
    for i in (range(9) if FASE[0] == 'pared' else ()):
        c.r(110 + i * 20, -62, 126 + i * 20, -56, (246, 210, 74) if i % 2 else (158, 217, 200), borde=False)
    alfombra(c, 30, 220, 120, 256, (186, 210, 160), (140, 170, 120))


DECO = {'casa_narrador': deco_casa_narrador, 'casa_edda': deco_casa_edda, 'casa_orla': deco_casa_orla, 'casa_emil': deco_casa_emil,
        'archivo': deco_archivo, 'taller': deco_taller, 'carpinteria': deco_carpinteria, 'estacion_bombeo': deco_estacion_bombeo,
        'comedor_viejo_camino': deco_comedor, 'clinica_sur': deco_clinica, 'escuela': deco_escuela}


def deco_de_barrio(casa, suelo, i):
    """Las casas de los barrios: lo suyo lo llevan los muebles; aquí, la estera de cada una y el suelo gastado."""
    cols = [((186, 140, 112), (150, 104, 84)), ((150, 176, 190), (112, 138, 156)), ((176, 186, 146), (134, 148, 108)),
            ((206, 176, 126), (166, 134, 90)), ((186, 160, 186), (146, 120, 150))]
    def f(c):
        col, borde = cols[i % 5]
        if casa in SIN_ESTERA:
            if suelo != 'piedra': return
            mancha_suelo(c, c.w * 0.4, c.h - 30, 20, 8, (168, 160, 148)); mancha_suelo(c, c.w * 0.7, c.h * 0.55, 13, 6, (172, 164, 150))
        elif i % 2: alfombra(c, c.w / 2 - 46, c.h - 56, c.w / 2 + 46, c.h - 14, col, borde, redonda=True)
        else: alfombra(c, c.w / 2 - 44, c.h - 48, c.w / 2 + 44, c.h - 16, col, borde)
    return f


# talleres, almacenes y sitios de agua: el suelo a la vista
SIN_ESTERA = {'casa_ciro', 'casa_horno', 'casa_lavadero', 'casa_dagna', 'casa_sellada', 'casa_del_puente', 'casa_de_las_lineas',
              'casa_pasarelas', 'casa_nueva', 'almacen_norte', 'caseta_bomba_vieja', 'casa_tallador', 'vivero_de_sombra',
              'taller_de_faroles', 'casa_ceramista', 'casa_otto', 'casa_carretero', 'casa_mercader', 'casa_tilda',
              'casa_del_cuentacuentos', 'casa_sillas', 'instituto_estacionamiento', 'casa_signe', 'casa_vacia_sur'}


def con_deco(casa, suelo, pinta, i):
    DECO.setdefault(casa, deco_de_barrio(casa, suelo, i))
    def f(c):
        FASE[0] = 'suelo'; DECO[casa](c)     # alfombras, virutas, manchas: debajo de los muebles
        r = pinta(c)
        FASE[0] = 'pared'; DECO[casa](c)     # cuadros, plantas, cortinas: encima
        return r
    return f


# ---------------------------------------------------------------- repintar en acuarela con lápiz
def repintar(flat, rec, semilla):
    """flat: uint8 RGB de un cuarto (recorte). Devuelve el cuarto pintado."""
    F = flat.astype(np.float32) / 255
    M = np.stack([median_filter(F[..., i], 3) for i in range(3)], -1)        # formas (sin vetas finas ni grano)
    fino = (np.abs(F - M).sum(-1) > 0.09)                                        # tablas, juntas, rayas: a lápiz
    tmp = tempfile.mktemp(suffix='.png')
    Image.fromarray((M * 255).astype(np.uint8)).save(tmp)
    mancha(tmp, tmp, 0.55, semilla=semilla)
    A = np.asarray(Image.open(tmp).convert('RGB'), np.float32) / 255; os.remove(tmp)
    # contorno de lápiz en los bordes de cada forma
    lum = M @ np.array([0.3, 0.55, 0.15], np.float32); cro = M / (M.sum(-1, keepdims=True) + 0.08)
    def g(c_):
        gy, gx = np.gradient(gaussian_filter(c_, 0.6)); return np.hypot(gx, gy)
    G = sum(g(cro[..., i]) for i in range(3)) * 3 + g(lum) * 1.3
    rnd = np.random.default_rng(semilla)
    ruido = gaussian_filter(rnd.random(G.shape).astype(np.float32), 1.2); ruido = (ruido - ruido.mean()) / (ruido.std() + 1e-6)
    lin = np.clip((G - 0.035) / 0.05, 0, 1) * np.clip(0.75 + 0.25 * ruido, 0.3, 1)
    lin = gaussian_filter(lin, 0.5) * 0.8
    # vetas finas a lápiz: el color de la veta, más claro y quebrado
    fa = fino.astype(np.float32) * np.clip(0.55 + 0.3 * ruido, 0.2, 0.8)
    out = A * (1 - fa[..., None]) + (F * 0.85 + SEPIA * 0.15) * fa[..., None]
    out = out * (1 - lin[..., None]) + SEPIA * lin[..., None]
    return (np.clip(out, 0, 1) * 255).astype(np.uint8)


def main(destino):
    destino = Path(destino)
    # 1. sin decoración, para comprobar que la decoración no cambia por dónde se anda
    with tempfile.TemporaryDirectory() as t0:
        I.main(Path(t0)); rej0 = (Path(t0) / 'rejilla.bin').read_bytes(); cu0 = (Path(t0) / 'cuartos.ron').read_text()
    # 2. con decoración
    lista = [(casa, nombre, w, h, s, p, pu, con_deco(casa, s, pinta, i), e) for i, (casa, nombre, w, h, s, p, pu, pinta, e) in enumerate(I.todos())]
    I.todos = lambda: lista
    recuadros = I.main(destino)
    assert (destino / 'rejilla.bin').read_bytes() == rej0, 'la decoración cambió lo que se pisa'
    assert (destino / 'cuartos.ron').read_text() == cu0
    # 3. repintar cada cuarto
    hoja = np.asarray(Image.open(destino / 'fondo.png').convert('RGB')).copy()
    for i, (_, (x0, y0, x1, y1), _) in enumerate(recuadros):
        x0, y0, x1, y1 = max(0, x0 - 2), max(0, y0 - 2), x1 + 2, y1 + 2
        celda = hoja[y0:y1, x0:x1].copy()
        dentro = np.any(np.abs(celda.astype(int) - np.array(I.FUERA)).sum(-1) > 6)
        if not dentro: continue
        pint = repintar(celda, None, 30 + i)
        # fuera del cuarto se queda el fondo liso (lo que no se ve)
        fuera = (np.abs(celda.astype(int) - np.array(I.FUERA)).sum(-1) <= 6)
        fuera = ~binary_dilation(~fuera, iterations=2)
        pint[fuera] = celda[fuera]
        hoja[y0:y1, x0:x1] = pint
    Image.fromarray(hoja).save(destino / 'fondo.png')
    I.recortar(destino, recuadros)
    print('pintados:', len(recuadros), 'cuartos')


if __name__ == '__main__':
    main(sys.argv[1])
