use super::entities::*;
use super::*;
use crate::mod_models::vanilla_orientation_default;

/// --------------------------------------------------------------------------
/// P2.3: Native Sponge v3 `.schem` Partial-Region Exporter (WorldEdit / Litematica / FAWE!)
/// --------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize)]
pub struct SchemExportResult {
    pub filename: String,
    pub path: String,
    pub mc_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub litematic_version: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_version: Option<i32>,
    pub size_kb: f64,
    pub dimensions: [i32; 3],
    pub offset: [i32; 3],
    pub unique_states: usize,
    pub non_air_blocks: usize,
    pub block_entities: usize,
    pub display_entities: usize,
    pub vanilla_entities: usize,
    /// Legacy `.schematic` only: blocks with no MC 1.12.2 equivalent, written as air.
    #[serde(skip_serializing_if = "is_zero")]
    pub unmapped_blocks: usize,
    /// Non-fatal fidelity notes (dropped entities, out-of-range heights, unmapped blocks, ...).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    pub elapsed_sec: f64,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Warning when the exported `y0..=y1` range does not fit in `ver`'s build height.
fn y_range_warning(ver: McVersion, y0: i32, y1: i32) -> Option<String> {
    let (lo, hi) = ver.y_range();
    (y0 < lo || y1 > hi).then(|| {
        format!(
            "build spans y {}..{} but MC {} only holds y {}..{}; blocks outside will be cut off when pasted",
            y0,
            y1,
            ver.as_str(),
            lo,
            hi
        )
    })
}

/// Display entities only exist since MC 1.19.4: older targets drop them (with a warning).
fn drop_unsupported_display<'a>(
    ver: McVersion,
    de: Vec<&'a crate::world::DisplayEntity>,
    warnings: &mut Vec<String>,
) -> Vec<&'a crate::world::DisplayEntity> {
    if ver.supports_display_entities() || de.is_empty() {
        return de;
    }
    warnings.push(format!(
        "{} display entities dropped: MC {} has no block/item/text display entities (added in 1.19.4)",
        de.len(),
        ver.as_str()
    ));
    Vec::new()
}

