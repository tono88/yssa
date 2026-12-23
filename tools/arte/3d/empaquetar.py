"""Recorta las tiras de reposo al recuadro común de todas las animaciones de una vista y las lleva a
tamaño de juego (el personaje mide ALTO px), para no inflar la build web. Reescribe reposo.ron con
ancho, alto y ancla (pies, en px desde arriba a la izquierda)."""
import sys, os, re
from PIL import Image
ALTO = 256
def empaquetar(d, ref_alto_m=1.75, px_m=900 / 2.3):
    ron = open(os.path.join(d, 'reposo.ron')).read()
    anims = re.findall(r'Anim\(nombre: "(\w+)", vista: "(\w+)", archivo: "([\w.]+)", fotogramas: (\d+), ancho: (\d+), alto: (\d+)', ron)
    for vista in {a[1] for a in anims}:
        tiras = [(a, Image.open(os.path.join(d, a[2]))) for a in anims if a[1] == vista]
        bb = None
        for a, t in tiras:
            n = int(a[3]); w = t.width // n
            for k in range(n):
                b = t.crop((k * w, 0, (k + 1) * w, t.height)).getbbox()
                if b: bb = b if bb is None else (min(bb[0], b[0]), min(bb[1], b[1]), max(bb[2], b[2]), max(bb[3], b[3]))
        bb = (bb[0] - 8, bb[1] - 8, bb[2] + 8, bb[3] + 8)
        f = ALTO / (ref_alto_m * px_m)
        for a, t in tiras:
            n = int(a[3]); w = t.width // n
            fr = [t.crop((k * w + bb[0], bb[1], k * w + bb[2], bb[3])) for k in range(n)]
            W, H = round(fr[0].width * f), round(fr[0].height * f)
            out = Image.new('RGBA', (W * n, H))
            for k, im in enumerate(fr): out.paste(im.resize((W, H), Image.LANCZOS), (k * W, 0))
            out.save(os.path.join(d, a[2]))
            # pie: base del recuadro de contenido del primer fotograma, centrado
            cb = out.crop((0, 0, W, H)).getbbox()
            ancla = (W // 2, cb[3] - 4 if cb else H - 4)
            ron = ron.replace(f'archivo: "{a[2]}", fotogramas: {a[3]}, ancho: {a[4]}, alto: {a[5]}',
                              f'archivo: "{a[2]}", fotogramas: {a[3]}, ancho: {W}, alto: {H}, ancla: ({ancla[0]}, {ancla[1]})')
    ron = ron.replace('Tiras horizontales de fotogramas de 600x900 con alfa;\n// pie en (300, 860) en perfil.',
                      f'Tiras horizontales de fotogramas con alfa;\n// el personaje mide {ALTO} px; ancla = pies, en px desde arriba a la izquierda del fotograma.')
    open(os.path.join(d, 'reposo.ron'), 'w').write(ron)
if __name__ == '__main__':
    empaquetar(sys.argv[1])
