---
name: minecraft-cinematics
description: Use when the user wants a video of a Minecraft build (.litematic) - cinemática, render en video, timelapse, "construcción capa a capa", "parte a parte", mostrar el interior, corte transversal, antes y después, resultado final con música - or asks for "la cinemática como la del horno", build timelapse, showcase, trailer or reveal video.
---

# Cinemáticas y videos de construcción

`scripts/cine.py` renderiza un `.litematic` con un motor Ouranix propio y temporal: no toca los mundos del usuario ni su servidor. Cada deco es un archivo de proyecto en Python que dice en qué orden aparecen los bloques, qué tomas hay y cómo se cortan.

Estilo: noche con cielo de humo cálido, imagen 2.35:1 en 1920x1080 a 30 fps, un rótulo por parte con letra de Minecraft, música a -14 LUFS con los cortes en sus acentos.

Agua: transparente, con el fondo a la vista, reflejo según el ángulo y más oscura cuanto más honda. Viene activada, no hay que poner nada en `LOOK`. El color y la claridad se ajustan en `cross_water` y el reflejo en `water_surface`, en `src/gpu/shaders/raycast.wgsl` (después, `cargo build --release`). Con `"water_reflections": False` en `LOOK` vuelve el agua plana.

**Ejemplo completo:** [examples/horno_aq.py](examples/horno_aq.py) (construcción de 68 s, construcción + final de 52 s, cinemática de 30 s). Léelo antes de escribir el tuyo.

## Pasos

Requisitos: `ffmpeg`, Python con `numpy` y `Pillow` (`.venv` de `setup.sh`), y `target/release/ouranix` compilado. Guarda el proyecto y sus clips fuera del repo, junto al `.litematic`.

```bash
C=.claude/skills/minecraft-cinematics/scripts/cine.py
python3 $C deco.py info                       # tamaño, bloques, componentes, slices.png
python3 $C deco.py music "pista.mp3"          # volumen por segundo y acentos
python3 $C deco.py preview hoja.png 01_base   # 3 fotogramas por toma, segundos
python3 $C deco.py render                     # solo los clips que falten
python3 $C deco.py check                      # parpadeos
python3 $C deco.py edit construccion          # out/construccion.mp4
```

1. **`info`** con un proyecto que solo tenga `LITEMATIC`. Mira `slices.png` hasta saber dónde están base, maquinaria, muros, fachadas, techo y piezas sueltas.
2. **`order(b, o)`**: reparte todos los bloques en partes, de dentro hacia fuera: base, interior, muros, fachadas, techo, adornos sueltos. Si sale `WARNING: N blocks have no place`, faltan bloques.
3. **`music`**: elige la pista y el segundo de inicio, y pon los cambios de toma en acentos fuertes. Hay pistas CC0 en `target/release/music/` (créditos en `CREDITOS.txt`).
4. **`preview`** de todas las tomas y mira la hoja. Corrige cámaras aquí: repetir una toma renderizada cuesta minutos.
5. **`render`** en segundo plano: cerca de 1 fotograma por segundo en una GTX 1050. Un solo render a la vez, la GPU ya va al 100 %.
6. **`check`** y **`edit`**. Mira fotogramas del video final antes de entregarlo.
7. Copia a `exports/` con `cp -n` y un nombre nuevo. Di que el orden de construcción es una recreación, y que el audio solo está medido si no se ha escuchado.

## Archivo de proyecto

```python
from cine import dist
LITEMATIC = "mi deco.litematic"                       # relativo a este archivo

def order(b, o):                                      # o.lay(máscara, clave, desde_s, hasta_s)
    muros = b.isin("stone_bricks") & (b.y > 5)
    o.lay(b.y <= 5, dist(b.x - 40, b.z - 40), .3, 4.5)    # crece desde el centro
    o.lay((b.y > 5) & ~muros, b.y * 1000 + b.x, 5, 11)    # capa a capa
    o.lay(muros, b.y * 1000 + b.x, 11.5, 15)              # por hileras

def hidden(b, t): return (b.z > 40) if 16 < t < 19 else None   # opcional: corte transversal

SHOTS = [("01_base", 0, 5, [(cam, mira, fov), ...]),  # construcción: desde, hasta, 2 o 3 cámaras
         ("Z_final", 6.0, [(cam, mira, fov), ...])]   # obra terminada: duración; lava y agua animadas
EDITS = {"construccion": {"music": ("pista.mp3", 15.8), "cuts": [("01_base", None, "Cimientos"), ("Z_final", 5, "Resultado final")]}}
```

- `b`: máscaras y coordenadas en orden `[y,z,x]`: `b.x b.y b.z`, `b.S` (sólidos), `b.isin(...)`, `b.lab` (componente, 1 = el mayor), `b.enclosed(muro)` (5 o 6 = está dentro).
- `o.lay` pone la misma cantidad de bloques por segundo. Si dos `lay` comparten un bloque, manda el último.
- `cuts`: toma, segundos (`None` = entera), rótulo y velocidad opcional. Las de construcción se aceleran para caber; las de obra terminada se recortan.
- Opcionales: `MC` (por defecto 1.20.1; `info` da la data version: 3465 = 1.20.1, 4556 = 1.21.10; usa la versión de Ouranix más cercana), `SMOKE`, `SKY`, `LOOK`, `GRADE`, `FONT`, y `gain` en un edit (filtro de volumen de ffmpeg).

## Claves de cada toma

| Parte | Clave de orden | Cámara |
|---|---|---|
| Base | `dist` al centro | alta, acercándose |
| Maquinaria repetida | primera capa lenta y de cerca, el resto `y*1000 + ...` | sube con la obra |
| Interior | nada nuevo: ya está construido | recorre un pasillo, fov 70 |
| Lava, agua | `-y` (cae) | de frente |
| Muros | `y*1000 + ángulo` | órbita |
| Fachadas | `dist` a su pieza central | de frente, desplazamiento corto |
| Piezas sueltas | por `b.lab` | plano abierto |

## Fallos frecuentes

| Síntoma | Causa y arreglo |
|---|---|
| El corte transversal parpadea | el plano avanza bloque a bloque por filas iguales: avanza en módulos enteros (7 en el horno) |
| Negro, textura gigante o `WARNING: the camera is inside a block` | la cámara está dentro de un bloque: muévela |
| La cámara atraviesa la obra | con 3 cámaras la curva pasa por la del medio: aléjala |
| Muy oscuro | sube `gamma` en `GRADE`, no `exposure`: esa quema las luces |
| Rótulo con un número | cuéntalo en la obra (`b.isin("furnace").sum()`), y solo en esa parte |
| Árboles sin hojas | cuenta las hojas (`b.isin("oak_leaves", ...)`): si el archivo no las trae, avisa al usuario antes del render completo |
| `edit` dice que falta clip | la toma dura menos que el corte: alarga la toma y vuelve a renderizarla |
