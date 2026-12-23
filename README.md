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
- `F`: lo de cada día. Un quehacer del narrador (apuntar la luz en casa, el banco del taller, el pan,
  el comedor, la plaza, el lindero), quedarse un rato con quien tengas al lado o, si es su día y su
  hora, el momento que toca de su historia. Cuesta su rato y no da fichas: lo que crece es lo que el
  narrador sabe de la gente y lo que ya hace de memoria.
- `Tab`: el cuaderno. `A` `D` pasan de hoja: «Fichas», «Gente» (dónde anda cada cual y por dónde va
  su historia) y «Costumbres». `Enter`: pasar una línea o cerrar el balance.
- `Q` en el mirador o en el salón: acoplarse y mirar a los árboles. Mientras miras, el
  Valle sigue corriendo. Acoplado: `0`, `1`, `2` cambian de círculo, `3` es una vista
  previa de los rostros, `←` `→` ajuste fino, `Espacio` detiene el reloj mientras
  miras y `Q` vuelve al mapa.
- `Esc`: pausa, con el volumen y «reducir movimiento». También se pausa sola si la
  ventana pierde el foco.

El día se ve: las sombras giran de la mañana a la tarde, al caer la luz todo se entibia y de noche
el Valle se queda azul, con luz en las casas donde vive alguien. La gente sigue su rutina según el día
y la hora (`assets/progresion/rutinas.ron`).

Los avisos llegan al margen con su plazo. Si llegas al lugar a tiempo, ocurre la
escena; si no, pasa sin ti. Al cerrar la semana aparece el balance.

### Guardado

La partida se guarda sola, cada pocos segundos y siempre que pasa algo, en un
momento a salvo (nunca a mitad de una cámara, de la balsa o de un diálogo). Al
volver, el juego ofrece seguir donde lo dejaste o empezar otra vez.

- En la web va al `localStorage` del navegador (`yssa_partida`). En escritorio, a la
  carpeta de datos del usuario; `YSSA_CARPETA=/otra/ruta` la cambia.
- Una partida que no se puede leer no se borra: se aparta como `partida_ilegible`.
- Para probar: `?guardar=0` no lee ni escribe. Tampoco lo hacen `?dia`, `?inicio`,
  `?perfil`, `?gente` ni el modo `F1`. `?tramo=terraza` y `?tramo=mano_ocre` guardan
  cada uno en su sitio.

### Sonido

Los sonidos de `assets/sonido/` se sintetizan con `python3 tools/sonido.py` (numpy y
ffmpeg), sin grabaciones ni muestras de nadie. Cuándo suena cada uno y a qué volumen
está en `crates/yssa_game/src/sonido.rs`.

### Capturas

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
- Sonidos de `assets/sonido/`: hechos para el juego con `tools/sonido.py`; ninguna muestra ajena.
