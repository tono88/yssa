# Guía de estilo · acuarela cartoon cálida

Esta guía aplica la referencia que Ana eligió el 7 de diciembre de 2026 y manda sobre los bocetos anteriores. La imagen de referencia no se sube al repositorio: está en los archivos del proyecto, en `arte/referencia-estilo/`. Issues relacionadas: #14, #15 y #46.

![Hojas de personaje](img/hojas_personaje.jpg)

## La técnica

- **Papel blanco con textura.** Se deja mucho blanco sin pintar: en los brillos del pelo y la ropa, en la luz de las ventanas sobre el piso y en el margen irregular de la hoja.
- **Aguadas transparentes.** El color es plano por dentro y el pigmento se acumula en un borde fino y algo más oscuro. Hay flores de agua (*backruns*) y muy poco grano. Nada de fieltro ni de rayado de lápiz.
- **Húmedo en húmedo.** El color se escapa de la figura en halos pastel (amarillo, menta, lila, durazno, celeste, rosa) sobre todo alrededor del pelo, y se mezcla en los bordes.
- **Salpicaduras y goteos.** Van alrededor de los personajes importantes y en los márgenes, con medida. En una escena llena, la mayoría del público lleva halo leve y sin salpicaduras.
- **Contorno sepia fino** (`#6e4128`): tiembla un poco y a veces se corta. Las líneas de los ojos y la boca son más oscuras (`#2a1810`).

## Las caras

- Las cabezas son grandes: un adulto mide entre 3 y 3,5 cabezas y un niño unas 2,5.
- Los ojos son grandes, con iris marrón que casi llena el blanco, pupila oscura, dos brillos blancos y una línea de pestañas gruesa solo arriba. Con alegría o con sueño, los ojos se cierran en arco.
- Las mejillas son manchas húmedas rosa-coral que florecen. Hay pecas en las mejillas y la punta de la nariz es rosada.
- La sonrisa es abierta y deja ver los dientes, con hoyuelos. Cada personaje tiene expresiones propias en su hoja.
- El pelo es un casquete transparente con mechones en punta que termina sobre las cejas y nunca tapa los ojos.
- Cada personaje se distingue por su silueta y sus rasgos, no solo por la ropa:
  - el narrador es ancho, con barba de dos días, cejas gruesas, nariz grande y ojos pequeños;
  - Ilse es delgada y alta, con cara estrecha y lentes redondos;
  - Mara tiene unos 50 años: patas de gallo, surcos junto a la boca, ojeras, pelo gris muy corto y es la más corpulenta;
  - Ari tiene la cabeza más grande en proporción;
  - Emil tiene el pelo revuelto y es el más alto.

## A tamaño de juego

![Prueba a 128 y 64 px](img/prueba_tamano_juego.jpg)

Esta prueba la pidió el tester 2. A 128 px de alto, el halo se vuelve una nube turbia detrás de la cabeza y ensucia el pelo. A 64 px es solo una mancha que le quita lectura a la silueta. Las salpicaduras no se distinguen a ninguno de los dos tamaños. Las caras, en cambio, se siguen leyendo hasta en 64 px: ojos, mejillas y boca.

Por eso:
- **Los sprites de juego no llevan halo ni salpicaduras.** Sí conservan la aguada con borde, el blanco reservado y el contorno sepia.
- **Los halos van en retratos y planos cercanos:** tarjetas del cuaderno, diálogos ambientales, escenas clave y key art. También como efecto breve en un momento emotivo, por ejemplo un halo que florece y se seca en un segundo.
- **Las salpicaduras y los goteos van en la interfaz:** menús, bordes de pantalla y transiciones entre círculos.
- Se comprueba con `python3 tools/arte/prueba_tamano.py hoja.ora salida.png`.

## Paleta

| Uso | Colores |
| --- | --- |
| Halos y salpicaduras | `#f6d24a` `#9ed9c8` `#b9a3dc` `#f4a27a` `#8fc7e8` `#f7b6c2` `#c6e07a` |
| Piel | `#f0c4a0` `#e0ad86` `#c99470` `#f2cfae` `#a8714f` `#f6d6b8` |
| Mejillas y nariz | `#f2704f` `#f2875f` |
| Ropa (limpia, nunca gris barro) | `#7f9a4e` `#d0705e` `#4f93c2` `#c79a62` `#b08a4e` `#6f8f6a` `#d07890` |
| Madera del auditorio | `#d6a878` con juntas en sepia |
| Sombras | lila frío `#a99cc8`, transparentes |
| Valle | techos `#d9653f` `#e08a3a` `#c4503a` `#e6b05a`; cultivos `#c6e07a` `#6f9a3e` |

## La revelación por círculo

