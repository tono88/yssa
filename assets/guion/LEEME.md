# Guion del juego (`assets/guion/`)

Un archivo RON por círculo temporal. El texto está en español; las líneas marcadas
`fuente: Libro` salen de los tomos y se usan tal cual, las `Nuevo` son ampliación.
La biblia narrativa completa (personajes, cronología, finales, zonas) vive en el
documento «Biblia narrativa y guion — ¿Y si fuéramos árboles?».

| Archivo | Círculo | Tomo I | Pregunta |
|---|---|---|---|
| `circulo_0.ron` | 0 · El Valle | caps. I–IX | ¿Qué son? |
| `circulo_1.ron` | 1 · Los relojes | caps. X–XVII | ¿Lentos comparados con qué? |
| `circulo_2.ron` | 2 · El aplauso | caps. XVII–XXII y Tomo II, cap. I | ¿Están vivos? ¿Nos ven? |

## Regla de diseño

Es un juego de exploración, no de elegir diálogos. **No hay menús de respuesta.**
Todo se dispara por lo que el jugador hace en el mundo: dónde está, a qué hora,
qué tocó, a qué llegó tarde, cuánto tiempo se quedó quieto. Los diálogos son
cortos y ocurren alrededor del jugador mientras el reloj sigue corriendo.

## Estructura

```ron
Guion(
    circulo, titulo, pregunta, semanas,
    fichas: [Ficha],                   // el cuaderno de Ilse
    escenas: [Escena],                 // diálogo ambiental con condición y efectos
    eventos: [Evento],                 // avisos con ventana de tiempo (bucle simultáneo)
    descubrimientos: [Descubrimiento], // lo que se encuentra explorando una zona
    ramas: [Rama],                     // «qué pasaría si», con precio y regreso al canon
    relecturas: [Relectura],           // (opcional) literatura que alguien vuelve prueba
    no_es_para_mi: [Linea],            // (opcional) respuesta de quien no es la persona indicada
    enlaces: [Enlace],                 // (opcional) parejas que encajan y lo que se deduce
    fallos: [Fallo],                   // (opcional) respuestas cuando dos fichas no encajan
    objetivos: [Objetivo],             // (opcional) objetivo visible del círculo
    fin_de_tramo: [Linea],             // (opcional) cierre si se agotan las semanas sin abrir el siguiente
    llave: Llave,                      // fichas que abren el siguiente círculo
)
```

- **Ficha**: `id, texto, observador, lugar, anio: Option, marca: Prueba | Literatura, une_con: [id], fuente`.
  `une_con` son las fichas del mismo círculo con las que se puede atar. Se deriva de `enlaces`, que es la lista que manda.
- **Escena**: `id, lugar, actividad, cuando: Cond, lineas: [Linea], efectos: [Efecto], vuelve_a: Option<id>`.
  `vuelve_a` nombra la escena del canon a la que regresa una variante; puede estar en el archivo del círculo siguiente.
- **Linea**: `quien, texto, acotacion: Option (se puede omitir), fuente`.
  La acotación es lo que se ve, no lo que se dice: va a animación o a texto de ambiente.
- **Evento**: `id, disparador: Cond, actividad, aviso: Option<Linea>, lugar, ventana_min, si_atiendes: Option<escena>, si_no_atiendes: [Efecto], interrumpe, sin_ti`.
  Al dispararse, un evento marca su propio `id` como hecho (`Hizo("ev_alarma")`).
  `interrumpe: true` corta cualquier otra actividad (solo la alarma de desprendimiento).
  `sin_ti: [Linea]` (opcional) es lo que el jugador lee cuando dejó pasar el evento: una nota corta en
  voz de un personaje, nunca un contador. Si el evento se repite, se usa la siguiente variante y la
  última se queda fija. En los eventos semanales las variantes son una progresión: primero preguntan
  por ti, después dejan de preguntar, al final alguien ocupa tu lugar. El balance semanal de «lo que pasó sin ti» se arma solo con estas notas.
- **Descubrimiento**: `id, zona, que, requiere: Cond, da_ficha: Option, efectos, fuente`.
- **Rama**: `id, disparador: Cond, cambia, precio, vuelve_a`. Toda rama cuesta algo y vuelve al canon. No hay deshacer.
- **Llave**: `fichas_valle, fichas_sala, nota, abre`. Subir de círculo exige una pista del Valle y una de la sala.

`actividad` es una de las cinco del bucle: `Vivir | Observar | Deducir | Acoplarse | Pagar`.

### Condiciones (`Cond`)