pub fn export_schem_v3(
    world: &World,
    bounds_opt: Option<[i32; 6]>,
    exports_dir: &Path,
    name_override: Option<&str>,
    ver_override: Option<McVersion>,
) -> Result<SchemExportResult, String> {
    crate::lock_order::assert_no_world_lock_for_io("export_schem_v3");
    let t0 = Instant::now();
    let ver = ver_override.unwrap_or(world.mc_version);
    if let Some(msg) = ver.export_refusal("schem") {
        return Err(msg);
    }
    let [x0, y0, z0, x1, y1, z1] = resolve_export_bounds(world, bounds_opt)?;
    let mut warnings: Vec<String> = y_range_warning(ver, y0, y1).into_iter().collect();

    let sw = x1 - x0 + 1;
    let sh = y1 - y0 + 1;
    let sd = z1 - z0 + 1;
    if sw <= 0 || sh <= 0 || sd <= 0 {
        return Err("Invalid schematic bounds".into());
    }
    if sw > 32767 || sh > 32767 || sd > 32767 {
        return Err("Schematic dimension exceeds Sponge v3 i16 limit (32767)".into());
    }
    let vol = (sw as usize) * (sh as usize) * (sd as usize);
    if vol > 64_000_000 {
        return Err(format!(
            "Schematic volume too large ({} voxels; max 64M). Specify a tighter crop box.",
            vol
        ));
    }

    let mut pal_map: HashMap<String, i32> = HashMap::new();
    let mut pal_specs: Vec<(String, i32)> = Vec::new();
    let mut varint_bytes: Vec<u8> = Vec::with_capacity(vol);
    let mut block_entities: Vec<(i32, i32, i32, String)> = Vec::new();
    let mut non_air_blocks = 0usize;

    // Sponge v3 voxel order: Y outer, Z middle, X inner!
    for ly in 0..sh {
        let wy = y0 + ly;
        for lz in 0..sd {
            let wz = z0 + lz;
            for lx in 0..sw {
                let wx = x0 + lx;
                let gid = world.get_id(wx, wy, wz);
                let (spec, base) = if gid == 0 {
                    ("minecraft:air".to_string(), "air".to_string())
                } else {
                    non_air_blocks += 1;
                    let (raw_spec, base) = world
                        .palette
                        .normalize_spec_for(&world.palette.vis(gid).full_spec, ver);
                    (strip_internal_props(&raw_spec), base)
                };
                if gid != 0
                    && let Some(be_id) = block_entity_id_for_block(
                        &spec,
                        &base,
                        world.block_entities.get(&(wx, wy, wz)),
                    )
                {
                    block_entities.push((lx, ly, lz, be_id));
                }
                let pid = *pal_map.entry(spec.clone()).or_insert_with(|| {
                    let idx = pal_specs.len() as i32;
                    pal_specs.push((spec, idx));
                    idx
                });
                let mut v = pid as u32;
                while v >= 0x80 {
                    varint_bytes.push(((v & 0x7F) | 0x80) as u8);
                    v >>= 7;
                }
                varint_bytes.push(v as u8);
            }
        }
    }

    let raw_name = name_override.unwrap_or(&world.name).trim();
    let safe_name: String = raw_name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let safe_name = if safe_name.is_empty() {
        "Ouranix_Build".to_string()
    } else {
        safe_name
    };
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let mut b = NbtBuf::new();
    b.start_compound("");
    b.start_compound("Schematic");
    b.int("Version", 3);
    b.int("DataVersion", ver.data_version());
    b.short("Width", sw as i16);
    b.short("Height", sh as i16);
    b.short("Length", sd as i16);
    b.int_array("Offset", &[x0, y0, z0]);

    b.start_compound("Metadata");
    b.string("Name", &safe_name);
    b.string("Author", &format!("Ouranix v{}", env!("CARGO_PKG_VERSION")));
    b.long("Date", now_ms);
    b.end_compound();

    b.start_compound("Blocks");
    b.start_compound("Palette");
    for (spec, idx) in &pal_specs {
        b.int(spec, *idx);
    }
    b.end_compound(); // Palette
    b.byte_array("Data", &varint_bytes);
    b.start_list("BlockEntities", 10, block_entities.len() as i32);
    for (lx, ly, lz, be_id) in &block_entities {
        b.string("Id", be_id);
        b.int_array("Pos", &[*lx, *ly, *lz]);
        b.start_compound("Data");
        write_custom_be_fields(
            &mut b,
            be_id,
            world.block_entities.get(&(x0 + *lx, y0 + *ly, z0 + *lz)),
            ver,
        );
        b.end_compound();
        b.end_compound();
    }
    b.end_compound(); // Blocks

    // Sponge v3 Entities (Display Entities + Vanilla Decorative Entities within bounds!)
    let in_bounds_de: Vec<&crate::world::DisplayEntity> = world
        .display_entities
        .iter()
        .filter(|de| {
            de.pos[0] >= x0 as f64 - 0.5
                && de.pos[0] <= x1 as f64 + 1.5
                && de.pos[1] >= y0 as f64 - 0.5
                && de.pos[1] <= y1 as f64 + 1.5
                && de.pos[2] >= z0 as f64 - 0.5
                && de.pos[2] <= z1 as f64 + 1.5
        })
        .collect();
    let in_bounds_de = drop_unsupported_display(ver, in_bounds_de, &mut warnings);
    let in_bounds_ve: Vec<&crate::world::VanillaEntity> = world
        .vanilla_entities
        .iter()
        .filter(|ve| {
            ve.pos[0] >= x0 as f64 - 0.5
                && ve.pos[0] <= x1 as f64 + 1.5
                && ve.pos[1] >= y0 as f64 - 0.5
                && ve.pos[1] <= y1 as f64 + 1.5
                && ve.pos[2] >= z0 as f64 - 0.5
                && ve.pos[2] <= z1 as f64 + 1.5
        })
        .collect();
    if !in_bounds_de.is_empty() || !in_bounds_ve.is_empty() {
        b.start_list(
            "Entities",
            10,
            (in_bounds_de.len() + in_bounds_ve.len()) as i32,
        );
        for de in &in_bounds_de {
            let rel = [
                de.pos[0] - x0 as f64,
                de.pos[1] - y0 as f64,
                de.pos[2] - z0 as f64,
            ];
            b.string("Id", display_entity_mc_id(&de.kind));
            b.start_list("Pos", 6, 3);
            b.write_f64_raw(rel[0]);
            b.write_f64_raw(rel[1]);
            b.write_f64_raw(rel[2]);
            b.start_compound("Data");
            write_display_entity_fields(&mut b, de, rel, false, ver, &world.palette);
            b.end_compound();
            b.end_compound();
        }
        for ve in &in_bounds_ve {
            let rel = [
                ve.pos[0] - x0 as f64,
                ve.pos[1] - y0 as f64,
                ve.pos[2] - z0 as f64,
            ];
            b.string("Id", vanilla_entity_mc_id(&ve.kind));
            b.start_list("Pos", 6, 3);
            b.write_f64_raw(rel[0]);
            b.write_f64_raw(rel[1]);
            b.write_f64_raw(rel[2]);
            b.start_compound("Data");
            write_vanilla_entity_fields(&mut b, ve, rel, [x0, y0, z0], false, ver);
            b.end_compound();
            b.end_compound();
        }
    }

    b.end_compound(); // Schematic
    b.end_compound(); // root

    fs::create_dir_all(exports_dir).map_err(|e| e.to_string())?;
    let filename = format!("{}.schem", safe_name);
    let out_path = exports_dir.join(&filename);
    let f = File::create(&out_path).map_err(|e| e.to_string())?;
    let mut gz = GzEncoder::new(f, Compression::default());
    gz.write_all(&b.0).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())?;

    let sz_kb = fs::metadata(&out_path)
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);
    Ok(SchemExportResult {
        filename,
        path: out_path.to_string_lossy().to_string(),
        mc_version: ver.as_str().to_string(),
        litematic_version: None,
        data_version: Some(ver.data_version()),
        size_kb: (sz_kb * 100.0).round() / 100.0,
        dimensions: [sw, sh, sd],
        offset: [x0, y0, z0],
        unique_states: pal_specs.len(),
        non_air_blocks,
        block_entities: block_entities.len(),
        display_entities: in_bounds_de.len(),
        vanilla_entities: in_bounds_ve.len(),
        unmapped_blocks: 0,
        warnings,
        elapsed_sec: (t0.elapsed().as_secs_f64() * 100.0).round() / 100.0,
    })
}

