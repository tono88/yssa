#!/usr/bin/env python3
"""Pinta con números los sonidos del juego y los deja en assets/sonido/.

    python3 tools/sonido.py              # todos
    python3 tools/sonido.py aviso nudo   # solo esos

Todo se sintetiza aquí: no hay grabaciones ni muestras de nadie, así que no
hay licencias que atender. Para cambiar un sonido se toca su función y se
vuelve a pasar el guion; cuándo suena y cuánto lo dice
crates/yssa_game/src/sonido.rs. Hace falta numpy y ffmpeg (con libvorbis).

El instrumento es siempre el mismo, una lámina de madera pulsada, y las notas
salen de una sola escala: así lo que avisa, lo que se apunta y el tema
suenan al mismo sitio.
"""

import subprocess
import sys
from pathlib import Path

import numpy as np

HZ = 44_100
SALIDA = Path(__file__).resolve().parent.parent / "assets" / "sonido"
# Re mayor pentatónica, en semitonos desde el re de en medio.
RE = 293.66
ESCALA = (0, 2, 4, 7, 9)
AZAR = np.random.default_rng(496)


def nota(grado):
    """La nota de un grado de la escala; 5 es el re de la octava siguiente."""
    octava, g = divmod(grado, 5)
    return RE * 2 ** (octava + ESCALA[g] / 12)


def t(segundos):
    return np.arange(int(segundos * HZ)) / HZ


def silencio(segundos):
    return np.zeros(int(segundos * HZ))


def poner(pista, sonido, en, cuanto=1.0, vuelta=False):
    """Suma `sonido` en el segundo `en`. Con `vuelta`, lo que se sale por el
    final entra por el principio: así un fondo no tiene costura."""
    i = int(en * HZ)
    if vuelta:
        np.add.at(pista, (i + np.arange(len(sonido))) % len(pista), sonido * cuanto)
        return
    n = min(len(sonido), len(pista) - i)
    if n > 0:
        pista[i : i + n] += sonido[:n] * cuanto


def ruido(segundos, color=None, bajo=0.0, alto=HZ / 2, borde=0.35):
    """Ruido filtrado en frecuencia, que empalma consigo mismo. `color` es la
    caída por octava en dB (3, rosa; 6, pardo)."""
    n = int(segundos * HZ)
    f = np.fft.rfftfreq(n, 1 / HZ)
    peso = np.zeros_like(f)
    peso[1:] = (f[1:] / 1000) ** (-(color or 0) / 6.02)
    for corte, signo in ((bajo, 1), (alto, -1)):
        if 0 < corte < HZ / 2:
            x = np.full_like(f, -20.0)
            x[1:] = np.log2(f[1:] / corte) / borde
            peso *= 1 / (1 + np.exp(np.clip(-signo * x, -60, 60)))
    fase = np.exp(2j * np.pi * AZAR.random(len(f)))
    x = np.fft.irfft(peso * fase, n)
    return x / (np.abs(x).max() + 1e-9)


def oleaje(segundos, periodos, minimo=0.3):
    """Sube y baja despacio, y acaba donde empezó."""
    x = t(segundos) / segundos * 2 * np.pi
    y = sum(np.sin(k * x + AZAR.random() * 6.28) / (1 + i) for i, k in enumerate(periodos))
    y = (y - y.min()) / (y.max() - y.min())
    return minimo + (1 - minimo) * y


def golpe(segundos, ataque, caida):
    x = t(segundos)
    return np.minimum(x / ataque, 1) * np.exp(-np.maximum(x - ataque, 0) / caida)


def lamina(hz, dura=1.6, brillo=0.35):
    """Una lámina de madera pulsada: el tono, dos armónicos que se apagan
    antes y el toque del dedo."""
    x = t(dura * 1.6)
    s = np.sin(2 * np.pi * hz * x) * np.exp(-x / (dura * 0.34))
    s += brillo * np.sin(2 * np.pi * hz * 2.01 * x) * np.exp(-x / (dura * 0.16))
    s += brillo * 0.45 * np.sin(2 * np.pi * hz * 5.4 * x) * np.exp(-x / 0.05)
    s *= np.minimum(x / 0.003, 1)
    dedo = ruido(0.03, 3, 400, 3000) * golpe(0.03, 0.001, 0.006)
    poner(s, dedo, 0, 0.25)
    return s


