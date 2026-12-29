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

## El clima (`yssa_core::clima`)

No tiene datos: sale del instante, así que no se guarda y una partida retomada encuentra el mismo tiempo
que dejó. En el Valle no llueve (los libros hablan de «el goteo de la condensación en las canaletas» y
de «la temporada de condensación alta»). Los tiempos son `templado`, `seco`, `aire`, `bruma`, `gotea` y
`alta`; los dos primeros días del círculo son secos.

- Un quehacer de `vida.ron` o un sitio de `oficio.ron` puede pedir un tiempo con `con: Some("aire")`.
  `gotea` vale también con la condensación alta.
- Cada día que gotea deja agua en la pila de la franja (`oficio.ron`).
- Con la condensación alta, quien por rutina estaría en una zona sin techo (`clima::al_raso`) se queda
  en su casa. Las citas del guion mandan sobre esto, como sobre toda la rutina.
- `crates/yssa_game/src/clima.rs` lo pinta (gotas y ondas, polvo en la luz, semillas, bruma y un tono
  sobre el mapa) y apunta al margen cada cambio. Con «reducir movimiento» no cae ni flota nada.

## El oficio (`oficio.ron`)

Lo lee `yssa_core::oficio` y se juega con `F` delante de cada cosa. Como la vida de cada día, no da
fichas ni marca hechos del guion: cuesta tiempo y lo que se lleva va en las `claves` del mundo (`m_`
lo que se lleva, `r_` cuándo se recogió cada sitio, `b<n>_` cada bancal, `of_` el día y la pila).

- **Materia**: `id, nombre`. Se llevan como mucho nueve de cada una.
- **Sitio**: donde se recoge algo (`zona, sitio` en px del mapa, `da, cuanto, vuelve_en` días, `con` si
  pide un tiempo, `accion, texto, minutos`) y el `dibujo` de `vegetacion.png` que lo señala. Solo se
  recoge lo caído o lo que vuelve a crecer; el sedimento de los grandes no se raspa.
- **Cultivo** y **Bancal**: la franja de cultivo del terreno, donde está la luz. Se siembra con semilla,
  se riega una vez al día con agua de la pila (un día sin regar no crece), el sedimento adelanta un día
  y al madurar se cosecha lo que dice `da`.
- **Receta**: `pide` y `da`, la `zona` donde se hace y, si hace falta, la costumbre y el grado que pide
  (`sabe: Some(("banco", 1))`). Se hacen desde la hoja «Oficio» del cuaderno.
- Lo hecho sirve: una vela alumbra las galerías viejas y deja pasar del umbral sin lámpara; una cuerda
  se ata a una argolla de una grieta y queda tendida.

Los textos son propuesta de programación, con las palabras de los libros: faltan el repaso de guion y
el visto bueno de la autora.

## Saberes que da la vida y pasos que se abren

- Una costumbre puede dar un saber al llegar a un grado (`da` en `vida.ron`), y una historia al
  cerrarse (`da` en el hilo): `zancada` y `apoyo` valen en las vistas de perfil; `dejar_correr`,
  `hasta_la_luz` y `pronostico` son maneras de llevar el tiempo (`crates/yssa_game/src/esperar.rs`).
  Ningún saber hace falta para acabar un tramo del guion: abren caminos más cortos.
- Los niveles de perfil (`assets/mundo/*.ron`) traen `argollas` (donde atar una cuerda propia), `pasos`
  (un pasadizo a otra región: solo se destranca desde el lado que lleva `abre: true`) y `salidas` (una
  puerta al mapa que solo se abre desde dentro). Una vez abiertos quedan en las `claves` (`at_`) y se
  usan en los dos sentidos.

## El banco de medir (`laboratorio.ron`)

El círculo 1 jugado como juego de laboratorio. Lo leen `yssa_core::laboratorio`
y `banco.rs`. En el laboratorio, con el reloj viejo ya pedido (`abre`), la tecla
de hacer abre el banco como una hoja del cuaderno: a la izquierda los dos
relojes gemelos y la regla de la diferencia, a la derecha lo que se puede hacer.

- Una `Pieza` entra al recinto y su gemela queda fuera. Dentro atrasa
  `atraso_por_dia` segundos al día; la diferencia solo dice algo cuando pasa de
  `se_va_solo`. Sacarla antes da una lectura que no vale y hay que empezar de
  cero. La de cuerda (`cuerda_min`) se para si no se le da cuerda a tiempo, y la
  primera vez el guion lo cobra (`al_pararse`).
