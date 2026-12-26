# Mapa explorable del Valle · círculo 0 (issues #27 y #45)

Este es el primer mapa jugable del Valle, visto desde arriba a la escala del Valle y en la acuarela de la guía de estilo. Está pensado para explorar, no para elegir diálogos (#45): las rutas secretas y los rincones se descubren caminando.

- **Tamaño:** 4096 × 2560 px.
- **Escala:** 1 px son 0,2 mm del salón, así que el mapa cubre 82 × 51 cm de piso.
- **Oeste:** la piedra porosa del Valle viejo, con las galerías, las casas de los personajes, la escuela, el archivo y la carpintería.
- **El lindero:** la piedra de la frontera; el mirador está encima.
- **Este, el salón:** vetas paralelas y dos grietas habitadas, que son las juntas de los tablones.
  - Los soportes en serie son las patas de las sillas, siempre a la misma distancia.
  - El gran árbol tiene raíces, un tronco con una banda de color y una copa.
  - Al pie del árbol está el terreno de la familia.

## Para programación (Bevy)

En la carpeta `bevy/` está lo que se carga directamente. Todas las imágenes miden lo mismo, tienen el origen arriba a la izquierda y la y crece hacia abajo.

| Archivo | Uso |
| --- | --- |
| `fondo.png` | Todo lo estático ya compuesto: suelo, grietas, cultivos, caminos, sombras, rincones, edificios, soportes, gran árbol y tinta. Es un sprite de fondo. |
| `luz.png` | La franja de luz, con mezcla normal. Se desplaza hacia el poniente con el reloj del Valle (columna de la luz). |
| `copas.png` | Las copas del gran árbol, encima del jugador. Hay que bajarles el alfa cuando el jugador entra debajo. |
| `salpicaduras.png` | Decoración de los bordes. |
| `etiquetas.png` | Nombres de zonas y rincones, para depurar o para el mapa del cuaderno. |

En la carpeta principal están los datos:

| Archivo | Uso |
| --- | --- |
| `zonas.png` | Un color plano por zona, sin suavizado. Se consulta el píxel bajo el jugador para disparar `EnZona`. El gris (40, 40, 40) es `salon`. |
| `zonas.ron` | Las 23 zonas (las 22 del guion más el taller de Bruno) con su forma (Rect o Elipse), su color en `zonas.png`, las rutas con sus puntos y la lista de capas. Los ids son los de `assets/guion/circulo_0.ron`. |
| `rincones.ron` | Los rincones que se descubren: id, posición, zona, texto y la ruta que abren. |
| `colision.png` | Blanco se camina y negro está bloqueado. Bloquean los soportes, las raíces del gran árbol, las casas, los poros hondos y los bordes de las grietas. |

En `colision.png`, las grietas solo se cruzan por:
- el puente azul;
- las terrazas de la bomba;
- la junta de cabeza;
- las rampas junto al lindero;
- el paso del matorral gris.

Para pasar de píxeles a coordenadas de mundo, con el mapa centrado: `x_mundo = x - 2048` y `y_mundo = 1280 - y`. Los PNG grandes deberían ir por Git LFS si se suben a `assets/`.

## Rutas

- **Visibles:** el viejo camino, el camino del lindero, el ramal sur y los caminos por el fondo de cada grieta.
- **Secretas (punteadas):**
  - el túnel de las galerías, bajo la piedra, hasta el fondo de la casa de Edda;
  - el rastro de piedras doradas hasta las terrazas;
  - el paso del matorral gris;
  - el puente azul sobre la grieta norte.

## Rincones

El remolino, la cúpula fría, la cúpula rosa, el puente azul, el matorral gris, las piedras doradas, el tronco negro, la pared pintada de la grieta norte, el túnel viejo y la mano ocre.

Los nombres que ve el jugador nunca nombran el objeto humano (nudo, clavo, botón, hilo, pelusa, migas): eso destaparía la mesa. Los ids sí los usan, para el equipo. Los textos tienen el visto bueno del guionista. La mano ocre no lleva texto en `rincones.ron`, porque el juego lo toma del guion (`circulo_0.ron`) y así no hay dos fuentes.

## Fuentes

- `mapa_valle.ora`: todas las capas por separado, para editar en Krita o GIMP. Normalmente las capas se mezclan en multiplicar; papel, copas y etiquetas van en mezcla normal.
- `capas/`: un PNG por capa.
- `mapa.py` y `estilo.py`: el generador. Se usa con `python3 mapa.py salida/`.

## Relieve

A ras de mapa el Valle no se ve plano. `tools/arte/relieve.py <carpeta de trabajo> <destino>` vuelve a pintar el mapa con `mapa.py`, pero levanta lo que tiene altura y lo deja aparte:

- `suelo.png`: el suelo con luz del noroeste, las sombras del terreno (las de las casas las tiende el juego y giran con la hora: `relieve.rs`, `mover_el_sol`), la piedra del mirador con su cantil y la pared de las grietas. Va encima de `fondo_borde.png`, que sigue siendo la hoja plana que se ve al subir la mirada.
- `volumenes.png` y `volumenes.ron`: lo que está de pie (casas, puestos, el carro, los pilares, los troncos y las matas) y dónde va cada pieza. `orden` es la `y` con la que se compara quien pasa: quien pisa más al sur va delante. Las piezas con `tapa` se aclaran cuando el narrador queda detrás.

La piedra del mirador levanta a quien se sube (`yssa_core::relieve::alza_en`, la misma cuesta que `altura_de_la_piedra` en `relieve.py`: si cambia una, cambia la otra).

`mapa_a_juego.py` borra de `etiquetas.png` el título y la escala de la lámina, que nombran la sala.

## Gente

`zonas.ron` trae las `puertas` de los edificios. La gente sigue `assets/progresion/rutinas.ron` y va a pie por la rejilla (`Mapa::camino`). Como las casas se ven de frente, se entra por el pie de la fachada dibujada; la puerta del plano solo se usa donde no hay casa de pie.

## Vegetación

Las matas, flores, helechos y juncos del mapa no están pintados en la hoja ni guardados en ningún
archivo: los siembra `crates/yssa_game/src/vegetacion.rs` (`sembrar`) a partir del mapa, siempre igual.
Crecen donde se pisa, más en el lindero y el terreno, flores en el barrio de la luz, juncos junto al
agua; nada en los caminos, delante de las puertas, en las plazas ni sobre lo que se trabaja. Se mecen
con el aire del clima, se apartan al paso y toman el color de la hora.

Los dibujos salen de `tools/arte/vegetacion.py assets/arte/valle/vegetacion` (celdas de 96 × 128 con el
pie en (48, 122); el orden de `NOMBRES` es el mismo en el generador y en `vegetacion.rs`, y una prueba
comprueba el tamaño de la hoja). En la misma hoja van los bancales por etapas, la pila, la caja de
semilla, el cajón de recortes y lo que flota con el clima.

## Fauna

Los animales tampoco van en ningún archivo del mapa: los reparte `yssa_core::fauna` (`poblar`) a partir de
las zonas, las flores, el agua, las lumbres y los tejados, siempre igual. Solo dan vida: no dan fichas ni
piden nada. Cada especie tiene su hora y su tiempo; quien anda cerca los espanta y quien se queda quieto los
ve volver. Nadie aparece ni desaparece a la vista: entran y salen por el borde o se esconden. Cada tanto
cruza un bando muy alto, con su sombra en el suelo. El perro de tres patas va con Joel y lo espera a la
puerta. Con «Reducir movimiento» no hay mariposas, libélulas, polillas ni bandos altos.

Los dibujos y `perchas.ron` (dónde se posan en cada pieza de `volumenes.ron`) salen de
`tools/arte/fauna.py`: si cambian las casas hay que volver a pasarlo, y una prueba avisa. El orden de
`NOMBRES` es el mismo en el generador y en `crates/yssa_game/src/fauna.rs`. El aleteo, los trinos y el croar
son de `tools/sonido.py`.

Si se rehace el mapa, después de `tools/mapa_a_juego.py` hay que volver a correr, desde la raíz del repo, `tools/arte/casas_de_barrio.py assets/mapas/valle_c0` (las puertas de las casas de alrededor) y `tools/arte/muebles_instituto.py assets` (las mesas del Instituto, `muebles.ron`, y sus celdas en `rejilla.bin`).