def sala(s, cola=0.9, cuanto=0.25, vuelta=False):
    """Un poco de sitio alrededor: ecos sueltos que se apagan."""
    fin = s if vuelta else np.concatenate([s, silencio(cola)])
    y = fin.copy()
    for i in range(14):
        en = 0.017 + cola * (i / 14) ** 1.3 + AZAR.random() * 0.012
        g = cuanto * np.exp(-3.2 * en / cola) * (1 if i % 2 else -1)
        n = int(en * HZ)
        if vuelta:
            y += np.roll(fin, n) * g
        else:
            y[n:] += fin[:-n] * g
    return y


# --- los efectos -----------------------------------------------------------


def paso():
    s = ruido(0.16, 4, 90, 900) * golpe(0.16, 0.006, 0.028)
    x = t(0.16)
    s += 0.6 * np.sin(2 * np.pi * (92 * x - 90 * x**2)) * golpe(0.16, 0.004, 0.03)
    poner(s, ruido(0.09, 2, 900, 3200) * golpe(0.09, 0.012, 0.02), 0.03, 0.16)
    return s


def roca():
    s = ruido(0.14, 2, 250, 2400) * golpe(0.14, 0.002, 0.016)
    x = t(0.14)
    s += 0.5 * np.sin(2 * np.pi * 148 * x) * golpe(0.14, 0.002, 0.024)
    return sala(s, 0.35, 0.28)


def cuerda():
    x = t(0.34)
    hz = 170 + 60 * AZAR.random() + 40 * np.sin(2 * np.pi * 5 * x)
    fibra = np.sign(np.sin(2 * np.pi * np.cumsum(hz) / HZ)) * 0.18
    s = (fibra + ruido(0.34, 3, 300, 1800)) * golpe(0.34, 0.06, 0.07)
    return s


def salto():
    return ruido(0.26, 2, 350, 1600) * golpe(0.26, 0.05, 0.05)


def caida():
    s = ruido(0.3, 4, 60, 700) * golpe(0.3, 0.003, 0.05)
    x = t(0.3)
    s += np.sin(2 * np.pi * (84 * x - 70 * x**2)) * golpe(0.3, 0.003, 0.06)
    return sala(s, 0.3, 0.2)


def aguada():
    """Una pincelada muy mojada, de lado a lado del papel."""
    d = 1.1
    x = t(d)
    s = ruido(d, 2, 250, 2600) * np.sin(np.pi * x / d) ** 2
    s += 0.5 * ruido(d, 1, 1800, 6000) * np.sin(np.pi * x / d) ** 6
    for _ in range(7):
        poner(s, gota(500 + 700 * AZAR.random()), 0.3 + 0.6 * AZAR.random(), 0.12)
    return s


def gota(hz):
    x = t(0.09)
    return np.sin(2 * np.pi * (hz * x + hz * 2.2 * x**2)) * golpe(0.09, 0.002, 0.018)


def cruce():
    """El papel en blanco: el tiempo se ensancha. Dos notas graves que
    aparecen y se van, sin golpe."""
    d = 3.0
    x = t(d)
    e = np.sin(np.pi * np.minimum(x / d, 1)) ** 2
    s = sum(
        np.sin(2 * np.pi * hz * x + 0.4 * np.sin(2 * np.pi * 0.7 * x + i)) * g
        for i, (hz, g) in enumerate(((nota(-10), 1), (nota(-7), 0.6), (nota(-5), 0.4)))
    )
    return s * e + 0.25 * ruido(d, 4, 80, 900) * e**2


def lapiz():
    """Dos trazos cortos sobre papel."""
    s = silencio(0.42)
    for en in (0.0, 0.17 + 0.04 * AZAR.random()):
        d = 0.11 + 0.05 * AZAR.random()
        trazo = ruido(d, 0, 1500, 5200) * np.sin(np.pi * t(d) / d)
        trazo *= 0.7 + 0.3 * np.sin(2 * np.pi * 70 * t(d))
        poner(s, trazo, en)
    return s


