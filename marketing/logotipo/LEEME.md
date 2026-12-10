# Tres propuestas de logotipo para que Ana elija

Todas son letra a mano en acuarela: cada letra va suelta, con algo de giro y de salto, relleno de aguada, contorno sepia, halo pastel y goteos.

## Las propuestas
- **A «Copa»**: dos líneas escalonadas. La primera, «¿Y si fuéramos», va en tierra cálida. Abajo a la derecha, «árboles?» va en verde, sobre una copa vista desde arriba.
- **B «Anillos»**: tres líneas centradas dentro de los anillos de un tronco cortado, con bandas de color como las bufandas de los troncos. Funciona como sello o ícono cuadrado.
- **C «Raíz»**: versalitas altas sobre una raya de suelo de la que cuelgan raíces con luces del Valle. Es la que mejor se lee en una línea.

Cada propuesta tiene su versión en una línea (`*_linea`) para la cápsula pequeña de 462×174.

## Archivos
- `X.png`: transparente, para poner encima del arte.
- Las vistas sobre papel, los .ora y las pruebas sobre cada cápsula están en los archivos del proyecto (arte/key-art/logotipo/).

El título provisional de las cápsulas no se ha cambiado: se cambia cuando Ana elija.

## Fuentes
La base de las letras sale de fuentes con licencia SIL OFL 1.1, que permite usarlas en un logotipo comercial: Caveat (A), Kalam (B) y Amatic SC (C). Las fuentes y sus licencias están en `tools/arte/fuentes/`.

Para la versión final, Ana o un letrista puede repasar a mano la propuesta elegida.

## Regenerar
`python3 tools/arte/logotipo.py tools/arte/fuentes/ <salida> [keyart_maestro.png capsulas.json]`