pub(super) fn sanitize_export_name(world: &World, name_override: Option<&str>) -> String {
    let raw_name = name_override.unwrap_or(&world.name).trim();
    let safe_name: String = raw_name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe_name.is_empty() {
        "Ouranix_Build".to_string()
    } else {
        safe_name
    }
}

pub(super) fn resolve_export_bounds(
    world: &World,
    bounds_opt: Option<[i32; 6]>,
) -> Result<[i32; 6], String> {
    match bounds_opt {
        Some(b) => Ok([
            b[0].min(b[3]),
            b[1].min(b[4]),
            b[2].min(b[5]),
            b[0].max(b[3]),
            b[1].max(b[4]),
            b[2].max(b[5]),
        ]),
        None => {
            let mut b = world.occupied_bounds();
            for de in &world.display_entities {
                let dx0 = de.pos[0].floor() as i32;
                let dy0 = de.pos[1].floor() as i32;
                let dz0 = de.pos[2].floor() as i32;
                let dx1 = de.pos[0].ceil() as i32;
                let dy1 = de.pos[1].ceil() as i32;
                let dz1 = de.pos[2].ceil() as i32;
                b = Some(match b {
                    Some([x0, y0, z0, x1, y1, z1]) => [
                        x0.min(dx0),
                        y0.min(dy0),
                        z0.min(dz0),
                        x1.max(dx1),
                        y1.max(dy1),
                        z1.max(dz1),
                    ],
                    None => [dx0, dy0, dz0, dx1, dy1, dz1],
                });
            }
            for ve in &world.vanilla_entities {
                let dx0 = ve.pos[0].floor() as i32;
                let dy0 = ve.pos[1].floor() as i32;
                let dz0 = ve.pos[2].floor() as i32;
                let dx1 = ve.pos[0].ceil() as i32;
                let dy1 = ve.pos[1].ceil() as i32;
                let dz1 = ve.pos[2].ceil() as i32;
                b = Some(match b {
                    Some([x0, y0, z0, x1, y1, z1]) => [
                        x0.min(dx0),
                        y0.min(dy0),
                        z0.min(dz0),
                        x1.max(dx1),
                        y1.max(dy1),
                        z1.max(dz1),
                    ],
                    None => [dx0, dy0, dz0, dx1, dy1, dz1],
                });
            }
            b.ok_or_else(|| "World is empty; nothing to export".to_string())
        }
    }
}

