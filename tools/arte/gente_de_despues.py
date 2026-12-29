"""La gente anónima del Valle de después (círculo 6): ocho figuras a crayón que
solo están en el mercado y en la plaza. No tienen nombre ni se parecen a nadie
de antes: otra ropa (larga, con pañuelos y sombreros), otro pelo, otras tallas.

Salen del mismo modelo que el elenco, el de la rama `arte/guia-estilo-acuarela`
(`tools/arte/3d/personaje3d.py`, `poses.py`, `crayon.py`), para que el trazo sea
el de todos. Hace falta `bpy`.

  <id>_andar_200x300.png  9 columnas (de pie y ocho tiempos) x 5 filas: perfil,
                          frente, espaldas, diagonal de frente y de espaldas
  <id>_toca_200x300.png   4 celdas, solo los dos viejos que tocan en la plaza

Uso: python3 tools/arte/gente_de_despues.py <tools/arte/3d> <cuadros> [id ...]
     python3 tools/arte/gente_de_despues.py --montar <cuadros> <salida>
"""
import math
import os
import sys
from pathlib import Path

from PIL import Image

COLUMNAS = 9
VISTAS = [("perfil", 0), ("frente", 90), ("espaldas", -90), ("diag_frente", 60), ("diag_espaldas", -60)]
TIEMPOS_DE_TOCAR = 4

COMUN = dict(ancho=1.0, cadera=1.0, hombro=1.0, cabeza=1.0, pant="#5a5048", ojo="#3b2a1e", zap="#4e3a2e",
             estilo="corto", mandibula=0.34, nariz=1.0, labio="#b07466", ancho_cara=1.0, largo_cara=1.0,
             pestanas=False, ojos=1.0)

GENTE = {
    # Vende grano: ancha, sombrero de paja, vestido azul verdoso hasta el tobillo.
    "despues_1": dict(altura=1.6, ancho=1.2, cadera=1.14, ropa="#3f9296", pant="#3f9296", falda="#3f9296", falda_hasta=0.16,
                      delantal="#f3ead6", piel="#8e5b3e", pelo="#1e1612", estilo="recogido", sombrero="#e3c67e",
                      pestanas=True, semilla=601),
    # Vende tela: alta y flaca, pañuelo rosa, túnica de rayas claras.
    "despues_2": dict(altura=1.78, ancho=0.86, ropa="#efdfe0", pant="#efdfe0", falda="#efdfe0", falda_hasta=0.2, piel="#6f4630",
                      pelo="#1e1612", panuelo="#d2688c", cinta="#d2688c", pestanas=True, semilla=603),
    # Carga un saco: turbante blanco, túnica añil corta, piernas al aire.
    "despues_3": dict(altura=1.74, ancho=1.08, hombro=1.1, ropa="#4a4f9c", falda="#4a4f9c", falda_hasta=0.56,
                      pant="#a0684a", piel="#a0684a", pelo="#2a1e18", turbante="#f1ead9", saco="#d9c39a", semilla=605),
    # Toca la flauta: viejo largo y encorvado, barba blanca, manto teja.
    "despues_4": dict(altura=1.8, ancho=0.9, cadera=0.98, hombro=0.94, ropa="#b9583f", pant="#b9583f", falda="#b9583f",
                      falda_hasta=0.14, piel="#d9ab8a", pelo="#f0eee8", barba="#f0eee8", mayor=1.0,
                      encorvada=0.05, flauta="#c79a56", semilla=607),
    # Toca el tambor: vieja menuda, melena blanca suelta, capa turquesa.
    "despues_5": dict(altura=1.46, ancho=1.04, cadera=1.1, ropa="#34506e", pant="#34506e", falda="#34506e", falda_hasta=0.18,
                      chal="#5fc0b4", piel="#b98058", pelo="#f0eee8", estilo="largo", mayor=1.0,
                      tambor="#a4553c", semilla=609),
    # Una niña con dos moños y vestido magenta.
    "despues_6": dict(altura=1.12, ancho=0.82, hombro=0.88, cabeza=1.08, ropa="#c2477f", falda="#c2477f",
                      falda_hasta=0.62, pant="#7a4e36", piel="#7a4e36", pelo="#17110e", mandibula=0.16,
                      nariz=0.62, ojos=1.3, ancho_cara=1.1, largo_cara=0.9, nino=True, dos_monos=True,
                      zap="#e6c14f", semilla=611),
    # Pasea: joven, melena negra hasta la espalda, túnica verde agua.
    "despues_7": dict(altura=1.7, ancho=0.88, ropa="#a7dcc0", pant="#a7dcc0", falda="#a7dcc0", falda_hasta=0.24, cinta="#e08a4a",
                      piel="#e8bd96", pelo="#17110e", estilo="largo", lados=True, pestanas=True, semilla=613),
    # Pasea: hombre bajo y redondo, calvo, bigote cano, chaqueta malva clara y pantalón blanco.
    "despues_8": dict(altura=1.58, ancho=1.26, cadera=1.12, hombro=1.02, ropa="#b6a0cf", pant="#efe8da",
                      piel="#eabf9f", pelo="#a9a39b", calvo=True, bigote="#a9a39b", cinta="#6a4f8a", semilla=615),
}
TOCAN = [q for q, p in GENTE.items() if "flauta" in p or "tambor" in p]


