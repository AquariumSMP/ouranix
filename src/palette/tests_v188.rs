use super::*;
use crate::mod_models::{
    BlockstateRule, CompiledElement, CompiledFace, CompiledModel, FACE_NORTH, FACE_UP,
    ModBlockModelDef, ModelRefTransform, box_face_corners, default_face_uv, map_face_uv, mat3_vec,
};
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn test_uvlock_exact_stairs_wall_and_wall_button() {
    // 1. Wall button: box [5,0,6]..[11,2,10], up face uv [5/16, 6/16, 11/16, 10/16]
    //    Rotated x=90, y=90, uvlock=true (face=wall, facing=east):
    //    `up` rotates to FACE_EAST (+X). Horizontal U along plank grain must stay horizontal (along Z), NOT vertical (along Y)!
    let mut btn_faces: [Option<CompiledFace>; 6] = [None; 6];
    btn_faces[FACE_UP] = Some(CompiledFace {
        tile: 7,
        uv: [5.0 / 16.0, 6.0 / 16.0, 11.0 / 16.0, 10.0 / 16.0],
        uv_rot: 0,
        tint: false,
        cullface: 255,
        translucent: false,
    });
    let btn_model = CompiledModel {
        elements: vec![CompiledElement {
            from: [5.0 / 16.0, 0.0, 6.0 / 16.0],
            to: [11.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0],
            rot: None,
            faces: btn_faces,
        }],
        is_uniform_full_cube: false,
    };
    let def = ModBlockModelDef {
        models: vec![btn_model],
        rule: BlockstateRule::Variants(vec![(
            vec![
                ("face".to_string(), "wall".to_string()),
                ("facing".to_string(), "east".to_string()),
            ],
            ModelRefTransform {
                model_idx: 0,
                rot_x: 90,
                rot_y: 90,
                uvlock: true,
            },
        )]),
        default_box_count: 1,
    };
    let baked = def
        .bake_for_spec(
            "minecraft:oak_button[face=wall,facing=east]",
            &BTreeMap::new(),
            false,
            false,
            false,
        )
        .expect("baked wall button");
    let b = &baked.boxes[0];
    let f = b.faces[FACE_UP];
    let (pts, sts) = box_face_corners(FACE_UP, b.bmin, b.bmax);
    let mut world_pts = [[0.0f32; 3]; 4];
    let mut uvs = [[0.0f32; 2]; 4];
    for i in 0..4 {
        let r = mat3_vec(b.rot, pts[i]);
        world_pts[i] = [r[0] + b.trans[0], r[1] + b.trans[1], r[2] + b.trans[2]];
        uvs[i] = map_face_uv(f.uv, f.uv_rot, sts[i][0], sts[i][1]);
        // On FACE_EAST (+X), world-locked UV MUST equal (1 - z, 1 - y)!
        assert!(
            (uvs[i][0] - (1.0 - world_pts[i][2])).abs() < 1e-4,
            "Button wall U mismatch at corner {}: got {}, expected {}",
            i,
            uvs[i][0],
            1.0 - world_pts[i][2]
        );
        assert!(
            (uvs[i][1] - (1.0 - world_pts[i][1])).abs() < 1e-4,
            "Button wall V mismatch at corner {}: got {}, expected {}",
            i,
            uvs[i][1],
            1.0 - world_pts[i][1]
        );
    }

    // 2. Upside-down sandstone stair: lower slab [0,0,0]..[16,8,16], north face uv=[0, 8/16, 1, 1]
    //    Rotated x=180, uvlock=true (half=top): moves to y=[8..16], south face (+Z), must sample TOP half [0..0.5] UPRIGHT!
    let mut st_faces: [Option<CompiledFace>; 6] = [None; 6];
    st_faces[FACE_NORTH] = Some(CompiledFace {
        tile: 9,
        uv: [0.0, 0.5, 1.0, 1.0],
        uv_rot: 0,
        tint: false,
        cullface: FACE_NORTH as u8,
        translucent: false,
    });
    let st_def = ModBlockModelDef {
        models: vec![CompiledModel {
            elements: vec![CompiledElement {
                from: [0.0, 0.0, 0.0],
                to: [1.0, 0.5, 1.0],
                rot: None,
                faces: st_faces,
            }],
            is_uniform_full_cube: false,
        }],
        rule: BlockstateRule::Variants(vec![(
            vec![("half".to_string(), "top".to_string())],
            ModelRefTransform {
                model_idx: 0,
                rot_x: 180,
                rot_y: 0,
                uvlock: true,
            },
        )]),
        default_box_count: 1,
    };
    let st_baked = st_def
        .bake_for_spec(
            "minecraft:sandstone_stairs[half=top]",
            &BTreeMap::new(),
            false,
            false,
            false,
        )
        .expect("baked top stair");
    let sb = &st_baked.boxes[0];
    let sf = sb.faces[FACE_NORTH];
    let (spts, ssts) = box_face_corners(FACE_NORTH, sb.bmin, sb.bmax);
    for i in 0..4 {
        let r = mat3_vec(sb.rot, spts[i]);
        let wp = [r[0] + sb.trans[0], r[1] + sb.trans[1], r[2] + sb.trans[2]];
        let uv = map_face_uv(sf.uv, sf.uv_rot, ssts[i][0], ssts[i][1]);
        // On FACE_SOUTH (+Z), world-locked UV must equal (x, 1 - y), so y=1.0 maps to v=0.0 (smooth sandstone top rim)!
        assert!(
            (uv[0] - wp[0]).abs() < 1e-4 && (uv[1] - (1.0 - wp[1])).abs() < 1e-4,
            "Upside-down stair UV mismatch at corner {}: wp={:?}, uv={:?}",
            i,
            wp,
            uv
        );
    }
}

