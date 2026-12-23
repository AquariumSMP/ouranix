# Changelog

All notable releases of **Ouranix** are summarized here.

> **Release channel note**: Unstable pre-release archives (`vX.Y.Z-test.N`) are pruned periodically from GitHub Releases to avoid accidental downloads, while stable milestones and version history remain recorded in this file and in git tags.

## Unreleased

- **Legacy & intermediate Minecraft targets: 1.12.2, 1.17.1, 1.18.1, 1.19.4 (`crates/ouranix-core/src/mc_version.rs`, `src/export_mca/`, `src/import_world/legacy.rs`, `web/`)**:
  - `McVersion` gains `V1_12_2` / `V1_17_1` / `V1_18_1` / `V1_19_4` (DataVersion 1343 / 2730 / 2865 / 3337, pack_format 3 / 7 / 8 / 12, Litematica v4 / v5 / v6 / v6) plus `is_flattened()`, `y_range()` and `export_refusal()`. `substitute_vanilla_block` now applies every table newer than the target in order (new `sub_post_1194`, `sub_post_1181`, `sub_post_1122`), so earlier downgrades such as `heavy_core -> blackstone` are re-mapped to blocks that exist in the target; biome renames (`adapt_biome`) cover 1.17-1.20.
  - `1.12.2` exports only the legacy `.schematic`: `modern_block_to_legacy` is now derived from the importer (`legacy_block_to_modern`), covers every id:meta it can read, writes air (never stone) for blocks with no 1.12.2 equivalent, and reports `unmapped_blocks` + `warnings`. `.litematic`, `.schem`, `.mca`, datapack and mod import are refused with a clear error.
  - The 1.12.2 table now carries block state both ways (hopper and piston facing, rail shape, repeaters, redstone power, liquid level, wall torches, glazed terracotta, ...) and the blocks it was missing (comparator, tripwire, smooth sandstone / quartz, infested stones, skulls, ...). Before, switching a world to `1.12.2` deleted them and `.schematic` files lost their orientation.
  - `1.17.1` / `1.18.1` / `1.19.4` write `.litematic` (v5 / v6) and `.schem` v3 with the right DataVersion, pre-1.20 sign `Text1..4`, painting `Motive` and no display entities (< 1.19.4); `.mca` export and in-place patching are refused (chunk/level schema not verified).
  - `set_mc_version` returns `warnings` (blocks replaced by air, blocks outside the target build height; never cropped). Studio selector and datapack selector list the new targets; the Litematica schema label comes from the server.
  - Textures are unchanged: the existing atlas is reused through the mapped block names.
- **Studio stops redrawing a still view (`web/ts/studio.ts`)**: the whole scene and its shadows were redrawn on every screen refresh even when nothing moved. Camera moves, input, server messages and tool overlays still draw at once; otherwise the view refreshes up to 10 times per second (water, late textures), less often in heavy worlds. A 1M-block build on a GTX 1050 went from 82 % GPU use to about 0 % with a still camera.

## v1.8.8 (2026-12-16)

- **Exact Mojang `uvlock: true` & Non-Overlapping Walls (`src/mod_models/bake.rs`, `src/palette/vanilla_models_extra.rs`, `src/palette/mod.rs`)**:
  - Replaced the partial `uvlock` counter-rotation with Mojang `FaceBakery`'s exact 3D-to-world-face UV rectangle rotation across all 96 `(rot_x × rot_y × 6 faces)` combinations — fixing upside-down `sandstone_stairs` / `cut_copper_stairs` (`half=top`), 90°-twisted plank/stone textures on all `*_button[face=wall,facing=east|west]`, rotated `chorus_plant` branches (`x=90/270`), and world-aligned wall tops/bottoms.
  - Added `rebuild_non_overlapping_wall_model` to decompose baked `*_wall` multipart states into strictly non-overlapping world-space AABBs with exact world-locked UVs across all `up=true` and `up=false` (`low`/`tall`) combinations, eliminating coplanar texture overlap & Z-fighting across mossy stone brick, stone brick, diorite, sandstone, blackstone, and all other vanilla wall families.
- **High-Precision `OCH3` Chunks, Waterlogged Translucency, Chests, Pitcher Crop & Snowy Grass (`src/mesher/chunk.rs`, `web/ts/studio.ts`, `src/vanilla_jar_models.rs`, `src/palette/`, `src/gpu/`, `src/raycast/`)**:
  - **High-Precision `OCH3` Chunk Wire Format**: Upgraded near-chunk vertex quantization from `1/32` to `1/256` block (`1/16` MC pixel!) on XZ and `1/64` block (`1/4` MC pixel) on Y at the same compact 16-byte vertex size (with backward-compatible `OCH2` + `OCH3` decoding in Studio), and tucked MC 26.3 standing sign post tops flush into their boards — eliminating the diagonal sky-slit crack on rotated standing signs (`crimson_sign`, `acacia_sign`, etc.) and thick distorted candle wicks.
  - **Chest & Trapped Chest Orientation Fix**: Swapped Mojang's `ChestModel` front (`x=28+w`) vs back (`x=14`) strips, flipped lid/base/side strips vertically upright, and aligned double-chest left/right horizontal seam UVs so `trapped_chest`'s red lock outline sits directly around the 3D silver latch and normal/ender/copper chests render right-side-up on all faces.
  - **Waterlogged Panes & Single-Pass Water Surface**: Removed duplicate opposite-winding top water quads in `chunk.rs` (since `matTrans` already uses `THREE.DoubleSide`) and emitted waterlogged water geometry before translucent `baked_model` faces so waterlogged stained glass panes blend smoothly without popping-out corner tabs.
  - **Intentionally Empty Variants & Invisible Technical Blocks**: Preserved intentionally empty model variants (`pitcher_crop[age=0..2,half=upper]`) as empty `BakedBlockModel`s instead of falling back to broken Pass-1 full cubes, and rendered `moving_piston` / `barrier` / `structure_void` / `light` invisibly instead of placeholder `stone_bricks`.
  - **Snowy Grass Block Top**: Preserved an untinted grayscale copy of `grass_block_top` for `grass_block_snow.json` (`grass_block[snowy=true]`, `podzol[snowy=true]`, `mycelium[snowy=true]`) and suppressed green biome grass tinting on snowy grass across WebGL2 Studio, LOD, CPU raycaster, and GPU raytracer.
