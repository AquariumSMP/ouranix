---
name: minecraft-block-states
description: Use when placing, scripting, exporting or reviewing Minecraft Java builds that contain orientable blocks (end_rod, lightning_rod, amethyst_cluster, buttons, levers, lecterns, observers, hoppers, stairs...), or when the user says blocks look rotated, lying down, sideways, floating in pieces, "acostados", "de lado" or "mal orientados".
---

# Orientación explícita en los bloques

Todo bloque con `facing` o `face` se escribe con ese estado: `end_rod[facing=up]`, no `end_rod`. Sin él decide cada programa: Minecraft usa su valor por defecto y un visor puede usar otro, así que la misma obra se ve distinta en cada sitio.

| Bloque sin estado | Minecraft usa |
|---|---|
| `end_rod`, `lightning_rod`, `amethyst_cluster`, brotes de amatista, `shulker_box` | `facing=up` |
| `hopper` | `facing=down` |
| `observer` | `facing=south` |
| botones, `lever`, `grindstone` | `face=wall`, `facing=north` |
| casi todo lo demás (atril, horno, escaleras, cofres) | `facing=north` |

Los pilares, troncos y cadenas sin `axis` son verticales en todas partes.

En obras para 1.12.2, los troncos llevan eje `x`, `y` o `z`, nunca `none`: el tronco con corteza en las 6 caras (`17:12`-`17:15`, `162:12`-`162:13`) no se consigue en survival en esa versión.

## Pasos

Desde la raíz del repo, con `S=.claude/skills/minecraft-block-states/scripts/check_states.py`:

1. **Scripts de la obra, antes de construir:** `python3 "$S" --fix obra/*.rhai` escribe el valor por defecto que falte. Revisa a mano las líneas con `check this is the side you want`: ahí el valor es válido, pero quizá no es el lado que querías.
2. **Obra ya construida en Ouranix:** corrígela en el sitio, sin reconstruir:
   `ouranix_replace_blocks {"world_id":"...","from":"end_rod","to":"end_rod[facing=up]"}`. Primero con `"dry_run":true` y mira `would_write_blocks`. Afecta también a los que ya tenían otra orientación: si los hay, limita con `bounds`.
3. **Archivo final:** exporta `.schem` y ejecuta `python3 "$S" obra.schem`. Es la comprobación que cuenta, porque incluye los estados que un script arma por concatenación. Código de salida 0 = limpio.
4. **Mira una captura cercana** de un remate o pieza orientada antes de darlo por bueno.

El comprobador también avisa de ids y propiedades que no existen. Su tabla es de Java 1.20.1: en otras versiones, "unknown block" puede ser un bloque más nuevo. No lee `.litematic` ni `.schematic`.
