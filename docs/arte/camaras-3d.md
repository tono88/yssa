# Piezas 3D de las cámaras (#70)

Regla de las primeras cámaras: no puede leerse nada humano. Solo hay corteza, bandas de color y superficies, sin piel ni dedos.

Las piezas son `.glb` con un material estándar por color base, para que el juego les ponga encima su cel shading pastel (`cel.rs`). Las láminas, en cambio, son la referencia en mancha suelta. Generador: `tools/arte/3d/camaras3d.py <id> <carpeta> [--con-figura]`.

## hueco_del_grande (círculo 0, natural)

`assets/arte/3d/camaras/hueco_del_grande/`. Un tronco enorme de corteza con nueve bandas de color, que el juego hace subir y bajar: el tronco respira.

| Pieza | Qué es |
|---|---|
| `tronco` | El tronco, las vetas, los pliegues del pie y otros troncos pálidos a lo lejos |
| `bandas` | Las bandas, cada una como objeto aparte (`banda_0` a `banda_8`) para moverlas |
| `suelo` | El terreno sembrado con sus surcos |
| `brotes` | Los brotes del terreno |
| `cordel` | El cordel atado al tronco, con sus nudos a las alturas de los registros, las clavijas y dos estacas |

## terraza_alta (círculo 1, natural)

`assets/arte/3d/camaras/terraza_alta/`. Desde la terraza de Joel se ve, a lo lejos, una superficie enorme que baja pegada a una extremidad de corteza con bandas. Las tres láminas son las tres miradas: lejos arriba, bajando y apoyada en la llanura.

| Pieza | Qué es |
|---|---|
| `terraza` | La terraza de primer plano y su borde |
| `captador` | El captador en su trípode |
| `rutas` | Los postes de las rutas, con sus marcas de color y las cuerdas que se van a lo lejos |
| `lejos` | Otras terrazas y la llanura de vetas. La llanura mide 3 km y llega al horizonte: no tiene ningún borde a la vista, para que nada se lea como el canto de una mesa |
| `extremidad` | La extremidad con sus bandas |
| `superficie` | La superficie que baja |

El juego mueve `extremidad` y `superficie` juntas en vertical.

Escala: 1 unidad es 1 m del Valle (el narrador mide 1,75).

## mano_ocre (círculo 1, natural)

`assets/arte/3d/camaras/mano_ocre/`. Es la sala baja de las galerías, con la misma disposición que la demo «La mano ocre»: cinco lumbreras en la bóveda, en x = −8, −4, 0, 4 y 8. Se abre solo una a la vez y la columna de luz cruza la sala en lo que dura una vela. Las tres láminas muestran la lumbrera 0 abierta, la 2 abierta y la sala a oscuras con la vela. Escala del Valle: 1 unidad = 1 m.

| Pieza | Qué es |
|---|---|
| `sala` | Suelo, pared del fondo, paredes laterales y bóveda con cinco huecos de 2,3 m. Piedras sueltas |
| `lumbreras` | Marco de piedra de cada hueco, poste con perilla y cuerda que sube a la tapa |
| `tapas` | `tapa_0` a `tapa_4`, tapas de madera cerradas bajo cada hueco. Para abrirlas, se desplazan +2,45 m en x |
| `haces` | `haz_0` a `haz_4`, columnas de luz amarilla (emisivas). El juego enciende la de la lumbrera abierta y le pone transparencia |
| `placas` | Discos del suelo bajo cada lumbrera; se encienden cuando cae la luz |
| `manos_ocre` | Dos manos ocre en el suelo, junto a la primera y la última lumbrera. Son las que laten como señal |
| `escritura` | Estampas de manos y trazos de escritura de la gente del Valle en la pared del fondo |
| `vela` | La vela de Orla con su plato y la llama (emisiva), junto a la salida |
| `salida` | Aro de salida en el suelo |

Las manos son estampas planas de la gente del Valle, no manos de los grandes: no hay tonos piel ni nada que se lea como humano gigante.

## camara_del_laboratorio (círculo 1, construida)