- **BlockEntityRenderer Vanilla Models & Authentic `.png.mcmeta` Animations (`src/vanilla_jar_models.rs`, `src/palette/vanilla_models_extra.rs`, `src/base_atlas.rs`, `src/mods/`)**:
  - **Mob Skulls & Heads**: Runtime-extracted authentic 6-face entity textures from `client.jar` for `skeleton_skull`, `wither_skeleton_skull`, `zombie_head`, `creeper_head`, `player_head` (`steve.png`), `piglin_head` (10×8×8 head + snout + tilted floppy ears), and `dragon_head` (cranium + protruding snout + open jaw + nostrils + 2 horns), including all `*_wall_*` variants.
  - **Shulker Boxes, Banners & Bell Body**: Added runtime-extracted 3D models for all 17 `shulker_box` / `<color>_shulker_box` variants (all 6 `facing` directions with interlocking teeth seams), all 16 standing & wall `*_banner` colors (wooden pole + crossbar + woven tinted cloth across 16 rotations & 4 wall facings), and the 2-box golden hanging `bell` body (`entity/bell/bell_body.png`) attached underneath all 4 JSON bell frames.
  - **Runtime Vanilla `.png.mcmeta` Animations**: Added `extract_vanilla_jar_animations` to decode genuine 20 TPS `.png.mcmeta` sprite strips from the user's local `client.jar` (including `campfire_fire`, `campfire_log_lit`, `soul_campfire_fire`, `soul_campfire_log_lit`, `sculk_sensor_tendril_active`, `sculk_sensor_tendril_inactive`, `fire`, `soul_fire`, `nether_portal`, `water`, `lava`, `prismarine`, `sea_lantern`, `magma`, `stonecutter_saw`, `lantern`, and `sculk`), bumping `ATLAS_EXTRACTOR_VERSION` to `v7` and `VANILLA_MODELS_SCHEMA_VERSION` to `3` (`.vanilla_models_v3.json`).

## v1.8.7 (2026-12-15)

- **MC 26.3 Asset Format Compatibility (`src/mod_models/`, `src/vanilla_jar_models.rs`, `src/palette/`)**:
  - **Object-Valued Texture Specs & Euler Element Rotations**: Added full support for MC 26.3+ `{"sprite": "...", "force_translucent": true}` texture descriptors across 163 vanilla models (`redstone_wire`, `glass`, `glass_pane`, and all 16 `*_stained_glass` / `*_stained_glass_pane` families) and `{"origin", "x", "y", "z"}` Euler element rotations (used by hanging sign chains), plus exact 32×32 HD sub-UV tile cropping for signs & hanging sign chains.
  - **Beds & Signs Across MC 1.20.1–26.3**: Automatically uses official compiled `client.jar` JSON block models for `*_bed`, `*_sign`, and `*_hanging_sign` when present (MC 26.3+, closing hollow inner seams on isolated Debug World bed halves), while also fixing MC 1.20.1–1.21.11 `entity/bed/*.png` upright side/end orientation (putting oak wooden frame on bottom instead of top), east/west pillow alignment, and clean-room procedural bed fallback.
- **Single & Double Chest Rendering Fix (`src/vanilla_jar_models.rs`, `src/palette/vanilla_models_extra.rs`, `src/base_atlas.rs`)**:
  - Extracted the bright outer lid top (`top_box2`) instead of the dark inner lid underside (`top_box1`), fixed swapped `type=left` / `type=right` connection directions (`+X` / `-X` for `facing=north`), switched double chests to `normal_left.png` / `normal_right.png` (plus trapped & copper variants) with open seamless edges and 1×4 half-latches, and omitted internal connecting seam faces so paired double chests merge seamlessly and isolated Debug World halves no longer look like diagonal corner-latched chests.
  - Bumped `ATLAS_EXTRACTOR_VERSION` to `v6` and `VANILLA_MODELS_SCHEMA_VERSION` to `2` (`.vanilla_models_v2.json`) for automatic local cache refresh.
- **Studio UI Cleanup (`web/`, `src/server/`)**:
  - Removed the unused Studio Task Wizard (`任务向导`) button, modal, progress pill, `web/ts/task_wizard.ts` / `web/js/task_wizard.js`, and `/api/wizard/*` HTTP routes (keeping `wizard_gen` solely for `ouranix connect --smoke`).

## v1.8.6 (2026-12-15)

- **Clean-Room Runtime Vanilla `client.jar` Model & Entity Asset Compilation (`src/vanilla_jar_models.rs`, `src/palette/vanilla_models_extra.rs`, `src/base_atlas.rs`, `src/mods/`, `src/palette/`, `src/mod_models/`)**:
  - **Full Vanilla Blockstate & Model Compiler (Zero Bundled Mojang Assets)**: At runtime, extracts and compiles `assets/minecraft/blockstates/*.json`, `models/block/*.json`, and `textures/block/*.png` directly from the user's own local `client.jar` (cached locally in gitignored `assets/.vanilla_models_v1.json`, auto-expanding the atlas grid to `64×64` / `1024px`, bumping `ATLAS_EXTRACTOR_VERSION` to `v5`, and dynamically shifting extension tile indices on hot reload). Fixes `1,000+` vanilla blockstates across the entire Minecraft Debug World in one stroke — including `potted_azalea_bush`, `azure_bluet`, `red_mushroom`, `brown_mushroom`, `cobweb` (full `1.414×` `rescale` width), `piston` / `sticky_piston` / `piston_head`, `chiseled_bookshelf` (6-slot multipart), `fire` / `soul_fire`, `redstone_wire` (powered crimson vs unpowered dark maroon without coplanar overlay Z-fighting), `tnt`, all 4 rail families (flat/corner/ascending/powered), `repeater` / `comparator`, `redstone_torch` / `redstone_wall_torch`, `cake` (`bites=0..6`) & `*_candle_cake`, `red_mushroom_block` / `brown_mushroom_block` / `mushroom_stem` (6-face multipart), `melon_stem` / `pumpkin_stem` / `attached_*_stem`, `nether_portal`, `beacon` (outer glass shell + inner beacon + obsidian base), `command_block`, and explicit directional states for `glass_pane` / `*_stained_glass_pane` / `iron_bars` / `*_fence` / `*_wall` while keeping bare placements dynamically auto-connecting.
  - **BlockEntityRenderer Vanilla Models + Runtime Entity Textures**: Added authentic 3D baked models backed by runtime-extracted `textures/entity/{bed,chest,signs,signs/hanging}/*.png` (with clean-room procedural fallbacks) for all 16 `*_bed` colors (elevated mattress, oak underside, 2 corner legs, head pillow vs foot blanket), `chest` / `trapped_chest` / `ender_chest` / `*_copper_chest` (single & left/right double + latch), standing 16-angle `*_sign` & `*_wall_sign`, and `*_hanging_sign` / `*_wall_hanging_sign` with real crossed `iron_chain` hangers (vertical or V-angled when `attached=true`) and stripped-log wall crossbar.
  - **`jungle_leaves` Biome Foliage Tinting (`src/resource_pack.rs`)**: Relaxed `is_nearly_grayscale` to require `>= 75%` grayscale opaque pixels so `jungle_leaves.png` (which contains 18 yellow flower accent pixels) receives proper biome foliage tinting without double-tinting pre-colored packs.