El mismo modelo 3D se pinta distinto en cada círculo. El giro se oculta al principio.

![Secuencia de círculos](img/secuencia_circulos_0-2.jpg)

| Círculo | Cámara | Cómo se ven los «árboles» | Gente del Valle |
| --- | --- | --- | --- |
| 0 | cenital, 90° | Copas de follaje en toques verde y amarillo, de tamaños sueltos. Los asientos son rocas. | Casas con techo a dos aguas, caminos, puentes y surcos en las grietas del piso. |
| 1 | 70°, perspectiva | Troncos con bandas de color y copas entre hoja y pelo. No se ven manos, piernas ni caras. | Polvo de luz. |
| 2 | 45°, perspectiva | Personas con las caras de esta guía. | Una mancha gris que respira, con chispas. |

### El viajero no cambia
Regla de Ana: el narrador es quien viaja entre círculos y se dibuja igual en los seis y en el regreso. Tiene el mismo diseño, la misma escala aparente y la misma acuarela, y nunca se vuelve árbol, luz ni figura lenta. Vale también para Clara, Ari y Noa cuando viajan con él. Lo que se transforma es lo que él mira:
- **Los árboles** se vuelven personas al subir de círculo.
- **La gente del Valle**, vista por él al atrasarse, se vuelve algo mucho más acelerado. La regla es «fantasmas cerca, insectos lejos»:
  - La familia y los cercanos son **fantasmas**: estelas cálidas en acuarela muy aguada. En el círculo 1 queda una pose de más detrás; en el 2, tres o cuatro poses a la vez, cada una más aguada; en el 3, solo deja silueta quien se queda quieto.
  - Los extraños y las multitudes lejanas son **enjambres**: personas nerviosas en el 1, luciérnagas que avanzan a tirones en el 2 y una nube que tiembla alrededor de la luz en el 3.

La hoja de exploración y los sprites de estela y de enjambre están en los archivos del proyecto (`arte/percepcion-valle/`). Los genera `tools/arte/percepcion.py`.

### Personajes: trazo fino
Feedback de Ana: nada de figuras básicas. Cada personaje se dibuja como vector en Inkscape, con capas por color, sombras, líneas y brillos (`tools/arte/svg/`). Después `tools/arte/lapiz.py` lo pasa a lápiz (grafito con grano de papel, una segunda pasada suelta y rayado en las sombras) sobre acuarela.

Las caras tienen forma definida: sien, pómulo, ángulo de mandíbula y mentón. La expresión es neutra por defecto, con poco rubor, y el aspecto es algo más realista sin romper el ambiente. `tools/arte/rostro.py` arma la cara con medidas por personaje.

Los círculos 3 a 5 seguirán la tabla de la biblia narrativa: escarcha, ciudad grabada y cada chispa una vida.

![Detalle del círculo 2](img/circulo2_detalle.jpg)

## Key art y cápsulas de Steam

El key art usa la vista cenital del círculo 0. El narrador aparece de espaldas en la roca del lindero, mirando hacia las copas, y una franja de sol cruza en diagonal. La gente del Valle se ve como luz. No hay caras humanas, ni los 220 años, ni Elin.

El título va en una capa aparte, con letra provisional, para cambiarlo por el logotipo final sin repintar. En la cápsula pequeña va sin halo ni goteos. Las cápsulas están en `marketing/steam/`.

![Key art](img/keyart.jpg)

## Archivos y herramientas

- `tools/arte/estilo.py` es el motor de estilo, compartido por todo el arte: aguada, contorno, halo, salpicaduras, goteos, papel y exportación a `.ora`.
- `tools/arte/acuarela.py` genera los bocetos de los círculos. Se usa con `python3 tools/arte/acuarela.py 2 salida/` y acepta `detalle` como tercer argumento.
- `tools/arte/hojas.py` genera las hojas de personaje: `python3 tools/arte/hojas.py salida/`.
- `tools/arte/keyart.py` genera el key art y las cinco cápsulas de Steam: `python3 tools/arte/keyart.py salida/`.
- `tools/arte/logotipo.py` genera las tres propuestas de logotipo (`marketing/logotipo/`), a partir de fuentes OFL que están en `tools/arte/fuentes/`.
- `tools/arte/texturas.py` genera las texturas que repiten en mosaico para la vista 3D (`assets/arte/texturas/`): follaje, corteza, corteza con bandas, roca, madera de la mesa, madera del suelo y grano de papel.
- Las fuentes editables son `.ora` por capas (halos, cuerpos, rostros, tinta, salpicaduras, etc.) y van por Git LFS a `assets/`. Mientras tanto viven en los archivos del proyecto, en `arte/`.
- Requisitos: Python 3, `numpy` y `Pillow`.