#[test]
fn test_non_overlapping_wall_has_zero_aabb_intersections() {
    let mut dummy_faces = [crate::mod_models::BakedFace::default(); 6];
    dummy_faces[FACE_UP] = crate::mod_models::BakedFace {
        present: true,
        tile: 42,
        uv: [0.0, 0.0, 1.0, 1.0],
        uv_rot: 0,
        tint: false,
        cullface: 255,
        translucent: false,
    };
    let orig = crate::mod_models::BakedBlockModel {
        boxes: vec![crate::mod_models::BakedBox {
            bmin: [0.25, 0.0, 0.25],
            bmax: [0.75, 1.0, 0.75],
            has_rot: false,
            rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            trans: [0.0, 0.0, 0.0],
            faces: dummy_faces,
        }],
        casts_shadow: true,
        is_opaque_full_cube: false,
    };

    let cases = [
        "minecraft:mossy_stone_brick_wall[east=tall,north=tall,south=tall,up=true,west=tall]",
        "minecraft:stone_brick_wall[east=low,north=tall,south=none,up=true,west=low]",
        "minecraft:stone_brick_wall[east=tall,north=tall,south=none,up=false,west=none]",
        "minecraft:stone_brick_wall[east=tall,north=low,south=tall,up=false,west=low]",
        "minecraft:stone_brick_wall[east=low,north=none,south=none,up=false,west=tall]",
    ];
    for spec in cases {
        let clean = vanilla_models_extra::rebuild_non_overlapping_wall_model(spec, &orig)
            .expect("clean wall model");
        assert!(!clean.boxes.is_empty());
        // Verify ZERO 3D volume overlap between any two boxes AND exact default_face_uv on every face!
        for i in 0..clean.boxes.len() {
            let a = &clean.boxes[i];
            for fi in 0..6 {
                let want = default_face_uv(fi, a.bmin, a.bmax);
                assert_eq!(a.faces[fi].uv, want);
            }
            for b in clean.boxes.iter().skip(i + 1) {
                let ox = a.bmax[0].min(b.bmax[0]) - a.bmin[0].max(b.bmin[0]);
                let oy = a.bmax[1].min(b.bmax[1]) - a.bmin[1].max(b.bmin[1]);
                let oz = a.bmax[2].min(b.bmax[2]) - a.bmin[2].max(b.bmin[2]);
                assert!(
                    ox <= 1e-4 || oy <= 1e-4 || oz <= 1e-4,
                    "Overlapping wall boxes in {}: A={:?}..{:?} vs B={:?}..{:?}",
                    spec,
                    a.bmin,
                    a.bmax,
                    b.bmin,
                    b.bmax
                );
            }
        }
    }
}