`Siempre`, `LlaveLista`, `EnZona("zona")`, `Cerca("personaje")`, `Hizo("id")`, `NoHizo("id")`,
`TieneFicha("id")`, `Tiene("habilidad")`, `Circulo(n)`, `Momento(semana, dia, desde: (h, m), hasta: (h, m))`,
`CadaSemana(dia, desde, hasta)`, `Cuando(Cond)`, `Quieto(segundos)`, `Todas([Cond])`.

`Hizo` vale para tres cosas: una escena ya vista (su `id`), un evento ya disparado (su `id`)
y una acción del jugador en el mundo (`puso_la_silla_de_mas`, `conecto_captador`, `llamo_a_secretaria`).
Las acciones del mundo las registra el juego o un efecto `Marcar`.
`semana` se cuenta desde el inicio del círculo. Días sin tilde: `Miercoles`, `Sabado`.

### Efectos (`Efecto`)

`DarFicha("id")`, `Marcar("accion")`, `Sumar("clave", n)`, `Fijar("clave", n)`,
`Vinculo("personaje", n)`, `Promesa(id, texto)`, `Cumplir("id")`, `AbrirCirculo(n)`, `DarHabilidad("id")` (las habilidades y cámaras están en `assets/progresion/`).

Claves de estado que pasan de un círculo a otro: `nudos_ari`, `nudos_con_papa`, `nudos_chuecos`,
`sesgo_vigilancia`, `secreto_erik`, `tardanzas`, `silencios`, `comidas_perdidas`,
`encargos_taller`, `dinero`, `firmas_sin_permiso`, `semanas_perdidas`, `factor_pct`.

## Releer con otros: de literatura a prueba

El narrador desconfía de lo que no puede medir. Por eso una ficha con `marca: Literatura` entra
al cuaderno en la página de atrás, a lápiz, y **no cuenta para la `llave`** aunque esté atada con
`une_con`. Se vuelve prueba cuando otra persona la relee. No hay menú: es una acción en el mundo.

1. El jugador saca una ficha del cuaderno y la lleva a la vista (una sola a la vez).
2. Camina hasta una persona. Si existe una `Relectura` de esa ficha con esa persona y su `cuando`
   se cumple (casi siempre `Cerca` + `EnZona`, a veces tener otra ficha), ocurre sola.
3. La persona la relee con sus palabras (`lineas`). La ficha pasa a `Prueba`, se muda a la página
   de adelante y se le añade al pie la `anotacion`, con la letra de quien la releyó. Se aplican los `efectos`.
4. Si la persona no es la indicada, contesta su línea de `no_es_para_mi` y no pasa nada más. El
   único costo es el camino y la hora. La misma persona no repite la línea dos veces el mismo día.
5. No todas las fichas de literatura tienen relectura. Algunas se quedan a lápiz todo el juego, y
   está bien: «contradicción» solo se tacha en el círculo 5.

```ron
relecturas: [Relectura(id, ficha, con, pista, cuando: Cond, lineas: [Linea], anotacion, efectos: [Efecto])],
no_es_para_mi: [Linea],   // una por personaje; vale en todos los círculos
```

`pista` (opcional) es lo que el narrador anota al pie de la ficha a lápiz: sugiere a quién llevarla
sin decir el nombre del todo. Quien relee debe estar en su sitio un tramo largo del día: Emil pasa en el mirador de las 12 a la medianoche.

Ambos campos son opcionales en `Guion`. `Hizo("rel_…")` es verdadero después de la relectura.
En el círculo 0, la ficha `algo_muy_largo` está en la llave: hay que llevársela a Emil al mirador.

| Ficha | Quién la relee | Dónde |
|---|---|---|
| `ve_despacio` | Ari | terreno |
| `algo_muy_largo` | Emil | mirador |
| `cronicas_noche` | Ilse | tercer sótano del archivo |
| `dejarles_una_luz` | Edda | cuarto del fondo |
| `persona_lenta` | Joel | grieta de la bomba |
| `circulo_grande` | Vera | sótano, con el ocho por ciento ya medido |
| `la_hora_de_quien` | Emil | laboratorio |
| `como_una_mano` | Emil | borde norte, con la secuencia vista |
| `espere_porque_no_sabia` | Niko | sótano |
| `una_lampara_de_mas` | Ilse | donde esté, con la ficha de las dos noches |
| `mano_abierta` | Joel | terreno |
| `todavia_no` | Ari | casa de Orla |

## Acciones del mundo: nada se marca solo

Todo `Hizo(x)` / `NoHizo(x)` tiene que poder ocurrir jugando (issue 61). `x` es el id de una escena,
evento, descubrimiento o relectura, o sale de un `Marcar`. Tres maneras de escribir una acción:

1. **Algo que se hace en un sitio**: un `Descubrimiento` cuyo `id` es el nombre de la acción y que la
   marca (`efectos: [Marcar("conto_sillas")]`). El `que` es lo que el jugador lee antes de hacerlo:
   un gesto, no una opción de diálogo. `requiere` dice qué hace falta antes (hora, ficha, otra acción).
   Las acciones que se excluyen llevan `NoHizo` de la otra (llamar a la secretaría o preguntarle a Clara).
2. **Llegar a tiempo**: un `Evento` con `lugar` real; estar allí dentro de la ventana lo atiende.
   Los mensajes y llamadas se atienden en `casa_narrador`: un evento con lugar `cualquiera` no se puede atender.
3. **Quedarse**: `Quieto(segundos)` en la condición (terminar la comida, no bajar de la camioneta).

Ninguna ficha de la llave depende de una sola cita. Si se pierde, hay una segunda vía más cara:
quien falta al sábado de la siembra encuentra el brote ya sembrado por Ari y Joel, tiene que regarlo
(`rego_el_brote`) y volver otro sábado (`brote_de_ari`). Las citas del domingo valen cualquier domingo.

`fin_de_tramo` son las líneas que se leen si se acaban las semanas sin abrir el círculo siguiente.
Las semanas se cuentan desde cero: con `semanas: 5` la última es la 4. Un `Momento` puesto en una
semana que no existe no llega nunca (por eso el círculo 1 tiene 11 y el 2 tiene 5).
En los círculos 0 y 1 cierran la temporada y dejan seguir; en el 2 llevan al final «Cuatro nudos».

## Deducir: enlaces, fallos y objetivo visible

Salió del playtest de la deducción (2/5: «se siente como probar combinaciones»).

- **Enlace**: `a, b, deduce`. Toda pareja que el guion puede defender encaja, sea o no de la llave.
  `deduce` es lo que el narrador escribe en el cuaderno al atarlas: una frase suya, que dice qué se
  entiende ahora y no nombra el mundo de arriba. Un enlace puede citar fichas de círculos anteriores
  (las fichas viejas se releen con lo nuevo); por eso el motor debe buscar en los `enlaces` de todos los
  círculos abiertos, no solo en `une_con`.
- **Fallo**: `tipo, lineas: [Linea]`. El motor elige el primer tipo que se cumpla, en este orden, y rota las líneas:
  1. `YaAtadas`: la pareja ya está atada.
  2. `CaboComun`: no hay enlace entre las dos, pero ambas enlazan con una tercera ficha que el jugador ya tiene.
  3. `FaltaPuente`: igual, pero la tercera ficha aún no está en el cuaderno.
  4. `Literatura`: alguna de las dos es literatura sin releer.
  5. `MismoObservador`: las dos tienen el mismo `observador`.
  6. `MismoLugar`: las dos tienen el mismo `lugar`.
  7. `OtroCirculo`: son de círculos distintos.
  8. `SinRelacion`: lo demás.
  El círculo 0 define todos los tipos. Un círculo posterior puede redefinir alguno con su voz; si no, vale el del círculo 0.
  Las respuestas orientan (qué falta: un testigo, un cuándo, una hoja de en medio) y nunca dicen qué ficha es.
- **Objetivo**: `faltan, texto`. `faltan` es cuántas fichas de la llave quedan por atar. El cuaderno
  muestra arriba el texto que corresponda, en voz del narrador. Hay uno por cada valor, de todas a cero.

## Dos reglas de escritura que salieron del playtest

1. **Las pistas sugieren, no nombran.** El texto de una ficha describe lo que se vio o se midió,
   nunca la conclusión. «Dos regiones brillantes; una película bajó y volvió a subir», no «parpadeó».
   La conclusión la arma el jugador al atar fichas con `une_con`. Los `id` pueden ser claros
   porque el jugador no los ve.
2. **El tiempo se deja pasar sentándose.** No hay botón de «esperar». Un `Descubrimiento` cuyo
   efecto incluye `Marcar("pasar_el_tiempo")` es un lugar donde sentarse (la silla de más, una
   silla de la carpintería, el escalón de Orla): el reloj avanza hasta el siguiente evento, o hasta
   que se acaba el rato que dice su `que` (la mañana, la tarde, la noche, un día entero), y el
   mundo sigue alrededor. Los eventos con ventana siguen corriendo mientras tanto.

## Reglas de canon que el guion no rompe

