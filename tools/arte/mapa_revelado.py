"""Mapa que se revela (#69): lo explorado en aguada con el pigmento acumulado en la orilla, a lápiz lo que viene,
y lo demás papel en blanco.
Saca dos capas para el juego, del mismo tamaño que bevy/fondo.png, y láminas de muestra:
  bevy/lapiz.png   el mapa entero a lápiz (grafito sepia sobre transparente): va bajo el fondo
  bevy/papel.png   el papel en blanco, opaco: va debajo de todo
  revelado_<n>.png muestras con las zonas que se pasen
En el juego: papel abajo, lápiz encima con alfa = máscara de «cerca de lo explorado», y fondo arriba con alfa =
máscara de «explorado». Las dos máscaras salen de zonas.png (un color por zona) dilatadas con borde irregular;
mascara() hace exactamente eso y sirve de referencia.
Uso: python3 mapa_revelado.py <carpeta_mapa> <salida> [zona,zona,... ...]
"""
import sys, os, re
import numpy as np
from PIL import Image, ImageFilter

src, out = sys.argv[1], sys.argv[2]; os.makedirs(out, exist_ok=True)
fondo = Image.open(os.path.join(src, 'bevy', 'fondo.png')).convert('RGB')
W, H = fondo.size
zonas_png = np.asarray(Image.open(os.path.join(src, 'zonas.png')).convert('RGB'))
ron = open(os.path.join(src, 'zonas.ron')).read()
COLOR = {}
for m in re.finditer(r'id: "([a-z_]+)"[^\n]*?color: \((\d+), (\d+), (\d+)\)', ron):
    COLOR[m.group(1)] = tuple(int(m.group(k)) for k in (2, 3, 4))
PAPEL = np.array([246, 239, 226], np.float32)
rng = np.random.default_rng(5)


def ruido(escala):
    r = rng.random((H // escala + 2, W // escala + 2)).astype(np.float32)
    return np.asarray(Image.fromarray((r * 255).astype(np.uint8)).resize((W, H), Image.BICUBIC), np.float32) / 255


N = 0.6 * ruido(64) + 0.4 * ruido(16)


def dist_desde(mask):
    """distancia aproximada en px a la máscara (desenfoques sucesivos de una imagen reducida)"""
    k = 8; sm = Image.fromarray((mask * 255).astype(np.uint8)).resize((W // k, H // k), Image.BILINEAR)
    a = np.asarray(sm, np.float32) / 255; d = np.where(a > 0.5, 0, 9999).astype(np.float32)
    from scipy.ndimage import distance_transform_edt
    d = distance_transform_edt(a <= 0.5) * k
    return np.asarray(Image.fromarray(d).resize((W, H), Image.BILINEAR))


def mascara(ids, crece=90, lapiz=260):
    m = np.zeros((H, W), bool)
    for z in ids:
        c = COLOR[z]; m |= np.all(zonas_png == c, axis=2)
    d = dist_desde(m) + (N - 0.5) * 120
    explorado = np.clip((crece - d) / 25, 0, 1)
    cerca = np.clip((crece + lapiz - d) / 80, 0, 1) * (1 - explorado)
    orilla = np.clip(1 - np.abs(d - crece) / 14, 0, 1) * explorado.clip(0.2, 1)
    return explorado, cerca, orilla


def capa_lapiz():
    g = fondo.convert('L').filter(ImageFilter.FIND_EDGES).filter(ImageFilter.GaussianBlur(0.8))
    e = np.asarray(g, np.float32) / 255
    e = np.clip((e - 0.05) * 4, 0, 1) * (0.55 + 0.45 * ruido(6))
    sombra = 1 - np.asarray(fondo.convert('L'), np.float32) / 255
    a = np.clip(e * 0.9 + sombra * 0.18, 0, 0.85)
    rgba = np.zeros((H, W, 4), np.uint8); rgba[..., :3] = (92, 78, 66); rgba[..., 3] = (a * 255).astype(np.uint8)
    return rgba


lap = capa_lapiz()
os.makedirs(os.path.join(out, 'bevy'), exist_ok=True)
Image.fromarray(lap).save(os.path.join(out, 'bevy', 'lapiz.png'))
pap = np.ones((H, W, 3), np.float32) * PAPEL * (0.97 + 0.03 * N[..., None])
Image.fromarray(pap.astype(np.uint8)).save(os.path.join(out, 'bevy', 'papel.png'))

F = np.asarray(fondo, np.float32)
for n, grupo in enumerate(sys.argv[3:], 1):
    ids = [z for z in grupo.split(',') if z]
    ex, ce, ori = mascara(ids)
    img = pap.copy()
    la = lap[..., 3:4].astype(np.float32) / 255 * ce[..., None]
    img = img * (1 - la) + np.array([92, 78, 66], np.float32) * la
    img = img * (1 - ex[..., None]) + F * ex[..., None]
    img = img * (1 - 0.35 * ori[..., None]) + np.array([120, 92, 70], np.float32) * 0.35 * ori[..., None]   # pigmento en la orilla
    Image.fromarray(img.clip(0, 255).astype(np.uint8)).save(os.path.join(out, f'revelado_{n}.png'))
    print('muestra', n, len(ids), 'zonas', flush=True)
