# Ouranix para esculpir orgánicos

Contenido: 1. Cuándo usarlo · 2. `ouranix_eval_sculpt` (Rhai) · 3. Cámara y comparación con referencias · 4. Importar/exportar · 5. Terreno de apoyo · 6. Límites de seguridad.

Servidor: `http://127.0.0.1:7860/mcp` (HTTP MCP; TCP 7861). No pares, reinicies ni modifiques el servidor ni el repo. Las herramientas se descubren con `ouranix_discover_tools(tool=..., kind=...)`. Los scripts de esta skill (`ouranix_view.py`) hablan con el endpoint HTTP con la stdlib. Crea siempre un mundo de trabajo propio (`ouranix_new_world(world_id=..., mc_version="1.20.1", min_y=0, max_y=255, activate=False)`) y bórralo al acabar (`ouranix_delete_world`).

Manual: `docs/MANUAL.md` (raíz del repo) (secciones 5.1 y 5.2 sobre flujo de referencias). Skills de estilo hermanas: `ouranix_style_fantasy_organic` (raíces, setas, islas, torres orgánicas; usa ids de 1.21.11, filtra para 1.20.1).

## 1. Cuándo usarlo

- Bocetar una forma en minutos y verla ya renderizada, antes de escribir el generador Python.
- Torres/setas/raíces/islas orgánicas y tentáculos sueltos: las primitivas SDF de Rhai bastan.
- Revisión visual (`capture_camera`) de cualquier `.litematic`, venga de Python o de Rhai: `ouranix_import_world` lo carga.
Para piezas por separado con origen, lista de materiales, anti-spawn y 100 % reproducible, genera en Python (`scripts/`).

## 2. `ouranix_eval_sculpt` (Rhai)

Probado en esta sesión: `smin` de dos `sd_sphere` + `bezier_tube`, escribe con `set(x,y,z,"minecraft:bloque")`, devuelve `blocks_written` y `bounds`. Pasa `part_id` en escrituras arquitectónicas (si no, avisa de `NO_NAMED_PARTS`).

```rhai
// cuerpo de dos masas con unión suave, piel de 2 bloques, y un tentáculo
for x in 0..40 { for y in 0..40 { for z in 0..40 {
  let d = smin(sd_sphere(x-14.0, y-14.0, z-20.0, 9.0), sd_sphere(x-26.0, y-16.0, z-20.0, 6.0), 4.0);
  if d <= 0.0 && d > -2.0 { set(x, y, z, "minecraft:green_terracotta"); }
}}}
bezier_tube([14,5,20],[14,-5,30],[30,0,34],[34,12,30], 2.0, 40, "minecraft:red_terracotta");
```

API útil (de la descripción de la herramienta): `set/get/fill`, `sphere/hollow_sphere/ellipsoid/cylinder/cone/line/arch`, simetría `mirror_x/mirror_z/mirror_xz/radial_set/repeat_linear`, curvas `bezier3/bezier_tube`, `revolve/hollow_revolve/loft_y(cx,cz,y0,rx0,rz0,y1,rx1,rz1,twist_deg,hollow,b)`, SDF `sd_box/sd_sphere/sd_cylinder/sd_torus/sd_capsule/smin/smax`, ruido `noise2/noise3/fbm2/fbm3/ridged2`, `smoothstep/clamp/lerp`. Presupuestos: hasta 4 M bloques y 5 M operaciones por llamada; un triple bucle de 40^3 gastó 2,4 M operaciones, así que acota la caja de cada primitiva igual que `Field._sub` o usa `subvoxel_scale`. `dry_run=true` previsualiza sin escribir; `label` da nombre al deshacer. Rhai no tiene `ramp`/AO: para degradados usa `noise3`+altura, o `ouranix_replace_blocks(gradient_mode="directional_light"|"baked_ao", only_exposed=true)` tras esculpir.

`subvoxel_scale=2|4` ajusta losas/escaleras/muros para curvas más finas (ver skill fantasy_organic).

## 3. Cámara y comparación

`ouranix_capture_camera` (`images="paths"` devuelve rutas PNG, no inline):
- Vista libre: `cam=[x,y,z]`, `look_at=[x,y,z]`, `fov` (50-60 para objetos, 76-94 para gran angular), `width/height`, `quality` = `standard|vanilla|cinematic` (`vanilla` para color real de bloques, `cinematic` para luz), `time_of_day`, `max_dist`.
- `preset="turnaround"` (cuatro vistas + corte, con `clip_y`), `multiscale`, `closeups`, `ortho_elevations`, `palette_sheet` (color de bloques reales para elegir paleta).
- `preset="ref_compare"`, `reference_path=...`: panel lado a lado y superpuesto (`overlay_alpha` 0.45) con la misma cámara; con `landmarks=[{name, ref_xy, render_xy}, ...]` (>= 3, asimétricos) devuelve `pixel_mae`, `landmark_deltas`, `mirror_detected`. Úsalo para proporciones de una referencia 2D.
- `preset="multiview_diff"`, `reference_image` o `reference_images` (varias vistas): diferencias por vista.
- Para una referencia en perspectiva distinta la comparación superpuesta es ilegible: prefiere el lado a lado y coloca la cámara con la misma pose que la referencia.
El solapado a 45 % de dos escenas complejas es difícil de leer: usa el lado a lado.

## 4. Importar y exportar

- `ouranix_import_world(world_id, path, offset=[x,y,z], clear_first=False, skip_air=True)`: carga `.litematic/.schem/.schematic/.nbt/.mca`. Devuelve `report.blocks_placed`; compáralo con el `manifest.json`. Una pieza por llamada, con `offset` = origen de la pieza.
- `ouranix_inspect_region(mode="material_list")`: lista de materiales leída de Ouranix; compárala con `materiales.md`. Otros modos útiles: `audit_floating` (piezas flotantes), `audit_craft` con `physical_only=true`.
- `ouranix_export_litematic(world_id, mc_version="1.20.1", bounds=[...], name=...)` (versión 6 para 1.18-1.20.1) cuando la obra se hizo en Rhai; `ouranix_export_world(format="glb"|"bom_md"|"bom_csv"|"blueprint_html")` para GLB de visor, lista de materiales o instrucciones por capas.
- `ouranix_sculpt_terrain` / `sky_island`: terreno o isla de apoyo (perfiles `hill`, `flat`, `floating_realm`...). Para una estatua suele bastar una losa (`ouranix_fill_box`).

## 5. Límites de seguridad (de las skills hermanas)

Sin autorización explícita del usuario no uses `ouranix_export_world(patch_world_dir=...)`, ni `player_head`/`paint_resource_pack`/`paint_block_texture`, ni `ouranix_spawn_display_entities` en modo survival, ni autoapruebes `appeal_audit`. No toques los mundos de otros: trabaja en uno propio y bórralo.