1. La proporción de tiempos es fija: 1 segundo de la sala son unos 11 días del Valle.
2. Una rama cambia lo que hace el Valle, nunca lo que los humanos pueden ver.
3. Nadie es villano. Tampoco los árboles.
4. Las escenas con `lugar: "sala"` son la vista de Irene; su acotación lleva la hora de la sala.
5. Hay un hueco reservado (`estante_vacio`, círculo 0) para un objeto o ritual que elegirá la autora.
6. El viajero no cambia (regla de la autora). Quien sube de círculo es el jugador, y para sí mismo sigue
   igual: mismo dibujo, mismo tamaño, mismo paso, misma voz, mismo reloj. No se encoge ni se agranda: cambia
   su percepción. Al atrasarse él, los de arriba se vuelven personas y la gente del Valle se vuelve otra
   cosa, de existencia mucho más acelerada. Decisión de la autora: **fantasmas cerca, insectos lejos**.
   - Cercanos: se ven como fantasmas. La misma persona en varias poses a la vez, cada una más aguada,
     hasta quedar en una estela cálida. Son la casa (Clara, Ari, Noa), siempre, y cualquier personaje con
     nombre cuyo vínculo esté en «presente» o más (3 o más). En la casa, el vínculo no decide si son
     fantasmas sino cuánto dura la estela y qué tan cálida es.
   - Lejanos: extraños, multitudes y personajes con nombre cuyo vínculo cayó por debajo de 3. Se ven
     como un enjambre de insectos, sin cara, y no se les distingue dentro de él.
   - Vale desde la cápsula (final del círculo 2) hasta el círculo 5. En el regreso todos vuelven a ser personas.
   - Los humanos nunca ven fantasmas: para ellos el Valle es polvo que brilla o, con lupa, insectos.
   Las acotaciones dicen «cercano» o «enjambre»; el motor decide con el vínculo. No hay campo nuevo.
   Ninguna línea ni acotación describe un cambio en el narrador; todas describen lo que le pasó a lo que
   mira. El coste se muestra en los otros (nudos de otra mano, una letra que ya no conoce), nunca sobre él.

## Traducción

Clave de cada línea: `<circulo>.<escena_id>.<n>` (n desde 0); fichas: `<circulo>.ficha.<id>`.
El inglés irá en archivos paralelos con las mismas claves, sin tocar estos.

## Validar

Los archivos deben cargar con `ron` + `serde` en las estructuras de `yssa_core`, y cumplir:
ids únicos entre todos los círculos (el estado `Hizo` y `TieneFicha` es global), toda ficha citada existe en algún círculo, toda ficha tiene quién la entregue, todo `une_con` tiene su `Enlace`, hay un `Objetivo` por cada valor de `faltan`, y todo
`vuelve_a` / `si_atiendes` apunta a una escena existente en algún círculo.

## Círculos 3 a 5: dentro de la cápsula

`circulo_3.ron`, `circulo_4.ron` y `circulo_5.ron` ocurren enteros en la zona `capsula`. Reglas propias:

- **Mirar cuesta; pensar no.** No hay citas ni `Momento`. El tiempo del Valle solo avanza con lo que el jugador
  hace, y cada escena o descubrimiento lo cobra con `Sumar("dias_abajo", n)` (un segundo de la sala son once
  días). Deducir en el cuaderno no cobra nada. Lo ideal es que el motor pare el reloj del Valle en la cápsula y
  lo mueva solo con `dias_abajo`; mientras no lo haga, `semanas: 1` es un valor de trámite.
- **Los paquetes de la baliza** son descubrimientos `paquete_*`: el texto corto va en `que`, y los que pesan dan
  ficha. Leer es decisión del jugador y también cobra.
- **Los puzles** de `assets/progresion/valle.ron` son descubrimientos con el mismo id (`mensajes_desordenados`,
  `la_lupa`, `tres_destellos`, `numeros_y_formas`, `el_trapo`, `la_cinta`, `la_ventana`, `el_anillo_otra_vez`).
  Hasta que exista el puzle 3D, explorarlos equivale a resolverlos.
- **El lado de Irene se juega.** Sus acciones son descubrimientos en la zona `sala` (`irene_senala`,
  `irene_toca_la_pantalla`, `irene_se_queda`, `irene_saluda`, `irene_ata_la_cinta`, `irene_corrige_el_cartel`,
  `irene_se_sube_a_la_silla`, `irene_empuja_el_brote`). Mientras una está al alcance, la mirada pasa a la sala.
  Varias se resuelven con `Quieto`: la que funciona es quedarse, no insistir.