- **Waterlogged Z-Fighting Fix, Studio Camera Speed Slider & Exported Showcase UX (`web/`, `src/export_html.rs`)**:
  - **Zero Waterlogged Block Z-Fighting**: Enabled translucent `polygonOffset` (`1.5, 3.0`) on WebGL2 Studio translucent chunk materials (`makeChunkMaterial`) and offline exported HTML `BLEND` primitives (`gl.POLYGON_OFFSET_FILL`), eliminating coplanar flickering on waterlogged leaves, stairs, slabs, trapdoors, ladders, signs, hanging signs, rails, fences, walls, and panes.
  - **Studio Camera Movement Speed Slider**: Added a compact `0.15x`–`4.0x` camera speed slider (persisted in `localStorage`, plus `[` / `]` keyboard step hotkeys and full EN/ZH i18n) inside the top center HUD pill.
  - **Exported Showcase HTML Default Still Camera (`src/export_html.rs`)**: Changed offline single-file `.html` showcase export to default `autoSpin = false` (opt-in via the `#btnSpin` toggle button) so viewers are not disoriented on load.
- **README Ecosystem & Studio UI Showcase (`README.md`, `README.zh-CN.md`, `docs/images/`)**:
  - Added `theromis/Froxel` (`MIT`) as a dedicated voxel-modeling option, removed long-unmaintained entries (`menghuigit`, `smartbuilder`), and embedded Studio UI overview & scene showcase screenshots (`docs/images/studio_ui_overview.webp`, `docs/images/studio_ui_scene_yizhi9jiyan9.webp`).

## v1.8.5 (2026-12-15)

- **Authentic Vanilla Block Models & Multi-Face Atlas Textures (`assets/atlas_meta.json`, `src/base_atlas.rs`, `src/resource_pack.rs`, `src/palette/`, `src/mesher/`, `src/raycast/`, `src/gpu/`)**:
  - **Fence Gate & Fence Geometry + Nether Brick Fence Isolation**: Added exact Mojang 8-box hollow `*_fence_gate` baked models (closed frame, open swung leaves, and `in_wall=true` 3px drop across all 4 facings); upgraded connected `*_fence` across mesher, CPU raycast, and GPU WGSL to emit two separate 3px horizontal rails (`y=6..9` & `y=12..15`) instead of a single solid bar; enforced direction-aware `FenceGate` post alignment, `nether_brick_fence` isolation (never cross-connecting with wooden fences), and exclusion of leaves/pumpkins/melons/barriers (`shape_connects_dir` + GPU flags). Audited all Nether Brick variants (`nether_bricks`, `red_nether_bricks`, `cracked_nether_bricks`, `chiseled_nether_bricks`, stairs/slabs/walls/fence) at `0.00` pixel diff against Mojang 1.21.11.
  - **Crops & Farmland**: Added first-class `wheat`, `carrots`, `potatoes`, `beetroots`, and `nether_wart` entries with Mojang's 4-plane `#` `crop.json` baked model and per-`age` stage tiles (`wheat_stage0..7`, `carrots_stage0..3`, `potatoes_stage0..3`, `beetroots_stage0..3`, `nether_wart_stage0..2`) plus procedural crop-stalk fallback; fixed `farmland` side/bottom to `dirt` and added `farmland_moist` top switching for `moisture > 0`.
  - **Sandstone & Red Sandstone Variants + Multi-Face Cube Audit**: Fixed shared-tile overwrites so `smooth_sandstone*` and `smooth_red_sandstone*` use smooth `*_sandstone_top` on all 6 faces, and `cut_*sandstone*` / `chiseled_*sandstone` use smooth `*_sandstone_top` on top/bottom with dedicated side textures. Also fixed 9 additional multi-face shared-tile blocks (`blackstone*`, `bamboo_block`, `stripped_bamboo_block`, `chiseled_tuff`, `chiseled_tuff_bricks`, `creaking_heart`, `crimson_nylium`, `warped_nylium`, `purpur_pillar`).
  - **Pressure Plates**: Upgraded `BlockShape::PressurePlate { powered }` to exact Mojang heights — 1px (`0.0625`) unpressed and 0.5px (`0.03125`) when `powered=true` or weighted `power > 0` across CPU/mesher/GPU.
  - **Cauldron**: Added dedicated `cauldron_top`/`cauldron_side`/`cauldron_bottom`/`cauldron_inner` tiles (removing `deepslate_tiles` fallback) and Mojang's exact 13-box hollow cauldron model with notched corner feet plus liquid/snow fill surfaces (`water_cauldron`, `lava_cauldron`, `powder_snow_cauldron` at `level=1/2/3`).
  - **Tripwire Hook**: Replaced the full-cube sprite with Mojang's 3D multi-box baked model (oak wall plate + angled lever + angled iron ring with inner hole faces across `facing`, `attached`, and `powered`).
  - **Trapdoors**: Implemented exact Mojang `template_orientable_trapdoor_{bottom,top,open}.json` (including `uv_rot=1` on open east/west rims) and `template_trapdoor_{bottom,top,open}.json` baked models so side/edge strips match vanilla.
  - **Pumpkin, Carved Pumpkin, Jack o'Lantern & Melon**: Separated `pumpkin` (`pumpkin_top` / `pumpkin_side`), `carved_pumpkin` & `jack_o_lantern` (opaque `is_full_cube=true` orientable baked cubes with carved/lit face strictly on `facing` and `pumpkin_side` on the other 3 sides), and `melon` (`melon_top` / `melon_side`, removing `lime_terracotta` fallback).
  - **Brewing Stand**: Allocated dedicated `brewing_stand_base` tile for Mojang's exact 3 stone foot footprints (`[9..15,5..11]`, `[1..7,1..7]`, `[1..7,9..15]`), rod cap UV `[7,7,9,9]`, and full-height (`y=0..16`) 0°/-45°/+45° arms.
  - **Atlas Auto-Upgrade**: Expanded `assets/atlas_meta.json` to `883` blocks / `802` tiles (`28` `extra_tiles`) and bumped `ATLAS_EXTRACTOR_VERSION` to `v4` so existing cached local `assets/atlas.png` files automatically re-extract on next launch.
