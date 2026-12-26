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
| joel | `respirar` | `nudo` (hace y deshace un nudo con una sola mano, sin mirarlo), `mirar_marcas` (apoya el hombro y mira arriba, a las marcas) |
| edda | `respirar` | `alisar_mantel` (alisa el mantel con la palma), `enderezar_silla` (se inclina y endereza una silla que ya estaba derecha) |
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

## Gestos a pedido del narrador

Además de los de su reposo, el narrador tiene dieciocho gestos que no salen solos: los pide lo que toca o el sitio en que está. Tiras y `gestos.ron` en `assets/arte/personajes/narrador/gestos/`, en las mismas cinco vistas y a la misma escala que el reposo.

- **Formato:** el de `reposo.ron`, más `mano`: dónde queda la mano derecha en cada fotograma, en px de la tira. Ahí va el objeto que lleve. Cada tira tiene su ancho y su ancla.
- **Andar:** tres hojas de andar más, `narrador_andar_{rozar,mirar,abrigado}_200x300.png`, con las mismas filas y celdas que `narrador_andar_200x300.png`.
- **Cuándo sale cada uno:** `assets/progresion/gestos.ron`.
- **Generador:** `tools/arte/gestos_narrador.py`, con el modelo y el crayón de `tools/arte/3d/` de la rama de arte (`ARTE3D=<ruta>`). `cuadros <carpeta> i/n` pinta (se puede cortar y seguir, y repartir en n colas); `montar <carpeta> assets` hace las tiras.
