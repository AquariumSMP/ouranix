//! Clean-room runtime extractor & compiler for official vanilla Minecraft `client.jar` assets.
//!
//! Reads `assets/minecraft/blockstates/*.json`, `assets/minecraft/models/block/*.json`,
//! `assets/minecraft/textures/block/*.png`, and entity textures (`chest`, `bed`, `signs`, `signs/hanging`)
//! **exclusively at runtime from the user's own local Minecraft `client.jar`** (never committed to Git
//! or redistributed in release archives).
//!
//! Reuses `crate::mod_models` to compile all JSON-modeled vanilla blockstates (variants + multipart +
//! rotations + `uvlock` + `rescale`) and caches the compiled index alongside `assets/.atlas_jar_stamp`.

use image::RgbaImage;
use image::imageops::FilterType;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read};
use std::path::Path;
use zip::ZipArchive;

use crate::mod_models::{
    BlockstateRule, CompiledElement, CompiledFace, CompiledModel, FACE_DOWN, FACE_EAST, FACE_NORTH,
    FACE_SOUTH, FACE_UP, FACE_WEST, ModBlockModelDef, WhenExpr, check_uniform_full_cube,
    parse_blockstate_plan, resolve_raw_model,
};
use crate::resource_pack::{
    apply_tint_rgba, avg_opaque_rgb, is_nearly_grayscale, resample_tile_rgba,
};

pub const VANILLA_MODELS_SCHEMA_VERSION: u32 = 1;
pub const VANILLA_MODELS_CACHE_FILE: &str = ".vanilla_models_v1.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VanillaCompiledBlock {
    pub top_tile: u16,
    pub side_tile: u16,
    pub bottom_tile: u16,
    pub rgb: [u8; 3],
    pub has_cutout: bool,
    pub has_translucent: bool,
    pub properties: BTreeMap<String, Vec<String>>,
    pub model_def: ModBlockModelDef,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VanillaJarModels {
    pub schema_version: u32,
    pub jar_stamp: String,
    pub total_tiles: usize,
    pub grid_cols: u32,
    /// Compiled JSON-modeled vanilla blocks keyed by short block name (e.g. `"beacon"`, `"piston"`, `"rail"`).
    pub blocks: HashMap<String, VanillaCompiledBlock>,
    /// Extracted entity & state-variant tile indices (e.g. `"chest_normal_top"`, `"bed_red_head_top"`,
    /// `"sign_oak"`, `"hsign_oak"`, `"redstone_dust_dot_off"`).
    pub entity_tiles: HashMap<String, u16>,
    /// Map of canonical `"minecraft:block/<stem>"` -> atlas tile index.
    pub tex_stem_to_tile: HashMap<String, u16>,
}

impl VanillaJarModels {
    pub fn load_cached(assets_dir: &Path, expected_stamp: &str) -> Option<Self> {
        let path = assets_dir.join(VANILLA_MODELS_CACHE_FILE);
        let raw = std::fs::read_to_string(&path).ok()?;
        let parsed: Self = serde_json::from_str(&raw).ok()?;
        if parsed.schema_version == VANILLA_MODELS_SCHEMA_VERSION
            && parsed.jar_stamp == expected_stamp
            && !parsed.blocks.is_empty()
        {
            Some(parsed)
        } else {
            None
        }
    }

    pub fn save_cached(&self, assets_dir: &Path) {
        let path = assets_dir.join(VANILLA_MODELS_CACHE_FILE);
        if let Ok(bytes) = serde_json::to_vec(self) {
            let _ = crate::projects::write_file_atomic(&path, &bytes, false);
        }
    }
}

fn read_zip_entry_capped<R: Read>(mut reader: R, cap: u64) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    let n = reader.by_ref().take(cap + 1).read_to_end(&mut buf).ok()?;
    if (n as u64) > cap {
        return None;
    }
    Some(buf)
}

fn analyze_tile_alpha(tile: &[u8; 1024]) -> (bool, bool) {
    let mut cutout = false;
    let mut semi = false;
    for px in tile.as_chunks::<4>().0 {
        let a = px[3];
        if a < 245 {
            cutout = true;
            if a > 16 {
                semi = true;
            }
        }
    }
    (cutout, semi)
}

