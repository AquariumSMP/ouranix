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

pub const VANILLA_MODELS_SCHEMA_VERSION: u32 = 3;
pub const VANILLA_MODELS_CACHE_FILE: &str = ".vanilla_models_v3.json";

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

#[allow(clippy::too_many_arguments)]
fn blit_region_flip_v(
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
    let flipped = image::imageops::flip_vertical(&cropped);
    let scaled = if cw == dw && ch == dh {
        flipped
    } else {
        image::imageops::resize(&flipped, dw, dh, FilterType::Nearest)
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

#[allow(clippy::too_many_arguments)]
fn blit_region_alpha_over(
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
            let sp = scaled.get_pixel(px, py);
            if sp[3] > 16 {
                dst.put_pixel(dx + px, dy + py, *sp);
            }
        }
    }
}

/// Official Minecraft 16 dye colors for tinting `entity/banner/base.png` cloth cleanly.
const BANNER_DYE_COLORS: [(&str, [u8; 3]); 16] = [
    ("white", [249, 255, 254]),
    ("orange", [249, 128, 29]),
    ("magenta", [199, 78, 189]),
    ("light_blue", [58, 179, 218]),
    ("yellow", [254, 216, 61]),
    ("lime", [128, 199, 31]),
    ("pink", [243, 139, 170]),
    ("gray", [71, 79, 82]),
    ("light_gray", [157, 157, 151]),
    ("cyan", [22, 156, 156]),
    ("purple", [137, 50, 184]),
    ("blue", [60, 68, 170]),
    ("brown", [131, 84, 50]),
    ("green", [94, 124, 22]),
    ("red", [176, 46, 38]),
    ("black", [29, 29, 33]),
];

/// Transpose a Mojang 6×16 vertical bed side strip (`x=0..6` = bottom oak wood -> top blanket,
/// `y=0..16` = north -> south) into a 16×6 upright horizontal strip (`dx=0..16` = north -> south,
/// `dy=0..6` = top blanket/pillow -> bottom 2px oak wood base).
fn bed_side_to_upright(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let mut out = RgbaImage::new(h, w);
    for sy in 0..h {
        for sx in 0..w {
            let dx = sy;
            let dy = w - 1 - sx;
            out.put_pixel(dx, dy, *img.get_pixel(sx, sy));
        }
    }
    out
}

/// Crop a sub-region `[x, y, w, h]`, flip it vertically, and nearest-resize into a 16×16 tile.
fn crop_flip_v_resize_16(img: &RgbaImage, x: u32, y: u32, w: u32, h: u32) -> [u8; 1024] {
    let (iw, ih) = img.dimensions();
    if iw == 0 || ih == 0 || x >= iw || y >= ih {
        return [0u8; 1024];
    }
    let cw = w.min(iw - x).max(1);
    let ch = h.min(ih - y).max(1);
    let cropped = image::imageops::crop_imm(img, x, y, cw, ch).to_image();
    let flipped = image::imageops::flip_vertical(&cropped);
    let resized = if cw == 16 && ch == 16 {
        flipped
    } else {
        image::imageops::resize(&flipped, 16, 16, FilterType::Nearest)
    };
    vec_to_tile1024(&resized.into_raw())
}

