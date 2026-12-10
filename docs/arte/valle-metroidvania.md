# El Valle como metroidvania: arte (issue #69)

Todo va en mancha suelta, sin contornos, como el storyboard v2.1. Ana lo decidió el 8 de diciembre de 2026 para los personajes y los escenarios.

## Regiones
Las 11 regiones de `assets/progresion/valle.ron` tienen cada una su paleta de cinco manchas, sus materiales, su luz y sus motivos. Los datos están en `assets/arte/valle/regiones.json` y la lámina en `arte/valle-metroidvania/regiones/hoja_regiones.png` (en los archivos del proyecto).

| Región | Vista | Paleta (medios) | Luz |
|---|---|---|---|
| Los barrios | Cenital | `#e7c08f` `#c98a7a` `#9cb48e` | Mañana cálida |
| Lindero y terreno | Cenital | `#b7cfa4` `#9cc49a` `#c9a06a` | Abierta |
| Carpintería y viejo camino | Cenital | `#cfa577` `#a08060` `#a9c4b0` | Dorada, por rendijas |
| Estación y ramal sur | Cenital | `#8fb8c8` `#6f8fa6` `#b8704e` | Reflejos fríos |
| Galerías viejas | Perfil | `#5e4a40` `#d09a4e` `#f2c86e` | Solo la lámpara |
| Instituto y archivo | Mixta | `#d9cfb8` `#4f6a8a` `#a08a6a` | Blanca y pareja |
| El salón | Cenital | `#c7b2e0` `#9c8fc4` `#f2d48a` | Franjas que se corren |
| Grietas del norte | Perfil | `#a9a6a0` `#7d8a96` `#c9b07a` | Cenital, por la grieta |
| Borde norte | Perfil | `#dfe6ec` `#a9b4dc` `#8a8a8a` | Fría y lateral |
| Borde poniente | Mixta | `#e9a99b` `#d98a6a` `#c9a06a` | Atardecer rosado |
| La meseta | Cenital | `#f3e3b0` `#e7c08f` `#c4c9d0` | Total |

## Objetos que se reconocen siempre
Lámina: `arte/valle-metroidvania/objetos/objetos_reconocibles.png`.
- **Puerta de paso.** Marco de madera con hoja azul. Cerrada lleva tablón y candado dorado; abierta deja un umbral de luz amarilla.
- **La boca.** Es el umbral único de cambio de vista: un óvalo oscuro con anillo de piedras claras, un poste con banderola roja y una cuerda que baja. Es igual en todas las regiones y se ve igual desde arriba y de perfil, porque en la grieta asoma por el borde superior (ver `grietas_del_norte`).
  - **Animación, siempre la misma:** el narrador llega a la boca y se agarra a la cuerda. La cámara gira 90° alrededor de la boca, de cenital a perfil, en unos 0,8 s, mientras una aguada de papel cruza la pantalla y se lleva la vista anterior. Al terminar, el narrador ya baja por la cuerda en la vista de perfil. Para volver se hace lo mismo al revés.
- **Punto de guardado.** Es el banco del cuaderno: un tocón con anillos, el cuaderno abierto con lomo rojo y una vela. Sentarse en él guarda la partida y pasa el tiempo (`pasar_el_tiempo`).
- **Cámaras.**
  - **Naturales:** un tronco con un hueco oscuro y un brillo dentro.
  - **Construidas:** una caja metálica con lente de latón y una placa.
- **Instrumentos:** taladro (madera y broca), registrador (caja verde con rollo de papel y aguja roja), lámpara (latón y llama), visor de placas (marco con placa azulada) y captador (copa metálica con pulso de luz).

## Región de perfil de muestra: grietas del norte
Está en `assets/arte/valle/grietas_del_norte/` en tres capas con alfa:
1. **Fondo:** la pared lejana, terrazas lejanas y la luz que cae.
2. **Plano de juego:** paredes con terrazas, pasarelas de cuerda de Joel, poleas de Mara con cesta, la bomba vieja abajo y la boca arriba.
3. **Primer plano:** rocas oscuras y cuerdas que cuelgan.

Las capas se mueven a distinto ritmo (parallax 0,5 / 1 / 1,3).

## Narrador de perfil
Los fotogramas están en `assets/arte/valle/narrador_perfil/` (600×900, con alfa): reposo, caminar_1-4, saltar y trepar_1-2. Salen del mismo modelo que el narrador 3D y del dibujo cenital, con el mismo cuerpo y los mismos colores («el viajero no cambia»). Mira a la derecha; para ir a la izquierda se espeja.