#[test]
fn test_intentionally_empty_variant_and_moving_piston_and_entities_cleanroom() {
    // 1. Intentionally empty model variant (`pitcher_crop[age=1,half=upper]`) returns Some(empty), NOT None!
    let mut f0: [Option<CompiledFace>; 6] = [None; 6];
    f0[FACE_UP] = Some(CompiledFace {
        tile: 5,
        uv: [0.0, 0.0, 1.0, 1.0],
        uv_rot: 0,
        tint: false,
        cullface: 255,
        translucent: false,
    });
    let def = ModBlockModelDef {
        models: vec![
            CompiledModel {
                elements: vec![CompiledElement {
                    from: [0.2, 0.0, 0.2],
                    to: [0.8, 0.3, 0.8],
                    rot: None,
                    faces: f0,
                }],
                is_uniform_full_cube: false,
            },
            CompiledModel {
                elements: Vec::new(),
                is_uniform_full_cube: false,
            },
        ],
        rule: BlockstateRule::Variants(vec![
            (
                vec![("half".to_string(), "lower".to_string())],
                ModelRefTransform {
                    model_idx: 0,
                    rot_x: 0,
                    rot_y: 0,
                    uvlock: false,
                },
            ),
            (
                vec![("half".to_string(), "upper".to_string())],
                ModelRefTransform {
                    model_idx: 1,
                    rot_x: 0,
                    rot_y: 0,
                    uvlock: false,
                },
            ),
        ]),
        default_box_count: 1,
    };
    let upper = def
        .bake_for_spec(
            "minecraft:pitcher_crop[age=1,half=upper]",
            &BTreeMap::new(),
            false,
            false,
            true,
        )
        .expect("upper pitcher_crop must return Some(empty), not None FullCube");
    assert!(upper.boxes.is_empty());

    // 2. Clean-room Palette checks: moving_piston invisible, shulker_box, banners, skulls, bell!
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut pal = Palette::load_with_auto_mc_jar(&assets, false);

    let mp = pal.get_or_insert("minecraft:moving_piston");
    let mp_bm = pal.vis(mp).baked_model.as_ref().expect("moving_piston bm");
    assert!(mp_bm.boxes.is_empty(), "moving_piston must be invisible");

    let shulker = pal.get_or_insert("minecraft:red_shulker_box[facing=east]");
    let sh_bm = pal.vis(shulker).baked_model.as_ref().expect("shulker bm");
    assert_eq!(sh_bm.boxes.len(), 1);
    assert!(sh_bm.boxes[0].has_rot, "facing=east shulker must rotate");

    let banner = pal.get_or_insert("minecraft:pink_banner[rotation=4]");
    let bn_bm = pal.vis(banner).baked_model.as_ref().expect("banner bm");
    assert_eq!(
        bn_bm.boxes.len(),
        3,
        "standing banner must have pole + crossbar + cloth"
    );

    let wbanner = pal.get_or_insert("minecraft:lime_wall_banner[facing=west]");
    let wb_bm = pal
        .vis(wbanner)
        .baked_model
        .as_ref()
        .expect("wall banner bm");
    assert_eq!(
        wb_bm.boxes.len(),
        2,
        "wall banner must have crossbar + cloth"
    );

    let piglin = pal.get_or_insert("minecraft:piglin_head[rotation=2]");
    let pg_bm = pal
        .vis(piglin)
        .baked_model
        .as_ref()
        .expect("piglin head bm");
    assert_eq!(
        pg_bm.boxes.len(),
        4,
        "piglin head must have cranium + snout + 2 angled ears"
    );

    let dragon = pal.get_or_insert("minecraft:dragon_head[rotation=0]");
    let dr_bm = pal
        .vis(dragon)
        .baked_model
        .as_ref()
        .expect("dragon head bm");
    assert_eq!(
        dr_bm.boxes.len(),
        7,
        "dragon head must have cranium + snout + jaw + 2 nostrils + 2 horns"
    );
}

