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

## La vida de cada día (`vida.ron`)

Lo lee `yssa_core::vida` y se juega con la tecla `F`. Nada de aquí da fichas ni marca hechos del guion:
solo cuesta tiempo. El narrador no cambia; lo que crece es lo que sabe de los demás y lo que ya hace
de memoria. Lo que se lleva hecho va en las `claves` del mundo (prefijos `c_`, `q_`, `h_`, `hd_`, `t_`,
`td_`, `v_`, `p_`), así que viaja con la partida guardada.

- **Costumbre**: `id, nombre, grados` (tres: veces que hacen falta y lo que el narrador anota al llegar).
  Una costumbre con grado cuesta menos rato.
- **Quehacer**: `id, costumbre, zona, dias, desde, hasta, accion` (lo que dice el aviso), `texto, minutos, si`.
  Una vez al día cada uno.
- **Hilo**: la historia de alguien, `id, de, titulo, cierre` y tres `pasos` en orden. Cada **Paso**
  (`dias, desde, hasta, zona, accion, texto, minutos, pista`) cae dentro de un tramo de la rutina de esa
  persona en `rutinas.ron` (hay una prueba que lo comprueba): solo se puede vivir ese día, a esa hora y
  con esa persona al lado, y como mucho un paso de cada historia por día. La `pista` es lo que el
  cuaderno dice del paso que falta: cuándo y dónde, sin cifras.
- **Acompañar**: sin datos propios. Junto a alguien que está en un tramo de su rutina, `F` cuenta la
  frase `hace` de ese tramo, cuesta media hora y sube el trato con esa persona (de vista, de saludo,
  de confianza), una vez al día. El trato no es el `Vinculo` del guion y no lo toca.
- Al ver a alguien quieto en lo suyo, el cuaderno apunta ese tramo en la hoja de «Gente».

Los textos de `vida.ron` son propuesta de programación, hechos a partir de las frases de las rutinas:
faltan el repaso de guion y el visto bueno de la autora. Ninguno lleva cifras ni nombra la sala
(otra prueba lo vigila).
