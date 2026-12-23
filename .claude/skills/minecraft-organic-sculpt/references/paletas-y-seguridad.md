# Paletas por material y seguridad (Java 1.20.1)

Contenido: 1. Cómo se usan las rampas · 2. Paleta por material · 3. Ids que NO existen en 1.20.1 · 4. Lava, fuego, gravedad · 5. Anti-spawn en detalle.

Todas las rampas de `voxlib.RAMPS` se comprobaron contra `scripts/blocks_1_20_1.json` (1003 bloques del registro 1.20.1). `voxlib.B("nombre")` lanza error si el bloque o la propiedad no existe en 1.20.1.

## 1. Cómo se usan las rampas

`voxlib.ramp(t, ids, x, y, z, jitter)` convierte `t` en [0,1] (0 = oscuro) en un id, con tramado por celda y ruido suave para que no haya bandas. Una rampa buena tiene 4-6 pasos, **sube de valor y de tono poco a poco**, y mezcla materiales de textura parecida (terracota con terracota). Los `concrete` son lisos y limpios (aspecto pintado); `terracotta` es mate y cálido; `blackstone`/`deepslate` dan texturas de roca. Mezclar liso y rugoso en una misma superficie parece "sucio" salvo que sea intencionado (carne: terracotta + hyphae).

## 2. Paleta por material (oscuro a claro)

| Material | Rampa (`voxlib.RAMPS[...]`) | Acentos |
|---|---|---|
| Carne / corteza | `flesh`: black_terracotta, crimson_hyphae, nether_wart_block, red_terracotta, orange_terracotta | vientre: `belly` (brown/terracotta/pink/white_terracotta) |
| Piel verde / olivo | `hide_green`: black_terracotta, gray_terracotta, green_terracotta x2, brown_terracotta | grietas `magma_block`, `shroomlight` |
| Escamas azul-verdoso | `scales_teal`: black_concrete, cyan_terracotta x2, warped_wart_block, prismarine_bricks | vientre `belly` |
| Hueso | `bone`: brown_terracotta, terracotta, white_terracotta, bone_block, calcite | dientes `bone_block`; garras `white_terracotta` |
| Armadura de metal | `metal`: gray_concrete, polished_andesite, light_gray_concrete x2, iron_block | líneas `gray_concrete`; oro `gold_block` |
| Hierro oscuro | `dark_iron`: blackstone, polished_blackstone, polished_deepslate x2, gray_concrete | remaches `gilded_blackstone` |
| Plumas / alas doradas | `feathers`: red_terracotta, orange_terracotta, orange_concrete, yellow_concrete, gold_block, ochre_froglight | borde `red_terracotta`/`orange_terracotta`, quilla más clara |
| Membrana de ala | `flesh` con t = 0.18 + 0.62*u | borde `black_terracotta`, vena `crimson_hyphae` |
| Piedra | `stone`: deepslate, cobbled_deepslate, stone, andesite, smooth_stone | musgo `moss_block` |
| Mármol | `marble`: light_gray_concrete, polished_diorite, calcite, smooth_quartz, white_concrete | el contraste es bajo: sube el `jitter` y las juntas |
| Hielo | `ice`: blue_terracotta, light_blue_terracotta, packed_ice, light_blue_concrete, white_concrete | |
| Musgo / bosque | `moss`: black_terracotta, green_terracotta, moss_block, lime_terracotta, lime_concrete | |
| Brillo | `glow`: orange_terracotta, magma_block, shroomlight, ochre_froglight, yellow_concrete | ojos `shroomlight`; "lava falsa" `orange_stained_glass` |

Ojos: bola de `shroomlight` + pupila `black_concrete` (o `ochre_froglight` delante) a 1-2 bloques de profundidad; la cuenca oscura alrededor es lo que los hace leer. Dientes: `bone_block`; el marfil se lee mejor que el blanco puro sobre carne.

Truco de lectura: un objeto muy oscuro (titán negro-oliva sobre lava) se pierde; pon una luz de relleno (rampa de calor desde abajo) y un borde claro en cuernos y dientes.

## 3. Ids que NO existen en 1.20.1 (comprobado contra el registro)