#[test]
fn test_waterlogged_stained_glass_pane_order_and_single_top_water() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut world = crate::world::World::new_with_auto_mc_jar(&assets, false);
    let pane = world
        .palette
        .get_or_insert("minecraft:magenta_stained_glass_pane[waterlogged=true]");
    let water_tile = world.palette.water_tile();
    let pane_tile = world.palette.vis(pane).side_tile;
    world.set_id(4, 64, 4, pane);

    let bin = crate::mesher::mesh_chunk_binary(&world, 0, 0);
    assert_eq!(&bin[0..4], b"OCH3");
    let op_verts = u32::from_le_bytes([bin[16], bin[17], bin[18], bin[19]]) as usize;
    let tr_verts = u32::from_le_bytes([bin[20], bin[21], bin[22], bin[23]]) as usize;
    assert!(tr_verts >= 36, "expected water + pane translucent verts");

    let mut first_water_idx = None;
    let mut first_pane_idx = None;
    let mut water_up_tris = 0usize;
    let mut water_down_top_tris = 0usize;
    for vi in 0..tr_verts {
        let off = 24 + (op_verts + vi) * 16;
        let tile = u16::from_le_bytes([bin[off + 10], bin[off + 11]]);
        let meta = u16::from_le_bytes([bin[off + 12], bin[off + 13]]);
        let nrm = ((meta >> 8) & 7) as u8;
        let is_water = (meta & (1 << 12)) != 0;
        if is_water && tile == water_tile {
            if first_water_idx.is_none() {
                first_water_idx = Some(vi);
            }
            if nrm == 0 {
                water_up_tris += 1;
            }
            if nrm == 1 {
                water_down_top_tris += 1;
            }
        } else if tile == pane_tile && first_pane_idx.is_none() {
            first_pane_idx = Some(vi);
        }
    }
    assert!(
        first_water_idx < first_pane_idx,
        "Waterlogged translucent block must emit water BEFORE pane (water={:?}, pane={:?})",
        first_water_idx,
        first_pane_idx
    );
    // Single top quad = 6 verts (nrm=0), single bottom quad = 6 verts (nrm=1), NO duplicate reversed top quad!
    assert_eq!(water_up_tris, 6);
    assert_eq!(water_down_top_tris, 6);
}