def ficha():
    s = silencio(1.4)
    poner(s, lamina(nota(5), 1.0), 0.0)
    poner(s, lamina(nota(7), 1.2), 0.11, 0.8)
    return sala(s)


def aviso():
    """Alguien te espera: tres notas que suben, como una puerta conocida."""
    s = silencio(2.0)
    for i, g in enumerate((3, 5, 8)):
        poner(s, lamina(nota(g), 1.7, 0.5), i * 0.17)
    return sala(s, 1.2, 0.3)


def perdido():
    """Pasó sin ti: las mismas dos primeras notas, al revés y abajo."""
    s = silencio(1.9)
    for i, g in enumerate((0, -2)):
        poner(s, lamina(nota(g), 1.9, 0.15), i * 0.32)
    return sala(s, 1.2, 0.3)


def pagina():
    d = 0.42
    x = t(d) / d
    s = ruido(d, 1, 700, 7000) * (np.sin(np.pi * x) ** 3 + 0.5 * np.exp(-(((x - 0.8) / 0.05) ** 2)))
    return s


def nudo():
    """El cordel se tensa y las dos notas de la pareja suenan juntas."""
    s = silencio(1.5)
    poner(s, cuerda(), 0.0, 0.5)
    poner(s, lamina(nota(2), 1.5), 0.2)
    poner(s, lamina(nota(5), 1.5), 0.22, 0.9)
    return sala(s)


def no_encaja():
    s = silencio(0.7)
    for en in (0.0, 0.13):
        poner(s, lamina(nota(-3) * 0.985, 0.35, 0.6), en)
    return s


def apertura():
    """Las piezas encajan: la escala entera se abre hacia arriba."""
    s = silencio(4.4)
    for i, g in enumerate((-5, 0, 2, 3, 5, 7, 8, 10)):
        poner(s, lamina(nota(g), 2.6, 0.4), i * 0.16 + (0.25 if g == 10 else 0), 0.8)
    x = t(4.4)
    s += 0.25 * np.sin(2 * np.pi * nota(-5) * x) * np.sin(np.pi * x / 4.4) ** 2
    return sala(s, 1.6, 0.35)


def silbo(hz, hasta, largo):
    """Una sílaba de pájaro: un tono fino que resbala."""
    x = t(largo)
    fase = np.cumsum(hz + (hasta - hz) * (x / largo) ** 1.4) / HZ
    return (np.sin(2 * np.pi * fase) + 0.18 * np.sin(4 * np.pi * fase)) * np.sin(np.pi * x / largo) ** 1.3


def trino():
    """Dos o tres sílabas y un remate, cada vez otras; lejos, entre casas."""
    s = silencio(1.3)
    en = 0.02
    base = nota(17 + int(AZAR.integers(0, 4)))
    for i in range(int(AZAR.integers(2, 5))):
        largo = 0.05 + 0.07 * AZAR.random()
        poner(s, silbo(base * (1 + 0.25 * AZAR.random()), base * (0.85 + 0.35 * AZAR.random()), largo), en, 0.8)
        en += largo + 0.03 + 0.06 * AZAR.random()
    poner(s, silbo(base * 1.2, base * 0.9, 0.17), en, 1.0)
    return sala(s, 0.7, 0.35)


def aleteo():
    """Un bando pequeño que se levanta: aire batido, cada vez más lejos."""
    s = silencio(0.95)
    for i in range(13):
        k = i / 13
        d = 0.05
        poner(s, ruido(d, 2, 350, 2600) * golpe(d, 0.012, 0.014), 0.01 + 0.85 * k**0.92 + 0.012 * AZAR.random(), (1 - k) ** 1.2)
    return s