- **Nightly Fuzzing CI Fix (`.github/workflows/nightly-fuzz.yml`)**:
  - Fixed nightly `cargo-fuzz` failures caused by `rust-toolchain.toml` (`channel = "stable"`) overriding `rustup default nightly` and musl-linked `cargo-fuzz` defaulting to `x86_64-unknown-linux-musl` (unsupported by `-Zsanitizer=address`), by setting `RUSTUP_TOOLCHAIN: nightly` and invoking `cargo +nightly fuzz run/cmin --target x86_64-unknown-linux-gnu --features libfuzzer`.
- **Docs, Licensing & Community Updates (`README.md`, `README.zh-CN.md`, `docs/`, `web/`)**:
  - Added AS-IS warranty & user-borne AI API cost notice across READMEs and manuals, restored Apache-2.0 `Archivox` to the ecosystem table, added a plain-language explainer link, and updated the QQ community group ID to `451249033`.

## v1.8.4 (2026-12-13)

- **Core Concurrency, Security & Resource-Limit Hardening (`src/server/`, `src/mcp/`, `src/ops_geom/`, `src/import_world/`, `src/mods/`, `src/gpu/`, `src/decisions.rs`, `src/main.rs`)**:
  - **Strict Lock Hierarchy & Off-Lock World Disk I/O**: Fixed all 4 `Mods(20) -> Library(10)` lock-order inversions (`api_assets.rs`, `mods_and_packs.rs`, `library_ops.rs`, `study.rs`) to enforce `Library(10) -> Mods(20) -> World(30)`. Moved all synchronous world/schematic disk exports (`patch_world_mc_inplace`, `export_world_mc12111`, `export_schem_v3`, `export_litematic_with_version`, `export_legacy_schematic`, `export_bom_file`) and imports (`stage_import_world_or_schem` -> `apply_staged_world_import`) off the `World` lock onto `spawn_blocking`, armed with debug/test `assert_no_world_lock_for_io` guards.
  - **Isolated Snapshot `dry_run`**: Replaced live-world `dry_run` mutation + `undo` rollback with an isolated ephemeral `WorkflowManager` snapshot (`clone_for_dry_run` + `clone_for_isolated_dry_run`), eliminating concurrent real-write rollback loss and swallowed Studio broadcasts across MCP, HTTP, and Pure-TCP.
  - **Rhai, NBT Schematic & Jar-in-Jar Resource Caps**: Fixed `i64` overflow wraparound in Rhai `fill()` (`u128` checked volume against `max_blocks`), accounted all native geometry callbacks (`polygon_fill` capped at 256 vertices, `loft_y`, `revolve`/`hollow_revolve`, `bezier_tube`, `fill`, `line`, `arch`) against `max_operations` and `timeout_ms`, added explicit per-axis (`16,384`) and cumulative voxel volume (`64M`) caps to Litematica / Sponge `.schem` / legacy `.schematic` NBT imports (plus bounded `decode_varints` pre-allocation), and enforced `MAX_NESTED_JAR_DEPTH = 3` + shared cumulative `zip_total_bytes` across nested Jar-in-Jar archives.
  - **Cryptographic CSPRNG Tokens & Multi-World GPU VRAM Cache**: Upgraded ephemeral session tokens (`main.rs`), browser login exchange nonces (`server/security.rs`), and Studio one-time appeal approval tokens (`decisions.rs`) from `RandomState` hashing to direct `ring::rand::SystemRandom` (`csprng_hex`). Replaced the global single-slot `Mutex<Option<CachedWorldVram>>` in `src/gpu/mod.rs` with an 8-world / 512 MiB LRU `WorldVramCache` returning owned `Arc<CachedWorldVram>` so CPU packing, VRAM buffer upload, and multi-world GPU compute/readback never block each other.