/// --------------------------------------------------------------------------
/// Native Litematica `.litematic` Exporter (Format v6 & v7 / MC 1.20.1, 1.21.1, 1.21.11, 26.3!)
/// --------------------------------------------------------------------------
pub fn export_litematic(
    world: &World,
    bounds_opt: Option<[i32; 6]>,
    exports_dir: &Path,
    name_override: Option<&str>,
    ver_override: Option<McVersion>,
) -> Result<SchemExportResult, String> {
    export_litematic_with_version(
        world,
        bounds_opt,
        exports_dir,
        name_override,
        ver_override,
        None,
    )
}

pub use ouranix_io::codecs::{encode_varints, pack_litematica_block_states};

pub fn export_litematic_with_version(
    world: &World,
    bounds_opt: Option<[i32; 6]>,
    exports_dir: &Path,
    name_override: Option<&str>,
    ver_override: Option<McVersion>,
    litematic_ver_override: Option<i32>,
) -> Result<SchemExportResult, String> {
    crate::lock_order::assert_no_world_lock_for_io("export_litematic_with_version");
    let t0 = Instant::now();
    let ver = ver_override.unwrap_or(world.mc_version);
    if let Some(msg) = ver.export_refusal("litematic") {
        return Err(msg);
    }
    let lit_ver = match litematic_ver_override {
        Some(v @ 5..=7) => v,
        Some(other) => {
            return Err(format!(
                "不支持的 Litematica 投影格式版本 v{}（仅支持 v5 / v6 / v7）",
                other
            ));
        }
        None => ver.default_litematic_version(),
    };
    let [x0, y0, z0, x1, y1, z1] = resolve_export_bounds(world, bounds_opt)?;
    let mut warnings: Vec<String> = y_range_warning(ver, y0, y1).into_iter().collect();
    let sw = x1 - x0 + 1;
    let sh = y1 - y0 + 1;
    let sd = z1 - z0 + 1;
    if sw <= 0 || sh <= 0 || sd <= 0 {
        return Err("Invalid litematic bounds".into());
    }
    let vol = (sw as usize) * (sh as usize) * (sd as usize);
    if vol > 64_000_000 {
        return Err(format!(
            "Litematic volume too large ({} voxels; max 64M). Specify a tighter crop box.",
            vol
        ));
    }

    // Litematica invariant: palette index 0 is ALWAYS minecraft:air!
    let mut pal_map: HashMap<String, u32> = HashMap::new();
    let mut pal_specs: Vec<String> = Vec::new();
    pal_map.insert("minecraft:air".to_string(), 0);
    pal_specs.push("minecraft:air".to_string());

    let mut raw_indices: Vec<u32> = Vec::with_capacity(vol);
    let mut block_entities: Vec<(i32, i32, i32, String)> = Vec::new();
    let mut non_air_blocks = 0usize;

    // Litematica voxel order: Y outer, Z middle, X inner!
    for ly in 0..sh {
        let wy = y0 + ly;
        for lz in 0..sd {
            let wz = z0 + lz;
            for lx in 0..sw {
                let wx = x0 + lx;
                let gid = world.get_id(wx, wy, wz);
                let (spec, base) = if gid == 0 {
                    ("minecraft:air".to_string(), "air".to_string())
                } else {
                    non_air_blocks += 1;
                    let (raw_spec, base) = world
                        .palette
                        .normalize_spec_for(&world.palette.vis(gid).full_spec, ver);
                    (strip_internal_props(&raw_spec), base)
                };
                if gid != 0
                    && let Some(be_id) = block_entity_id_for_block(
                        &spec,
                        &base,
                        world.block_entities.get(&(wx, wy, wz)),
                    )
                {
                    block_entities.push((lx, ly, lz, be_id));
                }
                let pid = *pal_map.entry(spec.clone()).or_insert_with(|| {
                    let idx = pal_specs.len() as u32;
                    pal_specs.push(spec);
                    idx
                });
                raw_indices.push(pid);
            }
        }
    }

    let (_bits, packed_i64) = pack_litematica_block_states(&raw_indices, pal_specs.len());

    let safe_name = sanitize_export_name(world, name_override);
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let mut b = NbtBuf::new();
    b.start_compound("");
    b.int("Version", lit_ver);
    b.int("SubVersion", 1);
    b.int("MinecraftDataVersion", ver.data_version());

    b.start_compound("Metadata");
    b.string("Author", &format!("Ouranix v{}", env!("CARGO_PKG_VERSION")));
    b.string(
        "Description",
        &format!(
            "Exported by Ouranix v{} (Litematica v{}, MC {})",
            env!("CARGO_PKG_VERSION"),
            lit_ver,
            ver.as_str()
        ),
    );
    b.start_compound("EnclosingSize");
    b.int("x", sw);
    b.int("y", sh);
    b.int("z", sd);
    b.end_compound();
    b.string("Name", &safe_name);
    b.int("RegionCount", 1);
    b.long("TimeCreated", now_ms);
    b.long("TimeModified", now_ms);
    b.int("TotalBlocks", non_air_blocks as i32);
    b.int("TotalVolume", vol as i32);
    b.end_compound(); // Metadata

    b.start_compound("Regions");
    b.start_compound(&safe_name);
    b.start_compound("Position");
    b.int("x", 0);
    b.int("y", 0);
    b.int("z", 0);
    b.end_compound();
    b.start_compound("Size");
    b.int("x", sw);
    b.int("y", sh);
    b.int("z", sd);
    b.end_compound();

    b.start_list("BlockStatePalette", 10, pal_specs.len() as i32);
    for spec in &pal_specs {
        write_palette_entry_compound(&mut b, spec);
    }
    b.long_array("BlockStates", &packed_i64);
    let in_bounds_de: Vec<&crate::world::DisplayEntity> = world
        .display_entities
        .iter()
        .filter(|de| {
            de.pos[0] >= x0 as f64 - 0.5
                && de.pos[0] <= x1 as f64 + 1.5
                && de.pos[1] >= y0 as f64 - 0.5
                && de.pos[1] <= y1 as f64 + 1.5
                && de.pos[2] >= z0 as f64 - 0.5
                && de.pos[2] <= z1 as f64 + 1.5
        })
        .collect();
    let in_bounds_de = drop_unsupported_display(ver, in_bounds_de, &mut warnings);
    let in_bounds_ve: Vec<&crate::world::VanillaEntity> = world
        .vanilla_entities
        .iter()
        .filter(|ve| {
            ve.pos[0] >= x0 as f64 - 0.5
                && ve.pos[0] <= x1 as f64 + 1.5
                && ve.pos[1] >= y0 as f64 - 0.5
                && ve.pos[1] <= y1 as f64 + 1.5
                && ve.pos[2] >= z0 as f64 - 0.5
                && ve.pos[2] <= z1 as f64 + 1.5
        })
        .collect();
    b.start_list(
        "Entities",
        10,
        (in_bounds_de.len() + in_bounds_ve.len()) as i32,
    );
    for de in &in_bounds_de {
        let rel = [
            de.pos[0] - x0 as f64,
            de.pos[1] - y0 as f64,
            de.pos[2] - z0 as f64,
        ];
        write_display_entity_fields(&mut b, de, rel, true, ver, &world.palette);
        b.end_compound();
    }
    for ve in &in_bounds_ve {
        let rel = [
            ve.pos[0] - x0 as f64,
            ve.pos[1] - y0 as f64,
            ve.pos[2] - z0 as f64,
        ];
        write_vanilla_entity_fields(&mut b, ve, rel, [x0, y0, z0], true, ver);
        b.end_compound();
    }
    b.start_list("PendingBlockTicks", 10, 0);
    b.start_list("PendingFluidTicks", 10, 0);
    b.start_list("TileEntities", 10, block_entities.len() as i32);
    for (lx, ly, lz, be_id) in &block_entities {
        b.string("id", be_id);
        b.int("x", *lx);
        b.int("y", *ly);
        b.int("z", *lz);
        write_custom_be_fields(
            &mut b,
            be_id,
            world.block_entities.get(&(x0 + *lx, y0 + *ly, z0 + *lz)),
            ver,
        );
        b.end_compound();
    }
    b.end_compound(); // Region
    b.end_compound(); // Regions
    b.end_compound(); // root

    fs::create_dir_all(exports_dir).map_err(|e| e.to_string())?;
    let filename = format!("{}.litematic", safe_name);
    let out_path = exports_dir.join(&filename);
    let f = File::create(&out_path).map_err(|e| e.to_string())?;
    let mut gz = GzEncoder::new(f, Compression::default());
    gz.write_all(&b.0).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())?;

    let sz_kb = fs::metadata(&out_path)
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);
    Ok(SchemExportResult {
        filename,
        path: out_path.to_string_lossy().to_string(),
        mc_version: ver.as_str().to_string(),
        litematic_version: Some(lit_ver),
        data_version: Some(ver.data_version()),
        size_kb: (sz_kb * 100.0).round() / 100.0,
        dimensions: [sw, sh, sd],
        offset: [x0, y0, z0],
        unique_states: pal_specs.len(),
        non_air_blocks,
        block_entities: block_entities.len(),
        display_entities: in_bounds_de.len(),
        vanilla_entities: in_bounds_ve.len(),
        unmapped_blocks: 0,
        warnings,
        elapsed_sec: (t0.elapsed().as_secs_f64() * 100.0).round() / 100.0,
    })
}

