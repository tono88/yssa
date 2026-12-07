# Sprites de juego, iconos y página del cuaderno

Esto es el arte para la versión jugable en Rust. Sigue la guía de estilo: los sprites no llevan halo ni salpicaduras, pero sí conservan la aguada con borde, el blanco de papel reservado y el contorno sepia. Los cuerpos son opacos, como si la acuarela se hubiera recortado del papel.

## Personajes

`personajes_128.png` y `personajes_64.png` son rejillas de 4 columnas, una animación por fila. Funcionan con `TextureAtlasLayout::from_grid(UVec2::splat(tamaño), 4, filas, None, None)`, y el índice de cada cuadro es `fila * 4 + columna`.

`personajes_<tamaño>.ron` y `.json` traen, para cada animación, el personaje, el nombre, `primer_indice`, el número de cuadros, los fps, si va en bucle y los rects.

**Ancla:** los pies están en (64, 117) en el cuadro de 128 y en (32, 58) en el de 64. La sombra de contacto ya viene en el sprite.

| Personaje | Animaciones |
| --- | --- |
| narrador | `reposo_` y `caminar_` en cada dirección: `abajo`, `arriba`, `izquierda`, `derecha`. Caminar tiene 4 cuadros a 8 fps y el reposo respira y parpadea. Además, `gesto_mira_reloj`. |
| clara | `reposo_abajo` y `gesto_saluda` |
| ari | `reposo_abajo` y `gesto_estira_cordel` |
| edda | `reposo_abajo` y `gesto_en_jarras` |
| ilse | `reposo_abajo` y `gesto_acomoda_lentes` |
| emil | `reposo_abajo` y `gesto_bebe` |
| mara | `reposo_abajo` y `gesto_brazos_cruzados` |
| joel | `reposo_abajo` y `gesto_hombros` |
| bruno | `reposo_abajo` y `gesto_senala_lista` |

Cada personaje se distingue por su silueta y sus rasgos:
- El narrador es ancho, con barba de dos días.
- Ilse lleva lentes redondos y Bruno lentes cuadrados con una lista en la mano.
- Mara y Edda tienen arrugas; Edda lleva chal y falda.
- Joel lleva ropa de obra y cinturón de herramientas.
- Emil es el más alto, con abrigo y taza.

Fuente: `sprites.py`. Se regenera con `python3 sprites.py salida/`: cada cuadro se pinta a 256 px y se reduce con alfa premultiplicado.

## Iconos de interfaz

Son cinco: `ficha`, `nudo` (el nudo del cordel), `aviso` (aviso al margen), `reloj_humano` (el reloj del padre, que atrasa nueve minutos) y `reloj_valle` (la columna de luz que se corre sobre el anillo de las generaciones).

Vienen en tres tamaños, 128, 64 y 32. Hay una tira por tamaño (`iconos_<tamaño>.png`, en el orden de `iconos.ron`) y también cada icono suelto (`icono_<nombre>_<tamaño>.png`).

## Página del cuaderno de Ilse

`cuaderno_pagina.png` mide 1024 × 1448. Tiene renglones cada 46 px a partir de y = 210, el margen rojo en x = 150, la cabecera de la tabla de Ilse, perforaciones, un clip y un aro de café. Hay una versión a la mitad (`_512`) y otra por capas (`.ora`).

`cuaderno_pagina.ron` da el área libre para colocar las fichas.

`iconos_vista_previa.png` muestra los iconos sobre la página.
