# ¿Y si fuéramos árboles? · el juego

Juego basado en la serie «¿Y si fuéramos árboles?» de Antonio Acevedo.

El Valle es una civilización diminuta y un millón de veces más rápida que vive
sobre una mesa de un auditorio. Sus «grandes árboles» son personas en una charla.
El juego pasa de una vista 2D cenital a 3D a lo largo de seis círculos temporales:
cada círculo levanta la cámara, acelera a los humanos y revela un poco más de
ellos, al ritmo en que se disipa la incertidumbre.

## Estructura

| Carpeta | Qué hay |
| --- | --- |
| `crates/yssa_core` | Lógica pura, sin motor: círculos, reloj doble (Valle y humano). Se prueba con `cargo test`. |
| `crates/yssa_game` | El juego en [Bevy](https://bevyengine.org) 0.20, un plugin por sistema. |
| `assets/` | Arte, fuentes y datos que carga el juego. Las fuentes editables (`.ora`, `.blend`, `.kra`, `.psd`) van por Git LFS. |

## Compilar y jugar

Necesitas Rust 1.97.1 o más nuevo (`rustup update stable`).

```sh
cargo run -p yssa_game          # abre el juego
cargo test --workspace          # todos los tests
cargo test -p yssa_core         # solo la lógica, sin compilar Bevy
```

La primera compilación tarda varios minutos porque compila Bevy.

En Linux hacen falta estas bibliotecas:

```sh
sudo apt-get install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

## Gestión

El desarrollo se sigue en el [tablero del proyecto](https://github.com/users/tono88/projects/2)
y en los issues por hito.

