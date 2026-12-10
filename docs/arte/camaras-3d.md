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
