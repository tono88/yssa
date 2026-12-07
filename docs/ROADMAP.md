# Roadmap de *¿Y si fuéramos árboles?* (el juego)

Documento vivo del PM. El backlog detallado está en los
[issues](https://github.com/tono88/yssa/issues) y en el
[tablero](https://github.com/users/tono88/projects/2).

## Principios que ordenan todas las decisiones

1. **Respetar el mundo del libro y ampliarlo sin romper su lógica.** La biblia
   del mundo (#10) es la fuente de verdad: lo que contradiga sus reglas duras no
   entra.
2. **La comercialización es parte del diseño, no un paso final.** Gancho, página
   de tienda y comunidad empiezan en preproducción, no al terminar.
3. **Una experiencia humana y orgánica.** Personajes con rostro y empatía,
   ritmos que premian esperar y escuchar, nada de combate. Cada playtest mide
   si la gente siente, no solo si entiende.
4. **Publicación en Steam.** Todo el plan apunta a una página de Steam
   temprana para acumular wishlists y a una demo en el Next Fest de junio de
   2027.
5. **El giro se gana.** Los «árboles» se revelan como personas círculo a
   círculo; ni el arte ni el marketing lo destapan antes de tiempo (#34, #18).

## Alcance

Referencia de magnitud de Ana: la **profundidad y variedad de actividades** de
un juego de vida de decenas de horas como *Stardew Valley*. Es solo una escala:
no se copia nada de su contenido, estructura ni estética. Todas las
actividades salen del libro (medir el árbol de Ari, el taller con Mara, la
comida del domingo, la Fiesta de la Luz, la carpintería con Aron, los rescates
en las grietas, el consejo) y se cruzan con el reloj del Valle.

Ese tamaño cambia el calendario. Un juego de esa profundidad suele llevar
varios años, así que el plan propone llegar a Steam por etapas: página y demo
en 2027, luego **acceso anticipado** con los círculos 0 a 2 y la vida del Valle
completa, y el lanzamiento 1.0 con todos los círculos. El acceso anticipado
encaja con un mundo que crece con su comunidad, pero es una decisión de Ana.

Sistemas de profundidad (hito «Profundidad · Vida en el Valle»): mapa de
actividades y horas (#38), vínculos (#39), taller de instrumentos (#40),
calendario y festividades (#41), oficios cotidianos (#42), progresión de
largo plazo y el Valle que envejece (#43).

## Equipo por roles

| Rol | Qué entrega | Etiqueta |
|---|---|---|
| PM | Roadmap, prioridades, dependencias, estado semanal | `rol:pm` |
| Arte | Guía de estilo, personajes, Valle 2D, modelos 3D, key art | `rol:arte` |
| Programación | Rust/Bevy: núcleo, cámara, sistemas, builds | `rol:programacion` |
| Guion | Biblia del mundo, guion, ramas «¿y si…?» | `rol:guion` |
| QA (2 testers) | Pruebas técnicas y de experiencia, playtests | `rol:qa` |
| Investigación | Público, gancho, tienda, comunidad | `rol:investigacion` |

Prioridades: **P0** bloquea el vertical slice u otro rol · **P1** necesario para
el slice o la demo pública · **P2** producción completa.

## Fases

### Fase 0 · Preproducción (diciembre 2026)
Hito «Preproducción · Mundo, guion, estilo y mercado».

- Biblia del mundo (#10) → guion del slice (#11) y reglas de ramas (#13)
- Formato de datos de diálogo y fichas (#12), acordado entre guion y programación
- Guía de estilo (#14), hojas de personaje (#15), pipeline de arte (#16),
  corrección del círculo 0 (#34)
- Investigación de público y comparables (#17), gancho y pitch (#18)
- Derechos de adaptación (#19)
- Steamworks: cuenta, tarifa de Steam Direct y App ID (#35)
- Mapa de actividades y horas de juego (#38)
- Plan de pruebas y protocolo de playtest (#21), playtest de la demo ramificada (#22)
- Base del proyecto y CI (#1), builds para testers (#23)

### Fase 1 · Vertical slice: círculos 0 a 2 jugables (enero y febrero 2027)
Todo lo etiquetado `vertical-slice`. Criterio de salida: una persona que no
conoce el libro juega 20 minutos, siente el precio del tiempo y sospecha que
los árboles son alguien antes de que el juego lo diga.

- Cámara por círculos 0 a 2 (#2, #25, #26)
- Reloj doble y bucle simultáneo (#3)
- Valle 2D (#4, #27) y cuaderno de Ilse (#5)
- Shader de acuarela, versión básica (#7)
- Textos fuera del código (#24)
- Una actividad cotidiana por oficio (#42) y vínculos básicos (#39)

### Fase 2 · Página de Steam y demo para el Next Fest (marzo a junio 2027)
Hito «Lanzamiento · Demo pública, tienda y comunidad».

- Página «Próximamente» en Steam y wishlists (#28), cuanto antes: idealmente
  en cuanto haya capturas del slice
- Key art y cápsulas (#29), tráiler (#31), devlog y comunidad (#30)
- Build de Steam con SteamPipe, Windows, Linux y Steam Deck (#36)
- Accesibilidad (#33)
- Demo en el **Steam Next Fest del 14 al 21 de junio de 2027**; inscripción
  hasta el **25 de abril de 2027** (#32). El de febrero de 2027 se canceló.

### Fase 3 · Vida en el Valle y acceso anticipado (segundo semestre 2027 y 2028)
- Vínculos, taller, calendario y festividades, oficios y progresión (#39 a #43)
- Acceso anticipado en Steam cuando la vida del Valle aguante decenas de horas

### Fase 4 · Producción completa y 1.0
- Irene en 3D lento (#6), Protocolo de Espera (#8)
- Círculos 3 a 5, regreso y epílogo (#9)
- Integración de Steamworks: Steam Cloud, logros (#37)
- Fecha de lanzamiento en Steam según wishlists y resultados de la demo

Las fechas son una propuesta inicial; se ajustan con el estado semanal.

## Dependencias críticas

```
#10 biblia ──► #11 guion slice ──► #5 cuaderno
     │              ▲
     └──► #13 ramas │
#12 formato datos ──┴──► #24 textos
#14 estilo ──► #15 personajes ──► #25 modelo 3D ──► #2 cámara ──► #26 playtest
#16 pipeline ──► #27 Valle 2D ──► #4 Valle
#1 base+CI ──► #23 builds ──► todos los playtests
#17 + #18 investigación ──► #28 tienda, #29 key art, #31 tráiler
#19 derechos + #35 Steamworks ──► #28 página de Steam ──► #32 Next Fest
#23 builds ──► #36 SteamPipe ──► #32 Next Fest
```

## Definición de hecho

- **Código:** PR con tests en `yssa_core`, CI verde (fmt, clippy, test), build
  jugable para testers.
- **Arte:** fuente editable en el repo (.ora o .blend), exportado al formato
  del juego con el pipeline, revisado contra la guía de estilo.
- **Guion:** en el formato de datos, validado por CI, coherente con la biblia.
- **Playtest:** reporte con la plantilla, hallazgos convertidos en issues.
