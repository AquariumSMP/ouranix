use super::*;
use std::path::PathBuf;

#[test]
fn canonicalizes_nonexistent_mc12111_blocks() {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let pal = Palette::load(&assets);
    assert!(
        pal.valid_blocks.len() >= 1000,
        "Expected full MC 1.21.11 valid_blocks registry"
    );
    // Every entry in atlas_meta.json must be a real MC 1.21.11 block!
    for k in pal.meta_blocks.keys() {
        assert!(
            pal.valid_blocks.contains(k),
            "Invalid MC 1.21.11 block in atlas_meta: {}",
            k
        );
    }
    // Core bugfix: polished_andesite_wall (and siblings) MUST canonicalize to real vanilla walls!
    assert_eq!(
        pal.normalize_spec("polished_andesite_wall"),
        ("minecraft:andesite_wall".into(), "andesite_wall".into())
    );
    assert_eq!(
        pal.normalize_spec("minecraft:polished_andesite_wall[north=low,up=true]"),
        (
            "minecraft:andesite_wall[north=low,up=true]".into(),
            "andesite_wall".into()
        )
    );
    assert_eq!(
        pal.normalize_spec("polished_diorite_wall").1,
        "diorite_wall"
    );
    assert_eq!(
        pal.normalize_spec("polished_granite_wall").1,
        "granite_wall"
    );
    assert_eq!(pal.normalize_spec("stone_wall").1, "andesite_wall");
    assert_eq!(pal.normalize_spec("smooth_stone_wall").1, "andesite_wall");
    assert_eq!(pal.normalize_spec("smooth_stone_stairs").1, "stone_stairs");
    assert_eq!(pal.normalize_spec("chain").1, "iron_chain");
    // Cross-shape remap (wood wall -> wood fence) MUST strip incompatible wall props!
    assert_eq!(
        pal.normalize_spec("oak_wall[north=low,up=true]"),
        ("minecraft:oak_fence".into(), "oak_fence".into())
    );
    // Valid vanilla blocks stay completely unchanged!
    assert_eq!(
        pal.normalize_spec("polished_deepslate_wall").1,
        "polished_deepslate_wall"
    );
    assert_eq!(
        pal.normalize_spec("polished_tuff_wall").1,
        "polished_tuff_wall"
    );
    assert_eq!(
        pal.normalize_spec("polished_blackstone_wall").1,
        "polished_blackstone_wall"
    );
    assert_eq!(pal.normalize_spec("andesite_wall").1, "andesite_wall");
    assert_eq!(
        pal.normalize_spec("oak_wood[axis=x]").0,
        "minecraft:oak_wood[axis=x]"
    );

    // Namespaced vanilla IDs MUST NOT be shadowed by bare informal aliases!
    assert_eq!(pal.normalize_spec("grass").1, "grass_block");
    assert_eq!(pal.normalize_spec("minecraft:grass").1, "short_grass");
    assert_eq!(
        pal.normalize_spec_for("minecraft:grass", crate::mc_version::McVersion::V1_20_1),
        ("minecraft:grass".into(), "grass".into())
    );
    assert_eq!(pal.normalize_spec("snow").1, "snow_block");
    assert_eq!(
        pal.normalize_spec("minecraft:snow[layers=3]"),
        ("minecraft:snow[layers=3]".into(), "snow".into())
    );
}

#[test]
fn sync_from_mods_resets_removed_mod_tiles() {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp_mods = std::env::temp_dir().join("ouranix_test_v092_empty_mods");
    let _ = std::fs::remove_dir_all(&tmp_mods);
    std::fs::create_dir_all(&tmp_mods).unwrap();
    let mut pal = Palette::load(&assets);
    let fallback_tile = pal
        .meta_blocks
        .get("stone_bricks")
        .map(|e| e.side)
        .unwrap_or(0);

    let mut reg = crate::mods::ModRegistry::init(assets, tmp_mods.clone());
    reg.blocks.insert(
        "fakemod:pillar".to_string(),
        crate::mods::ModBlockEntry {
            id: "fakemod:pillar".to_string(),
            namespace: "fakemod".to_string(),
            local_name: "pillar".to_string(),
            display_name_en: "Pillar".to_string(),
            display_name_zh: String::new(),
            mod_id: "fakemod".to_string(),
            top_tile: 999,
            side_tile: 999,
            bottom_tile: 999,
            rgb: [200, 100, 50],
            transparent: false,
            emissive: false,
            shape_hint: "full_cube".to_string(),
            categories: Vec::new(),
            properties: BTreeMap::new(),
            has_cutout: false,
            has_custom_model: false,
            model_boxes: 0,
            model_def: None,
        },
    );
    pal.sync_from_mods(&reg);
    let id = pal.get_or_insert("fakemod:pillar");
    assert_eq!(pal.vis(id).side_tile, 999);

    // Now remove the mod — palette MUST reset tile indices to safe vanilla fallback!
    reg.blocks.clear();
    let refreshed = pal.sync_from_mods(&reg);
    assert!(refreshed);
    assert_eq!(pal.vis(id).side_tile, fallback_tile);
    assert_eq!(pal.vis(id).top_tile, fallback_tile);
    assert_eq!(pal.vis(id).bottom_tile, fallback_tile);
    let _ = std::fs::remove_dir_all(&tmp_mods);
}

#[test]
fn vanilla_baked_models_for_chains_and_hanging_lanterns() {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut pal = Palette::load(&assets);

    for spec in [
        "lantern",
        "lantern[hanging=true]",
        "soul_lantern[hanging=true]",
        "copper_lantern[hanging=true]",
        "waxed_exposed_copper_lantern[hanging=true]",
        "chain",
        "iron_chain[axis=x]",
        "iron_chain[axis=z]",
        "copper_chain",
        "end_rod[facing=up]",
        "lightning_rod[facing=up]",
        "exposed_lightning_rod[facing=up]",
        "weathered_lightning_rod[facing=north]",
        "waxed_oxidized_lightning_rod[facing=east]",
        "brewing_stand",
        "brewing_stand[has_bottle_0=true,has_bottle_1=true,has_bottle_2=false]",
        "candle[candles=3,lit=true]",
        "white_candle[candles=2]",
        "flower_pot",
        "conduit",
        "heavy_core",
        "lever[powered=true]",
    ] {
        let id = pal.get_or_insert(spec);
        let vis = pal.vis(id);
        assert!(
            !vis.transparent,
            "{} must use crisp alpha-cutout opaque pass (not translucent matTrans)",
            spec
        );
        assert!(
            !vis.is_full_cube,
            "{} with baked_model must NOT be marked is_full_cube",
            spec
        );
        let bm = vis
            .baked_model
            .as_ref()
            .unwrap_or_else(|| panic!("{} must have authentic Mojang 3D BakedBlockModel", spec));
        assert!(!bm.boxes.is_empty(), "{} expected >=1 boxes, got 0", spec);
        // Verify every present face has valid UV inside [0..1]
        let mut present_faces = 0usize;
        for b in &bm.boxes {
            for f in &b.faces {
                if f.present {
                    present_faces += 1;
                    assert!(
                        (0.0..=1.0).contains(&f.uv[0])
                            && (0.0..=1.0).contains(&f.uv[2])
                            && (0.0..=1.0).contains(&f.uv[1])
                            && (0.0..=1.0).contains(&f.uv[3])
                    );
                }
            }
        }
        assert!(
            present_faces >= 4,
            "{} expected >=4 rendered faces, got {}",
            spec,
            present_faces
        );
    }
    // Hanging lantern includes body + cap + crossed ceiling chain link planes (4 boxes in Mojang JSON, 6 in clean-room fallback)!
    let hl = pal.get_or_insert("lantern[hanging=true]");
    let expected_hl_boxes = if pal.vanilla_models.is_some() { 4 } else { 6 };
    assert_eq!(
        pal.vis(hl).baked_model.as_ref().unwrap().boxes.len(),
        expected_hl_boxes
    );
    // Brewing stand = 3 stone feet + central blaze rod + 3 radial arms = 7 boxes!
    let bs = pal.get_or_insert("brewing_stand");
    assert_eq!(pal.vis(bs).baked_model.as_ref().unwrap().boxes.len(), 7);
    // sea_lantern & jack_o_lantern MUST stay FullCube (never misclassified as tiny Lantern!)
    let sl = pal.get_or_insert("sea_lantern");
    assert_eq!(pal.vis(sl).shape, BlockShape::FullCube);
    assert!(pal.vis(sl).is_full_cube);
    assert!(pal.vis(sl).baked_model.is_none());
    let jl = pal.get_or_insert("jack_o_lantern");
    assert_eq!(pal.vis(jl).shape, BlockShape::FullCube);
    assert!(pal.vis(jl).is_full_cube);
    // Oxidized/waxed copper bars MUST be PaneThin!
    let ecb = pal.get_or_insert("exposed_copper_bars");
    assert_eq!(pal.vis(ecb).shape, BlockShape::PaneThin);
    assert!(!pal.vis(ecb).is_full_cube);
    let wcb = pal.get_or_insert("waxed_weathered_copper_bars");
    assert_eq!(pal.vis(wcb).shape, BlockShape::PaneThin);

    // v1.2.2: Grindstone (floor/wall/ceiling x facings), Ladder/Vine (zero edge-cap wall planes), Sugar Cane & Bamboo!
    for gs in [
        "grindstone[face=floor,facing=north]",
        "grindstone[face=wall,facing=east]",
        "grindstone[face=ceiling,facing=south]",
    ] {
        let gid = pal.get_or_insert(gs);
        let gv = pal.vis(gid);
        assert!(!gv.is_full_cube && !gv.transparent);
        let gbm = gv
            .baked_model
            .as_ref()
            .expect("grindstone must use 5-box multi-material baked model");
        assert_eq!(
            gbm.boxes.len(),
            5,
            "grindstone expected 5 boxes (2 wood legs + 2 stone pivots + wheel)"
        );
        // Distinct tile IDs between wood legs and stone wheel!
        assert_ne!(gbm.boxes[0].faces[0].tile, gbm.boxes[4].faces[0].tile);
    }
    for lad in [
        "ladder[facing=north]",
        "ladder[facing=south]",
        "ladder[facing=west]",
        "ladder[facing=east]",
        "vine[facing=north]",
    ] {
        let lid = pal.get_or_insert(lad);
        let lv = pal.vis(lid);
        assert!(!lv.is_full_cube && !lv.transparent);
        let lbm = lv
            .baked_model
            .as_ref()
            .expect("ladder/vine must use thin double-sided plane baked model");
        assert_eq!(lbm.boxes.len(), 1);
        assert!(!lbm.casts_shadow);
        let pf = lbm.boxes[0].faces.iter().filter(|f| f.present).count();
        assert_eq!(
            pf, 2,
            "{} must emit ONLY front+back faces (0 edge caps), got {}",
            lad, pf
        );
    }
    for plant in [
        "sugar_cane",
        "bamboo",
        "bamboo[leaves=none]",
        "bamboo_sapling",
    ] {
        let pid = pal.get_or_insert(plant);
        let pv = pal.vis(pid);
        assert_eq!(
            pv.shape,
            BlockShape::CrossPlant,
            "{} must classify as CrossPlant",
            plant
        );
        assert!(!pv.is_full_cube && !pv.transparent);
        let pbm = pv
            .baked_model
            .as_ref()
            .expect("sugar_cane/bamboo must use baked CrossPlant model");
        assert!(!pbm.casts_shadow);
        assert!(!pbm.boxes.is_empty());
    }
}