#[test]
#[ignore]
fn test_real_jars_v188_visual_showcase_and_animations() {
    let jar_env = std::env::var("OURANIX_TEST_MC_JAR").ok();
    let Some(jar_str) = jar_env else {
        return;
    };
    let jars = [("jar", jar_str.as_str())];
    let src_meta = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("atlas_meta.json");
    let out_dir = std::env::temp_dir().join("ouranix_v188_renders");
    let _ = std::fs::create_dir_all(&out_dir);

    for (tag, jar_str) in jars {
        let jar_path = Path::new(jar_str);
        if !jar_path.is_file() {
            continue;
        }
        let tmp = std::env::temp_dir().join(format!("ouranix_v188_verify_{}", tag));
        let _ = std::fs::remove_dir_all(&tmp);
        let tmp_assets = tmp.join("assets");
        std::fs::create_dir_all(&tmp_assets).unwrap();
        std::fs::copy(&src_meta, tmp_assets.join("atlas_meta.json")).unwrap();

        crate::base_atlas::set_mc_jar_override(Some(jar_path.to_path_buf()));
        let loaded = crate::base_atlas::load_or_synthesize_base_atlas_ex(&tmp_assets, false);
        crate::base_atlas::set_mc_jar_override(None);

        // Verify vanilla JAR .mcmeta animations include campfire & sculk sensor tendrils!
        let anim_names: Vec<&str> = loaded
            .vanilla_jar_anims
            .iter()
            .map(|a| a.name.as_str())
            .collect();
        for required in [
            "minecraft:campfire_fire",
            "minecraft:campfire_log_lit",
            "minecraft:soul_campfire_fire",
            "minecraft:sculk_sensor_tendril_active",
            "minecraft:sculk_sensor_tendril_inactive",
        ] {
            assert!(
                anim_names.contains(&required),
                "[{}] Missing expected vanilla animation {} in {:?}",
                tag,
                required,
                anim_names
            );
        }

        let mut world = crate::world::World::new_with_auto_mc_jar(&tmp_assets, false);
        // Reload with our jar override so World gets the exact JAR
        crate::base_atlas::set_mc_jar_override(Some(jar_path.to_path_buf()));
        world.palette = Palette::load_with_auto_mc_jar(&tmp_assets, false);
        crate::base_atlas::set_mc_jar_override(None);

        // White quartz display pedestal
        let floor = world.palette.get_or_insert("minecraft:smooth_quartz");
        for z in 0..22 {
            for x in 0..28 {
                world.set_id(x, 63, z, floor);
            }
        }

        // Row 1 (z=2): Walls (mossy & stone brick, up=true & up=false corners) + Sandstone & Cut Copper upside-down stairs
        let row1 = [
            (
                2,
                "minecraft:mossy_stone_brick_wall[east=tall,north=tall,south=tall,up=true,west=tall]",
            ),
            (
                4,
                "minecraft:stone_brick_wall[east=tall,north=tall,south=none,up=false,west=none]",
            ),
            (
                6,
                "minecraft:stone_brick_wall[east=low,north=tall,south=low,up=true,west=none]",
            ),
            (
                8,
                "minecraft:sandstone_stairs[facing=north,half=top,shape=straight]",
            ),
            (
                10,
                "minecraft:sandstone_stairs[facing=east,half=top,shape=outer_left]",
            ),
            (
                12,
                "minecraft:cut_copper_stairs[facing=north,half=top,shape=straight]",
            ),
            (
                14,
                "minecraft:oxidized_cut_copper_stairs[facing=east,half=top,shape=inner_left]",
            ),
            (
                16,
                "minecraft:oak_button[face=wall,facing=east,powered=false]",
            ),
            (
                18,
                "minecraft:oak_button[face=wall,facing=south,powered=false]",
            ),
            (
                20,
                "minecraft:stone_button[face=wall,facing=east,powered=false]",
            ),
            (
                22,
                "minecraft:crimson_button[face=wall,facing=south,powered=false]",
            ),
            (24, "minecraft:grass_block[snowy=true]"),
            (26, "minecraft:grass_block[snowy=false]"),
        ];
        for (x, spec) in row1 {
            let id = world.palette.get_or_insert(spec);
            world.set_id(x, 64, 2, id);
        }

        // Row 2 (z=6): Chests (normal, trapped, double trapped left+right facing south), Shulker boxes, Moving piston (invisible!)
        let row2 = [
            (2, "minecraft:chest[facing=south,type=single]"),
            (4, "minecraft:trapped_chest[facing=south,type=single]"),
            (6, "minecraft:trapped_chest[facing=south,type=right]"),
            (7, "minecraft:trapped_chest[facing=south,type=left]"),
            (10, "minecraft:ender_chest[facing=south]"),
            (12, "minecraft:shulker_box[facing=up]"),
            (14, "minecraft:red_shulker_box[facing=south]"),
            (16, "minecraft:lime_shulker_box[facing=east]"),
            (18, "minecraft:moving_piston"),
            (20, "minecraft:pitcher_crop[age=1,half=lower]"),
            (20, "minecraft:pitcher_crop[age=1,half=upper]"), // placed at y=65 below!
            (
                22,
                "minecraft:chorus_plant[down=true,east=false,north=true,south=false,up=true,west=true]",
            ),
            (
                24,
                "minecraft:magenta_stained_glass_pane[east=true,north=true,south=false,waterlogged=true,west=false]",
            ),
        ];
        for &(x, spec) in &row2 {
            let id = world.palette.get_or_insert(spec);
            let y = if spec.contains("half=upper") { 65 } else { 64 };
            world.set_id(x, y, 6, id);
        }
        // Assert moving_piston + pitcher_crop upper are invisible
        let mp_id = world.palette.get_or_insert("minecraft:moving_piston");
        assert!(
            world
                .palette
                .vis(mp_id)
                .baked_model
                .as_ref()
                .unwrap()
                .boxes
                .is_empty()
        );
        let pc_up = world
            .palette
            .get_or_insert("minecraft:pitcher_crop[age=1,half=upper]");
        assert!(
            world
                .palette
                .vis(pc_up)
                .baked_model
                .as_ref()
                .unwrap()
                .boxes
                .is_empty()
        );

        // Row 3 (z=10): All 7 Mob Skulls/Heads + Bells (floor, ceiling, single_wall, double_wall)
        let row3 = [
            (2, "minecraft:skeleton_skull[rotation=0]"),
            (4, "minecraft:wither_skeleton_skull[rotation=0]"),
            (6, "minecraft:zombie_head[rotation=0]"),
            (8, "minecraft:creeper_head[rotation=0]"),
            (10, "minecraft:player_head[rotation=0]"),
            (12, "minecraft:piglin_head[rotation=0]"),
            (15, "minecraft:dragon_head[rotation=0]"),
            (18, "minecraft:bell[attachment=floor,facing=north]"),
            (20, "minecraft:bell[attachment=ceiling,facing=north]"),
            (22, "minecraft:bell[attachment=double_wall,facing=north]"),
            (24, "minecraft:bell[attachment=single_wall,facing=east]"),
        ];
        for (x, spec) in row3 {
            let id = world.palette.get_or_insert(spec);
            world.set_id(x, 64, 10, id);
        }

        // Row 4 (z=15): Standing Signs (rotated 0/1/2/3), Banners (pink, cyan, red, black), Campfire, Sculk Sensor
        let row4 = [
            (2, "minecraft:acacia_sign[rotation=1]"),
            (4, "minecraft:crimson_sign[rotation=2]"),
            (6, "minecraft:bamboo_sign[rotation=3]"),
            (
                8,
                "minecraft:crimson_hanging_sign[attached=false,rotation=0]",
            ),
            (10, "minecraft:oak_hanging_sign[attached=true,rotation=0]"),
            (12, "minecraft:pink_banner[rotation=0]"),
            (14, "minecraft:cyan_banner[rotation=2]"),
            (16, "minecraft:red_banner[rotation=14]"),
            (18, "minecraft:yellow_wall_banner[facing=south]"),
            (21, "minecraft:campfire[facing=south,lit=true]"),
            (23, "minecraft:soul_campfire[facing=south,lit=true]"),
            (
                25,
                "minecraft:calibrated_sculk_sensor[facing=south,sculk_sensor_phase=active]",
            ),
        ];
        for (x, spec) in row4 {
            let id = world.palette.get_or_insert(spec);
            let y = if spec.contains("_wall_banner") {
                65
            } else {
                64
            };
            world.set_id(x, y, 15, id);
        }

        let mk_view = |cam: [f32; 3], look_at: [f32; 3], fov_deg: f32| crate::raycast::CameraView {
            cam,
            look_at,
            fov_deg,
            width: 1280,
            height: 720,
            max_dist: 120.0,
            time_of_day: "day",
            clip_y: None,
        };
        let png1 = crate::raycast::render_camera_png(
            &world,
            &mk_view([14.0, 74.0, 27.0], [14.0, 64.5, 8.0], 52.0),
        );
        std::fs::write(out_dir.join(format!("verify_{}_overview.png", tag)), &png1).unwrap();

        let png2 = crate::raycast::render_camera_png(
            &world,
            &mk_view([8.5, 67.5, 16.5], [9.5, 64.5, 5.5], 45.0),
        );
        std::fs::write(out_dir.join(format!("verify_{}_closeup1.png", tag)), &png2).unwrap();

        let png3 = crate::raycast::render_camera_png(
            &world,
            &mk_view([19.5, 68.5, 22.0], [16.0, 65.0, 12.0], 48.0),
        );
        std::fs::write(out_dir.join(format!("verify_{}_closeup2.png", tag)), &png3).unwrap();

        let png4 = crate::raycast::render_camera_png(
            &world,
            &mk_view([14.0, 67.0, 9.0], [14.0, 64.5, 2.0], 48.0),
        );
        std::fs::write(out_dir.join(format!("verify_{}_row1.png", tag)), &png4).unwrap();

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