- Un `Cambio` es una causa posible: se cambia, se deja correr y, si atrasa lo
  mismo que sin tocar nada, queda descartada. Varias a la vez se descartan
  juntas. Sin una lectura clara de esa pieza sin tocar nada (o `base_sabida`)
  no hay con qué comparar.
- Nada de aquí inventa hechos: cada pieza y cada cambio `cumple` un
  `Descubrimiento` del guion, que solo se ofrece cuando el guion lo ofrece y ya
  no sale con la tecla de mirar. Una prueba exige que todos existan en
  `circulo_1.ron` y en la zona del banco.
- Lo que corre se guarda en las `claves` (`lab_pieza`, `lab_desde`,
  `lab_cuerda`, `lab_cambios`; lo ya sabido en `lab_base_<pieza>` y
  `lab_no_<cambio>`).

Los textos son propuesta de programación, pendientes de guion.

## La agenda (`agenda.ron`)

El círculo 2 jugado como juego de gestión contra el calendario. Lo leen
`yssa_core::agenda` y `agenda.rs`. Con la tecla C se abre la agenda como una
hoja del cuaderno: a la izquierda el tablero de las semanas, a la derecha el
día que se mira y, si es hoy, lo que se puede ir a hacer. Mientras está
abierta el Valle se para: pensar el día no lo gasta.

- Una `Cita` dice cómo se apunta un evento del guion. El día y la hora son los
  de su disparador (`Momento` o `CadaSemana`); con `desde` no se apunta hasta
  que se sabe (un hecho del guion, o el propio evento cuando avisa). En el
  tablero cada cita es un punto: ocre por venir, verde si se estuvo, rojo si
  se faltó (hay una nota de `sin_ti` en su ventana).
- Una `Tarea` es un descubrimiento del guion que aquí lleva `horas` de trabajo
  en su sitio y ya no sale con la tecla de mirar. Las horas corren a la vista y
  solo cuentan estando allí; una cita que se abre corta el trabajo, y lo hecho
  queda (clave `ag_<descubrimiento>`, en minutos).
- «Por hacer» junta quien espera ahora, el trabajo abierto y por dónde sigue
  la historia (`Partida::pista`). La tecla de hacer lleva allí: el camino se
  paga en minutos del Valle según lo que mide (`viaje_min`), y se dice antes.
- `plazo` es el evento para el que se prepara todo; los días que faltan solo
  se cuentan desde `plazo_desde`. Con `hasta` la agenda se cierra.

Los nombres y las horas son propuesta de programación, pendientes de guion.

## La matriz de luces (`matriz.ron`)

El círculo 4 jugado como desciframiento de un idioma. Lo leen
`yssa_core::matriz` y `matriz.rs`. En la cápsula, la tecla de hacer abre la
matriz como una hoja del cuaderno: a la izquierda las luces, lo que contestan
del otro lado y lo que enseñan con sus signos; a la derecha, lo que se puede
hacer.

- Se dibuja en siete por siete luces y se lee por los rasgos, no por la plantilla:
  una cuenta por renglones, un aro, un triángulo, una flecha, muchos puntos,
  una figura de pie. Leer lo dibujado no cuesta; mandarlo cuesta
  `dias_por_destello` abajo por cada destello.
- Una `Leccion` empieza en una escena del guion (`cuando`) con su primera
  `Muestra` a la vista; las demás se piden y cuestan `dias_por_ejemplo`. Una
  muestra dice qué se ve (`que`) y qué signos lo acompañan: el significado sale
  de comparar cuándo aparece cada uno.
- Lo que se cree que dice un signo se apunta con las `palabras` de la lección y
  se lee con interrogación. Se sabe al decírselos de vuelta: tienen que estar
  bien todos los que se enseñaron juntos, y si no, no se dice cuál falla.
- Con la propuesta, de `signo_de_proteger` y `signo_de_estudiar` decide el que
  vaya primero. Se avisa de lo que se va a decir y hay que mandarlo otra vez.
- Nada de aquí inventa hechos: `numeros`, `mas`, `guerrero`, `proteger`,
  `estudiar` y `sin_sentido` son descubrimientos de `circulo_4.ron`, que ya no
  salen con la tecla de mirar.
- Se guarda en las `claves`: `mat_primos`, `mat_aros`, `mat_se_<forma>`,
  `mat_ve_<leccion>`, `mat_nota_<signo>` y `mat_fijo_<signo>`.

Los signos, las muestras y las palabras son propuesta de programación,
pendientes de guion. En el libro un nombre son varios símbolos; aquí cada
palabra es un signo.