def croar():
    """Una rana: dos golpes ásperos de garganta."""
    s = silencio(0.6)
    for en, hz in ((0.0, 176), (0.24, 158)):
        x = t(0.18)
        garganta = np.sign(np.sin(2 * np.pi * 31 * x)) * 0.5 + 0.5
        voz = sum(np.sin(2 * np.pi * hz * n * x) / n**0.8 for n in range(1, 8))
        poner(s, voz * garganta * np.sin(np.pi * x / 0.18) ** 0.7, en, 0.7)
    return sala(s, 0.4, 0.25)


def boton():
    return lamina(nota(5), 0.18, 0.2)


def bomba():
    """La palanca vieja: hierro que baja y agua que cede."""
    s = silencio(0.95)
    x = t(0.3)
    hierro = sum(np.sin(2 * np.pi * hz * x) / (i + 1) for i, hz in enumerate((214, 377, 611, 940)))
    poner(s, hierro * golpe(0.3, 0.002, 0.05), 0.0, 0.5)
    poner(s, ruido(0.3, 4, 60, 500) * golpe(0.3, 0.004, 0.06), 0.0, 1.0)
    for i in range(9):
        poner(s, gota(260 + 260 * AZAR.random()), 0.22 + i * 0.05, 0.4)
    poner(s, ruido(0.6, 3, 200, 1500) * np.sin(np.pi * t(0.6) / 0.6) ** 2, 0.2, 0.4)
    return s


def chapuzon():
    s = ruido(1.2, 3, 150, 3500) * golpe(1.2, 0.01, 0.2)
    for _ in range(16):
        poner(s, gota(280 + 600 * AZAR.random()), 0.1 + 0.8 * AZAR.random(), 0.25)
    return sala(s, 0.7, 0.25)


def balsa():
    s = silencio(2.6)
    for en in (0.0, 1.2):
        poner(s, ruido(1.2, 4, 120, 900) * np.sin(np.pi * t(1.2) / 1.2) ** 2, en, 0.8)
    poner(s, cuerda(), 0.25, 0.35)
    poner(s, cuerda(), 1.5, 0.3)
    return s


def alarma():
    """La alarma de una ruta, oída desde muy lejos."""
    s = silencio(1.0)
    for i in range(4):
        poner(s, lamina(nota(8 if i % 2 else 7), 0.3, 0.7), i * 0.13, 0.9 - i * 0.12)
    return sala(s, 1.0, 0.4)


def latido():
    """La inercia, cerca: dos golpes blandos y graves, como un reloj hondo."""
    s = silencio(0.55)
    x = t(0.3)
    for en, cuanto in ((0.0, 1.0), (0.17, 0.6)):
        poner(s, np.sin(2 * np.pi * (62 + 40 * np.exp(-x * 30)) * x) * golpe(0.3, 0.006, 0.06), en, cuanto)
        poner(s, lamina(nota(0), 0.2, 0.1), en, 0.08 * cuanto)
    return s


def se_apoya():
    """Algo enorme se posa. No pesa. Tarda."""
    d = 4.2
    x = t(d)
    e = np.minimum(x / 1.3, 1) ** 2 * np.exp(-np.maximum(x - 1.3, 0) / 0.8)
    s = np.sin(2 * np.pi * 46 * x) + 0.6 * np.sin(2 * np.pi * 69 * x)
    s += 1.1 * ruido(d, 5, 50, 420)
    return s * e


def tapa():
    s = ruido(0.6, 3, 150, 1400) * (0.6 + 0.4 * np.sin(2 * np.pi * 23 * t(0.6)))
    s *= np.sin(np.pi * t(0.6) / 0.6) ** 1.5
    poner(s, roca()[: int(0.15 * HZ)], 0.45, 0.8)
    return sala(s, 0.7, 0.3)


def puerta():
    """El picaporte y la hoja que cede: madera, corto y bajito."""
    s = np.zeros(int(0.5 * HZ))
    poner(s, roca()[: int(0.06 * HZ)], 0.0, 0.5)
    d = 0.34
    x = t(d)
    roce = ruido(d, 3, 180, 900) * (0.55 + 0.45 * np.sin(2 * np.pi * (15 * x + 14 * x**2)))
    poner(s, roce * np.sin(np.pi * x / d) ** 1.4, 0.07, 0.45)
    return sala(s, 0.4, 0.2)


