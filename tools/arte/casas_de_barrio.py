#!/usr/bin/env python3
"""Las casas de alrededor: cuál es cuál en el mapa y cómo es cada una por dentro.

`CASAS` dice, para cada casa de `assets/progresion/vecinos.ron`, qué edificio
del mapa es (`lote`: el sitio de `preparar_casas` en `relieve.py`), con qué
plano se amuebla, de qué son el suelo y la pared, y si va en espejo. Los
textos y los nombres están en el RON; aquí solo se dibuja.

Un plano recibe el cuarto y devuelve dónde se mira cada cosa y dónde se pone
la gente. De los muebles de un plano, solo son `cosas` los que la casa nombra.

Como programa, pone las puertas de estas casas en el mapa del Valle:

    python3 tools/arte/casas_de_barrio.py assets/mapas/valle_c0

Hay que volver a correrlo si se rehace el mapa (después de
`tools/mapa_a_juego.py`). Corre el generador del mapa: tarda medio minuto.
"""
import math
import re
import sys
import tempfile
from pathlib import Path

AQUI = Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI))

# Puertas corridas a lo largo de su pared, en px: la del lavadero, hacia la
# calle, porque a la altura de donde sale quien viene andando no se acertaba.
CORRIDA = {"casa_lavadero": 12}

# casa: (lote, plano, ancho, alto, suelo, pared, espejo)
CASAS = {
    # el barrio de la luz
    "casa_tilda": (24, "esquina", 304, 192, "madera", "ocre", False),
    "casa_nils": (21, "musica", 288, 184, "madera", "azul", False),
    "casa_signe": (20, "semilla", 320, 200, "piedra", "verde", False),
    "casa_ciro": (23, "canaletas", 288, 192, "piedra", "azul", True),
    "casa_horno": (25, "horno", 304, 192, "baldosa", "ocre", False),
    "casa_sillas": (31, "sillas", 256, 176, "madera", "crema", False),
    "casa_comadrona": (26, "cuna", 288, 184, "baldosa", "crema", True),
    "casa_del_tronco": (27, "tronco", 304, 184, "piedra", "gris", False),
    "casa_lavadero": (22, "lavadero", 304, 184, "piedra", "azul", False),
    "casa_costura": (28, "costura", 272, 184, "madera", "rosa", False),
    "casa_gemelas": (29, "camas", 288, 184, "madera", "verde", False),
    "casa_de_paso": (30, "camas_de_paso", 320, 192, "baldosa", "gris", True),
    # la grieta del norte
    "casa_dagna": (32, "pintura", 288, 192, "piedra", "crema", False),
    "casa_lasse": (33, "abuelo", 288, 192, "madera", "gris", False),
    "casa_runa": (35, "linea", 272, 184, "madera", "azul", False),
    "casa_cuerdas": (37, "cuerdas", 288, 192, "piedra", "ocre", True),
    "casa_sellada": (38, "sellada", 256, 176, "piedra", "gris", False),
    "refugio_norte": (36, "refugio", 336, 192, "piedra", "gris", False),
    "casa_de_los_vasos": (40, "hogar", 288, 184, "baldosa", "azul", True),
    "casa_del_puente": (34, "taller", 272, 184, "madera", "azul", False),
    "casa_de_las_lineas": (39, "escuelita", 304, 192, "piedra", "verde", False),
    "cocina_comun": (45, "cocina", 320, 192, "baldosa", "ocre", True),
    "casa_pasarelas": (41, "taller_b", 288, 184, "piedra", "crema", True),
    "casa_cuatro_hermanos": (47, "camas", 304, 192, "madera", "rosa", True),
    "botica_norte": (42, "botica", 272, 184, "baldosa", "verde", False),
    "casa_del_mirador_viejo": (43, "contador", 256, 176, "madera", "gris", False),
    "casa_nueva": (44, "a_medias", 272, 184, "piedra", "crema", True),
    "casa_redes": (49, "costura", 288, 184, "madera", "verde", True),
    "casa_de_los_puertos": (48, "hogar_b", 272, 184, "madera", "azul", False),
    "casa_sorda": (46, "hogar", 272, 176, "madera", "rosa", True),
    "almacen_norte": (50, "almacen", 288, 184, "piedra", "ocre", False),
    # la grieta del sur
    "caseta_bomba_vieja": (19, "bomba", 304, 192, "piedra", "gris", False),
    "casa_del_deposito": (57, "deposito", 272, 184, "piedra", "azul", False),
    "casa_terraza_primera": (55, "hogar", 288, 184, "madera", "ocre", False),
    "casa_tallador": (56, "tallador", 288, 192, "piedra", "crema", False),
    "casa_del_eco": (51, "hogar", 256, 176, "piedra", "gris", True),
    "vivero_de_sombra": (54, "vivero", 288, 184, "piedra", "verde", True),
    "casa_viuda_pozo": (52, "contador", 256, 176, "baldosa", "azul", True),
    "taller_de_faroles": (59, "taller", 288, 184, "madera", "gris", False),
    "casa_de_la_partera_sur": (60, "costura", 288, 192, "madera", "ocre", False),
    "casa_terraza_alta": (53, "hogar_b", 272, 184, "madera", "crema", True),
    "casa_del_cartero": (62, "almacen", 272, 184, "madera", "crema", True),
    "casa_ceramista": (61, "horno", 288, 184, "piedra", "rosa", True),
    "casa_vacia_sur": (63, "comedor", 288, 184, "baldosa", "crema", False),
    "casa_del_cuentacuentos": (64, "corro", 304, 192, "madera", "azul", False),
    "casa_del_fondo": (58, "hogar", 272, 176, "piedra", "ocre", False),
    "casa_de_los_nombres": (65, "contador", 272, 184, "madera", "verde", False),
    # el poniente y el viejo camino
    "casa_otto": (69, "recolector", 304, 192, "piedra", "ocre", False),
    "casa_alma": (72, "vivero", 320, 200, "baldosa", "verde", False),
    "casa_carretero": (66, "taller_b", 288, 184, "piedra", "ocre", True),
    "casa_faroleros": (68, "hogar_b", 272, 184, "madera", "gris", True),
    "casa_de_la_modista_ciega": (67, "contador", 256, 176, "madera", "rosa", True),
    "casa_del_guarda": (70, "guarda", 272, 176, "madera", "crema", False),
    "casa_poniente_sola": (71, "vivero", 304, 184, "madera", "ocre", True),
    # el sur
    "casa_marit": (75, "telar", 320, 200, "madera", "rosa", False),
    "casa_envasadora": (73, "hogar_b", 288, 184, "baldosa", "verde", False),
    "casa_del_afinador": (77, "taller_b", 288, 184, "madera", "azul", False),
    "casa_vigilante": (78, "guarda", 256, 176, "madera", "gris", True),
    "casa_mercader": (76, "almacen", 320, 192, "baldosa", "ocre", False),
    "casa_del_aprendiz": (74, "taller", 272, 184, "madera", "verde", True),
    "casa_abuelas_sur": (79, "tres_camas", 320, 192, "madera", "crema", False),
    # al norte del lindero
    "casa_anselmo": (80, "cuaderno", 320, 200, "madera", "verde", False),
    "granja_norte": (82, "vivero", 304, 192, "piedra", "crema", False),
    "casa_colmenera": (81, "almacen", 288, 184, "piedra", "verde", True),
    "casa_agrimensor": (83, "taller", 288, 184, "madera", "ocre", False),
    # el Instituto (su puerta ya está en el mapa)
    "instituto_estacionamiento": (5, "cobertizo", 368, 208, "piedra", "gris", False),
}
MANTAS = [(176, 110, 80), (110, 150, 185), (154, 123, 184), (122, 160, 116), (206, 160, 90), (190, 110, 124), (120, 134, 150)]
YA_CON_PUERTA = {"instituto_estacionamiento"}