## Mirar desde la cápsula (`capsula.ron`)

El círculo 3 en primera persona. Lo leen `yssa_core::observacion` (las reglas) y
`capsula.rs` (lo que se ve). Todas las `acciones` son descubrimientos de
`circulo_3.ron`, y una prueba exige que no falte ninguno: si guion añade uno,
hay que darle aquí una cosa que mirar.

- `cosas`: a qué se apunta, dónde está (metros desde el suelo de la cápsula) y
  qué acciones ofrece, en orden; `callada` es lo que se piensa si no hay nada.
- `cria`: se la sigue con la mirada unos segundos; después se mira desde ella.
- `mensajes`: los paquetes de la baliza en el orden en que se escribieron. Se
  atan en ese orden en la hoja de la consola; equivocarse no cuesta y dice
  (`antes`) en qué fijarse. Leerlos cuesta lo que diga el guion.
- `veces`: las tres de Irene. Una luz respira y las demás no; `no_es` es lo que
  se piensa de cada una. La tercera vez no se pulsa nada.
- La lupa pide tapar la baliza cuando el tubo pasa por encima; la matriz, mandar
  la serie a toques y dejar un silencio; la respuesta, no tocar nada.
- La palanca de volver avisa la primera vez y solo la segunda vuelve. Aquí no se
  usa la X de `desvios.rs`: cada cosa se decide mirándola.

Los textos de `capsula.ron` y los que piensa el narrador en `capsula.rs` son
propuesta de programación, pendientes de guion.

## Lo que no tiene vuelta en la cápsula

En los círculos 3 a 5, la acción que dispara ella sola una `rama` del guion
(`disparador: Hizo(...)`) no sale con la tecla de mirar: `desvios.rs` le da la X,
que primero dice lo que es y solo la segunda vez lo hace. No hay lista que
mantener: sale de las `ramas` de cada `circulo_N.ron`.

## El objetivo (`objetivos.ron`)

Lo que quien juega lee en todo momento: para qué está en el círculo y qué toca ahora. Lo lee
`yssa_core::objetivo` y lo pinta `objetivo.rs`. **Qué** paso toca no se escribe aquí: sale solo del
guion. Aquí solo están las palabras.

- **Meta** (una por círculo): `meta` empieza por un verbo y cabe en un renglón (48 letras); `porque`,
  en la voz del narrador; `como`, con qué se juega y con qué teclas.
- `pasos`: por el `id` de la escena, el descubrimiento, la relectura o el aviso del guion. Qué hacer,
  sin contar qué va a pasar y sin decir el sitio ni el día (los pone el juego).
- `esperas`: lo que se lee de ese mismo `id` mientras no llega su día.
- `sin_fecha`: avisos que nadie sabe cuándo llegan; en vez del día se lee «Te enterarás cuando pase».
- `antes`: lo que conviene hacer antes de algo que cierra el paso.

Si un sistema nuevo cumple un hecho del guion, el paso ya sale: basta con que su frase diga la tecla.
Las pruebas de `objetivo.rs` y `alcance.rs` avisan si a un `id` le falta frase, si lleva cifras o si
siguiendo el objetivo no se llega al final. Todas las frases son propuesta, pendiente de guion.

## El brote (`brote.ron`)

El círculo 6 jugado como un paseo en tercera persona con algo que cuidar. Lo
leen `yssa_core::brote` y `brote.rs`. No hay hoja ni lista: cada cosa se hace
con `F` donde está, en el patio del viajero.

- El brote existe desde el hecho `sembrado` y se mide desde el hecho `cordel`.
  Nada de aquí marca hechos ni da fichas, y el brote no se muere: lo que
  cambia al cuidarlo es cuánto crece, que es lo que se mide.
- La tierra va de 0 a 1000. Se seca cada hora (más con aire seco) y se moja
  cuando gotea la condensación (`clima.rs`; en el Valle no llueve). Entre las
  piedras drena mal: si se encharca, se aparta una piedra y corre.
- Los sábados, de `sabado_desde` a `sabado_hasta`, se mide con el cordel. Si el
  narrador no está, mide Elin y deja su raya en el muro (sus notas de `sin_ti`).
- En el banco se espera al sábado con el tiempo corriendo a la vista. Tras tres
  cuidados a mano ya es costumbre, y mientras espera el narrador lo cuida solo.
- Lo que crece se guarda en milésimas de dedo y se dice con la mano («un dedo y
  medio»), nunca en cifras.

Los textos están en `crates/yssa_core/src/brote.rs` y son propuesta de
programación, pendientes de guion.

