"""Personajes pintados a mancha suelta (referencia de Ana, 2026-12-08): de espaldas,
sin contorno, proporciones esbeltas, valores oscuros, blancos reservados y sombra larga."""
from estilo_svg import PALETA as P

def _m(d, col, op=1.0):
    return f'<path d="{d}" fill="{col}" opacity="{op}"/>'

def _pin(d, col, w, op=.6):
    return f'<path d="{d}" fill="none" stroke="{col}" stroke-width="{w}" stroke-linecap="round" opacity="{op}"/>'

def _grupo(x, y, s, sombra, base, oscuro, pinceladas, luces, extra=''):
    return (f'<g transform="translate({x:.1f},{y:.1f}) scale({s})">'
            f'<g filter="url(#aguada-m)" style="mix-blend-mode:multiply">{sombra}</g>'
            f'<g filter="url(#pincel)">{base}</g>'
            f'<g filter="url(#pincel)" style="mix-blend-mode:multiply">{oscuro}</g>'
            f'<g filter="url(#pincel-seco)" style="mix-blend-mode:multiply">{pinceladas}</g>'
            f'<g filter="url(#pincel-seco)">{luces}</g>{extra}</g>')

PIEL = '#d9a07c'

def narrador(x, y, s=1.0):
    """De espaldas, de la mano de Ari (a su izquierda); la otra mano atrás con el reloj."""
    ocre, ocre_o = '#b48238', '#6e4a1f'; jean, jean_o = '#5f7fa8', '#2f4566'; pelo = '#4a2f1d'
    sombra = _m('M-46,-8 C-10,-14 30,-14 48,-6 C110,18 190,44 236,62 C200,70 150,66 96,52 C40,38 -20,20 -46,-8 Z', '#6b5a86', .75)
    base = ''.join([
        _m('M-40,-190 C-42,-130 -41,-70 -39,-14 L-15,-12 C-13,-70 -8,-122 -2,-152 C4,-122 9,-70 13,-16 L37,-18 C40,-74 42,-130 40,-190 Z', jean),
        _m('M-10,-336 C-36,-334 -55,-322 -59,-298 C-63,-260 -61,-220 -57,-180 C-30,-172 30,-172 55,-182 C59,-222 61,-262 57,-298 C53,-322 34,-334 12,-336 Z', ocre),
        _m('M-52,-314 C-64,-290 -72,-250 -78,-214 C-80,-202 -84,-190 -86,-182 L-72,-176 C-68,-190 -64,-206 -60,-224 C-55,-256 -48,-286 -44,-302 Z', ocre),
        _m('M50,-312 C63,-288 66,-256 60,-232 C56,-220 42,-212 24,-212 L22,-226 C36,-228 46,-238 48,-254 C50,-274 46,-294 42,-304 Z', ocre),
        _m('M-7,-346 L9,-346 L10,-330 L-8,-330 Z', PIEL),
        _m('M-23,-368 C-25,-390 -11,-401 4,-401 C21,-401 29,-389 27,-368 C26,-354 18,-344 4,-343 C-10,-344 -22,-354 -23,-368 Z', pelo),
        _m('M-24,-364 C-28,-366 -29,-356 -25,-352 Z M28,-364 C32,-366 33,-356 29,-352 Z', PIEL),
        _m('M-88,-184 C-92,-172 -86,-164 -78,-166 C-72,-168 -72,-176 -74,-182 Z', PIEL),
        _m('M14,-226 C8,-222 8,-212 16,-210 C26,-208 32,-216 28,-224 Z', PIEL),
        _m('M-40,-16 C-46,-10 -44,-2 -30,-1 C-18,0 -12,-6 -14,-14 Z M14,-18 C10,-10 14,-2 28,-2 C42,-2 44,-10 38,-18 Z', '#3a2a22'),
    ])
    oscuro = ''.join([
        _m('M16,-334 C38,-328 52,-318 56,-298 C60,-260 59,-222 55,-184 C42,-180 32,-178 22,-178 C30,-220 32,-272 16,-334 Z', ocre_o, .55),
        _m('M-2,-152 C4,-122 9,-70 13,-16 L24,-16 C22,-70 18,-124 10,-164 Z', jean_o, .7),
        _m('M28,-188 C34,-130 36,-74 34,-18 L37,-18 C40,-74 42,-130 40,-190 Z', jean_o, .55),
        _m('M8,-400 C22,-398 29,-386 27,-368 C26,-354 18,-344 8,-343 C16,-358 18,-382 8,-400 Z', '#24150c', .6),
    ])
    pinceladas = ''.join([
        _pin('M0,-330 C0,-280 2,-230 0,-182', ocre_o, 3, .45),
        _pin('M-44,-250 C-34,-236 -24,-228 -10,-224', ocre_o, 3, .35),
        _pin('M-30,-176 C-10,-172 14,-172 36,-178', ocre_o, 4, .5),
        _pin('M-34,-120 C-30,-100 -28,-80 -28,-60', jean_o, 3, .35),
        _pin('M-16,-370 C-10,-384 2,-392 14,-390', '#24150c', 2.5, .5),
    ])
    luces = ''.join([
        _pin('M-50,-300 C-44,-312 -30,-322 -14,-326', '#f3dcae', 5, .7),
        _pin('M-30,-170 C-31,-120 -30,-70 -29,-30', '#b9cbe3', 4, .6),
    ])
    reloj = '<circle cx="20" cy="-218" r="4.5" fill="#f2c46a"/><circle cx="19" cy="-219.5" r="1.5" fill="#fff8de"/>'
    return _grupo(x, y, s, sombra, base, oscuro, pinceladas, luces, reloj)

