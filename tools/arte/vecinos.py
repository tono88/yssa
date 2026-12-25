#!/usr/bin/env python3
"""Los vecinos de los barrios: la gente con nombre que no sale en los libros y
que vive en las casas de alrededor (Ana, 2026-12-25). Catorce figuras a crayón.

Es el mismo modelo del elenco (rama `arte/guia-estilo-acuarela`), vestido con
lo que sabe poner `gente_de_despues.py`. Cada uno tiene una silueta que se
reconoce de lejos: la flauta de Nils, el saco de Otto, el pañuelo de Dagna.

  <id>_andar_160x240.png  9 columnas (de pie y ocho tiempos) x 5 filas, como
                          las hojas del elenco, a celda algo menor
  retrato_<id>_web.png    4 x 2 celdas de 256x320: respirar y mirar a un lado

Uso: python3 tools/arte/vecinos.py <tools/arte/3d> <cuadros> [id ...]
     python3 tools/arte/vecinos.py --retratos <tools/arte/3d> <cuadros> [id ...]
     python3 tools/arte/vecinos.py --montar <cuadros> assets/arte
Las dos primeras hacen falta `bpy`; se cortan y siguen donde iban.
"""
import math
import os
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gente_de_despues as G  # noqa: E402

CELDA = (160, 240)
RETRATO = (256, 320)
VECINOS = {
    # --- barrio de la luz ---
    # La señora de la esquina: menuda, pelo blanco recogido, chal mostaza y falda larga granate.
    "tilda": dict(altura=1.5, ancho=1.0, cadera=1.14, hombro=0.9, cabeza=1.06, ropa="#e9d9bd", pant="#8f4a52", falda="#8f4a52",
                  falda_hasta=0.2, chal="#d9a441", piel="#e6b998", pelo="#efebe4", estilo="recogido", mono=True, mayor=1.0,
                  encorvada=0.06, mandibula=0.3, semilla=701),
    # El de la flauta: joven larguirucho, pelo negro revuelto, jersey azul noche.
    "nils": dict(altura=1.82, ancho=0.84, hombro=0.92, ropa="#35507c", pant="#a08a6a", piel="#e9c3a2", pelo="#241a15",
                 revuelto=True, flauta="#c79a56", largo_cara=1.07, ancho_cara=0.92, ojos=1.08, semilla=703),
    # La que cuenta la semilla: alta, morena, delantal crudo sobre vestido verde hoja.
    "signe": dict(altura=1.74, ancho=0.98, cadera=1.08, ropa="#5d8a52", pant="#5d8a52", falda="#5d8a52", falda_hasta=0.26,
                  delantal="#eadfc6", piel="#8a5a3e", pelo="#1f1612", estilo="recogido", mono=True, pestanas=True, semilla=705),
    # El que cuida las canaletas: bajo, bigote cano, chaleco azul de agua y cinturón de llaves.
    "ciro": dict(altura=1.6, ancho=1.1, cadera=1.04, ropa="#dfe5dc", pant="#4d6470", chaleco="#4f93a5", cinturon="#6a4a34",
                 piel="#d9a47e", pelo="#a9a39b", bigote="#a9a39b", calvo=True, mayor=0.6, semilla=707),
    # --- poniente ---
    # Recolector de sedimento: fuerte, barba castaña, saco al hombro, camisa teja.
    "otto": dict(altura=1.78, ancho=1.18, hombro=1.14, ropa="#b0603e", pant="#54503f", piel="#c98e68", pelo="#5a3a22",
                 barba="#5a3a22", saco="#8f867a", mandibula=0.44, semilla=709),
    # La del vivero: pelo rojizo suelto, sombrero de paja, peto verde agua.
    "alma": dict(altura=1.64, ancho=0.96, cadera=1.06, ropa="#f0e2c2", pant="#6fae9c", falda="#6fae9c", falda_hasta=0.42,
                 delantal="#8fc2ae", sombrero="#e0c072", piel="#efc6a6", pelo="#b0592e", estilo="largo", lados=True,
                 pestanas=True, ojo="#4a6a5a", semilla=711),
    # --- las grietas ---
    # El abuelo que dice que subió: largo, encorvado, barba blanca, abrigo gris azul.
    "lasse": dict(altura=1.8, ancho=0.9, ropa="#6c7f92", pant="#4e4a48", falda="#6c7f92", falda_hasta=0.46, piel="#ddb091",
                  pelo="#f0eee8", barba="#f0eee8", mayor=1.0, encorvada=0.055, cuerda_hombro=True, semilla=713),
    # Su nieto: niño pecoso de pelo claro, chaqueta amarilla demasiado grande.
    "rufo": dict(altura=1.14, ancho=0.86, hombro=0.94, cabeza=1.08, ropa="#e2b33c", pant="#5f6f8a", piel="#f0caa8",
                 pelo="#c98a4a", revuelto=True, nino=True, mandibula=0.16, nariz=0.62, ojos=1.3, ancho_cara=1.1,
                 largo_cara=0.9, semilla=715),
    # La que pinta las líneas: corpulenta, pañuelo rojo, mono manchado de blanco.
    "dagna": dict(altura=1.7, ancho=1.1, cadera=1.08, hombro=1.06, ropa="#d8d2c4", pant="#d8d2c4", panuelo="#c4483c",
                  cinta="#c4483c", piel="#b07a58", pelo="#33241b", mayor=0.3, mandibula=0.38, semilla=717),
    # Una niña de la grieta: dos moños, vestido turquesa corto y bufanda blanca.
    "runa": dict(altura=1.2, ancho=0.82, hombro=0.88, cabeza=1.06, ropa="#3fa3a0", falda="#3fa3a0", falda_hasta=0.6,
                 pant="#8a5a3e", piel="#8a5a3e", pelo="#17110e", dos_monos=True, bufanda="#efe8da", nino=True,
                 pestanas=True, mandibula=0.16, nariz=0.62, ojos=1.3, ancho_cara=1.08, largo_cara=0.92, zap="#c4483c",
                 semilla=719),
    # --- el sur ---
    # El que volvió de las minas: ancho, moreno de polvo, chaqueta ocre oscura y mochila.
    "hugo": dict(altura=1.76, ancho=1.12, hombro=1.14, ropa="#8c6a3a", pant="#4a4238", mochila="#5f6b52", piel="#a8714f",
                 pelo="#2a1e18", barba="#2a1e18", mandibula=0.46, semilla=721),
    # Su mujer, tejedora: melena media castaña, blusa rosa viejo, falda de lana gris y bufanda de rayas.
    "marit": dict(altura=1.66, ancho=0.92, cadera=1.06, ropa="#c98591", pant="#77727c", falda="#77727c", falda_hasta=0.24,
                  bufanda="#efe0b8", piel="#e4b592", pelo="#6b4328", estilo="medio", lados=True, pestanas=True, semilla=723),
    # --- norte del lindero ---
    # El del cuaderno: viejo agricultor, sombrero, camisa a cuadros verde y manos quietas.
    "anselmo": dict(altura=1.68, ancho=1.0, ropa="#7d8f58", pant="#6a5a48", sombrero="#a88752", piel="#d3a27e",
                    pelo="#ecebe6", bigote="#ecebe6", mayor=1.0, encorvada=0.05, semilla=725),
    # Su nieta: trece años, trenza oscura, vestido malva y mochila de libros.
    "frida": dict(altura=1.4, ancho=0.82, hombro=0.88, cabeza=1.04, ropa="#9a7bb8", pant="#4f5a6a", falda="#9a7bb8",
                  falda_hasta=0.44, mochila="#c98a4a", piel="#ecc2a0", pelo="#3d2b1d", estilo="largo", lados=True, nino=True,
                  pestanas=True, mandibula=0.2, nariz=0.72, ojos=1.18, semilla=727),
}
G.GENTE = VECINOS
G.TOCAN = []
G.LIENZO = (400, 600)      # sus hojas van a menos tamaño: no hace falta más
# Mirar a un lado y volver: (cabeceo, giro, subida) de la cabeza.
MIRAR = [(0.0, 0.0, 0.0), (0.03, 0.22, 0.0), (0.05, 0.42, 0.0), (0.02, 0.2, 0.0)]