def vuelve_la_luz():
    """La misma frase del aviso, despacio y al completo: es un ritmo."""
    s = silencio(4.6)
    for en in (0.0, 1.9):
        for i, g in enumerate((3, 5, 8, 10)):
            poner(s, lamina(nota(g), 2.4, 0.3), en + i * 0.3, 0.9 if en == 0 else 0.55)
    return sala(s, 1.6, 0.4)


# --- los fondos: dan la vuelta sin costura ---------------------------------


def murmullo():
    """Alguien habla y no se le entienden las palabras: unas pocas sílabas
    a boca casi cerrada. Cada vez sale una frase distinta; quién habla lo
    pone el juego con el tono."""
    silabas = int(AZAR.integers(3, 6))
    largos = 0.11 + 0.09 * AZAR.random(silabas)
    dura = float(largos.sum()) + 0.12
    n = int(dura * HZ)
    x = np.arange(n) / HZ
    # La entonación: baja un poco hacia el final, con un quiebro por sílaba.
    f0 = 148 * (1.06 - 0.12 * x / dura) + 3 * np.sin(2 * np.pi * 5.5 * x)
    en = 0.0
    forma = np.zeros(n)
    vocal = np.zeros((2, n))
    for largo in largos:
        a, b = int(en * HZ), int((en + largo) * HZ)
        m = b - a
        sube = max(1, int(m * 0.28))
        forma[a:b] = np.concatenate([np.linspace(0, 1, sube), np.linspace(1, 0.05, m - sube) ** 1.4])
        f0[a:b] *= 1 + 0.07 * (AZAR.random() - 0.5)
        # Dos formantes de vocal cerrada (u, o, a apagada, e).
        f1, f2 = [(320, 800), (430, 900), (600, 1150), (420, 1500)][int(AZAR.integers(0, 4))]
        vocal[0, a:b], vocal[1, a:b] = f1, f2
        en += largo
    fase = 2 * np.pi * np.cumsum(f0) / HZ
    fuente = sum(np.sin(k * fase) / k**1.15 for k in range(1, 16))
    # Los formantes: dos resonancias que siguen a la vocal de cada sílaba.
    s = np.zeros(n)
    for k in range(1, 16):
        hz = k * f0
        peso = sum(np.exp(-((hz - vocal[i]) / (110 + 60 * i)) ** 2) for i in range(2))
        s += (0.12 + peso) * np.sin(k * fase) / k**0.9
    s = (0.35 * fuente + s) * forma
    s += 0.04 * ruido(dura, 2, 1500, 4200)[:n] * forma
    return sala(s, 0.25, 0.12)


def pajaro(hz):
    d = 0.09 + 0.08 * AZAR.random()
    x = t(d)
    sube = hz * (1 + 0.25 * np.sin(np.pi * x / d) * (1 if AZAR.random() > 0.4 else -0.6))
    return np.sin(2 * np.pi * np.cumsum(sube) / HZ) * np.sin(np.pi * x / d) ** 2


def ambiente_valle():
    d = 32.0
    s = ruido(d, 3.5, 120, 1300) * oleaje(d, (1, 3, 5))
    s += 0.25 * ruido(d, 1, 1500, 5000) * oleaje(d, (2, 5, 7), 0.05) ** 2
    for _ in range(9):
        en, hz = AZAR.random() * d, 1900 + 1500 * AZAR.random()
        lejos = 0.03 + 0.05 * AZAR.random()
        for i in range(AZAR.integers(2, 5)):
            poner(s, pajaro(hz * (1 + 0.05 * i)), en + i * 0.16, lejos, True)
    return sala(s, 0.8, 0.12, True)