/// One `(id, meta)` pair whose `legacy_block_to_modern` output has the block state `props`.
struct LegacyCand {
    id: u8,
    meta: u8,
    props: Vec<(String, String)>,
}

/// Inverse of `import_world::legacy::legacy_block_to_modern`, indexed by modern base name.
/// Built from the importer itself, so every block the importer can read can be written back and the
/// two directions can never drift apart (covered by `legacy_roundtrip_every_id_meta`).
fn legacy_inverse() -> &'static HashMap<String, Vec<LegacyCand>> {
    static INV: std::sync::OnceLock<HashMap<String, Vec<LegacyCand>>> = std::sync::OnceLock::new();
    INV.get_or_init(|| {
        let mut inv: HashMap<String, Vec<LegacyCand>> = HashMap::new();
        for id in 1u16..=255 {
            for meta in 0u8..16 {
                if !legacy_is_canonical(id, meta) {
                    continue;
                }
                let spec = crate::import_world::legacy::legacy_block_to_modern(id, meta);
                // The importer's catch-all for ids it does not know is plain stone: not a real mapping.
                if id != 1 && spec == "minecraft:stone" {
                    continue;
                }
                let (name, props) = parse_spec_props(&spec);
                let base = name.strip_prefix("minecraft:").unwrap_or(name);
                if matches!(base, "air" | "cave_air" | "void_air") {
                    continue;
                }
                inv.entry(base.to_string()).or_default().push(LegacyCand {
                    id: id as u8,
                    meta,
                    props: props
                        .into_iter()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect(),
                });
            }
        }
        inv
    })
}

