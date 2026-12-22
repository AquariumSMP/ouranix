---
name: minecraft-organic-sculpt
description: >-
  Esculpir formas ORGÁNICAS, estatuas, criaturas, dragones, wyverns, ángeles, personajes, tentáculos, alas, calaveras y modelos 3D en Minecraft Java (1.20.1, Litematica) como vóxeles: esqueleto y anatomía paramétrica sobre SDF en Python, alas de membrana y plumas, pintado por región, losas/escaleras, base de diorama, voxelizar modelos del usuario (OBJ/STL/GLB/GLTF/PLY/OFF/3MF, con color) o estatua desde skin, export .litematic por piezas y verificación con renders en Ouranix. Úsala siempre que el usuario pida orgánico, estatua, criatura, dragón, personaje, escultura, diorama, modelo 3D, "mesh a voxel", tentáculos, alas, esculpir, cuernos, calavera, gárgola, monstruo, o diga "statue", "creature", "sculpt", "voxelize", "organic", "dragon", "character", "3D model". No es para arquitectura de ángulos rectos (ver ouranix_style_*).
---

# Esculpir orgánicos y estatuas en vóxeles (Minecraft Java 1.20.1)

Un orgánico se lee por **gesto, silueta, volumen y degradado**, en ese orden. No empieces por el detalle.

Rutas relativas a la raíz del repo. `setup.sh` (Windows: `setup.ps1`) crea `.venv` con `requirements-skills.txt`.

```bash
PY=.venv/bin/python
S=.claude/skills/minecraft-organic-sculpt/scripts
$PY $S/example_wyvern.py --out out/wyvern        # wyvern ~175 de envergadura, ~85 k bloques
$PY $S/example_seraph.py --out out/seraph        # figura de cuatro alas ~110 de alto, ~31 k
$PY $S/verify_litematic.py out/wyvern/*.litematic --manifest out/wyvern/manifest.json --allow-burnable
$PY $S/ouranix_view.py out/wyvern --out out/vistas --dist 1.05   # q34,front,side,back,top,hero
```

`ouranix_view.py` necesita Ouranix en `127.0.0.1:7860`. `--allow-burnable` es por las hojas y troncos de la base.

## 1. Qué camino usar

| Situación | Camino |
|---|---|
| Criatura, figura o estatua propia | SDF + anatomía (receta de abajo). Parte de `example_wyvern.py` o `example_seraph.py` |
| Boceto rápido o forma suelta (seta, raíz, isla) | Rhai en Ouranix: [references/ouranix.md](references/ouranix.md) |
| Modelo 3D del usuario (OBJ, STL, GLB, GLTF, PLY, OFF, 3MF) o CC0 | `voxelize_mesh.py` (color del modelo, o rampa): [references/malla-y-skin.md](references/malla-y-skin.md) |
| Estatua desde skin | [references/malla-y-skin.md](references/malla-y-skin.md) |

Un mesh solo si lo aporta el usuario o es CC0 verificable; anota autor, URL y licencia en la entrega. La licencia del modelo es responsabilidad del usuario.

## 2. Receta (en este orden)

Proporciones y parámetros: [references/anatomia.md](references/anatomia.md).

1. **Gesto y esqueleto** (`rig.py`). Una línea continua en S o C de punta de cola a nuca (`spline`), miembros con `ik2` o `chain`. Pose asimétrica: cabeza girada, un ala más alta, cola que rodea la base.
2. **Volumen** (`sdf.py`). `spine` para todo lo que sigue una curva (sección elíptica, `fold` para tela), `limb` para músculo, `ellipsoid` en articulaciones, `carve(k>0)` para huecos. Nada de cápsulas rectas como patas.
3. **Anatomía** (`anatomy.py`). `leg` (digitígrada con dedos y garras), `head` (L >= 36, regiones propias `HEAD`/`BROW`/`LIP`; llámala después de `displace`), `face` (rostro humano en pixel art: un elipsoide pintado parece calavera), `plates` (cresta).
4. **Alas**. `bat_wing` (húmero, antebrazo, dedos curvos, membrana abombada y festoneada) o `feather_wing` (primarias, secundarias, coberteras). Los puntos deben variar en los **tres** ejes: un ala en un solo plano desaparece de perfil.
5. **Pintado** (`paint.py`). Una entrada en `LOOK` por región: rampa de 6-8 bloques de tono coherente, estilo (`scales`, `membrane`, `feather`, `horn`, `cloth`, `rock`), Bayer en vez de ruido, luz + oclusión. Contraste entre criatura, alas y base (complementarios o claro/oscuro).
6. **Suavizado** (`smooth.py`, activo; `--no-smooth` lo quita). Losas y escaleras donde el material tiene familia; muros en puntas finas.
7. **Base** (`base.py`). Peana, peña, agujas, arbustos, matas de flor, cristales o columnas; para que no se vea pelada: `pool` (agua contenida), `tree`, `ferns`, `reeds`. Sin base parece flotando.
8. **Export y verificación** (`diorama.run` pinta, suaviza y exporta una `.litematic` por pieza + `manifest.json` + `materiales.md`).

Para un modelo nuevo: copia un `example_*.py`, escribe `build()` y `LOOK`, y llama a `diorama.run`. No edites los ejemplos para un encargo.

## 3. Bucle de revisión (obligatorio)

Renderiza las 6 vistas, **mira las imágenes**, puntúa 0-2 cada punto y corrige los 3 peores. Mínimo 4 vueltas (cada una tarda segundos); meta 16/20, sin inflar:

gesto · anatomía · volumen y ángulo de alas · membrana/plumas · cabeza · patrón de superficie · degradados sin manchas · silueta limpia · base · sin patas-columna ni colgajos.

Si hay referencia, ponla al lado del render. Comprueba además `blocks_placed` = manifest.

## 4. Archivos

| Script | Para qué |
|---|---|
| `rig.py` | FK, IK de dos huesos, Catmull-Rom, marcos de transporte paralelo (`python rig.py` se autocomprueba) |
| `sdf.py` | `Field`: `spine`, `limb`, `leaf`, `triangles`, `stamp`, `carve`, `displace`; `tentacle`, `fan_cells` |
| `anatomy.py`, `base.py` | partes y diorama; regiones que usa `paint.py` |
| `paint.py`, `smooth.py`, `diorama.py` | pintado, losas/escaleras/muros, export común |
| `voxlib.py`, `litematic_io.py`, `spawnproof.py`, `verify_litematic.py` | paleta validada 1.20.1, Litematica v6, anti-spawn, comprobación desde disco |
| `voxelize_mesh.py`, `make_test_mesh.py`, `selftest_voxelize.py`, `ouranix_view.py` | modelo a bloques, modelos de prueba, autocomprobación, renders |

## 5. Reglas

- `B()` rechaza ids que no existen en 1.20.1: [references/paletas-y-seguridad.md](references/paletas-y-seguridad.md). Sin gravedad, sin lava; en el Nether usa `--spawnproof` y quita las hojas.
- Diseños **originales**: nada de personajes con derechos ni mallas descargadas sin licencia.
- Las partes en voladizo necesitan andamios. Di qué no se probó (en el juego, en Litematica).
- Fallos vistos: [references/verificacion-y-fallos.md](references/verificacion-y-fallos.md). Primitivas y patrones: [references/recetas-sdf.md](references/recetas-sdf.md).
- Resultado esperado: `references/examples/wyvern.png` y `seraph.png`.
