"""Los planos de delante y de detrás del mapa: lo que da hondura al andar.

Saca en assets/arte/valle/planos/:
- primer_plano.png: cuatro matas desenfocadas (celdas de 256x256), para el
  plano más cercano al ojo; salen de las de vegetacion.png.
- claro.png: una mancha suave, para las sombras que cruzan el suelo, las
  motas que flotan a media altura y el polvo de los pasos.
- onda.png: un aro blando, para las ondas del agua.

Uso: python3 tools/arte/planos.py assets/arte/valle
"""
import os, sys
import numpy as np
from PIL import Image, ImageFilter

CELDA = (96, 128)
# Las celdas de vegetacion.png que se usan: helecho, arbusto, juncos, hierba.
MATAS = [4, 8, 3, 2]
LADO = 256


def main(valle):
    hoja = Image.open(os.path.join(valle, "vegetacion", "vegetacion.png")).convert("RGBA")
    salida = os.path.join(valle, "planos")
    os.makedirs(salida, exist_ok=True)
    plano = Image.new("RGBA", (LADO * len(MATAS), LADO), (0, 0, 0, 0))
    for n, i in enumerate(MATAS):
        x, y = (i % 6) * CELDA[0], (i // 6) * CELDA[1]
        mata = hoja.crop((x, y, x + CELDA[0], y + CELDA[1])).resize((168, 224), Image.LANCZOS)
        celda = Image.new("RGBA", (LADO, LADO), (0, 0, 0, 0))
        celda.alpha_composite(mata, ((LADO - 168) // 2, LADO - 224 - 8))
        # Fuera de foco y más oscura y fría: está muy cerca del ojo y a contraluz.
        celda = celda.filter(ImageFilter.GaussianBlur(5.5))
        a = np.array(celda).astype(np.float32)
        gris = a[..., :3].mean(axis=2, keepdims=True)
        a[..., :3] = (a[..., :3] * 0.55 + gris * 0.45) * np.array([0.62, 0.74, 0.7])
        a[..., 3] *= 0.86
        plano.alpha_composite(Image.fromarray(a.clip(0, 255).astype(np.uint8)), (n * LADO, 0))
    plano.save(os.path.join(salida, "primer_plano.png"))
    # El claro: blanco, con el alfa cayendo suave hacia el borde.
    n = 128
    yy, xx = np.mgrid[0:n, 0:n]
    r = np.hypot(xx - n / 2 + 0.5, yy - n / 2 + 0.5) / (n / 2)
    alfa = np.clip(1 - r, 0, 1) ** 1.8
    claro = np.zeros((n, n, 4), np.uint8)
    claro[..., :3] = 255
    claro[..., 3] = (alfa * 255).astype(np.uint8)
    Image.fromarray(claro).save(os.path.join(salida, "claro.png"))
    # La onda: un aro fino y blando, para el agua del pozo y del remolino.
    aro = np.exp(-(((r - 0.82) / 0.07) ** 2))
    onda = np.zeros((n, n, 4), np.uint8)
    onda[..., :3] = 255
    onda[..., 3] = (aro * 255).astype(np.uint8)
    Image.fromarray(onda).save(os.path.join(salida, "onda.png"))
    print("primer_plano.png", plano.size, "claro.png y onda.png", (n, n))


if __name__ == "__main__":
    main(sys.argv[1])