`iron_chain`, `copper_chain`, `pale_oak_*`, `pale_moss_block`, `resin_bricks`, `short_grass`, `tuff_bricks`, `polished_tuff`, `copper_bulb`, `crafter`, `creaking_heart`. En 1.20.1: la cadena es `chain`, la hierba corta es `grass`. Ojo con las skills hermanas `ouranix_style_*`: están escritas para 1.21.11 y sugieren ids de 1.21; para 1.20.1 aplica este filtro.
Existen y son seguros: `chain`, `lantern`, `soul_lantern`, `iron_bars`, `polished_blackstone_wall`, `crying_obsidian`, `ochre_froglight`, `verdant_froglight`, `pearlescent_froglight`, `mud_bricks`, `packed_mud`, `moss_block`, `amethyst_block`, `calcite`, `tuff`, `dripstone_block`, `sculk`, `honeycomb_block`, `cherry_*` (1.20).
Propiedades: los bloques con estados (muros, barras, cadenas, losas) deben llevar las conexiones que tendrán en el juego; calcúlalas tras escribir (vecinos sólidos -> `north/east/south/west`).

**Si la obra va a 1.12.2:** no uses `*_wood` ni troncos con corteza en las 6 caras (`17:12`-`17:15`, `162:12`-`162:13`): existen como dato, pero no se consiguen en survival hasta 1.13. En árboles y ramas usa `*_log` con `axis` (vertical `17:0`-`3`, este-oeste `+4`, norte-sur `+8`), según la dirección dominante de cada tramo.

## 4. Lava, fuego, gravedad, inflamables

- **Lava**: no la pongas en el `.litematic` como fuente "suelta". Deja toda la lava como fuentes en cubetas cerradas de 1 bloque de fondo (forro y borde del build) y hay que **colocarlas a mano** (cubo) tras el forro; en Litematica la fuente no queda fiable. El verificador exige `lava = 0` salvo `--allow-lava`. Para el aspecto de lava en paredes/cascadas usa `orange_stained_glass`, `shroomlight`, `magma_block`.
- **Fuego**: sin bloques de fuego (el verificador prohíbe inflamables); imítalo con `shroomlight` + `orange_stained_glass` + `magma_block`.
- **Gravedad**: nada de `sand`, `red_sand`, `gravel`, `*_concrete_powder`, `anvil`, `pointed_dripstone`, `scaffolding`, `dragon_egg` en la obra (el verificador los detecta). Las partes en voladizo no caen, pero necesitan andamios al construir: dilo en el README.
- **Inflamables**: ni madera, lana, hojas, alfombras, bambú, paja ni TNT en zonas con lava/fuego del Nether (los `crimson_*`/`warped_*` no arden).
- Muros (`*_wall`), `chain`, `lantern`, `iron_bars`, cristales y botones se consideran "no pisables" (tabla `SEE_THROUGH` de `spawnproof.py`).

## 5. Anti-spawn en detalle

Regla (verificada sobre archivos; no probada en el juego): un mob aparece en y+1 si el bloque en y tiene cara superior firme y y+1, y+2 están libres. Pasos:

1. Calcula `spawnable = suelo firme & aire arriba & 2 de cabeza libres` (`spawnproof.spawnable`).
2. Sobre cada celda: **losa inferior** del mismo tono (`SLAB_OVERRIDE` para terracotas, hongos, magma...), o si no hay losa, **botón**: `stone_button` en tonos claros, `polished_blackstone_button` en oscuros. El botón impide el spawn y se ve poco; las losas sí cambian la silueta (media altura).
3. `magma_block` NO sirve de protección (deja aparecer mobs ignífugos) y está en la tabla de override: recibe losa de ladrillo del Nether rojo.
4. Los suelos de cristal no cuentan como firmes y bloquean cabeza.
5. Vuelve a verificar: `verify_litematic.py ... --spawn` junta las piezas con su origen antes de contar; da 0 si todo está cubierto.
Coste en el ejemplo: ~16.700 losas/botones sobre ~71.000 bloques (el wyvern tiene mucha superficie superior: membranas de ala). Para modelos al aire libre en el Overworld basta iluminar (regla de 1.18+ recordada, no verificada aquí); en el Nether la luz no ayuda (esto último lo documenta `spawnproof.py`).
Excepciones a decir al usuario: striders en lava; obsidiana de portales sin encender (suelo firme dentro de un marco).