- **Modded Lighting & Composite 3D Model Rendering Fixes (`src/mods/`, `src/mod_models/`, `src/palette/`, `src/mesher/`, `src/raycast/`, `src/gpu/`)**:
  - **UTF-8 BOM Support**: Stripped UTF-8 BOM (`0xEF 0xBB 0xBF`) across all mod JSON assets (`blockstates`, `models`, `lang`, `tags`, descriptors), fixing `simplylight:wall_lamp[facing=down/up]` (`floorlamp.json`) failing to parse and falling back to vanilla lanterns.
  - **Accurate Mod Shape & Emissive Classification**: Tightened mod `"lantern"` heuristics to require explicit lantern template parents or `hanging` property, and prioritized verified mod `shape_hint` ahead of vanilla `classify_shape(base)` so modded lamps/fixtures are never hijacked into vanilla `BlockShape::Lantern`. Refined `is_emissive_mod_name` to support live `on=true/false` & `lit=true/false` toggling and exclude `light_gray`/`light_blue` furniture false positives.
  - **Stateful Full-Cube Mod Blocks**: Preserved multi-variant uniform full-cube definitions (`resolve_uniform_cube_tiles`) on the zero-overhead Pass 1 greedy-meshing path and prioritized `on=true`/`lit=true` defaults for inverted `*_on`/`*_lit` blocks (e.g. `simplylight:illuminant_*_block_on`).
  - **Composite Models, Per-Face UV Alpha & Multi-Layer Raycasting**: Followed `forge:composite` / `neoforge:composite` child `parent` chains for texture resolution (`simplylight:lightbulb`); evaluated cutout/translucency strictly inside each face's sampled UV rect (`analyze_rgba_uv_rect`) so shared sprite-sheets (`omni.png` / `omni2.png`) never poison opaque fixtures; propagated per-face `translucent` splitting across WebGL2 `opaque`/`trans` passes and added 4-layer intra-voxel custom-model compositing in both GPU (`raycast.wgsl`) and CPU (`raycast/dda.rs`) raycasters so translucent outer glow halos never occlude inner opaque bulb cores.
  - **Mod Library Sidebar & Automatic Cache Refresh**: Fixed 1px neighbor-tile atlas bleed under `.mod-sprite` borders in `web/studio.css` (`content-box` sizing/origin/clip, guarded in `scripts/test_web_studio.mjs`), and bumped `MOD_CACHE_SCHEMA_VERSION` to `v4` so existing mod caches auto-rebuild on next launch.
- **README Ecosystem Curation (`README.md`, `README.zh-CN.md`)**:
  - Curated the Ecosystem & Alternatives table to focus on auditable open-source projects (`BuilderMCP`, `mc-architect-mcp`, `mcpfabric`, `smartbuilder`, `menghuigit`) alongside source-available `PixelBuilder` (sustainability unknown), added explicit selection criteria and security caveats, and removed closed-source `Archivox`.

## v1.8.3 (2026-12-13)

- **Native Reference-Vision Workflow in Shared & Minimal Skills (`skills/`)**:
  - Updated `skills/_shared/reference-vision-protocol.md` (injected into `ouranix_architect_{survival,color,complex}`) with the `v1.8.0` native visual loop: live `preset="palette_sheet"` swatch picking, greybox `preset="ref_compare"` same-frame side-by-side + adjustable `overlay_alpha` overlay with `>= 3` asymmetric `landmarks` and `mirror_detected` anti-mirror checking, `preset="bay_corner_sample"` + `preset="walkthrough_3pt"` review stages, and `masonry_coursing` / `weathering_causes` weathering handoff.
  - Added the concise native reference-vision & live swatch closed loop directly into single-file `skills/ouranix_minimal/SKILL.md` (`~6 KB`, retaining zero aesthetic dogma and zero reference-book routing).
- **Modernized Legacy Manuals & Bilingual Web i18n (`web/manual.html`, `web/ts/manual.ts`, `web/ts/i18n_en.ts`, `docs/MANUAL.md`)**:
  - Upgraded the built-in Studio Web Manual (`/manual`) and full Markdown technical manual (`docs/MANUAL.md`) to `v1.8.x`: added `ouranix connect` one-command MCP/Skill setup and `ouranix update`, documented the 48-function Rhai programmable geometry kernel, `palette_sheet` / `ref_compare` / `bay_corner_sample` / `walkthrough_3pt`, `masonry_coursing` / `weathering_causes`, the 4 hard system-safety redlines + Studio one-time `approval_token` appeal gate, `v1.8.2` authentic vanilla/mod 3D rendering & camera-anchored minimap, fixed `docs/MANUAL.md`'s 51-tool count (`ouranix_design_choice`), fixed legacy Q7 hard-gate wording & `375` micro-detail count, added `APPEAL_TOKEN_REQUIRED` / `TIMEOUT` error codes and offline `BlockLight` non-goal FAQ, and synced 123+ English i18n translations.
- **README Direct Links to Standalone Human Manual (`README.md`, `README.zh-CN.md`)**:
  - Added prominent links in the top navigation bar, Quick Start, and Community & Documentation sections pointing readers directly to the standalone offline Ore UI human quick-start manual (`docs/manual.html`).

## v1.8.2 (2026-12-12)

- **Mod 3D Model Engine Fixes (`src/mod_models/`, `src/mods/`, `src/mesher/`, `src/raycast/`, `src/gpu/`)**:
  - Preserved inverted Blockbench/Minecraft elements (`from[a] > to[a]`) with exact geometric face normals (`box_face_normal`) across WebGL2 OCH2 meshing, CPU/GPU WGSL raytracing, and GLB export, eliminating backface culling on hollow interiors such as `refurbished_furniture:*_lamp` inner shades and recessed CRT screens.
  - Added support for MrCrayfish `framework:open_model` (`"components": [...]`) and arbitrary element rotation angles, restoring full 3D models for `refurbished_furniture:computer` and other Framework open-model blocks.
  - Upgraded high-res (`>= 32px`, including non-square `128x64`) sprite-sheet UV cropping to exact pixel rectangles with 16×16 content-hash deduplication and raised sub-tile capacity (`MOD_CACHE_SCHEMA_VERSION = 3`), fixing corrupted/blurry UVs on furniture tables and thin strips; restricted non-foliage mod `tintindex` so lamps/tables are never biome-tinted green.
- **Authentic Vanilla Block Models & Textures (`assets/atlas_meta.json`, `src/base_atlas.rs`, `src/resource_pack.rs`, `src/palette/`)**:
  - **Lectern**: Added authentic 3-element Mojang `lectern.json` geometry (base + pedestal + `-22.5°` sloped desk across 4 facings) with dedicated `lectern_top/front/base/sides` tiles (bumping `ATLAS_EXTRACTOR_VERSION` to `v3` for automatic local `client.jar` re-extraction).
  - **Flower Pot & Potted Plants**: Replaced single-box `flower_pot` with Mojang's 5-element hollow pot walls + inner `dirt` cube (plus crossed plant sprigs for `potted_*`), fixing top-hole backface culling.
  - **Azalea / Flowering Azalea**: Removed full-cube `azalea_leaves` fallback; added Mojang's `template_azalea.json` hanging foliage skirt (`y=5..16`) + crossed `azalea_plant` stem model and dedicated tiles.
  - **Buttons**: Split `*_button` out of `PressurePlate` into `BlockShape::Button { face, facing, powered }` with exact `6×2×4` (`6×1×4` powered) floor/wall/ceiling geometry across mesher, CPU raycast, and GPU WGSL.
  - **Iron Door & All Vanilla Doors**: Allocated dedicated `*_door_top` / `*_door_bottom` tiles for `iron_door` and all 16 other vanilla doors with authentic `half`/`hinge`/`open`/`facing` baked geometry and alpha-cutout upper windows.
  - **Honey Block**: Removed `honeycomb_block` fallback; added translucent 2-box `honey_block.json` outer shell (with adjacent-honey seam culling) + suspended `14×14×14` inner core.