def ambiente_grieta():
    d = 30.0
    s = ruido(d, 5, 60, 420) * oleaje(d, (1, 2, 5), 0.35)
    # El hueco canta un poco con el viento.
    for hz, k in ((nota(-10), (2, 3)), (nota(-7), (1, 4))):
        s += 0.35 * ruido(d, 0, hz * 0.985, hz * 1.015, 0.01) * oleaje(d, k, 0.0) ** 2
    for _ in range(4):
        poner(s, roca(), AZAR.random() * d, 0.05, True)
    return sala(s, 1.4, 0.3, True)


def ambiente_galerias():
    d = 28.0
    s = 0.6 * ruido(d, 5, 50, 260) * oleaje(d, (1, 2), 0.6)
    s += 0.12 * ruido(d, 2, 500, 1800) * oleaje(d, (1, 3), 0.4)
    for _ in range(17):
        eco = sala(np.concatenate([gota(420 + 800 * AZAR.random()), silencio(0.5)]), 1.3, 0.5)
        poner(s, eco, AZAR.random() * d, 0.10 + 0.22 * AZAR.random(), True)
    return s


def ambiente_ellos():
    """El tiempo de ellos: casi una sola nota, que respira muy despacio."""
    d = 36.0
    x = t(d)
    s = np.zeros_like(x)
    for i, (g, cuanto) in enumerate(((-15, 1.0), (-10, 0.8), (-8, 0.35), (-7, 0.4), (-5, 0.2))):
        # Un número entero de vueltas: el final empalma con el principio.
        hz = round(nota(g) * d) / d
        s += cuanto * np.sin(2 * np.pi * hz * x) * oleaje(d, (1 + i % 3, 2 + i), 0.25)
    s /= np.abs(s).max()
    return s + 0.35 * ruido(d, 5, 50, 500) * oleaje(d, (1, 2), 0.4)


# --- la música del Valle, por capas -------------------------------------------
#
# Cinco pistas del mismo largo que dan la vuelta sin costura y suenan a la
# vez. La primera está siempre; las demás entran según se llena el cuaderno
# (crates/yssa_game/src/sonido.rs). Todas salen de las mismas seis frases.

PULSO = 0.62
FRASES = [
    # (pulso, grado, fuerza)
    [(0, 0, 0.9), (1.5, 3, 0.7), (2, 5, 0.9), (4, 4, 0.7), (6, 2, 0.8)],
    [(0, 0, 0.8), (1.5, 3, 0.7), (2, 7, 0.9), (4, 5, 0.7), (6, 3, 0.7)],
    [(0, 2, 0.8), (1, 5, 0.6), (2, 8, 0.9), (3.5, 7, 0.6), (4, 5, 0.7), (6, 4, 0.7)],
    [(0, 0, 0.8), (1.5, 2, 0.6), (3, 3, 0.7), (6, 0, 0.8)],
    [(0, 0, 0.8), (1.5, 3, 0.7), (2, 5, 0.8), (4, 7, 0.8), (5, 8, 0.6), (6, 10, 0.7)],
    [(0, 7, 0.6), (2, 5, 0.6), (4, 3, 0.7), (7, 2, 0.6)],
]
GRAVES = (-5, -7, -8, -5, -7, -10)
LARGO_DE_MUSICA = len(FRASES) * 10 * PULSO


def soplo(hz, dura):
    """Una flauta de caña: la nota con un poco de aire y un temblor lento."""
    x = t(dura)
    tiembla = 1 + 0.004 * np.sin(2 * np.pi * 4.6 * x) * np.minimum(x / 0.5, 1)
    fase = 2 * np.pi * np.cumsum(hz * tiembla) / HZ
    s = np.sin(fase) + 0.18 * np.sin(2 * fase) + 0.05 * np.sin(3 * fase)
    s += 0.08 * ruido(dura, 2, 900, 3200)[: len(x)]
    return s * np.minimum(x / 0.14, 1) * np.minimum((dura - x) / 0.5, 1) ** 1.5


def colchon(hz, dura):
    """Un acorde tenido que entra y se va despacio, como aire en un tubo ancho."""
    x = t(dura)
    s = sum(np.sin(2 * np.pi * hz * d * x + f) for d, f in ((1.0, 0.0), (1.003, 1.1), (0.5, 0.4), (1.498, 2.0)))
    return s * np.minimum(x / 1.8, 1) * np.minimum((dura - x) / 2.2, 1)