/// `false` for the pairs the importer tolerates but the game never leaves in a world: flowing water and
/// lava (8, 10: they settle as 9, 11), the unused comparator id (150), and metas outside a block's range.
fn legacy_is_canonical(id: u16, meta: u8) -> bool {
    match id {
        8 | 10 | 150 => false,
        31 => meta != 0, // a dead bush that only holds on grass; 32 is the real one
        50 | 75 | 76 => (1..=5).contains(&meta),
        54 | 61 | 62 | 65 | 68 | 130 | 146 | 177 => (2..=5).contains(&meta),
        90 => (1..=2).contains(&meta),
        144 => (1..=5).contains(&meta),
        _ => true,
    }
}

/// Vanilla block-state default of a property when the spec omits it; `None` = the lowest meta has it.
fn legacy_prop_default(base: &str, key: &str) -> Option<&'static str> {
    vanilla_orientation_default(base, key).or(match key {
        "facing" => Some("north"),
        "half" | "type" => Some("bottom"),
        "axis" => Some("y"),
        "open" => Some("false"),
        "lit" if base.contains("torch") => Some("true"),
        "up" | "down" | "north" | "south" | "east" | "west" if base.contains("mushroom") => {
            Some("true")
        }
        _ => None,
    })
}

/// Convert a modern flattened block spec to MC 1.12.2 `(block id, meta)`. `None` means the block has no
/// 1.12.2 representation (the caller must warn and write air, never stone).
pub(super) fn modern_block_to_legacy(full_spec: &str) -> Option<(u8, u8)> {
    let (raw_name, props) = parse_spec_props(full_spec);
    let base = raw_name.strip_prefix("minecraft:").unwrap_or(raw_name);
    if matches!(base, "air" | "cave_air" | "void_air") {
        return Some((0, 0));
    }
    // 1.20.1 and older spell the tall-grass plant `grass`; the importer reads it as `short_grass`.
    let base = if base == "grass" { "short_grass" } else { base };
    let cands = legacy_inverse().get(base)?;
    let prop = |k: &str| -> Option<&str> {
        props
            .iter()
            .find(|&&(pk, _)| pk == k)
            .map(|&(_, v)| v)
            .or_else(|| legacy_prop_default(base, k))
    };
    // On a floor or a ceiling 1.12.2 only keeps the axis of a lever, and no direction for a button.
    let flat = matches!(prop("face"), Some("floor" | "ceiling"));
    let given = |k: &str| match prop(k) {
        Some("south") if flat && k == "facing" => Some("north"),
        Some("east") if flat && k == "facing" => Some("west"),
        v => v,
    };
    // Best candidate = fewest conflicting properties, then most matching ones, then lowest (id, meta).
    let mut best: Option<(&LegacyCand, usize, usize)> = None;
    for c in cands {
        let (mut ok, mut bad) = (0usize, 0usize);
        for (k, v) in &c.props {
            match given(k) {
                Some(g) if g == v => ok += 1,
                // the surface it hangs from matters more than where it points
                Some(_) => bad += if k == "face" { 2 } else { 1 },
                None => {}
            }
        }
        let better = match best {
            None => true,
            Some((_, bo, bb)) => bad < bb || (bad == bb && ok > bo),
        };
        if better {
            best = Some((c, ok, bad));
        }
    }
    let (c, _, _) = best?;
    // Upper half of a double plant (sunflower, lilac, tall grass, large fern, rose bush, peony).
    if c.id == 175 && given("half") == Some("upper") {
        return Some((175, 8));
    }
    // Leaves from builds must never decay: set the "no decay" bit (4), keep the species bits.
    if base.ends_with("_leaves") {
        return Some((c.id, (c.meta & 3) | 4));
    }
    Some((c.id, c.meta))
}