/// Crop a sub-UV rectangle `[u0, v0, u1, v1]` (normalized 0..1) from an HD (`>=32px`) square
/// vanilla texture (e.g. MC 26.3's 32×32 `*_sign.png` / `*_hanging_sign.png`) into a dedicated
/// 16×16 tile, returning `(tile_1024, remapped_uv)` with flip directions preserved.
fn crop_hd_vanilla_sub_uv(img: &RgbaImage, uv: [f32; 4]) -> Option<([u8; 1024], [f32; 4])> {
    let (w, h) = img.dimensions();
    if w < 32 || h < 32 {
        return None;
    }
    let u_min = uv[0].min(uv[2]).clamp(0.0, 1.0);
    let u_max = uv[0].max(uv[2]).clamp(0.0, 1.0);
    let v_min = uv[1].min(uv[3]).clamp(0.0, 1.0);
    let v_max = uv[1].max(uv[3]).clamp(0.0, 1.0);
    if (u_max - u_min) >= 0.99 && (v_max - v_min) >= 0.99 {
        return None;
    }
    let x0 = ((u_min * w as f32).round() as u32).min(w.saturating_sub(1));
    let x1 = ((u_max * w as f32).round() as u32).clamp(x0 + 1, w);
    let y0 = ((v_min * h as f32).round() as u32).min(h.saturating_sub(1));
    let y1 = ((v_max * h as f32).round() as u32).clamp(y0 + 1, h);
    let tile = crop_resize_16(img, x0, y0, x1 - x0, y1 - y0);
    let new_uv = [
        if uv[0] <= uv[2] { 0.0 } else { 1.0 },
        if uv[1] <= uv[3] { 0.0 } else { 1.0 },
        if uv[0] <= uv[2] { 1.0 } else { 0.0 },
        if uv[1] <= uv[3] { 1.0 } else { 0.0 },
    ];
    Some((tile, new_uv))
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
    let mut shulker_pngs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut skull_pngs: HashMap<&'static str, Vec<u8>> = HashMap::new();
    let mut bell_body_png: Option<Vec<u8>> = None;
    let mut banner_base_png: Option<Vec<u8>> = None;
    let mut banner_cloth_png: Option<Vec<u8>> = None;
    let mut grass_cmap: Option<Vec<u8>> = None;
    let mut foliage_cmap: Option<Vec<u8>> = None;

    for i in 0..zf.len() {
        let Ok(mut entry) = zf.by_index(i) else {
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
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/textures/entity/signs/") {
            if let Some(stem) = rest.strip_suffix(".png")
                && !stem.contains('/')
                && let Some(bytes) = read_zip_entry_capped(&mut entry, 2_097_152)
            {
                sign_pngs.insert(stem.to_lowercase(), bytes);
            }
        } else if let Some(rest) = name.strip_prefix("assets/minecraft/textures/entity/shulker/") {
            if let Some(stem) = rest.strip_suffix(".png")
                && !stem.contains('/')
                && let Some(bytes) = read_zip_entry_capped(&mut entry, 2_097_152)
            {
                shulker_pngs.insert(stem.to_lowercase(), bytes);
            }
        } else if name == "assets/minecraft/textures/entity/bell/bell_body.png" {
            bell_body_png = read_zip_entry_capped(&mut entry, 2_097_152);
        } else if name == "assets/minecraft/textures/entity/banner/banner_base.png"
            || name == "assets/minecraft/textures/entity/banner_base.png"
        {
            banner_base_png = read_zip_entry_capped(&mut entry, 2_097_152);
        } else if name == "assets/minecraft/textures/entity/banner/base.png" {
            banner_cloth_png = read_zip_entry_capped(&mut entry, 2_097_152);
        } else {
            let skull_kind = match name.as_str() {
                "assets/minecraft/textures/entity/skeleton/skeleton.png" => Some("skeleton"),
                "assets/minecraft/textures/entity/skeleton/wither_skeleton.png" => {
                    Some("wither_skeleton")
                }
                "assets/minecraft/textures/entity/zombie/zombie.png" => Some("zombie"),
                "assets/minecraft/textures/entity/creeper/creeper.png" => Some("creeper"),
                "assets/minecraft/textures/entity/piglin/piglin.png" => Some("piglin"),
                "assets/minecraft/textures/entity/enderdragon/dragon.png" => Some("dragon"),
                "assets/minecraft/textures/entity/player/wide/steve.png"
                | "assets/minecraft/textures/entity/steve.png" => Some("player"),
                _ => None,
            };
            if let Some(sk) = skull_kind
                && let Some(bytes) = read_zip_entry_capped(&mut entry, 4_194_304)
            {
                skull_pngs.insert(sk, bytes);
            }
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

    fn alloc_tile_dedup(
        base_tiles: &mut Vec<[u8; 1024]>,
        existing: &mut HashMap<[u8; 1024], u16>,
        tile: [u8; 1024],
    ) -> u16 {
        if let Some(&idx) = existing.get(&tile) {
            return idx;
        }
        let idx = base_tiles.len().min(u16::MAX as usize) as u16;
        if (idx as usize) == base_tiles.len() {
            base_tiles.push(tile);
            existing.insert(tile, idx);
        }
        idx
    }

    let mut tex_stem_to_tile: HashMap<String, u16> = HashMap::with_capacity(raw_block_tex.len());
    let mut hd_block_imgs: HashMap<String, RgbaImage> = HashMap::new();
    let mut entity_tiles: HashMap<String, u16> = HashMap::new();

    {
        let mut alloc_tile = |tile: [u8; 1024]| -> u16 {
            alloc_tile_dedup(base_tiles, &mut existing_tile_by_pixels, tile)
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
        let mut sorted_stems: Vec<&String> = raw_block_tex.keys().collect();
        sorted_stems.sort();

        for stem in sorted_stems {
            let Some(bytes) = raw_block_tex.get(stem) else {
                continue;
            };
            let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
                continue;
            };
            let decoded_rgba = dyn_im.to_rgba8();
            let (dw, dh) = decoded_rgba.dimensions();
            if dw >= 32 && dw == dh {
                hd_block_imgs.insert(format!("minecraft:block/{}", stem), decoded_rgba.clone());
            }
            let mut rgba = resample_tile_rgba(&decoded_rgba, 16);

            if stem == "grass_block_top" {
                // Keep untinted grayscale-white copy for `grass_block_snow.json` (used by snowy grass/podzol/mycelium)!
                let untinted_t = alloc_tile(vec_to_tile1024(&rgba));
                entity_tiles.insert("grass_block_top_untinted".to_string(), untinted_t);
            }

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

        // Extract Entity Chest textures (`normal`, `normal_left`, `normal_right`, `trapped*`, `ender`, copper*)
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
            let is_left = kind.ends_with("_left");
            let is_right = kind.ends_with("_right");
            let w_px: u32 = if is_left || is_right { 15 } else { 14 };

            // Outer top of lid (`top_box2` at x=14+w_px, y=0; `top_box1` at x=14 is the dark inner lid underside!)
            let top_t = alloc_tile(crop_resize_16(
                &img,
                (14 + w_px) * sx,
                0,
                w_px * sx,
                14 * sy,
            ));
            // Mojang ChestModel stores FRONT (latch side & trapped red lock outline) at `x=28+w..28+2w`,
            // BACK at `x=14..14+w`, and BOTH lid (y=14..19) & base (y=33..43) vertically inverted!
            // Flipping lid & base vertically aligns the dark crease & trapped red halo directly under the 3D latch.
            let mut front_im = RgbaImage::new(16, 16);
            blit_region_flip_v(
                &mut front_im,
                &img,
                (28 + w_px) * sx,
                14 * sy,
                w_px * sx,
                5 * sy,
                0,
                0,
                16,
                6,
            );
            blit_region_flip_v(
                &mut front_im,
                &img,
                (28 + w_px) * sx,
                33 * sy,
                w_px * sx,
                10 * sy,
                0,
                6,
                16,
                10,
            );
            let front_t = alloc_tile(vec_to_tile1024(&front_im.into_raw()));
            // Back: top 5px lid_back (14,14..14+w,19) + bottom 10px base_back (14,33..14+w,43), flipped upright
            let mut back_im = RgbaImage::new(16, 16);
            blit_region_flip_v(
                &mut back_im,
                &img,
                14 * sx,
                14 * sy,
                w_px * sx,
                5 * sy,
                0,
                0,
                16,
                6,
            );
            blit_region_flip_v(
                &mut back_im,
                &img,
                14 * sx,
                33 * sy,
                w_px * sx,
                10 * sy,
                0,
                6,
                16,
                10,
            );
            let back_t = alloc_tile(vec_to_tile1024(&back_im.into_raw()));
            // Outer side: on `*_left` x=0..14 is transparent seam and opaque outer side is at x=14+w=29;
            // on `single` & `*_right` opaque outer side is at x=0..14! Flip vertically to stay upright.
            let side_x = if is_left { (14 + w_px) * sx } else { 0 };
            let mut side_im = RgbaImage::new(16, 16);
            blit_region_flip_v(
                &mut side_im,
                &img,
                side_x,
                14 * sy,
                14 * sx,
                5 * sy,
                0,
                0,
                16,
                6,
            );
            blit_region_flip_v(
                &mut side_im,
                &img,
                side_x,
                33 * sy,
                14 * sx,
                10 * sy,
                0,
                6,
                16,
                10,
            );
            let side_t = alloc_tile(vec_to_tile1024(&side_im.into_raw()));
            // Latch: 1x4 opaque half-latch on `*_left`/`*_right`, 2x4 on `single` (flip vertically so bright highlight is on top!)
            let latch_w = if is_left || is_right { sx } else { 2 * sx };
            let latch_t = alloc_tile(crop_flip_v_resize_16(&img, sx, sy, latch_w, 4 * sy));
            entity_tiles.insert(format!("chest_{}_top", kind), top_t);
            entity_tiles.insert(format!("chest_{}_front", kind), front_t);
            entity_tiles.insert(format!("chest_{}_back", kind), back_t);
            entity_tiles.insert(format!("chest_{}_side", kind), side_t);
            entity_tiles.insert(format!("chest_{}_latch", kind), latch_t);
        }

        // Extract Entity Bed textures (MC 1.20.1–1.21.11 all 16 colors: head_top, foot_top, sides, ends, leg)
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
            let bed_leg = alloc_tile(crop_resize_16(&img, 50 * sx, 3 * sy, 3 * sx, 3 * sy));
            // Upright horizontal bed sides: rows 0..6 = head side (top=pillow/blanket, bottom=2px oak wood, x=0..8=north pillow),
            // rows 6..12 = foot side (top=blanket, bottom=2px oak wood).
            let hs_crop = image::imageops::crop_imm(&img, 0, 6 * sy, 6 * sx, 16 * sy).to_image();
            let hs_upright = bed_side_to_upright(&hs_crop);
            let fs_crop = image::imageops::crop_imm(&img, 0, 28 * sy, 6 * sx, 16 * sy).to_image();
            let fs_upright = bed_side_to_upright(&fs_crop);
            let mut sides_im = RgbaImage::new(16, 16);
            blit_region(
                &mut sides_im,
                &hs_upright,
                0,
                0,
                hs_upright.width(),
                hs_upright.height(),
                0,
                0,
                16,
                6,
            );
            blit_region(
                &mut sides_im,
                &fs_upright,
                0,
                0,
                fs_upright.width(),
                fs_upright.height(),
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
            // Upright ends: flip vertically so top 4px is headboard/blanket and bottom 2px is oak wood base!
            let head_end_up = image::imageops::flip_vertical(
                &image::imageops::crop_imm(&img, 6 * sx, 0, 16 * sx, 6 * sy).to_image(),
            );
            let foot_end_up = image::imageops::flip_vertical(
                &image::imageops::crop_imm(&img, 22 * sx, 22 * sy, 16 * sx, 6 * sy).to_image(),
            );
            let mut ends_im = RgbaImage::new(16, 16);
            blit_region(
                &mut ends_im,
                &head_end_up,
                0,
                0,
                head_end_up.width(),
                head_end_up.height(),
                0,
                0,
                16,
                6,
            );
            blit_region(
                &mut ends_im,
                &foot_end_up,
                0,
                0,
                foot_end_up.width(),
                foot_end_up.height(),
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
            entity_tiles.entry("bed_leg".to_string()).or_insert(bed_leg);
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

        // Extract Entity Bell Body textures (`entity/bell/bell_body.png`, 32x32)
        if let Some(ref bytes) = bell_body_png
            && let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes)
        {
            let img = dyn_im.to_rgba8();
            let (iw, ih) = img.dimensions();
            if iw >= 32 && ih >= 32 {
                let sx = iw / 32;
                let sy = ih / 32;
                let body_top = alloc_tile(crop_resize_16(&img, 6 * sx, 0, 6 * sx, 6 * sy));
                let body_side = alloc_tile(crop_resize_16(&img, 0, 6 * sy, 6 * sx, 7 * sy));
                let rim_top = alloc_tile(crop_resize_16(&img, 8 * sx, 13 * sy, 8 * sx, 8 * sy));
                let rim_bot = alloc_tile(crop_resize_16(&img, 16 * sx, 13 * sy, 8 * sx, 8 * sy));
                let rim_side = alloc_tile(crop_resize_16(&img, 0, 21 * sy, 8 * sx, 2 * sy));
                entity_tiles.insert("bell_body_top".to_string(), body_top);
                entity_tiles.insert("bell_body_side".to_string(), body_side);
                entity_tiles.insert("bell_rim_top".to_string(), rim_top);
                entity_tiles.insert("bell_rim_bot".to_string(), rim_bot);
                entity_tiles.insert("bell_rim_side".to_string(), rim_side);
            }
        }

        // Extract Entity Shulker Box textures (`entity/shulker/shulker{,_<color>}.png`, 64x64)
        let mut shulker_keys: Vec<&String> = shulker_pngs.keys().collect();
        shulker_keys.sort();
        for stem in shulker_keys {
            let Some(bytes) = shulker_pngs.get(stem) else {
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
            let color_key = stem.strip_prefix("shulker_").unwrap_or("default");
            let top_t = alloc_tile(crop_resize_16(&img, 16 * sx, 0, 16 * sx, 16 * sy));
            let bot_t = alloc_tile(crop_resize_16(&img, 32 * sx, 28 * sy, 16 * sx, 16 * sy));
            // Closed shulker side composites base lower half (y=44..52 -> dy=8..16) + lid upper/teeth (y=16..28 -> dy=0..12)
            let mut side_im = RgbaImage::new(16, 16);
            blit_region(&mut side_im, &img, 0, 44 * sy, 16 * sx, 8 * sy, 0, 8, 16, 8);
            blit_region_alpha_over(
                &mut side_im,
                &img,
                0,
                16 * sy,
                16 * sx,
                12 * sy,
                0,
                0,
                16,
                12,
            );
            let side_t = alloc_tile(vec_to_tile1024(&side_im.into_raw()));
            entity_tiles.insert(format!("shulker_{}_top", color_key), top_t);
            entity_tiles.insert(format!("shulker_{}_side", color_key), side_t);
            entity_tiles.insert(format!("shulker_{}_bottom", color_key), bot_t);
        }

        // Extract Entity Banner wood pole/bar (`banner_base.png`) & tinted 16-color woven cloth (`banner/base.png`)
        if let Some(ref bytes) = banner_base_png
            && let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes)
        {
            let img = dyn_im.to_rgba8();
            let (iw, ih) = img.dimensions();
            if iw >= 64 && ih >= 64 {
                let sx = iw / 64;
                let sy = ih / 64;
                let pole_t = alloc_tile(crop_resize_16(&img, 44 * sx, 2 * sy, 2 * sx, 40 * sy));
                let bar_t = alloc_tile(crop_resize_16(&img, 2 * sx, 44 * sy, 20 * sx, 2 * sy));
                entity_tiles.insert("banner_pole".to_string(), pole_t);
                entity_tiles.insert("banner_bar".to_string(), bar_t);
            }
        }
        if let Some(bytes) = banner_cloth_png.as_ref().or(banner_base_png.as_ref())
            && let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes)
        {
            let img = dyn_im.to_rgba8();
            let (iw, ih) = img.dimensions();
            if iw >= 64 && ih >= 64 {
                let sx = iw / 64;
                let sy = ih / 64;
                let base_cloth = crop_resize_16(&img, sx, sy, 20 * sx, 40 * sy);
                for (cname, dye_rgb) in BANNER_DYE_COLORS {
                    let mut tinted = base_cloth.to_vec();
                    apply_tint_rgba(&mut tinted, dye_rgb);
                    let ct = alloc_tile(vec_to_tile1024(&tinted));
                    entity_tiles.insert(format!("banner_cloth_{}", cname), ct);
                }
            }
        }

        // Extract Entity Mob Skull / Head textures (skeleton, wither_skeleton, zombie, creeper, piglin, dragon, player)
        for kind in [
            "skeleton",
            "wither_skeleton",
            "zombie",
            "creeper",
            "piglin",
            "dragon",
            "player",
        ] {
            let Some(bytes) = skull_pngs.get(kind) else {
                continue;
            };
            let Ok(dyn_im) = crate::io_guard::decode_image_texture(bytes) else {
                continue;
            };
            let img = dyn_im.to_rgba8();
            let (iw, ih) = img.dimensions();
            if kind == "dragon" {
                if iw < 256 || ih < 256 {
                    continue;
                }
                let sx = iw / 256;
                let sy = ih / 256;
                let faces: [(&str, u32, u32, u32, u32); 11] = [
                    ("top", 128, 30, 16, 16),
                    ("bottom", 144, 30, 16, 16),
                    ("right", 112, 46, 16, 16),
                    ("front", 128, 46, 16, 16),
                    ("left", 144, 46, 16, 16),
                    ("back", 160, 46, 16, 16),
                    ("snout_top", 192, 44, 12, 16),
                    ("snout_side", 176, 60, 16, 4),
                    ("snout_front", 192, 60, 12, 4),
                    ("jaw_side", 176, 81, 16, 4),
                    ("horn", 0, 6, 6, 4),
                ];
                for (fname, rx, ry, rw, rh) in faces {
                    let t = alloc_tile(crop_resize_16(&img, rx * sx, ry * sy, rw * sx, rh * sy));
                    entity_tiles.insert(format!("skull_dragon_{}", fname), t);
                }
            } else if kind == "piglin" {
                if iw < 64 || ih < 64 {
                    continue;
                }
                let sx = iw / 64;
                let sy = ih / 64;
                let faces: [(&str, u32, u32, u32, u32); 8] = [
                    ("top", 8, 0, 10, 8),
                    ("bottom", 18, 0, 10, 8),
                    ("right", 0, 8, 8, 8),
                    ("front", 8, 8, 10, 8),
                    ("left", 18, 8, 8, 8),
                    ("back", 26, 8, 10, 8),
                    ("snout", 32, 2, 4, 4),
                    ("ear", 43, 10, 4, 5),
                ];
                for (fname, rx, ry, rw, rh) in faces {
                    let t = alloc_tile(crop_resize_16(&img, rx * sx, ry * sy, rw * sx, rh * sy));
                    entity_tiles.insert(format!("skull_piglin_{}", fname), t);
                }
            } else {
                if iw < 64 || ih < 32 {
                    continue;
                }
                let sx = iw / 64;
                let sy = if ih >= 64 { ih / 64 } else { ih / 32 };
                let faces: [(&str, u32, u32, u32, u32); 6] = [
                    ("top", 8, 0, 8, 8),
                    ("bottom", 16, 0, 8, 8),
                    ("right", 0, 8, 8, 8),
                    ("front", 8, 8, 8, 8),
                    ("left", 16, 8, 8, 8),
                    ("back", 24, 8, 8, 8),
                ];
                for (fname, rx, ry, rw, rh) in faces {
                    let t = alloc_tile(crop_resize_16(&img, rx * sx, ry * sy, rw * sx, rh * sy));
                    entity_tiles.insert(format!("skull_{}_{}", kind, fname), t);
                }
            }
        }
    }

    // Precompute per-tile alpha classification & average RGB (extended dynamically if HD sub-UV tiles are allocated)
    let mut tile_alpha_info: Vec<(bool, bool)> =
        base_tiles.iter().map(analyze_tile_alpha).collect();
    let mut tile_avg_rgbs: Vec<[u8; 3]> = base_tiles.iter().map(|t| avg_opaque_rgb(t)).collect();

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
                    let Some(&raw_base_tidx) = tex_stem_to_tile.get(&rf.tex_key) else {
                        continue;
                    };
                    // `grass_block_snow.json` (used by snowy grass_block/podzol/mycelium) references
                    // `grass_block_top` with NO `tintindex` -> swap to untinted snowy grayscale copy!
                    let base_tidx = if !rf.tint
                        && rf.tex_key == "minecraft:block/grass_block_top"
                        && let Some(&untinted) = entity_tiles.get("grass_block_top_untinted")
                    {
                        untinted
                    } else {
                        raw_base_tidx
                    };
                    let (tidx, face_uv) = if let Some(hd_im) = hd_block_imgs.get(&rf.tex_key)
                        && let Some((sub_tile, new_uv)) = crop_hd_vanilla_sub_uv(hd_im, rf.uv)
                    {
                        let prev_len = base_tiles.len();
                        let st =
                            alloc_tile_dedup(base_tiles, &mut existing_tile_by_pixels, sub_tile);
                        if base_tiles.len() > prev_len {
                            tile_alpha_info.push(analyze_tile_alpha(&sub_tile));
                            tile_avg_rgbs.push(avg_opaque_rgb(&sub_tile));
                        }
                        (st, new_uv)
                    } else {
                        (base_tidx, rf.uv)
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
                        uv: face_uv,
                        uv_rot: rf.uv_rot,
                        tint: rf.tint && allow_biome_tint,
                        cullface: rf.cullface.unwrap_or(255),
                        translucent: t_semi,
                    });
                    any_f = true;
                }
                if any_f {
                    // Close hollow inner seam on MC 26.3 JSON bed models so isolated head/foot halves
                    // (e.g. Debug World) stay visually solid from all angles while paired beds stay flush.
                    if blk.ends_with("_bed")
                        && (el.from[1] - 3.0 / 16.0).abs() < 0.01
                        && (el.to[1] - 9.0 / 16.0).abs() < 0.01
                    {
                        if cfaces[FACE_SOUTH].is_none()
                            && let Some(ef) = cfaces[FACE_EAST]
                        {
                            // Head mattress: reuse blanket half of east side (u=0..0.5)
                            cfaces[FACE_SOUTH] = Some(CompiledFace {
                                tile: ef.tile,
                                uv: [0.0, ef.uv[1], 0.5, ef.uv[3]],
                                uv_rot: 0,
                                tint: ef.tint,
                                cullface: 255,
                                translucent: ef.translucent,
                            });
                        } else if cfaces[FACE_NORTH].is_none()
                            && let Some(sf) = cfaces[FACE_SOUTH]
                        {
                            // Foot mattress: reuse foot end face
                            cfaces[FACE_NORTH] = Some(CompiledFace {
                                cullface: 255,
                                ..sf
                            });
                        }
                    }
                    let mut el_to = el.to;
                    // On MC 26.3 JSON standing sign posts (`[7.333, 0, 7.333]..[8.667, 9.333, 8.667]`),
                    // tuck the open top 0.3px into the solid sign board (`9.333..17.333`) so rotated posts
                    // never expose a hairline sky crack at the post-to-board seam.
                    if blk.ends_with("_sign")
                        && !blk.ends_with("_wall_sign")
                        && !blk.ends_with("_hanging_sign")
                        && cfaces[FACE_UP].is_none()
                        && el.from[1] <= 0.01
                        && (el.to[1] - 9.33333 / 16.0).abs() < 0.02
                    {
                        el_to[1] = 9.65 / 16.0;
                    }
                    c_elems.push(CompiledElement {
                        from: el.from,
                        to: el_to,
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

/// Curated list of authentic vanilla `.png.mcmeta` animated block texture strips to extract at runtime
/// from the user's local `client.jar` (campfires, sculk sensors, fire, portals, fluids, lanterns, saw).
const VANILLA_MCMETA_ANIM_STEMS: &[&str] = &[
    "campfire_fire",
    "campfire_log_lit",
    "soul_campfire_fire",
    "soul_campfire_log_lit",
    "sculk_sensor_tendril_active",
    "sculk_sensor_tendril_inactive",
    "fire_0",
    "fire_1",
    "soul_fire_0",
    "soul_fire_1",
    "nether_portal",
    "water_still",
    "water_flow",
    "lava_still",
    "lava_flow",
    "prismarine",
    "sea_lantern",
    "magma",
    "stonecutter_saw",
    "respawn_anchor_top",
    "sculk",
    "sculk_catalyst_side_bloom",
    "sculk_catalyst_top_bloom",
    "sculk_shrieker_inner_top",
    "sculk_shrieker_can_summon_inner_top",
    "sculk_vein",
    "lantern",
    "soul_lantern",
    "copper_lantern",
    "exposed_copper_lantern",
    "weathered_copper_lantern",
    "oxidized_copper_lantern",
];

/// Extract authentic 20 TPS `.png.mcmeta` animated tiles directly from the user's local `client.jar`
/// (zero Mojang pixel bytes persisted in Git), bound to the active atlas slot indices in `tex_stem_to_tile`.
pub fn extract_vanilla_jar_animations(
    jar_bytes: &[u8],
    tex_stem_to_tile: &HashMap<String, u16>,
    vanilla_block_tiles: &HashMap<String, (u16, u16, u16, [u8; 3])>,
) -> Vec<crate::anim_tex::AnimatedTile> {
    let Ok(mut zf) = ZipArchive::new(Cursor::new(jar_bytes)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut claimed: HashSet<u16> = HashSet::new();

    for &stem in VANILLA_MCMETA_ANIM_STEMS {
        let mut target_tiles: Vec<u16> = Vec::new();
        if let Some(&t) = tex_stem_to_tile.get(&format!("minecraft:block/{}", stem)) {
            target_tiles.push(t);
        }
        // Also bind Pass-1 `atlas_meta.json` slots for water/lava/prismarine/sea_lantern/magma/nether_portal
        match stem {
            "water_still" => {
                if let Some(&(top, _, _, _)) = vanilla_block_tiles.get("water") {
                    target_tiles.push(top);
                }
            }
            "water_flow" => {
                if let Some(&(_, side, _, _)) = vanilla_block_tiles.get("water") {
                    target_tiles.push(side);
                }
            }
            "lava_still" => {
                if let Some(&(top, _, _, _)) = vanilla_block_tiles.get("lava") {
                    target_tiles.push(top);
                }
            }
            "lava_flow" => {
                if let Some(&(_, side, _, _)) = vanilla_block_tiles.get("lava") {
                    target_tiles.push(side);
                }
            }
            "prismarine" => {
                if let Some(&(top, _, _, _)) = vanilla_block_tiles.get("prismarine") {
                    target_tiles.push(top);
                }
            }
            "sea_lantern" => {
                if let Some(&(top, _, _, _)) = vanilla_block_tiles.get("sea_lantern") {
                    target_tiles.push(top);
                }
            }
            "magma" => {
                if let Some(&(top, _, _, _)) = vanilla_block_tiles.get("magma_block") {
                    target_tiles.push(top);
                }
            }
            "nether_portal" => {
                if let Some(&(_, side, _, _)) = vanilla_block_tiles.get("nether_portal") {
                    target_tiles.push(side);
                }
            }
            _ => {}
        }
        target_tiles.retain(|t| !claimed.contains(t));
        if target_tiles.is_empty() {
            continue;
        }
        let png_path = format!("assets/minecraft/textures/block/{}.png", stem);
        let mcmeta_path = format!("{}.mcmeta", png_path);
        let png_bytes = match zf.by_name(&png_path) {
            Ok(e) => read_zip_entry_capped(e, 4_194_304),
            Err(_) => None,
        };
        let Some(png_bytes) = png_bytes else {
            continue;
        };
        let mcmeta_bytes = match zf.by_name(&mcmeta_path) {
            Ok(e) => read_zip_entry_capped(e, 65_536),
            Err(_) => None,
        };
        let Some(mut parsed) = crate::anim_tex::parse_mcmeta_strip(
            &png_bytes,
            mcmeta_bytes.as_deref(),
            16,
            &format!("minecraft:{}", stem),
        ) else {
            continue;
        };
        if matches!(stem, "water_still" | "water_flow") {
            for f in &mut parsed.frames_rgba {
                if is_nearly_grayscale(f) {
                    apply_tint_rgba(f, [63, 118, 228]);
                }
            }
        }
        let total_ticks: u32 = parsed.schedule.iter().map(|s| s.duration_ticks).sum();
        for tidx in target_tiles {
            if claimed.insert(tidx) {
                out.push(crate::anim_tex::AnimatedTile {
                    tile_idx: tidx,
                    name: parsed.name.clone(),
                    tile_px: parsed.src_tile_px,
                    interpolate: parsed.interpolate,
                    total_ticks,
                    schedule: parsed.schedule.clone(),
                    frames_rgba: parsed.frames_rgba.clone(),
                });
            }
        }
    }
    out
}
