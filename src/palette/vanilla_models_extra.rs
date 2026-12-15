//! Authentic Mojang 3D baked models for BlockEntityRenderer vanilla blocks whose geometry
//! is not stored in `assets/minecraft/models/block/*.json`:
//! - Beds (`*_bed`, all 16 colors: elevated mattress, oak underside, 2 outer corner legs, pillow/blanket)
//! - Chests (`chest`, `trapped_chest`, `ender_chest`, `*_copper_chest`: single & left/right double + latch)
//! - Signs (`*_sign` 16-angle standing post + board, `*_wall_sign` wall-mounted board)
//! - Hanging Signs (`*_hanging_sign` vertical/V-angled iron chains, `*_wall_hanging_sign` top crossbar + chains)
//!
//! Uses real entity textures extracted at runtime from the user's local `client.jar` when available,
//! and falls back gracefully to clean-room procedural block tiles otherwise.

use std::collections::HashMap;
use std::sync::Arc;

use super::shapes::{BlockShape, extract_prop};
use crate::mod_models::{
    BakedBlockModel, BakedBox, BakedFace, FACE_DOWN, FACE_EAST, FACE_NORTH, FACE_SOUTH, FACE_UP,
    FACE_WEST, mat3_vec,
};

const S: f32 = 1.0 / 16.0;

fn rot_y_deg(deg: f32) -> [[f32; 3]; 3] {
    let (s, c) = deg.to_radians().sin_cos();
    [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]
}

fn rot_z_deg(deg: f32) -> [[f32; 3]; 3] {
    let (s, c) = deg.to_radians().sin_cos();
    [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]
}

fn mat3_mul(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0f32; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    o
}

fn mk_face(tile: u16, uv_px: [f32; 4]) -> BakedFace {
    BakedFace {
        present: true,
        tile,
        uv: [uv_px[0] * S, uv_px[1] * S, uv_px[2] * S, uv_px[3] * S],
        uv_rot: 0,
        tint: false,
        cullface: 255,
        translucent: false,
    }
}

fn apply_pivot_rot(mut b: BakedBox, pivot_px: [f32; 3], r: [[f32; 3]; 3]) -> BakedBox {
    let pivot = [pivot_px[0] * S, pivot_px[1] * S, pivot_px[2] * S];
    if !b.has_rot {
        let rp = mat3_vec(r, pivot);
        b.has_rot = true;
        b.rot = r;
        b.trans = [pivot[0] - rp[0], pivot[1] - rp[1], pivot[2] - rp[2]];
    } else {
        let dt = [
            b.trans[0] - pivot[0],
            b.trans[1] - pivot[1],
            b.trans[2] - pivot[2],
        ];
        let rdt = mat3_vec(r, dt);
        b.rot = mat3_mul(r, b.rot);
        b.trans = [rdt[0] + pivot[0], rdt[1] + pivot[1], rdt[2] + pivot[2]];
    }
    b
}

fn apply_center_rot(b: BakedBox, r: [[f32; 3]; 3]) -> BakedBox {
    apply_pivot_rot(b, [8.0, 8.0, 8.0], r)
}

fn mk_solid_box(bmin: [f32; 3], bmax: [f32; 3], faces: [BakedFace; 6]) -> BakedBox {
    BakedBox {
        bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
        bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
        has_rot: false,
        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        trans: [0.0, 0.0, 0.0],
        faces,
    }
}

fn wood_prefix<'a>(base: &'a str, suffix: &str) -> &'a str {
    base.strip_suffix(suffix).unwrap_or("oak")
}

