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

- Una habilidad se gana sola en cuanto se cumple su `se_gana`; el guion no la entrega con un efecto. En
  `assets/guion` se usa `Tiene("habilidad")` solo donde una acción concreta la necesita (conectar el registrador).
- Las puertas son cosa del mundo: una escena no repite el requisito de la región en la que ocurre.
- Al resolver el puzle de una cámara, el motor marca su `id` como hecho (`Hizo("terraza_alta")`), entrega
  `da_ficha` ya como prueba y cobra el `coste`. Los cortes a la sala (Irene) cuelgan de esa marca.
