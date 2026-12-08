# Progresión del Valle (`assets/progresion/`)

Datos del replanteo del 8 de diciembre de 2026: el Valle es un mundo 2D en acuarela que se abre con
instrumentos, saberes y deducciones, sin combate; al círculo de los árboles (3D pastel) solo se pasa
en las cámaras. El diseño completo está en la biblia, sección «Replanteo: dos juegos que se tocan en
las cámaras». El motor todavía no lee `valle.ron`: es la propuesta de datos para acordarla con programación.

- **Habilidad**: `id, tipo: Instrumento | Saber, de` (quién la da), `se_gana: Cond, abre, mirada`.
  Cada una abre rutas y además cambia cómo se observa. Las deducciones no son habilidades: son fichas.
- **Region**: `id, vista: Cenital | Perfil | Mixta, zonas` (ids del guion), `puertas`.
- **Puerta**: `id, umbral: Paso | Boca, abre: Cond, cerrada_dice`. `Boca` es el único umbral que cambia
  de vista (boca de grieta, pozo, escalera, montacargas), siempre con la misma animación. `cerrada_dice`
  es lo que el narrador anota en el mapa del cuaderno: por qué está cerrada, sin nombrar la herramienta.
- **Camara**: `id, zona, tipo: Natural | Construida, circulo, factor, se_gana: Cond, se_ve, puzle, da_ficha, coste`.
  Dentro pasa `factor` veces más tiempo fuera. En una natural se camina; en una construida se explora con la mirada.
- **Puzle**: los puzles 3D de la cápsula, con el capítulo del que salen y su coste abajo.

Condiciones: las de `assets/guion/LEEME.md` más dos nuevas, `Tiene("habilidad")` y `Circulo(n)` (círculo abierto).

Las cámaras naturales y los factores son ampliación del libro, pendiente de que la autora los valide.