## Mapa que se revela
Lo explorado aparece como una aguada con el pigmento acumulado en la orilla. Junto a la orilla se intuye a lápiz lo que viene, y lo demás es papel en blanco. Hay tres estados de muestra en `arte/valle-metroidvania/mapa-revelado/`. Las capas para el juego (`bevy/lapiz.png` y `bevy/papel.png`) y la receta de las máscaras están en `tools/arte/mapa_revelado.py`; la versión 2 de las muestras, ya con la plaza mayor, el mercado y la clínica del sur, está en `mapa-revelado/v2/`. La meseta y la cápsula van en una hoja aparte (`tools/arte/meseta.py`, `assets/mapas/meseta/`).

## Herramientas
Están en `tools/arte/3d/`: `lib3d.py`, `narrador3d.py`, `poses.py`, `sala.py`, `objetos.py`, `grietas.py`, `regiones.py` y `mancha.py`. Necesitan Blender como módulo (`pip install bpy`) y scipy.

## Piezas sueltas para el juego (pedidas por programación)

- `assets/arte/valle/grietas_del_norte/capa_2_juego.png` ya sale **sin narrador** (el juego pone el suyo). Para láminas con figura: `python3 tools/arte/3d/grietas.py --con-figura`. La geometría jugable no cambia, así que `assets/mundo/grieta_norte.ron` sigue valiendo.
- `capa_2b_torno.png`: la cuerda del torno de la derecha con su gancho, en capa propia de 1920×1080 alineada con las demás (contenido en x 1249-1264, y 154-585). Va entre la capa de juego y la de primer plano; se puede mover o animar aparte.
- `narrador_perfil/narrador_perfil_hoja_200x300.png`: la misma hoja de 8 cuadros reducida a 200×300 por cuadro (1600×300), para gráficas que no pasan de 4096 px.
- **La pasarela de abajo** (la que lleva a la cámara) sale ya de `capa_2_juego.png` y va en capa propia de 1920×1080, alineada con las demás, entre la de juego y la de primer plano. Hay tres versiones; el juego pone una:
  - `capa_2d_pasarela_rota.png`: partida en el centro, con cabos sueltos, una tabla colgando y el pasamanos caído. El hueco mide unos 103 px (1,9 m), así que se salta. El borde derecho queda unos 23 px más alto que el izquierdo.
  - `capa_2d_pasarela_rehecha.png`: la rehizo Joel mientras el narrador miraba. Lleva cuerda y tablas nuevas, más claras y cálidas (alguna tabla vieja aprovechada), ataduras, pasamanos doble y una estaca con nudo en cada anclaje.
  - `capa_2d_pasarela_entera.png`: la original, por si hace falta.
  - Las coordenadas están en `pasarela.json`, en px del dibujo con la y hacia arriba, como en `grieta_norte.ron`: extremos de cada mitad y ancho del hueco.
- **Huellas de la vuelta de la cámara** (lo que cambió mientras no estabas), cada una en su capa para encenderla aparte:
  - `capa_2d_huella_nudo.png`: una estaca nueva con vueltas de cuerda y un nudo, junto al torno, en la terraza de Joel.
  - `capa_2d_huella_marcas.png`: palotes en la pared, encima de la terraza de Joel, en los colores de las rutas (rojo, azul y ocre) y uno de carbón. Los pinta él.
- Generador: `python3 tools/arte/3d/grietas_pasarela.py <salida>`. `grietas.py` acepta `--solo=juego,pasarela` para rehacer solo esas capas.
- `elenco_perfil/<id>/`: el elenco de perfil con el mismo modelo, cámara y escala que el narrador (mismas 8 poses, mismos nombres: `<id>_perfil_reposo.png`, `<id>_perfil_hoja.png`, `<id>_perfil_hoja_200x300.png`). Hechos: `joel` (camisa naranja y pantalón azul como en el mapa, cinturón de herramientas, correa en bandolera y rollo de cuerda a la cadera), `clara` (siempre con Noa en brazos: los brazos no siguen la pose), `ari`, `edda` (pelo blanco recogido, chal ocre, falda, algo encorvada), `orla` (delantal sobre falda, pelo canoso recogido) `mara` (pelo gris muy corto, la más corpulenta), `ilse` (lentes redondos, melena oscura), `emil` (el más alto, abrigo largo, pelo revuelto) y `bruno` (lentes cuadrados). Los mayores llevan ojeras, surcos y patas de gallo. El reposo animado de cada uno está en `assets/arte/personajes/<id>/reposo/`.
- `piezas/`: con alfa, ancla abajo al centro.
  - `camara_natural_perfil.png` y `camara_construida_perfil.png`: a la escala de las capas de perfil (54,86 px por metro); `@2x` al doble.
  - `boca_cenital.png` (110×86, casi cenital, como el mapa) y `@4x` para acercamientos.
  - Generador: `tools/arte/3d/piezas_sueltas.py <pieza> <carpeta>`.