`assets/arte/3d/camaras/camara_del_laboratorio/`. Es la cabina de acoplamiento del laboratorio de Emil: un cilindro de chapa con la puerta abierta, en una sala de paredes claras. Tiene los gemelos fuera y dentro (reloj, reacción y levadura), porque por dentro no se nota nada distinto y solo comparando los dos relojes se sabe que el tiempo corrió de otra forma. El cable, el higrómetro y el enchufe son las pistas que se descartan. Todo es de la gente del Valle: no aparece nada de los grandes. Escala: 1 unidad = 1 m del Valle.

| Pieza | Qué es |
|---|---|
| `sala` | Suelo, pared del fondo y lateral, zócalo, dos ventanas altas, estante con frascos |
| `cabina` | Cabina de chapa con hueco de puerta, techo, remaches y ojo de buey |
| `puerta` | Hoja de la puerta, abierta 0,5 rad, y pomo. Se gira en z alrededor de su canto |
| `mesas` | `mesa_fuera` junto a la pared y `repisa_dentro` en la cabina, con sus patas |
| `relojes` | `reloj_fuera` y `reloj_dentro`: esfera y marcas |
| `agujas` | Agujas de cada reloj como objetos aparte, para que el juego las gire por separado |
| `reacciones` | Matraz, cuello y líquido rosado, fuera y dentro |
| `levaduras` / `masas` | Cuenco y masa, fuera y dentro. El juego escala la masa en z para enseñar cuánto subió |
| `higrometros` | Un higrómetro en cada mesa (pista que se descarta) |
| `cable` / `enchufe` | Cable de la cabina al enchufe de la pared (pista que se descarta) |

## bajo_la_rama (círculo 1, natural, borde poniente)

`assets/arte/3d/camaras/bajo_la_rama/`. Una rama enorme baja en diagonal sobre el sitio de la tala y termina en un corte limpio de madera clara con anillos, de cara a quien llega. En el juego la rama se recoge sola desde el lugar del corte. No hay rojo, tonos piel ni formas de dedos: el extremo es un corte plano, y los troncos del fondo salen del cuadro por arriba para que no se lea ninguna punta redondeada. Escala: 1 unidad = 1 m del Valle; la rama mide 12 m de grueso.

| Pieza | Qué es |
|---|---|
| `rama` | Cilindro de corteza con vetas pegadas a la superficie |
| `bandas` | Cuatro bandas pastel alrededor de la rama, como las de los troncos del círculo 1 |
| `corte` | Anillos del corte (planos, sin luz), en el extremo bajo |
| `suelo` | Suelo del claro |
| `tala` | Tocones con su corte y troncos tumbados |
| `maquina` | La máquina alquilada: cabina, brazo y ruedas |
| `captadores` | Tres trípodes con tubo de latón, en los tres sitios posibles para los captadores |
| `lejos` | Tres troncos pálidos al fondo, muy altos |

El eje de la rama es (sen 0,55; −0,35; −cos 0,55) y el corte está en (2, 30, 6). Para que se recoja, el juego desplaza `rama`, `bandas` y `corte` juntos a lo largo de ese eje, hacia arriba.

## camara_grande (círculo 2, construida, sótano)

`assets/arte/3d/camaras/camara_grande/`. Es una plataforma de tablones con barandilla en el sótano del instituto, con el captador afinable. Delante están las hileras y, al fondo, sobre una plataforma alzada, uno aparte que levanta una extremidad. Es el círculo 2, así que la piel llega por grados: el de la plataforma lleva una sola banda tibia (`#e8cdb8`) y no hay caras ni dedos. Todos los troncos y la extremidad salen del cuadro por arriba, para que no se vea ninguna punta. Hay dos láminas: la extremidad colgando y la extremidad alzada. Escala del Valle: 1 unidad = 1 m.

| Pieza | Qué es |
|---|---|
| `sala` | Tablones, postes y barandilla de la plataforma de la cámara |
| `captador` | Trípode de hierro, tubo de latón, copa, caja con esfera de presión y cable |
| `perilla` | La perilla de afinar, aparte para que el juego la gire |
| `cinta` | Mesita y cinta de papel donde salen los pulsos |
| `pulsos` | `pulso_0` a `pulso_8`, marcas de la cinta. El juego las enseña cuando la señal está afinada |
| `hileras` | Tres filas de troncos con dos bandas pastel, a los lados del pasillo |
| `plataforma` | La plataforma alzada del fondo |
| `uno_aparte` | El tronco de la plataforma con tres bandas, y la última tibia |
| `extremidad` | Una sola malla con su origen en el hombro (30, 335, 200). Gira en y: π colgando, 0 arriba. Las láminas usan 2,75 y 0,55 |
| `lejos` | Muro pálido del fondo y suelo lejano |
| `salida` | Aro de salida sobre los tablones |