- **Studio Minimap & Documentation**:
  - Updated Studio satellite minimap overlay (`drawMinimapOverlay`) and click-to-teleport (`teleportFromMinimap`) to anchor on `camera.position.x/z` (with a subtle camera heading FOV cone) instead of `controls.target`.
  - Updated L3 blind evaluation stats across `BENCHMARK.md`, `README*.md`, and `TODO.md` to **203 valid votes** (`12` unique browsers / `13` IP hashes / `20/20` tasks; `DeepSeek Flash 5 : 198 Gemini 4 Neon Xhigh`, `2.5%`, Wilson 95% CI `[1.1%, 5.6%]`, Bradley-Terry `684.6` vs `1315.4 Elo`) and recorded offline BlockLight propagation as an intentional non-goal in `TODO.md`.

## v1.8.1 (2026-12-12)

- **Native-First Tool Priority Across Skills (`skills/`)**:
  - Updated `skills/ouranix_minimal/SKILL.md` (`3.93 KB`), `skills/_shared/ouranix-mcp-playbook.md`, the 3 flagship skills (`survival` / `color` / `complex`), and `skills/_template/SKILL.md` to explicitly prioritize native Ouranix MCP tools and `ouranix_eval_sculpt` (Rhai) over writing local Python scripts for voxel generation, `.litematic`/NBT writing, or image comparison, keeping `OuranixCanvas` as an optional fallback only for mega-scale batch pipelines (`ouranix_weak` Pure-TCP workflow unchanged).
  - Indexed the `v1.8.0` native presets (`palette_sheet`, `ref_compare`, `walkthrough_3pt`, `bay_corner_sample`) and physical weathering (`masonry_coursing`, `weathering_causes`) directly inside `ouranix_minimal` and `ouranix-mcp-playbook.md`.
- **Standalone Ore UI Human Quick-Start Manual (`docs/manual.html`)**:
  - Added a fully self-contained, engine-independent single-file Minecraft Ore UI guide covering only human-operated steps (unpack & keep terminal alive, vanilla `client_jars/` textures, `ouranix connect` + AI selective skill installation from `Skills-All.zip`, pixel SVG 6-step workflow diagram, Studio `Alt+Click` pins & human appeal approval, export decision helper, SSH/LAN remote access with collapsible ops details, and troubleshooting/updates).

## v1.8.0 (2026-12-12)

- **Live Visual Block Palette Swatch Sheet (`ouranix_capture_camera(preset="palette_sheet")`)**:
  - Generates a labeled contact-sheet PNG at runtime directly from the active `atlas_rgba` (local Minecraft `client.jar`, custom HD resource packs, loaded Mod JARs, or procedural fallback — zero copyrighted textures tracked in Git), grouped by perceptual hue family (`neutral_stone`, `warm_wood_sand`, `red_terracotta`, `green_copper`, `blue_slate`, `purple_plum`), sorted dark→light (`L*`) and smooth→rough, with MC version filtering and structured JSON metadata (`entries`, `families`, `lab_l`, `roughness`, `hex`).
- **Same-Frame Reference Comparison & Landmark Alignment (`ouranix_capture_camera(preset="ref_compare")`)**:
  - Auto-matches the reference image aspect ratio (with EXIF orientation decoding and `io_guard` path/bomb protection), renders both a `side_by_side` comparison and an adjustable `alpha_overlay` (`overlay_alpha`, default `0.45`), and evaluates optional structured `landmarks` to return pixel & normalized offsets (`landmark_deltas`), horizontal ordering checks (`horizontal_order_warnings`), and mirror-flip detection (`mirror_detected`).
- **Physical-Cause Architectural Weathering & Staggered Masonry Coursing (`ouranix_replace_blocks`)**:
  - Added `src/color_gradient_weathering.rs` with two deterministic, atomic-undo surfacing modes:
    - `masonry_coursing`: horizontal band-segmented material runs with vertical half-bond stagger, connected-component `max_cluster_run` cap breakup, and primary facade continuity preservation (`base_field_ratio`).
    - `weathering_causes`: 3D voxel geometry-driven masks for `damp_base` (ground-contact capillary wicking), `window_drip` (framed window/aperture sill runoff), `eave_shadow` (under-overhang & concave AO darkening), and `corner_wear` (exposed convex quoins & parapets), reporting `cause_hits`, `before_max_cluster_run`, `after_max_cluster_run`, and `tier_mean_luma`.
- **Player-Eye Walkthrough & Single-Bay Prototyping Presets (`ouranix_capture_camera`)**:
  - Added `preset="walkthrough_3pt"` (1×3 `1.62m` eye-level strip: Arrival/Entrance → Corner Transition → Interior/Courtyard Lookback with ray-clearance anti-occlusion) and `preset="bay_corner_sample"` (1×2 close-up prototyping board: Single Bay front elevation + 45° Exterior Corner).
- **Rendering, Skills & Cross-Platform CI Fixes**:
  - Fixed leaves and alpha-cutout full-cube face culling across `mesher/lod`, GPU `raycast.wgsl`, CPU DDA raycast, and mod-compat palettes so foliage never drops interior faces.
  - Softened aesthetic rules across all 13 skills, reinforced the 4 hard system-safety redlines (`禁止 / MUST NOT`), promoted a 3-line coordinate/stair/slab cheat sheet, and added the ~3 KB `skills/ouranix_minimal/SKILL.md` pure-tool contract for frontier models.
  - Fixed Linux/macOS clippy `IsTerminal` import guard (`#[cfg(windows)]` in `src/launcher.rs`) and Linux `ETXTBSY` / ephemeral port flakes in `tests/portable_integration.rs`.

