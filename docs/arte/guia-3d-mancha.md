# Guía del 3D en mancha suelta (issue #70)

Aprobada por Ana el 8 de diciembre de 2026: «el 3D está excelente». Su único cambio fue la cabeza: tenía que tener forma y rasgos definidos y no parecer un balón, y ya está aplicado. Las muestras están en esta carpeta: `muestra_3d_mancha_v2.jpg`, `sala_mancha.png`, `caras_publico_mancha.png`, `narrador_cara_mancha.png` y `persona_arbol_mancha.png`.

## La idea
Las cámaras usan modelos 3D de verdad, que dan la profundidad, la luz que se corre y la escala. Encima se pinta la misma acuarela suelta del 2D y del storyboard, así que pasar del Valle a una cámara no se siente como cambiar de juego.

## Reglas
1. **Sin contornos.** Ninguna línea dibujada, ni en personas ni en objetos. Una forma termina donde cambia la mancha.
2. **Tres manchas por material:**
   - **Medio:** el color base del objeto.
   - **Luz:** donde da el sol, el color base en modo trama con un crema cálido `#ffe2b4`. En el pelo y otros oscuros la luz se baja a 0,18 para que no se vean grises.
   - **Sombra:** el color base multiplicado por lavanda `#bdb0dc`. Nunca se usa gris ni negro.
   - Los cortes son duros en el 3D (luz difusa 0,45 y 1,05), y la mancha los ablanda después.
3. **Luz.** Hay un sol bajo de tarde que entra por las ventanas en franjas. El ambiente vale 0,5, para que lo que no toca el sol quede en el tono medio y no en sombra.
4. **Mancha encima, en este orden** (`mancha.py`; en el juego será el mismo filtro como shader de postproceso):
   1. bordes que tiemblan (desplazamiento de baja frecuencia);
   2. la mancha se ablanda;
   3. el agua lava hacia el papel `#f6efe2`, y los claros se lavan más, como blancos reservados;
   4. el pigmento se acumula en el borde oscuro de cada mancha;
   5. variación del pigmento y granulado;
   6. grano del papel.
5. **Cabezas con forma.** Tienen sienes, pómulos, mandíbula que se cierra, mentón y nuca, más un arco de cejas que da sombra a los ojos. Los rasgos son párpado superior con mirada neutra, nariz con aletas, labios y orejas. El pelo es un casco con mechones y flequillo, en cuatro estilos: corto, medio, largo y recogido. Todo está en `lib3d.cabeza()`.
6. **Persona-árbol por grados.** Es el mismo esqueleto, de persona (t=0) a árbol (t=1). Las piernas se vuelven tronco y raíz, los brazos ramas, y la cabeza y el torso copa. En las primeras cámaras solo hay corteza y rama, sin tonos de piel. La piel llega por grados (regla del tester 2).
7. **El viajero no cambia.** El narrador 3D está medido sobre su dibujo 2D, con la misma altura, colores (chaqueta ocre, camisa crema, vaquero azul, zapatos café, barba castaña) y reloj de bolsillo. Las vistas están en `narrador_3d_mancha.png`.

## Paleta base
| Uso | Medio |
|---|---|
| Suelo de madera | `#d9b893` |
| Pared | `#f1e3cc` |
| Zócalo | `#c9a98a` |
| Techo | `#efe6d8` |
| Vigas | `#c4a284` |
| Sillas | `#a9c4b0` |
| Mesa | `#cfa577` |
| Hoja del Valle | `#f7efdf` |
| Ropa del público | `#c9a6c8` `#9fc3d6` `#e7c08f` `#b7cfa4` `#e9a99b` `#a9b4dc` `#d8c3a0` `#8fb8b0` `#e3d38a` `#c7b2e0` |
| Corteza | `#9b7b62` |
| Hoja | `#9cc49a` `#bcd7a2` |

## Herramientas
Están en `generador/`: Blender 5.3 como módulo de Python (`pip install bpy`), EEVEE y scipy.
- `lib3d.py`: materiales de tres manchas, cuerpos orgánicos con metabolas (`carne`), cabezas (`cabeza`), sol y cámara.
- `narrador3d.py`: el narrador, con vistas de frente, tres cuartos, perfil, espalda y cara.
- `sala.py`: la sala completa (`sala`), los cuatro grados de la persona-árbol (`arbol`) y la fila de caras (`caras`).
- `mancha.py`: el filtro de acuarela.

## Para programación (Bevy)
- Material de tres manchas: N·L más ambiente, cortado en tres umbrales, con trama crema y multiplicación lavanda. No hace falta textura.
- Postproceso: los seis pasos de `mancha.py`. El ruido se calcula una vez, como textura fija pegada a la pantalla, para que el papel no «hierva» al mover la cámara.