def retratar(taller, cuadros, ids):
    sys.path.insert(0, taller)
    os.environ["YSSA_IDS"] = "1"
    import bpy
    import anim
    import lib3d as L
    from crayon import crayon_capa

    PJ = anim.PJ
    respira = anim.respirar()[::2]
    for pid in ids:
        p = PJ.ELENCO[pid] = {**G.COMUN, **VECINOS[pid]}
        gestos = [(0, k, dict(fr["nodos"]), fr.get("cabeza", (0, 0, 0))) for k, fr in enumerate(respira[:4])]
        gestos += [(1, k, {}, cabeza) for k, cabeza in enumerate(MIRAR)]
        for fila, k, nodos, cabeza in gestos:
            ruta = f"{cuadros}/{pid}_retrato_{fila}_{k}.png"
            if os.path.exists(ruta):
                continue
            L.escena(512, 640, linea=0)
            bpy.context.scene.render.film_transparent = True
            PJ.POSE, PJ.CABEZA, PJ.EXTRA = nodos, cabeza, {}
            raiz = PJ.personaje(pid)
            G.vestir(PJ, L, pid, raiz, p, None)
            z = p["altura"] * 0.94 - p.get("encorvada", 0) * 0.6
            L.sol((-0.45, 0.6, -0.75), 3.2)
            L.relleno(0.5)
            a = math.radians(18)
            L.camara((4 * math.sin(a), -4 * math.cos(a), z - 0.08), (0, 0, z - 0.12), orto=0.6)
            crudo = f"{cuadros}/crudo_retrato_{pid}.png"
            L.render(crudo)
            crayon_capa(crudo, ruta, semilla=70 + k % 2, ids_src=crudo[:-4] + "_ids.png")