def ari(x, y, s=1.0):
    """De espaldas; la mano derecha sube a la del narrador, la izquierda sujeta el cordel."""
    azul, azul_o = '#8db7da', '#4f7ba6'; beige, beige_o = '#cdb894', '#8f7a57'; pelo = '#6d4529'
    sombra = _m('M-30,-6 C-6,-10 20,-10 32,-4 C70,12 120,28 150,40 C120,46 86,42 54,34 C18,24 -14,12 -30,-6 Z', '#6b5a86', .7)
    base = ''.join([
        _m('M-27,-116 C-28,-80 -27,-42 -25,-10 L-8,-9 C-6,-42 -4,-72 0,-92 C4,-72 6,-42 8,-10 L25,-10 C27,-42 28,-80 27,-116 Z', beige),
        _m('M-6,-206 C-24,-204 -35,-196 -37,-180 C-39,-156 -37,-134 -35,-112 C-14,-106 14,-106 35,-112 C37,-134 37,-158 35,-180 C33,-196 22,-204 6,-206 Z', azul),
        _m('M28,-198 C36,-192 42,-184 46,-174 L38,-168 C34,-176 30,-182 24,-188 Z', azul),
        _m('M-30,-196 C-38,-172 -42,-150 -44,-128 L-36,-126 C-32,-148 -28,-170 -24,-188 Z', azul),
        _m('M-5,-214 L7,-214 L7,-204 L-5,-204 Z', PIEL),
        _m('M-17,-226 C-19,-242 -7,-250 3,-250 C16,-250 22,-240 21,-226 C20,-216 13,-210 2,-210 C-8,-210 -16,-216 -17,-226 Z', pelo),
        _m('M-46,-130 C-50,-122 -46,-116 -40,-118 C-36,-120 -36,-126 -38,-130 Z', PIEL),
        _m('M38,-174 C38,-166 44,-164 48,-168 C50,-172 48,-178 44,-178 Z', PIEL),
        _m('M-26,-12 C-30,-6 -28,0 -18,0 C-10,0 -6,-4 -8,-10 Z M8,-12 C6,-6 9,0 18,0 C28,0 30,-6 26,-12 Z', '#5a3a28'),
        _m('M10,-104 C8,-112 14,-118 18,-116 C22,-114 22,-106 20,-100 Z', '#c8473a'),
    ])
    oscuro = ''.join([
        _m('M10,-204 C26,-200 34,-192 35,-178 C37,-156 37,-132 35,-112 C28,-110 22,-108 18,-108 C22,-140 22,-180 10,-204 Z', azul_o, .5),
        _m('M0,-92 C4,-72 6,-42 8,-10 L16,-10 C14,-44 10,-76 6,-100 Z', beige_o, .6),
        _m('M8,-250 C18,-248 22,-238 21,-226 C20,-216 14,-211 8,-210 C14,-222 14,-238 8,-250 Z', '#3e2716', .55),
    ])
    pinceladas = ''.join([
        _pin('M-30,-114 C-10,-110 14,-110 32,-114', azul_o, 3, .45),
        _pin('M-6,-250 C-2,-258 4,-262 10,-262', pelo, 2.5, .8),
    ])
    luces = _pin('M-30,-182 C-26,-194 -16,-200 -4,-202', '#e8f3fb', 4, .7)
    return _grupo(x, y, s, sombra, base, oscuro, pinceladas, luces)

def vecino(x, y, col, s=1.0):
    """Figurilla del Valle a mancha, sin contorno."""
    return (f'<g transform="translate({x:.1f},{y:.1f}) scale({s})">'
            f'<g filter="url(#aguada-s)" style="mix-blend-mode:multiply"><path d="M-8,0 C20,4 46,14 60,20 C40,22 10,14 -8,0 Z" fill="#6b5a86" opacity=".6"/></g>'
            f'<g filter="url(#pincel)"><path d="M-11,0 C-13,-22 -12,-40 -2,-48 L4,-48 C13,-40 13,-22 11,0 Z" fill="{col}"/>'
            f'<path d="M-8,-56 C-8,-64 8,-64 8,-56 C8,-50 4,-47 0,-47 C-4,-47 -8,-50 -8,-56 Z" fill="#5a3b26"/></g>'
            f'<g filter="url(#pincel)" style="mix-blend-mode:multiply"><path d="M2,-46 C10,-38 11,-20 9,0 L4,0 C6,-20 6,-36 2,-46 Z" fill="#2f2a3a" opacity=".45"/></g></g>')
