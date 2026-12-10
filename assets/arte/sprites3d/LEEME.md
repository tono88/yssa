# Un solo narrador en todas las vistas

Estos sprites salen del mismo modelo 3D que el narrador de perfil, en mancha suelta: es la regla «el viajero no cambia». Se generan con `tools/arte/3d/sprites3d.py`.

## personajes_128.png y personajes_64.png

Sustituyen a `assets/arte/sprites/personajes_*.png`, con la misma rejilla, los mismos índices y el mismo `personajes_*.ron`.

Filas rehechas desde el 3D:

| Filas | Contenido |
|---|---|
| 0-8 | El narrador: reposo y caminar en las cuatro direcciones, y `gesto_mira_reloj` |
| 9-10 | Clara (siempre con Noa). En la fila 10, `gesto_saluda`, ahora mece a Noa a compás. Conviene renombrarla `gesto_mecer` |
| 11-12 | Ari. En la fila 12, `gesto_estira_cordel` es el cordel con nudos |
| 13-14 | Edda (índices 52 y 56). En la fila 14, `gesto_en_jarras` es ahora alisar el mantel con la palma. Conviene renombrarla `gesto_alisar` |
| 15-16 | Ilse (índices 60 y 64). En la fila 16, `gesto_acomoda_lentes` es ahora cuadrar los legajos. Conviene renombrarla `gesto_legajos` |
| 17-18 | Emil (índices 68 y 72). En la fila 18, `gesto_bebe` es ahora la taza vacía; el nombre sigue valiendo |
| 19-20 | Mara (índices 76 y 80). En la fila 20, `gesto_brazos_cruzados` es ahora escuchar la pared con la palma. Conviene renombrarla `gesto_escuchar` |
| 23-24 | Bruno (índices 92 y 96). En la fila 24, `gesto_senala_lista` es ahora saludar a alguien que pasa. Conviene renombrarla `gesto_saluda` |
| 21-22 | Joel (índices 84 y 88). En la fila 22, `gesto_hombros` es ahora el nudo que hace y deshace con una mano. Conviene renombrarla `gesto_nudo` |

Todo el elenco del mapa sale ya del modelo 3D.

**Ancla:** los pies están en (64, 117) en el cuadro de 128 y en (32, 58) en el de 64. La sombra de contacto ya viene en el sprite.

La cámara cenital es la misma de las hojas de reposo (`assets/arte/personajes/<id>/reposo/cenital_*`). Esas hojas sirven en el mapa para las animaciones de reposo más largas.

## narrador_espaldas_256.png y narrador_espaldas_512.png

Sustituyen a las de `assets/arte/percepcion/`, con el mismo formato: 2 cuadros en los que el narrador respira. Los pies están en (128, 246) y en (256, 492).

## Siluetas propias (2026-12-10)

Filas 9-12 y 21-22 rehechas: Clara con falda larga y paso corto, Ari con mochila y pelo revuelto, Joel con
sombrero, espalda cargada y hombros anchos. Fila 14 (Edda) y 22 (Joel): gestos más amplios, legibles a 75 px
(Edda alisa el mantel en jarras; Joel aprieta el nudo de dos tirones con los codos abiertos). Mismas filas e índices.
Filas 15-20 y 23-24 (Ilse, Emil, Mara, Bruno) también rehechas con su silueta: legajos, abrigo con manos en los
bolsillos, chaleco abierto y tablilla. Orla no tiene filas en el atlas: su silueta (cesto) está en el perfil y el reposo.
