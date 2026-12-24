# Mapas del juego

Cada carpeta es una hoja cenital a la misma escala (1 px = 0,2 mm). El juego las
tiene todas en un solo espacio de píxeles, lejos unas de otras (`hojas.rs`), y
solo pinta la que se pisa.

| Carpeta | Qué es | De dónde sale |
|---|---|---|
| `valle_c0/` | El Valle (4096 × 2560) | `tools/mapa_a_juego.py` (ver su `LEEME.md`) |
| `poniente/` | El borde poniente: taller de Arno y hospital | `tools/hoja_a_juego.py` |
| `meseta/` | La meseta con la cápsula | `tools/hoja_a_juego.py` |
| `regreso/` | El Valle del regreso: cobertizo, patio del viajero, gimnasio | `tools/hoja_a_juego.py` |

Las hojas aparte (2048 × 1280) llevan `fondo.png`, `etiquetas.png`, `zonas.ron`,
`rincones.ron` y `rejilla.bin` (celdas de 8 px con zona y si se pisa), como el
Valle pero sin relieve ni capas de sombra. La vegetación se planta sola según la
zona (`vegetacion.rs`).

## Pasos entre hojas

Están en `PASOS` de `hojas.rs`: dónde se pisa, a qué hoja lleva y dónde deja.

- Valle ↔ borde poniente: el puente de tablones, al oeste, cuando la progresión
  abre `puente_de_la_carpinteria`.
- Valle ↔ meseta: el montacargas del sótano del instituto (`montacargas`).
- Meseta ↔ Valle del regreso: el mismo montacargas, en el último círculo.

Al llegar a un paso el papel se lava un momento y se cambia de hoja. Una prueba
comprueba que cada paso se pisa y deja en suelo firme.

## Zonas puestas a mano

`estacion_provisional` y `borde_norte` no están en la lámina del Valle: las añade
`tools/mapa_a_juego.py` (`ZONAS_DE_MAS`) sobre el borde norte, donde el guion las
sitúa. `sala`, `mapa` y `cualquiera` no son sitios del mapa; `sala` es mirar
afuera desde la cápsula y se lee «Afuera».

## Interiores

`interiores/` es una hoja más, con un cuarto por casa en celdas de 960x640.
`tools/arte/interiores.py` saca la rejilla, las zonas (con el mismo id que la
casa del Valle) y `cuartos.ron`: el suelo, dónde se llega, dónde se pone cada
cual y dónde está cada mueble que se mira. `tools/arte/interiores_pintados.py`
(de arte) repinta `fondo.png` en acuarela sin tocar lo demás. Para añadir una
casa: una entrada en `CUARTOS` de `interiores.py`, otra en `casas.ron`, y
volver a correr los dos.

## Lo encendido

`encendido.ron` apunta, en px de cada hoja y sobre lo ya pintado, las luces, las
agujas, los relojes, el vaho y los cables que se ven en marcha, y en qué círculos.
Los ritmos (`Fijo`, `Late`, `Destello`, `Lumbre`, `Titubea`, `Corre`) están en
`yssa_core::encendido`: ninguno da fogonazos. Para encender algo nuevo basta con
añadir una línea. `valle_c0/ventanas.ron` dice dónde tiene los cristales cada casa;
lo escribe `tools/arte/ventanas.py` y hay que rehacerlo si cambia `relieve.py`.

Los grandes árboles no se mueven: que respiran se descubre midiendo. Lo que les
da vida es la luz entre las hojas, su sombra y el sedimento que cae (`encendido.rs`).