def vestir(PJ, L, pid, raiz, p, tiempo):
    """Lo que el modelo del elenco no trae: pañuelos, barba, saco e instrumentos."""
    from mathutils import Vector
    import bpy

    cuello = bpy.data.objects[pid + "_cuello"] if pid + "_cuello" in bpy.data.objects else None
    piv = next(o for o in raiz.children if o.type == "EMPTY") or cuello
    alza = 0.145  # del pivote del cuello al centro de la cabeza
    n = PJ.NODOS
    w = p["ancho"]

    def mat(que, color):
        return L.toon(f"{pid}_{que}", color)

    def en_la_cabeza(o):
        o.parent = piv
        o.location = o.location + Vector((0, 0, alza))

    def en_el_cuerpo(o):
        o.parent = raiz

    if "panuelo" in p:
        m = mat("panuelo", p["panuelo"])
        en_la_cabeza(L.esfera("panuelo", Vector((0, 0.022, 0.026)), 0.12, m, esc=(0.84, 0.96, 0.94)))
        en_la_cabeza(L.esfera("panuelo_nudo", Vector((0, 0.1, -0.07)), 0.055, m, esc=(0.9, 0.7, 1.9)))
    if "turbante" in p:
        m = mat("turbante", p["turbante"])
        en_la_cabeza(L.esfera("turbante", Vector((0, 0.012, 0.08)), 0.125, m, esc=(0.92, 1.0, 0.62)))
        en_la_cabeza(L.esfera("turbante_vuelta", Vector((0, 0.0, 0.125)), 0.09, m, esc=(0.95, 1.0, 0.6)))
    if "barba" in p:
        en_la_cabeza(L.esfera("barba", Vector((0, -0.075, -0.125)), 0.052, mat("barba", p["barba"]), esc=(1.0, 0.7, 1.7)))
    if "bigote" in p:
        en_la_cabeza(L.esfera("bigote", Vector((0, -0.104, -0.05)), 0.024, mat("bigote", p["bigote"]), esc=(1.7, 0.6, 0.5)))
    if p.get("calvo"):
        en_la_cabeza(L.esfera("calva", Vector((0, 0.0, 0.05)), 0.104, mat("piel", p["piel"]), esc=(0.84, 1.08, 0.86)))
    if p.get("dos_monos"):
        for lado in (-1, 1):
            en_la_cabeza(L.esfera("mono", Vector((lado * 0.075, 0.03, 0.105)), 0.052, mat("pelo", p["pelo"])))
    if "cinta" in p:
        cintura = n[0][2] + 0.06
        bpy.ops.mesh.primitive_torus_add(location=(n[0][0], n[0][1], cintura), major_radius=0.15 * w * p["cadera"], minor_radius=0.02)
        t = bpy.context.object
        t.scale = (1.0, 0.86, 1.3)
        t.data.materials.append(mat("cinta", p["cinta"]))
        en_el_cuerpo(t)
    if "saco" in p:
        espalda = Vector((n[2][0], n[2][1] + 0.24, n[2][2] + 0.02))
        en_el_cuerpo(L.esfera("saco", espalda, 0.2, mat("saco", p["saco"]), esc=(1.05, 0.85, 1.35)))
        en_el_cuerpo(L.esfera("saco_boca", espalda + Vector((0, -0.05, 0.3)), 0.07, mat("saco", p["saco"]), esc=(1.0, 1.0, 0.8)))
    if "tambor" in p:
        c = Vector((n[0][0], n[0][1] - 0.27, n[0][2] + 0.02))
        en_el_cuerpo(L.cilindro("tambor", c, 0.15, 0.2, mat("tambor", p["tambor"]), seg=28))
        for alto in (-0.09, 0.09):
            en_el_cuerpo(L.cilindro("aro", c + Vector((0, 0, alto)), 0.158, 0.035, mat("aro", "#f3ead6"), seg=28))
    if "flauta" in p:
        if tiempo is None:  # andando la lleva en la mano, hacia abajo
            c = Vector(n[9][:3]) + Vector((0, -0.05, -0.1))
            en_el_cuerpo(L.cilindro("flauta", c, 0.016, 0.42, mat("flauta", p["flauta"]), rot=(0.35, 0, 0)))
        else:  # de la boca hacia abajo y adelante
            boca = Vector((n[3][0], n[3][1] - 0.13, n[3][2] + 0.09))
            baja = Vector((0, -0.62, -0.78)).normalized()
            en_el_cuerpo(L.cilindro("flauta", boca + baja * 0.23, 0.017, 0.46, mat("flauta", p["flauta"]),
                                    rot=(math.atan2(-baja.y, baja.z) + math.pi, 0, 0)))