fn is_tinted_leaf_stem(stem: &str) -> bool {
    matches!(
        stem,
        "oak_leaves"
            | "spruce_leaves"
            | "birch_leaves"
            | "dark_oak_leaves"
            | "jungle_leaves"
            | "acacia_leaves"
            | "mangrove_leaves"
    )
}

fn is_tinted_grass_stem(stem: &str) -> bool {
    matches!(
        stem,
        "grass_block_top"
            | "short_grass"
            | "tall_grass_top"
            | "tall_grass_bottom"
            | "fern"
            | "large_fern_top"
            | "large_fern_bottom"
            | "bush"
            | "vine"
            | "lily_pad"
            | "sugar_cane"
            | "leaf_litter"
    )
}

/// True ONLY for vanilla blocks whose JSON `tintindex` is genuinely biome grass/foliage tinted.
/// Excludes `cherry_leaves`, `pale_oak_leaves`, `stonecutter`, `bamboo`, `lava_cauldron`,
/// `powder_snow_cauldron`, `redstone_wire`, `*_stem`, and `water_cauldron` so they are never falsely tinted green.
fn vanilla_block_uses_biome_shader_tint(block: &str) -> bool {
    matches!(
        block,
        "grass_block"
            | "oak_leaves"
            | "spruce_leaves"
            | "birch_leaves"
            | "dark_oak_leaves"
            | "jungle_leaves"
            | "acacia_leaves"
            | "mangrove_leaves"
            | "short_grass"
            | "tall_grass"
            | "fern"
            | "large_fern"
            | "bush"
            | "vine"
            | "lily_pad"
            | "sugar_cane"
            | "potted_fern"
            | "leaf_litter"
    )
}

fn collect_when_props(expr: &WhenExpr, out: &mut BTreeMap<String, Vec<String>>) {
    match expr {
        WhenExpr::Always => {}
        WhenExpr::And(subs) | WhenExpr::Or(subs) => {
            for s in subs {
                collect_when_props(s, out);
            }
        }
        WhenExpr::Match(pairs) => {
            for (k, vals) in pairs {
                let entry = out.entry(k.clone()).or_default();
                for v in vals {
                    if !entry.contains(v) {
                        entry.push(v.clone());
                    }
                }
            }
        }
    }
}

fn collect_rule_props(rule: &BlockstateRule) -> BTreeMap<String, Vec<String>> {
    let mut props: BTreeMap<String, Vec<String>> = BTreeMap::new();
    match rule {
        BlockstateRule::Variants(rules) => {
            for (pairs, _) in rules {
                for (k, v) in pairs {
                    let entry = props.entry(k.clone()).or_default();
                    if !entry.contains(v) {
                        entry.push(v.clone());
                    }
                }
            }
        }
        BlockstateRule::Multipart(clauses) => {
            for (when, _) in clauses {
                collect_when_props(when, &mut props);
            }
        }
    }
    for vals in props.values_mut() {
        vals.sort();
    }
    props
}

fn vec_to_tile1024(v: &[u8]) -> [u8; 1024] {
    let mut out = [0u8; 1024];
    let n = v.len().min(1024);
    out[..n].copy_from_slice(&v[..n]);
    out
}

fn crop_resize_16(img: &RgbaImage, x: u32, y: u32, w: u32, h: u32) -> [u8; 1024] {
    let (iw, ih) = img.dimensions();
    if iw == 0 || ih == 0 || x >= iw || y >= ih {
        return [0u8; 1024];
    }
    let cw = w.min(iw - x).max(1);
    let ch = h.min(ih - y).max(1);
    let cropped = image::imageops::crop_imm(img, x, y, cw, ch).to_image();
    let resized = if cw == 16 && ch == 16 {
        cropped
    } else {
        image::imageops::resize(&cropped, 16, 16, FilterType::Nearest)
    };
    vec_to_tile1024(&resized.into_raw())
}

