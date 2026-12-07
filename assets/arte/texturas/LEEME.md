# Texturas pintadas para la vista 3D

Son texturas de acuarela que repiten en mosaico, sin costura en los dos ejes. Cada una viene a 1024 y a 512 px, en PNG de color opaco (sRGB). Las vistas en mosaico 2×2 están en los archivos del proyecto (arte/texturas-3d/).

| Archivo | Para qué | Notas |
|---|---|---|
| `follaje` | copas | Toques de hoja verdes y amarillos, con luces sueltas. |
| `corteza` | troncos lisos | Surcos verticales: v sube por el tronco. |
| `corteza_bandas` | troncos del círculo 1 | Corteza con cuatro bandas de color (bufandas y ropa) que dan la vuelta al tronco: u alrededor, v hacia arriba. |
| `roca` | asientos-roca | Piedra cálida con poros y grietas finas de tinta. |
| `madera_mesa` | mesa | Seis tablones finos y claros. Las vetas van a lo largo de x. |
| `madera_suelo` | suelo | Cuatro tablones anchos y más oscuros. |
| `papel_grano` | postproceso | Escala de grises casi blanca. Se multiplica sobre la imagen final, en coordenadas de pantalla. |

Sin halos ni salpicaduras: van en la interfaz y en los planos cercanos, como dice la guía.

## Cómo está hecho
El ruido del lienzo es periódico y se pinta en un lienzo de 3×3. Cada pincelada se repite en las copias que tocan el bloque central, y ese bloque es la textura.

## Regenerar
`python3 tools/arte/texturas.py <salida> [nombres...]`. Tarda cerca de 1,5 min en total.