def musica(capa):
    s = silencio(LARGO_DE_MUSICA)
    for i, (frase, grave) in enumerate(zip(FRASES, GRAVES)):
        en = i * 10 * PULSO
        if capa == 1:
            # La mano sola sobre la lámina: la melodía y su bajo.
            poner(s, lamina(nota(grave), 4.0, 0.12), en, 0.75, True)
            poner(s, lamina(nota(grave + 3), 3.2, 0.1), en + 5 * PULSO, 0.4, True)
            for p, g, f in frase:
                poner(s, lamina(nota(g), 2.4, 0.28), en + p * PULSO + 0.018 * AZAR.random(), 0.6 * f, True)
        elif capa == 2:
            # El aire: un acorde tenido por frase.
            for g, cuanto in ((grave, 1.0), (grave + 2, 0.6), (grave + 5, 0.45)):
                poner(s, colchon(nota(g), 10 * PULSO + 2.0), en, cuanto, True)
        elif capa == 3:
            # Otra voz: contesta a la lámina en los huecos, más arriba.
            for p, g, largo in ((3, frase[2][1] + 2, 2.2), (7.5, frase[-1][1] + 5, 2.6)):
                poner(s, soplo(nota(g), largo * PULSO + 0.6), en + p * PULSO, 0.8, True)
        elif capa == 4:
            # Un goteo de notas altas, dos por pulso, que deja aire en dos frases.
            if i in (2, 5):
                continue
            acorde = [grave + 10, grave + 12, grave + 13, grave + 15]
            for k in range(20):
                g = acorde[(k * 3 + i) % 4]
                fuerza = 0.5 + 0.3 * (k % 4 == 0)
                poner(s, lamina(nota(g), 0.9, 0.18), en + k * PULSO / 2 + 0.012 * AZAR.random(), fuerza, True)
        else:
            # El paso: un tambor de piel muy quedo y una semilla que se agita.
            for p, cuanto in ((0, 1.0), (5, 0.7), (7.5, 0.45)):
                x = t(0.5)
                piel = np.sin(2 * np.pi * (78 * x - 26 * x**2)) * golpe(0.5, 0.004, 0.12)
                poner(s, piel, en + p * PULSO, cuanto, True)
            for k in range(10):
                if k % 5 in (1, 3):
                    poner(s, ruido(0.12, 2, 2500, 7000) * golpe(0.12, 0.02, 0.03), en + k * PULSO, 0.22, True)
            poner(s, lamina(nota(grave - 5), 5.0, 0.05), en, 0.9, True)
    return sala(s, 1.8, 0.3 if capa != 2 else 0.15, vuelta=True)


def tocan():
    """Los viejos de la plaza (círculo 6): una flauta que da vueltas a la misma
    tonada y un tambor de mano. Se oye solo al acercarse."""
    s = silencio(32 * PULSO)
    tonada = [
        [(0, 7, 1.5), (1.5, 8, 0.5), (2, 9, 1.5), (4, 8, 1), (5, 7, 1), (6, 5, 1.8)],
        [(0, 7, 1.5), (1.5, 8, 0.5), (2, 10, 1.5), (4, 9, 1), (5, 8, 1), (6, 7, 1.8)],
        [(0, 10, 1), (1, 9, 1), (2, 8, 1.5), (4, 9, 1), (5, 8, 0.5), (5.5, 7, 0.5), (6, 6, 1.8)],
        [(0, 5, 1.5), (1.5, 6, 0.5), (2, 7, 1.5), (4, 6, 1), (5, 5, 2.6)],
    ]
    for i, frase in enumerate(tonada):
        for p, g, largo in frase:
            poner(s, soplo(nota(g), largo * PULSO + 0.12), (i * 8 + p) * PULSO + 0.02 * AZAR.random(), 0.8, True)
        for k, cuanto in ((0, 1.0), (1.5, 0.45), (3, 0.7), (4, 0.9), (5.5, 0.45), (7, 0.6)):
            x = t(0.35)
            piel = np.sin(2 * np.pi * (118 * x - 40 * x**2)) * golpe(0.35, 0.003, 0.08)
            poner(s, piel, (i * 8 + k) * PULSO + 0.015 * AZAR.random(), 0.9 * cuanto, True)
    return sala(s, 1.2, 0.18, vuelta=True)


