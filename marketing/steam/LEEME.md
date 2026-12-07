# Key art y cápsulas de Steam (#29)

Vista cenital del círculo 0, en el estilo de acuarela de la guía. El narrador está de espaldas sobre la roca del lindero, mirando hacia las copas. La franja de sol cruza en diagonal, y la gente del Valle se ve como luz.

Regla de marketing: sin caras humanas, sin los 220 años y sin Elin. Las copas son solo copas.

## Archivos
- El maestro (3200×2400) y todos los .ora con capas están en los archivos del proyecto (arte/key-art/); aquí solo van los PNG finales y el script.
- Las cápsulas son recortes del maestro, en .png y en .ora con capas:
  - `capsula_cabecera` 920×430
  - `capsula_pequena` 462×174
  - `capsula_principal` 1232×706
  - `capsula_vertical` 748×896
  - `fondo_pagina` 1438×810, sin título
- `capsulas.json` guarda el recorte del maestro que usa cada cápsula.

## Título
El título va en capas aparte (`titulo`, `titulo_halo`, `titulo_salpicaduras` y `papel_titulo`). La letra es provisional (FreeSerif cursiva). Cuando exista el logotipo final, se reemplaza esa capa sin repintar nada.

En la cápsula pequeña el título va sin halo ni goteos, para que se lea a 462 px.

## Regenerar
`python3 tools/arte/keyart.py <carpeta>` usa `estilo.py` y `sprites.py` de `tools/arte/`. Tarda unos 95 s.
