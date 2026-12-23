# Personajes en crayón (Ana, 2026-12-23)

Pedido de Ana: «que el caminar y las caras sean 2D, como dibujados con crayón; que el caminar sea más
natural; el cuerpo de los personajes más definido, pero natural». Para los **personajes** esto sustituye a la
mancha suelta sin contorno del 8 de diciembre. Los escenarios y el 3D de las cámaras no cambian.

## Cómo se hace

Sigue habiendo un solo modelo por personaje (narrador3d.py, personaje3d.py), y de ahí salen el perfil, el
reposo y el retrato. Así el viajero se ve igual en todas partes. Lo que cambia es el acabado:

1. **Dos pasadas por cuadro** (`YSSA_IDS=1`, en `lib3d.render`). Primero el render de siempre (toon). Después
   una pasada plana, sin sol y con luz igual en todas partes, donde cada zona de color sale lisa.
2. **`tools/arte/3d/crayon.py`** (`crayon_capa`, con la misma firma que `mancha_capa`):
   - **Contorno.** Sale del borde del alfa y de las fronteras entre zonas de la pasada plana. Así la sombra
     no dibuja líneas, pero ropa, piel, pelo, ojos y cejas sí se separan. Es una línea de cera marrón
     oscuro, de grosor irregular, que se corta en el diente del papel.
   - **Relleno.** Es el color propio de la zona con una media sombra blanda, coloreado con trazos de cera
     en dos ángulos. El papel asoma más en los claros que en los oscuros, pero nunca deja huecos dentro de
     la figura.
   - **Temblor de mano.** El trazo se mueve un poco entre cuadros: hay tres semillas que se alternan.
3. **Cuerpo más definido.** El pecho y la cadera tienen fondo y la cintura es algo más estrecha, en los dos
   modelos.
4. **Andar natural en 8 tiempos** (`poses.paso`):
   - el pie de apoyo se queda en el suelo y va hacia atrás;
   - el talón se levanta antes de despegar;
   - la rodilla del pie que vuela se dobla y llega estirada;
   - la cadera baja en el contacto y sube al pasar;
   - el pecho va un poco adelantado;
   - los brazos van al revés que las piernas, con el codo blando.

## Qué hay

| Qué | Dónde | Formato |
|---|---|---|
| Perfil | `assets/arte/valle/narrador_perfil/` y `assets/arte/valle/elenco_perfil/<id>/` | `<id>_perfil_hoja_200x300.png`: 8 celdas (reposo, caminar 1-4, saltar, trepar 1-2), la que lee el motor hoy. `<id>_perfil_hoja12_200x300.png`: 12 celdas (reposo, caminar 1-8, saltar, trepar 1-2). Celdas de 200×300, pies en y 279, mirando a la derecha. Cuadros sueltos a 400×600. |
| Andar por direcciones | `assets/arte/valle/narrador_perfil/narrador_andar_200x300.png` y `assets/arte/valle/elenco_perfil/<id>/<id>_andar_200x300.png` | 9 columnas (de pie, caminar 1-8) × 5 filas: perfil a la derecha, de frente, de espaldas, diagonal de frente (abajo a la derecha), diagonal de espaldas (arriba a la derecha). La izquierda sale en espejo. A la altura de los ojos, sin picado (`andar_hoja.py`, `YSSA_GIRO`). |
| Reposo | `assets/arte/personajes/<id>/reposo/` | Las mismas tiras y el mismo `reposo.ron`. |
| Caras | `assets/arte/retratos/retrato_<id>.png` y `_web.png` | 1024×640 con celdas de 256×320: fila 0 respirar, fila 1 el gesto propio. Están los diez, con su `.json` y `entradas_interfaz.ron`. |

## Regenerar

```
cd tools/arte/3d
export YSSA_IDS=1
python3 perfil_hoja.py <salida> <id>            # sin id: el narrador
python3 retratos.py <id> [<id> ...]             # sale en /tmp/retratos
python3 anim.py <id> <salida> <anim>            # un proceso por animación (bpy muere en renders largos)
```

Los sprites del mapa cenital (`assets/arte/sprites3d/`) siguen en mancha. Para pasarlos a crayón, cambiar
`mancha_capa` por `crayon_capa` en `sprites3d.py` y volver a montar el atlas.

Rasgos pequeños (ojos, boca, cejas, monturas y surcos) se pintan con su propio color y sin contorno. Si se contornean por los dos lados, se cierran en una mancha. Las monturas van en tono medio.

## Gente nueva (2026-12-23)

Vera, Niko, Ivo, Arno, Elin, Leira, Noa, Kai, Aron y Erik están en `personaje3d.ELENCO`. Cada uno tiene hoja de perfil (8 y 12 celdas) y retrato, y su gesto de reposo es uno de los que ya existían (`anim.ANIMS_DE`), hasta que tenga uno propio. Elin y todo lo de 220 años después no van a material público.

El andar de frente y de espaldas usa `poses.paso(frontal=True)`: el pie que avanza sube más, la rodilla se dobla y el cuerpo se mece de un pie al otro. Las diagonales están a 30° del frente.