#[allow(clippy::too_many_arguments)]
fn blit_region(
    dst: &mut RgbaImage,
    src: &RgbaImage,
    sx: u32,
    sy: u32,
    sw: u32,
    sh: u32,
    dx: u32,
    dy: u32,
    dw: u32,
    dh: u32,
) {
    let (iw, ih) = src.dimensions();
    if iw == 0 || ih == 0 || sx >= iw || sy >= ih || dw == 0 || dh == 0 {
        return;
    }
    let cw = sw.min(iw - sx).max(1);
    let ch = sh.min(ih - sy).max(1);
    let cropped = image::imageops::crop_imm(src, sx, sy, cw, ch).to_image();
    let scaled = if cw == dw && ch == dh {
        cropped
    } else {
        image::imageops::resize(&cropped, dw, dh, FilterType::Nearest)
    };
    for py in 0..dh {
        if dy + py >= dst.height() {
            break;
        }
        for px in 0..dw {
            if dx + px >= dst.width() {
                break;
            }
            dst.put_pixel(dx + px, dy + py, *scaled.get_pixel(px, py));
        }
    }
}

fn rotate90_cw(img: &RgbaImage) -> RgbaImage {
    image::imageops::rotate90(img)
}

fn sample_colormap_rgb(bytes: &[u8], fallback: [u8; 3]) -> [u8; 3] {
    let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
        return fallback;
    };
    let rgba = dyn_im.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w >= 256 && h >= 256 {
        // Plains climate: temp=0.8, rain=0.4 -> x=(1-0.8)*255=51, y=(1-0.32)*255=173
        let p = rgba.get_pixel(51, 173);
        [p[0], p[1], p[2]]
    } else {
        fallback
    }
}

fn composite_alpha_over(base: &mut [u8], over: &[u8]) {
    for (bpx, opx) in base
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(over.as_chunks::<4>().0.iter())
    {
        let oa = opx[3] as f32 / 255.0;
        if oa <= 0.01 {
            continue;
        }
        let inv = 1.0 - oa;
        bpx[0] = (opx[0] as f32 * oa + bpx[0] as f32 * inv).clamp(0.0, 255.0) as u8;
        bpx[1] = (opx[1] as f32 * oa + bpx[1] as f32 * inv).clamp(0.0, 255.0) as u8;
        bpx[2] = (opx[2] as f32 * oa + bpx[2] as f32 * inv).clamp(0.0, 255.0) as u8;
        bpx[3] = bpx[3].max(opx[3]);
    }
}