- **Un evento semanal por círculo** ocurre en un lugar del Valle al que ya no se puede llegar (el terreno, el
  mirador, la meseta). Nunca se atiende: sus `sin_ti` son las notas de lo que pasa sin ti.
- **Nombres.** En el círculo 3 el narrador dice «la cría», «el árbol de la plataforma», «el ser». Ada, Irene y
  Nora tienen nombre desde el 4. El nombre del narrador no se escribe nunca: se oye.
- **Fantasmas cerca, insectos lejos.** Desde la cápsula el Valle es enjambre; la casa deja una estela cálida
  (`se_aleja_la_lupa`, `ningun_mensaje_mas`). El narrador no cambia.
- Cada círculo termina con una decisión que es una acción: seguir (`siguio_enviando_senales`,
  `miro_hacia_la_ventana`, `envio_la_orden`) o volver.

## El regreso: `circulo_6.ron`

Va como círculo 6 para el motor. Es el Valle en 2D doscientos veinte años después, con calendario otra vez: los
sábados se mide con Elin en `patio_del_viajero` y los domingos hay mesa en la casa que fue de Edda. Zonas nuevas:
`cobertizo`, `patio_del_viajero`, `gimnasio`. Su llave no abre nada (`abre: 6`): cierra el juego.

Lo que el jugador hizo antes cambia líneas concretas: `comio_una_racion` (la pregunta de Leira),
`se_lo_dijo_a_edda`, `erik_no_termino`, `irene_se_apoya`, `seis_minutos`, `volvio_sin_decidir` (el guerrero se
queda en la caja) y `transfirio_todo` (sin planos no hay pulsos).

## Finales

Cada final es una escena que marca su id. Ninguno es una derrota.

| Marca | Dónde | Cómo se llega |
| --- | --- | --- |
| `final_cuatro_nudos` | círculo 2 | No girar el seguro. |
| `final_un_semestre` | círculo 3 | `volvio_en_el_proximo_paquete`, antes de que Ada te vea. |
| `final_sobre_nosotros` | círculo 4 | `propuesta_estudiar_primero`. |
| `final_veinte_minutos` | círculo 4 | `volvio_a_los_veinte_minutos`, tras leer los paquetes. |
| `final_veinte_minutos_tardio` | círculo 5 | `volvio_antes_del_limite`: Noa vive todavía. |
| `final_el_silencio_de_las_cosas` | regreso | Llave completa, la alerta y quedarse quieto. Canónico. |
| `final_sin_pulsos` | regreso | Lo mismo sin haber transferido los planos. |

El final «La silla de más» (solo en otro ciclo) queda por escribir cuando exista el sistema de ciclos.


## Secretos de sala

Cada región de perfil o mixta lleva al menos un secreto opcional (issue 76): un `Descubrimiento` que solo se encuentra explorando fuera del camino y que da algo del mundo (un rincón, una marca, un objeto de alguien), nunca una recompensa de juego. Reglas: su único efecto es `Marcar(<su id>)`; no da ficha; ninguna ficha de llave, rama ni escena depende de él; no nombra nada humano. Hoy: `raya_sin_nombre` y `vaso_boca_arriba` (grietas, círculo 0), `atril_de_piedra` y `frascos_de_edda` (galerías, círculo 0), `cordel_de_otro` y `rincon_del_perro` (grietas, círculo 1), `plomada_del_borde` (borde norte, círculo 1), `nombres_del_archivero` (tercer sótano del archivo, círculo 0), `tablon_de_muescas` (borde poniente, círculo 1). Cada secreto se encuentra de una manera distinta (cuerda, rodeo, camino que enseña otro, salto, luz, herramienta, saber, quietud, pregunta); la lista con el `se_llega` de cada uno está en `assets/progresion/valle.ron`, campo `secretos`.

## Lugares: lo que fija el libro

- `casa_narrador` es la casa del narrador, cerca del instituto, donde vive solo («Las dos casas», cap. IV). Clara, Ari y Noa viven en `casa_orla`, la casa de la madre de Clara, con Orla y Kai. El narrador se queda a dormir allí a veces y se muda una semana en el cap. XVI. Las llamadas de Erik y los protocolos con Ilse ocurren en `casa_narrador`.
- `escuela` es la escuela de Ari y también «la escuela central» donde se reúne el consejo (el libro no dice que sean edificios distintos; se usa un solo id).
- `escuela_tecnica` es el aula del tercer piso del Instituto del Valle donde el narrador da clase; desde sus ventanas se ve el borde norte.
- `casa_emil` es la casa de Emil (cap. X). `casa_orla_entrada` es el escalón de la puerta de Orla.
- `camino_del_lindero` es el mismo id que usa el mapa.
