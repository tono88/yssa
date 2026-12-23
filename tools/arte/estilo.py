"""Estilo de acuarela del juego (referencia de Ana, 2026-12-07).
Papel blanco con textura, aguadas transparentes con pigmento acumulado en el borde,
halos humedos que sangran en pastel, salpicaduras, goteos y contorno fino sepia.
Lo usan hojas.py (personajes) y acuarela.py (bocetos de circulos)."""
import io, math, zipfile
import numpy as np
from PIL import Image, ImageDraw

SEPIA = '#6e4128'
PASTEL = ['#f6d24a', '#9ed9c8', '#b9a3dc', '#f4a27a', '#8fc7e8', '#f7b6c2', '#c6e07a']
PAPEL = '#fdfbf6'


def hexc(h):
    h = h.lstrip('#'); return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255


def mix(a, b, t):
    c = hexc(a) * (1 - t) + hexc(b) * t
    return '#' + ''.join(f'{int(round(v * 255)):02x}' for v in c)


def box(a, r):
    r = int(r)
    if r < 1: return a
    k = 2 * r + 1
    p = np.pad(a, r, mode='edge')
    c = np.cumsum(p, 0); c = np.vstack([c[k - 1:k], c[k:] - c[:-k]]) / k
    c = np.cumsum(c, 1); c = np.hstack([c[:, k - 1:k], c[:, k:] - c[:, :-k]]) / k
    return c


def blur(a, r):
    if r < 0.6: return a
    for _ in range(2): a = box(a, max(1, int(round(r / 1.6))))
    return a


def smooth(a, lo, hi):
    t = np.clip((a - lo) / (hi - lo), 0, 1); return t * t * (3 - 2 * t)


