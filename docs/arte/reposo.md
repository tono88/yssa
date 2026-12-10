# Animaciones de reposo (#77)

Los personajes nunca están quietos: respiran siempre, y de vez en cuando hacen su gesto propio. Los gestos salen de la biblia, sección «Gestos de reposo». Ana todavía no los ha validado, así que pueden cambiar.

## Archivos

`assets/arte/personajes/<id>/reposo/` contiene:

- `reposo.ron`: la lista de animaciones.
- Una tira PNG por animación y vista: `perfil_<anim>.png` y `cenital_<anim>.png`. El narrador tiene además el mapa cenital en sus cuatro direcciones: `cenital` (de frente, mirando abajo en pantalla), `cenital_arriba` (de espaldas), `cenital_izquierda` y `cenital_derecha`.

Cada tira es una fila de fotogramas del mismo tamaño, con alfa. Todos los personajes están a la misma escala: el narrador (1,75 m) mide 256 px, es decir, unos 146 px por metro. Ari mide menos porque es un niño. En las capas de perfil (54,86 px por metro) hay que multiplicar por 0,375.

Cada `Anim` de `reposo.ron` lleva estos campos:

| Campo | Qué es |
|---|---|
| `nombre` | Nombre de la animación |
| `vista` | `perfil`, `cenital` (mirando abajo) o, solo el narrador por ahora, `cenital_arriba`, `cenital_izquierda`, `cenital_derecha` |
| `archivo` | Tira PNG de esa animación y vista |
| `fotogramas` | Número de fotogramas de la tira |
| `ancho`, `alto` | Tamaño de un fotograma, en px |
| `ancla` | Los pies, en px desde la esquina de arriba a la izquierda del fotograma |
| `bucle` | Si la animación se repite sin parar |
| `dur` | Segundos de cada fotograma |

## Personajes

| Personaje | Bucle de base | Gestos (una vez, y se vuelve al bucle) |
|---|---|---|
| narrador | `respirar` | `mirar_reloj` (saca el reloj de su padre, lo mira, lo guarda sin darle cuerda), `palpar_bolsillo` (dos golpecitos al bolsillo), `acomodarse` |
| clara | `mecer_a_compas`, porque siempre lleva a Noa; `respirar` si se suelta | `mirar_a_noa`, `noa_mano` (Noa abre y cierra la mano, mira un punto vacío y se ríe) |
| ari | `respirar` | `cordel` (enrolla el cordel y cuenta los nudos), `balancearse` |
| joel | `respirar` | `nudo` (sube el cordel al pecho y aprieta el nudo de dos tirones, codos abiertos; legible a 75 px), `mirar_marcas` (apoya el hombro y mira arriba, a las marcas) |
| edda | `respirar` | `alisar_mantel` (en jarras con una mano, se inclina y alisa el mantel en dos barridas largas), `enderezar_silla` (se inclina y endereza una silla que ya estaba derecha) |
| orla | `respirar` | `contar_dedos` (cuenta con los dedos contra el pulgar), `oler_olla` (levanta la tapa y huele) |
| ilse | `respirar` | `cuadrar_legajos` (golpea el canto de los legajos contra la mesa), `subir_mangas` |
| emil | `respirar` | `girar_anillo` (gira el anillo con el pulgar), `taza_vacia` (levanta la taza, está vacía, la deja en su marca) |
| bruno | `respirar` | `saludar` (saluda a alguien que pasa aunque no pase nadie), `revisar_libreta` |
| mara | `respirar` | `escuchar_pared` (apoya la palma en la pared y escucha con la cabeza ladeada), `brazos_cruzados` |

## Reglas para el motor

- **Desfase:** cada personaje empieza el bucle en un fotograma al azar. Si dos personajes respiran a la vez, se ven sincronizados, y eso es bloqueante (criterio F).
- **Frecuencia del gesto:** cada 8 a 20 s, al azar. El gesto propio sale más a menudo que el secundario. Nunca se encadenan dos gestos seguidos.
- **Volver al bucle:** el primer y el último fotograma de cada gesto son la pose de reposo, así que se vuelve a respirar sin salto.
- **Cámara:** nadie mira a cámara.
- **Narrador:** sus gestos son los mismos en todos los círculos («el viajero no cambia»).
- **Generador:** `tools/arte/3d/anim.py <id> <carpeta> [anims]` renderiza las tiras a 600×900. Luego `tools/arte/3d/empaquetar.py <carpeta>` las recorta y las lleva a la escala de juego.

## Retratos del cuaderno

`retrato_<id>.png` mide 1024×640: una rejilla de 4 columnas con celdas de 256×320.

- **Fila 0:** respirar, en bucle.
- **Fila 1:** el gesto. Narrador: el reloj. Clara: a compás. Ari: el cordel.

Las entradas van en `interfaz.ron`, en el grupo `retratos`. Generador: `tools/arte/3d/retratos.py`.

## Siluetas propias (2026-12-10, veredicto del tester 2)

A 30-75 px el elenco se distinguía por color, no por forma. Cada personaje lleva ahora una `postura` (desplazamiento
fijo de nodos en `personaje3d.py`) y un objeto que cambia la silueta:

- **Clara**: falda larga hasta el tobillo, espalda recta hacia atrás (sostiene a Noa); con falda el paso es corto
  (las piernas siguen la pose al 45 %), también en Edda.
- **Ari**: mochila ocre a la espalda, pelo revuelto, se inclina hacia delante al andar.
- **Joel**: más ancho de hombros, cabeza adelantada y espalda cargada, sombrero de ala ancha, cuerda al hombro.

Mismos ids, nombres de archivo y filas del atlas. Bustos para el diálogo: `retrato_<id>.png` (respirar + gesto),
ahora también Joel.
- **Orla**: más baja y ancha, espalda hacia atrás, cesto con pan colgado de la mano.
- **Mara**: chaleco de trabajo abierto, piernas y codos abiertos, pecho adelante.
- **Ilse**: alta y estrecha, cabeza adelantada, fajo de legajos atado contra el costado.
- **Emil**: el más alto, abrigo largo, manos en los bolsillos, bufanda azul con las puntas largas.
- **Bruno**: la tablilla con la lista siempre delante del pecho, hombros algo subidos.

Al trepar, quien lleva algo en la mano lo guarda (el objeto no sube con el brazo).

## Percepción al atrasarse: fantasmas cerca, insectos lejos (2026-12-10)

`tools/arte/3d/percepcion3d.py` rehace desde el modelo 3D las hojas de percepción. Mantiene los mismos nombres, filas y JSON que usa el juego:
- `estelas_*`
- `enjambres_*`
- `noa_estelas_*`

Además añade sus versiones de perfil:
- `estelas_perfil_*`
- `enjambres_perfil_*`
- `noa_estelas_perfil_*`

Las de perfil van a 54,86 px por metro. Todas están en project files `arte/percepcion-valle/`; las anteriores quedan en `anterior-2026-12-07/`.

La figura principal va opaca porque el motor aplica el alfa por círculo (`percepcion::Fantasma`). Las poses viejas van aguadas y más cálidas según el vínculo. En el círculo 0 no se ve nada de esto.

`irene_grados.py` dibuja la lámina de Irene por grados (círculos 2 a 5). No es material público.