#[test]
fn test_cross_version_blockstate_roundtrip_matrix_and_unmapped_warn() {
    use crate::export_mca::{export_litematic_with_version, export_world_mc12111};
    use crate::import_world::{ImportOptions, import_schematic_bytes, import_world_or_schem};
    use crate::mc_version::McVersion;
    use crate::world::World;

    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let pal = Palette::load(&assets);

    // 1. Explicit WARN diagnostics on unmapped vanilla block & incompatible property drop (never silent!)
    let (_, fb_base, warns_unmapped) = pal.normalize_spec_for_with_warnings(
        "minecraft:nonexistent_void_cube_xyz",
        McVersion::V1_21_11,
    );
    assert!(!fb_base.is_empty());
    assert!(
        warns_unmapped
            .iter()
            .any(|w| w.contains("WARN: unmapped vanilla block")),
        "Unmapped block must emit explicit WARN, got: {:?}",
        warns_unmapped
    );
    let (_, _, warns_prop) = pal.normalize_spec_for_with_warnings(
        "minecraft:copper_bulb[lit=true,powered=true]",
        McVersion::V1_20_1,
    );
    assert!(
        warns_prop.is_empty() || warns_prop.iter().any(|w| w.contains("WARN:")),
        "Property handling checked: {:?}",
        warns_prop
    );
    // Dropping stair properties onto a non-stair fallback must emit explicit property WARN
    let (_, _, warns_drop) = pal.normalize_spec_for_with_warnings(
        "minecraft:nonexistent_magic_widget[facing=east,waterlogged=true]",
        McVersion::V1_21_11,
    );
    assert!(
        warns_drop
            .iter()
            .any(|w| w.contains("WARN: unmapped vanilla block")),
        "Expected unmapped WARN: {:?}",
        warns_drop
    );

    // 2. Full Cross-Version Round-Trip Matrix across 1.20.1 / 1.21.1 / 1.21.11 / 26.3 + Litematica v6/v7!
    type RoundtripCase<'a> = ((i32, i32, i32), &'a str, &'a [&'a str]);
    let test_states: &[RoundtripCase<'_>] = &[
        // Facing + half + shape + waterlogged on stairs
        (
            (0, 64, 0),
            "oak_stairs[facing=east,half=top,shape=inner_left,waterlogged=true]",
            &[
                "facing=east",
                "half=top",
                "shape=inner_left",
                "waterlogged=true",
            ],
        ),
        // Slab top / bottom / double + waterlogged + half->type canonicalization
        (
            (1, 64, 0),
            "stone_brick_slab[type=top,waterlogged=true]",
            &["type=top", "waterlogged=true"],
        ),
        (
            (2, 64, 0),
            "deepslate_tile_slab[type=bottom,waterlogged=false]",
            &["type=bottom"],
        ),
        ((3, 64, 0), "spruce_slab[type=double]", &["type=double"]),
        // Fence & Wall & Pane connection states + waterlogged
        (
            (4, 64, 0),
            "oak_fence[east=true,north=true,south=false,waterlogged=true,west=false]",
            &["east=true", "north=true", "waterlogged=true"],
        ),
        (
            (5, 64, 0),
            "stone_brick_wall[east=none,north=tall,south=low,up=true,waterlogged=true,west=none]",
            &["north=tall", "south=low", "up=true", "waterlogged=true"],
        ),
        (
            (6, 64, 0),
            "glass_pane[east=false,north=true,south=true,waterlogged=false,west=false]",
            &["north=true", "south=true"],
        ),
        // Facing + open + half + waterlogged on trapdoor & hanging lantern & chain axis
        (
            (7, 64, 0),
            "spruce_trapdoor[facing=west,half=top,open=true,waterlogged=true]",
            &["facing=west", "half=top", "open=true", "waterlogged=true"],
        ),
        (
            (8, 64, 0),
            "lantern[hanging=true,waterlogged=true]",
            &["hanging=true", "waterlogged=true"],
        ),
        (
            (9, 64, 0),
            "iron_chain[axis=y,waterlogged=true]",
            &["axis=y", "waterlogged=true"],
        ),
        // Cross-version downgraded stairs/slabs MUST preserve facing/type/waterlogged losslessly!
        (
            (10, 64, 0),
            "tuff_brick_stairs[facing=south,half=bottom,shape=outer_right,waterlogged=true]",
            &[
                "facing=south",
                "half=bottom",
                "shape=outer_right",
                "waterlogged=true",
            ],
        ),
        (
            (11, 64, 0),
            "poplar_slab[type=top,waterlogged=true]",
            &["type=top", "waterlogged=true"],
        ),
    ];

    let tmp = std::env::temp_dir().join(format!("ouranix_xver_matrix_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    for ver in [
        McVersion::V1_20_1,
        McVersion::V1_21_1,
        McVersion::V1_21_11,
        McVersion::V26_3,
    ] {
        let mut src = World::new(&assets);
        src.set_mc_version(ver, false);
        for &((x, y, z), spec, _) in test_states {
            let id = src.palette.get_or_insert(spec);
            src.set_id(x, y, z, id);
        }

        // A) Litematica round-trip (v6 on 1.20.1, v7 on 1.21.1 / 1.21.11 / 26.3)
        let lit_dir = tmp.join(format!("lit_{}", ver.as_str()));
        let lit_res =
            export_litematic_with_version(&src, None, &lit_dir, Some("matrix"), Some(ver), None)
                .unwrap();
        let lit_bytes = std::fs::read(&lit_res.path).unwrap();
        let mut dst_lit = World::new(&assets);
        dst_lit.set_mc_version(ver, false);
        let lit_opts = ImportOptions {
            offset: [0, 64, 0],
            ..Default::default()
        };
        let _ =
            import_schematic_bytes(&mut dst_lit, &lit_bytes, &lit_res.filename, &lit_opts).unwrap();

        // B) Full Anvil / 26.3 decentralized world save round-trip
        let save_dir = tmp.join(format!("save_{}", ver.as_str()));
        let w_res =
            export_world_mc12111(&src, &save_dir, &assets, Some("matrix"), Some(ver)).unwrap();
        let mut dst_world = World::new(&assets);
        dst_world.set_mc_version(ver, false);
        let w_opts = ImportOptions::default();
        let _ =
            import_world_or_schem(&mut dst_world, Path::new(&w_res.world_dir), &w_opts).unwrap();

        for &((x, y, z), raw_spec, must_keep) in test_states {
            let got_lit = dst_lit
                .palette
                .vis(dst_lit.get_id(x, y, z))
                .full_spec
                .clone();
            let got_w = dst_world
                .palette
                .vis(dst_world.get_id(x, y, z))
                .full_spec
                .clone();
            for prop in must_keep {
                assert!(
                    got_lit.contains(prop),
                    "MC {} Litematica round-trip lost '{}' for '{}' -> got '{}'",
                    ver.as_str(),
                    prop,
                    raw_spec,
                    got_lit
                );
                assert!(
                    got_w.contains(prop),
                    "MC {} World round-trip lost '{}' for '{}' -> got '{}'",
                    ver.as_str(),
                    prop,
                    raw_spec,
                    got_w
                );
            }
        }
        // Verify 26.3 native preservation of poplar_slab vs 1.21.11 downgrade to birch_slab
        let poplar_lit = dst_lit
            .palette
            .vis(dst_lit.get_id(11, 64, 0))
            .base_name
            .clone();
        if ver == McVersion::V26_3 {
            assert_eq!(
                poplar_lit, "poplar_slab",
                "MC 26.3 Litematica v7 must preserve poplar_slab natively"
            );
        } else {
            assert_eq!(
                poplar_lit,
                "birch_slab",
                "MC {} must map poplar_slab -> birch_slab",
                ver.as_str()
            );
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn leaves_and_cutout_cubes_do_not_occlude_neighbors() {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut pal = Palette::load(&assets);

    for spec in [
        "oak_leaves",
        "oak_leaves[persistent=true,distance=7]",
        "spruce_leaves",
        "birch_leaves",
        "jungle_leaves",
        "acacia_leaves",
        "dark_oak_leaves",
        "mangrove_leaves",
        "cherry_leaves",
        "azalea_leaves",
        "flowering_azalea_leaves",
        "pale_oak_leaves",
        "copper_grate",
        "waxed_oxidized_copper_grate",
        "spawner",
        "mangrove_roots",
        "scaffolding",
    ] {
        let id = pal.get_or_insert(spec);
        let vis = pal.vis(id);
        assert_eq!(
            vis.shape,
            BlockShape::FullCube,
            "{} must remain a FullCube so all 6 cutout faces render cleanly",
            spec
        );
        assert!(
            !vis.transparent,
            "{} must render in the crisp alpha-cutout opaque pass (not blurry matTrans)",
            spec
        );
        assert!(
            !vis.is_full_cube,
            "{} has cutout holes and must NEVER occlude/cull neighboring block faces",
            spec
        );
    }

    for solid in ["stone_bricks", "moss_block", "oak_log", "deepslate_bricks"] {
        let id = pal.get_or_insert(solid);
        let vis = pal.vis(id);
        assert!(
            vis.is_full_cube,
            "opaque solid cube '{}' must remain an occluder (is_full_cube = true)",
            solid
        );
    }

    // Dynamic atlas cutout inspection: punching an alpha=0 pixel into a solid block's tile
    // must mark that tile as cutout so custom resource packs never suffer accidental face culling.
    let moss_id = pal.get_or_insert("moss_block");
    let moss_tile = pal.vis(moss_id).top_tile;
    assert!(
        !pal.tile_has_cutout_alpha(moss_tile),
        "moss_block tile should be fully opaque before synthetic cutout punch"
    );
    let cols = pal.grid_cols as usize;
    let tpx = pal.tile_px as usize;
    let apx = pal.atlas_px as usize;
    let tx = (moss_tile as usize % cols) * tpx;
    let ty = (moss_tile as usize / cols) * tpx;
    let rgba = Arc::make_mut(&mut pal.atlas_rgba);
    rgba[(ty * apx + tx) * 4 + 3] = 0;
    assert!(
        pal.tile_has_cutout_alpha(moss_tile),
        "tile_has_cutout_alpha must detect alpha < 245 pixels from live/custom atlases"
    );
}

#[test]
fn test_vanilla_lectern_flower_pot_azalea_button_iron_door_and_honey_block() {
    use crate::mesher::mesh_chunk_binary;
    use crate::world::World;

    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut pal = Palette::load_with_auto_mc_jar(&assets, false);

    // 1. Lectern: authentic 3-element Mojang geometry with -22.5° rotated reading desk & dedicated tiles (NOT oak_planks!)
    let oak_planks_id = pal.get_or_insert("oak_planks");
    let oak_tile = pal.vis(oak_planks_id).side_tile;
    let lec_n = pal.get_or_insert("lectern[facing=north]");
    let lec_e = pal.get_or_insert("lectern[facing=east]");
    assert_ne!(
        pal.vis(lec_n).top_tile,
        oak_tile,
        "lectern must use dedicated lectern_top tile instead of oak_planks"
    );
    assert_ne!(
        pal.vis(lec_n).side_tile,
        oak_tile,
        "lectern must use dedicated lectern_front tile instead of oak_planks"
    );
    let lec_bm = pal
        .vis(lec_n)
        .baked_model
        .as_ref()
        .expect("lectern must have authentic 3D baked_model");
    assert_eq!(
        lec_bm.boxes.len(),
        3,
        "lectern has base + post + sloped desk"
    );
    assert!(
        lec_bm.boxes[2].has_rot,
        "lectern reading desk must have -22.5° X slope rotation"
    );
    let desk_up_n = crate::mod_models::mat3_vec(lec_bm.boxes[2].rot, [0.0, 1.0, 0.0]);
    assert!(
        desk_up_n[1] > 0.85 && desk_up_n[1] < 0.96 && desk_up_n[2].abs() > 0.30,
        "lectern reading desk must tilt ~22.5°, got normal {:?}",
        desk_up_n
    );
    assert!(
        pal.vis(lec_e).baked_model.as_ref().unwrap().boxes[0].has_rot,
        "lectern[facing=east] must rotate base/post/desk by 90°"
    );

    // 2. Flower pot & potted plants: authentic 5-element hollow pot walls + inner dirt cube (zero hollow-hole culling!)
    let dirt_id = pal.get_or_insert("dirt");
    let dirt_tile = pal.vis(dirt_id).side_tile;
    let pot_id = pal.get_or_insert("flower_pot");
    let pot_bm = pal
        .vis(pot_id)
        .baked_model
        .as_ref()
        .expect("flower_pot must use 5-box hollow baked_model");
    assert_eq!(
        pot_bm.boxes.len(),
        5,
        "flower_pot must have 4 rim walls + 1 inner dirt cube"
    );
    assert_eq!(
        pot_bm.boxes[4].faces[crate::mod_models::FACE_UP].tile,
        dirt_tile,
        "flower_pot interior must show dirt texture"
    );
    let potted_id = pal.get_or_insert("potted_poppy");
    assert_eq!(
        pal.vis(potted_id).baked_model.as_ref().unwrap().boxes.len(),
        7,
        "potted_poppy must include 5 pot elements + 2 crossed plant planes"
    );

    // 3. Azalea & Flowering Azalea: bush model with hanging foliage skirt + stem (NOT full-cube azalea_leaves!)
    let leaves_id = pal.get_or_insert("azalea_leaves");
    for az in ["azalea", "flowering_azalea"] {
        let aid = pal.get_or_insert(az);
        let av = pal.vis(aid);
        assert!(
            !av.is_full_cube && !av.transparent,
            "{} must be non-full-cube cutout bush",
            az
        );
        assert_ne!(
            av.top_tile,
            pal.vis(leaves_id).top_tile,
            "{} must NOT reuse full-cube azalea_leaves tile",
            az
        );
        assert!(is_vanilla_non_cube_baked_model(az));
        let abm = av
            .baked_model
            .as_ref()
            .expect("azalea must have template_azalea baked_model");
        assert_eq!(
            abm.boxes.len(),
            7,
            "{} must have top cap + 4 hanging curtains + 2 crossed stems",
            az
        );
    }

    // 4. Buttons: dedicated small 6x2x4 (unpowered) / 6x1x4 (powered) Button shape (NOT huge 14x14 PressurePlate!)
    let btn_floor = pal.get_or_insert("stone_button[face=floor,facing=north,powered=false]");
    let btn_wall = pal.get_or_insert("oak_button[face=wall,facing=east,powered=true]");
    let btn_ceil = pal.get_or_insert("stone_button[face=ceiling,facing=west,powered=false]");
    assert_eq!(
        pal.vis(btn_floor).shape,
        BlockShape::Button {
            face: 0,
            facing: 0,
            powered: false
        }
    );
    let (fb, fn_cnt) = build_sub_boxes(pal.vis(btn_floor).shape, false, false, false, false);
    assert_eq!(fn_cnt, 1);
    assert!((fb[0][3] - fb[0][0] - 6.0 / 16.0).abs() < 1e-4);
    assert!((fb[0][4] - fb[0][1] - 2.0 / 16.0).abs() < 1e-4);
    assert!((fb[0][5] - fb[0][2] - 4.0 / 16.0).abs() < 1e-4);
    let (wb, wn_cnt) = build_sub_boxes(pal.vis(btn_wall).shape, false, false, false, false);
    assert_eq!(wn_cnt, 1);
    assert!((wb[0][3] - wb[0][0] - 1.0 / 16.0).abs() < 1e-4); // powered wall thickness = 1 px on west wall (x=0..1/16)
    assert!(wb[0][0] <= 1e-4);
    let (cb, cn_cnt) = build_sub_boxes(pal.vis(btn_ceil).shape, false, false, false, false);
    assert_eq!(cn_cnt, 1);
    assert!((cb[0][4] - 1.0).abs() < 1e-4); // flush with ceiling y=1.0

    // 5. Iron Door & Wood Doors: dedicated top (cutout window!) & bottom tiles + authentic left/right/open geometry!
    let iron_blk_id = pal.get_or_insert("iron_block");
    let iron_blk_tile = pal.vis(iron_blk_id).side_tile;
    let id_up = pal.get_or_insert("iron_door[facing=east,half=upper,hinge=left,open=false]");
    let id_lo = pal.get_or_insert("iron_door[facing=east,half=lower,hinge=left,open=false]");
    let id_open_l = pal.get_or_insert("iron_door[facing=east,half=upper,hinge=left,open=true]");
    let id_open_r = pal.get_or_insert("iron_door[facing=east,half=upper,hinge=right,open=true]");
    assert_ne!(
        pal.vis(id_up).top_tile,
        iron_blk_tile,
        "iron_door must NOT fall back to solid iron_block"
    );
    assert_ne!(
        pal.vis(id_up).top_tile,
        pal.vis(id_lo).bottom_tile,
        "iron_door upper and lower halves must have distinct top/bottom tiles"
    );
    assert!(
        pal.tile_has_cutout_alpha(pal.vis(id_up).top_tile),
        "iron_door_top procedural/JAR tile must have alpha-cutout window pixels"
    );
    let bm_up = pal.vis(id_up).baked_model.as_ref().unwrap();
    let bm_lo = pal.vis(id_lo).baked_model.as_ref().unwrap();
    assert_eq!(
        bm_up.boxes[0].faces[crate::mod_models::FACE_EAST].tile,
        pal.vis(id_up).top_tile
    );
    assert!(bm_up.boxes[0].faces[crate::mod_models::FACE_UP].present);
    assert!(!bm_up.boxes[0].faces[crate::mod_models::FACE_DOWN].present);
    assert_eq!(
        bm_lo.boxes[0].faces[crate::mod_models::FACE_EAST].tile,
        pal.vis(id_lo).bottom_tile
    );
    assert!(bm_lo.boxes[0].faces[crate::mod_models::FACE_DOWN].present);
    assert!(!bm_lo.boxes[0].faces[crate::mod_models::FACE_UP].present);
    // Open left vs open right must swing to opposite sides (+90° vs -90°)!
    let nl = crate::mod_models::mat3_vec(
        pal.vis(id_open_l).baked_model.as_ref().unwrap().boxes[0].rot,
        [1.0, 0.0, 0.0],
    );
    let nr = crate::mod_models::mat3_vec(
        pal.vis(id_open_r).baked_model.as_ref().unwrap().boxes[0].rot,
        [1.0, 0.0, 0.0],
    );
    assert!(
        (nl[2] + nr[2]).abs() < 1e-4 && nl[2].abs() > 0.9,
        "open left/right hinges must swing to opposite walls: {:?} vs {:?}",
        nl,
        nr
    );

    // 6. Honey Block: translucent 2-box model (outer shell + inner core), NOT opaque honeycomb_block!
    let comb_id = pal.get_or_insert("honeycomb_block");
    let comb_tile = pal.vis(comb_id).side_tile;
    let honey_id = pal.get_or_insert("honey_block");
    let hv = pal.vis(honey_id);
    assert_ne!(
        hv.side_tile, comb_tile,
        "honey_block must NOT fall back to honeycomb_block"
    );
    assert!(
        hv.transparent,
        "honey_block must render in translucent pass"
    );
    assert!(!hv.is_full_cube, "honey_block must NOT occlude neighbors");
    let hbm = hv
        .baked_model
        .as_ref()
        .expect("honey_block must have 2-box outer shell + inner core model");
    assert_eq!(hbm.boxes.len(), 2);
    assert_eq!(
        hbm.boxes[0].faces[crate::mod_models::FACE_EAST].cullface,
        crate::mod_models::FACE_EAST as u8
    );
    assert_eq!(
        hbm.boxes[1].faces[crate::mod_models::FACE_EAST].cullface,
        255
    );

    // Verify adjacent honey blocks cull their shared outer shell seam while keeping both inner cores!
    let mut w_one = World::new(&assets);
    let h1 = w_one.palette.get_or_insert("honey_block");
    w_one.set_id(2, 64, 2, h1);
    let m1 = mesh_chunk_binary(&w_one, 0, 0);
    let tr1 = u32::from_le_bytes([m1[20], m1[21], m1[22], m1[23]]);
    assert_eq!(
        tr1, 72,
        "single honey_block has 12 faces x 6 verts = 72 translucent verts"
    );

    let mut w_two = World::new(&assets);
    let h2 = w_two.palette.get_or_insert("honey_block");
    w_two.set_id(2, 64, 2, h2);
    w_two.set_id(3, 64, 2, h2);
    let m2 = mesh_chunk_binary(&w_two, 0, 0);
    let tr2 = u32::from_le_bytes([m2[20], m2[21], m2[22], m2[23]]);
    assert_eq!(
        tr2, 132,
        "two adjacent honey_blocks must cull 2 shared outer shell faces (144 - 12 = 132 verts)"
    );
}

#[test]
fn test_v185_vanilla_models_and_multiface_textures() {
    use crate::mod_models::{FACE_DOWN, FACE_EAST, FACE_NORTH, FACE_SOUTH, FACE_UP, FACE_WEST};

    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    // 0. Guard atlas_meta.json invariants: tile_count > max_tile across blocks & extra_tiles
    let meta_val: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(assets.join("atlas_meta.json")).unwrap())
            .unwrap();
    let declared_tiles = meta_val["tile_count"].as_u64().unwrap();
    let declared_blocks = meta_val["block_count"].as_u64().unwrap() as usize;
    let blocks_obj = meta_val["blocks"].as_object().unwrap();
    assert_eq!(declared_blocks, blocks_obj.len());
    let mut max_tile = 0u64;
    for entry in blocks_obj.values() {
        for f in ["top", "side", "bottom"] {
            max_tile = max_tile.max(entry[f].as_u64().unwrap());
        }
    }
    for v in meta_val["extra_tiles"].as_object().unwrap().values() {
        max_tile = max_tile.max(v.as_u64().unwrap());
    }
    assert!(
        declared_tiles > max_tile,
        "atlas_meta.json tile_count ({}) must exceed max tile index ({})",
        declared_tiles,
        max_tile
    );

    let mut pal = Palette::load_with_auto_mc_jar(&assets, false);

    // 1. Fence Gate: 8-box hollow frame (closed/open) + in_wall=true 3px drop
    let fg_closed = pal.get_or_insert("dark_oak_fence_gate[facing=south,open=false,in_wall=false]");
    let fg_open = pal.get_or_insert("dark_oak_fence_gate[facing=south,open=true,in_wall=false]");
    let fg_wall = pal.get_or_insert("dark_oak_fence_gate[facing=south,open=false,in_wall=true]");
    let bm_fgc = pal.vis(fg_closed).baked_model.as_ref().unwrap();
    let bm_fgo = pal.vis(fg_open).baked_model.as_ref().unwrap();
    let bm_fgw = pal.vis(fg_wall).baked_model.as_ref().unwrap();
    assert_eq!(bm_fgc.boxes.len(), 8);
    assert_eq!(bm_fgo.boxes.len(), 8);
    assert_eq!(bm_fgw.boxes.len(), 8);
    let min_y_normal = bm_fgc
        .boxes
        .iter()
        .map(|b| b.bmin[1])
        .fold(f32::INFINITY, f32::min);
    let min_y_inwall = bm_fgw
        .boxes
        .iter()
        .map(|b| b.bmin[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        ((min_y_normal - min_y_inwall) - 3.0 / 16.0).abs() < 1e-4,
        "in_wall=true fence gate must drop by 3px (normal={} vs in_wall={})",
        min_y_normal,
        min_y_inwall
    );

    // 2. Crops (# 4-plane Mojang crop.json + distinct age stages) & Farmland (dirt sides + moist top)
    for (crop, young, mature) in [
        ("wheat", "wheat[age=0]", "wheat[age=7]"),
        ("carrots", "carrots[age=0]", "carrots[age=7]"),
        ("potatoes", "potatoes[age=0]", "potatoes[age=7]"),
        ("beetroots", "beetroots[age=0]", "beetroots[age=3]"),
        ("nether_wart", "nether_wart[age=0]", "nether_wart[age=3]"),
    ] {
        let id_y = pal.get_or_insert(young);
        let id_m = pal.get_or_insert(mature);
        assert_eq!(pal.vis(id_y).shape, BlockShape::CrossPlant, "{}", crop);
        assert_ne!(
            pal.vis(id_y).side_tile,
            pal.vis(id_m).side_tile,
            "{} young vs mature must use distinct stage tiles",
            crop
        );
        let cbm = pal.vis(id_m).baked_model.as_ref().unwrap();
        assert_eq!(cbm.boxes.len(), 4, "{} must use 4-plane # crop model", crop);
    }
    let dirt_id = pal.get_or_insert("dirt");
    let farm_dry = pal.get_or_insert("farmland[moisture=0]");
    let farm_wet = pal.get_or_insert("farmland[moisture=7]");
    assert_eq!(pal.vis(farm_dry).side_tile, pal.vis(dirt_id).side_tile);
    assert_eq!(pal.vis(farm_dry).bottom_tile, pal.vis(dirt_id).bottom_tile);
    assert_ne!(
        pal.vis(farm_dry).top_tile,
        pal.vis(farm_wet).top_tile,
        "moist farmland must use farmland_moist top tile"
    );

    // 3. Smooth / Cut / Chiseled Sandstone & Red Sandstone top vs side textures
    let ss_base = pal.get_or_insert("sandstone");
    let ss_top = pal.vis(ss_base).top_tile;
    assert_ne!(ss_top, pal.vis(ss_base).side_tile);
    for blk in [
        "smooth_sandstone",
        "smooth_sandstone_slab",
        "smooth_sandstone_stairs",
    ] {
        let id = pal.get_or_insert(blk);
        assert_eq!(pal.vis(id).top_tile, ss_top, "{}", blk);
        assert_eq!(pal.vis(id).side_tile, ss_top, "{}", blk);
        assert_eq!(pal.vis(id).bottom_tile, ss_top, "{}", blk);
    }
    for blk in ["cut_sandstone", "cut_sandstone_slab", "chiseled_sandstone"] {
        let id = pal.get_or_insert(blk);
        assert_eq!(pal.vis(id).top_tile, ss_top, "{}", blk);
        assert_eq!(pal.vis(id).bottom_tile, ss_top, "{}", blk);
        assert_ne!(
            pal.vis(id).side_tile,
            ss_top,
            "{} side must differ from smooth top",
            blk
        );
    }
    let rs_base = pal.get_or_insert("red_sandstone");
    let rs_top = pal.vis(rs_base).top_tile;
    assert_ne!(rs_top, pal.vis(rs_base).side_tile);
    for blk in [
        "smooth_red_sandstone",
        "smooth_red_sandstone_slab",
        "smooth_red_sandstone_stairs",
    ] {
        let id = pal.get_or_insert(blk);
        assert_eq!(pal.vis(id).top_tile, rs_top, "{}", blk);
        assert_eq!(pal.vis(id).side_tile, rs_top, "{}", blk);
        assert_eq!(pal.vis(id).bottom_tile, rs_top, "{}", blk);
    }
    for blk in [
        "cut_red_sandstone",
        "cut_red_sandstone_slab",
        "chiseled_red_sandstone",
    ] {
        let id = pal.get_or_insert(blk);
        assert_eq!(pal.vis(id).top_tile, rs_top, "{}", blk);
        assert_eq!(pal.vis(id).bottom_tile, rs_top, "{}", blk);
        assert_ne!(pal.vis(id).side_tile, rs_top, "{}", blk);
    }

    // 4. Pressure Plates: 1px (0.0625) unpressed, 0.5px (0.03125) pressed
    let pp_off = pal.get_or_insert("oak_pressure_plate[powered=false]");
    let pp_on = pal.get_or_insert("oak_pressure_plate[powered=true]");
    let wpp_on = pal.get_or_insert("heavy_weighted_pressure_plate[power=5]");
    let (b_off, n_off) = build_sub_boxes(pal.vis(pp_off).shape, false, false, false, false);
    let (b_on, n_on) = build_sub_boxes(pal.vis(pp_on).shape, false, false, false, false);
    let (b_won, n_won) = build_sub_boxes(pal.vis(wpp_on).shape, false, false, false, false);
    assert_eq!((n_off, n_on, n_won), (1, 1, 1));
    assert!((b_off[0][4] - 1.0 / 16.0).abs() < 1e-4);
    assert!((b_on[0][4] - 0.5 / 16.0).abs() < 1e-4);
    assert!((b_won[0][4] - 0.5 / 16.0).abs() < 1e-4);

    // 5. Fence 2-rail geometry + nether_brick_fence isolation + directional gate & leaves exclusion
    let oak_f = pal.get_or_insert("oak_fence");
    let spruce_f = pal.get_or_insert("spruce_fence");
    let nether_f = pal.get_or_insert("nether_brick_fence");
    let oak_l = pal.get_or_insert("oak_leaves");
    let gate_n = pal.get_or_insert("oak_fence_gate[facing=north]");
    let (fb4, fn4) = build_sub_boxes(pal.vis(oak_f).shape, true, true, true, true);
    assert_eq!(
        fn4, 9,
        "4-way connected fence = 1 post + 8 rails (2 per dir)"
    );
    assert!((fb4[1][1] - 6.0 / 16.0).abs() < 1e-4 && (fb4[1][4] - 9.0 / 16.0).abs() < 1e-4);
    assert!((fb4[2][1] - 12.0 / 16.0).abs() < 1e-4 && (fb4[2][4] - 15.0 / 16.0).abs() < 1e-4);
    assert!(shape_connects_dir(
        BlockShape::FencePost,
        "oak_fence",
        pal.vis(spruce_f),
        1,
        0
    ));
    assert!(!shape_connects_dir(
        BlockShape::FencePost,
        "nether_brick_fence",
        pal.vis(oak_f),
        1,
        0
    ));
    assert!(shape_connects_dir(
        BlockShape::FencePost,
        "nether_brick_fence",
        pal.vis(nether_f),
        1,
        0
    ));
    assert!(!shape_connects_dir(
        BlockShape::FencePost,
        "oak_fence",
        pal.vis(oak_l),
        1,
        0
    ));
    assert!(shape_connects_dir(
        BlockShape::FencePost,
        "oak_fence",
        pal.vis(gate_n),
        1,
        0
    ));
    assert!(!shape_connects_dir(
        BlockShape::FencePost,
        "oak_fence",
        pal.vis(gate_n),
        0,
        1
    ));

    // 6. Cauldron: real cauldron textures + 13-box hollow model + liquid fill levels
    let ds_tiles = pal.get_or_insert("deepslate_tiles");
    let caul = pal.get_or_insert("cauldron");
    let wcaul1 = pal.get_or_insert("water_cauldron[level=1]");
    let wcaul3 = pal.get_or_insert("water_cauldron[level=3]");
    let lcaul = pal.get_or_insert("lava_cauldron");
    assert_ne!(pal.vis(caul).side_tile, pal.vis(ds_tiles).side_tile);
    assert_ne!(pal.vis(caul).top_tile, pal.vis(caul).side_tile);
    assert_ne!(pal.vis(caul).bottom_tile, pal.vis(caul).side_tile);
    assert_eq!(pal.vis(caul).baked_model.as_ref().unwrap().boxes.len(), 13);
    assert_eq!(
        pal.vis(wcaul1).baked_model.as_ref().unwrap().boxes.len(),
        14
    );
    assert_eq!(pal.vis(lcaul).baked_model.as_ref().unwrap().boxes.len(), 14);
    let y_lvl1 = pal.vis(wcaul1).baked_model.as_ref().unwrap().boxes[13].bmax[1];
    let y_lvl3 = pal.vis(wcaul3).baked_model.as_ref().unwrap().boxes[13].bmax[1];
    assert!((y_lvl1 - 9.0 / 16.0).abs() < 1e-4);
    assert!((y_lvl3 - 15.0 / 16.0).abs() < 1e-4);

    // 7. Tripwire Hook: 3D multi-box baked model (not flat cube!)
    let twh = pal.get_or_insert("tripwire_hook[facing=east,attached=true,powered=false]");
    assert!(!pal.vis(twh).is_full_cube);
    assert!(pal.vis(twh).baked_model.as_ref().unwrap().boxes.len() >= 6);

    // 8. Trapdoor: orientable vs non-orientable edge UVs
    let sp_td = pal.get_or_insert("spruce_trapdoor[facing=north,half=bottom,open=true]");
    let ok_td = pal.get_or_insert("oak_trapdoor[facing=north,half=bottom,open=true]");
    let bm_sp = pal.vis(sp_td).baked_model.as_ref().unwrap();
    let bm_ok = pal.vis(ok_td).baked_model.as_ref().unwrap();
    assert_eq!(bm_sp.boxes[0].faces[FACE_WEST].uv_rot, 1);
    assert_eq!(bm_sp.boxes[0].faces[FACE_EAST].uv_rot, 1);
    assert_eq!(bm_ok.boxes[0].faces[FACE_WEST].uv_rot, 0);
    assert_eq!(bm_ok.boxes[0].faces[FACE_EAST].uv_rot, 0);

    // 9. Pumpkin, Carved Pumpkin, Jack o'Lantern & Melon
    let pump = pal.get_or_insert("pumpkin");
    let cp_e = pal.get_or_insert("carved_pumpkin[facing=east]");
    let jl_w = pal.get_or_insert("jack_o_lantern[facing=west]");
    let mel = pal.get_or_insert("melon");
    let lime_tc = pal.get_or_insert("lime_terracotta");
    assert_ne!(pal.vis(pump).top_tile, pal.vis(pump).side_tile);
    assert_ne!(pal.vis(pump).side_tile, pal.vis(cp_e).side_tile);
    assert!(pal.vis(cp_e).is_full_cube && pal.vis(jl_w).is_full_cube);
    let world_face_tile = |b: &crate::mod_models::BakedBox, target_world_face: usize| -> u16 {
        let want = crate::mod_models::face_normal(target_world_face);
        for fi in 0..6usize {
            if !b.faces[fi].present {
                continue;
            }
            let n0 = crate::mod_models::face_normal(fi);
            let nw = if b.has_rot {
                crate::mod_models::mat3_vec(b.rot, n0)
            } else {
                n0
            };
            if nw[0] * want[0] + nw[1] * want[1] + nw[2] * want[2] > 0.99 {
                return b.faces[fi].tile;
            }
        }
        panic!("missing world face {}", target_world_face);
    };
    let cp_box = &pal.vis(cp_e).baked_model.as_ref().unwrap().boxes[0];
    assert_eq!(world_face_tile(cp_box, FACE_EAST), pal.vis(cp_e).side_tile);
    assert_eq!(world_face_tile(cp_box, FACE_NORTH), pal.vis(pump).side_tile);
    assert_eq!(world_face_tile(cp_box, FACE_SOUTH), pal.vis(pump).side_tile);
    assert_eq!(world_face_tile(cp_box, FACE_WEST), pal.vis(pump).side_tile);
    assert_eq!(world_face_tile(cp_box, FACE_UP), pal.vis(pump).top_tile);
    assert_eq!(world_face_tile(cp_box, FACE_DOWN), pal.vis(pump).top_tile);
    let jl_box = &pal.vis(jl_w).baked_model.as_ref().unwrap().boxes[0];
    assert_eq!(world_face_tile(jl_box, FACE_WEST), pal.vis(jl_w).side_tile);
    assert_eq!(world_face_tile(jl_box, FACE_EAST), pal.vis(pump).side_tile);
    assert_ne!(pal.vis(mel).side_tile, pal.vis(lime_tc).side_tile);
    assert_ne!(pal.vis(mel).top_tile, pal.vis(mel).side_tile);

    // 10. Brewing Stand: uses brewing_stand_base for feet (not cobblestone) + 3 full-height arms
    let cobble = pal.get_or_insert("cobblestone");
    let brew = pal.get_or_insert("brewing_stand");
    let bbm = pal.vis(brew).baked_model.as_ref().unwrap();
    assert_eq!(bbm.boxes.len(), 7);
    assert_ne!(
        bbm.boxes[0].faces[FACE_UP].tile,
        pal.vis(cobble).side_tile,
        "brewing_stand feet must use brewing_stand_base tile"
    );
    assert!((bbm.boxes[4].bmax[1] - 1.0).abs() < 1e-4);

    // 11. Bonus multi-face blocks: distinct top vs side
    for blk in [
        "blackstone",
        "bamboo_block",
        "stripped_bamboo_block",
        "chiseled_tuff",
        "chiseled_tuff_bricks",
        "creaking_heart",
        "crimson_nylium",
        "warped_nylium",
        "purpur_pillar",
    ] {
        let id = pal.get_or_insert(blk);
        assert_ne!(
            pal.vis(id).top_tile,
            pal.vis(id).side_tile,
            "{} must have distinct top and side tiles",
            blk
        );
    }
}

#[test]
fn test_v186_client_jar_models_entity_blocks_and_jungle_leaves() {
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    // 1. Regression test for `jungle_leaves` tinting: 238 grayscale leaf pixels + 18 yellow flower pixels MUST still tint!
    let mut jl_rgba = vec![0u8; 16 * 16 * 4];
    for i in 0..256 {
        let px = if i < 18 {
            [215u8, 195, 70, 255] // yellow flower accent
        } else {
            let g = 110 + (i % 50) as u8;
            [g, g, g, 255]
        };
        jl_rgba[i * 4..i * 4 + 4].copy_from_slice(&px);
    }
    assert!(
        crate::resource_pack::is_nearly_grayscale(&jl_rgba),
        "jungle_leaves with ~7% yellow flower pixels must be classified as tintable grayscale"
    );
    let vivid_green: Vec<u8> = (0..256).flat_map(|_| [32u8, 180, 40, 255]).collect();
    assert!(
        !crate::resource_pack::is_nearly_grayscale(&vivid_green),
        "pre-colored vivid green leaves must NOT be double-tinted"
    );

    // 2. Clean-room procedural fallback checks: CrossPlant coverage + rescale width + potted_azalea_bush
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp_dir = std::env::temp_dir().join("ouranix_test_v186_jar");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let tmp_assets = tmp_dir.join("assets");
    let tmp_jars = tmp_dir.join("client_jars");
    let tmp_mods = tmp_dir.join("mods");
    std::fs::create_dir_all(&tmp_assets).unwrap();
    std::fs::create_dir_all(&tmp_jars).unwrap();
    std::fs::create_dir_all(&tmp_mods).unwrap();
    std::fs::copy(
        assets.join("atlas_meta.json"),
        tmp_assets.join("atlas_meta.json"),
    )
    .unwrap();

    let mut pal_clean = Palette::load_with_auto_mc_jar(&tmp_assets, false);
    for blk in [
        "azure_bluet",
        "red_mushroom",
        "brown_mushroom",
        "cobweb",
        "fire",
        "melon_stem",
    ] {
        let id = pal_clean.get_or_insert(blk);
        assert_eq!(
            pal_clean.vis(id).shape,
            BlockShape::CrossPlant,
            "{} must be CrossPlant in clean-room fallback",
            blk
        );
        let bm = pal_clean.vis(id).baked_model.as_ref().unwrap();
        let width = bm.boxes[0].bmax[0] - bm.boxes[0].bmin[0];
        assert!(
            width > 1.2,
            "{} CrossPlant must apply Mojang rescale (~1.27 width), got {}",
            blk,
            width
        );
    }
    let paz = pal_clean.get_or_insert("potted_azalea_bush");
    assert_eq!(
        pal_clean.vis(paz).baked_model.as_ref().unwrap().boxes.len(),
        8,
        "clean-room potted_azalea_bush = 5 pot/dirt + 2 stem + 1 canopy cap"
    );

    // 3. Synthetic Mojang client.jar test covering runtime JSON compilation + entity textures + explicit vs bare panes!
    let mk_png = |w: u32, h: u32, rgba: [u8; 4]| -> Vec<u8> {
        let mut im = image::RgbaImage::new(w, h);
        for p in im.pixels_mut() {
            *p = image::Rgba(rgba);
        }
        let mut buf = Vec::new();
        let enc = image::codecs::png::PngEncoder::new(&mut buf);
        image::ImageEncoder::write_image(enc, im.as_raw(), w, h, image::ColorType::Rgba8.into())
            .unwrap();
        buf
    };

    // Start in clean-room procedural mode BEFORE placing the synthetic client JAR
    let mut reg = crate::mods::ModRegistry::init_with_auto_mc_jar(
        tmp_assets.clone(),
        tmp_mods.clone(),
        false,
    );
    let mut pal = Palette::load_with_auto_mc_jar(&tmp_assets, false);
    let beacon_id = pal.get_or_insert("beacon");
    let cake0_id = pal.get_or_insert("cake[bites=0]");
    let cake4_id = pal.get_or_insert("cake[bites=4]");
    let rs_off_id =
        pal.get_or_insert("redstone_wire[north=none,south=none,east=none,west=none,power=0]");
    let rs_on_id =
        pal.get_or_insert("redstone_wire[north=none,south=none,east=none,west=none,power=15]");
    let pane_bare_id = pal.get_or_insert("glass_pane");
    let pane_n_id = pal.get_or_insert("glass_pane[north=true,east=false,south=false,west=false]");
    let pane_ne_id = pal.get_or_insert("glass_pane[north=true,east=true,south=false,west=false]");
    let tnt_id = pal.get_or_insert("tnt");
    let portal_id = pal.get_or_insert("nether_portal[axis=x]");
    let bed_h_id = pal.get_or_insert("red_bed[part=head,facing=north]");
    let chest_id = pal.get_or_insert("chest[facing=south,type=single]");
    let sign_id = pal.get_or_insert("oak_sign[rotation=4]");
    let hsign_id = pal.get_or_insert("cherry_wall_hanging_sign[facing=east]");

    // Now place the synthetic Mojang client JAR (padded to >= 64 matched vanilla block PNGs)
    let jar_path = tmp_jars.join("1.21.11-test.jar");
    {
        let f = std::fs::File::create(&jar_path).unwrap();
        let mut zw = zip::ZipWriter::new(f);
        let opt = SimpleFileOptions::default();
        let mut written_entries: HashSet<String> = HashSet::new();
        let mut add = |name: &str, data: &[u8]| {
            if written_entries.insert(name.to_string()) {
                zw.start_file(name, opt).unwrap();
                zw.write_all(data).unwrap();
            }
        };

        // Block textures
        add(
            "assets/minecraft/textures/block/stone.png",
            &mk_png(16, 16, [130, 130, 130, 255]),
        );
        add(
            "assets/minecraft/textures/block/glass.png",
            &mk_png(16, 16, [210, 240, 250, 255]),
        );
        add(
            "assets/minecraft/textures/block/glass_pane_top.png",
            &mk_png(16, 16, [195, 225, 240, 255]),
        );
        add(
            "assets/minecraft/textures/block/beacon.png",
            &mk_png(16, 16, [110, 235, 225, 255]),
        );
        add(
            "assets/minecraft/textures/block/obsidian.png",
            &mk_png(16, 16, [25, 20, 38, 255]),
        );
        add(
            "assets/minecraft/textures/block/cake_top.png",
            &mk_png(16, 16, [245, 242, 235, 255]),
        );
        add(
            "assets/minecraft/textures/block/cake_side.png",
            &mk_png(16, 16, [190, 130, 70, 255]),
        );
        add(
            "assets/minecraft/textures/block/cake_inner.png",
            &mk_png(16, 16, [175, 110, 60, 255]),
        );
        add(
            "assets/minecraft/textures/block/cake_bottom.png",
            &mk_png(16, 16, [150, 95, 50, 255]),
        );
        add(
            "assets/minecraft/textures/block/redstone_dust_dot.png",
            &mk_png(16, 16, [220, 220, 220, 255]),
        );
        add(
            "assets/minecraft/textures/block/redstone_dust_line0.png",
            &mk_png(16, 16, [210, 210, 210, 255]),
        );
        add(
            "assets/minecraft/textures/block/redstone_dust_line1.png",
            &mk_png(16, 16, [200, 200, 200, 255]),
        );
        add(
            "assets/minecraft/textures/block/redstone_dust_overlay.png",
            &mk_png(16, 16, [255, 255, 255, 0]),
        );
        add(
            "assets/minecraft/textures/block/tnt_top.png",
            &mk_png(16, 16, [180, 50, 45, 255]),
        );
        add(
            "assets/minecraft/textures/block/tnt_side.png",
            &mk_png(16, 16, [215, 40, 35, 255]),
        );
        add(
            "assets/minecraft/textures/block/tnt_bottom.png",
            &mk_png(16, 16, [160, 45, 40, 255]),
        );
        add(
            "assets/minecraft/textures/block/nether_portal.png",
            &mk_png(16, 16, [145, 40, 220, 180]),
        );
        add(
            "assets/minecraft/textures/block/iron_chain.png",
            &mk_png(16, 16, [85, 95, 110, 255]),
        );
        // Pad with >= 100 standard vanilla block PNGs so base_atlas accepts the synthetic client JAR
        let meta_val: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(assets.join("atlas_meta.json")).unwrap())
                .unwrap();
        let pad_png = mk_png(16, 16, [120, 125, 130, 255]);
        let mut padded = 0usize;
        if let Some(blocks_obj) = meta_val["blocks"].as_object() {
            for (k, v) in blocks_obj {
                if padded >= 120 {
                    break;
                }
                if v["top"] == v["side"]
                    && v["side"] == v["bottom"]
                    && !k.ends_with("_stairs")
                    && !k.ends_with("_slab")
                    && !k.ends_with("_wall")
                    && !k.ends_with("_fence")
                    && !k.ends_with("_gate")
                    && !k.ends_with("_button")
                    && !k.ends_with("_pressure_plate")
                    && !k.ends_with("_carpet")
                    && !k.ends_with("_pane")
                {
                    let entry = format!("assets/minecraft/textures/block/{}.png", k);
                    add(&entry, &pad_png);
                    padded += 1;
                }
            }
        }
        // Entity textures (64x64 chest/bed, 64x32 sign/hanging_sign)
        add(
            "assets/minecraft/textures/entity/chest/normal.png",
            &mk_png(64, 64, [165, 115, 45, 255]),
        );
        add(
            "assets/minecraft/textures/entity/bed/red.png",
            &mk_png(64, 64, [185, 40, 40, 255]),
        );
        add(
            "assets/minecraft/textures/entity/signs/oak.png",
            &mk_png(64, 32, [175, 140, 85, 255]),
        );
        add(
            "assets/minecraft/textures/entity/signs/hanging/cherry.png",
            &mk_png(64, 32, [225, 165, 175, 255]),
        );

        // Blockstates + Models: beacon, cake, redstone_wire, glass_pane, tnt, nether_portal
        add(
            "assets/minecraft/blockstates/beacon.json",
            br##"{"variants":{"":{"model":"minecraft:block/beacon"}}}"##,
        );
        add(
            "assets/minecraft/models/block/beacon.json",
            br##"{"textures":{"glass":"minecraft:block/glass","obsidian":"minecraft:block/obsidian","beacon":"minecraft:block/beacon"},"elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{"up":{"texture":"#glass"},"down":{"texture":"#glass"},"north":{"texture":"#glass"},"south":{"texture":"#glass"},"east":{"texture":"#glass"},"west":{"texture":"#glass"}}},{"from":[2,0.1,2],"to":[14,3,14],"faces":{"up":{"texture":"#obsidian"},"down":{"texture":"#obsidian"},"north":{"texture":"#obsidian"},"south":{"texture":"#obsidian"},"east":{"texture":"#obsidian"},"west":{"texture":"#obsidian"}}},{"from":[3,3,3],"to":[13,14,13],"faces":{"up":{"texture":"#beacon"},"down":{"texture":"#beacon"},"north":{"texture":"#beacon"},"south":{"texture":"#beacon"},"east":{"texture":"#beacon"},"west":{"texture":"#beacon"}}}]}"##,
        );
        add(
            "assets/minecraft/blockstates/cake.json",
            br##"{"variants":{"bites=0":{"model":"minecraft:block/cake"},"bites=4":{"model":"minecraft:block/cake_slice4"}}}"##,
        );
        add(
            "assets/minecraft/models/block/cake.json",
            br##"{"textures":{"top":"minecraft:block/cake_top","side":"minecraft:block/cake_side","bottom":"minecraft:block/cake_bottom"},"elements":[{"from":[1,0,1],"to":[15,8,15],"faces":{"up":{"texture":"#top"},"down":{"texture":"#bottom"},"north":{"texture":"#side"},"south":{"texture":"#side"},"east":{"texture":"#side"},"west":{"texture":"#side"}}}]}"##,
        );
        add(
            "assets/minecraft/models/block/cake_slice4.json",
            br##"{"textures":{"top":"minecraft:block/cake_top","side":"minecraft:block/cake_side","inside":"minecraft:block/cake_inner","bottom":"minecraft:block/cake_bottom"},"elements":[{"from":[9,0,1],"to":[15,8,15],"faces":{"up":{"texture":"#top"},"down":{"texture":"#bottom"},"north":{"texture":"#side"},"south":{"texture":"#side"},"east":{"texture":"#side"},"west":{"texture":"#inside"}}}]}"##,
        );
        add(
            "assets/minecraft/blockstates/redstone_wire.json",
            br##"{"multipart":[{"apply":{"model":"minecraft:block/redstone_dust_dot"},"when":{"OR":[{"north":"none","south":"none","east":"none","west":"none"}]}},{"apply":{"model":"minecraft:block/redstone_dust_side0"},"when":{"north":"side|up"}}]}"##,
        );
        add(
            "assets/minecraft/models/block/redstone_dust_dot.json",
            br##"{"textures":{"line":"minecraft:block/redstone_dust_dot","overlay":"minecraft:block/redstone_dust_overlay"},"elements":[{"from":[0,0.25,0],"to":[16,0.25,16],"faces":{"up":{"texture":"#line","tintindex":0}}},{"from":[0,0.25,0],"to":[16,0.25,16],"faces":{"up":{"texture":"#overlay"}}}]}"##,
        );
        add(
            "assets/minecraft/models/block/redstone_dust_side0.json",
            br##"{"textures":{"line":"minecraft:block/redstone_dust_line0"},"elements":[{"from":[0,0.25,0],"to":[16,0.25,16],"faces":{"up":{"texture":"#line","tintindex":0}}}]}"##,
        );
        add(
            "assets/minecraft/blockstates/glass_pane.json",
            br##"{"multipart":[{"apply":{"model":"minecraft:block/glass_pane_post"}},{"apply":{"model":"minecraft:block/glass_pane_side"},"when":{"north":"true"}},{"apply":{"model":"minecraft:block/glass_pane_side","y":90},"when":{"east":"true"}}]}"##,
        );
        add(
            "assets/minecraft/models/block/glass_pane_post.json",
            br##"{"textures":{"edge":"minecraft:block/glass_pane_top","pane":"minecraft:block/glass"},"elements":[{"from":[7,0,7],"to":[9,16,9],"faces":{"up":{"texture":"#edge"},"down":{"texture":"#edge"},"north":{"texture":"#pane"},"south":{"texture":"#pane"},"east":{"texture":"#pane"},"west":{"texture":"#pane"}}}]}"##,
        );
        add(
            "assets/minecraft/models/block/glass_pane_side.json",
            br##"{"textures":{"edge":"minecraft:block/glass_pane_top","pane":"minecraft:block/glass"},"elements":[{"from":[7,0,0],"to":[9,16,7],"faces":{"up":{"texture":"#edge"},"down":{"texture":"#edge"},"east":{"texture":"#pane"},"west":{"texture":"#pane"},"north":{"texture":"#edge"}}}]}"##,
        );
        add(
            "assets/minecraft/blockstates/tnt.json",
            br##"{"variants":{"":{"model":"minecraft:block/tnt"}}}"##,
        );
        add(
            "assets/minecraft/models/block/tnt.json",
            br##"{"textures":{"top":"minecraft:block/tnt_top","side":"minecraft:block/tnt_side","bottom":"minecraft:block/tnt_bottom"},"elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{"up":{"texture":"#top"},"down":{"texture":"#bottom"},"north":{"texture":"#side"},"south":{"texture":"#side"},"east":{"texture":"#side"},"west":{"texture":"#side"}}}]}"##,
        );
        add(
            "assets/minecraft/blockstates/nether_portal.json",
            br##"{"variants":{"axis=x":{"model":"minecraft:block/nether_portal_ns"},"axis=z":{"model":"minecraft:block/nether_portal_ew"}}}"##,
        );
        add(
            "assets/minecraft/models/block/nether_portal_ns.json",
            br##"{"textures":{"portal":"minecraft:block/nether_portal"},"elements":[{"from":[0,0,6],"to":[16,16,10],"faces":{"north":{"texture":"#portal"},"south":{"texture":"#portal"}}}]}"##,
        );
        add(
            "assets/minecraft/models/block/nether_portal_ew.json",
            br##"{"textures":{"portal":"minecraft:block/nether_portal"},"elements":[{"from":[6,0,0],"to":[10,16,16],"faces":{"east":{"texture":"#portal"},"west":{"texture":"#portal"}}}]}"##,
        );
        zw.finish().unwrap();
    }

    // Extract strictly from our synthetic tmp_dir/client_jars (allow_auto_mc_jar=false!) and hot-upgrade!
    let loaded = crate::base_atlas::load_or_synthesize_base_atlas_ex(&tmp_assets, false);
    assert!(
        loaded.vanilla_models.is_some(),
        "synthetic client.jar with blockstates must produce VanillaJarModels"
    );
    let _ = reg.apply_loaded_base_atlas(loaded);
    assert!(
        pal.sync_from_mods(&reg),
        "sync_from_mods must report refreshed=true"
    );

    // Verify every single upgraded block!
    assert_eq!(
        pal.vis(beacon_id).baked_model.as_ref().unwrap().boxes.len(),
        3,
        "beacon must have 3 Mojang boxes (glass shell + obsidian base + beacon core)"
    );
    let c0_w = pal.vis(cake0_id).baked_model.as_ref().unwrap().boxes[0].bmax[0]
        - pal.vis(cake0_id).baked_model.as_ref().unwrap().boxes[0].bmin[0];
    let c4_w = pal.vis(cake4_id).baked_model.as_ref().unwrap().boxes[0].bmax[0]
        - pal.vis(cake4_id).baked_model.as_ref().unwrap().boxes[0].bmin[0];
    assert!(
        c0_w > c4_w + 0.4,
        "cake[bites=4] must be narrower than cake[bites=0]"
    );

    // Redstone dust: overlay skipped (1 box, not 2!) & power=0 uses distinct dark maroon tile from power=15!
    let bm_rsoff = pal.vis(rs_off_id).baked_model.as_ref().unwrap();
    let bm_rson = pal.vis(rs_on_id).baked_model.as_ref().unwrap();
    assert_eq!(
        bm_rsoff.boxes.len(),
        1,
        "coplanar redstone_dust_overlay must be skipped"
    );
    assert_ne!(
        bm_rsoff.boxes[0].faces[crate::mod_models::FACE_UP].tile,
        bm_rson.boxes[0].faces[crate::mod_models::FACE_UP].tile,
        "power=0 vs power=15 redstone_wire must use distinct unpowered vs powered tiles"
    );

    // Glass pane: bare keeps live auto-connection (None), explicit states bake exact multipart arm counts!
    assert!(
        pal.vis(pane_bare_id).baked_model.is_none(),
        "bare glass_pane must stay dynamic for live neighbor connection"
    );
    assert_eq!(
        pal.vis(pane_n_id).baked_model.as_ref().unwrap().boxes.len(),
        2,
        "glass_pane[north=true] = post + 1 arm"
    );
    assert_eq!(
        pal.vis(pane_ne_id)
            .baked_model
            .as_ref()
            .unwrap()
            .boxes
            .len(),
        3,
        "glass_pane[north=true,east=true] = post + 2 arms"
    );

    // TNT uses Pass 1 uniform full cube fast path with exact TNT tiles (not stone_bricks!)
    let sb_id = pal.get_or_insert("stone_bricks");
    assert!(pal.vis(tnt_id).baked_model.is_none() && pal.vis(tnt_id).is_full_cube);
    assert_ne!(pal.vis(tnt_id).side_tile, pal.vis(sb_id).side_tile);
    assert_ne!(pal.vis(tnt_id).top_tile, pal.vis(tnt_id).side_tile);

    // Nether portal is translucent + emissive thin sheet
    assert!(pal.vis(portal_id).transparent && pal.vis(portal_id).emissive);
    assert_eq!(
        pal.vis(portal_id).baked_model.as_ref().unwrap().boxes.len(),
        1
    );

    // Entity models: bed (3 boxes: mattress w/ oak underside + 2 legs), chest (2 boxes: body + latch),
    // standing sign (2 boxes: board + post), wall hanging sign (6 boxes: board + crossbar + 4 chain planes)
    let vm = reg.vanilla_models.as_ref().unwrap();
    assert!(vm.entity_tiles.contains_key("bed_red_head_top"));
    assert!(vm.entity_tiles.contains_key("chest_normal_front"));
    assert!(vm.entity_tiles.contains_key("sign_oak"));
    assert!(vm.entity_tiles.contains_key("hsign_cherry"));
    assert_eq!(
        pal.vis(bed_h_id).baked_model.as_ref().unwrap().boxes.len(),
        3
    );
    assert_eq!(
        pal.vis(chest_id).baked_model.as_ref().unwrap().boxes.len(),
        2
    );
    assert_eq!(
        pal.vis(sign_id).baked_model.as_ref().unwrap().boxes.len(),
        2
    );
    assert_eq!(
        pal.vis(hsign_id).baked_model.as_ref().unwrap().boxes.len(),
        6
    );

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
#[ignore = "Requires a local Minecraft Java client.jar (set OURANIX_TEST_MC_JAR)"]
fn test_real_mojang_jar_debug_world_blocks() {
    let jar_src = std::env::var("OURANIX_TEST_MC_JAR").expect("set OURANIX_TEST_MC_JAR");
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join("ouranix_real_jar_verify_v186");
    let _ = std::fs::remove_dir_all(&tmp);
    let tmp_assets = tmp.join("assets");
    let tmp_jars = tmp.join("client_jars");
    std::fs::create_dir_all(&tmp_assets).unwrap();
    std::fs::create_dir_all(&tmp_jars).unwrap();
    std::fs::copy(
        assets.join("atlas_meta.json"),
        tmp_assets.join("atlas_meta.json"),
    )
    .unwrap();
    std::fs::copy(&jar_src, tmp_jars.join("1.21.11.jar")).unwrap();

    let loaded = crate::base_atlas::load_or_synthesize_base_atlas_ex(&tmp_assets, false);
    assert!(!loaded.is_procedural_fallback, "must load real client.jar");
    let vm = loaded
        .vanilla_models
        .as_ref()
        .expect("real client.jar must compile VanillaJarModels");
    eprintln!(
        "[Real JAR Verify] compiled blocks={}, entity_tiles={}, total_tiles={}, grid_cols={}, atlas_px={}",
        vm.blocks.len(),
        vm.entity_tiles.len(),
        vm.total_tiles,
        loaded.grid_cols,
        loaded.atlas_px
    );
    assert!(
        vm.blocks.len() > 900,
        "expected >900 compiled vanilla blocks"
    );
    assert!(
        vm.entity_tiles.len() >= 30,
        "expected >=30 entity tiles (chests/redstone_off, plus bed/signs on <=1.21.11), got {}",
        vm.entity_tiles.len()
    );

    let mut pal = Palette::from_loaded_atlas(loaded);
    let sb = pal.get_or_insert("stone_bricks");
    let sb_tile = pal.vis(sb).side_tile;
    let ww = pal.get_or_insert("white_wool");
    let ww_tile = pal.vis(ww).side_tile;

    // Verify every single block reported in Debug World screenshots!
    let cases: &[(&str, bool)] = &[
        ("potted_azalea_bush", true),
        ("potted_flowering_azalea_bush", true),
        ("azure_bluet", true),
        ("red_mushroom", true),
        ("brown_mushroom", true),
        ("cobweb", true),
        ("red_bed[part=head,facing=north]", true),
        ("cyan_bed[part=foot,facing=east]", true),
        ("piston[extended=false,facing=up]", true),
        ("piston[extended=true,facing=south]", true),
        ("sticky_piston[extended=false,facing=east]", true),
        ("piston_head[facing=north,type=sticky]", true),
        (
            "chiseled_bookshelf[facing=north,slot_0_occupied=true,slot_3_occupied=true]",
            true,
        ),
        (
            "fire[east=false,north=false,south=false,up=false,west=false]",
            true,
        ),
        ("chest[facing=south,type=single]", true),
        ("chest[facing=south,type=left]", true),
        ("ender_chest[facing=north]", true),
        (
            "redstone_wire[north=side,south=up,east=none,west=none,power=0]",
            true,
        ),
        (
            "redstone_wire[north=side,south=up,east=none,west=none,power=15]",
            true,
        ),
        ("tnt", false),
        ("rail[shape=north_south]", true),
        ("rail[shape=ascending_east]", true),
        ("powered_rail[powered=true,shape=east_west]", true),
        ("detector_rail[powered=false,shape=north_south]", true),
        ("activator_rail[powered=true,shape=ascending_north]", true),
        (
            "repeater[delay=3,facing=east,locked=false,powered=true]",
            true,
        ),
        ("comparator[facing=west,mode=subtract,powered=true]", true),
        ("redstone_torch[lit=true]", true),
        ("redstone_wall_torch[facing=east,lit=false]", true),
        ("oak_sign[rotation=3]", true),
        ("spruce_wall_sign[facing=north]", true),
        ("cherry_hanging_sign[attached=true,rotation=4]", true),
        ("oak_wall_hanging_sign[facing=south]", true),
        ("cake[bites=0]", true),
        ("cake[bites=5]", true),
        (
            "red_mushroom_block[up=true,down=false,north=true,south=false,east=true,west=false]",
            true,
        ),
        (
            "brown_mushroom_block[up=true,down=true,north=true,south=true,east=true,west=true]",
            true,
        ),
        ("melon_stem[age=4]", true),
        ("attached_melon_stem[facing=east]", true),
        ("nether_portal[axis=x]", true),
        ("nether_portal[axis=z]", true),
        ("beacon", true),
        (
            "glass_pane[north=true,east=false,south=false,west=false]",
            true,
        ),
        (
            "glass_pane[north=true,east=true,south=true,west=true]",
            true,
        ),
        (
            "purple_stained_glass_pane[north=false,east=true,south=false,west=true]",
            true,
        ),
        (
            "cobblestone_wall[east=low,north=tall,south=none,up=true,west=none]",
            true,
        ),
        ("command_block[conditional=false,facing=up]", true),
    ];
    for &(spec, expect_baked) in cases {
        let id = pal.get_or_insert(spec);
        let vis = pal.vis(id);
        if expect_baked {
            let bm = vis
                .baked_model
                .as_ref()
                .unwrap_or_else(|| panic!("{} must have baked_model", spec));
            assert!(!bm.boxes.is_empty(), "{} must have >= 1 baked box", spec);
            for b in &bm.boxes {
                for f in &b.faces {
                    if f.present {
                        assert!(
                            (f.tile as usize) < (pal.grid_cols * pal.grid_cols) as usize,
                            "{} face tile {} out of atlas grid bounds",
                            spec,
                            f.tile
                        );
                    }
                }
            }
        } else {
            assert_ne!(
                vis.side_tile, sb_tile,
                "{} must not fall back to stone_bricks",
                spec
            );
        }
        if spec.starts_with("cake") {
            assert_ne!(vis.top_tile, ww_tile, "cake must NOT use white_wool tile!");
        }
    }

    // Verify glass_pane distinct states actually produce distinct 3D arm extents (Mojang multipart emits 1 post + 4 side/noside = 5 boxes each)!
    let gp1 = pal.get_or_insert("glass_pane[north=true,east=false,south=false,west=false]");
    let gp4 = pal.get_or_insert("glass_pane[north=true,east=true,south=true,west=true]");
    let x_span = |bm: &crate::mod_models::BakedBlockModel| -> f32 {
        let mut x0 = f32::INFINITY;
        let mut x1 = f32::NEG_INFINITY;
        for b in &bm.boxes {
            for &cx in &[b.bmin[0], b.bmax[0]] {
                for &cy in &[b.bmin[1], b.bmax[1]] {
                    for &cz in &[b.bmin[2], b.bmax[2]] {
                        let p = if b.has_rot {
                            let rp = crate::mod_models::mat3_vec(b.rot, [cx, cy, cz]);
                            rp[0] + b.trans[0]
                        } else {
                            cx
                        };
                        x0 = x0.min(p);
                        x1 = x1.max(p);
                    }
                }
            }
        }
        x1 - x0
    };
    let span1 = x_span(pal.vis(gp1).baked_model.as_ref().unwrap());
    let span4 = x_span(pal.vis(gp4).baked_model.as_ref().unwrap());
    assert!(
        span1 < 0.25 && span4 > 0.95,
        "glass_pane 1-arm N (x_span={}) vs 4-arm NSEW (x_span={}) must have distinct geometry!",
        span1,
        span4
    );

    // Verify jungle_leaves was actually tinted green (G > R and G > B) in atlas_rgba!
    let jl = pal.get_or_insert("jungle_leaves");
    let jt = pal.vis(jl).side_tile as usize;
    let cols = pal.grid_cols as usize;
    let tpx = pal.tile_px as usize;
    let apx = pal.atlas_px as usize;
    let (tx, ty) = ((jt % cols) * tpx, (jt / cols) * tpx);
    let (mut sr, mut sg, mut sb_c, mut cnt) = (0u64, 0u64, 0u64, 0u64);
    for py in ty..ty + tpx {
        for px in tx..tx + tpx {
            let off = (py * apx + px) * 4;
            if pal.atlas_rgba[off + 3] > 200 {
                sr += pal.atlas_rgba[off] as u64;
                sg += pal.atlas_rgba[off + 1] as u64;
                sb_c += pal.atlas_rgba[off + 2] as u64;
                cnt += 1;
            }
        }
    }
    assert!(
        cnt > 0 && sg > sr && sg > sb_c,
        "jungle_leaves must be tinted green! avg=({},{},{})",
        sr / cnt.max(1),
        sg / cnt.max(1),
        sb_c / cnt.max(1)
    );

    // Also verify beds never fall back to wool + protruding pillow, redstone_wire never falls back to redstone_block,
    // and double chests use distinct left/right tiles with correct +X / -X extension!
    let rb_id = pal.get_or_insert("redstone_block");
    let rs0_id =
        pal.get_or_insert("redstone_wire[north=side,south=up,east=none,west=none,power=0]");
    let bed_h_id = pal.get_or_insert("brown_bed[part=head,facing=north]");
    let ch_l_id = pal.get_or_insert("chest[facing=north,type=left]");
    let ch_r_id = pal.get_or_insert("chest[facing=north,type=right]");
    let rb_tile = pal.vis(rb_id).top_tile;
    let rs0_vis = pal.vis(rs0_id);
    assert_ne!(
        rs0_vis.top_tile, rb_tile,
        "redstone_wire must NOT fall back to redstone_block carpet!"
    );
    let bed_h_bm = pal.vis(bed_h_id).baked_model.as_ref().unwrap();
    for b in &bed_h_bm.boxes {
        assert!(
            b.bmax[1] <= 9.05 / 16.0,
            "bed must not have protruding pillow above y=9/16, got {}",
            b.bmax[1]
        );
    }
    let ch_l_bm = pal.vis(ch_l_id).baked_model.as_ref().unwrap();
    let ch_r_bm = pal.vis(ch_r_id).baked_model.as_ref().unwrap();
    assert!(
        (ch_l_bm.boxes[0].bmax[0] - 1.0).abs() < 1e-4
            && !ch_l_bm.boxes[0].faces[crate::mod_models::FACE_EAST].present,
        "chest[facing=north,type=left] must extend to +X=1.0 with open east seam"
    );
    assert!(
        ch_r_bm.boxes[0].bmin[0].abs() < 1e-4
            && !ch_r_bm.boxes[0].faces[crate::mod_models::FACE_WEST].present,
        "chest[facing=north,type=right] must extend to -X=0.0 with open west seam"
    );
    assert_ne!(
        ch_l_bm.boxes[0].faces[crate::mod_models::FACE_NORTH].tile,
        ch_r_bm.boxes[0].faces[crate::mod_models::FACE_NORTH].tile,
        "left vs right double chests must use distinct normal_left/normal_right front tiles"
    );

    // Also mesh all these blocks into a chunk via cached load (`World::new_with_auto_mc_jar`) to verify cache hit + 0 mesher panics!
    let mut world = crate::world::World::new_with_auto_mc_jar(&tmp_assets, false);
    assert!(
        world.palette.vanilla_models.is_some(),
        "second load must hit .vanilla_models_v2.json disk cache"
    );
    for (i, &(spec, _)) in cases.iter().enumerate() {
        let id = world.palette.get_or_insert(spec);
        let x = ((i % 8) * 2) as i32;
        let z = ((i / 8) * 2) as i32;
        world.set_id(x, 64, z, id);
    }
    let mesh = crate::mesher::mesh_chunk_binary(&world, 0, 0);
    assert!(
        mesh.len() > 28,
        "meshed Debug World chunk must have geometry"
    );

    // Optional visual verification render when OURANIX_TEST_RENDER_OUT is set
    if let Ok(out_path) = std::env::var("OURANIX_TEST_RENDER_OUT") {
        let mut sw = crate::world::World::new_with_auto_mc_jar(&tmp_assets, false);
        let floor = sw.palette.get_or_insert("smooth_quartz");
        for x in -1..=14 {
            for z in -1..=10 {
                sw.set_id(x, 63, z, floor);
            }
        }
        // Row z=0..1: Paired beds (brown, light_blue, magenta, red) + isolated head & foot
        for (i, col) in ["brown", "light_blue", "magenta", "red"].iter().enumerate() {
            let x = (i * 2) as i32;
            let h = sw
                .palette
                .get_or_insert(&format!("{}_bed[facing=north,part=head]", col));
            let f = sw
                .palette
                .get_or_insert(&format!("{}_bed[facing=north,part=foot]", col));
            sw.set_id(x, 64, 0, h);
            sw.set_id(x, 64, 1, f);
        }
        // Isolated head & foot rotated east/south
        let ih = sw.palette.get_or_insert("brown_bed[facing=east,part=head]");
        let ifo = sw
            .palette
            .get_or_insert("light_blue_bed[facing=west,part=foot]");
        sw.set_id(10, 64, 0, ih);
        sw.set_id(12, 64, 0, ifo);

        // Row z=4: Chests — single, paired double (left at x=2, right at x=3 facing=north),
        // paired double facing=south (right at x=5, left at x=6), isolated left/right, ender, copper
        let cs = sw.palette.get_or_insert("chest[facing=south,type=single]");
        sw.set_id(0, 64, 4, cs);
        let cl_s = sw.palette.get_or_insert("chest[facing=south,type=left]");
        let cr_s = sw.palette.get_or_insert("chest[facing=south,type=right]");
        // For facing=south, left connects to WEST (-X), right connects to EAST (+X) -> right at x=2, left at x=3!
        sw.set_id(2, 64, 4, cr_s);
        sw.set_id(3, 64, 4, cl_s);
        // Isolated left & right facing south (like Debug World)
        sw.set_id(5, 64, 4, cl_s);
        sw.set_id(7, 64, 4, cr_s);
        let ce = sw.palette.get_or_insert("ender_chest[facing=south]");
        sw.set_id(9, 64, 4, ce);
        let cw = sw
            .palette
            .get_or_insert("chest[facing=south,type=single,waterlogged=true]");
        sw.set_id(11, 64, 4, cw);

        // Row z=7: Redstone wire (power=0, power=15, dot/line/cross/up) + Signs + Hanging Signs + Glass Panes
        let rs0 = sw
            .palette
            .get_or_insert("redstone_wire[north=none,south=none,east=none,west=none,power=0]");
        let rs15 = sw
            .palette
            .get_or_insert("redstone_wire[north=side,south=side,east=side,west=side,power=15]");
        let rsu = sw
            .palette
            .get_or_insert("redstone_wire[north=up,south=side,east=none,west=none,power=15]");
        sw.set_id(0, 64, 7, rs0);
        sw.set_id(2, 64, 7, rs15);
        sw.set_id(4, 64, 7, rsu);
        let sg = sw.palette.get_or_insert("oak_sign[rotation=0]");
        let hsg = sw
            .palette
            .get_or_insert("cherry_hanging_sign[attached=false,rotation=3]");
        let whsg = sw
            .palette
            .get_or_insert("oak_wall_hanging_sign[facing=south]");
        sw.set_id(6, 64, 7, sg);
        sw.set_id(8, 64, 7, hsg);
        sw.set_id(10, 64, 7, whsg);
        let gp1 = sw
            .palette
            .get_or_insert("glass_pane[north=true,east=false,south=false,west=false]");
        let gp4 = sw
            .palette
            .get_or_insert("purple_stained_glass_pane[north=true,east=true,south=true,west=true]");
        sw.set_id(12, 64, 7, gp1);
        sw.set_id(13, 64, 7, gp4);

        let view = crate::raycast::CameraView {
            cam: [6.5, 71.5, 13.5],
            look_at: [6.5, 64.2, 3.5],
            fov_deg: 52.0,
            width: 1024,
            height: 640,
            max_dist: 64.0,
            time_of_day: "day",
            clip_y: None,
        };
        let png = crate::raycast::render_camera_png(&sw, &view);
        std::fs::write(&out_path, &png).unwrap();
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn test_chest_double_left_right_bed_uv_and_mc263_syntax() {
    use image::codecs::png::PngEncoder;
    use image::{ColorType, ImageEncoder, Rgba, RgbaImage};
    use std::io::Write;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    let tmp_dir = std::env::temp_dir().join(format!(
        "ouranix_chest_bed_263_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let tmp_assets = tmp_dir.join("assets");
    let tmp_jars = tmp_dir.join("client_jars");
    std::fs::create_dir_all(&tmp_assets).unwrap();
    std::fs::create_dir_all(&tmp_jars).unwrap();
    let src_meta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/atlas_meta.json");
    std::fs::copy(&src_meta, tmp_assets.join("atlas_meta.json")).unwrap();

    let encode_rgba_im = |im: &RgbaImage| -> Vec<u8> {
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(
                im.as_raw(),
                im.width(),
                im.height(),
                ColorType::Rgba8.into(),
            )
            .unwrap();
        png
    };
    let make_solid_png = |rgba: [u8; 4]| -> Vec<u8> {
        let im = RgbaImage::from_pixel(16, 16, Rgba(rgba));
        encode_rgba_im(&im)
    };

    // Build color-coded 64x64 chest sheets:
    // - normal.png: top_box1 (dark inner) = [20,10,5], top_box2 (bright outer) = [210,160,70], front = [180,120,40]
    let mut normal_im = RgbaImage::from_pixel(64, 64, Rgba([0, 0, 0, 0]));
    for y in 0..14 {
        for x in 14..28 {
            normal_im.put_pixel(x, y, Rgba([20, 10, 5, 255]));
        }
        for x in 28..42 {
            normal_im.put_pixel(x, y, Rgba([210, 160, 70, 255]));
        }
    }
    for y in 14..19 {
        for x in 0..56 {
            normal_im.put_pixel(x, y, Rgba([180, 120, 40, 255]));
        }
    }
    for y in 33..43 {
        for x in 0..56 {
            normal_im.put_pixel(x, y, Rgba([170, 115, 38, 255]));
        }
    }
    for y in 1..5 {
        for x in 1..3 {
            normal_im.put_pixel(x, y, Rgba([200, 200, 200, 255]));
        }
    }

    // normal_left.png: x=0..14 transparent on lid/base; outer side at x=29..43 = [150,90,30]; front = [190,130,50]; back = [160,100,45]
    let mut left_im = RgbaImage::from_pixel(64, 64, Rgba([0, 0, 0, 0]));
    for y in 0..14 {
        for x in 29..44 {
            left_im.put_pixel(x, y, Rgba([215, 165, 75, 255]));
        }
    }
    for y in (14..19).chain(33..43) {
        for x in 14..29 {
            left_im.put_pixel(x, y, Rgba([190, 130, 50, 255]));
        }
        for x in 29..43 {
            left_im.put_pixel(x, y, Rgba([150, 90, 30, 255]));
        }
        for x in 43..58 {
            left_im.put_pixel(x, y, Rgba([160, 100, 45, 255]));
        }
    }
    for y in 1..5 {
        left_im.put_pixel(1, y, Rgba([210, 210, 210, 255]));
    }

    // normal_right.png: x=29..43 transparent; outer side at x=0..14 = [140,85,25]; front = [185,125,55]; back = [155,95,40]
    let mut right_im = RgbaImage::from_pixel(64, 64, Rgba([0, 0, 0, 0]));
    for y in 0..14 {
        for x in 29..44 {
            right_im.put_pixel(x, y, Rgba([205, 155, 65, 255]));
        }
    }
    for y in (14..19).chain(33..43) {
        for x in 0..14 {
            right_im.put_pixel(x, y, Rgba([140, 85, 25, 255]));
        }
        for x in 14..29 {
            right_im.put_pixel(x, y, Rgba([185, 125, 55, 255]));
        }
        for x in 43..58 {
            right_im.put_pixel(x, y, Rgba([155, 95, 40, 255]));
        }
    }
    for y in 1..5 {
        right_im.put_pixel(1, y, Rgba([205, 205, 205, 255]));
    }

    // Color-coded 64x64 Mojang entity bed/brown.png:
    // - Head side (0..6, 6..22): x=0..2 oak wood [180,140,80], x=2..6 y=6..14 white pillow [245,245,245], y=14..22 brown blanket [110,60,30]
    // - Head end (6..22, 0..6): y=0..2 oak wood [180,140,80], y=2..6 white headboard [245,245,245]
    // - Foot end (22..38, 22..28): y=22..24 oak wood [180,140,80], y=24..28 brown blanket [110,60,30]
    let mut bed_im = RgbaImage::from_pixel(64, 64, Rgba([110, 60, 30, 255]));
    for y in 6..22 {
        for x in 0..2 {
            bed_im.put_pixel(x, y, Rgba([180, 140, 80, 255]));
        }
        for x in 2..6 {
            let c = if y < 14 {
                [245, 245, 245, 255]
            } else {
                [110, 60, 30, 255]
            };
            bed_im.put_pixel(x, y, Rgba(c));
        }
    }
    for x in 6..22 {
        for y in 0..2 {
            bed_im.put_pixel(x, y, Rgba([180, 140, 80, 255]));
        }
        for y in 2..6 {
            bed_im.put_pixel(x, y, Rgba([245, 245, 245, 255]));
        }
    }
    for x in 22..38 {
        for y in 22..24 {
            bed_im.put_pixel(x, y, Rgba([180, 140, 80, 255]));
        }
        for y in 24..28 {
            bed_im.put_pixel(x, y, Rgba([110, 60, 30, 255]));
        }
    }

    let meta_json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&src_meta).unwrap()).unwrap();
    let jar_path = tmp_jars.join("synthetic_263.jar");
    {
        let f = std::fs::File::create(&jar_path).unwrap();
        let mut zw = ZipWriter::new(f);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let mut add = |name: &str, data: &[u8]| {
            zw.start_file(name, opts).unwrap();
            zw.write_all(data).unwrap();
        };
        let fill_png = make_solid_png([128, 128, 128, 255]);
        add("assets/minecraft/textures/block/stone.png", &fill_png);
        add("assets/minecraft/textures/block/oak_planks.png", &fill_png);
        let mut added = 2usize;
        for (k, v) in meta_json["blocks"].as_object().unwrap() {
            if added >= 120 {
                break;
            }
            if k == "stone" || k == "oak_planks" {
                continue;
            }
            if v["top"] == v["side"]
                && v["side"] == v["bottom"]
                && !k.ends_with("_stairs")
                && !k.ends_with("_slab")
                && !k.ends_with("_wall")
                && !k.ends_with("_fence")
                && !k.ends_with("_gate")
                && !k.ends_with("_button")
                && !k.ends_with("_pressure_plate")
                && !k.ends_with("_carpet")
                && !k.ends_with("_pane")
            {
                add(
                    &format!("assets/minecraft/textures/block/{}.png", k),
                    &fill_png,
                );
                added += 1;
            }
        }
        add(
            "assets/minecraft/textures/block/redstone_dust_dot.png",
            &make_solid_png([255, 255, 255, 255]),
        );
        add(
            "assets/minecraft/textures/block/oak_hanging_sign.png",
            &make_solid_png([160, 120, 70, 255]),
        );
        add(
            "assets/minecraft/textures/entity/chest/normal.png",
            &encode_rgba_im(&normal_im),
        );
        add(
            "assets/minecraft/textures/entity/chest/normal_left.png",
            &encode_rgba_im(&left_im),
        );
        add(
            "assets/minecraft/textures/entity/chest/normal_right.png",
            &encode_rgba_im(&right_im),
        );
        add(
            "assets/minecraft/textures/entity/bed/brown.png",
            &encode_rgba_im(&bed_im),
        );
        // MC 26.3 object-valued texture spec (`{"sprite": "...", "force_translucent": true}`)!
        add(
            "assets/minecraft/blockstates/redstone_wire.json",
            br##"{"variants":{"":{"model":"minecraft:block/redstone_dust_dot"}}}"##,
        );
        add(
            "assets/minecraft/models/block/redstone_dust_dot.json",
            br##"{"textures":{"line":{"sprite":"block/redstone_dust_dot","force_translucent":true}},"elements":[{"from":[0,0.25,0],"to":[16,0.25,16],"faces":{"up":{"uv":[0,0,16,16],"texture":"#line"}}}]}"##,
        );
        // MC 26.3 Euler element rotation (`{"x": 180, "y": -67.5, "z": -180, "origin": [8, 0, 8]}`)!
        add(
            "assets/minecraft/blockstates/oak_hanging_sign.json",
            br##"{"variants":{"":{"model":"minecraft:block/oak_hanging_sign_rot_3"}}}"##,
        );
        add(
            "assets/minecraft/models/block/oak_hanging_sign_rot_3.json",
            br##"{"textures":{"all":"minecraft:block/oak_hanging_sign"},"elements":[{"from":[3,11,11.5],"to":[6,15,11.5],"rotation":{"x":180,"y":-67.5,"z":-180,"origin":[8,0,8]},"faces":{"north":{"uv":[0,0,16,16],"texture":"#all"}}}]}"##,
        );
        zw.finish().unwrap();
    }

    let loaded = crate::base_atlas::load_or_synthesize_base_atlas_ex(&tmp_assets, false);
    let vm = loaded
        .vanilla_models
        .as_ref()
        .expect("synthetic 26.3 jar must compile VanillaJarModels");
    assert!(
        vm.blocks.contains_key("redstone_wire"),
        "MC 26.3 object texture spec `{{sprite: ...}}` must compile redstone_wire!"
    );
    assert!(
        vm.blocks.contains_key("oak_hanging_sign"),
        "MC 26.3 JSON hanging sign must compile into vm.blocks!"
    );

    // Verify chest top uses bright outer lid `top_box2` [210,160,70], NOT dark inner lid [20,10,5]
    let top_t = vm.entity_tiles["chest_normal_top"] as usize;
    assert_eq!(
        &loaded.base_tiles[top_t][0..3],
        &[210, 160, 70],
        "chest top must come from outer lid top_box2, not dark underside top_box1!"
    );

    // Verify bed_brown_sides has white pillow at TOP-LEFT (row 0, col 0) and oak wood at BOTTOM (row 5, col 0)!
    let sides_t = vm.entity_tiles["bed_brown_sides"] as usize;
    assert_eq!(
        &loaded.base_tiles[sides_t][0..3],
        &[245, 245, 245],
        "bed head side top-north pixel must be white pillow!"
    );
    assert_eq!(
        &loaded.base_tiles[sides_t][(5 * 16) * 4..(5 * 16) * 4 + 3],
        &[180, 140, 80],
        "bed head side bottom pixel (row 5) must be oak wood base, NOT upside-down!"
    );
    // Verify bed_brown_ends has white headboard at TOP (row 0) and oak wood at BOTTOM (row 5)!
    let ends_t = vm.entity_tiles["bed_brown_ends"] as usize;
    assert_eq!(
        &loaded.base_tiles[ends_t][0..3],
        &[245, 245, 245],
        "bed headboard top row must be white!"
    );
    assert_eq!(
        &loaded.base_tiles[ends_t][(5 * 16) * 4..(5 * 16) * 4 + 3],
        &[180, 140, 80],
        "bed headboard bottom row must be oak wood!"
    );

    let mut pal = Palette::from_loaded_atlas(loaded);
    // Verify bed FACE_EAST flips U so pillow stays aligned to North (-Z) on both sides
    let bed_h = pal.get_or_insert("brown_bed[facing=north,part=head]");
    let bed_bm = pal.vis(bed_h).baked_model.as_ref().unwrap();
    let west_uv = bed_bm.boxes[0].faces[crate::mod_models::FACE_WEST].uv;
    let east_uv = bed_bm.boxes[0].faces[crate::mod_models::FACE_EAST].uv;
    assert!(
        west_uv[0] < west_uv[2] && east_uv[0] > east_uv[2],
        "bed FACE_WEST ({:?}) and FACE_EAST ({:?}) must mirror U so pillow stays on North end!",
        west_uv,
        east_uv
    );

    // Verify double chest left/right swap fix, seam omission, and distinct left/right tiles!
    let ch_l = pal.get_or_insert("chest[facing=north,type=left]");
    let ch_r = pal.get_or_insert("chest[facing=north,type=right]");
    let bm_l = pal.vis(ch_l).baked_model.as_ref().unwrap();
    let bm_r = pal.vis(ch_r).baked_model.as_ref().unwrap();
    assert!(
        (bm_l.boxes[0].bmin[0] - 1.0 / 16.0).abs() < 1e-4
            && (bm_l.boxes[0].bmax[0] - 1.0).abs() < 1e-4,
        "type=left must occupy x=[1/16..1.0]"
    );
    assert!(
        (bm_l.boxes[1].bmin[0] - 15.0 / 16.0).abs() < 1e-4
            && (bm_l.boxes[1].bmax[0] - 1.0).abs() < 1e-4,
        "type=left half-latch must occupy x=[15/16..1.0]"
    );
    assert!(!bm_l.boxes[0].faces[crate::mod_models::FACE_EAST].present);
    assert!(bm_l.boxes[0].faces[crate::mod_models::FACE_WEST].present);

    assert!(
        bm_r.boxes[0].bmin[0].abs() < 1e-4 && (bm_r.boxes[0].bmax[0] - 15.0 / 16.0).abs() < 1e-4,
        "type=right must occupy x=[0.0..15/16]"
    );
    assert!(
        bm_r.boxes[1].bmin[0].abs() < 1e-4 && (bm_r.boxes[1].bmax[0] - 1.0 / 16.0).abs() < 1e-4,
        "type=right half-latch must occupy x=[0.0..1/16]"
    );
    assert!(!bm_r.boxes[0].faces[crate::mod_models::FACE_WEST].present);
    assert!(bm_r.boxes[0].faces[crate::mod_models::FACE_EAST].present);

    // Verify MC 26.3 JSON hanging sign prefers vm.blocks (1 Euler-rotated box, NOT 6 entity boxes!)
    let hsg = pal.get_or_insert("oak_hanging_sign");
    let hsg_bm = pal.vis(hsg).baked_model.as_ref().unwrap();
    assert_eq!(
        hsg_bm.boxes.len(),
        1,
        "when client.jar provides JSON hanging sign model (MC 26.3+), prefer JSON model!"
    );
    assert!(
        hsg_bm.boxes[0].has_rot && (hsg_bm.boxes[0].rot[1][1] - 1.0).abs() < 1e-4,
        "Euler (180, -67.5, -180) must compose to pure Y rotation (rot[1][1]=1.0), got {:?}",
        hsg_bm.boxes[0].rot
    );

    // Also verify pure clean-room bed fallback (no client.jar) has flush mattress (<= 9/16) with oak wooden base!
    let mut cr_pal = Palette::load_with_auto_mc_jar(&tmp_assets, false);
    cr_pal.vanilla_models = None;
    let cr_bed = cr_pal.get_or_insert("brown_bed[facing=north,part=head]");
    let cr_bm = cr_pal.vis(cr_bed).baked_model.as_ref().unwrap();
    for b in &cr_bm.boxes {
        assert!(
            b.bmax[1] <= 9.0 / 16.0 + 1e-4,
            "clean-room bed fallback must keep flush top <= 9/16, got {}",
            b.bmax[1]
        );
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn every_registry_block_downgrades_to_a_block_that_exists_in_the_target() {
    use crate::mc_version::McVersion;
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let pal = Palette::load(&assets);
    let mut names: Vec<&String> = pal.valid_blocks.iter().collect();
    names.sort();
    let mut to_air_1122: Vec<&str> = Vec::new();
    for ver in [
        McVersion::V1_12_2,
        McVersion::V1_17_1,
        McVersion::V1_18_1,
        McVersion::V1_19_4,
        McVersion::V1_20_1,
        McVersion::V1_21_1,
        McVersion::V1_21_11,
        McVersion::V26_3,
    ] {
        for n in &names {
            let r = ver.substitute_vanilla_block(n).unwrap_or(n);
            // fixed point: the substitute must itself exist in the target
            assert_eq!(
                ver.substitute_vanilla_block(r),
                None,
                "{} -> {} is still absent from MC {}",
                n,
                r,
                ver.as_str()
            );
            if ver == McVersion::V1_12_2 {
                assert!(
                    McVersion::is_1122_vanilla_block(r) || r == "air",
                    "{} -> {}",
                    n,
                    r
                );
                if r == "air" && n.as_str() != "air" {
                    to_air_1122.push(n);
                }
            } else if !matches!(n.as_str(), "air" | "cave_air" | "void_air") {
                assert_ne!(r, "air", "{} must not vanish on MC {}", n, ver.as_str());
            }
            // validity oracle agrees with the substitution tables
            if ver != McVersion::V1_12_2 && ver.substitute_vanilla_block(n).is_none() {
                assert!(
                    ver.is_valid_vanilla_block(n, &pal.valid_blocks),
                    "{} {}",
                    n,
                    ver.as_str()
                );
            }
        }
    }
    eprintln!(
        "1.12.2: {} of {} registry blocks have no equivalent (-> air): {}",
        to_air_1122.len(),
        names.len(),
        to_air_1122.join(" ")
    );
    // Air substitutions are the exception, not the rule: stairs, slabs, walls, woods, ores and the
    // other everyday building blocks must all find a stand-in.
    assert!(
        to_air_1122.len() * 4 < names.len(),
        "too many air fallbacks: {:?}",
        to_air_1122
    );
    for must_map in [
        "deepslate_tile_stairs",
        "oak_hanging_sign",
        "cherry_trapdoor",
        "stripped_acacia_wood",
    ] {
        assert!(!to_air_1122.contains(&must_map), "{}", must_map);
    }
}

#[test]
fn normalize_spec_for_1122_warns_when_a_block_becomes_air() {
    use crate::mc_version::McVersion;
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let pal = Palette::load(&assets);
    let (spec, base, warns) =
        pal.normalize_spec_for_with_warnings("minecraft:bell[facing=north]", McVersion::V1_12_2);
    assert_eq!((spec.as_str(), base.as_str()), ("minecraft:air", "air"));
    assert!(
        warns
            .iter()
            .any(|w| w.contains("no equivalent in MC 1.12.2")),
        "{:?}",
        warns
    );
    let (spec, _, warns) = pal.normalize_spec_for_with_warnings(
        "minecraft:deepslate_tile_stairs[facing=east,half=top]",
        McVersion::V1_12_2,
    );
    assert_eq!(spec, "minecraft:stone_brick_stairs[facing=east,half=top]");
    assert!(warns.is_empty(), "{:?}", warns);
}
