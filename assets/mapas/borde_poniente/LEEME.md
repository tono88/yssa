# Borde poniente (región Mixta `borde_poniente`, círculo 1)

Es la parte cenital, en una hoja aparte de 2048 × 1280 px con la misma escala que el Valle (1 px = 0,2 mm). La genera `tools/arte/borde_poniente.py`. Las imágenes (`bevy/fondo.png`, `zonas.png`, `colision.png`) están en project files `arte/borde-poniente/`.

- **Levante.** Aquí se llega por el puente de tablones (`puente_de_la_carpinteria`), que sale del mapa del Valle. También están `taller_arno` y `hospital`.
- **Línea de la cuadrilla.** Son postes y cuerda de borde a borde, con un solo paso (`linea_de_la_cuadrilla`, en x ≈ 1140, y 600-740). El paso se abre con `preguntar_antes_de_cortar`.
- **Poniente: la tala.**
  - Tocones, troncos tumbados, la máquina alquilada y los tres sitios de los captadores.
  - La rama cortada entra por arriba y sale del cuadro. Solo se ve el corte de madera clara, que marca el sitio de la cámara `bajo_la_rama`.
  - En el rincón suroeste está el tablón de muescas (secreto `tablon_de_muescas`).