def pose_de_tocar(p, tiempo):
    """Los brazos de quien toca, en cuatro tiempos; las piernas, quietas."""
    f = p["altura"] / 1.75
    if "flauta" in p:
        dedo = 0.012 * math.sin(math.pi * tiempo / 2)
        mece = 0.012 * math.cos(math.pi * tiempo / 2)
        return {5: (-0.01, -0.12, 0.08 * f), 6: (0.15, -0.3, 0.4 * f + dedo), 8: (0.01, -0.12, 0.08 * f),
                9: (-0.15, -0.36, 0.3 * f - dedo), 3: (0, -0.01 + mece, 0), 2: (0, mece * 0.6, 0)}
    golpe = (0.13, 0.03, 0.0, 0.03)[tiempo]
    otro = (0.0, 0.03, 0.13, 0.03)[tiempo]
    return {5: (-0.02, -0.1, 0.05), 6: (0.08, -0.27, 0.14 * f + golpe), 8: (0.02, -0.1, 0.05),
            9: (-0.08, -0.27, 0.14 * f + otro)}


# A qué tamaño se saca el 3D antes de pasarlo a crayón, que trabaja a 400 x 600.
LIENZO = (600, 900)


def dibujar(taller, cuadros, ids):
    sys.path.insert(0, taller)
    os.environ["YSSA_IDS"] = "1"
    import bpy
    import lib3d as L
    import personaje3d as PJ
    from crayon import crayon_capa
    from poses import POSES

    def posar(pid, pose, tiempo=None):
        """Monta a alguien en su postura. Las vistas se sacan dándole la vuelta."""
        L.escena(*LIENZO, linea=0)
        bpy.context.scene.render.film_transparent = True
        PJ.POSE = pose
        PJ.ELENCO[pid] = {**COMUN, **GENTE[pid]}
        raiz = PJ.personaje(pid)
        vestir(PJ, L, pid, raiz, PJ.ELENCO[pid], tiempo)
        L.sol((-0.6, -0.3, -0.75), 3.2)
        L.relleno(0.5)
        L.camara((-6, 0, 0.98), (0, 0, 0.98), orto=2.3)
        return raiz

    def sacar(pid, nombre, semilla):
        crudo = f"{cuadros}/crudo_{pid}.png"
        L.render(crudo)
        chico = f"{cuadros}/chico_{pid}.png"
        Image.open(crudo).convert("RGBA").resize((400, 600), Image.LANCZOS).save(chico)
        crayon_capa(chico, f"{cuadros}/{pid}_{nombre}.png", semilla=semilla, ids_src=crudo[:-4] + "_ids.png")

    def tanda(pid, pose, vistas, columna, tiempo=None):
        faltan = [(v, g) for v, g in vistas if not os.path.exists(f"{cuadros}/{pid}_{v}_{columna}.png")]
        if faltan:
            raiz = posar(pid, pose, tiempo)
        for vista, giro in faltan:
            raiz.rotation_euler = (0, 0, -math.radians(giro))
            sacar(pid, f"{vista}_{columna}", 50 + columna % 3)

    for pid in ids:
        tanda(pid, {}, VISTAS, 0)
        for c in range(1, COLUMNAS):
            tanda(pid, dict(POSES[f"caminar8_{c}"]), VISTAS[:1], c)
            tanda(pid, dict(POSES[f"caminarF8_{c}"]), VISTAS[1:], c)
        if pid in TOCAN:
            for t in range(TIEMPOS_DE_TOCAR):
                tanda(pid, pose_de_tocar(GENTE[pid], t), [("toca", 50)], t, tiempo=t)


def montar(cuadros, salida):
    def guardar(nombres, columnas, ruta):
        filas = len(nombres) // columnas
        hoja = Image.new("RGBA", (200 * columnas, 300 * filas))
        for i, nombre in enumerate(nombres):
            celda = Image.open(f"{cuadros}/{nombre}.png").convert("RGBA").resize((200, 300), Image.LANCZOS)
            hoja.paste(celda, (i % columnas * 200, i // columnas * 300))
        # Son ocho hojas más que bajar en la web: con 256 colores no se nota.
        hoja.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(ruta)

    Path(salida).mkdir(parents=True, exist_ok=True)
    for pid in GENTE:
        guardar([f"{pid}_{v}_{c}" for v, _ in VISTAS for c in range(COLUMNAS)], COLUMNAS,
                f"{salida}/{pid}_andar_200x300.png")
        if pid in TOCAN:
            guardar([f"{pid}_toca_{t}" for t in range(TIEMPOS_DE_TOCAR)], TIEMPOS_DE_TOCAR,
                    f"{salida}/{pid}_toca_200x300.png")


if __name__ == "__main__":
    if sys.argv[1] == "--montar":
        montar(sys.argv[2], sys.argv[3])
    else:
        os.makedirs(sys.argv[2], exist_ok=True)
        dibujar(os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), sys.argv[3:] or list(GENTE))