/// --------------------------------------------------------------------------
/// v0.5.1: Classic MCEdit / WorldEdit `.schematic` Exporter (Alpha Format)
/// Widely compatible with legacy WorldEdit, MCEdit, Amulet, and 1.12 servers!
/// --------------------------------------------------------------------------
/// Always writes the MC 1.12.2 palette: every block is first adapted to 1.12.2 (`McVersion::V1_12_2`
/// substitution chain), then converted to `(id, meta)`. Blocks with no 1.12.2 equivalent are written as air
/// and counted in `unmapped_blocks` / `warnings` (never as stone). Tile entities and entities are not
/// written (signs, chests and banners lose their data).
pub fn export_legacy_schematic(
    world: &World,
    bounds_opt: Option<[i32; 6]>,
    exports_dir: &Path,
    name_override: Option<&str>,
) -> Result<SchemExportResult, String> {
    crate::lock_order::assert_no_world_lock_for_io("export_legacy_schematic");
    let t0 = Instant::now();
    let ver = McVersion::V1_12_2;
    let [x0, y0, z0, x1, y1, z1] = resolve_export_bounds(world, bounds_opt)?;
    let mut warnings: Vec<String> = y_range_warning(ver, y0, y1).into_iter().collect();
    let sw = x1 - x0 + 1;
    let sh = y1 - y0 + 1;
    let sd = z1 - z0 + 1;
    if sw <= 0 || sh <= 0 || sd <= 0 {
        return Err("Invalid schematic bounds".into());
    }
    if sw > 32767 || sh > 32767 || sd > 32767 {
        return Err("Schematic dimension exceeds i16 limit (32767)".into());
    }
    let vol = (sw as usize) * (sh as usize) * (sd as usize);
    if vol > 64_000_000 {
        return Err(format!(
            "Schematic volume too large ({} voxels; max 64M).",
            vol
        ));
    }

    // gid -> (id, meta); `None` = no 1.12.2 equivalent (written as air).
    let mut legacy_cache: HashMap<u16, Option<(u8, u8)>> = HashMap::new();
    let mut unmapped_kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut unmapped_blocks = 0usize;
    let mut blocks_arr = Vec::with_capacity(vol);
    let mut data_arr = Vec::with_capacity(vol);
    let mut non_air_blocks = 0usize;

    // Classic MCEdit order: Y outer, Z middle, X inner!
    for ly in 0..sh {
        let wy = y0 + ly;
        for lz in 0..sd {
            let wz = z0 + lz;
            for lx in 0..sw {
                let wx = x0 + lx;
                let gid = world.get_id(wx, wy, wz);
                if gid == 0 {
                    blocks_arr.push(0);
                    data_arr.push(0);
                    continue;
                }
                let mapped = *legacy_cache.entry(gid).or_insert_with(|| {
                    let raw = &world.palette.vis(gid).full_spec;
                    let (spec, _) = world.palette.normalize_spec_for(raw, ver);
                    let was_air = matches!(
                        raw.split('[').next().unwrap_or(raw),
                        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
                    );
                    // a real block that adapts to air has no 1.12.2 equivalent
                    if spec == "minecraft:air" && !was_air {
                        return None;
                    }
                    modern_block_to_legacy(&spec)
                });
                match mapped {
                    Some((lid, lmeta)) => {
                        if lid != 0 {
                            non_air_blocks += 1;
                        }
                        blocks_arr.push(lid);
                        data_arr.push(lmeta);
                    }
                    None => {
                        unmapped_blocks += 1;
                        let name = world.palette.vis(gid).base_name.to_string();
                        *unmapped_kinds.entry(name).or_insert(0) += 1;
                        blocks_arr.push(0);
                        data_arr.push(0);
                    }
                }
            }
        }
    }
    if unmapped_blocks > 0 {
        let list = unmapped_kinds
            .iter()
            .take(12)
            .map(|(n, c)| format!("{} x{}", n, c))
            .collect::<Vec<_>>()
            .join(", ");
        warnings.push(format!(
            "{} blocks have no MC 1.12.2 equivalent and were written as air: {}{}",
            unmapped_blocks,
            list,
            if unmapped_kinds.len() > 12 {
                ", ..."
            } else {
                ""
            }
        ));
    }
    if !world.display_entities.is_empty() || !world.vanilla_entities.is_empty() {
        warnings.push(format!(
            "{} display/vanilla entities and all block entity data (signs, chests, banners) are not written to .schematic",
            world.display_entities.len() + world.vanilla_entities.len()
        ));
    }

    let safe_name = sanitize_export_name(world, name_override);
    let mut b = NbtBuf::new();
    b.start_compound("Schematic");
    b.short("Width", sw as i16);
    b.short("Height", sh as i16);
    b.short("Length", sd as i16);
    b.string("Materials", "Alpha");
    b.int("WEOffsetX", 0);
    b.int("WEOffsetY", 0);
    b.int("WEOffsetZ", 0);
    b.int("WEOriginX", x0);
    b.int("WEOriginY", y0);
    b.int("WEOriginZ", z0);
    b.byte_array("Blocks", &blocks_arr);
    b.byte_array("Data", &data_arr);
    b.start_list("Entities", 10, 0);
    b.start_list("TileEntities", 10, 0);
    b.end_compound();

    fs::create_dir_all(exports_dir).map_err(|e| e.to_string())?;
    let filename = format!("{}.schematic", safe_name);
    let out_path = exports_dir.join(&filename);
    let f = File::create(&out_path).map_err(|e| e.to_string())?;
    let mut gz = GzEncoder::new(f, Compression::default());
    gz.write_all(&b.0).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())?;

    let sz_kb = fs::metadata(&out_path)
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);
    Ok(SchemExportResult {
        filename,
        path: out_path.to_string_lossy().to_string(),
        mc_version: "1.12.2".to_string(),
        litematic_version: None,
        data_version: None,
        size_kb: (sz_kb * 100.0).round() / 100.0,
        dimensions: [sw, sh, sd],
        offset: [x0, y0, z0],
        unique_states: legacy_cache.len() + 1,
        non_air_blocks,
        block_entities: 0,
        display_entities: 0,
        vanilla_entities: 0,
        unmapped_blocks,
        warnings,
        elapsed_sec: (t0.elapsed().as_secs_f64() * 100.0).round() / 100.0,
    })
}
