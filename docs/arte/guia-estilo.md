# Guía de estilo · acuarela cartoon cálida

Esta guía aplica la referencia que Ana eligió el 7 de diciembre de 2026 y manda sobre los bocetos anteriores. La imagen de referencia no se sube al repositorio: está en los archivos del proyecto, en `arte/referencia-estilo/`. Issues relacionadas: #14, #15 y #46.

![Hojas de personaje](img/hojas_personaje.jpg)

## La técnica

- **Papel blanco con textura.** Se deja mucho blanco sin pintar: en los brillos del pelo y la ropa, en la luz de las ventanas sobre el piso y en el margen irregular de la hoja.
- **Aguadas transparentes.** El color es plano por dentro y el pigmento se acumula en un borde fino y algo más oscuro. Hay flores de agua (*backruns*) y muy poco grano. Nada de fieltro ni de rayado de lápiz.
- **Húmedo en húmedo.** El color se escapa de la figura en halos pastel (amarillo, menta, lila, durazno, celeste, rosa) sobre todo alrededor del pelo, y se mezcla en los bordes.
- **Salpicaduras y goteos.** Van alrededor de los personajes importantes y en los márgenes, con medida. En una escena llena, la mayoría del público lleva halo leve y sin salpicaduras.
- **Contorno sepia fino** (`#6e4128`): tiembla un poco y a veces se corta. Las líneas de los ojos y la boca son más oscuras (`#2a1810`).

## Las caras

- Las cabezas son grandes: un adulto mide entre 3 y 3,5 cabezas y un niño unas 2,5.
- Los ojos son grandes, con iris marrón que casi llena el blanco, pupila oscura, dos brillos blancos y una línea de pestañas gruesa solo arriba. Con alegría o con sueño, los ojos se cierran en arco.
- Las mejillas son manchas húmedas rosa-coral que florecen. Hay pecas en las mejillas y la punta de la nariz es rosada.
- La sonrisa es abierta y deja ver los dientes, con hoyuelos. Cada personaje tiene expresiones propias en su hoja.
- El pelo es un casquete transparente con mechones en punta que termina sobre las cejas y nunca tapa los ojos.

## Paleta

| Uso | Colores |
| --- | --- |
| Halos y salpicaduras | `#f6d24a` `#9ed9c8` `#b9a3dc` `#f4a27a` `#8fc7e8` `#f7b6c2` `#c6e07a` |
| Piel | `#f0c4a0` `#e0ad86` `#c99470` `#f2cfae` `#a8714f` `#f6d6b8` |
| Mejillas y nariz | `#f2704f` `#f2875f` |
| Ropa (limpia, nunca gris barro) | `#7f9a4e` `#d0705e` `#4f93c2` `#c79a62` `#b08a4e` `#6f8f6a` `#d07890` |
| Madera del auditorio | `#d6a878` con juntas en sepia |
| Sombras | lila frío `#a99cc8`, transparentes |
| Valle | techos `#d9653f` `#e08a3a` `#c4503a` `#e6b05a`; cultivos `#c6e07a` `#6f9a3e` |

## La revelación por círculo

El mismo modelo 3D se pinta distinto en cada círculo. El giro se oculta al principio.

![Secuencia de círculos](img/secuencia_circulos_0-2.jpg)

| Círculo | Cámara | Cómo se ven los «árboles» | Gente del Valle |
| --- | --- | --- | --- |
| 0 | cenital, 90° | Copas de follaje en toques verde y amarillo, de tamaños sueltos. Los asientos son rocas. | Casas con techo a dos aguas, caminos, puentes y surcos en las grietas del piso. |
| 1 | 70°, perspectiva | Troncos con bandas de color y copas entre hoja y pelo. No se ven manos, piernas ni caras. | Polvo de luz. |
| 2 | 45°, perspectiva | Personas con las caras de esta guía. | Una mancha gris que respira, con chispas. |

Los círculos 3 a 5 seguirán la tabla de la biblia narrativa: escarcha, ciudad grabada y cada chispa una vida.

![Detalle del círculo 2](img/circulo2_detalle.jpg)

## Archivos y herramientas

- `tools/arte/estilo.py` es el motor de estilo, compartido por todo el arte: aguada, contorno, halo, salpicaduras, goteos, papel y exportación a `.ora`.
- `tools/arte/acuarela.py` genera los bocetos de los círculos. Se usa con `python3 tools/arte/acuarela.py 2 salida/` y acepta `detalle` como tercer argumento.
- `tools/arte/hojas.py` genera las hojas de personaje: `python3 tools/arte/hojas.py salida/`.
- Las fuentes editables son `.ora` por capas (halos, cuerpos, rostros, tinta, salpicaduras, etc.) y van por Git LFS a `assets/`. Mientras tanto viven en los archivos del proyecto, en `arte/`.
- Requisitos: Python 3, `numpy` y `Pillow`.