## Galerías viejas (#69)

Están en `assets/arte/valle/galerias_viejas/` y siguen el mismo esquema de tres capas que las grietas, a la misma escala (54,86 px por metro), así que el narrador mide lo mismo en todo el Valle.

- **Fondo:** pared clara y cálida, el exterior arriba, manchas de humedad y las columnas de luz de las lumbreras.
- **Juego:** cuatro bandas de roca con tres galerías entre ellas, y además:
  - dos pozos con escala;
  - la boca arriba a la izquierda, con su cuerda;
  - dos tapones de roca;
  - una puerta de paso cerrada en la galería del medio;
  - manos de ocre y escritura en las paredes;
  - el nivel de abajo inundado.
- **Frente:** solo en los bordes, para no tapar el juego: marcos de entibado, roca oscura en las esquinas y estalactitas.

`geometria.json` trae, en px de la imagen, los contornos de la roca maciza para las colisiones, las escalas, la cuerda de la boca, la puerta y la superficie del agua.


### Tramo de la mano ocre (galería de abajo)

La galería de abajo ya trae lo que pide el puzle de la cámara `mano_ocre`. Las piezas que se mueven van en capas propias de 1920×1080, alineadas con las demás. Las coordenadas están en `geometria.json`, en px de la imagen con la y hacia abajo.

- `capa_2e_agua_alta.png` y `capa_2e_agua_baja.png`: el agua del nivel inundado, alta y baja. `capa_2_juego.png` ya no trae agua; el juego pone una de las dos o pasa de una a otra. La orilla derecha queda seca.
- **La mancha** (lo que enseña Mara: «mira la pared, no el agua»): banda húmeda en la pared con una línea oscura hasta donde sube el agua. Va en la capa de juego. Su altura está en `agua.y_mancha`.
- **Bomba vieja** en la orilla izquierda: el cuerpo y el caño van en la capa de juego. La palanca va aparte, en `capa_2f_bomba_palanca.png`, dibujada vertical; gira sobre `bomba.eje_palanca` (−0,9 rad para agua baja, +0,9 para agua alta).
- **Balsa de Mara**, en `capa_2g_balsa.png`: troncos a lo largo, atados, con pértiga. Está dibujada sobre el agua alta; el juego la mueve en x y la baja con el agua.
- **Cámara de la mano ocre** en la orilla derecha: un hueco oscuro en la roca, en la capa de juego. Al lado va una mano ocre grande, en `capa_2h_mano_camara.png`, que es la que late como señal.
- Las manos de ocre de las paredes ahora son estampas planas (palma y cinco dedos en abanico), no bultos.
- **Vela de Orla**: `assets/arte/valle/piezas/vela_orla/vela_{entera,media,cabo,apagada}.png`, de 256×512 con el pie abajo al centro. Sirve para la mano del narrador y para la interfaz. Generador: `tools/arte/3d/vela_orla.py`.

## Vida en las grietas

Las grietas pasan a paleta cálida (sienas y ocres en lugar de grises azulados), con la misma geometría, así que `grieta_norte.ron` sigue valiendo. Llevan además:

- un hilo de agua con su poza en la pared del fondo;
- helechos en el borde de las repisas;
- lianas en capa propia, `capa_2c_lianas.png`, alineada con las demás, para que el juego las mezca; va entre juego y primer plano.

`assets/arte/valle/vida/luciernaga_64.png` (y `_32`) es una tira de 4 cuadros que late. El juego las suelta en el hueco de la grieta.

## Instituto y archivo (#69, región mixta)

`assets/arte/valle/instituto_archivo/` es el corte de perfil del edificio, en tres capas a la misma escala y con `geometria.json`. Está a 54,86 px por metro, con el centro de cámara en z = 9,3 m.

- **Planta baja:** sala de lectura con ventanales, mesas y lámparas de pantalla verde. Tiene la puerta del laboratorio, cerrada hasta el círculo 1.
- **Tres sótanos de legajos:** estanterías al fondo (decorado, sin colisión) y escaleras de mano corredizas para subir a los legajos altos.
- **Escalera del archivo:** tramos en zigzag por el hueco de la izquierda. Arriba está la boca, con piedras y banderola: solo baja quien sabe qué busca.
- **Montacargas:** a la derecha, con cables, jaula y torno. Lleva a la meseta más adelante.
- **Trampilla:** en el suelo del tercer sótano, la del sótano de la cámara.

