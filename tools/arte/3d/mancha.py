"""Pasa un render 3D (tonos planos, sin contorno) a mancha suelta de acuarela, como la referencia de Ana:
sin líneas, bordes que tiemblan, el pigmento se acumula en el borde de cada mancha, granulado,
papel con grano y blancos reservados donde da la luz. Misma receta para cámaras en juego (shader) y láminas.
Uso: python3 mancha.py entrada.png salida.png [--fuerza 1.0]
"""
import sys, numpy as np
from PIL import Image, ImageFilter

def vnoise(h, w, escala, rnd):
    gh, gw = h // escala + 3, w // escala + 3
    g = rnd.random((gh, gw)).astype(np.float32)
    im = Image.fromarray((g * 255).astype(np.uint8)).resize((gw * escala, gh * escala), Image.BICUBIC)
    return np.asarray(im, np.float32)[:h, :w] / 255.0

def fbm(h, w, escalas, rnd):
    t = sum(vnoise(h, w, s, rnd) * (s / max(escalas)) ** 0.5 for s in escalas)
    t -= t.min(); return t / (t.max() + 1e-6)

def blur(a, r):
    if a.ndim == 2:
        from scipy.ndimage import gaussian_filter
        return gaussian_filter(a.astype(np.float32), r)
    return np.stack([blur(a[..., i], r) for i in range(a.shape[2])], -1)

def mancha(src, dst, fuerza=1.0, semilla=4, papel=(0.965, 0.937, 0.886)):
    rnd = np.random.default_rng(semilla)
    im = np.asarray(Image.open(src).convert('RGB'), np.float32) / 255.0
    h, w, _ = im.shape; k = w / 1920.0
    # 1. bordes que tiemblan: desplazamiento suave de baja frecuencia
    dx = (fbm(h, w, [int(90 * k) + 2, int(30 * k) + 2], rnd) - 0.5) * 10 * k * fuerza
    dy = (fbm(h, w, [int(90 * k) + 2, int(30 * k) + 2], rnd) - 0.5) * 10 * k * fuerza
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    xi = np.clip(xx + dx, 0, w - 1).astype(int); yi = np.clip(yy + dy, 0, h - 1).astype(int)
    a = im[yi, xi]
    # 2. la mancha se ablanda: nada de aristas duras (pero sin perder la forma)
    a = np.asarray(Image.fromarray((a * 255).astype(np.uint8)).filter(ImageFilter.ModeFilter(int(5 * k) | 1)), np.float32) / 255
    a = 0.55 * a + 0.45 * blur(a, 2.0 * k)
    # 3. el agua lava el color: transparencia hacia el papel
    P = np.array(papel, np.float32)
    lum = a.mean(-1, keepdims=True)
    lav = 0.16 + 0.06 * fbm(h, w, [int(160 * k) + 2, int(50 * k) + 2], rnd)[..., None]
    a = a + (P - a) * lav * (0.4 + lum)          # los claros se lavan más: blancos reservados
    # 4. pigmento acumulado en el borde de cada mancha (oscurece solo el lado oscuro del borde)
    m = blur(a, 5 * k)
    borde = np.clip((m - a).mean(-1, keepdims=True), 0, 1)
    a = a * (1 - np.clip(borde * 3.2 * fuerza, 0, 0.35))
    # 5. variación del pigmento dentro de la mancha y granulado
    var = fbm(h, w, [int(70 * k) + 2, int(22 * k) + 2, int(7 * k) + 2], rnd)[..., None]
    a = a * (0.92 + 0.14 * var)
    gran = rnd.random((h, w)).astype(np.float32)
    gran = blur(gran, 0.8)[..., None]
    a = a * (0.95 + 0.08 * gran)
    # 6. papel: grano que se ve en toda la imagen
    fib = fbm(h, w, [int(6 * k) + 2, 3], rnd)[..., None]
    a = a * (0.965 + 0.045 * fib)
    Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8)).save(dst)

if __name__ == '__main__':
    f = float(sys.argv[sys.argv.index('--fuerza') + 1]) if '--fuerza' in sys.argv else 1.0
    mancha(sys.argv[1], sys.argv[2], f)

def mancha_capa(src, dst, fuerza=1.0, semilla=4, papel=(0.965, 0.937, 0.886), fondo=True):
    """Igual que mancha() pero para capas con alfa (fondos por capas, sprites): el borde del alfa tiembla
    con el mismo desplazamiento que el color y se ablanda; el papel solo se pinta en la capa de fondo."""
    im = Image.open(src).convert('RGBA'); A = np.asarray(im, np.float32) / 255.0
    a = A[..., 3:4]; P = np.array(papel, np.float32)
    rgb = A[..., :3] * a + P * (1 - a)
    tmp = dst + '.tmp.png'
    Image.fromarray((rgb * 255).astype(np.uint8)).save(tmp)
    mancha(tmp, tmp, fuerza, semilla, papel)
    out = np.asarray(Image.open(tmp).convert('RGB'), np.float32) / 255.0
    rnd = np.random.default_rng(semilla)   # mismo desplazamiento que mancha()
    h, w, _ = A.shape; k = w / 1920.0
    dx = (fbm(h, w, [int(90 * k) + 2, int(30 * k) + 2], rnd) - 0.5) * 10 * k * fuerza
    dy = (fbm(h, w, [int(90 * k) + 2, int(30 * k) + 2], rnd) - 0.5) * 10 * k * fuerza
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    al = a[..., 0][np.clip(yy + dy, 0, h - 1).astype(int), np.clip(xx + dx, 0, w - 1).astype(int)]
    al = np.clip((blur(al, 1.6 * k) - 0.5) * 1.6 + 0.5, 0, 1)
    if fondo: al = np.ones_like(al)
    res = np.concatenate([out, al[..., None]], -1)
    Image.fromarray((res * 255).astype(np.uint8), 'RGBA').save(dst)
    import os; os.remove(tmp)
