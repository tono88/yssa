# ¿Y si fuéramos árboles? · el juego

Juego basado en la serie «¿Y si fuéramos árboles?» de Antonio Acevedo.

El Valle es una civilización diminuta y un millón de veces más rápida que vive
sobre una mesa de un auditorio. Sus «grandes árboles» son personas en una charla.
El juego pasa de una vista 2D cenital a 3D a lo largo de seis círculos temporales:
cada círculo levanta la cámara, acelera a los humanos y revela un poco más de
ellos, al ritmo en que se disipa la incertidumbre.

## Estructura

| Carpeta | Qué hay |
| --- | --- |
| `crates/yssa_core` | Lógica pura, sin motor: círculos, reloj doble (Valle y humano). Se prueba con `cargo test`. |
| `crates/yssa_game` | El juego en [Bevy](https://bevyengine.org) 0.20, un plugin por sistema. |
| `assets/` | Arte, fuentes y datos que carga el juego. Las fuentes editables (`.ora`, `.blend`, `.kra`, `.psd`) van por Git LFS. |

## Compilar y jugar

Necesitas [rustup](https://rustup.rs): al compilar instala sola la versión de Rust
que fija `rust-toolchain.toml` (Bevy 0.20 pide 1.97.1 o más nuevo).

```sh
cargo run -p yssa_game          # abre el juego
cargo test --workspace          # todos los tests
cargo test -p yssa_core         # solo la lógica, sin compilar Bevy
```

La primera compilación tarda varios minutos porque compila Bevy.

En Linux hacen falta estas bibliotecas:

```sh
sudo apt-get install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

## Builds para probar

Cada PR y cada cambio en `main` generan dos artefactos en GitHub Actions (flujo
«Builds para testers»): `yssa-windows` (descomprimir y abrir `yssa.exe`) y
`yssa-web` (descomprimir, ejecutar `python3 -m http.server` dentro de la carpeta y
abrir `http://localhost:8000`). La versión de `main` se publica además en GitHub Pages.

## Cómo se juega (círculo 0)

Empiezas en el mapa del Valle, un lunes a las siete. El reloj corre siempre.

- `WASD` o flechas: caminar. Las escenas ocurren por estar en un lugar a una hora.
- `E`: explorar lo que hay en la zona (algunos sitios sirven para sentarse y dejar pasar el tiempo).
- `F`: lo de cada día. Un quehacer del narrador (apuntar la luz en casa, el banco del taller, el pan,
  el comedor, la plaza, el lindero), quedarse un rato con quien tengas al lado o, si es su día y su
  hora, el momento que toca de su historia. Cuesta su rato y no da fichas: lo que crece es lo que el
  narrador sabe de la gente y lo que ya hace de memoria.
  Delante de una mata, de un bancal de la franja o de la caja de semilla, `F` es el oficio: recoger,
  sembrar, regar con lo que juntó la pila cuando goteó, abonar y cosechar.
- `T` sostenida, quieto: dejar pasar el rato. El Valle corre a la vista, con su sol, su clima y su
  gente. `G`: en casa y de noche, dormir hasta que vuelva la luz. Quien ha hecho costumbre de mirar la
  luz puede esperar con `G` al próximo cambio de luz en cualquier sitio, y quien se trata de saludo con
  alguien puede esperar a su hora con `T` desde la hoja «Gente». Cualquier tecla de andar lo corta, y
  también que alguien hable o te espere.
- `O`: si a lo que toca le falta un día, dejar que llegue.
- `Tab`: el cuaderno. `A` `D` pasan de hoja: «Fichas», «Gente» (dónde anda cada cual y por dónde va
  su historia), «Costumbres» y «Oficio» (lo que llevas, cómo va la franja y lo que sabes hacer: con
  `W` `S` se elige y con `F` se hace, en su sitio). `Enter`: pasar una línea o cerrar el balance.
- Abajo, en las grietas y las galerías: `A` `D` andar, `Espacio` saltar (corto si se suelta pronto),
  `W` `S` cuerdas. Lo que se aprende arriba vale abajo: la zancada (`Mayús` o `K`, de andar el
  lindero) y apoyarse en la pared para volver a saltar (de la historia de Joel). Con `E` se ata una
  cuerda propia a una argolla, se destranca una canaleta o se abre un portón: una vez abiertos
  desde dentro, esos pasos unen para siempre sitios que estaban lejos.
- `Q` en el mirador o en el salón: acoplarse y mirar a los árboles. Mientras miras, el
  Valle sigue corriendo. Acoplado: `0`, `1`, `2` cambian de círculo, `3` es una vista
  previa de los rostros, `←` `→` ajuste fino, `Espacio` detiene el reloj mientras
  miras y `Q` vuelve al mapa.
- `Esc`: pausa, con las opciones y la vuelta al título. También se pausa sola si la
  ventana pierde el foco.

El día se ve: las sombras giran de la mañana a la tarde, al caer la luz todo se entibia y de noche
el Valle se queda azul, con luz en las casas donde vive alguien. La gente sigue su rutina según el día
y la hora (`assets/progresion/rutinas.ron`).

El tiempo cambia y se nota. En el Valle no llueve: gotea la condensación (y entonces se llena la pila
de la franja, y con la condensación alta nadie se queda a la intemperie), el aire seco deja ver el polvo
en la luz, corre aire y pasan semillas que se pueden coger al vuelo, o baja la bruma. Las matas se
mecen con el aire y se apartan al paso. Junto al nombre del sitio se lee el tiempo que hace.

Los avisos llegan al margen con su plazo. Si llegas al lugar a tiempo, ocurre la
escena; si no, pasa sin ti. Al cerrar la semana aparece el balance.

### Guardado

La partida se guarda sola, cada pocos segundos y siempre que pasa algo, en un
momento a salvo (nunca a mitad de una cámara, de la balsa o de un diálogo). Hay
tres ranuras, que se eligen en el título («Partidas»); «Seguir» retoma la última.

- En la web va al `localStorage` del navegador (`yssa_partida`,
  `yssa_partida_2` y `yssa_partida_3`). En escritorio, a la
  carpeta de datos del usuario; `YSSA_CARPETA=/otra/ruta` la cambia.
- Una partida que no se puede leer no se borra: se aparta como `partida_ilegible`.
- Para probar: `?guardar=0` no lee ni escribe. Tampoco lo hacen `?dia`, `?inicio`,
  `?perfil`, `?gente`, `?circulo` ni el modo `F1`. `?tramo=terraza` y `?tramo=mano_ocre` guardan
  cada uno en su sitio.

### Portada, opciones y llegada al Valle

El juego empieza por los créditos, la dedicatoria y el título (`portada.rs`). Al
empezar una partida, la cámara cruza los planos de `assets/arte/portada/` y baja sobre el
mapa; `Enter` se la salta. Los planos los pinta `tools/arte/portada/portada.py`.

- En «Opciones» (`menu.rs`), desde el título o la pausa: brillo, volumen general, de la
  música y de los efectos, teclas (`controles.rs`), reducir movimiento y amenazas.
- Para probar: `?portada=0` entra directo al Valle, como antes; `?portada=titulo` y
  `?portada=llegada` empiezan ahí.

### Cinemáticas

Hay doce, en `cinematicas.rs`: una al pasar a cada círculo (el cambio ocurre debajo del
vapor), cinco al vivir algo que no se olvida y una al llegar al final del libro. Cada una es
una entrada de `TOMAS`: cuándo sale, qué láminas lleva y qué frases del libro se leen.

- Se saltan con `Enter`, `Esc` o la barra. Con el movimiento reducido la cámara no se mueve.
- Las láminas las pinta `tools/arte/cinematicas/cinematicas.py`; solo se cargan las de la
  que toca, y mientras se ve no se pinta el juego de debajo.
- Para probar: `?portada=0&cine=<nombre>` enseña una al entrar (`escucha`, `relojes`,
  `ritmo`, `lamparas`, `dias`, `se_levantan`, `me_vio`, `familia`, `verdes`, `quietos`,
  `vela`, `tarde`); `?portada=0` o `?cine=0` las quita todas.

### De un círculo al siguiente

El juego encadena los siete guiones de `assets/guion/` (`circulos.rs`). Cuando el
narrador abre el círculo siguiente, la partida pasa a él con el cuaderno, los
saberes y lo hecho; se lee la portada del círculo nuevo y el narrador aparece
donde toca (en casa en los dos primeros; en la cápsula después). Al llegar a uno
de los finales del guion se lee su página y empieza otro ciclo, que recuerda
cuántos lleva. `crates/yssa_core/tests/alcance.rs` recorre el juego entero, del
primer lunes al final «El silencio de las cosas», solo con las reglas.

- `?circulo=<n>` empieza en ese círculo con lo abierto hasta ahí (no guarda). Se
  puede juntar con `?inicio=<zona>`, también de las hojas aparte:
  `?circulo=1&inicio=hospital`.
- Los lugares que no caben en el mapa del Valle están en hojas aparte
  (`assets/mapas/LEEME.md`): se llega andando por el puente de la carpintería y
  por el montacargas del instituto, cuando el guion los abre.
- Dentro de la cápsula el narrador no sale mientras dura el viaje; `Q` lo acerca
  a la cubierta para mirar lo de fuera, y moverse lo devuelve adentro.
- Quien sale en el guion y todavía no tiene dibujo cuenta como presente en su
  lugar: se lee «… está aquí» al margen y sus escenas ocurren.

### El narrador, de frente, de espaldas y en diagonal

`andar.rs` elige la fila de la hoja de andar según hacia dónde va
(`<id>_andar_200x300.png`: perfil, frente, espaldas, diagonal de frente y diagonal
de espaldas, nueve celdas por fila; hacia la izquierda se dibuja en espejo). Un
cambio de rumbo de un instante no da la vuelta al dibujo. Quien aún no tiene esa
hoja sigue con la de perfil; al llegar la suya basta añadir su nombre a
`CON_TODAS_LAS_VISTAS`.

### El último círculo, en tercera persona

En el regreso (y en la meseta, ya de vuelta) el mapa no se mira desde arriba:
`tercera.rs` baja la cámara del Valle detrás del narrador y la pasa a
perspectiva. El escenario es la misma hoja pintada: lo que en el plano no se
pisa se levanta del papel con su pintura (una pared corta y un tejado bajo), y
la gente, las matas y lo que se lleva en la mano se ponen de pie. Las reglas no
cambian. La cámara es de quien juega: `Z` y `X` (o arrastrar) la giran, `V` (o la
rueda) la acerca y la aleja, y se queda donde se deja; sola, únicamente sube si un
tejado tapa al narrador y no enseña dónde acaba el papel. `?tercera=1` lo fuerza en
cualquier hoja, para probar.

En la meseta la cámara va más baja, para que se vea la Cinta (`cinta.rs`), y del
regreso se sigue a pie al Valle por la calle de abajo. `regreso.rs` dice quién vive
doscientos veinte años después: solo Leira y Elin; las casas son ya de otros.

### Cada círculo, desde otra altura

El mundo es el mismo y se mira cada vez desde más abajo: el primer círculo, desde
arriba; el segundo y el tercero, con la cámara tumbándose sobre el papel del mapa y
la gente, las matas y las casas de pie, como un teatrillo; la cápsula, otra vez desde
arriba y encerrado; y el regreso, en tercera persona. Lo decide `tercera::toca`.
`?tercera=0.5` (un ángulo en radianes) prueba una lente de teatrillo en cualquier
hoja y `?tercera=1` la del regreso.

### Lo que se lleva en la mano

`ademanes.rs` intercala los gestos del cuerpo: al pulsar una tecla de hacer, el
narrador se vuelve hacia la cosa (o camina hasta el tablero), se le ve la mano
llegar y entonces se entrega la tecla a quien la esperaba. Con una tecla de
andar apretada, o pulsando otra vez, se hace al momento; con «reducir
movimiento» no hay nada de esto. También elige lo que hace parado en cada sitio
(`assets/progresion/gestos.ron`) y la hoja con la que anda.

`gestos.rs` enseña en el narrador lo que acaba de tomar o de hacer (recoger,
sembrar, regar, fabricar, comprar el pan, apuntar una ficha) y pone en la mano
de la gente lo que pide su rutina de esa hora. Los dibujos salen de
`python3 tools/arte/objetos.py assets/arte/valle/objetos`.

### Los textos, siempre en el mismo sitio

El cuadro de diálogo va centrado al pie de la pantalla, hable quien hable; el
aviso de `E` y `F` sale en ese mismo sitio cuando nadie habla, y las notas, arriba
a la derecha. Quien habla murmura en su tono (`sonido.rs`, `murmurar`): no dice
palabras.

### Por dónde seguir: la meta y el paso de ahora

Al empezar cada círculo, una portada dice para qué se está en él (la meta), por qué
le importa al narrador y con qué se juega. Se cierra con `Enter` y no vuelve a salir.

Junto al reloj, debajo del nombre del sitio, hay siempre un papel con la meta, lo que
toca hacer ahora, dónde y hacia dónde queda. Si a lo que toca le falta un día, se lee
cuál, y con `O` se deja que llegue: el tiempo corre solo hasta entonces, y lo corta
andar o que alguien te espere. Una hoja encarnada señala el sitio en el mapa y, si
queda fuera de la vista, asoma por el borde con su nombre. El cuaderno empieza por la
meta y las pistas que ya están unidas y, en la otra página, dice paso a paso qué hacer
ahora: si es allí, se abre por la ficha que toca; si es fuera, lo dice.

Encima del nombre del sitio se lee el día, con la semana en letra («Jueves, segunda
semana»).

### Buscar a alguien

Con `B` se abre la lista de la gente (los de siempre y quien ya esté apuntado en el
cuaderno), con dónde anda cada cual a esa hora. Al elegir a alguien, una hoja verde
junto al narrador apunta hacia allí hasta dar con esa persona; `B` lo deja. Está en
`buscar.rs` y no decide dónde está nadie: lo pregunta al guion y a las rutinas.

A la gente no se la atraviesa: se la rodea (`valle::andar_entre`), y quien va andando
rodea al narrador (`Caminante::sortear`). En un paso tan estrecho que no quepa rodeo,
insistir un momento deja pasar, para que nadie se quede encerrado.

El paso lo saca `yssa_core::objetivo` del guion: parte de la llave del círculo (o de lo
que lo cierra) y baja por lo que pide cada cosa, con sus fechas, sus puertas y sus
relecturas, hasta dar con algo que se pueda hacer. Las palabras están en
`assets/progresion/objetivos.ron`. La prueba `siguiendo_el_objetivo_se_llega_al_final`
juega los siete círculos haciendo solo lo que dice. En la web, el objetivo de cada
momento se lee en `window.yssa_objetivo`.

### Lo que no reconoce al narrador

Del círculo 1 al 6, algo de allí lleva otra hora y no lo reconoce: el polvo que
brilla, la onda larga, los que pasan deprisa, lo que pasa por encima, los
círculos sin borde y la luz que vigila. No hay enemigos ni vida que perder. En
los mapas se ve venir y se le puede dejar atrás; en la cápsula, se nota.

Si alcanza al narrador se abre un círculo de papel. Se anda con `WASD` o las
flechas, y `Espacio` es quedarse quieto. Cada vez que algo pasa cerca sin
empujarlo, se encienden marcas en el borde; con todas, lo reconoce. Si lo sacan
del círculo, ha perdido: despierta en su casa (en la cápsula, en el asiento;
en el último círculo, en el patio), se le van horas o días, y lo que no lo
reconoció vuelve a por él hasta que lo haga bien. El Valle no tiene nada de
esto.

En la pausa, «Amenazas» elige entre enteras, suaves y ninguna. Los datos y
textos están en `assets/progresion/inercia.ron`.

Para probar: `?encuentro=<círculo>` o `?encuentro=<círculo>.<vuelta>` empieza en
uno (con `?circulo=` igual); `?circulo=1&hechos=dos_relojes` lo hace salir solo;
`?inercia=0` los quita. El estado se lee en `window.yssa_inercia`.

### Las casas, por dentro

A la puerta de cada casa o comercio en el que se entra hay un felpudo. Se
entra pisándolo de camino a la puerta (pasar de largo no entra) y se sale pisando el de dentro;
junto al reloj se lee a qué casa da. Cada interior es de quien es: la cocina de Edda, el cuarto
de las velas de Orla, las placas de Emil, el archivo, el taller, la
carpintería, la estación de bombeo, el comedor del viejo camino, la clínica y
la escuela. Dentro está quien su rutina pone ahí a esa hora (y entra o se va
por la puerta si la hora cambia mientras se está dentro), se miran los muebles
de cerca (queda apuntado en el cuaderno, una vez) y con `F` se piden y se
entregan encargos entre vecinos o se cambia algo en un comercio. Delante del
banco de casa, del rincón de las velas de Orla o del banco del taller, `F`
hace lo que allí se hace si se lleva con qué. Dormir (`G`, de noche) es
acostarse: el narrador pasa a su cama y se tapa hasta que vuelve la luz. Las reglas
están en `yssa_core::casas`, los datos en `assets/progresion/casas.ron` y el
dibujo en `assets/mapas/interiores/`. Para probar: `?inicio=dentro_casa_edda`, y
`?llevo=fruto:3,cordel:2` para empezar con algo encima (no guarda); con `!`
delante es una clave tal cual (`!e_pabilo_para_orla:1`, un encargo ya pedido).
`?hechos=a,b` da por ocurridos esos hechos del guion (tampoco guarda): el brote ya
sembrado es `?circulo=6&inicio=patio_del_viajero&hechos=sembro_entre_las_piedras`.
`?fichas=a-b,c-d` da por ganadas y atadas esas fichas, de dos en dos.

Se entra en todas las casas del Valle. Las de los barrios, sin dueño en los
libros, y las historias de catorce vecinos nuevos están en
`assets/progresion/vecinos.ron`. Por dentro, los muebles no se pisan y tapan a
quien pasa por detrás; cada cuarto se carga al ir a entrar en él. Para verlos:
`?inicio=dentro_casa_tilda` (o la casa que sea).

Los encargos tienen hoja propia en el cuaderno, «Encargos»: a la izquierda lo
pedido y sin llevar, a la derecha lo ya llevado. En una ventana más pequeña que 1280×720 la interfaz se encoge con ella
(`valle::escala_de_interfaz`).

El círculo 1 se juega como juego de laboratorio: en el laboratorio del
instituto, F abre el banco de medir (`yssa_core::laboratorio`, `banco.rs`,
`assets/progresion/laboratorio.ron`). Se mete una pieza en el recinto con su
gemela fuera, se le da cuerda cada día, se decide cuándo sacarla y comparar, y
se descartan causas cambiando una cosa cada vez. Para probar:
`?circulo=1&inicio=laboratorio`.

El círculo 2 se juega como juego de gestión contra el calendario: la tecla C
abre la agenda (`yssa_core::agenda`, `agenda.rs`,
`assets/progresion/agenda.ron`), con las semanas hasta el ensayo como tablero,
las citas del guion en su día y el trabajo del sótano contado por horas. Desde
ella se va a cada sitio pagando el camino. Para probar: `?circulo=2`.

El círculo 3 se juega como observación en primera persona: sentado en la
cápsula (`yssa_core::observacion`, `capsula.rs`, `assets/progresion/capsula.ron`)
se mueve la mirada con WASD o arrastrando y E mira de cerca lo que queda en el
centro, con lo que cuesta dicho antes. Para probar: `?circulo=3`, y
`?circulo=3&mirado=miro_la_abertura,reviso_la_consola` da por hechas, en orden,
las acciones de la lista. El estado está en `window.yssa_capsula`.

El círculo 4 se juega como desciframiento: en la cápsula, F abre la matriz de
luces (`yssa_core::matriz`, `matriz.rs`, `assets/progresion/matriz.ron`). Se
dibuja con luces para que del otro lado entiendan, y se deduce qué dicen sus
signos comparando lo que enseñan. En los círculos 3 a 5, lo que no tiene vuelta
lleva la tecla X y se pregunta antes (`desvios.rs`). Para probar: `?circulo=4`.

El círculo 6 se juega como paseo en tercera persona con un brote que cuidar
(`yssa_core::brote`, `brote.rs`, `assets/progresion/brote.ron`): se riega, se
aparta una piedra para que drene, se mide los sábados con el cordel y se espera en
el banco; cada cosa se hace con F donde está. `window.yssa_brote` dice cómo va.
De día, en el mercado del sur y en la plaza hay gente de ahora (`gente_de_despues.rs`):
ocho figuras sin nombre ni tecla, que solo están y por la tarde se van a pie a su casa.
Sus dibujos salen de `tools/arte/gente_de_despues.py`; `window.yssa_gente` dice dónde anda cada una.

Junto al reloj, mientras quede un sitio de abajo sin pisar, se lee «Por bajar:
la grieta, al oriente»: así se encuentra la parte de trepar y saltar.

### Varios planos

Sobre el suelo pintado van otros planos que no corren igual al andar
(`planos.rs`): sombras que cruzan despacio, motas doradas a media altura y matas
desenfocadas en primer plano, que se apartan del narrador. En los caminos se
levanta polvo al andar y en el pozo de la plaza y en el remolino hay ondas. Los
dibujos salen de `python3 tools/arte/planos.py assets/arte/valle`. Las grietas y
las galerías, de perfil, ya llevaban sus capas con paralaje (`grieta.rs`). Con
«reducir movimiento» solo quedan las sombras, quietas.

### Sonido

Los sonidos de `assets/sonido/` se sintetizan con `python3 tools/sonido.py` (numpy y
ffmpeg), sin grabaciones ni muestras de nadie. Cuándo suena cada uno y a qué volumen
está en `crates/yssa_game/src/sonido.rs`.

La música va por capas (`musica_1.ogg` a `musica_5.ogg`, la misma pieza y el mismo
largo): empieza una sola lámina y las demás entran según se llena el cuaderno
(fichas, ataduras y círculos abiertos; `ENTRA_CON`). Suenan todas a la vez desde el
principio, las que aún no tocan en silencio, para que entren a compás.

### Gente con hoja de perfil y sin reposo

Niko, Ivo, Arno y Elin tienen hoja de perfil y cara, pero aún no tiras de reposo ni
rutina (`valle::ELENCO_SOLO_DE_PERFIL`): de pie se ven con la primera celda de su
hoja y están donde el guion los pide. Las tiras de reposo que entrega arte van sin
recortar (600×900 por fotograma); antes de traerlas al juego se pasan por
`tools/arte/3d/empaquetar.py` de la rama de arte, que las recorta y escribe el
ancla en `reposo.ron`.

### Capturas

Para revisar sin jugar, el modo de capturas recorre la escala de círculos en
pasos de un cuarto (`circulo_0.00.png`, `circulo_0.25.png`…) y se cierra:

```sh
YSSA_CAPTURAS=capturas cargo run -p yssa_game
```

Convención de ángulos, la misma que usa el arte: elevación sobre el suelo, con
90° cenital (círculo 0), 70° (círculo 1) y 45° (círculo 2). En el código,
`inclinacion_grados` es el complemento: 0°, 20° y 45°.

## Gestión

El desarrollo se sigue en el [tablero del proyecto](https://github.com/users/tono88/projects/2)
y en los issues por hito.

## Licencias

- Fuentes Liberation Serif: SIL Open Font License 1.1 (`assets/fuentes/LICENCIA-Liberation.txt`).
- Sonidos de `assets/sonido/`: hechos para el juego con `tools/sonido.py`; ninguna muestra ajena.
