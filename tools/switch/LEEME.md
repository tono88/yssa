# La demo en Nintendo Switch (homebrew)

`yssa.nro` es el juego entero, con sus dibujos dentro, para una consola con
Atmosphère y el Homebrew Launcher.

## Ponerlo en la consola

1. Copia `yssa.nro` a `switch/yssa/yssa.nro` en la tarjeta SD.
2. En el menú HOME, mantén pulsado **R** mientras abres cualquier juego
   instalado y no lo sueltes hasta ver el Homebrew Launcher.
3. Abre «¿Y si fuéramos árboles? (demo)».

Desde el Álbum no cabe en memoria: sale una pantalla que lo explica.

La partida se guarda sola en `switch/yssa/`. Si algo falla, el motivo queda
en `switch/yssa/registro.txt`.

## Botones

| Botón | Andando | Leyendo o con un papel abierto |
|---|---|---|
| Palanca izquierda, cruceta | andar | elegir, pasar hoja |
| A | mirar de cerca, hablar, entrar | seguir, aceptar |
| B | saltar (en las grietas); quedarse quieto (ante una amenaza) | cerrar, volver |
| X | hacer lo que no tiene vuelta | igual |
| Y | hacer | la acción de esa hoja |
| L | mirar por la cámara | dejarlo |
| R | dormir, esperar a la luz | |
| ZL, manteniendo | dejar pasar el rato | |
| ZR | zancada (en las grietas); dejar que llegue lo que se espera | |
| Palanca derecha | girar y acercar la vista (círculo 6) | |
| − | cuaderno | cerrarlo |
| + | pausa | seguir |
| Clic en la palanca izquierda | agenda (círculo 2) | |
| Clic en la palanca derecha | enseñar o recoger la ayuda | |

Los rótulos del juego ya nombran estos botones. El reparto está en
`crates/yssa_game/src/mando.rs`.

## Compilarlo

    tools/switch/preparar.sh      # una vez
    tools/switch/construir.sh     # deja target/switch/yssa.nro

Bevy no conoce la consola: `parches/` retoca lo justo de nueve crates (libc,
getrandom, memmap2, bevy_asset, wgpu y los suyos, cpal), `puente/` llama a
libnx, y `crates/yssa_game/src/consola.rs` lleva la ventana y el bucle. Al
subir de versión alguno de esos crates hay que rehacer su parche.

## Probar sin consola

    YSSA_COMO_CONSOLA=1 YSSA_MANDO=/tmp/mando cargo run -p yssa_game --features demo

Usa la misma ventana, los mismos límites de la tarjeta y los mismos rótulos.
`/tmp/mando` lleva cinco números: los botones (suma de bits, A = 1, B = 2,
X = 4, Y = 8…; ver `Boton`) y las dos palancas, `x y x y`.
