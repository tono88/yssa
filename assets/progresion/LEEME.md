# Progresión del Valle (`assets/progresion/`)

Datos del replanteo del 8 de diciembre de 2026: el Valle es un mundo 2D en acuarela que se abre con
instrumentos, saberes y deducciones, sin combate; al círculo de los árboles (3D pastel) solo se pasa
en las cámaras. El diseño completo está en la biblia, sección «Replanteo: dos juegos que se tocan en
las cámaras». El motor todavía no lee `valle.ron`: es la propuesta de datos para acordarla con programación.

- `inicio` es la región de salida. `zonas_pendientes_de_mapa` lista las zonas del guion que el mapa pintado aún no tiene.
- **Habilidad**: `id, tipo: Instrumento | Saber, de` (quién la da), `zona` (dónde se consigue), `se_gana: Cond, abre, mirada`.
  Cada una abre rutas y además cambia cómo se observa. Las deducciones no son habilidades: son fichas.
- **Region**: `id, vista: Cenital | Perfil | Mixta, zonas` (ids del guion), `puertas`. `Mixta` es una región cenital con interiores de perfil detrás de una `Boca`.
- **Puerta**: `id, de` (región desde la que se entra; si es la misma, la puerta es interior), `umbral: Paso | Boca, abre: Cond, cerrada_dice, solo_ida` (opcional). `Boca` es el único umbral que cambia
  de vista (boca de grieta, pozo, escalera, montacargas), siempre con la misma animación. `cerrada_dice`
  es lo que el narrador anota en el mapa del cuaderno: por qué está cerrada, sin nombrar la herramienta.
- **Camara**: `id, zona, tipo: Natural | Construida, circulo, factor, se_gana: Cond, se_ve, puzle, da_ficha, coste`.
  Dentro pasa `factor` veces más tiempo fuera. En una natural se camina; en una construida se explora con la mirada.
- **Puzle**: los puzles 3D de la cápsula, con el capítulo del que salen y su coste abajo.

Condiciones: las de `assets/guion/LEEME.md` más dos nuevas, `Tiene("habilidad")` y `Circulo(n)` (círculo abierto).

Las siete cámaras (tres del libro y cuatro naturales) están validadas por la autora. Los factores se afinarán jugando.

El mirador no es una cámara: es un punto de observación del Valle 2D, con el visor de placas. No hay paso al 3D desde él.

## Cómo se une con el guion

- Una habilidad la entrega el guion con `DarHabilidad("id")` en la escena o descubrimiento que nombra su
  `se_gana` (así se juega ya con el motor de hoy). `se_gana` queda como referencia para el mapa.
- Las habilidades del círculo 0 que alguien pudo saltarse tienen una segunda vía, más cara, en el círculo 1
  (`cuerda_de_joel`, `lampara_de_orla`, `niveles_de_mara`): ninguna cámara se pierde para siempre.
- Las puertas son cosa del mundo: una escena no repite el requisito de la región en la que ocurre.
- Cada cámara tiene en el guion algo con su mismo `id` o que lo marca: las naturales son un
  `Descubrimiento` con ese id (`hueco_del_grande` en el círculo 0; `terraza_alta` y `mano_ocre` en el 1);
  las que ya eran una escena del libro la marcan desde ella (`ocho_por_ciento` marca `camara_del_laboratorio`,
  `tala_senal` marca `bajo_la_rama`, `factor_millon` marca `camara_grande`, `luz_granulosa` marca `capsula`).
  Cuando el motor tenga el puzle 3D, resolverlo es lo que hace ese descubrimiento o dispara esa escena.
- Ninguna ficha de llave pasa solo por una cámara natural: dan una prueba más y abaratan lo que viene
  (quien mira desde `terraza_alta` antes de la alarma deja a Joel con las rutas revisadas).
- Los cortes a la sala (Irene) son miradas del otro lado, sin viaje: siguen colgando de lo que ocurre en el Valle.
- Del círculo 3 en adelante todo ocurre en la zona `capsula`; los puzles de `puzles` son descubrimientos con
  el mismo id en `circulo_3.ron` a `circulo_5.ron`.

## Orden querido

Al final de `valle.ron`, `orden_querido` lista con `Antes(habilidad, abre)` qué saber o instrumento debe tenerse antes de que se abra una región, una puerta o una cámara. El motor lo comprueba (`cargo test -p yssa_core progresion`): si alguien borra un `Tiene` por descuido, la prueba falla. La lista es del guion: cuando cambie un requisito del diseño, se cambia aquí en el mismo commit.

`requisitos_queridos` hace lo mismo para lo que no es habilidad: `Pide(abre, cond)` dice que una puerta o una cámara debe seguir pidiendo esa ficha (`TieneFicha`), ese hecho (`Hizo`, `NoHizo`) o ese círculo (`Circulo`), sola o dentro de un `Todas`. La comprobación es literal, sin simular el alcance.

## Rutinas del elenco: `rutinas.ron`

Dónde está y qué hace cada personaje con nombre cuando el guion no lo reclama (hito de profundidad). formato acordado con programación (2026-12-10). Hoy cubre el círculo 0 para Clara, Noa, Ari, Edda, Joel, Emil, Ilse, Orla, Kai, Aron, Bruno, Mara, Erik y Vera. Un archivo por círculo: `rutinas.ron` para el 0 y `rutinas_<n>.ron` después.

- `Rutina(quien, casa, reposo, tramos)`: `casa` es la zona donde está si ningún tramo aplica y donde duerme de 0:00 a 6:00; `reposo` es su gesto (biblia, «Gestos de reposo»).
- `Tramo(dias, desde, hasta, zona, hace, si?, temporadas?)`: días y horas como en el guion (`Dia`, `(h, m)`); `si` es una `Cond` del guion (por defecto `Siempre`); `temporadas` vacía vale para todo el año.
- Las citas mandan: si una escena, un evento o una relectura disponible necesita al personaje en otro sitio, está allí. La rutina nunca da fichas ni marca hechos: solo coloca gente y dice qué hace.
- Entre los tramos que aplican gana el que nombra temporada y, después, el primero de la lista.
- `zona` es un id de `Zona` de `assets/mapas/valle_c0/zonas.ron` (nunca una `Ruta`) o `"fuera"`: un sitio que el mapa todavía no pinta (lo nombra `hace`), donde el personaje no se ve. Un tramo no cruza la medianoche: se parte en dos.
- Nada de lo que hace alguien en su rutina nombra algo humano ni adelanta una ficha. Las citas semanales del guion ya coinciden con la rutina (sábado en el terreno, domingo en casa de Edda, lunes en la escuela, jueves de Emil en el mirador).

Se genera con `python3 tools/guion/rutinas.py assets/progresion/rutinas.ron <zonas.ron del mapa>`, que además comprueba zonas, horas y esas citas. Los nombres de temporada son los de la biblia y Ana no los ha validado.
