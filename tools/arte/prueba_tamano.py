"""Prueba de halos y salpicaduras a tamano de juego (pedido del tester 2): compone las capas de la hoja
con y sin halos/salpicaduras y reduce cada personaje a 128 y 64 px de alto."""
import sys, os, zipfile, io
import numpy as np
from PIL import Image, ImageDraw, ImageFont
ora, out = sys.argv[1], sys.argv[2]
z = zipfile.ZipFile(ora)
import re
stack = z.read('stack.xml').decode()
layers = re.findall(r'name="([^"]+)" src="([^"]+)"[^>]*composite-op="([^"]+)"', stack)[::-1]
def load(src): return np.asarray(Image.open(io.BytesIO(z.read(src))).convert('RGBA'), np.float32) / 255
def compose(skip=()):
    comp = None
    for name, src, op in layers:
        a = load(src)
        if comp is None: comp = a[..., :3].copy(); continue
        if name in skip: continue
        rgb, al = a[..., :3], a[..., 3:4]
        comp = comp * (1 - al) + (comp * rgb if op == 'svg:multiply' else rgb) * al
    return Image.fromarray((np.clip(comp, 0, 1) * 255).astype(np.uint8))
con = compose(skip=('texto',)); sin = compose(skip=('texto', 'halos', 'salpicaduras'))
W = con.width; MX = 50; COLW = (W - 2 * MX) // 6
F = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf', 18)
sheet = Image.new('RGB', (6 * 150 + 40, 2 * (128 + 64) + 140), (250, 248, 242)); d = ImageDraw.Draw(sheet)
d.text((20, 8), 'Arriba: con halos y salpicaduras · abajo: sin ellos · 128 px y 64 px de alto', font=F, fill=(84, 52, 34))
for row, im in enumerate((con, sin)):
    for i in range(6):
        crop = im.crop((MX + COLW * i, 120, MX + COLW * (i + 1), 960))
        for k, h in enumerate((128, 64)):
            w = int(crop.width * h / crop.height)
            sm = crop.resize((w, h), Image.LANCZOS)
            sheet.paste(sm, (20 + i * 150 + (150 - w) // 2 if k == 0 else 20 + i * 150 + (150 - w) // 2, 40 + row * 210 + (0 if k == 0 else 136)))
sheet.save(out)
big = sheet.resize((sheet.width * 2, sheet.height * 2), Image.NEAREST); big.save(out.replace('.png', '_x2.png'))
