use super::anvil::*;
use super::schematics::*;
use super::*;
use crate::world::DisplayEntity;
use flate2::read::{GzDecoder, ZlibDecoder};
use std::io::Read;

#[test]
fn test_display_entity_and_multi_version_exports() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join("ouranix_test_v090_export");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    w.name = "TestMultiVer".to_string();
    let b1 = w.palette.get_or_insert("tuff_bricks");
    let b2 = w.palette.get_or_insert("pale_oak_planks");
    let b3 = w.palette.get_or_insert("iron_chain[axis=y]");
    let b4 = w.palette.get_or_insert("short_grass");
    let b5 = w
        .palette
        .get_or_insert("decocraft:armchair_black[facing=north]");
    w.set_id(4, 64, 4, b1);
    w.set_id(5, 64, 4, b2);
    w.set_id(6, 64, 4, b3);
    w.set_id(7, 64, 4, b4);
    w.set_id(8, 64, 4, b5);
    w.display_entities.push(DisplayEntity {
        id: "de-1".into(),
        kind: "block_display".into(),
        pos: [4.5, 65.5, 4.5],
        scale: [0.5, 1.5, 0.5],
        yaw: 45.0,
        pitch: 15.0,
        roll: 0.0,
        translation: [-0.25, 0.0, -0.25],
        block_spec: "minecraft:pale_oak_planks".into(),
        item_id: String::new(),
        text: String::new(),
        text_color: "white".into(),
        bold: false,
        background: 0x40000000,
        billboard: "fixed".into(),
        bright: true,
        view_range: 2.5,
        glow_color: None,
        tag: "arch_crest".into(),
    });
    w.display_entities.push(DisplayEntity {
        id: "de-2".into(),
        kind: "text_display".into(),
        pos: [4.5, 68.0, 4.5],
        scale: [1.5, 1.5, 1.5],
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        translation: [0.0, 0.0, 0.0],
        block_spec: String::new(),
        item_id: String::new(),
        text: "Ouranix v0.9.0".into(),
        text_color: "gold".into(),
        bold: true,
        background: 0x60000000,
        billboard: "center".into(),
        bright: true,
        view_range: 3.0,
        glow_color: None,
        tag: "sign".into(),
    });
    w.display_entities.push(DisplayEntity {
        id: "de-3".into(),
        kind: "item_display".into(),
        pos: [5.5, 66.2, 4.5],
        scale: [0.8, 0.8, 0.8],
        yaw: 30.0,
        pitch: 0.0,
        roll: 0.0,
        translation: [0.0, 0.0, 0.0],
        block_spec: String::new(),
        item_id: "minecraft:nether_star".into(),
        text: String::new(),
        text_color: "white".into(),
        bold: false,
        background: 0x40000000,
        billboard: "vertical".into(),
        bright: true,
        view_range: 2.5,
        glow_color: Some(0xFFE066),
        tag: "relic".into(),
    });

    // 1. Default 1.21.11 export keeps tuff_bricks, pale_oak_planks, iron_chain, short_grass + Display Entities!
    let exp11 = export_world_mc12111(&w, &tmp, &assets, Some("Test_12111"), None).unwrap();
    assert_eq!(exp11.mc_version, "1.21.11");
    assert_eq!(exp11.data_version, 4671);
    assert_eq!(exp11.display_entities_written, 3);
    let ent_mca = Path::new(&exp11.world_dir)
        .join("entities")
        .join("r.0.0.mca");
    assert!(ent_mca.is_file());
    let raw_mca = fs::read(&ent_mca).unwrap();
    let payload_len =
        u32::from_be_bytes([raw_mca[8192], raw_mca[8193], raw_mca[8194], raw_mca[8195]]) as usize;
    let mut dec = ZlibDecoder::new(&raw_mca[8197..8197 + payload_len - 1]);
    let mut nbt = Vec::new();
    dec.read_to_end(&mut nbt).unwrap();
    let hay = String::from_utf8_lossy(&nbt);
    assert!(hay.contains("minecraft:block_display"));
    assert!(hay.contains("minecraft:text_display"));
    assert!(hay.contains("minecraft:item_display"));
    assert!(hay.contains("Ouranix v0.9.0"));

    // 2. MC 1.21.1 export: keeps tuff_bricks & short_grass, substitutes pale_oak_planks->birch_planks & iron_chain->chain!
    let lit211 =
        export_litematic(&w, None, &tmp, Some("Test_1211"), Some(McVersion::V1_21_1)).unwrap();
    assert_eq!(lit211.mc_version, "1.21.1");
    assert_eq!(lit211.display_entities, 3);
    let mut ldec = GzDecoder::new(File::open(&lit211.path).unwrap());
    let mut lnbt = Vec::new();
    ldec.read_to_end(&mut lnbt).unwrap();
    let lhay = String::from_utf8_lossy(&lnbt);
    assert!(lhay.contains("minecraft:tuff_bricks"));
    assert!(lhay.contains("minecraft:birch_planks"));
    assert!(!lhay.contains("minecraft:pale_oak_planks"));
    assert!(lhay.contains("minecraft:chain"));
    assert!(lhay.contains("decocraft:armchair_black"));

    // 3. MC 1.20.1 export: substitutes tuff_bricks->stone_bricks, short_grass->grass, pale_oak_planks->birch_planks, iron_chain->chain + JSON text_display!
    let exp201 = export_world_mc12111(
        &w,
        &tmp,
        &assets,
        Some("Test_1201"),
        Some(McVersion::V1_20_1),
    )
    .unwrap();
    assert_eq!(exp201.mc_version, "1.20.1");
    assert_eq!(exp201.data_version, 3465);
    let sch201 =
        export_schem_v3(&w, None, &tmp, Some("Test_1201"), Some(McVersion::V1_20_1)).unwrap();
    assert_eq!(sch201.mc_version, "1.20.1");
    assert_eq!(sch201.display_entities, 3);
    let mut sdec = GzDecoder::new(File::open(&sch201.path).unwrap());
    let mut snbt = Vec::new();
    sdec.read_to_end(&mut snbt).unwrap();
    let shay = String::from_utf8_lossy(&snbt);
    assert!(shay.contains("minecraft:stone_bricks"));
    assert!(!shay.contains("minecraft:tuff_bricks"));
    assert!(!shay.contains("minecraft:short_grass"));
    assert!(shay.contains("minecraft:grass"));
    assert!(shay.contains("minecraft:birch_planks"));
    assert!(shay.contains("decocraft:armchair_black"));
    assert!(
        shay.contains(r#"{"bold":true,"color":"gold","text":"Ouranix v0.9.0"}"#)
            || shay.contains("Ouranix v0.9.0")
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_in_place_anvil_world_patching_preserves_untouched_chunks_and_backup() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join("ouranix_test_v010_patch");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    // World A: chunk (0,0) has stone; chunk (1,0) has diamond monument
    let mut wa = World::new(&assets);
    wa.name = "SurvivalBase".into();
    let stone = wa.palette.get_or_insert("stone");
    let diamond = wa.palette.get_or_insert("diamond_block");
    wa.set_id(2, 64, 2, stone);
    wa.set_id(20, 64, 2, diamond); // chunk (1, 0)
    let exp_a = export_world_mc12111(
        &wa,
        &tmp,
        &assets,
        Some("SurvivalBase"),
        Some(McVersion::V1_21_1),
    )
    .unwrap();
    let target_dir = Path::new(&exp_a.world_dir);
    fs::create_dir_all(target_dir.join("DIM-1")).unwrap();
    fs::write(target_dir.join("DIM-1").join("marker.txt"), b"nether_ok").unwrap();

    // World B: ONLY modifies chunk (0,0) to gold + adds 1 Display Entity
    let mut wb = World::new(&assets);
    let gold = wb.palette.get_or_insert("gold_block");
    wb.set_id(2, 64, 2, gold);
    wb.display_entities.push(DisplayEntity {
        id: "de-patch-1".into(),
        kind: "text_display".into(),
        pos: [2.5, 66.0, 2.5],
        scale: [1.0, 1.0, 1.0],
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        translation: [0.0, 0.0, 0.0],
        block_spec: String::new(),
        item_id: String::new(),
        text: "Patched".into(),
        text_color: "gold".into(),
        bold: true,
        background: 0x40000000,
        billboard: "center".into(),
        bright: true,
        view_range: 2.0,
        glow_color: None,
        tag: "patch".into(),
    });

    let patch = patch_world_mc_inplace(&wb, target_dir, None, true).unwrap();
    assert_eq!(
        patch.mc_version, "1.21.1",
        "Auto-detected target save MC version from level.dat"
    );
    assert_eq!(patch.chunks_patched, 1);
    assert_eq!(patch.chunks_preserved_in_touched_regions, 1);
    assert!(
        patch
            .backup_dir
            .as_ref()
            .map(|d| Path::new(d).join("region").join("r.0.0.mca").is_file())
            .unwrap_or(false)
    );
    assert_eq!(
        fs::read(target_dir.join("DIM-1").join("marker.txt")).unwrap(),
        b"nether_ok"
    );

    // Re-import patched save and verify BOTH chunk (0,0) patched gold+DE AND chunk (1,0) untouched diamond!
    let mut verify = World::new(&assets);
    let opts = crate::import_world::ImportOptions {
        clear_first: true,
        ..Default::default()
    };
    crate::import_world::import_world_or_schem(&mut verify, target_dir, &opts).unwrap();
    assert_eq!(
        verify.palette.vis(verify.get_id(2, 64, 2)).base_name,
        "gold_block"
    );
    assert_eq!(
        verify.palette.vis(verify.get_id(20, 64, 2)).base_name,
        "diamond_block"
    );
    assert_eq!(verify.display_entities.len(), 1);
    assert_eq!(verify.display_entities[0].text, "Patched");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_mc_26_3_world_and_litematica_v7_roundtrip() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join("ouranix_test_v011_mc26_3_litv7");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    w.name = "Wilderness263".to_string();
    w.set_mc_version(McVersion::V26_3, false);
    let poplar = w.palette.get_or_insert("poplar_planks");
    let wc_stairs = w
        .palette
        .get_or_insert("white_concrete_stairs[facing=east,half=bottom]");
    let shelf = w.palette.get_or_insert("poplar_shelf[facing=north]");
    let sign = w.palette.get_or_insert("poplar_sign[rotation=0]");
    w.set_id(2, 64, 2, poplar);
    w.set_id(3, 64, 2, wc_stairs);
    w.set_id(4, 64, 2, shelf);
    w.set_id(5, 64, 2, sign);
    w.set_block_entity(
        5,
        64,
        2,
        crate::world::BlockEntityData {
            kind: "sign".into(),
            front_lines: vec![
                "MC 26.3".into(),
                "Litematica v7".into(),
                String::new(),
                String::new(),
            ],
            back_lines: Vec::new(),
            text_color: "gold".into(),
            glowing: true,
            patterns: Vec::new(),
            items: Vec::new(),
            custom_name: None,
            skull: None,
            align_items_to_bottom: false,
            copycat: None,
            ..Default::default()
        },
    );

    // 1. MC 26.3 Anvil export writes dimensions/minecraft/overworld/region + data/minecraft/{game_rules,world_gen_settings}.dat
    let exp26 = export_world_mc12111(
        &w,
        &tmp,
        &assets,
        Some("Realm_26_3"),
        Some(McVersion::V26_3),
    )
    .unwrap();
    assert_eq!(exp26.mc_version, "26.3");
    assert_eq!(exp26.data_version, 5023);
    let wdir = Path::new(&exp26.world_dir);
    assert!(
        wdir.join("dimensions")
            .join("minecraft")
            .join("overworld")
            .join("region")
            .join("r.0.0.mca")
            .is_file()
    );
    assert!(
        wdir.join("data")
            .join("minecraft")
            .join("game_rules.dat")
            .is_file()
    );
    assert!(
        wdir.join("data")
            .join("minecraft")
            .join("world_gen_settings.dat")
            .is_file()
    );
    assert_eq!(sniff_level_dat_version(wdir), Some(McVersion::V26_3));

    // Re-import MC 26.3 Anvil world folder!
    let mut reimp_mca = World::new(&assets);
    reimp_mca.set_mc_version(McVersion::V26_3, false);
    let opts = crate::import_world::ImportOptions {
        clear_first: false,
        ..Default::default()
    };
    crate::import_world::import_world_or_schem(&mut reimp_mca, wdir, &opts).unwrap();
    assert_eq!(
        reimp_mca.palette.vis(reimp_mca.get_id(2, 64, 2)).base_name,
        "poplar_planks"
    );
    assert_eq!(
        reimp_mca.palette.vis(reimp_mca.get_id(3, 64, 2)).base_name,
        "white_concrete_stairs"
    );
    assert_eq!(
        reimp_mca
            .block_entities
            .get(&(5, 64, 2))
            .unwrap()
            .front_lines[0],
        "MC 26.3"
    );

    // 2. Litematica v7 export (default for 26.3) writes Version=7, SubVersion=1, MinecraftDataVersion=5023!
    let lit7 = export_litematic(
        &w,
        None,
        &tmp,
        Some("Realm_26_3_v7"),
        Some(McVersion::V26_3),
    )
    .unwrap();
    assert_eq!(lit7.mc_version, "26.3");
    assert_eq!(lit7.litematic_version, Some(7));
    assert_eq!(lit7.data_version, Some(5023));
    let mut ldec = GzDecoder::new(File::open(&lit7.path).unwrap());
    let mut lnbt = Vec::new();
    ldec.read_to_end(&mut lnbt).unwrap();
    // Verify exact NBT Int tag Version = 7 and MinecraftDataVersion = 5023
    assert!(
        lnbt.windows(14)
            .any(|s| s == b"\x03\x00\x07Version\x00\x00\x00\x07")
    );
    let dv_needle: Vec<u8> = [
        b"\x03\x00\x14MinecraftDataVersion".as_slice(),
        &5023i32.to_be_bytes(),
    ]
    .concat();
    assert!(
        lnbt.windows(dv_needle.len())
            .any(|s| s == dv_needle.as_slice())
    );
    let lhay = String::from_utf8_lossy(&lnbt);
    assert!(lhay.contains("minecraft:poplar_planks"));
    assert!(lhay.contains("minecraft:white_concrete_stairs"));

    // Re-import Litematica v7 (auto-preserving 26.3 blocks & TileEntities)!
    let mut reimp_lit = World::new(&assets);
    let opts_off = crate::import_world::ImportOptions {
        offset: [2, 64, 2],
        clear_first: true,
        ..Default::default()
    };
    let (rep_lit, _, _) = crate::import_world::import_world_or_schem(
        &mut reimp_lit,
        Path::new(&lit7.path),
        &opts_off,
    )
    .unwrap();
    assert_eq!(rep_lit.format, "litematic_v7");
    assert_eq!(
        reimp_lit.palette.vis(reimp_lit.get_id(2, 64, 2)).base_name,
        "poplar_planks"
    );
    assert_eq!(
        reimp_lit.palette.vis(reimp_lit.get_id(3, 64, 2)).base_name,
        "white_concrete_stairs"
    );
    assert_eq!(
        reimp_lit
            .block_entities
            .get(&(5, 64, 2))
            .unwrap()
            .front_lines[1],
        "Litematica v7"
    );

    // 3. Explicit Litematica v6 downgrade for MC 1.20.1 writes Version=6 and substitutes 26.3 blocks!
    let lit6 = export_litematic_with_version(
        &w,
        None,
        &tmp,
        Some("Realm_1201_v6"),
        Some(McVersion::V1_20_1),
        Some(6),
    )
    .unwrap();
    assert_eq!(lit6.litematic_version, Some(6));
    assert_eq!(lit6.data_version, Some(3465));
    let mut ldec6 = GzDecoder::new(File::open(&lit6.path).unwrap());
    let mut lnbt6 = Vec::new();
    ldec6.read_to_end(&mut lnbt6).unwrap();
    assert!(
        lnbt6
            .windows(14)
            .any(|s| s == b"\x03\x00\x07Version\x00\x00\x00\x06")
    );
    let lhay6 = String::from_utf8_lossy(&lnbt6);
    assert!(lhay6.contains("minecraft:birch_planks"));
    assert!(lhay6.contains("minecraft:smooth_quartz_stairs"));
    assert!(lhay6.contains("minecraft:chiseled_bookshelf"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_inplace_patch_rejects_cross_version_mismatch() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!(
        "ouranix_test_cross_ver_{}",
        std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut base = World::new(&assets);
    base.set_mc_version(McVersion::V1_20_1, false);
    let stone = base.palette.get_or_insert("stone_bricks");
    base.set_id(0, 64, 0, stone);
    let exp20 = export_world_mc12111(
        &base,
        &tmp,
        &assets,
        Some("Save_1201"),
        Some(McVersion::V1_20_1),
    )
    .unwrap();
    let save_dir = Path::new(&exp20.world_dir);
    let orig_mca = fs::read(save_dir.join("region").join("r.0.0.mca")).unwrap();

    let mut patch_w = World::new(&assets);
    patch_w.set_mc_version(McVersion::V1_21_11, false);
    let tuff = patch_w.palette.get_or_insert("tuff_bricks");
    patch_w.set_id(1, 64, 1, tuff);

    // 1. Explicit 1.21.11 override into a 1.20.1 save MUST be rejected cleanly without touching r.0.0.mca!
    let err =
        patch_world_mc_inplace(&patch_w, save_dir, Some(McVersion::V1_21_11), true).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    assert!(
        err.to_string()
            .contains("Refusing cross-version save write-back")
    );
    assert_eq!(
        fs::read(save_dir.join("region").join("r.0.0.mca")).unwrap(),
        orig_mca
    );

    // 2. Active session.lock held by Minecraft MUST refuse in-place write-back cleanly without touching r.0.0.mca!
    let lock_path = save_dir.join("session.lock");
    fs::write(&lock_path, "\u{2603}".as_bytes()).unwrap();
    {
        let held_lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&lock_path)
            .unwrap();
        held_lock
            .try_lock()
            .expect("acquire exclusive test lock on session.lock");
        let err_locked =
            patch_world_mc_inplace(&patch_w, save_dir, Some(McVersion::V1_20_1), true).unwrap_err();
        assert_eq!(err_locked.kind(), std::io::ErrorKind::WouldBlock);
        assert!(
            err_locked.to_string().contains("session.lock"),
            "Expected session.lock warning, got: {}",
            err_locked
        );
        assert_eq!(
            fs::read(save_dir.join("region").join("r.0.0.mca")).unwrap(),
            orig_mca
        );
    }

    // 3. Corrupt level.dat (unreadable DataVersion) with no explicit override MUST be rejected!
    fs::write(save_dir.join("level.dat"), b"not-a-valid-gzip-level-dat").unwrap();
    let err_corrupt = patch_world_mc_inplace(&patch_w, save_dir, None, true).unwrap_err();
    assert_eq!(err_corrupt.kind(), std::io::ErrorKind::InvalidInput);
    assert!(
        err_corrupt
            .to_string()
            .contains("could not sniff Minecraft DataVersion")
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_large_palette_over_260_blocks_litematic_and_mca_cross_u64_roundtrip() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_largepal_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    // Generate > 260 distinct blockstates (forces 9-bit palette > 256 in both .litematic & Anvil .mca!)
    let mut placed: Vec<(i32, i32, i32, String)> = Vec::new();
    let woods = [
        "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "bamboo",
    ];
    let facings = ["north", "south", "east", "west"];
    let halves = ["top", "bottom"];
    let shapes = ["straight", "inner_left", "inner_right", "outer_left"];
    let mut idx = 0i32;
    for wood in woods {
        for f in facings {
            for h in halves {
                for sh in shapes {
                    let spec = format!(
                        "minecraft:{wood}_stairs[facing={f},half={h},shape={sh},waterlogged=false]"
                    );
                    let bid = w.palette.get_or_insert(&spec);
                    let x = idx % 16;
                    let z = (idx / 16) % 16;
                    let y = 64 + (idx / 256);
                    w.set_id(x, y, z, bid);
                    placed.push((x, y, z, spec));
                    idx += 1;
                }
            }
        }
    }
    assert!(placed.len() >= 288);

    let lit = export_litematic(
        &w,
        None,
        &tmp,
        Some("big_pal_lit"),
        Some(McVersion::V1_21_11),
    )
    .expect("export large-palette litematic");
    let anvil = export_world_mc12111(
        &w,
        &tmp,
        &assets,
        Some("big_pal_mca"),
        Some(McVersion::V1_21_11),
    )
    .expect("export large-palette mca");

    for (label, path, offset) in [
        ("litematic", std::path::PathBuf::from(&lit.path), [0, 64, 0]),
        ("mca", std::path::PathBuf::from(&anvil.world_dir), [0, 0, 0]),
    ] {
        let opts = crate::import_world::ImportOptions {
            offset,
            clear_first: true,
            ..Default::default()
        };
        let mut dst = World::new(&assets);
        crate::import_world::import_world_or_schem(&mut dst, &path, &opts)
            .unwrap_or_else(|e| panic!("{label} reimport failed: {e}"));
        for &(x, y, z, ref expected_spec) in &placed {
            let got = &dst.palette.vis(dst.get_id(x, y, z)).full_spec;
            assert_eq!(got, expected_spec, "{label} mismatch at ({x},{y},{z})");
        }
    }
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_version_downgrade_matrix_1201_1211_12111_263_across_formats() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_vermat_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    for (x, spec) in [
        (0, "minecraft:pale_oak_planks"),
        (1, "minecraft:tuff_bricks"),
        (2, "minecraft:iron_chain[axis=y]"),
        (3, "minecraft:short_grass"),
    ] {
        let id = w.palette.get_or_insert(spec);
        w.set_id(x, 64, 0, id);
    }

    for ver in [
        McVersion::V1_17_1,
        McVersion::V1_18_1,
        McVersion::V1_19_4,
        McVersion::V1_20_1,
        McVersion::V1_21_1,
        McVersion::V1_21_11,
        McVersion::V26_3,
    ] {
        let tag = ver.as_str().replace('.', "_");
        let lit = export_litematic(&w, None, &tmp, Some(&format!("v_{tag}")), Some(ver))
            .unwrap_or_else(|e| panic!("litematic {ver:?} failed: {e}"));
        assert_eq!(lit.mc_version, ver.as_str());
        assert_eq!(lit.data_version, Some(ver.data_version()));
        let schem = export_schem_v3(&w, None, &tmp, Some(&format!("s_{tag}")), Some(ver))
            .unwrap_or_else(|e| panic!("schem {ver:?} failed: {e}"));
        assert_eq!(schem.mc_version, ver.as_str());
    }
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_negative_chunk_coordinates_mca_litematic_schem_roundtrip() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_negchunk_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    let gold = w.palette.get_or_insert("minecraft:gold_block");
    let lapis = w.palette.get_or_insert("minecraft:lapis_block");
    // Spans negative chunks (-3, -2) -> region r.-1.-1.mca AND (-35, -35) -> r.-1.-1.mca
    w.set_id(-35, 64, -20, gold);
    w.set_id(-1, 65, -1, lapis);

    let anvil = export_world_mc12111(
        &w,
        &tmp,
        &assets,
        Some("neg_mca"),
        Some(McVersion::V1_21_11),
    )
    .expect("export neg mca");
    assert!(
        Path::new(&anvil.world_dir)
            .join("region")
            .join("r.-1.-1.mca")
            .is_file(),
        "negative coords must write r.-1.-1.mca"
    );
    let mut dst = World::new(&assets);
    let opts = crate::import_world::ImportOptions {
        clear_first: true,
        ..Default::default()
    };
    crate::import_world::import_world_or_schem(&mut dst, Path::new(&anvil.world_dir), &opts)
        .expect("reimport neg mca");
    assert_eq!(
        dst.palette.vis(dst.get_id(-35, 64, -20)).base_name,
        "gold_block"
    );
    assert_eq!(
        dst.palette.vis(dst.get_id(-1, 65, -1)).base_name,
        "lapis_block"
    );

    let lit = export_litematic(&w, None, &tmp, Some("neg_lit"), Some(McVersion::V1_21_11))
        .expect("export neg litematic");
    let mut dst_l = World::new(&assets);
    crate::import_world::import_world_or_schem(&mut dst_l, Path::new(&lit.path), &opts)
        .expect("reimport neg litematic");
    assert!(dst_l.chunks.values().map(|c| c.non_air).sum::<usize>() >= 2);
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_empty_world_exports_return_clean_result_without_panic() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_empty_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let w = World::new(&assets);
    // Empty worlds must return clean Err or clean Ok — never panic
    assert!(export_litematic(&w, None, &tmp, Some("empty_lit"), None).is_err());
    assert!(export_schem_v3(&w, None, &tmp, Some("empty_schem"), None).is_err());
    assert!(export_legacy_schematic(&w, None, &tmp, Some("empty_legacy")).is_err());
    let anvil = export_world_mc12111(&w, &tmp, &assets, Some("empty_mca"), None);
    assert!(
        anvil.is_ok(),
        "empty Anvil export should produce valid void save"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_legacy_schematic_112_roundtrip_stairs_logs_slabs_wool() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_leg112_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    let samples = [
        (0, "minecraft:stone_bricks"),
        (1, "minecraft:oak_stairs[facing=east,half=bottom]"),
        (2, "minecraft:oak_log[axis=x]"),
        (3, "minecraft:red_wool"),
        (4, "minecraft:cobblestone_slab[type=top]"),
    ];
    for (x, spec) in samples {
        let id = w.palette.get_or_insert(spec);
        w.set_id(x, 64, 0, id);
    }
    let leg = export_legacy_schematic(&w, None, &tmp, Some("leg_test")).expect("export .schematic");
    assert!(Path::new(&leg.path).is_file());
    let mut dst = World::new(&assets);
    let opts = crate::import_world::ImportOptions {
        offset: [0, 64, 0],
        clear_first: true,
        ..Default::default()
    };
    let (rep, _, _) =
        crate::import_world::import_world_or_schem(&mut dst, Path::new(&leg.path), &opts)
            .expect("reimport .schematic");
    assert_eq!(rep.blocks_placed, 5);
    assert_eq!(dst.palette.vis(dst.get_id(3, 64, 0)).base_name, "red_wool");
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_schem_v3_biomes_and_block_entities_roundtrip() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_schemv3_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    let sign = w.palette.get_or_insert("minecraft:oak_sign[rotation=4]");
    w.set_id(0, 64, 0, sign);
    w.block_entities.insert(
        (0, 64, 0),
        crate::world::BlockEntityData {
            kind: "sign".into(),
            front_lines: vec!["SchemV3".into(), "OK".into(), "".into(), "".into()],
            ..Default::default()
        },
    );
    let cherry = w.get_or_insert_biome("minecraft:cherry_grove");
    if let Some(col) = w.chunks.get_mut(&(0, 0)) {
        col.biomes = [cherry; 16];
    }
    let sc = export_schem_v3(&w, None, &tmp, Some("sv3_rt"), Some(McVersion::V1_21_11))
        .expect("export schem v3");
    assert!(sc.block_entities >= 1);

    let mut dst = World::new(&assets);
    let opts = crate::import_world::ImportOptions {
        offset: [0, 64, 0],
        clear_first: true,
        ..Default::default()
    };
    crate::import_world::import_world_or_schem(&mut dst, Path::new(&sc.path), &opts)
        .expect("reimport schem v3");
    assert_eq!(
        dst.block_entities.get(&(0, 64, 0)).unwrap().front_lines[0],
        "SchemV3"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_full_vertical_height_span_negative_y_to_high_y_anvil_roundtrip() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_yspan_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    let deep = w.palette.get_or_insert("minecraft:deepslate_bricks");
    let high = w.palette.get_or_insert("minecraft:quartz_block");
    w.set_id(2, -60, 2, deep);
    w.set_id(2, 260, 2, high);

    let anvil = export_world_mc12111(
        &w,
        &tmp,
        &assets,
        Some("tall_mca"),
        Some(McVersion::V1_21_11),
    )
    .expect("export tall mca");
    let mut dst = World::new(&assets);
    let opts = crate::import_world::ImportOptions {
        clear_first: true,
        ..Default::default()
    };
    crate::import_world::import_world_or_schem(&mut dst, Path::new(&anvil.world_dir), &opts)
        .expect("reimport tall mca");
    assert_eq!(
        dst.palette.vis(dst.get_id(2, -60, 2)).base_name,
        "deepslate_bricks"
    );
    assert_eq!(
        dst.palette.vis(dst.get_id(2, 260, 2)).base_name,
        "quartz_block"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_negative_coordinate_block_entities_preserved_across_mca_and_litematic() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_negbe_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    let sign = w.palette.get_or_insert("minecraft:spruce_sign[rotation=0]");
    w.set_id(-18, 64, -7, sign);
    w.block_entities.insert(
        (-18, 64, -7),
        crate::world::BlockEntityData {
            kind: "sign".into(),
            front_lines: vec!["NegCoord".into(), "-18,-7".into(), "".into(), "".into()],
            ..Default::default()
        },
    );
    let anvil = export_world_mc12111(
        &w,
        &tmp,
        &assets,
        Some("neg_be_mca"),
        Some(McVersion::V1_21_11),
    )
    .expect("export neg be mca");
    let mut dst = World::new(&assets);
    let opts = crate::import_world::ImportOptions {
        clear_first: true,
        ..Default::default()
    };
    crate::import_world::import_world_or_schem(&mut dst, Path::new(&anvil.world_dir), &opts)
        .expect("reimport neg be mca");
    assert_eq!(
        dst.block_entities.get(&(-18, 64, -7)).unwrap().front_lines[0],
        "NegCoord"
    );
    let _ = fs::remove_dir_all(&tmp);
}

fn gunzip(path: &str) -> Vec<u8> {
    let mut out = Vec::new();
    GzDecoder::new(fs::File::open(path).unwrap())
        .read_to_end(&mut out)
        .unwrap();
    out
}

/// Value of the first `TAG_Int` named `name` in raw (uncompressed) NBT bytes.
fn nbt_first_int(raw: &[u8], name: &str) -> Option<i32> {
    let mut needle = vec![3u8];
    needle.extend_from_slice(&(name.len() as u16).to_be_bytes());
    needle.extend_from_slice(name.as_bytes());
    let pos = raw
        .windows(needle.len())
        .position(|w| w == needle.as_slice())?
        + needle.len();
    Some(i32::from_be_bytes(raw.get(pos..pos + 4)?.try_into().ok()?))
}

fn contains_bytes(raw: &[u8], needle: &str) -> bool {
    raw.windows(needle.len()).any(|w| w == needle.as_bytes())
}

#[test]
fn test_mid_versions_write_right_data_version_schema_and_downgraded_blocks() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_mid_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut w = World::new(&assets);
    for (x, spec) in [
        (0, "minecraft:cherry_planks"),
        (1, "minecraft:mangrove_planks"),
        (2, "minecraft:deepslate"),
        (3, "minecraft:oak_sign[rotation=4]"),
    ] {
        let id = w.palette.get_or_insert(spec);
        w.set_id(x, 64, 0, id);
    }
    w.block_entities.insert(
        (3, 64, 0),
        crate::world::BlockEntityData {
            kind: "sign".into(),
            front_lines: vec!["Hi".into(), "".into(), "".into(), "".into()],
            ..Default::default()
        },
    );
    w.display_entities.push(DisplayEntity {
        id: "de-mid".into(),
        kind: "block_display".into(),
        pos: [1.0, 65.0, 1.0],
        scale: [1.0, 1.0, 1.0],
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        translation: [0.0, 0.0, 0.0],
        block_spec: "minecraft:gold_block".into(),
        item_id: String::new(),
        text: String::new(),
        text_color: "white".into(),
        bold: false,
        background: 0,
        billboard: "fixed".into(),
        bright: false,
        view_range: 1.0,
        glow_color: None,
        tag: String::new(),
    });

    for (ver, lit_ver, keeps_display) in [
        (McVersion::V1_17_1, 5, false),
        (McVersion::V1_18_1, 6, false),
        (McVersion::V1_19_4, 6, true),
    ] {
        let tag = ver.as_str().replace('.', "_");
        let lit = export_litematic(&w, None, &tmp, Some(&format!("lit_{tag}")), Some(ver)).unwrap();
        assert_eq!(lit.litematic_version, Some(lit_ver), "{ver:?}");
        assert_eq!(lit.data_version, Some(ver.data_version()));
        assert_eq!(lit.display_entities, usize::from(keeps_display), "{ver:?}");
        assert_eq!(
            lit.warnings
                .iter()
                .any(|m| m.contains("display entities dropped")),
            !keeps_display
        );
        let raw = gunzip(&lit.path);
        assert_eq!(
            nbt_first_int(&raw, "MinecraftDataVersion"),
            Some(ver.data_version())
        );
        assert_eq!(nbt_first_int(&raw, "Version"), Some(lit_ver));
        // 1.20 / 1.19 woods and deepslate-era blocks never leak into older palettes
        assert!(!contains_bytes(&raw, "cherry_planks"), "{ver:?}");
        assert!(contains_bytes(&raw, "minecraft:birch_planks"), "{ver:?}");
        // pre-1.20 signs: Text1..Text4 instead of front_text/back_text
        assert!(
            contains_bytes(&raw, "Text1") && !contains_bytes(&raw, "front_text"),
            "{ver:?}"
        );
        if ver != McVersion::V1_17_1 {
            assert!(contains_bytes(&raw, "minecraft:deepslate"), "{ver:?}");
        }
        if ver == McVersion::V1_18_1 {
            assert!(!contains_bytes(&raw, "mangrove_planks"));
            assert!(contains_bytes(&raw, "crimson_planks"));
        }

        let sc = export_schem_v3(&w, None, &tmp, Some(&format!("sc_{tag}")), Some(ver)).unwrap();
        assert_eq!(sc.data_version, Some(ver.data_version()));
        assert_eq!(
            nbt_first_int(&gunzip(&sc.path), "DataVersion"),
            Some(ver.data_version())
        );
        assert_eq!(sc.display_entities, usize::from(keeps_display));

        // .mca stays refused for these versions
        let err = export_world_mc12111(&w, &tmp, &assets, Some("nomca"), Some(ver)).unwrap_err();
        assert!(err.to_string().contains(".litematic"), "{err}");
    }
    // out-of-range heights are reported, never cropped
    let mut tall = World::new(&assets);
    let g = tall.palette.get_or_insert("minecraft:gold_block");
    tall.set_id(0, -5, 0, g);
    tall.set_id(0, 300, 0, g);
    let r = export_litematic(&tall, None, &tmp, Some("tall17"), Some(McVersion::V1_17_1)).unwrap();
    assert_eq!(r.non_air_blocks, 2);
    assert!(
        r.warnings.iter().any(|m| m.contains("only holds y 0..255")),
        "{:?}",
        r.warnings
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_1122_refuses_everything_but_legacy_schematic() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_1122ref_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let mut w = World::new(&assets);
    let g = w.palette.get_or_insert("minecraft:gold_block");
    w.set_id(0, 64, 0, g);
    w.set_mc_version(McVersion::V1_12_2, true);

    let v = Some(McVersion::V1_12_2);
    for err in [
        export_litematic(&w, None, &tmp, Some("x"), v).unwrap_err(),
        export_schem_v3(&w, None, &tmp, Some("x"), v).unwrap_err(),
        export_world_mc12111(&w, &tmp, &assets, Some("x"), v)
            .unwrap_err()
            .to_string(),
        crate::export_datapack::export_build_datapack(
            &w,
            &tmp,
            "x",
            &crate::export_datapack::DatapackExportOpts {
                mc_version: McVersion::V1_12_2,
                blocks_per_tick: 32,
                order: "layer_rise",
                sound_fx: false,
                bounds: None,
            },
        )
        .unwrap_err(),
    ] {
        assert!(err.contains(".schematic"), "{err}");
    }
    // the world's own version is honoured when no override is given
    assert!(export_litematic(&w, None, &tmp, Some("x"), None).is_err());
    let ok = export_legacy_schematic(&w, None, &tmp, Some("ok")).unwrap();
    assert_eq!(ok.mc_version, "1.12.2");
    assert_eq!(ok.unmapped_blocks, 0);
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_legacy_schematic_counts_unmapped_blocks_and_writes_air_not_stone() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let tmp = std::env::temp_dir().join(format!("ouranix_exp_legunm_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let mut w = World::new(&assets);
    for (x, spec) in [
        (0, "minecraft:bell[facing=north]"),
        (1, "minecraft:deepslate_tile_stairs[facing=south,half=top]"),
        (2, "minecraft:cherry_planks"),
        (3, "minecraft:grindstone"),
        (4, "minecraft:white_candle"),
        (5, "minecraft:red_bed[facing=north]"),
    ] {
        let id = w.palette.get_or_insert(spec);
        w.set_id(x, 64, 0, id);
    }
    let res = export_legacy_schematic(&w, None, &tmp, Some("unm")).unwrap();
    assert_eq!(res.unmapped_blocks, 1, "{:?}", res.warnings); // only the bell
    assert!(
        res.warnings
            .iter()
            .any(|m| m.contains("bell x1") && m.contains("air"))
    );
    assert_eq!(res.non_air_blocks, 5);

    let mut dst = World::new(&assets);
    let opts = crate::import_world::ImportOptions {
        offset: [0, 64, 0],
        clear_first: true,
        ..Default::default()
    };
    crate::import_world::import_world_or_schem(&mut dst, Path::new(&res.path), &opts).unwrap();
    assert_eq!(dst.get_id(0, 64, 0), 0, "bell must be air, not stone");
    let base = |x| dst.palette.vis(dst.get_id(x, 64, 0)).full_spec.clone();
    assert_eq!(
        base(1),
        "minecraft:stone_brick_stairs[facing=south,half=top]"
    );
    assert_eq!(base(2), "minecraft:birch_planks");
    assert_eq!(base(3), "minecraft:anvil[facing=north]");
    assert_eq!(base(4), "minecraft:torch");
    let _ = fs::remove_dir_all(&tmp);
}

/// `legacy_block_to_modern(modern_block_to_legacy(x)) == x` for every `(id, meta)` the importer reads.
/// Pairs the importer treats as one modern block (water 8/9, lit/unlit furnaces, door powered bits, ...)
/// compare by their modern string, which is the contract the pipeline relies on.
#[test]
fn legacy_roundtrip_every_id_meta() {
    use crate::import_world::legacy::legacy_block_to_modern;
    let mut checked = 0usize;
    let mut lossy: Vec<String> = Vec::new();
    for id in 1u16..=255 {
        for meta in 0u8..16 {
            let modern = legacy_block_to_modern(id, meta);
            // Unknown ids fall back to plain stone in the importer: not a real mapping.
            if id != 1 && modern == "minecraft:stone" {
                continue;
            }
            if modern == "minecraft:air" {
                continue; // barrier / structure_void are imported as air
            }
            let (lid, lmeta) = modern_block_to_legacy(&modern)
                .unwrap_or_else(|| panic!("{id}:{meta} {modern} has no legacy mapping"));
            let back = legacy_block_to_modern(lid as u16, lmeta);
            if back != modern {
                lossy.push(format!("{id}:{meta} {modern} -> {lid}:{lmeta} {back}"));
            }
            checked += 1;
        }
    }
    assert!(checked > 1500, "only {checked} pairs checked");
    // Documented lossy entries (none expected): the importer is the source of truth for the inverse.
    assert!(lossy.is_empty(), "lossy entries: {:#?}", lossy);
    // Air is air, in every spelling.
    for a in [
        "minecraft:air",
        "air",
        "minecraft:cave_air",
        "minecraft:void_air",
    ] {
        assert_eq!(modern_block_to_legacy(a), Some((0, 0)));
    }
    // Real-world specs carry extra modern properties and must still map exactly.
    assert_eq!(
        modern_block_to_legacy(
            "minecraft:oak_stairs[facing=west,half=top,shape=inner_left,waterlogged=false]"
        ),
        Some((53, 5))
    );
    assert_eq!(
        modern_block_to_legacy("minecraft:oak_log[axis=z]"),
        Some((17, 8))
    );
    assert_eq!(
        modern_block_to_legacy("minecraft:spruce_slab[type=top,waterlogged=false]"),
        Some((126, 9))
    );
    assert_eq!(
        modern_block_to_legacy("minecraft:oak_leaves[distance=3,persistent=false]"),
        Some((18, 4))
    );
    assert_eq!(
        modern_block_to_legacy("minecraft:light_blue_concrete"),
        Some((251, 3))
    );
    assert_eq!(
        modern_block_to_legacy(
            "minecraft:acacia_door[facing=south,half=lower,hinge=left,open=true,powered=false]"
        ),
        Some((196, 5))
    );
    assert_eq!(
        modern_block_to_legacy("minecraft:water[level=0]"),
        Some((9, 0))
    );
    assert_eq!(modern_block_to_legacy("minecraft:cherry_planks"), None);
    // never the silverfish block (id 97); the real stone brick block is id 98
    assert_eq!(
        modern_block_to_legacy("minecraft:stone_bricks"),
        Some((98, 0))
    );
    assert_eq!(
        modern_block_to_legacy("minecraft:sunflower[half=upper]"),
        Some((175, 8))
    );
    assert_eq!(
        modern_block_to_legacy("minecraft:red_bed[facing=north,occupied=false,part=head]"),
        Some((26, 10))
    );
}

/// Rows taken from Minecraft's own 1.12 -> 1.13 conversion table. Switching a world to 1.12.2 must keep every
/// one of them, and the `.schematic` must carry their exact meta: a farm whose hoppers all face down is broken.
#[test]
fn world_1122_keeps_every_state_and_writes_its_exact_meta() {
    use crate::import_world::legacy::legacy_block_to_modern;
    let rows: &[(&str, u8, u8)] = &[
        (
            "repeater[delay=3,facing=west,locked=false,powered=false]",
            93,
            9,
        ),
        (
            "repeater[delay=1,facing=east,locked=false,powered=true]",
            94,
            3,
        ),
        (
            "comparator[facing=north,mode=subtract,powered=true]",
            149,
            14,
        ),
        (
            "tripwire[attached=true,disarmed=false,east=true,powered=true]",
            132,
            5,
        ),
        (
            "tripwire_hook[attached=true,facing=north,powered=true]",
            131,
            14,
        ),
        ("piston_head[facing=north,short=false,type=sticky]", 34, 10),
        ("piston[extended=true,facing=up]", 33, 9),
        ("sticky_piston[extended=false,facing=west]", 29, 4),
        ("dispenser[facing=north,triggered=true]", 23, 10),
        ("dropper[facing=down,triggered=false]", 158, 0),
        ("observer[facing=south,powered=true]", 218, 11),
        ("hopper[enabled=true,facing=east]", 154, 5),
        ("hopper[enabled=false,facing=down]", 154, 8),
        (
            "powered_rail[powered=true,shape=east_west,waterlogged=false]",
            27,
            9,
        ),
        (
            "activator_rail[powered=false,shape=ascending_south]",
            157,
            5,
        ),
        ("rail[shape=north_east,waterlogged=false]", 66, 9),
        ("lever[face=floor,facing=west,powered=true]", 69, 14),
        ("stone_button[face=wall,facing=west,powered=false]", 77, 2),
        ("oak_button[face=ceiling,facing=north,powered=true]", 143, 8),
        (
            "redstone_wire[east=side,north=none,power=15,south=none,west=up]",
            55,
            15,
        ),
        ("redstone_torch[lit=false]", 75, 5),
        ("redstone_wall_torch[facing=south,lit=true]", 76, 3),
        ("redstone_lamp[lit=true]", 124, 0),
        ("daylight_detector[inverted=true,power=7]", 178, 7),
        ("heavy_weighted_pressure_plate[power=3]", 148, 3),
        ("water[level=3]", 9, 3),
        ("lava[level=8]", 11, 8),
        ("water_cauldron[level=2]", 118, 2),
        ("cauldron", 118, 0),
        ("smooth_stone", 43, 8),
        ("smooth_quartz", 43, 15),
        ("infested_stone", 97, 0),
        (
            "mushroom_stem[down=false,east=true,north=true,south=true,up=false,west=true]",
            99,
            10,
        ),
        ("purple_glazed_terracotta[facing=east]", 245, 3),
        ("white_shulker_box[facing=up]", 219, 1),
        ("bone_block[axis=x]", 216, 4),
        ("jack_o_lantern[facing=west]", 91, 1),
        ("chest[facing=north,type=single,waterlogged=false]", 54, 2),
        ("furnace[facing=south,lit=true]", 62, 3),
        (
            "iron_door[facing=east,half=upper,hinge=right,open=false,powered=true]",
            71,
            11,
        ),
        (
            "oak_fence_gate[facing=west,in_wall=false,open=false,powered=true]",
            107,
            9,
        ),
        (
            "vine[east=false,north=true,south=false,up=false,west=false]",
            106,
            4,
        ),
        (
            "vine[east=false,north=false,south=false,up=true,west=false]",
            106,
            0,
        ),
        ("snow[layers=8]", 78, 7),
        ("farmland[moisture=7]", 60, 7),
        ("wheat[age=5]", 59, 5),
        ("nether_wart[age=3]", 115, 3),
        ("cocoa[age=2,facing=north]", 127, 10),
        ("cake[bites=4]", 92, 4),
        ("end_portal_frame[eye=true,facing=east]", 120, 7),
        ("chipped_anvil[facing=west]", 145, 5),
        ("skeleton_wall_skull[facing=south]", 144, 3),
        ("command_block[conditional=true,facing=up]", 137, 9),
    ];
    let mut w = World::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"));
    for (x, (spec, ..)) in rows.iter().enumerate() {
        let id = w.palette.get_or_insert(&format!("minecraft:{spec}"));
        w.set_id(x as i32, 64, 0, id);
    }
    let (converted, subs, ..) = w.set_mc_version(McVersion::V1_12_2, true);
    assert_eq!(converted, 0, "{subs:?}");
    for (x, &(spec, id, meta)) in rows.iter().enumerate() {
        let now = &w.palette.vis(w.get_id(x as i32, 64, 0)).full_spec;
        assert_eq!(now, &format!("minecraft:{spec}"));
        assert_eq!(modern_block_to_legacy(now), Some((id, meta)), "{spec}");
        let read = legacy_block_to_modern(id as u16, meta);
        let (name, props) = parse_spec_props(&read);
        let (want, all) = parse_spec_props(now);
        assert_eq!(name, want, "{id}:{meta}");
        for p in &props {
            assert!(all.contains(p), "{id}:{meta} reads {read}, not {now}");
        }
    }
    // a bare block is written the way Minecraft places it, and states 1.12.2 lacks become the closest one
    for (spec, id, meta) in [
        ("stone_button[face=floor,facing=east,powered=false]", 77, 5),
        ("oak_button[face=ceiling,facing=west,powered=true]", 143, 8),
        ("lever[face=floor,facing=south,powered=false]", 69, 5),
        ("lever[face=ceiling,facing=east,powered=false]", 69, 0),
        (
            "vine[east=false,north=true,south=false,up=true,west=false]",
            106,
            4,
        ),
        ("hopper", 154, 0),
        ("redstone_torch", 76, 5),
        ("torch", 50, 5),
        ("lever", 69, 4),
        ("end_rod", 198, 1),
        ("observer", 218, 3),
        ("purple_shulker_box", 229, 1),
        ("water", 9, 0),
        ("furnace", 61, 2),
        ("red_mushroom_block", 100, 14),
    ] {
        assert_eq!(modern_block_to_legacy(spec), Some((id, meta)), "{spec}");
    }
    // no block of the game is read as plain stone
    for id in (2u16..=252).chain([255]) {
        assert_ne!(legacy_block_to_modern(id, 0), "minecraft:stone", "{id}");
    }
}

#[test]
fn legacy_native_names_match_importer_and_exporter() {
    use crate::import_world::legacy::legacy_block_to_modern;
    let native: std::collections::HashSet<String> =
        McVersion::native_1122_names().into_iter().collect();
    // everything the importer can produce is a 1.12.2 block name known to the substitution tables ...
    for id in 1u16..=255 {
        for meta in 0u8..16 {
            let m = legacy_block_to_modern(id, meta);
            if id != 1 && m == "minecraft:stone" {
                continue;
            }
            let base = m
                .trim_start_matches("minecraft:")
                .split('[')
                .next()
                .unwrap()
                .to_string();
            assert!(
                base == "air" || native.contains(&base),
                "{id}:{meta} -> {base} missing from native 1.12.2 list"
            );
        }
    }
    // ... and every native name can be written back as a non-air legacy block (except air itself)
    for n in &native {
        if n == "air" {
            continue;
        }
        let (id, _) = modern_block_to_legacy(&format!("minecraft:{n}"))
            .unwrap_or_else(|| panic!("native 1.12.2 block {n} is not writable to .schematic"));
        assert_ne!(id, 0, "{n}");
    }
}