SONIDOS = {
    "paso_1": paso, "paso_2": paso, "paso_3": paso,
    "roca_1": roca, "roca_2": roca, "roca_3": roca,
    "cuerda_1": cuerda, "cuerda_2": cuerda,
    "salto": salto, "caida": caida, "aguada": aguada, "cruce": cruce,
    "nota_1": lapiz, "nota_2": lapiz, "ficha": ficha, "aviso": aviso, "perdido": perdido,
    "pagina": pagina, "nudo": nudo, "no_encaja": no_encaja, "apertura": apertura, "boton": boton,
    "bomba": bomba, "chapuzon": chapuzon, "balsa": balsa,
    "alarma": alarma, "latido": latido, "se_apoya": se_apoya, "tapa": tapa, "puerta": puerta, "vuelve_la_luz": vuelve_la_luz,
    "ambiente_valle": ambiente_valle, "ambiente_grieta": ambiente_grieta,
    "ambiente_galerias": ambiente_galerias, "ambiente_ellos": ambiente_ellos,
    "musica_1": lambda: musica(1), "musica_2": lambda: musica(2), "musica_3": lambda: musica(3),
    "musica_4": lambda: musica(4), "musica_5": lambda: musica(5),
    "murmullo_1": murmullo, "murmullo_2": murmullo, "murmullo_3": murmullo, "murmullo_4": murmullo,
    "musica_de_la_plaza": tocan,
    "trino_1": trino, "trino_2": trino, "trino_3": trino, "aleteo": aleteo, "croar": croar,
}  # fmt: skip


def fuerza(s):
    """La media de los 400 ms más fuertes, en dB."""
    n = min(int(0.4 * HZ), len(s))
    suma = np.concatenate([[0], np.cumsum(s**2)])
    media = (suma[n:] - suma[:-n]) / n
    return 10 * np.log10(np.max(media) + 1e-12)


def igualar(s, es_fondo):
    """Todos a la misma fuerza y con sitio arriba, para que el nivel de cada
    uno lo ponga solo la tabla del juego."""
    s = s - s.mean()
    s = s * 10 ** (((-20 if es_fondo else -16) - fuerza(s)) / 20)
    pico = np.abs(s).max()
    if pico > 0.85:
        s = s * 0.85 / pico
    if not es_fondo:
        n = min(int(0.02 * HZ), len(s))
        s[-n:] *= np.linspace(1, 0, n)
    return s


def escribir(nombre, s):
    datos = (s * 32767).astype("<i2").tobytes()
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(HZ), "-ac", "1", "-i", "-",
         "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
         "-c:a", "libvorbis", "-q:a", "3", str(SALIDA / f"{nombre}.ogg")],
        input=datos, check=True,
    )  # fmt: skip


def main():
    global AZAR
    SALIDA.mkdir(parents=True, exist_ok=True)
    for nombre in sys.argv[1:] or SONIDOS:
        # Cada sonido con su propio azar: rehacer uno no cambia los demás.
        AZAR = np.random.default_rng(list(nombre.encode()))
        fondo = nombre.startswith(("ambiente_", "musica_"))
        s = igualar(SONIDOS[nombre](), fondo)
        costura = abs(s[0] - s[-1]) / (np.abs(np.diff(s)).max() + 1e-9) if fondo else 0
        escribir(nombre, s)
        kb = (SALIDA / f"{nombre}.ogg").stat().st_size / 1024
        print(f"{nombre:18} {len(s) / HZ:5.1f} s  {fuerza(s):6.1f} dB  pico {np.abs(s).max():.2f}"
              f"  {kb:5.0f} KB" + (f"  costura {costura:.2f}" if fondo else ""))


if __name__ == "__main__":
    main()
