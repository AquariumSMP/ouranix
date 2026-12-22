# Voxelizar meshes y estatuas desde skin

Contenido: 1. Voxelizar un mesh · 2. Superficie, macizo y hueco · 3. Color · 4. Formatos y límites · 5. Estatua desde skin · 6. Licencias.

## 1. Voxelizar un mesh (`scripts/voxelize_mesh.py`)

```bash
PY=.venv/bin/python   # desde la raíz del repo
$PY .claude/skills/minecraft-organic-sculpt/scripts/voxelize_mesh.py modelo.obj --height 60 --mode hollow --thick 2 --palette stone --gradient both --split 3 --spawnproof --out DIR
```

Pasos internos (todo numpy): leer triángulos -> eje arriba a Y (`--up z` para STL/CAD, que suelen ser Z-up) -> base en y=0 y escala para que la altura sean `--height` bloques -> **superficie** muestreando cada triángulo con paso <= 0,5 bloque (conexa en 26 vecinos, lo que sella el relleno) -> **relleno** por inundación desde fuera con 6 vecinos -> hueco por erosión -> color -> piezas -> `.litematic` + `manifest.json` + `materiales.md`.

Probado en esta sesión con un "tótem" generado por código (`scripts/make_test_mesh.py`: 2.854 vértices, 5.472 triángulos), OBJ y STL binario dieron el mismo resultado (6.103 de superficie, 12.829 macizo, 7.482 hueco de 2 = 58 %). Un tubo abierto probó el aviso: "malla no estanca" y vuelta a superficie. La voxelización incluye cualquier celda tocada por la superficie, así que el volumen sale ~medio bloque más grueso que el real.

## 2. Superficie, macizo, hueco

| Modo | Qué da | Cuándo |
|---|---|---|
| `surface` | piel de 1 bloque | mallas abiertas o decorativas muy grandes; es lo más barato pero frágil en diagonal |
| `hollow` (`--thick 2`) | cáscara de 2 | por defecto para survival: 58 % del macizo en el tótem de 60 de alto y el ahorro crece con el tamaño |
| `solid` | macizo | estatuas pequeñas (< 30 de alto) o cuando el usuario quiera rellenar; el coste crece con el cubo de la altura |

La estanqueidad manda: si el relleno se escapa (`macizo - superficie < 2 %`), el script avisa y baja a superficie. Arregla el mesh (cerrar agujeros, unir componentes, quitar caras interiores) antes que forzar. Piezas finas (< 2 x grosor) quedan macizas, es correcto.
Altura: elige `--height` según el uso: figura 30-60 bloques, monumento 100+. A más altura, la voxelización conserva detalle pero el coste y los tiempos suben (la inundación es O(volumen x diámetro)).
`--split N` parte el modelo en N bandas horizontales para colocarlas una a una; el `manifest.json` lleva el origen de cada una.
`--flip-x` corrige modelos especulares; los ejes se confirman en el render (frente a +z).

## 3. Color

`--palette` = nombre de `voxlib.RAMPS` o lista de ids `a,b,c` (oscuro a claro). `--gradient normal` luz por normal + oclusión (volumen), `height` (de abajo arriba), `both`, `flat`. Texturas del mesh (UV, vértices coloreados) **no** se usan: si hace falta color por zona, divide por piezas o pinta máscaras tras voxelizar (carga el `.litematic` con `litematic_io.read`, edita y reescribe). Para mármol el contraste es poco; usa `stone` o sube jitter.

## 4. Formatos y límites

- OBJ (v/f con `/`, índices negativos, polígonos en abanico) y STL (binario y ASCII): lector propio, probado.
- GLB/GLTF/PLY/OFF: solo con `trimesh` (`import trimesh`); lo instala `setup.sh` y **no se probó**. Instálalo en un venv propio o convierte a OBJ/STL con otra herramienta. Los GLB con animación, instancias o varias mallas se aplanan con `force="mesh"`.
- Mallas enormes: el muestreo crea puntos proporcionales al área / 0,25 bloque²; submuestrea (`--height` menor) antes de pasar a cientos de miles de triángulos.
- La malla ya "mira" a +z solo si venía así; gira con `--up`/`--flip-x` o en el visor.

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

Antes de voxelizar un mesh ajeno, confirma con el usuario la **licencia** (uso, modificación y redistribución; muchos modelos de internet son solo para uso personal o requieren atribución) y que no sea un asset extraído de un juego (Mojang u otros). Si no está claro, propón un diseño original. En entregas incluye el nombre del autor/licencia si la exige. La skin de un jugador es del jugador: pide su consentimiento si es para publicar la estatua.
