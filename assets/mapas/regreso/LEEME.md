# El Valle 220 años después (círculo 6). NO es material público

Es una hoja cenital aparte, con la misma escala y el mismo formato que el mapa del Valle: 2048 × 1280 px y 1 px = 0,2 mm.

Tiene tres lugares, sin techo para que se vea el interior: el patio del viajero, el cobertizo y el gimnasio de Ivo. El contenido sigue assets/guion/circulo_6.ron.

- Capas que se mueven, en bevy/:
  - `brote.png`: crece a lo largo del círculo; se escala desde su centro.
  - `sombra_tarde.png`: se desplaza hacia +y con la tarde.
- Los sitios (brote, vela, banco, Elin, el muchacho caído, el narrador en el gimnasio, la vara, la caja, la vela del trapo y la casa torcida) vienen al final de `zonas.ron`.
- Generador: `regreso.py`.
