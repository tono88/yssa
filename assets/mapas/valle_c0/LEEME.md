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
| `zonas.png` | Un color plano por zona, sin suavizado. Se consulta el píxel bajo el jugador para disparar `EnZona`. El gris (40, 40, 40) es `salon`, el piso de vetas al oriente. El gris (90, 90, 90) es `piedra_poniente`, la piedra del Valle viejo que no es otra zona. |
| `zonas.ron` | Las 24 zonas (las 22 del guion, el taller de Bruno y `piedra_poniente`) con su forma (Rect o Elipse), su color en `zonas.png`, las rutas con sus puntos y la lista de capas. Los ids son los de `assets/guion/circulo_0.ron`. |
| `rincones.ron` | Los rincones que se descubren: id, posición, zona, texto y la ruta que abren. |
| `colision.png` | Blanco se camina y negro está bloqueado. Bloquean los soportes, las raíces del gran árbol, las casas, los poros hondos y los bordes de las grietas. |
| `bevy/fondo_borde.png` | El mismo `fondo.png`, con alfa en un borde de acuarela irregular de unos 160 px. Va sobre el plano de `madera_mesa` para que la hoja se funda con las vetas, sin orilla de papel. |
| `bevy/borde.png` | Solo la máscara de ese borde (blanco = mapa), por si se aplica en un shader. Las capas `luz`, `copas` y `salpicaduras` ya no llevan margen de papel: se recortan con la misma máscara. |

Cada edificio con zona tiene una puerta que se ve. Hay 11: casa del narrador, comedor, casa de Edda y su fondo, escuela, archivo, instituto, carpintería, casa de Orla, taller y estación de bombeo. Cada puerta lleva un umbral claro en el muro, una hoja oscura con pomo, un escalón de piedra afuera y un caminito que llega desde la ruta más cercana. En `colision.png` el escalón es pisable y hay una muesca en el muro para tocar la puerta. La carpintería y el fondo de Edda tienen además el interior pisable, con un pasillo desde la puerta. En `zonas.ron`, la lista `puertas` trae para cada puerta su zona, el punto de llegada (x, y) sobre el escalón, el `umbral` en el muro, el `lado` (N, S, E u O), el `angulo` hacia afuera y el `interior` que abre. Cuatro zonas crecieron lo justo para que su escalón quede dentro: casa_edda_fondo, archivo, carpintería y estación de bombeo.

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


## Ampliación del 10 de diciembre (regiones cenitales que faltaban)

- **Zonas nuevas en este mapa:** `plaza_mayor`, `mercado_sur` y `clinica_sur`.
  - La plaza mayor es un óvalo de losas con un pozo y cuatro bancos, entre la casa del narrador y la de Edda. Se camina por toda ella y la unen dos caminitos con el viejo camino y con el del lindero.
  - El mercado del sur son puestos con toldo, al aire libre, junto al ramal sur.
  - La clínica del sur es una casa de techo verde pálido con huerto. Tiene puerta al norte, que es la puerta número 12.
  - Ruta nueva: `camino_del_mercado`, del ramal sur al mercado y la clínica.
  - Los colores de `zonas.png` se reasignan al regenerar el mapa: hay que leerlos siempre de `zonas.ron`.
- **La meseta va en una hoja aparte:** `arte/mapa-meseta/` en project files y `assets/mapas/meseta/zonas.ron` en el repo. Mide 2048 × 1280, con la misma escala y el mismo formato.
  - Zonas: `meseta`, que es todo lo pisable, y `capsula`, el cerco.
  - Puertas: el montacargas, donde se llega desde el instituto, y la escotilla de la cápsula.
  - El negro de `zonas.png` es la caída fuera de la meseta.
  - Generador: `tools/arte/meseta.py`.
- **Mapa que se revela:** `bevy/lapiz.png` es el mapa entero a lápiz y `bevy/papel.png` es el papel en blanco.
  - Las capas van en este orden: papel abajo, después el lápiz con alfa = cerca de lo explorado, y arriba el fondo con alfa = explorado.
  - Las dos máscaras salen de `zonas.png`, dilatadas con borde irregular. La receta es `mascara()` en `tools/arte/mapa_revelado.py`.
  - Hay muestras de tres estados en `arte/valle-metroidvania/mapa-revelado/v2/`.
- El mapa de antes de este cambio está en `arte/mapa-valle-anterior-2026-12-10/`.

## Zonas añadidas para los círculos 1 y 2 (2026-12-10)

- **Instituto** (región Mixta `instituto_y_archivo`). Está entre el archivo y el estacionamiento y se ve en planta, sin techo.
  - Salas: `laboratorio_biologia`, `direccion`, `escuela_tecnica` (el aula del tercer piso, con ventanas al norte) y `laboratorio` (con la cámara).
  - Abajo, `instituto_pasillo`, con la entrada `entrada_del_instituto` al sur.
  - `sotano` es la bajada del extremo este del pasillo (Boca `sotano_de_la_camara`).
  - Las salas se comunican con el pasillo por vanos; los muros entre salas bloquean.
- **`casa_emil`**: una casa pequeña de una sola ventana, con macetas al lado sin luz. Está al este del archivo.
- **`casa_orla_entrada`**: el escalón de la puerta de Orla.
- **`camino_del_lindero`**: también es una zona. Es el tramo del carro detenido, al este del lindero, y usa el mismo id que la ruta.
- **Puente de tablones** (`puente_de_la_carpinteria`): cruza la zanja del poniente, al oeste de la escuela y de la casa de Orla. Su puerta en `zonas.ron` es la última, de zona `piedra_poniente`, en (30, 2108), y lleva a la hoja `assets/mapas/borde_poniente/`. Las imágenes de esa hoja están en project files `arte/borde-poniente/`.
- El mapa anterior está en project files `arte/mapa-valle-anterior-2026-12-10b/`. Al regenerar cambian los colores de `zonas.png`, así que hay que leerlos de `zonas.ron`.
