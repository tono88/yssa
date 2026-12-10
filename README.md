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

Necesitas [rustup](https://rustup.rs): al compilar instala sola la versión de Rust
que fija `rust-toolchain.toml` (Bevy 0.20 pide 1.97.1 o más nuevo).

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

## Builds para probar

Cada PR y cada cambio en `main` generan dos artefactos en GitHub Actions (flujo
«Builds para testers»): `yssa-windows` (descomprimir y abrir `yssa.exe`) y
`yssa-web` (descomprimir, ejecutar `python3 -m http.server` dentro de la carpeta y
abrir `http://localhost:8000`). La versión de `main` se publica además en GitHub Pages.

## Cómo se juega (círculo 0)

Empiezas en el mapa del Valle, un lunes a las siete. El reloj corre siempre.

- `WASD` o flechas: caminar. Las escenas ocurren por estar en un lugar a una hora.
- `E`: explorar lo que hay en la zona (algunos sitios sirven para sentarse y dejar pasar el tiempo).
- `Tab`: el cuaderno con las fichas reunidas. `Enter`: pasar una línea o cerrar el balance.
- `Q` en el mirador o en el salón: acoplarse y mirar a los árboles. Mientras miras, el
  Valle sigue corriendo. Acoplado: `0`, `1`, `2` cambian de círculo, `3` es una vista
  previa de los rostros, `←` `→` ajuste fino, `Espacio` pausa y `Q` vuelve al mapa.

Los avisos llegan al margen con su plazo. Si llegas al lugar a tiempo, ocurre la
escena; si no, pasa sin ti. Al cerrar la semana aparece el balance.

Para revisar sin jugar, el modo de capturas recorre la escala de círculos en
pasos de un cuarto (`circulo_0.00.png`, `circulo_0.25.png`…) y se cierra:

```sh
YSSA_CAPTURAS=capturas cargo run -p yssa_game
```

Convención de ángulos, la misma que usa el arte: elevación sobre el suelo, con
90° cenital (círculo 0), 70° (círculo 1) y 45° (círculo 2). En el código,
`inclinacion_grados` es el complemento: 0°, 20° y 45°.

## Gestión

El desarrollo se sigue en el [tablero del proyecto](https://github.com/users/tono88/projects/2)
y en los issues por hito.

## Licencias

- Fuentes Liberation Serif: SIL Open Font License 1.1 (`assets/fuentes/LICENCIA-Liberation.txt`).