# ------------------------------------------------------------------ los planos
def planos():
    """Los planos, por nombre: función(cuarto) -> (cosas, sitios)."""
    import interiores as I

    def macetas(c, x, y, n):
        for i in range(n):
            c.caja(x + i * 26, y, 20, 14, 12, (196, 126, 92))
            for dx, dy, r in ((4, -8, 6), (12, -12, 7), (17, -6, 5)):
                c.e(x + i * 26 + dx - r, y - 6 + dy - r, x + i * 26 + dx + r, y - 6 + dy + r,
                    I.tono((128, 164, 104), 1 + 0.05 * (i % 3)))
            c.cuerpo(x + i * 26 - 2, y - 26, x + i * 26 + 24, y - 10, y + 14)

    def sacos(c, x, y, n, col=(196, 178, 146)):
        for i in range(n):
            c.caja(x + i * 30, y, 26, 18, 18, col)
            c.r(x + i * 30 + 10, y - 24, x + i * 30 + 16, y - 17, I.tono(col, 0.8))
            c.cuerpo(x + i * 30 + 9, y - 25, x + i * 30 + 17, y - 17, y + 18)

    def telar(c, x, y, cols):
        c.caja(x, y, 88, 26, 14, I.MADERA_CLARA, I.MADERA)
        c.r(x, y - 58, x + 6, y - 12, I.MADERA)
        c.r(x + 82, y - 58, x + 88, y - 12, I.MADERA)
        c.r(x - 2, y - 62, x + 90, y - 56, I.MADERA_OSCURA)
        for i in range(10):
            c.r(x + 8, y - 54 + i * 4, x + 80, y - 50 + i * 4, cols[i % len(cols)], borde=False)
        c.cuerpo(x - 2, y - 62, x + 90, y - 13, y + 26)

    def balanza(c, x, y):
        t = c.caja(x, y, 56, 26, 24, I.MADERA_CLARA, I.MADERA)
        c.r(x + 26, t[1] - 22, x + 30, t[1] + 8, I.METAL)
        c.linea([(x + 10, t[1] - 18), (x + 46, t[1] - 18)], I.TINTA, 2)
        for px in (12, 44):
            c.e(x + px - 9, t[1] - 6, x + px + 9, t[1] + 2, I.AMARILLO)
        c.cuerpo(x + 1, t[1] - 23, x + 55, t[1], y + 26)

    def atril(c, x, y):
        c.caja(x, y, 24, 12, 8, I.MADERA)
        c.r(x + 10, y - 34, x + 14, y - 8, I.MADERA_OSCURA)
        c.r(x - 2, y - 52, x + 26, y - 30, I.TELA)
        for i in range(4):
            c.linea([(x + 2, y - 48 + i * 4), (x + 22, y - 48 + i * 4)], I.TINTA)
        c.cuerpo(x - 3, y - 53, x + 27, y - 7, y + 12)

    def botes(c, x, y):
        for i, col in enumerate((I.ROJO, (240, 238, 230), I.AMARILLO, I.ROJO)):
            c.caja(x + i * 24, y, 18, 12, 16, col, I.METAL)

    def corro(c, puntos):
        for x, y in puntos:
            I.silla(c, x, y)

    def linea_roja(c, y=-30):
        c.r(0, y, c.w, y + 3, (190, 74, 62), borde=False)

    def cuerdas(c, x, n=4):
        for i in range(n):
            c.e(x + i * 24, -50, x + 18 + i * 24, -24, (214, 190, 140))
            c.e(x + 5 + i * 24, -43, x + 13 + i * 24, -31, (232, 218, 190))

    def nota_en_la_pared(c, x, w=40, col=None):
        c.r(x - w / 2, -50, x + w / 2, -22, col or I.TELA)
        for i in range(4):
            c.linea([(x - w / 2 + 5, -45 + i * 6), (x + w / 2 - 6 - (i % 2) * 8, -45 + i * 6)], I.TINTA)

    def esquina(c):
        I.ventana(c, 214)
        I.estante(c, 90, 70, "frascos")
        t = I.mesa(c, 30, 60, 74, 40)
        for i in range(4):
            I.plato(c, t[0] + 14 + i * 16, t[1] + 14 + (i % 2) * 8, (I.TELA, I.ROJO, I.AZUL, I.TELA)[i])
        I.fogon(c, 236, 24, 1, 56)
        I.cama(c, 236, 92, I.AMARILLO)
        for i in range(9):      # las marcas de la silla
            x = 206 - i * 16
            c.linea([(x, 128 + i * 2), (x + 6, 128 + i * 2)], (120, 86, 60), 2)
            c.linea([(x, 140 + i * 2), (x + 6, 140 + i * 2)], (120, 86, 60), 2)
        return dict(marcas=(146, 140), mesa=(66, 122), ventana=(206, 22)), [("tilda", 132, 76), ("", 60, 158)]

    def musica(c):
        I.ventana(c, 70)
        I.estante(c, 200, 90, "legajos")
        atril(c, 122, 78)
        I.cama(c, 222, 40, (90, 116, 156))
        c.r(232, 66, 262, 72, I.MADERA_OSCURA)
        I.silla(c, 60, 100)
        I.mesa(c, 24, 40, 60, 34)
        return dict(atril=(134, 108), cama=(206, 92), estante=(186, 20)), [("nils", 172, 100), ("", 100, 140)]

    def semilla(c):
        I.estante(c, 60, 90, "frascos")
        I.estante(c, 262, 90, "frascos")
        I.ventana(c, 160)
        for f in range(2):
            for k in range(3):
                c.caja(212 + k * 34, 50 + f * 50, 30, 20, 20, (190, 186, 174), (162, 158, 148))
        I.mostrador(c, 40, 94, 110)
        return dict(cajas=(196, 92), mostrador=(94, 138), estante=(60, 20)), [("signe", 94, 72), ("", 180, 150)]

    def canaletas(c):
        I.tablero_de_herramientas(c, 90, 100)
        I.ventana(c, 220)
        I.banco(c, 30, 60, 120, "herramientas")
        I.barril(c, 224, 60)
        I.cajas(c, 204, 128, 2, I.METAL)
        c.r(6, -62, c.w - 6, -57, I.METAL)
        return dict(banco=(90, 112), tablero=(168, 22), barril=(236, 94)), [("ciro", 180, 90), ("", 60, 140)]

    def horno(c):
        I.estante(c, 60, 80, "frascos")
        c.caja(120, 22, 84, 44, 46, (170, 120, 96), (140, 96, 78))
        c.e(142, 30, 182, 62, (232, 150, 80))
        c.r(150, -60, 174, -24, (150, 106, 86))
        c.cuerpo(150, -60, 174, -23, 66)
        c.caja(34, 34, 30, 18, 14, (190, 186, 174), (162, 158, 148))
        I.mostrador(c, 60, 110, 130)
        I.barril(c, 254, 40)
        I.barril(c, 254, 72)
        c_ = dict(horno=(162, 82), escalon=(50, 70), mostrador=(208, 130), estante=(96, 20))
        return c_, [("", 124, 92), ("", 230, 150)]

    def sillas(c):
        nota_en_la_pared(c, 60)
        for i in range(5):
            if i != 3:
                I.silla(c, 30 + i * 40, 46, (I.MADERA, I.MADERA_OSCURA, I.MADERA_CLARA)[i % 3])
        for i in range(4):
            I.silla(c, 30 + i * 40, 104, (I.MADERA_CLARA, I.MADERA, I.MADERA_OSCURA)[i % 3])
        return dict(hueco=(160, 72), sillas=(100, 82)), [("", 210, 134)]

    def cuna(c):
        I.ventana(c, 70)
        I.estante(c, 220, 80, "velas")
        c.linea([(104, -62), (104, 32)], (214, 190, 140), 2)
        c.caja(80, 50, 50, 28, 18, I.TELA, I.MADERA_CLARA)
        c.e(92, 36, 108, 46, (236, 200, 172))
        c.r(6, -62, c.w - 6, -57, I.METAL)
        I.camilla(c, 176, 84)
        I.silla(c, 40, 118)
        return dict(cuna=(106, 96), estante=(216, 20)), [("", 160, 140), ("", 146, 60)]

    def tronco(c):
        c.r(0, -56, c.w, -4, (52, 46, 50))
        for i in range(5):
            c.linea([(4, -50 + i * 10), (c.w - 4, -46 + i * 10)], (80, 72, 78), 2)
        I.mesa(c, 100, 76, 90, 44)
        I.plato(c, 130, 70)
        I.silla(c, 134, 134)
        I.cama(c, 230, 40, I.VERDE)
        return dict(pared=(60, 18), mesa=(82, 112)), [("", 210, 146), ("", 40, 90)]

    def lavadero(c):
        c.r(6, -62, c.w - 6, -57, I.METAL)
        c.r(76, -60, 82, 40, I.METAL)
        c.caja(40, 46, 96, 44, 22, (172, 200, 214), (160, 156, 148))
        c.cuerpo(76, -60, 82, 24, 40)
        c.linea([(176, -40), (296, -40)], I.TINTA)
        for i, col in enumerate((I.AZUL, I.TELA, I.ROJO, I.VERDE, I.TELA)):
            c.r(180 + i * 23, -40, 196 + i * 23, -14 + (i % 2) * 4, col)
        I.barril(c, 256, 60)
        return dict(pila=(88, 108), tendedero=(230, 20)), [("", 176, 90), ("", 60, 140)]

    def costura(c):
        I.ventana(c, 60)
        I.estante(c, 210, 76, "cajas")
        telar(c, 40, 74, [I.ROJO, I.TELA, I.VERDE, I.TELA])
        I.lampara(c, 220, 60)
        I.cajas(c, 196, 118, 2)
        return dict(telar=(84, 114), lampara=(206, 86), ventana=(140, 20), cajas=(180, 134)), [("", 160, 90), ("", 60, 146)]

    def camas(c):
        I.ventana(c, c.w / 2)
        I.estante(c, 60, 80, "cajas")
        I.cama(c, 24, 34, I.ROJO)
        I.cama(c, c.w - 78, 34, I.AZUL)
        c.linea([(c.w / 2, 8), (c.w / 2, 120)], (240, 238, 230), 3)
        for i in range(3):
            c.caja(c.w / 2 - 44 + i * 30, 120 - i * 8, 26, 16, 10 + i * 5, I.MADERA_CLARA)
        return (dict(camas=(94, 74), estante=(104, 20), juguetes=(c.w / 2 - 14, 152)),
                [("", c.w / 2 + 40, 66), ("", 60, 142)])

    def camas_de_paso(c):
        I.ventana(c, 160)
        nota_en_la_pared(c, 60, 50)
        for i in range(3):
            I.cama(c, 130 + i * 62, 30, ((150, 130, 120), I.AZUL, I.VERDE)[i])
        I.mesa(c, 24, 70, 72, 40)
        I.plato(c, 60, 62)
        return dict(mesa=(60, 128), camas=(222, 134)), [("", 110, 40), ("", 120, 150)]

    def pintura(c):
        nota_en_la_pared(c, 200, 110, (226, 216, 196))
        c.linea([(152, -34), (248, -30)], (190, 74, 62), 2)
        linea = [(20, 150), (120, 158), (250, 150)]
        c.linea(linea, (190, 74, 62), 3)
        botes(c, 30, 40)
        I.banco(c, 150, 70, 110, "herramientas")
        I.cama(c, 24, 74, I.ROJO)
        return dict(botes=(76, 68), banco=(206, 122), tablero=(200, 20)), [("dagna", 130, 80), ("", 110, 134)]

    def abuelo(c):
        c.e(112, -52, 148, -16, (206, 200, 192), borde=False)
        c.r(128, -38, 133, -30, I.NEGRO)
        I.ventana(c, 220)
        I.cama(c, 24, 36, (120, 134, 150))
        c.r(22, 6, 80, 12, I.MADERA)
        c.r(24, -22, 78, 6, I.AMARILLO)
        c.cuerpo(22, -22, 80, 22, 120)
        I.mesa(c, 170, 70, 80, 42)
        c.r(190, 54, 222, 70, I.TELA)
        I.silla(c, 196, 124)
        return (dict(cama=(94, 80), clavo=(130, 20), mesa=(156, 100)),
                [("lasse", 124, 76), ("rufo", 246, 144), ("", 80, 146)])

    def linea(c):
        linea_roja(c)
        I.ventana(c, 210)
        I.cama(c, 30, 34, (90, 176, 172))
        I.mesa(c, 160, 70, 72, 40)
        I.plato(c, 196, 62)
        return dict(linea=(130, 20), cama=(100, 84)), [("runa", 130, 100), ("", 200, 134)]

    def de_cuerdas(c):
        cuerdas(c, 20, 6)
        I.ventana(c, 230)
        I.banco(c, 40, 60, 120, "cordel")
        for i in range(3):
            c.e(212, 78 - i * 7, 256, 104 - i * 7, I.tono((206, 178, 126), 1 - 0.06 * i))
        c.bultos.append((208, 74, 260, 106))
        c.cuerpo(211, 63, 257, 105, 104)
        return dict(rollo=(234, 122), banco=(100, 112)), [("", 180, 90), ("", 60, 140)]

    def sellada(c):
        c.r(0, -44, c.w, -40, (170, 62, 54), borde=False)
        c.r(0, -8, c.w, 0, (150, 140, 128), borde=False)
        I.estante(c, 190, 80, "cajas")
        I.cajas(c, 40, 70, 3, (150, 140, 128))
        return dict(marca=(84, 20), cajas=(84, 112)), [("dagna", 130, 30), ("", 190, 110)]

    def refugio(c):
        for i, dy in enumerate((0, -5, 3, 6, -2, 0, 9)):
            c.e(40 + i * 18, -36 + dy, 48 + i * 18, -28 + dy, I.NEGRO)
        I.estante(c, 270, 90, "velas")
        for f in range(2):
            c.caja(30, 54 + f * 56, 170, 16, 12, I.MADERA, I.MADERA_OSCURA)
        I.cajas(c, 236, 60, 3)
        return dict(puntos=(100, 20), bancos=(112, 96), cajas=(276, 100)), [("", 216, 120), ("", 60, 34)]

    def hogar(c):
        I.ventana(c, 70)
        I.estante(c, c.w - 76, 84, "frascos")
        t = I.mesa(c, 92, 78, 76, 42)
        I.plato(c, t[0] + 24, t[1] + 16)
        I.plato(c, t[0] + 52, t[1] + 16, (226, 214, 196))
        I.silla(c, 98, 128)
        I.cama(c, c.w - 74, 40, c.manta)
        I.fogon(c, 16, 34, 1, 48)
        I.silla(c, 66, 88)
        return (dict(mesa=(150, 134), estante=(c.w - 96, 20), cama=(c.w - 60, 144), ventana=(88, 20),
                     pared=(140, 20), campana=(140, 20)),
                [("", 134, 56), ("", 40, 130)])

    def de_taller(c):
        I.tablero_de_herramientas(c, 76, 96)
        I.ventana(c, 170)
        I.estante(c, c.w - 46, 70, "tornillos")
        I.banco(c, 40, 66, 120, "herramientas")
        I.cajas(c, c.w - 84, 74, 2, I.MADERA_CLARA)
        return (dict(banco=(100, 118), tablero=(76, 20), ventana=(170, 20), pared=(134, 20), estante=(c.w - 50, 20)),
                [("", c.w - 100, 134), ("", 50, 142)])

    def hogar_b(c):
        I.ventana(c, c.w - 60)
        I.estante(c, 60, 84, "cajas")
        I.fogon(c, c.w / 2 - 30, 24, 1, 56)
        I.cama(c, 20, 44, c.manta)
        t = I.mesa(c, c.w - 98, 82, 72, 40, mantel=(236, 226, 204))
        I.plato(c, t[0] + 20, t[1] + 14)
        I.plato(c, t[0] + 50, t[1] + 16, (226, 214, 196))
        I.silla(c, c.w - 124, 92, I.MADERA_CLARA)
        I.silla(c, c.w - 70, 130, I.MADERA_OSCURA)
        return (dict(mesa=(c.w - 98, 142), estante=(94, 20), cama=(92, 90), ventana=(c.w - 60, 20),
                     pared=(c.w / 2 - 44, 20), campana=(c.w / 2 - 44, 20)),
                [("", c.w - 40, 60), ("", 60, 150)])

    def taller_b(c):
        I.ventana(c, 50)
        I.estante(c, 122, 70, "tornillos")
        I.tablero_de_herramientas(c, c.w - 70, 96)
        I.banco(c, c.w - 130, 62, 100, "cordel")
        I.cajas(c, 24, 50, 3)
        I.barril(c, 28, 110)
        I.silla(c, 104, 112, I.MADERA_OSCURA)
        return (dict(banco=(c.w - 80, 114), tablero=(c.w - 70, 20), ventana=(50, 20), pared=(118, 20), estante=(118, 20)),
                [("", c.w - 150, 90), ("", c.w - 40, 146)])

    def escuelita(c):
        I.pizarra(c, 90, 110)
        I.ventana(c, 230)
        for i, col in enumerate(((240, 238, 230), (190, 74, 62), (240, 238, 230))):
            c.linea([(24, 100 + i * 16), (110, 92 + i * 16), (200, 104 + i * 16), (284, 96 + i * 16)], col, 4)
        c.caja(40, 44, 90, 14, 10, I.MADERA, I.MADERA_OSCURA)
        c.caja(170, 44, 90, 14, 10, I.MADERA, I.MADERA_OSCURA)
        return (dict(suelo=(150, 120), pizarra=(90, 20)),
                [("runa", 210, 84), ("rufo", 100, 88), ("", 270, 130)])

    def cocina(c):
        I.estante(c, 220, 110, "frascos")
        I.fogon(c, 24, 36, 3, 110)
        c.caja(150, 92, 130, 40, 20, I.MADERA_CLARA, I.MADERA)
        for i in range(6):
            c.e(184 + i * 9, 76 + (i % 2) * 5, 194 + i * 9, 84 + (i % 2) * 5, (226, 184, 104))
        for i in range(4):
            I.silla(c, 156 + i * 32, 142)
        return dict(fogon=(80, 90), mesa=(134, 112)), [("", 160, 50), ("", 40, 140)]

    def botica(c):
        I.estante(c, 90, 130, "frascos")
        I.ventana(c, 210)
        I.mostrador(c, 40, 80, 130)
        I.silla(c, 218, 70)
        return dict(estante=(180, 20), mostrador=(104, 126)), [("", 104, 52), ("", 220, 124)]

    def contador(c):
        for k in range(8):
            for j in range(4):
                c.linea([(20 + k * 14 + j * 2, -50), (20 + k * 14 + j * 2, -36)], I.TINTA)
                c.linea([(20 + k * 14 + j * 2, -30), (20 + k * 14 + j * 2, -16)], I.TINTA)
        I.ventana(c, 170)
        I.estante(c, c.w - 34, 50, "frascos")
        I.silla(c, 158, 60, I.MADERA_OSCURA)
        I.cama(c, 24, 40, c.manta)
        return dict(pared=(100, 20), silla=(168, 96), estante=(c.w - 34, 20)), [("", 120, 100), ("", 210, 120)]

    def a_medias(c):
        linea_roja(c)
        I.cajas(c, 30, 60, 3, (170, 166, 156))
        c.caja(170, 60, 60, 10, 4, I.MADERA)
        c.r(170, -40, 212, 34, I.MADERA_CLARA)
        c.r(176, -34, 206, 28, I.tono(I.MADERA_CLARA, 0.9))
        c.bultos.append((168, 14, 214, 36))
        c.cuerpo(170, -40, 212, 35, 35)
        return dict(cajas=(74, 100), pared=(100, 20)), [("", 130, 110)]

    def almacen(c):
        I.estante(c, 76, 110, "cajas")
        nota_en_la_pared(c, c.w - 70, 60)
        I.cajas(c, 30, 54, 3)
        I.cajas(c, 30, 112, 3, I.MADERA_CLARA)
        balanza(c, c.w - 100, 60)
        I.silla(c, c.w - 60, 122)
        return (dict(cajas=(136, 90), balanza=(c.w - 72, 106), tablero=(c.w - 70, 20), silla=(c.w - 78, 140)),
                [("", 160, 40), ("", 150, 144)])

    def bomba(c):
        I.tableros(c, 80, 110)
        I.ventana(c, 230, (214, 226, 230))
        I.maquina(c, 90, 78)
        I.barril(c, 24, 60)
        c.e(210, 128, 250, 142, (176, 198, 208), borde=False)
        return dict(maquina=(150, 150), tablero=(80, 20)), [("", 60, 120), ("", 270, 60)]

    def deposito(c):
        c.r(0, -34, c.w, -30, (150, 170, 176), borde=False)
        I.ventana(c, 220)
        for i in range(3):
            I.barril(c, 30 + i * 36, 50)
        I.cama(c, c.w - 74, 40, (120, 160, 176))
        return dict(barriles=(80, 86), pared=(130, 20)), [("", 160, 70), ("", 60, 130)]

    def tallador(c):
        I.tablero_de_herramientas(c, 70, 90)
        I.ventana(c, 200)
        I.banco(c, 30, 60, 100, "herramientas")
        for i in range(4):
            c.caja(190 + i * 18, 60, 18, 40, 8 + i * 10, (188, 184, 172), (150, 146, 136))
        return dict(banco=(80, 112), escalera=(224, 120)), [("", 156, 90), ("", 60, 142)]

    def vivero(c):
        I.ventana(c, 60)
        I.ventana(c, c.w - 60)
        macetas(c, 30, 50, 4)
        macetas(c, 30, 104, 4)
        I.banco(c, c.w - 130, 66, 100, "papeles")
        sacos(c, c.w - 110, 128, 2, (150, 132, 108))
        return (dict(macetas=(80, 84), banco=(c.w - 144, 98), ventana=(c.w - 60, 20), mesa=(c.w - 144, 98)),
                [("alma", c.w - 146, 46), ("", c.w - 160, 150)])

    def comedor(c):
        c.r(150, -50, 190, -18, I.tono(I.PAREDES["crema"], 0.9))
        I.ventana(c, 60)
        t = I.mesa(c, 70, 70, 120, 44, mantel=(240, 232, 214))
        for i in range(4):
            I.plato(c, t[0] + 18 + i * 28, t[1] + 18)
        for i in range(3):
            I.silla(c, 78 + i * 40, 124, (I.MADERA, I.MADERA_OSCURA, I.MADERA_CLARA)[i])
        I.silla(c, 212, 80, I.ROJO)
        return dict(mesa=(50, 100), pared=(170, 20)), [("", 130, 46), ("", 240, 130)]

    def en_corro(c):
        I.estante(c, 70, 90, "velas")
        I.ventana(c, 220, (120, 130, 160))
        corro(c, [(70, 76), (110, 56), (170, 56), (210, 76), (90, 120), (190, 120)])
        c.e(128, 92, 172, 116, (150, 110, 96), borde=False)
        c.e(144, 96, 156, 108, (250, 210, 130), borde=False)
        return dict(sillas=(150, 126), estante=(50, 20)), [("", 150, 86), ("", 260, 140)]

    def recolector(c):
        c.r(228, -56, 252, -50, I.METAL)
        c.r(236, -50, 244, -20, I.MADERA)
        I.ventana(c, 70)
        sacos(c, 30, 60, 4, (150, 136, 122))
        sacos(c, 30, 104, 2, (150, 136, 122))
        balanza(c, 200, 70)
        I.cama(c, 230, 100, (176, 110, 80))
        return dict(sacos=(130, 118), balanza=(180, 90), rasqueta=(240, 20)), [("otto", 170, 128), ("", 170, 40)]

    def guarda(c):
        c.r(30, -54, 110, -14, I.MADERA_CLARA)
        for i in range(8):
            c.e(38 + (i % 4) * 18, -48 + (i // 4) * 18, 44 + (i % 4) * 18, -42 + (i // 4) * 18, I.METAL)
        I.ventana(c, 170)
        I.estufa(c, 130, 40)
        I.cama(c, c.w - 80, 60, (130, 120, 110))
        I.silla(c, 60, 90)
        return dict(tablero=(70, 20), estufa=(148, 84), cama=(c.w - 96, 108)), [("", 104, 70), ("", 60, 134)]

    def de_telar(c):
        I.ventana(c, 230)
        I.estante(c, 160, 60, "cajas")
        telar(c, 34, 78, [(110, 150, 185), (110, 150, 185), (150, 152, 158), (232, 224, 206), (232, 224, 206)])
        c.r(40, 90, 110, 110, (232, 224, 206))
        t = I.mesa(c, 180, 74, 80, 42)
        I.plato(c, t[0] + 22, t[1] + 16)
        I.plato(c, t[0] + 58, t[1] + 16)
        I.silla(c, 188, 126)
        I.silla(c, 230, 126, I.MADERA_CLARA)
        c.caja(284, 40, 22, 14, 12, I.METAL)
        return (dict(telar=(78, 120), caja=(290, 72), mesa=(164, 100)),
                [("marit", 146, 74), ("hugo", 284, 124), ("", 140, 158)])

    def tres_camas(c):
        I.ventana(c, 230)
        I.fogon(c, 24, 36, 1, 70)
        for i in range(3):
            I.cama(c, 126 + i * 62, 34, (I.ROJO, I.AMARILLO, I.AZUL)[i])
        I.mesa(c, 24, 104, 70, 34)
        return dict(camas=(216, 138), fogon=(60, 86)), [("", 108, 80), ("", 130, 156)]

    def cuaderno(c):
        I.estante(c, 74, 110, "legajos")
        I.ventana(c, 244)
        t = I.banco(c, 40, 70, 100, "")
        c.r(t[0] + 30, t[1] + 8, t[0] + 66, t[1] + 26, I.TELA)
        c.linea([(t[0] + 48, t[1] + 8), (t[0] + 48, t[1] + 26)], I.TINTA)
        I.silla(c, 78, 124)
        I.cama(c, 240, 34, (154, 123, 184))
        I.cama(c, 176, 34, I.VERDE)
        return (dict(cuaderno=(52, 122), estante=(110, 20), cama=(266, 134)),
                [("anselmo", 160, 140), ("frida", 220, 146), ("", 156, 60)])

    def cobertizo(c):
        I.tablero_de_herramientas(c, 70, 96)
        nota_en_la_pared(c, 180, 60)
        I.ventana(c, 300, (226, 236, 238))
        I.banco(c, 40, 66, 130, "placas")
        for x in (214, 268):    # las ruedas de repuesto
            c.caja(x, 70, 40, 18, 26, (80, 74, 72), (62, 58, 58))
        I.cajas(c, 230, 134, 3, I.MADERA_CLARA)
        return dict(banco=(106, 118), tablero=(180, 20), cajas=(274, 172)), [("", 190, 100), ("", 60, 150)]

    return dict(
        esquina=esquina, musica=musica, semilla=semilla, canaletas=canaletas, horno=horno, sillas=sillas,
        cuna=cuna, tronco=tronco, lavadero=lavadero, costura=costura, camas=camas, camas_de_paso=camas_de_paso,
        pintura=pintura, abuelo=abuelo, linea=linea, cuerdas=de_cuerdas, sellada=sellada, refugio=refugio,
        hogar=hogar, hogar_b=hogar_b, taller=de_taller, taller_b=taller_b, escuelita=escuelita, cocina=cocina, botica=botica, contador=contador,
        a_medias=a_medias, almacen=almacen, bomba=bomba, deposito=deposito, tallador=tallador, vivero=vivero,
        comedor=comedor, corro=en_corro, recolector=recolector, guarda=guarda, telar=de_telar,
        tres_camas=tres_camas, cuaderno=cuaderno, cobertizo=cobertizo,
    )


def del_ron():
    """Lo que dice `vecinos.ron` de cada casa: su nombre y los ids de sus cosas."""
    texto = (AQUI / "../../assets/progresion/vecinos.ron").read_text(encoding="utf-8")
    texto = texto[:texto.index("    historias: [")]
    casas = {}
    for trozo in texto.split("        Casa(id: ")[1:]:
        casa, nombre = re.match(r'"([^"]+)", nombre: "([^"]+)"', trozo).groups()
        casas[casa] = (nombre, re.findall(r'Cosa\(id: "([^"]+)"', trozo))
    assert set(casas) == set(CASAS), set(casas) ^ set(CASAS)
    return casas


def cuartos():
    """Las entradas de estas casas para `interiores.CUARTOS`."""
    todos, ron, salen = planos(), del_ron(), []
    for i, (casa, (_, plano, w, h, suelo, pared, espejo)) in enumerate(CASAS.items()):
        nombre, cosas = ron[casa]

        def pinta(c, plano=plano, cosas=cosas, casa=casa, manta=MANTAS[i % len(MANTAS)]):
            c.manta = manta
            sitios_de_las_cosas, sitios = todos[plano](c)
            faltan = [k for k in cosas if k not in sitios_de_las_cosas]
            assert not faltan, f"{casa}: el plano «{plano}» no tiene {faltan}"
            return {k: sitios_de_las_cosas[k] for k in cosas}, sitios

        # La puerta, a un lado o al otro para que dos casas seguidas no se calquen.
        puerta = (w // 2 + (-1) ** i * (8 + i * 7 % 24)) // 8 * 8
        salen.append((casa, nombre, w, h, suelo, pared, puerta, pinta, espejo))
    return salen


# ----------------------------------------------------- las puertas en el mapa
def lo_que_tapa(mapa: Path):
    """Si algo de pie (otra casa, un poste) tapa un punto del suelo del mapa."""
    from PIL import Image

    texto = (mapa / "volumenes.ron").read_text(encoding="utf-8")
    alfa = Image.open(mapa / "volumenes.png").convert("RGBA").getchannel("A").load()
    num = r"(-?[\d.]+)"
    piezas = [tuple(map(float, m)) for m in re.findall(
        rf"\(rect: \({num}, {num}, {num}, {num}\), ancla: \({num}, {num}\), escala: {num}\)", texto)]
    puestos = [tuple(map(float, m)) for m in re.findall(rf"pieza: (\d+), sitio: \({num}, {num}\), orden: {num}", texto)]

    def tapado(x, y):
        for pieza, sx, sy, orden in puestos:
            x0, y0, w, h, ax, ay, escala = piezas[int(pieza)]
            u, v = (x - sx) / escala + ax, (y - sy) / escala + ay
            if orden > y and 0 <= u < w and 0 <= v < h and alfa[int(x0 + u), int(y0 + v)] > 90:
                return True
        return False

    return tapado


def poner_puertas(mapa: Path) -> None:
    import numpy as np
    from scipy.ndimage import label

    import relieve

    with tempfile.TemporaryDirectory() as t:
        g = relieve.correr_mapa(Path(t))
    lotes = relieve.preparar_casas(g)
    zonas = (mapa / "zonas.ron").read_text(encoding="utf-8")
    ancho, alto = map(int, re.search(r"tamano: \((\d+), (\d+)\)", zonas).groups())
    pisable = np.frombuffer((mapa / "rejilla.bin").read_bytes(), np.uint8).reshape(alto // 8, ancho // 8, 2)[:, :, 1] > 0
    trozos, _ = label(pisable)
    casa_narrador = re.search(r'Puerta\(zona: "casa_narrador", x: (\d+), y: (\d+)', zonas)
    x, y = map(int, casa_narrador.groups())
    unido = trozos == trozos[y // 8, x // 8]

    def se_llega(x, y):
        return 8 <= x < ancho - 8 and 8 <= y < alto - 8 and all(unido[int(y) // 8, int(x + dx) // 8] for dx in (-7, 0, 7))

    tapado = lo_que_tapa(mapa)
    lineas = []
    for casa, (lote, *_) in CASAS.items():
        if casa in YA_CON_PUERTA:
            continue
        c = lotes[lote]
        cos, sen = math.cos(c["rot"]), math.sin(c["rot"])
        pintada = c["puerta"] or 0.0
        # Primero la puerta pintada en la fachada; si no se llega a ella o la
        # tapa otra casa, un lado. A igualdad de todo, aunque esté tapada.
        posibles = []
        for lado, dx, dy, (hx, hy) in (("S", pintada, c["h"] / 2, (0, 1)), ("E", c["w"] / 2, 0, (1, 0)),
                                       ("O", -c["w"] / 2, 0, (-1, 0)), ("N", 0, -c["h"] / 2, (0, -1))):
            ux = round(c["x"] + dx * cos - dy * sen)
            uy = round(c["y"] + dx * sen + dy * cos)
            pasos = [d for d in sorted(range(14, 37), key=lambda d: abs(d - 24)) if se_llega(ux + hx * d, uy + hy * d)]
            if pasos:
                oculta = tapado(ux + hx * pasos[0], uy + hy * pasos[0])
                posibles.append((oculta, len(posibles), lado, ux, uy, hx, hy, pasos))
        if not posibles:
            raise SystemExit(f"{casa}: no hay por dónde entrar")
        oculta, _, lado, ux, uy, hx, hy, pasos = min(posibles)
        if oculta:
            print(f"{casa}: su puerta queda detrás de otra casa")
        ux, uy = ux - hy * CORRIDA.get(casa, 0), uy + hx * CORRIDA.get(casa, 0)
        px, py = ux + hx * pasos[0], uy + hy * pasos[0]
        if lado != "S":
            print(f"{casa}: se entra por el lado {lado}")
        lineas.append(f'        Puerta(zona: "{casa}", x: {px}, y: {py}, umbral: ({ux}, {uy}), lado: "{lado}", '
                      f"angulo: {math.atan2(hy, hx):.3f}, interior: None),\n")
    sin_ellas = [linea for linea in zonas.splitlines(keepends=True)
                 if not any(f'Puerta(zona: "{casa}"' in linea for casa in CASAS if casa not in YA_CON_PUERTA)]
    texto = "".join(sin_ellas)
    corte = texto.index("    ],\n", texto.index("    puertas: ["))
    (mapa / "zonas.ron").write_text(texto[:corte] + "".join(lineas) + texto[corte:], encoding="utf-8")
    print(f"{len(lineas)} puertas puestas")


if __name__ == "__main__":
    poner_puertas(Path(sys.argv[1]))