/// Build an authentic 3D entity-rendered vanilla model when `shape` is `Bed`, `ChestLike`, `Sign`,
/// or `HangingSign`. Returns `None` for non-entity shapes.
#[allow(clippy::too_many_arguments)]
pub fn build_entity_baked_model(
    base: &str,
    full_spec: &str,
    shape: BlockShape,
    tile: u16,
    oak_planks_tile: u16,
    white_wool_tile: u16,
    iron_chain_tile: u16,
    entity_tiles: Option<&HashMap<String, u16>>,
) -> Option<Arc<BakedBlockModel>> {
    match shape {
        BlockShape::Bed => {
            let color = base.strip_suffix("_bed").unwrap_or("red");
            let is_head = matches!(extract_prop(full_spec, "part"), Some("head"));
            let y_cw: f32 = match extract_prop(full_spec, "facing") {
                Some("east") => 90.0,
                Some("south") => 180.0,
                Some("west") => 270.0,
                _ => 0.0, // north (-Z is head end)
            };

            let under_t = entity_tiles
                .and_then(|m| m.get("bed_wood_under").copied())
                .unwrap_or(oak_planks_tile);
            let leg_t = entity_tiles
                .and_then(|m| m.get("bed_leg").copied())
                .unwrap_or(under_t);
            let top_key = if is_head {
                format!("bed_{}_head_top", color)
            } else {
                format!("bed_{}_foot_top", color)
            };
            let has_jar_bed = entity_tiles.is_some_and(|m| m.contains_key(&top_key));
            let top_t = entity_tiles
                .and_then(|m| m.get(&top_key).copied())
                .unwrap_or(tile);
            let sides_t = entity_tiles
                .and_then(|m| m.get(&format!("bed_{}_sides", color)).copied())
                .unwrap_or(tile);
            let ends_t = entity_tiles
                .and_then(|m| m.get(&format!("bed_{}_ends", color)).copied())
                .unwrap_or(tile);

            let mut boxes = Vec::with_capacity(5);
            if has_jar_bed {
                let (sy0, sy1) = if is_head { (0.0, 6.0) } else { (6.0, 12.0) };
                let mut mfaces = [BakedFace::default(); 6];
                mfaces[FACE_UP] = mk_face(top_t, [0.0, 0.0, 16.0, 16.0]);
                mfaces[FACE_DOWN] = mk_face(under_t, [0.0, 0.0, 16.0, 16.0]);
                // FACE_WEST s=0 is North (-Z); FACE_EAST s=1 is North (-Z), so flip U on FACE_EAST
                // so the white pillow end stays aligned to North (-Z) on both left & right sides!
                mfaces[FACE_WEST] = mk_face(sides_t, [0.0, sy0, 16.0, sy1]);
                mfaces[FACE_EAST] = mk_face(sides_t, [16.0, sy0, 0.0, sy1]);
                if is_head {
                    mfaces[FACE_NORTH] = mk_face(ends_t, [0.0, 0.0, 16.0, 6.0]);
                    mfaces[FACE_SOUTH] = mk_face(ends_t, [0.0, 6.0, 16.0, 12.0]);
                } else {
                    mfaces[FACE_SOUTH] = mk_face(ends_t, [0.0, 6.0, 16.0, 12.0]);
                    mfaces[FACE_NORTH] = mk_face(ends_t, [0.0, 6.0, 16.0, 12.0]);
                }
                boxes.push(mk_solid_box([0.0, 3.0, 0.0], [16.0, 9.0, 16.0], mfaces));
            } else {
                // Clean-room fallback: 2px oak wooden frame + 4px flush blanket/pillow mattress
                let mut base_faces = [BakedFace::default(); 6];
                for f in &mut base_faces {
                    *f = mk_face(oak_planks_tile, [0.0, 0.0, 16.0, 2.0]);
                }
                base_faces[FACE_UP] = mk_face(oak_planks_tile, [0.0, 0.0, 16.0, 16.0]);
                base_faces[FACE_DOWN] = mk_face(oak_planks_tile, [0.0, 0.0, 16.0, 16.0]);
                boxes.push(mk_solid_box([0.0, 3.0, 0.0], [16.0, 5.0, 16.0], base_faces));

                if is_head {
                    let mut wfaces = [BakedFace::default(); 6];
                    for f in &mut wfaces {
                        *f = mk_face(white_wool_tile, [0.0, 0.0, 16.0, 4.0]);
                    }
                    wfaces[FACE_UP] = mk_face(white_wool_tile, [0.0, 0.0, 16.0, 8.0]);
                    wfaces[FACE_DOWN] = BakedFace::default();
                    wfaces[FACE_SOUTH] = BakedFace::default();
                    boxes.push(mk_solid_box([0.0, 5.0, 0.0], [16.0, 9.0, 8.0], wfaces));

                    let mut cfaces = [BakedFace::default(); 6];
                    for f in &mut cfaces {
                        *f = mk_face(tile, [0.0, 0.0, 16.0, 4.0]);
                    }
                    cfaces[FACE_UP] = mk_face(tile, [0.0, 8.0, 16.0, 16.0]);
                    cfaces[FACE_DOWN] = BakedFace::default();
                    cfaces[FACE_NORTH] = BakedFace::default();
                    boxes.push(mk_solid_box([0.0, 5.0, 8.0], [16.0, 9.0, 16.0], cfaces));
                } else {
                    let mut cfaces = [BakedFace::default(); 6];
                    for f in &mut cfaces {
                        *f = mk_face(tile, [0.0, 0.0, 16.0, 4.0]);
                    }
                    cfaces[FACE_UP] = mk_face(tile, [0.0, 0.0, 16.0, 16.0]);
                    cfaces[FACE_DOWN] = BakedFace::default();
                    boxes.push(mk_solid_box([0.0, 5.0, 0.0], [16.0, 9.0, 16.0], cfaces));
                }
            }

            // 2 wooden outer corner legs (3x3x3 px at y=0..3)
            let mut lfaces = [BakedFace::default(); 6];
            let leg_uv = if has_jar_bed {
                [0.0, 0.0, 16.0, 16.0]
            } else {
                [0.0, 0.0, 3.0, 3.0]
            };
            for f in &mut lfaces {
                *f = mk_face(leg_t, leg_uv);
            }
            let (lz0, lz1) = if is_head { (0.0, 3.0) } else { (13.0, 16.0) };
            boxes.push(mk_solid_box([0.0, 0.0, lz0], [3.0, 3.0, lz1], lfaces));
            boxes.push(mk_solid_box([13.0, 0.0, lz0], [16.0, 3.0, lz1], lfaces));

            if y_cw != 0.0 {
                let r = rot_y_deg(-y_cw);
                boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
            }
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }

        BlockShape::ChestLike => {
            let kind = match base {
                "trapped_chest" => "trapped",
                "ender_chest" => "ender",
                b if b.contains("oxidized_copper_chest") => "copper_oxidized",
                b if b.contains("weathered_copper_chest") => "copper_weathered",
                b if b.contains("exposed_copper_chest") => "copper_exposed",
                b if b.contains("copper_chest") => "copper",
                _ => "normal",
            };
            let ctype = if base == "ender_chest" {
                "single"
            } else {
                extract_prop(full_spec, "type").unwrap_or("single")
            };
            let is_left = ctype == "left";
            let is_right = ctype == "right";
            let variant_key = if is_left {
                format!("{}_left", kind)
            } else if is_right {
                format!("{}_right", kind)
            } else {
                kind.to_string()
            };
            let norm_variant_key = if is_left {
                "normal_left"
            } else if is_right {
                "normal_right"
            } else {
                "normal"
            };
            let lookup = |part: &str| -> u16 {
                entity_tiles
                    .and_then(|m| {
                        m.get(&format!("chest_{}_{}", variant_key, part))
                            .or_else(|| m.get(&format!("chest_{}_{}", norm_variant_key, part)))
                            .or_else(|| m.get(&format!("chest_{}_{}", kind, part)))
                            .or_else(|| m.get(&format!("chest_normal_{}", part)))
                            .copied()
                    })
                    .unwrap_or(tile)
            };
            let top_t = lookup("top");
            let front_t = lookup("front");
            let back_t = entity_tiles
                .and_then(|m| {
                    m.get(&format!("chest_{}_back", variant_key))
                        .or_else(|| m.get(&format!("chest_{}_back", norm_variant_key)))
                        .or_else(|| m.get(&format!("chest_{}_side", variant_key)))
                        .or_else(|| m.get(&format!("chest_{}_back", kind)))
                        .or_else(|| m.get(&format!("chest_{}_side", kind)))
                        .or_else(|| m.get("chest_normal_back"))
                        .or_else(|| m.get("chest_normal_side"))
                        .copied()
                })
                .unwrap_or(front_t);
            let side_t = lookup("side");
            let latch_t = lookup("latch");

            // Authentic MC Java ChestBlock.getConnectedDirection for canonical `facing=north` (-Z front):
            // - `type=left` connects to NORTH.getClockWise() = +X (East): body [1..16], half-latch [15..16], open +X seam
            // - `type=right` connects to NORTH.getCounterClockWise() = -X (West): body [0..15], half-latch [0..1], open -X seam
            // - `type=single`: centered body [1..15], full latch [7..9]
            let (bx0, bx1, lx0, lx1) = if is_left {
                (1.0f32, 16.0f32, 15.0f32, 16.0f32)
            } else if is_right {
                (0.0f32, 15.0f32, 0.0f32, 1.0f32)
            } else {
                (1.0f32, 15.0f32, 7.0f32, 9.0f32)
            };
            // On `normal_left`/`normal_right`, lid top_box2 has open seam on its texture-left (`left`) or
            // texture-right (`right`), which flips horizontally onto `FACE_UP` (+X east = s=1, -X west = s=0).
            let top_uv = if is_left || is_right {
                [16.0, 0.0, 0.0, 16.0]
            } else {
                [0.0, 0.0, 16.0, 16.0]
            };
            let mut bfaces = [BakedFace::default(); 6];
            bfaces[FACE_UP] = mk_face(top_t, top_uv);
            bfaces[FACE_DOWN] = mk_face(top_t, top_uv);
            bfaces[FACE_NORTH] = mk_face(front_t, [0.0, 0.0, 16.0, 16.0]);
            bfaces[FACE_SOUTH] = mk_face(back_t, [0.0, 0.0, 16.0, 16.0]);
            if !is_right {
                bfaces[FACE_WEST] = mk_face(side_t, [0.0, 0.0, 16.0, 16.0]);
            }
            if !is_left {
                bfaces[FACE_EAST] = mk_face(side_t, [0.0, 0.0, 16.0, 16.0]);
            }
            let body = mk_solid_box([bx0, 0.0, 1.0], [bx1, 14.0, 15.0], bfaces);

            let mut lfaces = [BakedFace::default(); 6];
            for (fi, f) in lfaces.iter_mut().enumerate() {
                if (is_left && fi == FACE_EAST) || (is_right && fi == FACE_WEST) {
                    continue;
                }
                *f = mk_face(latch_t, [0.0, 0.0, 16.0, 16.0]);
            }
            let latch = mk_solid_box([lx0, 7.0, 0.0], [lx1, 11.0, 1.0], lfaces);

            let y_cw: f32 = match extract_prop(full_spec, "facing") {
                Some("east") => 90.0,
                Some("south") => 180.0,
                Some("west") => 270.0,
                _ => 0.0, // north (-Z front)
            };
            let mut boxes = vec![body, latch];
            if y_cw != 0.0 {
                let r = rot_y_deg(-y_cw);
                boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
            }
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }

        BlockShape::Sign { wall, .. } => {
            let wood = if wall {
                wood_prefix(base, "_wall_sign")
            } else {
                wood_prefix(base, "_sign")
            };
            let sign_t = entity_tiles
                .and_then(|m| m.get(&format!("sign_{}", wood)).copied())
                .unwrap_or(tile);
            let has_jar_sign =
                entity_tiles.is_some_and(|m| m.contains_key(&format!("sign_{}", wood)));
            let board_uv = if has_jar_sign {
                [0.0, 0.0, 16.0, 12.0]
            } else {
                [0.0, 0.0, 16.0, 8.0]
            };
            let post_uv = if has_jar_sign {
                [0.0, 12.0, 16.0, 16.0]
            } else {
                [6.0, 0.0, 8.0, 14.0]
            };
            let mut bfaces = [BakedFace::default(); 6];
            for f in &mut bfaces {
                *f = mk_face(sign_t, board_uv);
            }
            let mut boxes = Vec::with_capacity(2);
            if wall {
                // Canonical `facing=north`: clings to south wall (z=14.5..16.0), front faces -Z
                boxes.push(mk_solid_box([0.0, 4.5, 14.5], [16.0, 12.5, 16.0], bfaces));
                let y_cw: f32 = match extract_prop(full_spec, "facing") {
                    Some("east") => 90.0,
                    Some("south") => 180.0,
                    Some("west") => 270.0,
                    _ => 0.0,
                };
                if y_cw != 0.0 {
                    let r = rot_y_deg(-y_cw);
                    boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
                }
            } else {
                boxes.push(mk_solid_box([0.0, 8.5, 7.25], [16.0, 16.0, 8.75], bfaces));
                let mut pfaces = [BakedFace::default(); 6];
                for f in &mut pfaces {
                    *f = mk_face(sign_t, post_uv);
                }
                boxes.push(mk_solid_box([7.25, 0.0, 7.25], [8.75, 8.5, 8.75], pfaces));
                let rot_idx = extract_prop(full_spec, "rotation")
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(0)
                    & 15;
                if rot_idx != 0 {
                    let r = rot_y_deg(-(rot_idx as f32) * 22.5);
                    boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
                }
            }
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: false,
                is_opaque_full_cube: false,
            }))
        }

        BlockShape::HangingSign { .. } => {
            let is_wall = base.ends_with("_wall_hanging_sign");
            let wood = if is_wall {
                wood_prefix(base, "_wall_hanging_sign")
            } else {
                wood_prefix(base, "_hanging_sign")
            };
            let hsign_t = entity_tiles
                .and_then(|m| m.get(&format!("hsign_{}", wood)).copied())
                .unwrap_or(tile);
            let has_jar_hs =
                entity_tiles.is_some_and(|m| m.contains_key(&format!("hsign_{}", wood)));
            let board_uv = if has_jar_hs {
                [0.0, 0.0, 16.0, 12.0]
            } else {
                [1.0, 2.0, 15.0, 12.0]
            };
            let bar_uv = if has_jar_hs {
                [0.0, 12.0, 16.0, 16.0]
            } else {
                [0.0, 0.0, 16.0, 4.0]
            };

            // Hanging board: 14x10x2 px centered at y=0..10, z=7..9
            let mut bfaces = [BakedFace::default(); 6];
            for f in &mut bfaces {
                *f = mk_face(hsign_t, board_uv);
            }
            let mut boxes = Vec::with_capacity(6);
            boxes.push(mk_solid_box([1.0, 0.0, 7.0], [15.0, 10.0, 9.0], bfaces));

            // Helper: crossed X iron chain link strip centered at (cx_px, y0..y1, z=8)
            let mk_chain = |cx_px: f32, y0_px: f32, y1_px: f32, tilt_z_deg: f32| -> [BakedBox; 2] {
                let mk_strip = |uv_px: [f32; 4], ry_deg: f32| -> BakedBox {
                    let mut cfaces = [BakedFace::default(); 6];
                    cfaces[FACE_NORTH] = mk_face(iron_chain_tile, uv_px);
                    cfaces[FACE_SOUTH] = mk_face(iron_chain_tile, uv_px);
                    let raw = BakedBox {
                        bmin: [(cx_px - 1.5) * S, y0_px * S, 7.85 * S],
                        bmax: [(cx_px + 1.5) * S, y1_px * S, 8.15 * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces: cfaces,
                    };
                    let pivot = [cx_px, y0_px, 8.0];
                    let r = if tilt_z_deg.abs() > 0.1 {
                        mat3_mul(rot_z_deg(tilt_z_deg), rot_y_deg(ry_deg))
                    } else {
                        rot_y_deg(ry_deg)
                    };
                    apply_pivot_rot(raw, pivot, r)
                };
                [
                    mk_strip([0.0, 0.0, 3.0, (y1_px - y0_px).clamp(3.0, 16.0)], 45.0),
                    mk_strip([3.0, 0.0, 6.0, (y1_px - y0_px).clamp(3.0, 16.0)], -45.0),
                ]
            };

            if is_wall {
                // Horizontal stripped-log crossbar [0,14,6]..[16,16,10] + vertical iron chains y=10..14
                let mut bar_faces = [BakedFace::default(); 6];
                for f in &mut bar_faces {
                    *f = mk_face(hsign_t, bar_uv);
                }
                boxes.push(mk_solid_box(
                    [0.0, 14.0, 6.0],
                    [16.0, 16.0, 10.0],
                    bar_faces,
                ));
                boxes.extend(mk_chain(3.0, 10.0, 14.0, 0.0));
                boxes.extend(mk_chain(13.0, 10.0, 14.0, 0.0));
                let y_cw: f32 = match extract_prop(full_spec, "facing") {
                    Some("east") => 90.0,
                    Some("south") => 180.0,
                    Some("west") => 270.0,
                    _ => 0.0,
                };
                if y_cw != 0.0 {
                    let r = rot_y_deg(-y_cw);
                    boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
                }
            } else {
                let attached = matches!(extract_prop(full_spec, "attached"), Some("true"));
                if attached {
                    // Angled V-chains converging from (3,10) & (13,10) up to (8,16)
                    boxes.extend(mk_chain(3.0, 10.0, 17.8, -39.0));
                    boxes.extend(mk_chain(13.0, 10.0, 17.8, 39.0));
                } else {
                    // Straight ceiling chains at x=3 & x=13 (y=10..16)
                    boxes.extend(mk_chain(3.0, 10.0, 16.0, 0.0));
                    boxes.extend(mk_chain(13.0, 10.0, 16.0, 0.0));
                }
                let rot_idx = extract_prop(full_spec, "rotation")
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(0)
                    & 15;
                if rot_idx != 0 {
                    let r = rot_y_deg(-(rot_idx as f32) * 22.5);
                    boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
                }
            }

            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: false,
                is_opaque_full_cube: false,
            }))
        }

        _ => None,
    }
}
