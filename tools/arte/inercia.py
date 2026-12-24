"""Los dibujos de la inercia: lo que en cada círculo no reconoce al narrador.

Saca en assets/arte/inercia/:
- hoja_1.png … hoja_6.png: el papel redondo donde ocurre cada roce, con la
  aguada de su círculo y, muy tenue, lo que se ve de él.
- mancha.png: una pincelada redonda de borde rasgado (polvo, aros, ondas).
- tela.png: un trozo de manga, con sus pliegues; se estira a lo largo.
- raya.png: el enjambre que pasa, a trazos.
- orilla.png: la penumbra que se cierra por los bordes de la pantalla.

Todo en blanco o en su color, para teñirlo en el juego (`inercia.rs`).

Uso: python3 tools/arte/inercia.py
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

SALIDA = Path(__file__).resolve().parents[2] / "assets" / "arte" / "inercia"
LADO = 768
AZAR = np.random.default_rng(406)


def nubes(n, celda, semilla):
    """Ruido suave de 0 a 1, de manchas de unos `celda` px."""
    g = np.random.default_rng(semilla)
    s = np.zeros((n, n), np.float32)
    peso = 0.0
    for k, w in ((1, 1.0), (2, 0.5), (4, 0.27), (9, 0.14)):
        m = max(2, int(n / celda * k))
        capa = Image.fromarray((g.random((m, m)) * 255).astype(np.uint8))
        s += w * np.asarray(capa.resize((n, n), Image.BICUBIC), np.float32) / 255
        peso += w
    s /= peso
    return (s - s.min()) / (s.max() - s.min())


def radio(n):
    y, x = np.mgrid[0:n, 0:n].astype(np.float32)
    x, y = (x - n / 2 + 0.5) / (n / 2), (y - n / 2 + 0.5) / (n / 2)
    return np.hypot(x, y), np.arctan2(y, x)


def lamina(dibujar, grueso=1.4):
    """Un dibujo a línea, blando, como lápiz muy aguado (0 a 1)."""
    im = Image.new("L", (LADO * 2, LADO * 2), 0)
    dibujar(ImageDraw.Draw(im), LADO)
    im = im.resize((LADO, LADO), Image.LANCZOS).filter(ImageFilter.GaussianBlur(grueso))
    return np.asarray(im, np.float32) / 255


def esferas(d, c):
    for i in range(60):
        a = i * np.pi / 30
        r1 = 0.84 if i % 5 == 0 else 0.89
        d.line([(c + c * r1 * np.cos(a), c + c * r1 * np.sin(a)),
                (c + c * 0.93 * np.cos(a), c + c * 0.93 * np.sin(a))], fill=255, width=7 if i % 5 == 0 else 3)
    for a, l in ((-1.9, 0.5), (-0.35, 0.72)):
        d.line([(c, c), (c + c * l * np.cos(a), c + c * l * np.sin(a))], fill=200, width=8)


def curvas(d, c):
    for k in range(-7, 8):
        xs = np.linspace(0, 2 * c, 160)
        ys = c + k * c * 0.14 + 34 * np.sin(xs / c * 4.2 + k * 0.7) * (1 + 0.5 * np.sin(k))
        d.line(list(zip(xs, ys)), fill=190, width=4)


def ventanas(d, c):
    g = np.random.default_rng(3)
    for _ in range(90):
        x, y = g.random(2) * 2 * c
        l = 10 + 26 * g.random()
        d.rectangle([x, y, x + l, y + l * 1.3], outline=210, width=4)


def vetas(d, c):
    for k in range(26):
        y0 = k * 2 * c / 25
        xs = np.linspace(0, 2 * c, 160)
        ys = y0 + 26 * np.sin(xs / c * 1.6 + k * 0.35) + 9 * np.sin(xs / c * 5 + k)
        d.line(list(zip(xs, ys)), fill=200, width=3 + k % 3)


def aros(d, c):
    for i, r in enumerate((0.13, 0.27, 0.42, 0.59, 0.78, 0.99)):
        dx = 10 * np.sin(i * 2.1)
        d.ellipse([c + dx - c * r, c - c * r, c + dx + c * r, c + c * r], outline=215, width=5)


def losas(d, c):
    for i in range(-6, 7):
        d.line([(c + i * c * 0.24, 0), (c + i * c * 0.24, 2 * c)], fill=170, width=4)
        d.line([(0, c + i * c * 0.24), (2 * c, c + i * c * 0.24)], fill=170, width=4)
    d.arc([c * 0.1, c * 0.1, c * 1.9, c * 1.9], 200, 520, fill=255, width=16)


# Papel claro, aguada y tinta de cada círculo.
HOJAS = {
    1: ((244, 236, 214), (196, 170, 120), (110, 84, 60), esferas),
    2: ((236, 238, 230), (120, 158, 168), (62, 92, 104), curvas),
    3: ((226, 230, 222), (112, 128, 128), (70, 80, 92), ventanas),
    4: ((242, 226, 202), (190, 134, 92), (120, 78, 52), vetas),
    5: ((240, 238, 218), (128, 160, 104), (74, 96, 66), aros),
    6: ((240, 232, 226), (176, 128, 134), (112, 74, 78), losas),
}


def hoja(n):
    papel, agua, tinta, dibujo = HOJAS[n]
    r, a = radio(LADO)
    grande, fino = nubes(LADO, 260, n), nubes(LADO, 22, n + 40)
    grano = np.random.default_rng(n + 80).normal(0, 1, (LADO, LADO)).astype(np.float32)
    borde = 0.955 + 0.03 * (fino - 0.5) + 0.012 * np.sin(a * 5 + n)
    dentro = np.clip((borde - r) / 0.012, 0, 1)
    # La aguada se junta en charcos y, como el agua al secarse, en la orilla.
    fuerza = 0.10 + 0.34 * np.clip(grande - 0.35, 0, 1) + 0.12 * fino
    fuerza += 0.42 * np.exp(-(((borde - r) / 0.03) ** 2)) + 0.22 * np.clip(r - 0.62, 0, 1)
    fuerza = np.clip(fuerza, 0, 0.85)[..., None]
    color = np.array(papel, np.float32) * (1 - fuerza) + np.array(agua, np.float32) * fuerza
    linea = (lamina(dibujo) * (0.16 + 0.16 * fino) * np.clip(1.15 - r, 0, 1))[..., None]
    color = color * (1 - linea) + np.array(tinta, np.float32) * linea
    color += grano[..., None] * 2.2
    im = np.dstack([color.clip(0, 255), dentro * 250]).astype(np.uint8)
    # Un color por canal basta: 192 tonos pesan la tercera parte.
    Image.fromarray(im).quantize(192, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.FLOYDSTEINBERG).save(
        SALIDA / f"hoja_{n}.png")


def mancha():
    n = 128
    r, a = radio(n)
    v = nubes(n, 40, 7)
    borde = 0.74 + 0.2 * (v - 0.5) + 0.05 * np.sin(a * 3 + 1) + 0.025 * np.sin(a * 5)
    alfa = np.clip((borde - r) / 0.09, 0, 1) * (0.62 + 0.3 * nubes(n, 26, 9))
    alfa += 0.34 * np.exp(-(((borde - r - 0.05) / 0.05) ** 2))
    guardar("mancha", np.full((n, n, 3), 255.0), alfa)


def tela():
    ancho, alto = 384, 256
    x = np.linspace(0, 1, ancho, dtype=np.float32)[None, :]
    y = np.linspace(-1, 1, alto, dtype=np.float32)[:, None]
    v = np.asarray(Image.fromarray((nubes(384, 90, 21) * 255).astype(np.uint8)).resize((ancho, alto)), np.float32) / 255
    pliegue = 0.5 + 0.5 * np.sin(2 * np.pi * (x * 4 + 0.09 * np.sin(y * 3)) + 1.4 * v)
    luz = 0.60 + 0.34 * pliegue + 0.10 * (v - 0.5)
    # La trama del tejido, apenas.
    trama = np.sin(np.arange(ancho) * 1.9)[None, :] * np.sin(np.arange(alto) * 1.9)[:, None]
    luz += 0.022 * trama
    puntas = np.minimum(x, 1 - x) / 0.035 + 0.7 * (v - 0.4)
    lados = (0.9 + 0.08 * (v - 0.5) - np.abs(y)) / 0.07
    alfa = np.clip(np.minimum(puntas, lados), 0, 1)
    # El dobladillo.
    luz -= 0.16 * np.exp(-(((np.abs(y) - 0.74) / 0.03) ** 2))
    guardar("tela", np.repeat((luz.clip(0, 1) * 255)[..., None], 3, 2), alfa)


def raya():
    ancho, alto = 512, 64
    im = Image.new("L", (ancho * 2, alto * 2), 0)
    d = ImageDraw.Draw(im)
    g = np.random.default_rng(31)
    for _ in range(150):
        x, l = g.random() * ancho * 2, 14 + 80 * g.random() ** 2
        y = alto + g.normal() * alto * 0.36
        d.line([(x, y), (x + l, y + g.normal() * 3)], fill=int(90 + 165 * g.random()), width=int(3 + 6 * g.random()))
    alfa = np.asarray(im.resize((ancho, alto), Image.LANCZOS).filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255
    guardar("raya", np.full((alto, ancho, 3), 255.0), alfa)


def orilla():
    n = 256
    y, x = np.mgrid[0:n, 0:n].astype(np.float32) / (n - 1) * 2 - 1
    lejos = (np.abs(x) ** 3 + np.abs(y) ** 3) ** (1 / 3)
    alfa = np.clip((lejos - 0.62 + 0.16 * (nubes(n, 70, 5) - 0.5)) / 0.5, 0, 1) ** 1.5
    guardar("orilla", np.full((n, n, 3), 255.0), alfa)


def guardar(nombre, color, alfa):
    im = np.dstack([color, alfa.clip(0, 1) * 255]).astype(np.uint8)
    Image.fromarray(im).save(SALIDA / f"{nombre}.png")


if __name__ == "__main__":
    SALIDA.mkdir(parents=True, exist_ok=True)
    for n in HOJAS:
        hoja(n)
    mancha()
    tela()
    raya()
    orilla()