## v1.7.0 (2026-12-11)

- **BREAKING: Retired Public `?profile=weak` MCP Entrypoint (`HTTP 410 Gone`) & Scoped `full` Profile**:
  - Public HTTP/SSE endpoints (`GET/POST /mcp?profile=weak`, `GET /sse?profile=weak`, `POST /messages?profile=weak`) now return **`410 Gone`** (`PROFILE_WEAK_REMOVED`) with JSON migration guidance pointing to default `/mcp` (`progressive`, 15 tools: 14 core + `ouranix_discover_tools`) + `skills/ouranix_weak/SKILL.md` or Pure-TCP `:7861`; CLI `--profile weak` exits cleanly with code `2` and migration guidance.
  - Marked `?profile=full` as **`legacy/debug only`** and removed it from Quick Start; removed `start_ouranix_weak.{bat,sh,command}` from repo root and release archives; archived the legacy 14-tool schema into [`bench/fixtures/weak_profile/`](bench/fixtures/weak_profile/README.md) (eval-only).
  - Kept `skills/ouranix_weak/SKILL.md` (prompt layer) and Pure-TCP `:7861` (`scripts/ouranix_tcp.py` / `ouranix tcp`) intact for scripted and benchmark workflows.
- **Programmable Geometry DSL & Deterministic Rhai Budget (`ouranix_eval_sculpt`)**:
  - Added `src/ops_geom/rhai_arch_fns.rs` registering 17 Rhai architectural & SDF functions (`mirror_x/z/xz`, `radial_set`, `repeat_linear`, `bezier3`, `bezier_tube`, `polygon_fill`, `revolve`, `hollow_revolve`, `loft_y`, `sd_box/sphere/cylinder/torus/capsule`, `smin`, `smax`) with blockstate orientation transforms, plus `part_id`, `replace_part`, and `auto_resolve` support so capable models can write arbitrary geometry beyond the 33 preset primitives.
  - Added `deterministic: true` (`timeout_ms: 0`) instruction/block-budget-only execution (defaulted in `ouranix replay`), recorded `budget_mode`, `max_operations`, `operations_executed`, `max_blocks`, and `timeout_ms` in receipts, and separated `TIMEOUT` from `FAIL`.
- **Skill Lightening, `physical_only=true`, and Studio One-Time Token Human Appeals**:
  - Downgraded rigid aesthetic numeric proxies (`silhouette_tiers >= 3`, `footprint_boxiness <= 78%`, `overhang >= 6%`, etc.) in `skills/` from hard laws to optional weak-model defaults; added `physical_only: true` on `audit_craft` to check physical invariants without style-proxy advisories.
  - Added `ouranix_inspect_region(mode="appeal_audit")` (`request` / `await` / `resolve` / `status` / `clear`): suspected false-positive blocking defects require `>= 2` multiview PNG renders (or `>= 1` `turnaround`/`multiscale`/`ortho` contact sheet) and an explicit **Ouranix Studio human click** that mints a one-time CSPRNG `approval_token` bound to `(decision_id, world.revision)`. Direct agent `resolve` calls without a valid Studio-minted token (including bare `human_confirmed=true`) and MCP `ouranix_design_choice(action="answer")` bypasses are strictly rejected; redeemed waivers expire immediately if any voxel is modified.
- **20-Task L3 Blind Evaluation Web App & Reproducible WebP Renders (`scripts/blind_eval_web.py`)**:
  - Added standalone zero-dependency L3 blind voting web server (`scripts/blind_eval_web.py`, not bundled into release archives), 40 uniform zero-watermark daytime renders compressed to WebP (`2.20 MiB` total vs `15.20 MiB` PNG) with reproducible `renders_blind/manifest.json` SHA-256 manifests, one-vote-per-browser HttpOnly cookie (`409`), salted SHA-256 IP hash ballot cap (`429`), sliding-window rate limit (`429`), live Wilson 95% CI + Bradley-Terry leaderboard, `eval_agents.py --pairwise` JSONL export, and explicit product-configuration comparison scope disclosures.
- **Release Packaging Streamlining**: Release skill packaging now ships ONLY `Ouranix-v1.7.0-Skills-All.zip` alongside the 3 portable platform bundles (`win64`, `linux-x64`, `macos-universal`).
- **Provenance & Demo**: Added [`docs/BRAND.md`](docs/BRAND.md) (brand & license continuity) and [`scripts/demo_audit_fix.py`](scripts/demo_audit_fix.py) (30-second broken -> 3-step fix -> verify demo).

## v1.6.8 (2026-12-10)

- **Verifier & Engine L0 Calibration (`40/40` agreement)**:
  - Fixed `bench/verify.py` `material_family()` to perform two-stage stripping (shape suffixes such as `_stairs`/`_slab`/`_wall` first, then material forms `_bricks`/`_tiles`/`_planks` with plural normalization), eliminating false palette-fragmentation failures on `stone_bricks` + `stone_brick_stairs` and similar families.
  - Fixed `bench/verify.py` `vertical_tower_landmark` to cluster crown voxels into 26-connected components before measuring span, eliminating false failures on twin-tower gatehouses while keeping flat-roof guards intact.
  - Aligned Rust engine (`src/enclosure/attachments.rs`, `src/weak_mode/heuristics.rs`, `src/craft_eval/spatial.rs`) with `bench/verify.py` on hanging-lantern anchoring, hillside `ground_y` estimation, elevated machinery ledges, and exterior porch exits (`40/40` L0 agreement across `Gemini 4 Neon Xhigh` and `DeepSeek Flash`).
  - Re-evaluated `LOCAL_MATERIAL_NOISE` from bare per-chunk block counts to a composite metric combining structural material family count (excluding interior props/lights) and spatial continuity (`material_continuity_pct`), cutting false advisories across the 40-build benchmark from `38/40` to `1/40`.
