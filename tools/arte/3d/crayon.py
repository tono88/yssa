"""Pasa un render 3D de personaje (tonos planos + contorno de freestyle) a dibujo 2D con crayón de cera
(Ana, 2026-12-23: «el caminar y las caras 2D, como dibujadas con crayón»; sustituye a la mancha suelta en personajes).
Qué hace:
  - el contorno se vuelve trazo de cera: grueso irregular, se corta donde el papel tiene valle, tiembla;
  - el relleno es cera sobre papel con diente: trazos diagonales que dejan ver el papel, más tupidos en lo oscuro;
  - cada tono se entrecruza un poco consigo mismo (dos pasadas en ángulos distintos), como se colorea con crayón;
  - el borde del alfa también es de cera (granulado), nunca un recorte limpio.
Misma firma que mancha.mancha_capa para poder cambiar una por otra.
Uso: python3 crayon.py entrada.png salida.png [semilla]
"""
import sys, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, uniform_filter1d, map_coordinates, binary_dilation, binary_erosion

PAPEL = (0.972, 0.952, 0.91)
CERA_LINEA = np.array((0.26, 0.17, 0.13), np.float32)   # crayón marrón oscuro para el contorno

def _ruido(h, w, rnd, escala):
    g = rnd.random((h // escala + 3, w // escala + 3)).astype(np.float32)
    im = Image.fromarray((g * 255).astype(np.uint8)).resize(((w // escala + 3) * escala, (h // escala + 3) * escala), Image.BICUBIC)
    return np.asarray(im, np.float32)[:h, :w] / 255.0

def _trazos(h, w, rnd, angulo, largo, grosor=1.0):
    """textura de trazos de cera en un ángulo: ruido fino estirado a lo largo del trazo"""
    S = int(max(h, w) * 1.45) + 4
    n = rnd.random((S, S)).astype(np.float32)
    if grosor > 1: n = gaussian_filter(n, grosor * 0.5)
    n = uniform_filter1d(n, int(largo), axis=1)                      # trazos horizontales
    n = (n - n.mean()) / (n.std() + 1e-6)
    im = Image.fromarray(np.clip(n * 40 + 128, 0, 255).astype(np.uint8)).rotate(angulo, Image.BILINEAR)
    a = np.asarray(im, np.float32)[(S - h) // 2:(S - h) // 2 + h, (S - w) // 2:(S - w) // 2 + w] / 255.0
    return (a - 0.5) / 0.16                                          # ~normal(0,1)

def crayon_rgba(A, semilla=7, fuerza=1.0, grosor=2.0, ids=None):
    """A: float32 RGBA en [0,1] con el render. Devuelve RGBA en [0,1]."""
    rnd = np.random.default_rng(semilla)
    h, w, _ = A.shape; k = max(h, w) / 600.0   # constantes pensadas para 400x600 (el doble de la celda de 200x300)
    rgb, al = A[..., :3], A[..., 3]
    # 1. temblor de mano: el dibujo entero se desplaza un poco, a baja frecuencia
    dx = (_ruido(h, w, rnd, int(60 * k) + 2) - 0.5) * 5 * k * fuerza
    dy = (_ruido(h, w, rnd, int(60 * k) + 2) - 0.5) * 5 * k * fuerza
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    coords = [np.clip(yy + dy, 0, h - 1), np.clip(xx + dx, 0, w - 1)]
    rgb = np.stack([map_coordinates(rgb[..., i], coords, order=1) for i in range(3)], -1)
    al = map_coordinates(al, coords, order=1)
    if ids is not None: ids = np.stack([map_coordinates(ids[..., i], coords, order=1) for i in range(3)], -1)
    # 2. el contorno se saca del propio render: borde del alfa y fronteras entre materiales (cambio de tono,
    #    no de luz: la sombra plana del toon no dibuja línea). Rasgos pequeños y oscuros (ojos, cejas) quedan marcados.
    rasgo = np.zeros((h, w), bool)
    if ids is not None:
        # rasgos pequeños (ojos, boca, cejas, monturas, surcos): se pintan con su color y no se contornean;
        # si no, el contorno por los dos lados los vuelve una mancha (boca de Edda, lentes opacos)
        from scipy.ndimage import median_filter
        t_ = int(7 * k) | 1
        grandes = np.stack([median_filter(ids[..., i], t_) for i in range(3)], -1)
        rasgo = (np.abs(ids - grandes).sum(-1) > 0.14) & (al > 0.5)
    src_l = grandes if ids is not None else rgb   # la pasada plana manda: ahí la luz no cambia el tono
    lum = src_l @ np.array([0.3, 0.55, 0.15], np.float32)
    cro = src_l / (src_l.sum(-1, keepdims=True) + 0.08)
    def grad(c):
        gy, gx = np.gradient(gaussian_filter(c, 0.7 * k)); return np.hypot(gx, gy)
    g_cro = sum(grad(cro[..., i]) for i in range(3)) * 3.0
    g_lum = grad(lum)
    if ids is not None: g = np.maximum(g_cro, g_lum * 1.2) * (al > 0.5)
    else: g = np.maximum(g_cro, np.clip(g_lum - 0.06 * k, 0, None) * 0.5) * (al > 0.5)
    interior = np.clip((g / k - (0.025 if ids is not None else 0.05)) / 0.05, 0, 1)
    solido = al > 0.5
    exterior = (binary_dilation(solido, iterations=max(1, int(grosor * k))) & ~binary_erosion(solido, iterations=max(1, int(grosor * 0.6 * k)))) | \
               (solido & ~binary_erosion(solido, iterations=max(1, int(grosor * 0.6 * k))))
    interior = binary_dilation(interior > 0.5, iterations=max(1, int(grosor * 0.45 * k)))
    linea = gaussian_filter((exterior | interior).astype(np.float32), 0.6 * k)
    linea = np.clip((linea - 0.25) * 2.0, 0, 1)
    base = rgb
    if ids is not None:
        # la sombra del toon se suaviza: color liso de la zona, algo más saturado, con media sombra blanda
        li = ids @ np.array([0.3, 0.55, 0.15], np.float32); lr = rgb @ np.array([0.3, 0.55, 0.15], np.float32)
        sombra = np.clip(lr / np.maximum(li, 0.05), 0.55, 1.25) ** 0.45
        sombra = gaussian_filter(sombra, 1.2 * k)
        mi = ids.mean(-1, keepdims=True); plano = np.clip(mi + (ids - mi) * 1.12, 0, 1)
        base = np.where((al > 0.5)[..., None], plano * sombra[..., None], rgb)
    fuera = al < 0.5
    if fuera.any():
        sop = gaussian_filter(solido.astype(np.float32), 3 * k)
        ext = gaussian_filter(rgb * solido[..., None], [3 * k, 3 * k, 0]) / (sop[..., None] + 1e-4)
        base = np.where(fuera[..., None], ext, base)
    # 3. diente del papel y trazos de cera
    diente = gaussian_filter(rnd.random((h, w)).astype(np.float32), 0.7 * k)
    diente = (diente - diente.mean()) / (diente.std() + 1e-6)
    t1 = _trazos(h, w, rnd, 62, 18 * k, 1.2 * k)
    t2 = _trazos(h, w, rnd, -28, 12 * k, 1.2 * k)
    blum = base @ np.array([0.3, 0.55, 0.15], np.float32)
    # cuánta cera se deja: lo oscuro se aprieta más (cubre), lo claro deja ver el papel
    presion = 0.45 + 0.7 * (1 - blum)
    tex = 0.62 * t1 + 0.38 * t2 * (blum < 0.62) + 0.55 * diente
    cubre = np.clip((tex + 1.6 * presion - 0.35) / 1.1, 0, 1) ** 1.2
    cubre = 0.34 + 0.66 * cubre
    cubre = np.where(rasgo, np.maximum(cubre, 0.92), cubre)   # el rasgo se aprieta: que se lea entero                       # nunca queda papel puro dentro de la figura: se lee entera
    P = np.array(PAPEL, np.float32)
    # la cera es algo más saturada y oscura que el tono plano (pigmento apretado)
    m = base.mean(-1, keepdims=True)
    cera = np.clip(m + (base - m) * 1.18, 0, 1) * 0.94
    relleno = P + (cera - P) * cubre[..., None]
    # 4. el contorno: grosor irregular a lo largo, se corta en los valles del papel, a veces dobla la pasada
    var = _ruido(h, w, rnd, int(14 * k) + 2)
    lin = linea * np.clip(0.55 + 0.8 * var, 0, 1.2)
    lin = np.clip(lin * (0.8 + 0.35 * diente), 0, 1)
    lin = np.clip((lin - 0.18) * 1.6, 0, 1)
    out = relleno * (1 - lin[..., None]) + CERA_LINEA * lin[..., None]
    # 5. el borde del alfa: granulado de cera (no recorte limpio), con el mismo diente
    borde = np.clip(al + 0.22 * diente * (al > 0.02) * (al < 0.98 + 0 * al), 0, 1)
    a2 = np.clip((gaussian_filter(borde, 0.6 * k) - 0.5) * 2.4 + 0.5, 0, 1)
    a2 = np.maximum(a2 * (al > 0.02), np.clip(lin, 0, 1))
    return np.concatenate([np.clip(out, 0, 1), a2[..., None]], -1)

def crayon_capa(src, dst, fuerza=1.0, semilla=4, papel=None, fondo=False, ids_src=None):
    import os
    im = Image.open(src).convert('RGBA'); A = np.asarray(im, np.float32) / 255.0
    ids = None
    if ids_src is None and os.path.exists(src[:-4] + '_ids.png'): ids_src = src[:-4] + '_ids.png'
    if ids_src:
        ids = np.asarray(Image.open(ids_src).convert('RGB').resize(im.size, Image.LANCZOS), np.float32) / 255.0
    R = crayon_rgba(A, semilla, fuerza, ids=ids)
    if fondo:
        P = np.array(PAPEL, np.float32); R[..., :3] = R[..., :3] * R[..., 3:] + P * (1 - R[..., 3:]); R[..., 3] = 1
    Image.fromarray((R * 255).astype(np.uint8), 'RGBA').save(dst)

if __name__ == '__main__':
    crayon_capa(sys.argv[1], sys.argv[2], semilla=int(sys.argv[3]) if len(sys.argv) > 3 else 4)