## Las casas por dentro (`casas.ron`)

Lo leen `yssa_core::casas` y `interiores.rs`. Nada de aquí da fichas ni marca
hechos del guion: es vida de barrio. Los textos son propuesta de programación
sacada de `rutinas.ron` y del guion; falta que guion los repase.

- `casas`: `Casa(id, nombre, de, cosas)`. `id` es la zona del mapa; `nombre`
  es lo que se lee al entrar; `de`, de quién es; `cosas`, lo que se mira de
  cerca dentro (`Cosa(id, que)`: se apunta una vez, clave `vi_<casa>_<cosa>`).
  `en_la_calle` (opcional) lista los descubrimientos del guion de esa zona
  que se hacen fuera (el portón de Edda): dentro de la casa no se ofrecen.
  Una `Cosa` puede llevar `hace: ["cordel"]`: las recetas de `oficio.ron` que
  se fabrican delante de ella con `F` (el banco de casa, las velas de Orla,
  el banco del taller), además de desde la hoja «Oficio» del cuaderno.
- `encargos`: `Encargo(id, de, casa, pide, da, pedir, gracias, nota)`. Lo pide
  `de` estando en `casa`; `pide` y `da` son materias del oficio. Clave
  `e_<id>`: 1 pedido, 2 cumplido. Cumplirlo sube el trato con esa persona.
- `trueques`: `Trueque(id, casa, con, das, recibes, accion, texto)`. Uno por
  día (clave `tq_<id>` guarda el día). `con` vacío: el puesto no tiene dueño
  a la vista.

Una prueba exige que toda casa tenga cuarto dibujado, que cada cosa tenga su
sitio en `cuartos.ron` y que las materias existan en `oficio.ron`.

## Los vecinos de los barrios (`vecinos.ron`)

Lo lee lo mismo que `casas.ron`, y se le suma. Son las casas de alrededor (las
que no tienen dueño en los libros) y las historias de su gente. Nadie de aquí
sale en los libros: no contradicen nada, no dan fichas ni marcan hechos del
guion. Los textos son propuesta de programación; falta que guion los repase y
que Ana los apruebe.

- `casas`: `Casa(...)`, igual que en `casas.ron`.
- `historias`: `Historia(id, de, titulo, pasos, cierre)`. La empieza `de`; va
  por pasos y sin prisa: no hay hora ni día. Clave `mv_<id>`, los pasos dados.
- Cada `Paso` se da con `F`: junto a alguien (`con`, que contesta `dice`),
  delante de una cosa de una casa (`casa` y `cosa`) o en una zona del mapa
  (`casa` sola). `pide` son materias del oficio, que se entregan. `nota` se
  apunta; `pista` es lo que se lee en «Encargos» hasta el paso siguiente.

Vecino nuevo: su rutina en `rutinas.ron`, su dibujo con `tools/arte/vecinos.py`
y su nombre en `VECINOS` y `CON_TODAS_LAS_VISTAS` (`andar.rs`),
`ELENCO_SOLO_DE_PERFIL` (`valle.rs`) y `CON_ROSTRO` (`rostros.rs`).

Casa nueva: aquí, y en `CASAS` de `tools/arte/casas_de_barrio.py`, que dice qué
edificio del mapa es y cómo se amuebla. Después, `casas_de_barrio.py` (pone la
puerta) e `interiores_pintados.py` (pinta el cuarto).

Una prueba sigue cada historia de principio a fin y exige que quien sale en
ella tenga rutina y que cada cosa esté en su casa.

## Los gestos del narrador (`gestos.ron`)

Lo leen `yssa_core::ademanes` y `ademanes.rs`. No cambia ninguna regla: solo
dice qué se le ve hacer.

- `sitios`: `Sitio(zonas, al_llegar, quieto)`. `al_llegar` sale la primera vez
  del día que se para allí; `quieto`, de vez en cuando y sin repetirse. Los
  sitios sin entrada usan `donde_sea`.
- `gotea`, `aire`, `bruma`, `seco`, `de_noche`: se suman a los del sitio al
  aire libre.
- `cosas`: lo que hace ante cada cosa de `casas.ron`. `costumbres`: lo que
  hace en los quehaceres de `vida.ron`.
- `palabras`: el gesto de lo que se mira con `E`, por cómo lo cuenta el guion.
  Manda la primera línea que tenga una palabra del texto; si ninguna, `tocar`.
- `puestos`: los tableros a los que camina antes de usarlos (`pisa`), hacia
  dónde se vuelve (`mira`) y con qué gesto los toca.

