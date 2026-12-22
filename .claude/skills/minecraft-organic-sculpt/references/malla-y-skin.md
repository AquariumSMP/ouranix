# Voxelizar meshes y estatuas desde skin

Contenido: 1. Modelo del usuario · 2. Superficie, macizo y hueco · 3. Color · 4. Formatos y límites · 5. Estatua desde skin · 6. Licencias.

## 1. Modelo 3D del usuario (`scripts/voxelize_mesh.py`)

```bash
PY=.venv/bin/python   # desde la raíz del repo (Windows: .venv\Scripts\python.exe)
S=.claude/skills/minecraft-organic-sculpt/scripts
$PY $S/voxelize_mesh.py modelo.glb --height 60 --base --smooth --spawnproof --split 3 --out DIR
$PY $S/verify_litematic.py DIR/*.litematic --manifest DIR/manifest.json
$PY $S/selftest_voxelize.py     # autocomprobación: todos los formatos, color y entradas hostiles
```

Opciones: `--height` (1-320), `--up y|z|x` (STL/CAD suele ser `z`), `--rotate GRADOS`, `--flip-x`, `--mode hollow|solid|surface`, `--thick`, `--smooth`, `--base`, `--spawnproof`, `--split N` (una `.litematic` por banda; `--base` añade la pieza `base`), `--no-color`, `--palette`, `--gradient`, `--dither`, `--ignore-missing`. Salida: `.litematic` por pieza, `manifest.json` y `materiales.md`.

## 2. Superficie, macizo, hueco

| Modo | Qué da | Cuándo |
|---|---|---|
| `surface` | piel de 1 bloque | mallas abiertas o muy grandes; frágil en diagonal |
| `hollow` (`--thick 2`) | cáscara | por defecto para survival |
| `solid` | macizo | estatuas pequeñas (< 30 de alto) |

Si la malla no es estanca el relleno se escapa: el script avisa y baja a `surface`. La voxelización incluye toda celda tocada, así que sale ~medio bloque más gruesa. `--smooth` exige malla estanca y rejilla <= 4 M celdas, y solo actúa en bloques con losa/escalera (concreto y terracota no tienen).

## 3. Color

Textura (OBJ+MTL+PNG/JPG, GLB, GLTF), color por vértice o cara (PLY, GLB, GLTF) o color del material -> bloque más cercano en OKLab con tramado ordenado. La paleta (`BLOCK_RGB` en el script) son bloques completos, sin gravedad y no inflamables de 1.20.1, con colores medios aproximados escritos a mano (no se copian texturas). Sin color (STL, o `--no-color`) se usa la rampa `--palette`. Los cubos de agua, el coste y la disponibilidad en survival no se filtran: revisa `materiales.md`.

## 4. Formatos y límites

- Todo se lee con `trimesh` (con `lxml` y `networkx` para 3MF). OBJ, STL, GLB, GLTF, PLY, OFF, 3MF.
- En OFF y 3MF `trimesh` no lee colores: salen con rampa. Convierte a GLB si necesitas color.
- El modelo es un dato no confiable: MTL, texturas y buffers solo se leen dentro de su carpeta (ni rutas absolutas, ni `..`, ni URL); máximo 200 MB por archivo, 500 MB de 3MF descomprimido, 2 M de triángulos, 40 M de celdas. Un archivo dañado o una textura ausente termina con `ERROR:` (`--ignore-missing` sigue sin ella).
- Animaciones, huesos, transparencia y mapas que no sean el color base se ignoran; las instancias se expanden.

## 5. Estatua desde la skin de un jugador

No reinventes la rueda: la org tiene **`AquariumSMP/statues-mc`** ("Estatuas de bloques de Minecraft a partir de la skin de un jugador, para construir en survival"; app de escritorio en Rust, Linux/Windows). Hace: escribir el nombre, descarga la skin de Mojang, estatua en 3D con 2ª capa (relieve/plana/oculta), **escala 1 a 8 bloques por píxel** (escala 1 = 32 de alto), interior hueco o macizo (relleno `cobblestone`), poses (de pie, caminando, saludando, atacando, minando, sentado, brazos arriba), herramientas en mano, paletas de bloques de survival, estilos de color (Fiel, Liso, Tramado, Clásico), construir por capas con progreso, y exportar `.litematic`, `.schem` (1.13+), `.schematic` (1.12.2) y `.nbt` por piezas con `nombre_posiciones.txt`. Soporta 1.20.1 y la estatua mira al sur. Las texturas se descargan de Mojang al usarla; no se distribuye ninguna. Léelo con `gh repo view AquariumSMP/statues-mc` (solo lectura; no copies su contenido a otros sitios).

Recomendación: para "estatua de mi skin" usa esa app. Usa esta skin-receta solo si necesitas algo que la app no haga (por ejemplo, fundir la estatua con un modelo SDF: un jugador con alas, o la estatua sobre un pedestal orgánico).

Receta propia (no implementada ni probada aquí, es la lógica general):
1. Cada parte del cuerpo es una caja con su patrón de la skin 64x64 (formato de Minecraft Java 1.8+; los píxeles de cada cara se leen por zona de la textura): cabeza 8x8x8, torso 8x12x4, brazos 4x12x4 (3 de ancho en skins "slim"), piernas 4x12x4, más una segunda capa (sombrero, chaqueta, mangas, pantalones) que sobresale 1 bloque o se pinta encima.
2. Cada píxel de cada cara se convierte en `escala x escala` bloques con el bloque cuyo color medio (en un espacio perceptual como CIELAB, ponderando el tono más que la claridad) se acerca más; el tramado alterna dos bloques en patrón fijo.
3. Paleta: solo bloques de survival no gravitatorios; excluye los caros.
4. Los miembros en pose rotan cada caja; para que sea construible hay que unir lo suelto con bloques mínimos.
5. Interior hueco: solo la cáscara; con 2ª capa en relieve el grosor es 1 bloque más.

## 6. Licencias

**El usuario es responsable de la licencia del modelo que aporta** (uso, modificación y redistribución); dilo en la entrega.

Antes de voxelizar un mesh ajeno, confirma con el usuario la **licencia** (uso, modificación y redistribución; muchos modelos de internet son solo para uso personal o requieren atribución) y que no sea un asset extraído de un juego (Mojang u otros). Si no está claro, propón un diseño original. En entregas incluye el nombre del autor/licencia si la exige. La skin de un jugador es del jugador: pide su consentimiento si es para publicar la estatua.