def montar(cuadros, arte, *ids):
    def hoja(nombres, columnas, celda, ruta):
        filas = len(nombres) // columnas
        lienzo = Image.new("RGBA", (celda[0] * columnas, celda[1] * filas))
        for i, nombre in enumerate(nombres):
            im = Image.open(f"{cuadros}/{nombre}.png").convert("RGBA").resize(celda, Image.LANCZOS)
            lienzo.paste(im, (i % columnas * celda[0], i // columnas * celda[1]))
        ruta.parent.mkdir(parents=True, exist_ok=True)
        lienzo.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(ruta)

    for pid in ids or VECINOS:
        hoja([f"{pid}_{v}_{c}" for v, _ in G.VISTAS for c in range(G.COLUMNAS)], G.COLUMNAS, CELDA,
             Path(arte) / f"valle/elenco_perfil/{pid}/{pid}_andar_{CELDA[0]}x{CELDA[1]}.png")
        hoja([f"{pid}_retrato_{f}_{k}" for f in range(2) for k in range(4)], 4, RETRATO,
             Path(arte) / f"retratos/retrato_{pid}_web.png")


if __name__ == "__main__":
    orden, resto = (sys.argv[1], sys.argv[2:]) if sys.argv[1].startswith("--") else ("--andar", sys.argv[1:])
    if orden == "--montar":
        montar(*resto)
    else:
        taller, cuadros, *ids = resto
        os.makedirs(cuadros, exist_ok=True)
        hacer = retratar if orden == "--retratos" else G.dibujar
        hacer(os.path.abspath(taller), os.path.abspath(cuadros), ids or list(VECINOS))