## capsula (círculos 2 a 5, construida, meseta)

`assets/arte/3d/camaras/capsula/`. El interior es fijo: un casco de chapa con la portilla hacia +y, el banco, la consola con la palanca del tiempo y el reloj. Lo que se ve por la portilla cambia por círculo, por grados, y hay un `.glb` de fuera para cada uno:

| Círculo | `capsula_fuera_cN.glb` | Qué se ve |
|---|---|---|
| 2 | `fuera_c2` | Filas de troncos con bandas pastel y una banda tibia (`#e8cdb8`) a la misma altura en todos |
| 3 | `fuera_c3` | Lo mismo, con una segunda banda tibia más ancha y más arriba |
| 4 | `fuera_c4` | Ya se lee gente, sentada tras respaldos corridos, pero en sombra: cada uno en un solo tono y sin rasgos |
| 5 | `fuera_c5` | Todo: caras, manos, la etiqueta con el nombre en el pecho (un renglón sin letra legible), respaldos tibios y la ventana al fondo |

Antes del círculo 4 no se lee nada humano. Los de la sala se hacen con el modelo del elenco, con otros colores y a escala ×110 (un grande mide unos 190 m del Valle). Las mallas están aligeradas para el juego, porque se ven de lejos.

| Pieza | Qué es |
|---|---|
| `casco` | Esfera de chapa con la portilla recortada y el piso |
| `portilla` | Aro de latón y remaches |
| `asiento` | Banco |
| `mandos` | Consola, palanca con pomo rojo y reloj |
| `meseta` | La meseta bajo la cápsula y la llanura de la sala |

Láminas en `arte/camaras-3d/capsula/` de project files: `capsula_lamina_dentro.png` y `capsula_lamina_c2.png` a `capsula_lamina_c5.png`. Estas láminas enseñan el giro, así que no van a material público.

## Pasada de coherencia (10 de diciembre)

- `mano_ocre`: pasa de violeta a piedra ocre y gris. Las placas apagadas son gris cálido.
- `camara_del_laboratorio`: paredes en crema, zócalo de madera y una luz más cálida y fuerte.
- `camara_grande` y la cápsula de los círculos 2 y 3: la corteza es más clara, del tono de la terraza y el hueco, y hay más cielo entre troncos.
  - En camara_grande se quitó la columna de hileras más cercana al pasillo.
  - En la cápsula, los troncos son más finos: seis por fila en vez de siete.
- No cambian ids, nombres de archivo, piezas jugables ni coordenadas: perilla, pulsos, extremidad y su hombro, agujas, tapas y haces siguen igual.
- Las versiones anteriores están en project files, en `arte/anterior-2026-12-10-coherencia/`.

## Segunda pasada, tras el tester 2 (10 de diciembre)

- **Cápsula, círculos 2 y 3:** ya no hay filas. Son troncos sueltos con separaciones y grosores distintos, con las bandas pastel y tibias a alturas distintas, y tres troncos cercanos que tapan parte del fondo. Así nada se lee como público sentado.
- **camara_grande:** la extremidad es más gruesa (radio 18) y más larga (750). Sale del cuadro, lleva una sola banda junto al hombro y tiene siete ramitas cortas, para que se lea rama y no brazo. El origen en el hombro y el giro en y no cambian.
- **Pieza nueva `escala`** en camara_del_laboratorio y camara_grande; en la cápsula va dentro de `asiento`. Es la referencia de escala del Valle junto a los bancos: una tabla apoyada, un rollo de cordel y un cabo. Regla del tester: los muebles del Valle siempre llevan cordel, tabla o persona cerca, y nunca se ven sus cuatro patas desde abajo.
- Las otras cámaras ya tienen su referencia del Valle: postes y cuerdas en la terraza, trípodes de los captadores bajo la rama, la vela y los postes en mano_ocre, y el cordel en el hueco del grande.
