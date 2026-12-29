# La demo en Nintendo Switch (homebrew)

`yssa.nro` es el juego entero, con sus dibujos dentro, para una consola con
Atmosphère y el Homebrew Launcher.

## Ponerlo en la consola

1. Copia `yssa.nro` a `switch/yssa/yssa.nro` en la tarjeta SD.
2. En el menú HOME, mantén pulsado **R** mientras abres cualquier juego
   instalado y no lo sueltes hasta ver el Homebrew Launcher.
3. Abre «¿Y si fuéramos árboles? (demo)».

También vale un forwarder instalado en el menú HOME: abre el juego con toda
la memoria y sin mantener R. La miniatura va dentro de `yssa.nro`; si el
programa pide una aparte, es `icono.jpg` (la pinta `icono.py`).

Desde el Álbum no cabe en memoria: sale una pantalla que lo explica.

Hay tres partidas y se guardan solas en `switch/yssa/`. Si algo falla, el
motivo queda en `switch/yssa/registro.txt`.

Es la historia en su orden: cada capítulo se abre al terminar el anterior.
Arranca en una consola de verdad, pero aún no se ha jugado entera en ella.

## Botones

| Botón | Andando | Leyendo o con un papel abierto |
|---|---|---|
| Palanca izquierda, cruceta | andar | elegir, pasar hoja |
| A | mirar de cerca, hablar, entrar | seguir, aceptar; en el banco, la matriz y la agenda, hacer |
| B | saltar (en las grietas); quedarse quieto (ante una amenaza); si no, buscar a alguien | cerrar, volver |
| X | hacer lo que no tiene vuelta | igual; en «Partidas», dos veces borra |
| Y | hacer | la acción de esa hoja |
| L | mirar por la cámara | dejarlo |
| R | dormir, esperar a la luz | |
| ZL, manteniendo | dejar pasar el rato | |
| ZR | zancada (en las grietas); dejar que llegue lo que se espera | |
| Palanca derecha | girar y acercar la vista (círculo 6) | |
| Menos (−) | cuaderno | cerrarlo |
| Más (+) | pausa | seguir |
| Clic en la palanca izquierda | agenda (círculo 2) | |
| Clic en la palanca derecha | enseñar o recoger la ayuda | |

Los rótulos del juego ya nombran estos botones, y «Opciones, Controles» los
enseña juntos. El reparto está en
`crates/yssa_game/src/mando.rs`.

## Compilarlo

    tools/switch/preparar.sh      # una vez
    tools/switch/construir.sh     # deja target/switch/yssa.nro

Bevy no conoce la consola: `parches/` retoca lo justo de once crates (libc,
getrandom, inventory, memmap2, bevy_asset, bevy_sprite_render, wgpu y los
suyos, cpal), `puente/` llama a
libnx, y `crates/yssa_game/src/consola.rs` lleva la ventana y el bucle. Al
subir de versión alguno de esos crates hay que rehacer su parche.

El de `bevy_sprite_render` no es para compilar sino para ir fluido: el motor
hace de cada dibujo una malla con su material y lo manda aparte, y en la
consola eso no da abasto. Con el parche van juntos los que comparten lámina.

`registro.txt` apunta cada diez segundos cómo va el juego: cuadros por
segundo, el cuadro más lento, lo que tarda la lógica, qué cámaras pintan y la
memoria.

## Probar sin consola

    YSSA_COMO_CONSOLA=1 YSSA_MANDO=/tmp/mando cargo run -p yssa_game --features demo

Usa la misma ventana, los mismos límites de la tarjeta y los mismos rótulos.
`/tmp/mando` lleva cinco números: los botones (suma de bits, A = 1, B = 2,
X = 4, Y = 8…; ver `Boton`) y las dos palancas, `x y x y`.