/// Extract all vanilla `blockstates/*.json`, `models/block/*.json`, missing `textures/block/*.png`,
/// and entity (`chest`, `bed`, `signs`, `signs/hanging`) textures from the user's local Minecraft `client.jar`.
///
/// Appends newly discovered tiles onto `base_tiles` (preserving `0..initial_base_len` intact) and
/// returns `(VanillaJarModels, new_grid_cols)`.
pub fn extract_vanilla_jar_models_and_tiles(
    jar_bytes: &[u8],
    jar_stamp: &str,
    base_tiles: &mut Vec<[u8; 1024]>,
) -> Option<(VanillaJarModels, u32)> {
    let mut zf = ZipArchive::new(Cursor::new(jar_bytes)).ok()?;

    let mut raw_block_tex: HashMap<String, Vec<u8>> = HashMap::new();
    let mut blockstate_jsons: HashMap<String, Value> = HashMap::new();
    let mut model_jsons: HashMap<String, Value> = HashMap::new();
    let mut chest_pngs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut bed_pngs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut sign_pngs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut hsign_pngs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut grass_cmap: Option<Vec<u8>> = None;
    let mut foliage_cmap: Option<Vec<u8>> = None;

    for i in 0..zf.len() {
        let Ok(entry) = zf.by_index(i) else {
            continue;
        };
        if entry.is_dir() {
            continue;
        }
        let Ok(raw_name) = crate::io_guard::zip_entry_name(&entry) else {
            continue;
        };
        let name = raw_name.replace('\\', "/");
        if !name.starts_with("assets/minecraft/") {
            continue;
        }
        if name == "assets/minecraft/textures/colormap/grass.png" {
            grass_cmap = read_zip_entry_capped(entry, 1_048_576);
        } else if name == "assets/minecraft/textures/colormap/foliage.png" {
            foliage_cmap = read_zip_entry_capped(entry, 1_048_576);
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/textures/block/") {
            if let Some(stem) = rest.strip_suffix(".png")
                && let Some(bytes) = read_zip_entry_capped(entry, 4_194_304)
            {
                raw_block_tex.insert(stem.to_lowercase(), bytes);
            }
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/blockstates/") {
            if let Some(blk) = rest.strip_suffix(".json")
                && !blk.contains('/')
                && let Some(bytes) = read_zip_entry_capped(entry, 1_048_576)
                && let Ok(val) = serde_json::from_slice::<Value>(&bytes)
            {
                blockstate_jsons.insert(blk.to_lowercase(), val);
            }
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/models/block/") {
            if let Some(rel) = rest.strip_suffix(".json")
                && let Some(bytes) = read_zip_entry_capped(entry, 1_048_576)
                && let Ok(val) = serde_json::from_slice::<Value>(&bytes)
            {
                model_jsons.insert(format!("minecraft:block/{}", rel.to_lowercase()), val);
            }
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/textures/entity/chest/") {
            if let Some(stem) = rest.strip_suffix(".png")
                && !stem.contains('/')
                && let Some(bytes) = read_zip_entry_capped(entry, 2_097_152)
            {
                chest_pngs.insert(stem.to_lowercase(), bytes);
            }
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/textures/entity/bed/") {
            if let Some(stem) = rest.strip_suffix(".png")
                && !stem.contains('/')
                && let Some(bytes) = read_zip_entry_capped(entry, 2_097_152)
            {
                bed_pngs.insert(stem.to_lowercase(), bytes);
            }
        } else if let Some(rest) =
            name.strip_prefix("assets/minecraft/textures/entity/signs/hanging/")
        {
            if let Some(stem) = rest.strip_suffix(".png")
                && !stem.contains('/')
                && let Some(bytes) = read_zip_entry_capped(entry, 2_097_152)
            {
                hsign_pngs.insert(stem.to_lowercase(), bytes);
            }
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/textures/entity/signs/")
            && let Some(stem) = rest.strip_suffix(".png")
            && !stem.contains('/')
            && let Some(bytes) = read_zip_entry_capped(entry, 2_097_152)
        {
            sign_pngs.insert(stem.to_lowercase(), bytes);
        }
    }

    if blockstate_jsons.is_empty() || model_jsons.is_empty() || raw_block_tex.is_empty() {
        return None;
    }

    let grass_tint = grass_cmap
        .as_deref()
        .map(|b| sample_colormap_rgb(b, [124, 189, 107]))
        .unwrap_or([124, 189, 107]);
    let foliage_tint = foliage_cmap
        .as_deref()
        .map(|b| sample_colormap_rgb(b, [119, 171, 47]))
        .unwrap_or([119, 171, 47]);

    // Build exact content-hash index of existing `0..base_tiles.len()` tiles so identical textures reuse
    // their exact slot with ZERO possibility of collision or wrong-tile reuse!
    let mut existing_tile_by_pixels: HashMap<[u8; 1024], u16> =
        HashMap::with_capacity(base_tiles.len());
    for (idx, t) in base_tiles.iter().enumerate() {
        existing_tile_by_pixels.entry(*t).or_insert(idx as u16);
    }

    let mut alloc_tile = |tile: [u8; 1024]| -> u16 {
        if let Some(&existing) = existing_tile_by_pixels.get(&tile) {
            return existing;
        }
        let idx = base_tiles.len().min(u16::MAX as usize) as u16;
        if (idx as usize) == base_tiles.len() {
            base_tiles.push(tile);
            existing_tile_by_pixels.insert(tile, idx);
        }
        idx
    };

    // Pre-decode `redstone_dust_overlay` (if present) so we can composite it cleanly onto redstone dust
    // textures and eliminate coplanar Z-fighting at 1/32 quantization.
    let rs_overlay_rgba: Option<Vec<u8>> =
        raw_block_tex.get("redstone_dust_overlay").and_then(|b| {
            crate::io_guard::decode_image_texture(b)
                .ok()
                .map(|im| resample_tile_rgba(&im.to_rgba8(), 16))
        });

    // Decode & allocate all vanilla block textures deterministically (sorted keys)
    let mut tex_stem_to_tile: HashMap<String, u16> = HashMap::with_capacity(raw_block_tex.len());
    let mut entity_tiles: HashMap<String, u16> = HashMap::new();
    let mut sorted_stems: Vec<&String> = raw_block_tex.keys().collect();
    sorted_stems.sort();

    for stem in sorted_stems {
        let Some(bytes) = raw_block_tex.get(stem) else {
            continue;
        };
        let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
            continue;
        };
        let mut rgba = resample_tile_rgba(&dyn_im.to_rgba8(), 16);

        if is_tinted_leaf_stem(stem) && is_nearly_grayscale(&rgba) {
            apply_tint_rgba(&mut rgba, foliage_tint);
        } else if is_tinted_grass_stem(stem) && is_nearly_grayscale(&rgba) {
            apply_tint_rgba(&mut rgba, grass_tint);
        } else if matches!(
            stem.as_str(),
            "water_still" | "water_flow" | "water_overlay"
        ) && is_nearly_grayscale(&rgba)
        {
            apply_tint_rgba(&mut rgba, [63, 118, 228]);
        } else if matches!(
            stem.as_str(),
            "redstone_dust_dot" | "redstone_dust_line0" | "redstone_dust_line1"
        ) {
            let mut off_rgba = rgba.clone();
            apply_tint_rgba(&mut off_rgba, [78, 4, 4]);
            if let Some(ref ov) = rs_overlay_rgba {
                composite_alpha_over(&mut off_rgba, ov);
            }
            let off_t = alloc_tile(vec_to_tile1024(&off_rgba));
            entity_tiles.insert(format!("{}_off", stem), off_t);

            apply_tint_rgba(&mut rgba, [232, 26, 12]);
            if let Some(ref ov) = rs_overlay_rgba {
                composite_alpha_over(&mut rgba, ov);
            }
        } else if matches!(stem.as_str(), "melon_stem" | "pumpkin_stem") {
            apply_tint_rgba(&mut rgba, [120, 184, 52]);
        } else if matches!(
            stem.as_str(),
            "attached_melon_stem" | "attached_pumpkin_stem"
        ) {
            apply_tint_rgba(&mut rgba, [208, 178, 48]);
        }

        let tidx = alloc_tile(vec_to_tile1024(&rgba));
        tex_stem_to_tile.insert(format!("minecraft:block/{}", stem), tidx);
    }

    // Extract Entity Chest textures (`normal`, `trapped`, `ender`, copper variants)
    let mut chest_keys: Vec<&String> = chest_pngs.keys().collect();
    chest_keys.sort();
    for kind in chest_keys {
        let Some(bytes) = chest_pngs.get(kind) else {
            continue;
        };
        let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
            continue;
        };
        let img = dyn_im.to_rgba8();
        let (iw, ih) = img.dimensions();
        if iw < 64 || ih < 64 {
            continue;
        }
        let sx = iw / 64;
        let sy = ih / 64;
        // Top of lid (14x14 at 14,0)
        let top_t = alloc_tile(crop_resize_16(&img, 14 * sx, 0, 14 * sx, 14 * sy));
        // Front: top 5px lid_front (14,14..28,19) + bottom 9px base_front (14,33..28,42)
        let mut front_im = RgbaImage::new(16, 16);
        blit_region(
            &mut front_im,
            &img,
            14 * sx,
            14 * sy,
            14 * sx,
            5 * sy,
            0,
            0,
            16,
            6,
        );
        blit_region(
            &mut front_im,
            &img,
            14 * sx,
            33 * sy,
            14 * sx,
            10 * sy,
            0,
            6,
            16,
            10,
        );
        let front_t = alloc_tile(vec_to_tile1024(&front_im.into_raw()));
        // Side: top 5px lid_side (0,14..14,19) + bottom 10px base_side (0,33..14,43)
        let mut side_im = RgbaImage::new(16, 16);
        blit_region(&mut side_im, &img, 0, 14 * sy, 14 * sx, 5 * sy, 0, 0, 16, 6);
        blit_region(
            &mut side_im,
            &img,
            0,
            33 * sy,
            14 * sx,
            10 * sy,
            0,
            6,
            16,
            10,
        );
        let side_t = alloc_tile(vec_to_tile1024(&side_im.into_raw()));
        // Latch (2x4 at 1,1)
        let latch_t = alloc_tile(crop_resize_16(&img, sx, sy, 2 * sx, 4 * sy));
        entity_tiles.insert(format!("chest_{}_top", kind), top_t);
        entity_tiles.insert(format!("chest_{}_front", kind), front_t);
        entity_tiles.insert(format!("chest_{}_side", kind), side_t);
        entity_tiles.insert(format!("chest_{}_latch", kind), latch_t);
    }

    // Extract Entity Bed textures (all 16 colors: head_top, foot_top, sides, ends)
    let mut bed_keys: Vec<&String> = bed_pngs.keys().collect();
    bed_keys.sort();
    for color in bed_keys {
        let Some(bytes) = bed_pngs.get(color) else {
            continue;
        };
        let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
            continue;
        };
        let img = dyn_im.to_rgba8();
        let (iw, ih) = img.dimensions();
        if iw < 64 || ih < 64 {
            continue;
        }
        let sx = iw / 64;
        let sy = ih / 64;
        let head_top = alloc_tile(crop_resize_16(&img, 6 * sx, 6 * sy, 16 * sx, 16 * sy));
        let foot_top = alloc_tile(crop_resize_16(&img, 6 * sx, 28 * sy, 16 * sx, 16 * sy));
        let wood_under = alloc_tile(crop_resize_16(&img, 28 * sx, 6 * sy, 16 * sx, 16 * sy));
        // Pack head_side (0,6,6,16 rotated 90° -> 16x6) in rows 0..6, foot_side (0,28,6,16 rotated 90° -> 16x6) in rows 6..12
        let hs_crop = image::imageops::crop_imm(&img, 0, 6 * sy, 6 * sx, 16 * sy).to_image();
        let hs_rot = rotate90_cw(&hs_crop);
        let fs_crop = image::imageops::crop_imm(&img, 0, 28 * sy, 6 * sx, 16 * sy).to_image();
        let fs_rot = rotate90_cw(&fs_crop);
        let mut sides_im = RgbaImage::new(16, 16);
        blit_region(
            &mut sides_im,
            &hs_rot,
            0,
            0,
            hs_rot.width(),
            hs_rot.height(),
            0,
            0,
            16,
            6,
        );
        blit_region(
            &mut sides_im,
            &fs_rot,
            0,
            0,
            fs_rot.width(),
            fs_rot.height(),
            0,
            6,
            16,
            6,
        );
        blit_region(
            &mut sides_im,
            &img,
            50 * sx,
            3 * sy,
            3 * sx,
            3 * sy,
            0,
            12,
            16,
            4,
        );
        let sides_t = alloc_tile(vec_to_tile1024(&sides_im.into_raw()));
        // Pack head_front (6,0,16,6) in rows 0..6, foot_end (22,22,16,6) in rows 6..12
        let mut ends_im = RgbaImage::new(16, 16);
        blit_region(&mut ends_im, &img, 6 * sx, 0, 16 * sx, 6 * sy, 0, 0, 16, 6);
        blit_region(
            &mut ends_im,
            &img,
            22 * sx,
            22 * sy,
            16 * sx,
            6 * sy,
            0,
            6,
            16,
            6,
        );
        blit_region(
            &mut ends_im,
            &img,
            50 * sx,
            3 * sy,
            3 * sx,
            3 * sy,
            0,
            12,
            16,
            4,
        );
        let ends_t = alloc_tile(vec_to_tile1024(&ends_im.into_raw()));
        entity_tiles.insert(format!("bed_{}_head_top", color), head_top);
        entity_tiles.insert(format!("bed_{}_foot_top", color), foot_top);
        entity_tiles.insert(format!("bed_{}_sides", color), sides_t);
        entity_tiles.insert(format!("bed_{}_ends", color), ends_t);
        entity_tiles
            .entry("bed_wood_under".to_string())
            .or_insert(wood_under);
    }

    // Extract Entity Sign textures (entity/signs/<wood>.png, 64x32)
    let mut sign_keys: Vec<&String> = sign_pngs.keys().collect();
    sign_keys.sort();
    for wood in sign_keys {
        let Some(bytes) = sign_pngs.get(wood) else {
            continue;
        };
        let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
            continue;
        };
        let img = dyn_im.to_rgba8();
        let (iw, ih) = img.dimensions();
        if iw < 64 || ih < 32 {
            continue;
        }
        let sx = iw / 64;
        let sy = ih / 32;
        let mut sim = RgbaImage::new(16, 16);
        blit_region(
            &mut sim,
            &img,
            2 * sx,
            2 * sy,
            24 * sx,
            12 * sy,
            0,
            0,
            16,
            12,
        );
        blit_region(
            &mut sim,
            &img,
            2 * sx,
            16 * sy,
            2 * sx,
            14 * sy,
            0,
            12,
            16,
            4,
        );
        let st = alloc_tile(vec_to_tile1024(&sim.into_raw()));
        entity_tiles.insert(format!("sign_{}", wood), st);
    }

    // Extract Entity Hanging Sign textures (entity/signs/hanging/<wood>.png, 64x32)
    let mut hsign_keys: Vec<&String> = hsign_pngs.keys().collect();
    hsign_keys.sort();
    for wood in hsign_keys {
        let Some(bytes) = hsign_pngs.get(wood) else {
            continue;
        };
        let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
            continue;
        };
        let img = dyn_im.to_rgba8();
        let (iw, ih) = img.dimensions();
        if iw < 64 || ih < 32 {
            continue;
        }
        let sx = iw / 64;
        let sy = ih / 32;
        let mut him = RgbaImage::new(16, 16);
        blit_region(
            &mut him,
            &img,
            2 * sx,
            14 * sy,
            14 * sx,
            10 * sy,
            0,
            0,
            16,
            12,
        );
        blit_region(
            &mut him,
            &img,
            4 * sx,
            4 * sy,
            16 * sx,
            2 * sy,
            0,
            12,
            16,
            4,
        );
        let ht = alloc_tile(vec_to_tile1024(&him.into_raw()));
        entity_tiles.insert(format!("hsign_{}", wood), ht);
    }

    // Precompute per-tile alpha classification & average RGB
    let tile_alpha_info: Vec<(bool, bool)> = base_tiles.iter().map(analyze_tile_alpha).collect();
    let tile_avg_rgbs: Vec<[u8; 3]> = base_tiles.iter().map(|t| avg_opaque_rgb(t)).collect();

    // Compile all JSON-modeled vanilla blockstates!
    let skip_blocks: HashSet<&'static str> = [
        "air",
        "cave_air",
        "void_air",
        "water",
        "lava",
        "light",
        "barrier",
        "structure_void",
        "moving_piston",
        "bubble_column",
        "end_portal",
        "end_gateway",
    ]
    .into_iter()
    .collect();

    let mut compiled_blocks: HashMap<String, VanillaCompiledBlock> =
        HashMap::with_capacity(blockstate_jsons.len());
    let mut sorted_bs: Vec<&String> = blockstate_jsons.keys().collect();
    sorted_bs.sort();

    for blk in sorted_bs {
        if skip_blocks.contains(blk.as_str()) {
            continue;
        }
        let Some(bs_val) = blockstate_jsons.get(blk) else {
            continue;
        };
        let Some(plan) = parse_blockstate_plan(bs_val, "minecraft") else {
            continue;
        };
        let allow_biome_tint = vanilla_block_uses_biome_shader_tint(blk);
        let is_redstone_wire = blk == "redstone_wire";

        let mut compiled_models: Vec<CompiledModel> = Vec::with_capacity(plan.model_locs.len());
        let mut any_element = false;
        let mut rep_top: Option<u16> = None;
        let mut rep_side: Option<u16> = None;
        let mut rep_bot: Option<u16> = None;
        let mut blk_has_cutout = false;
        let mut blk_has_translucent = false;

        for (mns, mpath) in &plan.model_locs {
            let Some(raw) = resolve_raw_model(mns, mpath, &model_jsons) else {
                compiled_models.push(CompiledModel {
                    elements: Vec::new(),
                    is_uniform_full_cube: false,
                });
                continue;
            };
            let mut c_elems: Vec<CompiledElement> = Vec::with_capacity(raw.elements.len());
            for el in raw.elements {
                // Skip duplicate coplanar `redstone_dust_overlay` element (already composited onto dust tiles!)
                if is_redstone_wire
                    && el
                        .faces
                        .iter()
                        .flatten()
                        .all(|f| f.tex_key == "minecraft:block/redstone_dust_overlay")
                {
                    continue;
                }
                let mut cfaces: [Option<CompiledFace>; 6] = [None, None, None, None, None, None];
                let mut any_f = false;
                for (fidx, fopt) in el.faces.iter().enumerate() {
                    let Some(rf) = fopt else { continue };
                    let Some(&tidx) = tex_stem_to_tile.get(&rf.tex_key) else {
                        continue;
                    };
                    let (t_cut, t_semi) = tile_alpha_info
                        .get(tidx as usize)
                        .copied()
                        .unwrap_or((false, false));
                    if t_cut {
                        blk_has_cutout = true;
                    }
                    if t_semi {
                        blk_has_translucent = true;
                    }
                    if fidx == FACE_UP && rep_top.is_none() {
                        rep_top = Some(tidx);
                    } else if fidx == FACE_DOWN && rep_bot.is_none() {
                        rep_bot = Some(tidx);
                    } else if matches!(fidx, FACE_NORTH | FACE_SOUTH | FACE_EAST | FACE_WEST)
                        && rep_side.is_none()
                    {
                        rep_side = Some(tidx);
                    }
                    cfaces[fidx] = Some(CompiledFace {
                        tile: tidx,
                        uv: rf.uv,
                        uv_rot: rf.uv_rot,
                        tint: rf.tint && allow_biome_tint,
                        cullface: rf.cullface.unwrap_or(255),
                        translucent: t_semi,
                    });
                    any_f = true;
                }
                if any_f {
                    c_elems.push(CompiledElement {
                        from: el.from,
                        to: el.to,
                        rot: el.rot,
                        faces: cfaces,
                    });
                }
            }
            if !c_elems.is_empty() {
                any_element = true;
            }
            let is_uniform_full_cube = check_uniform_full_cube(&c_elems);
            compiled_models.push(CompiledModel {
                elements: c_elems,
                is_uniform_full_cube,
            });
        }

        if !any_element {
            continue;
        }

        let default_tile = rep_side.or(rep_top).or(rep_bot).unwrap_or(0);
        let top_tile = rep_top.unwrap_or(default_tile);
        let side_tile = rep_side.unwrap_or(default_tile);
        let bottom_tile = rep_bot.unwrap_or(top_tile);
        let rgb = tile_avg_rgbs
            .get(side_tile as usize)
            .copied()
            .unwrap_or([150, 150, 150]);
        let properties = collect_rule_props(&plan.rule);
        let default_box_count = compiled_models
            .first()
            .map(|m| m.elements.len())
            .unwrap_or(1);

        compiled_blocks.insert(
            blk.clone(),
            VanillaCompiledBlock {
                top_tile,
                side_tile,
                bottom_tile,
                rgb,
                has_cutout: blk_has_cutout,
                has_translucent: blk_has_translucent,
                properties,
                model_def: ModBlockModelDef {
                    models: compiled_models,
                    rule: plan.rule,
                    default_box_count,
                },
            },
        );
    }

    let total_tiles = base_tiles.len();
    let grid_cols = if total_tiles <= 1024 {
        32
    } else if total_tiles <= 4096 {
        64
    } else {
        128
    };

    Some((
        VanillaJarModels {
            schema_version: VANILLA_MODELS_SCHEMA_VERSION,
            jar_stamp: jar_stamp.to_string(),
            total_tiles,
            grid_cols,
            blocks: compiled_blocks,
            entity_tiles,
            tex_stem_to_tile,
        },
        grid_cols,
    ))
}