- **Module Splitting & Repo Hygiene**:
  - Split `src/craft_eval/fixer.rs` (`2,104` lines) and all 8 remaining `> 100 KB` Rust files (`studio_render`, `world`, `micro_details/catalog_data`, `projects`, `mesher`, `morphogen`, `affordance/hero_data`, `mcp/tool_camera`) into focused submodules (`0` `.rs` files `>= 100 KB`).
  - Removed orphaned `v1.6.5` tag (which had no release archive) and added explicit product boundaries in READMEs.

## v1.6.7 (2026-12-10)

- **CLI Updater (PR #5)**: Added interactive `ouranix update` subcommand targeting official upstream Releases with SHA-256 verification.
- **Engine, Audit & Terrain Fixes**:
  - Enforced upper-floor reachability as a blocking defect; added livable stairs and medieval styling fixes for `hall_box`.
  - Fixed `audit_interior` default room cap truncation, organic hill relief-scaled erosion, `terrain_brush` grass/erode handling, `eval_sculpt` noise overloads, camera `yaw` orbit, `interior_staircase` carve safety, exact `undo` voxel counts, and junction cavity sealing.
- **Docs & Skills**: Replaced non-actionable skill slogans with concrete voxel/tool rules, removed unavailable video links, added `docs/FAQ.md`, and tightened repository prose.

## v1.6.6 (2026-12-10)

- **Cargo Workspace & Modularization**: Extracted 3 cycle-free crates (`crates/ouranix-core`, `crates/ouranix-io`, `crates/ouranix-mcp`), split 12 legacy mega-files, and added `--cfg loom` concurrency verification + ascending lock-order runtime guards.
- **Security & Reliability**: Switched remote API auth to header-only + one-time exchange (deprecated `?token=` query), removed production PNG panics and swallowed critical `Result`s, added lossless passthrough for unknown block-entity NBT, guarded 2M-block undo/dry-run paths, fixed Copycat mirror transforms, added `RAYON_NUM_THREADS=1` vs `16` determinism proof and `.ouranix` `v1`–`v5` migration fixtures.
- **Community Contribution Directories**: Added `showcase/`, `repro/`, `tasks/`, `skills/`, and `bench/reports/` with templates and CI existence guards.

## v1.6.4 (2026-12-10)

- **Gate & Transaction Hardening**: Closed HTTP weak-profile export bypass (`ouranix_export_litematic` / `.schem`), made Pure-TCP `pipe` rollback atomic with undo-depth guards, fixed `world_id` routing in TCP sculpt/palette tools, stopped silent profile escalation on domain filters, and separated `-test.N` pre-release channel from stable releases.

## v1.6.3 (2026-12-09)

- **Bilingual Studio & Legal Clarity**: Added live zh-CN / English switching across Studio, embedded manual, and READMEs; added GNU AGPL-3.0 Section 7 Additional Permissions in `LICENSE` exempting user-created outputs; clarified Three.js WebGL2 viewport vs `wgpu` 4-pipeline compute split and 32-core/128GB benchmark workstation hardware.

## v1.6.2 (2026-12-09)

- **Benchmark & Verifier v1.2**: Upgraded `bench/verify.py` to v1.2 (hillside plinth, glass/arcade, tall-furniture, and bridge-river fixes + anti-Goodhart tests) and reconciled two-arm `suite_v1` evaluation reports (`Gemini 4 Neon Xhigh` and `DeepSeek Flash`).

## v1.6.1 (2026-12-09)

- **East-Asian Roofs & Skill Suite**: Fixed `east_asian_roof` `jiangnan_ink` palette/ridge scaling, improved `progressive`/`ouranix_discover_tools` schema clarity, published 20/20 `suite_v1` blind eval packages, and restored the 12-skill suite with web reference research and user-requirements-first priority.

## v1.6.0 (2026-12-09)

- **MCP Contract Registry & Safety Envelope**: Introduced single-source Rust `ToolContract` registry (`annotations`, `outputSchema`, `<= 2 KB` single-kind `discover_tools` sub-schemas), `MutationEnvelope` (`op_id`, `dry_run`, `expected_revision`), `ouranix connect --smoke` onboarding, 5-minute Studio tutorial, public Verify CLI/SVG badge generator, and reproducible `1M` / `10M` voxel benchmarks.

## v1.5.x (2026-12-07 — 2026-12-09)

- **`v1.5.10`–`v1.5.12`**: Disabled default heuristic craft grades in favor of neutral defect-budget cards, added persisted `RefSpec` / `visual_hull` pose gates, and fixed Studio Adopt lock lag.
- **`v1.5.7`–`v1.5.9`**: Added engine-side design branches (`ouranix_design_choice` + Studio tray), independent `bench/verify.py` verifier + frozen 20-task `suite_v1` rubric, atomic `audit+see`, and `512×512` enclosure parity.
- **`v1.5.4`–`v1.5.6`**: Eliminated all production `.unwrap()` calls with CI guard, added NaN/Inf guards, `ouranix doctor`/`diag`/`replay`, structured MCP error codes, and clean-room lighting/atlas fallback.
- **`v1.5.0`–`v1.5.3`**: Introduced default `progressive` MCP (`15/51` tools), Create/Copycats+ sub-voxels, named part isolation, `ouranix connect` CLI, local Studio wizards, crash recovery, `ouranix_fix`, and EULA onboarding.

## v1.4.x (2026-12-07)

- Single-binary portable releases for Windows, Linux, and macOS with embedded web assets (`v1.4.4`), MCP spec error codes, exact world stats, pedestal-free exports, spatial constraints, `1.21.5`–`26.3` block/entity support, GPU atmosphere & camera path export, and SHA-256 atlas caching.

## v1.3.x (2026-12-06)

- **First `GNU AGPL-3.0-or-later` open-source release baseline** (`c21b868`, clean-room zero-Mojang-textures build). Earlier `v1.0.10`–`v1.2.4` source-available releases and `<= v1.2.4` tags were permanently removed after purging Mojang `assets/atlas.png` (`fb3ca9d`); full naming and license continuity is documented in [`docs/BRAND.md`](docs/BRAND.md) and [`docs/PROVENANCE.md`](docs/PROVENANCE.md).
- Featured strict zero-`unsafe-inline` script CSP, 14-tool weak-model Pure-TCP channel, watertight enclosure & structural physics audits, and clean-room CI E2E smoke tests.