class Lienzo:
    def __init__(self, W, H, order, blend, seed=0):
        self.W, self.H, self.order, self.blend = W, H, order, blend
        self.L = {n: [np.ones((H, W, 3), np.float32), np.zeros((H, W), np.float32)] for n in order}
        s = seed * 10
        self.N_LOW = self.fbm(s + 1, (160, 64, 24, 8), (0.45, 0.3, 0.17, 0.08))
        self.N_MID = self.fbm(s + 2, (48, 16, 6), (0.5, 0.3, 0.2))
        self.N_B = self.fbm(s + 6, (90, 30, 10), (0.55, 0.3, 0.15))   # flores (backruns)
        self.GRAIN = self.fbm(s + 3, (6, 3, 2), (0.4, 0.35, 0.25))
        self.DX = (self.fbm(s + 4, (40, 14, 5), (0.6, 0.3, 0.1)) - 0.5) * 2
        self.DY = (self.fbm(s + 5, (40, 14, 5), (0.6, 0.3, 0.1)) - 0.5) * 2
        self.rng = np.random.default_rng(seed + 99)

    # --- ruido ---
    def vnoise(self, scale, seed):
        W, H = self.W, self.H
        r = np.random.default_rng(seed)
        g = r.random((H // scale + 3, W // scale + 3)).astype(np.float32)
        im = Image.fromarray((g * 255).astype(np.uint8)).resize(((W // scale + 3) * scale, (H // scale + 3) * scale), Image.BICUBIC)
        return np.asarray(im, np.float32)[:H, :W] / 255.0

    def fbm(self, seed, scales, w):
        return sum(self.vnoise(s, seed + i) * wi for i, (s, wi) in enumerate(zip(scales, w)))

    def patch(self, arr, bb, off=(0, 0)):
        x0, y0, w, h = bb
        if off == (0, 0): return arr[y0:y0 + h, x0:x0 + w]
        ys = (np.arange(y0, y0 + h) + off[1]) % self.H; xs = (np.arange(x0, x0 + w) + off[0]) % self.W
        return arr[np.ix_(ys, xs)]

    # --- capas ---
    def over(self, name, x0, y0, rgb, a):
        h, w = a.shape
        lr, la = self.L[name][0][y0:y0 + h, x0:x0 + w], self.L[name][1][y0:y0 + h, x0:x0 + w]
        oa = a + la * (1 - a)
        rgb = rgb if rgb.ndim == 3 else np.broadcast_to(rgb, (h, w, 3))
        lr[:] = np.where(oa[..., None] > 1e-5, (rgb * a[..., None] + lr * la[..., None] * (1 - a[..., None])) / np.maximum(oa, 1e-5)[..., None], lr)
        la[:] = oa

    def knockout(self, names, x0, y0, a, k=1.0):
        h, w = a.shape
        for n in names:
            self.L[n][1][y0:y0 + h, x0:x0 + w] *= (1 - k * a)

    def bbox(self, pts, pad):
        xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
        x0 = max(0, int(min(xs) - pad)); y0 = max(0, int(min(ys) - pad))
        x1 = min(self.W, int(max(xs) + pad)); y1 = min(self.H, int(max(ys) + pad))
        if x1 - x0 < 2 or y1 - y0 < 2: return None
        return (x0, y0, x1 - x0, y1 - y0)

    # --- mascaras ---
    @staticmethod
    def cap(bb, a, b, r):
        x0, y0, w, h = bb
        yy, xx = np.mgrid[y0:y0 + h, x0:x0 + w].astype(np.float32)
        vx, vy = b[0] - a[0], b[1] - a[1]; ll = vx * vx + vy * vy + 1e-6
        t = np.clip(((xx - a[0]) * vx + (yy - a[1]) * vy) / ll, 0, 1)
        return np.clip(r - np.hypot(xx - (a[0] + t * vx), yy - (a[1] + t * vy)) + 0.5, 0, 1)

    @staticmethod
    def ell(bb, c, rx, ry, rot=0.0):
        x0, y0, w, h = bb
        yy, xx = np.mgrid[y0:y0 + h, x0:x0 + w].astype(np.float32)
        dx, dy = xx - c[0], yy - c[1]
        cr, sr = math.cos(rot), math.sin(rot)
        u, v = dx * cr + dy * sr, -dx * sr + dy * cr
        d = np.sqrt((u / max(rx, 0.5)) ** 2 + (v / max(ry, 0.5)) ** 2)
        return np.clip((1 - d) * min(rx, ry) + 0.5, 0, 1)

    @staticmethod
    def poly(bb, pts):
        x0, y0, w, h = bb
        im = Image.new('L', (w * 2, h * 2), 0)
        ImageDraw.Draw(im).polygon([((x - x0) * 2, (y - y0) * 2) for x, y in pts], fill=255)
        return np.asarray(im.resize((w, h), Image.BILINEAR), np.float32) / 255

    # --- pintura ---
    def wash(self, bb, m, color, opacity=0.6, warp=3.0, soft=1.4, edge=0.8, rim=2.2, gran=0.12, var=0.25,
             reserve=0.0, bloom=0.25, lit=(-0.6, -0.8)):
        """aguada transparente: interior plano con variacion humeda, pigmento acumulado en un borde fino,
        flores (backruns) y blancos de papel reservados del lado de la luz"""
        x0, y0, w, h = bb
        yy, xx = np.mgrid[0:h, 0:w]
        sx = np.clip(xx + (self.patch(self.DX, bb) * warp).astype(int), 0, w - 1)
        sy = np.clip(yy + (self.patch(self.DY, bb) * warp).astype(int), 0, h - 1)
        mw = blur(m[sy, sx], soft)
        inner = blur(mw, rim)
        e = np.clip((mw - inner) * 3.0, 0, 1) * smooth(mw, 0.15, 0.5)
        g = self.patch(self.GRAIN, bb); nl = self.patch(self.N_LOW, bb); nb = self.patch(self.N_B, bb)
        body = 1 - var * 0.9 + var * 1.8 * nl
        fl = smooth(nb, 0.58, 0.64) - smooth(nb, 0.64, 0.75)  # anillo de la flor
        alpha = mw * opacity * body * (1 - gran * 0.5 + gran * g) * (1 - 0.35 * bloom * smooth(nb, 0.64, 0.7))
        alpha = alpha + mw * opacity * bloom * 0.6 * fl + e * edge * 0.55 * mw
        if reserve > 0:  # blanco del papel: manchas del lado de la luz, dentro de la forma
            ys, xs = np.mgrid[0:h, 0:w].astype(np.float32)
            cy_, cx_ = (ys * mw).sum() / (mw.sum() + 1e-3), (xs * mw).sum() / (mw.sum() + 1e-3)
            sz = max(4.0, math.sqrt(mw.sum() + 1) * 0.5)
            side = np.clip(((xs - cx_) * lit[0] + (ys - cy_) * lit[1]) / sz, 0, 1)
            res = smooth(self.patch(self.N_MID, bb), 0.5, 0.58) * side * smooth(inner, 0.6, 0.9)
            alpha = alpha * (1 - reserve * res)
        c = np.asarray(color, np.float32)
        tint = 1 + var * (nl[..., None] - 0.5) * np.array([1.0, 0.7, 1.3])
        rgb = np.clip(c[None, None, :] * tint * (1 - edge * 0.4 * e[..., None]), 0, 1)
        return rgb, np.clip(alpha, 0, 1), mw

    def contour(self, layer, bb, m, color=SEPIA, alpha=0.7, width=1.0, broken=0.15, warp=1.2):
        """contorno fino de tinta sepia, con leve temblor y alguna interrupcion"""
        x0, y0, w, h = bb
        yy, xx = np.mgrid[0:h, 0:w]
        sx = np.clip(xx + (self.patch(self.DX, bb, (37, 11)) * warp).astype(int), 0, w - 1)
        sy = np.clip(yy + (self.patch(self.DY, bb, (37, 11)) * warp).astype(int), 0, h - 1)
        sm = blur(m[sy, sx], 0.9 * width)
        ln = np.clip(4 * sm * (1 - sm), 0, 1) ** (1.6 / width)
        if broken: ln = ln * smooth(self.patch(self.N_MID, bb, (101, 53)), broken + 0.2, broken + 0.3)
        self.over(layer, x0, y0, hexc(color), ln * alpha)

    def halo(self, layer, bb, m, seed, amt=0.45, spread=18, colors=None, inside=0.35):
        """agua de color que se escapa de la forma y sangra en pastel (humedo en humedo)"""
        r = np.random.default_rng(seed)
        colors = colors or list(r.choice(PASTEL, 3, replace=False))
        d = blur(m, spread)
        out = np.clip(d * 2.2 - m * 1.2, 0, 1)
        for i, col in enumerate(colors):
            off = (int(r.integers(0, self.W)), int(r.integers(0, self.H)))
            sel = smooth(self.patch(self.N_B, bb, off), 0.42 + 0.05 * i, 0.55 + 0.05 * i)
            mm = np.clip(out * sel + m * sel * inside, 0, 1)
            rgb, al, _ = self.wash(bb, mm, hexc(col), opacity=amt, warp=8, soft=3, edge=1.0, rim=3, gran=0.08, var=0.15, bloom=0.5)
            self.over(layer, bb[0], bb[1], rgb, al)

    def splat(self, layer, cx, cy, rad, n, seed, colors=None, size=(1.2, 5.0), alpha=0.75):
        """salpicaduras: gotas redondas de tamanos variados alrededor de un punto"""
        r = np.random.default_rng(seed)
        colors = colors or PASTEL
        for _ in range(n):
            a = r.uniform(0, 2 * math.pi); d = rad * math.sqrt(r.uniform(0.15, 1.0))
            px, py = cx + d * math.cos(a), cy + d * math.sin(a) * 0.85
            s = r.uniform(*size) * (1.6 if r.random() < 0.08 else 1.0)
            bb = self.bbox([(px, py)], s + 4)
            if bb is None: continue
            mm = self.ell(bb, (px, py), s, s * r.uniform(0.85, 1.0), r.uniform(0, 3))
            rgb, al, _ = self.wash(bb, mm, hexc(r.choice(colors)), opacity=alpha, warp=0.6, soft=0.6, edge=0.9, rim=1, gran=0.05, var=0.1, bloom=0)
            self.over(layer, bb[0], bb[1], rgb, al)

    def drips(self, layer, pts, seed, colors=None, length=(30, 110), width=(1.6, 3.2), alpha=0.6):
        """goteos: el agua acumulada baja por el papel y termina en una gota"""
        r = np.random.default_rng(seed)
        colors = colors or PASTEL
        for (px, py) in pts:
            ln = r.uniform(*length); wd = r.uniform(*width); col = hexc(r.choice(colors))
            bot = (px + r.uniform(-2, 2), py + ln)
            bb = self.bbox([(px, py), bot], wd * 3 + 6)
            if bb is None: continue
            mm = np.maximum(self.cap(bb, (px, py), bot, wd), self.ell(bb, (bot[0], bot[1] - wd * 0.3), wd * 1.7, wd * 2.0))
            rgb, al, _ = self.wash(bb, mm, col, opacity=alpha, warp=0.8, soft=0.7, edge=1.0, rim=1.2, gran=0.05, var=0.1, bloom=0)
            fade = np.linspace(0.55, 1.0, bb[3])[:, None]
            self.over(layer, bb[0], bb[1], rgb, al * fade)

    def papel(self, name='papel', color=PAPEL):
        emb = self.GRAIN - blur(self.GRAIN, 2)
        p = hexc(color)[None, None, :] * (0.975 + 0.6 * emb[..., None] + 0.02 * self.N_LOW[..., None])
        self.L[name][0][:] = np.clip(p, 0, 1); self.L[name][1][:] = 1

    def margen(self, keep=('papel',), pad=26):
        H, W = self.H, self.W
        yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
        dist = np.minimum(np.minimum(xx, W - 1 - xx), np.minimum(yy, H - 1 - yy))
        sheet = np.clip((dist - pad - 14 * self.N_MID) / 3.0, 0, 1)
        for n in self.order:
            if n not in keep: self.L[n][1] *= sheet

    # --- exportar ---
    def compose(self):
        comp = self.L[self.order[0]][0].copy()
        for n in self.order[1:]:
            rgb, a = self.L[n]
            mode = self.blend.get(n, 'svg:multiply')
            if mode == 'svg:screen': comp = 1 - (1 - comp) * (1 - rgb * a[..., None])
            elif mode == 'svg:multiply': comp = comp * (1 - a[..., None]) + comp * rgb * a[..., None]
            else: comp = comp * (1 - a[..., None]) + rgb * a[..., None]
        return Image.fromarray((np.clip(comp, 0, 1) * 255).astype(np.uint8), 'RGB')

    def layer_png(self, n):
        rgb, a = self.L[n]
        return Image.fromarray((np.dstack([np.clip(rgb, 0, 1), np.clip(a, 0, 1)]) * 255 + 0.5).astype(np.uint8), 'RGBA')

    def export_ora(self, path, name, preview, layer_dir=None):
        pngs = {}
        for i, n in enumerate(self.order):
            p = self.layer_png(n)
            if layer_dir: p.save(f'{layer_dir}/{i:02d}_{n}.png')
            b = io.BytesIO(); p.save(b, 'PNG'); pngs[n] = b.getvalue()
        st = [f'<?xml version="1.0" encoding="UTF-8"?>\n<image version="0.0.3" w="{self.W}" h="{self.H}"><stack name="{name}">']
        for n in reversed(self.order):
            st.append(f'<layer name="{n}" src="data/{n}.png" x="0" y="0" opacity="1.0" visibility="visible" composite-op="{self.blend.get(n, "svg:multiply")}"/>')
        st.append('</stack></image>')
        with zipfile.ZipFile(path, 'w') as z:
            z.writestr(zipfile.ZipInfo('mimetype'), 'image/openraster', compress_type=zipfile.ZIP_STORED)
            z.writestr('stack.xml', '\n'.join(st), compress_type=zipfile.ZIP_DEFLATED)
            for n, data in pngs.items(): z.writestr(f'data/{n}.png', data, compress_type=zipfile.ZIP_DEFLATED)
            b = io.BytesIO(); preview.save(b, 'PNG'); z.writestr('mergedimage.png', b.getvalue())
            t = preview.copy(); t.thumbnail((256, 256)); b = io.BytesIO(); t.save(b, 'PNG'); z.writestr('Thumbnails/thumbnail.png', b.getvalue())