Una prueba exige que todo gesto nombrado esté dibujado y que a cada puesto se
llegue andando.

## La inercia (`inercia.ron`)

Lo leen `yssa_core::inercia` (reglas) e `inercia.rs` (lo que se ve). En cada
círculo, del 1 al 6, algo de allí no reconoce al narrador porque lleva otra
hora. No es un enemigo: ni ataca ni se le vence. Lo empuja fuera de su círculo
hasta que lo reconoce. El Valle (círculo 0) no tiene: es su casa y su hora.

- `elemento`: cómo se mueve (`Polvo`, `Onda`, `Enjambre`, `Manga`, `Circulos`,
  `Luz`). Las reglas de cada uno están en el código.
- `nombre`, `porque`, `como`: la página que se lee antes de empezar.
- `viene`: lo que se apunta cuando se acerca.
- `tras`: tres hechos del guion. Cada uno que haya ocurrido trae una vuelta,
  algo más viva que la anterior. No cumple ningún hecho ni abre nada.
- `reconoce`: lo que se lee al acabar bien, una línea por vuelta.
- `fuera`, `vuelve`, `minutos`, `dias`: lo que se lee al perder, dónde se
  despierta (`Cama`, `Asiento` o `Patio`) y lo que cuesta: minutos del Valle o,
  en la cápsula, días de abajo. Mientras no lo reconozca, vuelve a por él.

Claves del mundo: `in_<círculo>`, las vueltas reconocidas; `in_f_<círculo>`,
las veces seguidas que perdió. Con las amenazas enteras no se afloja nada; con
las suaves, un poco más cada vez.

No sale bajo techo, con un texto o un tablero abierto, durmiendo, ni cuando a
una cita le quedan menos de tres horas. Los textos son propuestas pendientes de
guion. Dibujos: `tools/arte/inercia.py`.

Las pruebas exigen que un jugador que mira acabe reconocido en las tres vueltas
de los seis elementos, que uno despistado pierda a menudo, que no hacer nada no
baste y que cada hecho de `tras`
exista en su guion.

## Lo que prometí (`promesas.ron`)

La primera semana presenta a la gente. Una partida nueva empieza en la cama:
se abren los ojos (`despierta`), se desayuna con Clara y Noa, se cambia a Noa
y Clara da la lista de quienes quieren hablar con el narrador. Quien juega
elige por quién seguir (W S y Enter) cada vez que acaba con uno. Son ocho
visitas, cada una con un rato jugable, y al final la comida del domingo en
casa de Edda. Los textos son propuesta de programación: falta que Ana y guion
los repasen.

- `promesas`: `id`, `quien`, `zona` (donde se cumple; vale también el escalón o
  el fondo de esa casa), `rato` (el minijuego: `Panal`, `Ollas`, `Mecer`,
  `Vigilante`, `Tazas`, `Bomba`, `Papeles`, `Pared` o `Silla`), lo que se lee
  (`lista`, `objetivo`, `saluda`, `antes`, `como`, `teclas`, `cierra`), `de_mi`
  (lo que se aprende del narrador), `minutos` y `guarda`: escenas del guion que
  esperan a que se conozca a esa persona.
- `al_empezar: true` es la de la primera mañana: va antes que las demás y no
  sale en la lista. `presenta`: a quién más se conoce en ella.
- `tras_la_primera`: escenas que esperan a la primera visita. Con ellas llega
  la hoja de «Tu meta»; hasta entonces es «Un día normal».
- `mesa`: la comida, el domingo entre las once y las tres, con todo cumplido.
- `gente`: la tarjeta de cada cual. Quien habla sin que se le haya visitado se
  presenta con una nota al margen la primera vez.

En `rutinas.ron`, `espera` es dónde aguarda cada uno hasta que se cumple lo
suyo; manda sobre su semana y sobre el clima, y deja de contar al guardar la
lista (X) o al empezar la tercera semana. No se puede perder: si un rato se
atasca, X sale y al minuto Q deja que lo acabe la otra persona.

Reglas en `yssa_core::promesas` y `yssa_core::ratos`; pantallas en
`yssa_game::promesas`; dibujo con `tools/arte/promesas.py`. Para probar:
`?rato=desayuno` (o `ollas`, `mecer`, `vigilante`, `tazas`, `bomba`, `papeles`,
`pared`, `silla`, `mesa`), `?promesas=0` sin nada de esto, `?promesas=1` desde la
cama aunque haya otros parámetros y `?promesas=lista` directo a la lista. Fuera
de la web: `YSSA_RATO` y `YSSA_PROMESAS`.