`geometria.json` trae:

| Clave | Qué es |
|---|---|
| `macizo` | Losas y muros |
| `escalones` | Pares de puntos: el borde de cada peldaño |
| `escalas` | Las escaleras de mano |
| `puertas` | Las dos puertas |
| `montacargas` | El hueco del montacargas |

## Borde norte (#69, perfil)

`assets/arte/valle/borde_norte/` muestra la roca, que sube en escalones hacia la derecha; cada escalón es una cornisa. Por debajo se vacía sobre una neblina sin fondo: no se ve qué hay abajo, y nunca aparece el borde de la mesa.

- **Simas:** dos, con argollas a cada lado y una cuerda vieja rota. Se cruzan tendiendo cuerda (`rutas_y_cuerdas`).
- **Refugios:** tres nichos al pie de los escalones, donde esperar a que pase.
- **Poste de las pasadas:** marcas en grupos de cinco.
- **`capa_2b_sombra.png`:** la sombra que barre la pared («llega, ocurre, se va»). Es una franja oblicua; el juego la desplaza de izquierda a derecha con poca opacidad (35 % en la lámina).

Escala: 54,86 px por metro, con el centro de cámara en z = 9 m. `geometria.json` trae:

| Clave | Qué es |
|---|---|
| `macizo` | La roca |
| `tramos_rotos` | Las simas |
| `refugios` | Los tres nichos |
| `argollas` | Las argollas a cada lado de las simas |

## Borde poniente (#69, región mixta)

`assets/arte/valle/borde_poniente/` está a la misma escala que las demás regiones, con el centro de cámara en z = 9 m y el suelo a 3 m. De izquierda a derecha:

- **Hospital:** lonas, catres y una cruz roja.
- **Puente de la carpintería:** cruza una zanja y le faltan tablones; se abre con `madera_y_espera`. Al lado hay una pila de tablones.
- **Taller de Arno:** dos alturas, con escalera de mano, banco y el controlador de corte en la pared.
- **Línea de la cuadrilla:** una cuerda con banderas rojas entre dos estacas.
- **La rama:** un tronco tumbado de corteza con bandas. Tiene el corte con resina ámbar y el andamio de la cuadrilla con la sierra de dos mangos. No se lee nada humano.

`geometria.json` trae:

| Clave | Qué es |
|---|---|
| `macizo` | Suelo y rama |
| `plataformas` | Pares de puntos: el piso del taller, el tejado y el andamio |
| `escalas` | Las escaleras de mano |
| `puertas` | El puente y la línea de la cuadrilla |

## Secretos de sala (#76)

`assets/arte/secretos/`, con el índice en `secretos.ron`. Son piezas pequeñas de perfil en mancha suelta, sin halo ni salpicaduras, a la escala de las capas de perfil (54,86 px por metro; también en @2x). Cada archivo lleva el id del guion. El ancla es el (0,0) del mundo: el pie de la pieza, o el clavo en las de pared. Nada se lee como objeto de la sala: todo es de la gente del Valle.

| id | Región | Qué es |
|---|---|---|
| `cordel_de_otro` | grietas, repisa alta | Clavo con dos cordeles: uno largo con muchos nudos pequeños y otro corto con dos |
| `rincon_del_perro` | grieta de la bomba | Manta arrugada y un zapato de niño sin par. El perro de tres patas, echado, va aparte en dos tiras: `_perro_respirar` (en bucle) y `_perro_oreja` (levanta la oreja; se lanza cada tanto) |
| `raya_sin_nombre` | grietas | Rayas a alturas de niño, con su marca al lado, y una raya sola sobre una repisa con flores secas |
| `vaso_boca_arriba` | grietas | Repisa con vasos boca abajo y uno boca arriba, lleno |
| `atril_de_piedra` | galerías, en lo oscuro | Atril bajo de piedra con una hilera de puntos grabados en el canto. El juego lo oscurece hasta que llega la lámpara |
| `frascos_de_edda` | galerías | Frascos con la fecha en la etiqueta y uno apartado. La tabla que los tapa es `tabla_suelta`, aparte, para moverla |
| `plomada_del_borde` | borde norte, final de la cornisa | Estaca clavada y un cordel con nudos que cae por el borde, fuera del cuadro |
| `nombres_del_archivero` | último sótano del archivo | Mesa baja con un cojín gastado y, en la pared, una columna de renglones con distinta letra y un hueco libre debajo. No se leen nombres |
| `tablon_de_muescas` | borde poniente | Tablón apoyado con una hilera de muescas: hondas abajo y apenas rayadas arriba |
