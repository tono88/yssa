"""Lo que se ve por la portilla en el círculo 3, en mancha de acuarela.

Saca en assets/arte/3d/camaras/capsula/:
- pared.png (512x256): la pared del fondo, dos aguadas muy pálidas.
- llanura.png (1024x640): la imagen que el aparato de aumento pone en la
  pared: la llanura gris, la cicatriz de la máquina de corte y las terrazas
  de las grietas como grabadas con una aguja (círculo 3, «nadie_la_vio»).
- brillo.png (128x128): un punto de luz blando, para la baliza y los brillos.
- papel.png (512x512): lo que pinta todo lo demás desde `mancha.wesl`. No es
  color: rojo, aguada; verde, grano; azul, trazo de lápiz. Repite en mosaico.

Son dibujos provisionales de programación, pendientes de arte.

Uso: python3 tools/arte/portilla.py assets/arte/3d/camaras/capsula
"""
import os, sys
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter


def nube(rng, ancho, alto, grano):
    """Ruido blando de 0 a 1, sumando manchas de varios tamaños."""
    suma = np.zeros((alto, ancho), np.float32)
    peso = 1.0
    while grano >= 4:
        chico = rng.random((alto // grano + 3, ancho // grano + 3)).astype(np.float32)
        im = Image.fromarray(chico).resize((ancho, alto), Image.BICUBIC)
        suma += peso * np.asarray(im)
        peso *= 0.55
        grano //= 2
    suma -= suma.min()
    return suma / suma.max()


def tintar(a, b, m):
    a, b = np.array(a, np.float32), np.array(b, np.float32)
    return a + (b - a) * m[..., None]


def guardar(px, ruta):
    Image.fromarray(np.clip(px, 0, 255).astype(np.uint8)).save(ruta)


def pared(ruta):
    rng = np.random.default_rng(3)
    ancho, alto = 512, 256
    px = tintar((250, 244, 232), (236, 227, 210), nube(rng, ancho, alto, 128))
    # La aguada de abajo, algo más tostada, con el borde sin regla.
    y = np.arange(alto)[:, None] / alto
    linde = 0.62 + 0.03 * (nube(rng, ancho, 8, 64)[4] - 0.5)
    baja = np.clip((y - linde) * 60, 0, 1)
    px = px * (1 - baja[..., None] * 0.10) - baja[..., None] * np.array([2, 5, 10])
    guardar(px, ruta)


def llanura(ruta):
    rng = np.random.default_rng(12)
    ancho, alto = 1024, 640
    tierra = nube(rng, ancho, alto, 256)
    px = tintar((226, 220, 208), (184, 178, 170), tierra)
    # Manchas de siembra, apenas teñidas.
    siembra = np.clip((nube(rng, ancho, alto, 128) - 0.58) * 6, 0, 1) * 0.35
    px = px + (np.array([196, 200, 168]) - px) * siembra[..., None]
    # Las terrazas: curvas de nivel finas, solo en dos hondonadas.
    relieve = nube(rng, ancho, alto, 256)
    yy, xx = np.mgrid[0:alto, 0:ancho].astype(np.float32)
    honda = np.zeros_like(xx)
    for cx, cy, rx, ry in ((300, 210, 210, 120), (720, 430, 230, 130)):
        d = ((xx - cx) / rx) ** 2 + ((yy - cy) / ry) ** 2
        honda = np.maximum(honda, np.clip(1.15 - d, 0, 1))
    niveles = (relieve * 1.2 + honda * 1.6) * 9
    raya = np.abs(niveles - np.round(niveles))
    gy, gx = np.gradient(niveles)
    grueso = np.clip(1.25 - raya / (np.hypot(gx, gy) + 1e-4), 0, 1)
    px -= (grueso * np.clip(honda * 2.5, 0, 1))[..., None] * np.array([86, 88, 84])
    # La cicatriz de la máquina de corte: una franja larga, con un labio de luz.
    capa = Image.new("L", (ancho, alto), 0)
    # A mordiscos: la máquina avanzaba a golpes y el terreno se fue cayendo.
    n = 34
    u = np.linspace(0, 1, n)
    ancha = 13 * np.sin(np.pi * np.clip(u * 0.94 + 0.05, 0, 1)) ** 0.45
    medio = np.stack([44 + u * 432, 536 - u * 194 + 5 * np.sin(u * 9)], 1)
    arriba = medio + np.stack([0 * u, -ancha - rng.uniform(0, 7, n)], 1)
    abajo = medio + np.stack([0 * u, ancha + rng.uniform(0, 7, n)], 1)
    borde_de_corte = np.concatenate([arriba, abajo[::-1]])
    ImageDraw.Draw(capa).polygon([tuple(q) for q in borde_de_corte], fill=255)
    corte = capa.filter(ImageFilter.GaussianBlur(3))
    luz = ImageChops.offset(corte, 0, -7)
    c, l = np.asarray(corte, np.float32) / 255, np.asarray(luz, np.float32) / 255
    px += (l * (1 - c))[..., None] * 24
    px += (np.array([128, 112, 100]) - px) * (c * 0.8)[..., None]
    # El borde de la imagen se va deshaciendo, como luz proyectada.
    borde = np.minimum(np.minimum(xx, ancho - 1 - xx), np.minimum(yy, alto - 1 - yy))
    borde += 26 * (nube(rng, ancho, alto, 64) - 0.5)
    alfa = np.clip((borde - 8) / 34, 0, 1) * 255
    guardar(np.dstack([px, alfa]), ruta)


def brillo(ruta):
    lado = 128
    yy, xx = np.mgrid[0:lado, 0:lado].astype(np.float32)
    r = np.hypot(xx - 63.5, yy - 63.5) / 63.5
    alfa = np.clip(1 - r, 0, 1) ** 2 * 170 + np.clip(1 - r * 3.2, 0, 1) ** 0.6 * 200
    blanco = np.full((lado, lado, 3), 255, np.float32)
    guardar(np.dstack([blanco, alfa]), ruta)


def papel(ruta):
    """Lo que pinta `mancha.wesl`: aguada, grano y trazo, un canal cada uno.

    Se hace filtrando ruido por frecuencias, así que casa por los cuatro lados.
    """
    lado = 512
    rng = np.random.default_rng(7)
    fx = np.fft.fftfreq(lado)[None, :] * lado
    fy = np.fft.fftfreq(lado)[:, None] * lado
    f = np.hypot(fx, fy)

    def filtrar(peso):
        onda = np.fft.fft2(rng.standard_normal((lado, lado))) * peso
        px = np.real(np.fft.ifft2(onda))
        return (px - px.mean()) / px.std()

    # La aguada: manchas anchas, con el pigmento recogido en sus orillas.
    charco = filtrar(np.exp(-((f / 2.8) ** 2)) * (f > 0))
    orilla = np.exp(-(((charco - 0.35) / 0.07) ** 2)) + np.exp(-(((charco + 0.7) / 0.06) ** 2))
    detalle = filtrar(np.exp(-((f / 26.0) ** 2)) * (f > 4))
    aguada = 0.5 + 0.13 * charco + 0.05 * np.sign(charco - 0.35) + 0.09 * orilla
    aguada += 0.035 * detalle
    # El grano: el diente del papel, fino, sin punto suelto que titile.
    grano = 0.5 + 0.17 * filtrar(f * np.exp(-((f / 70.0) ** 2)))
    # El trazo: rayas de lápiz en diagonal, a ratos.
    a_lo_largo, a_lo_ancho = (fx - fy) / 2**0.5, (fx + fy) / 2**0.5
    raya = filtrar(np.exp(-((a_lo_largo / 4.5) ** 2) - ((a_lo_ancho / 60.0) ** 2)) * (f > 14))
    donde = np.clip(0.5 + 0.7 * filtrar(np.exp(-((f / 4.0) ** 2)) * (f > 0)), 0, 1)
    trazo = np.clip((raya - 0.75) * 0.8, 0, 1) * donde
    px = np.dstack([aguada, grano, trazo]) * 255
    # A pasos de cuatro: no se nota y el archivo queda en la mitad.
    guardar(np.round(px / 4) * 4, ruta)


if __name__ == "__main__":
    destino = sys.argv[1]
    os.makedirs(destino, exist_ok=True)
    pared(os.path.join(destino, "pared.png"))
    llanura(os.path.join(destino, "llanura.png"))
    brillo(os.path.join(destino, "brillo.png"))
    papel(os.path.join(destino, "papel.png"))
