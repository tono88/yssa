## Sprites de estela (opción A) para programación
`estelas_128.png` y `estelas_64.png` tienen celdas de 192×128 y de 96×64. El JSON trae la celda, el ancla de los pies, las filas, los cuadros y los fps. Hay animaciones para Clara, Ari y un vecino:
- `*_c1_caminar_derecha`: 2 poses.
- `*_c2_caminar_derecha`: 4 poses.
- `*_c3_quieto`: silueta aguada que titila.

Hay además:
- `*_c2_vinculo1`, `*_c2_vinculo2` y `*_c2_vinculo3`: tres grados de calidez y largo de estela según el vínculo (canon del guion: Clara, Ari y Noa son siempre fantasmas).
- `*_fantasma_a_enjambre`: transición de 3 cuadros, sin bucle, para cuando un personaje con nombre baja de vínculo 3. Después de ella se usan los enjambres.

La pose actual está en el ancla y la estela queda atrás, a la izquierda. Para caminar a la izquierda se voltea en x.

## Sprites de enjambre (opción B) para programación
`enjambres_128.png` y `enjambres_64.png` tienen celdas cuadradas, y su JSON trae el ancla, las filas y los fps. Hay tres casos: `vecino`, `grupo` y `multitud`, cada uno en `_c1`, `_c2` y `_c3`, con 4 cuadros:
- c1: personas pequeñas y nerviosas.
- c2: luciérnagas que avanzan a tirones; se mueve el sprite un paso por ciclo.
- c3: una nube que tiembla, que se pone sobre la luz más cercana.

Nota: los muñecos todavía usan el estilo anterior de los sprites. Cuando Ana apruebe el nuevo estilo de personajes (arte/personajes-lapiz/), `percepcion.py` los regenera igual.

## Encargos del playtest
- `noa_128.png` y `noa_64.png` (con JSON) tienen a Noa sola, bebé en su manta, y a Clara con Noa en brazos, en reposo de 2 cuadros. Siguen el formato de personajes_*.
- `noa_estelas_*` es la estela de fantasma de Noa, que siempre es fantasma:
  - `noa_sola_c2`
  - `clara_con_noa_c1_caminar_derecha` y `clara_con_noa_c2_caminar_derecha`
  - `clara_con_noa_c3_quieto`

  Siguen el formato de estelas_*.
- `narrador_espaldas_256.png` y `narrador_espaldas_512.png` muestran al narrador de espaldas en reposo de 2 cuadros, para el primer plano de la mirada. Están repintados a 512 y 1024 px de trabajo, no ampliados, así que no se ven borrosos. El ancla de los pies está en el JSON.
- `destello_*` es una silueta apenas insinuada de luz dentro de un enjambre: 3 cuadros sin bucle (aparece, se insinúa y se apaga).

Los genera `extras_percepcion.py`, con el estilo de sprites vigente. Se regeneran cuando Ana apruebe el estilo nuevo.
