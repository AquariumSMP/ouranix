---
name: mirror-decor-preview
description: Maquetas rápidas (isométricas, colores planos) de una decoración del servidor Mirror antes de construirla o exportarla. Úsala siempre que el usuario pida una idea, variante o rediseño de decoración (muralla, cementerio, isla flotante, spawn, estatuas, arcada) o quiera "ver cómo quedaría", aunque no diga "render".
---

# Maqueta antes de construir

Una maqueta barata evita pegar tres versiones para descubrir un fallo. Hazla antes de exportar y mírala (planta incluida).

Referencias que ya existen en `decoracion/` (relativa a la carpeta del servidor Mirror, que no está en este repo):
- `pano/iso.py <design.py> <out.png>`: vista 3/4 de un diseño con `B.cells` (kit `mcbuild`, colores por nombre de bloque).
- `renders/flotante.py`, `renders/japon.py`: maquetas de ideas aún sin construir. Un dict `V[(x,y,z)] = material` y helpers `put`, `box`, `disc`, `bola`, `linea`; se dibuja con PIL. No generan schematics.

## Pasos
1. Copia el estilo de `renders/flotante.py` para una idea nueva (paleta de materiales planos + helpers). No añadas librerías.
2. Una imagen por idea, con la misma cámara, para poder compararlas. Añade una planta (vista cenital) si hay caminos, simetría o desniveles.
3. Abre el PNG antes de enseñarlo: mira escala (¿cabe en el área de destino? Pide al usuario tamaño y origen de la deco), cortes y piezas sueltas.
4. Enseña 2-3 variantes como máximo y pregunta cuál seguir; no generes el schematic hasta que elija.

## Qué decir al entregar
La maqueta usa colores planos: no prueba iluminación, spawns ni bloques reales de 1.12. Dilo.
