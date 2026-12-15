use super::geometry::block_tint_kind;
use super::shapes::{BlockShape, extract_prop};
use std::sync::Arc;

/// Build authentic Mojang 3D baked models (with exact sprite-sheet pixel UVs + double-sided planes)
/// for vanilla blocks whose textures use packed Mojang sprite sheets (Brewing Stand, Lanterns, Hanging Lanterns,
/// Iron/Copper Chains, End Rods, All Copper Lightning Rods, Candles, Flower Pots, Conduit, Heavy Core, Lever).
/// Shared automatically across Ouranix Studio WebGL2, GPU/CPU Raytracer, `render_block_states`, HTML Showcase & GLB!
pub(super) struct VanillaModelTiles {
    pub(super) top_tile: u16,
    pub(super) tile: u16,
    pub(super) bottom_tile: u16,
    pub(super) cobble_tile: u16,
    pub(super) dark_oak_tile: u16,
    pub(super) stone_tile: u16,
    pub(super) bamboo_stalk_tile: u16,
    pub(super) dirt_tile: u16,
    pub(super) oak_planks_tile: u16,
    pub(super) lectern_sides_tile: u16,
    pub(super) cauldron_inner_tile: u16,
    pub(super) cauldron_content_tile: Option<(u16, bool)>,
    pub(super) brewing_stand_base_tile: u16,
    pub(super) pumpkin_side_tile: u16,
    pub(super) potted_plant_tile: Option<(u16, bool)>,
}

pub(super) fn build_vanilla_baked_model(
    base: &str,
    full_spec: &str,
    shape: BlockShape,
    tiles: VanillaModelTiles,
) -> Option<Arc<crate::mod_models::BakedBlockModel>> {
    let VanillaModelTiles {
        top_tile,
        tile,
        bottom_tile,
        cobble_tile,
        dark_oak_tile,
        stone_tile,
        bamboo_stalk_tile,
        dirt_tile,
        oak_planks_tile,
        lectern_sides_tile,
        cauldron_inner_tile,
        cauldron_content_tile,
        brewing_stand_base_tile,
        pumpkin_side_tile,
        potted_plant_tile,
    } = tiles;
    use crate::mod_models::{
        BakedBlockModel, BakedBox, BakedFace, FACE_DOWN, FACE_EAST, FACE_NORTH, FACE_SOUTH,
        FACE_UP, FACE_WEST,
    };

    const S: f32 = 1.0 / 16.0;
    const UV_PAD: f32 = 0.08; // micro-inset in MC texels so NearestFilter never bleeds into adjacent transparent sprite pixels!
    let mk_face_tile = |ftile: u16, uv: [f32; 4]| -> BakedFace {
        let u0 = if uv[0] <= uv[2] {
            uv[0] + UV_PAD
        } else {
            uv[0] - UV_PAD
        };
        let u1 = if uv[0] <= uv[2] {
            uv[2] - UV_PAD
        } else {
            uv[2] + UV_PAD
        };
        let v0 = if uv[1] <= uv[3] {
            uv[1] + UV_PAD
        } else {
            uv[1] - UV_PAD
        };
        let v1 = if uv[1] <= uv[3] {
            uv[3] - UV_PAD
        } else {
            uv[3] + UV_PAD
        };
        BakedFace {
            present: true,
            tile: ftile,
            uv: [u0 * S, v0 * S, u1 * S, v1 * S],
            uv_rot: 0,
            tint: false,
            cullface: 255,
            translucent: false,
        }
    };
    let mk_face = |uv: [f32; 4]| -> BakedFace { mk_face_tile(tile, uv) };
    let mk_box_tile = |ftile: u16,
                       bmin: [f32; 3],
                       bmax: [f32; 3],
                       side_uv: [f32; 4],
                       top_uv: [f32; 4],
                       bot_uv: [f32; 4]|
     -> BakedBox {
        let mut faces = [BakedFace::default(); 6];
        faces[FACE_UP] = mk_face_tile(ftile, top_uv);
        faces[FACE_DOWN] = mk_face_tile(ftile, bot_uv);
        faces[FACE_EAST] = mk_face_tile(ftile, side_uv);
        faces[FACE_WEST] = mk_face_tile(ftile, side_uv);
        faces[FACE_SOUTH] = mk_face_tile(ftile, side_uv);
        faces[FACE_NORTH] = mk_face_tile(ftile, side_uv);
        BakedBox {
            bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
            bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
            has_rot: false,
            rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            trans: [0.0, 0.0, 0.0],
            faces,
        }
    };
    let mk_box = |bmin: [f32; 3],
                  bmax: [f32; 3],
                  side_uv: [f32; 4],
                  top_uv: [f32; 4],
                  bot_uv: [f32; 4]|
     -> BakedBox { mk_box_tile(tile, bmin, bmax, side_uv, top_uv, bot_uv) };
    let mat3_mul = |a: [[f32; 3]; 3], b: [[f32; 3]; 3]| -> [[f32; 3]; 3] {
        let mut out = [[0.0f32; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
            }
        }
        out
    };
    let mat3_vec = |m: [[f32; 3]; 3], v: [f32; 3]| -> [f32; 3] {
        [
            m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
            m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
            m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
        ]
    };
    let rot_y = |deg: f32| -> [[f32; 3]; 3] {
        let (s, c) = deg.to_radians().sin_cos();
        [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]
    };
    let rot_x = |deg: f32| -> [[f32; 3]; 3] {
        let (s, c) = deg.to_radians().sin_cos();
        [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]]
    };
    let rot_z = |deg: f32| -> [[f32; 3]; 3] {
        let (s, c) = deg.to_radians().sin_cos();
        [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]
    };
    let rotate_cull = |cf: u8, r: [[f32; 3]; 3]| -> u8 {
        if cf >= 6 {
            return 255;
        }
        let n0 = match cf as usize {
            FACE_UP => [0.0, 1.0, 0.0],
            FACE_DOWN => [0.0, -1.0, 0.0],
            FACE_EAST => [1.0, 0.0, 0.0],
            FACE_WEST => [-1.0, 0.0, 0.0],
            FACE_SOUTH => [0.0, 0.0, 1.0],
            _ => [0.0, 0.0, -1.0],
        };
        let n = mat3_vec(r, n0);
        if n[1] > 0.99 {
            FACE_UP as u8
        } else if n[1] < -0.99 {
            FACE_DOWN as u8
        } else if n[0] > 0.99 {
            FACE_EAST as u8
        } else if n[0] < -0.99 {
            FACE_WEST as u8
        } else if n[2] > 0.99 {
            FACE_SOUTH as u8
        } else if n[2] < -0.99 {
            FACE_NORTH as u8
        } else {
            255
        }
    };
    let apply_pivot_rot = |mut b: BakedBox, pivot_px: [f32; 3], r: [[f32; 3]; 3]| -> BakedBox {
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
        for f in &mut b.faces {
            if f.present && f.cullface < 6 {
                f.cullface = rotate_cull(f.cullface, r);
            }
        }
        b
    };
    let apply_center_rot =
        |b: BakedBox, r: [[f32; 3]; 3]| -> BakedBox { apply_pivot_rot(b, [8.0, 8.0, 8.0], r) };
    // Double-sided thin vertical plane strip centered at Z=8, rotated by `r` around block center (0.5, 0.5, 0.5)!
    let mk_chain_plane = |y0_px: f32, y1_px: f32, uv: [f32; 4], r: [[f32; 3]; 3]| -> BakedBox {
        let mut faces = [BakedFace::default(); 6];
        faces[FACE_SOUTH] = mk_face(uv);
        faces[FACE_NORTH] = mk_face(uv);
        let b = BakedBox {
            bmin: [6.5 * S, y0_px * S, 7.75 * S],
            bmax: [9.5 * S, y1_px * S, 8.25 * S],
            has_rot: false,
            rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            trans: [0.0, 0.0, 0.0],
            faces,
        };
        apply_center_rot(b, r)
    };

    match shape {
        BlockShape::Lantern { hanging } => {
            let dy = if hanging { 1.0 } else { 0.0 };
            let mut boxes = Vec::with_capacity(6);
            // 1) Main glowing lantern body (6x7x6 px): sides UV [0,2,6,9], top/bot UV [0,9,6,15]
            boxes.push(mk_box(
                [5.0, dy, 5.0],
                [11.0, dy + 7.0, 11.0],
                [0.0, 2.0, 6.0, 9.0],
                [0.0, 9.0, 6.0, 15.0],
                [0.0, 9.0, 6.0, 15.0],
            ));
            // 2) Top cap collar (4x2x4 px): sides UV [1,0,5,2], top/bot UV [1,10,5,14]
            boxes.push(mk_box(
                [6.0, dy + 7.0, 6.0],
                [10.0, dy + 9.0, 10.0],
                [1.0, 0.0, 5.0, 2.0],
                [1.0, 10.0, 5.0, 14.0],
                [1.0, 10.0, 5.0, 14.0],
            ));
            // 3) Top handle ring (standing) OR full 3-link hanging ceiling chain (hanging=true)!
            if hanging {
                boxes.push(mk_chain_plane(
                    10.0,
                    12.0,
                    [11.0, 10.0, 14.0, 12.0],
                    rot_y(45.0),
                ));
                boxes.push(mk_chain_plane(
                    10.0,
                    12.0,
                    [11.0, 10.0, 14.0, 12.0],
                    rot_y(-45.0),
                ));
                boxes.push(mk_chain_plane(
                    11.0,
                    15.0,
                    [11.0, 1.0, 14.0, 5.0],
                    rot_y(-45.0),
                ));
                boxes.push(mk_chain_plane(
                    14.0,
                    16.0,
                    [11.0, 6.0, 14.0, 8.0],
                    rot_y(45.0),
                ));
            } else {
                boxes.push(mk_chain_plane(
                    9.0,
                    11.0,
                    [11.0, 10.0, 14.0, 12.0],
                    rot_y(45.0),
                ));
                boxes.push(mk_chain_plane(
                    9.0,
                    11.0,
                    [11.0, 10.0, 14.0, 12.0],
                    rot_y(-45.0),
                ));
            }
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::ChainRod { axis } => {
            // Exact Mojang chain.json: two crossed ±45° 3x16 px strips using UV [0,0,3,16] & [3,0,6,16]!
            let axis_r = match axis {
                1 => rot_z(90.0),                                         // X-axis horizontal chain
                2 => rot_x(90.0),                                         // Z-axis horizontal chain
                _ => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], // Y-axis vertical chain
            };
            let boxes = vec![
                mk_chain_plane(
                    0.0,
                    16.0,
                    [0.0, 0.0, 3.0, 16.0],
                    mat3_mul(axis_r, rot_y(45.0)),
                ),
                mk_chain_plane(
                    0.0,
                    16.0,
                    [3.0, 0.0, 6.0, 16.0],
                    mat3_mul(axis_r, rot_y(-45.0)),
                ),
            ];
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: false,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::EndRod { axis } => {
            let facing_r = match extract_prop(full_spec, "facing") {
                Some("down") => rot_x(180.0),
                Some("north") => rot_x(-90.0),
                Some("south") => rot_x(90.0),
                Some("east") => rot_z(-90.0),
                Some("west") => rot_z(90.0),
                _ => match axis {
                    1 => rot_z(-90.0),
                    2 => rot_x(90.0),
                    _ => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                },
            };
            let is_lightning = base.contains("lightning_rod");
            let raw_boxes = if is_lightning {
                vec![
                    mk_box(
                        [7.0, 0.0, 7.0],
                        [9.0, 12.0, 9.0],
                        [0.0, 4.0, 2.0, 16.0],
                        [0.0, 0.0, 2.0, 2.0],
                        [0.0, 0.0, 2.0, 2.0],
                    ),
                    mk_box(
                        [6.0, 12.0, 6.0],
                        [10.0, 16.0, 10.0],
                        [0.0, 0.0, 4.0, 4.0],
                        [0.0, 0.0, 4.0, 4.0],
                        [0.0, 0.0, 4.0, 4.0],
                    ),
                ]
            } else {
                // Authentic Mojang end_rod.json
                vec![
                    mk_box(
                        [6.0, 0.0, 6.0],
                        [10.0, 1.0, 10.0],
                        [2.0, 6.0, 6.0, 7.0],
                        [2.0, 2.0, 6.0, 6.0],
                        [2.0, 2.0, 6.0, 6.0],
                    ),
                    mk_box(
                        [7.0, 1.0, 7.0],
                        [9.0, 16.0, 9.0],
                        [0.0, 0.0, 2.0, 15.0],
                        [0.0, 0.0, 2.0, 2.0],
                        [0.0, 0.0, 2.0, 2.0],
                    ),
                ]
            };
            let boxes = raw_boxes
                .into_iter()
                .map(|b| apply_center_rot(b, facing_r))
                .collect();
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: false,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::Grindstone { facing, face } => {
            // Authentic Mojang 5-box multi-material 3D Grindstone (`models/block/grindstone.json`):
            // 2 dark oak wood legs + 2 stone pivot brackets + central grinding wheel, rotated for floor/wall/ceiling x N/S/W/E!
            let raw_boxes = [
                // Left & right dark oak legs
                mk_box_tile(
                    dark_oak_tile,
                    [2.0, 0.0, 6.0],
                    [4.0, 7.0, 10.0],
                    [0.0, 0.0, 4.0, 7.0],
                    [0.0, 0.0, 2.0, 4.0],
                    [0.0, 0.0, 2.0, 4.0],
                ),
                mk_box_tile(
                    dark_oak_tile,
                    [12.0, 0.0, 6.0],
                    [14.0, 7.0, 10.0],
                    [0.0, 0.0, 4.0, 7.0],
                    [0.0, 0.0, 2.0, 4.0],
                    [0.0, 0.0, 2.0, 4.0],
                ),
                // Left & right stone pivot arms supporting the axle
                mk_box_tile(
                    stone_tile,
                    [2.0, 7.0, 5.0],
                    [4.0, 13.0, 11.0],
                    [0.0, 0.0, 6.0, 6.0],
                    [0.0, 0.0, 2.0, 6.0],
                    [0.0, 0.0, 2.0, 6.0],
                ),
                mk_box_tile(
                    stone_tile,
                    [12.0, 7.0, 5.0],
                    [14.0, 13.0, 11.0],
                    [0.0, 0.0, 6.0, 6.0],
                    [0.0, 0.0, 2.0, 6.0],
                    [0.0, 0.0, 2.0, 6.0],
                ),
                // Central round grinding wheel (8x12x12 px)
                mk_box_tile(
                    tile,
                    [4.0, 4.0, 2.0],
                    [12.0, 16.0, 14.0],
                    [2.0, 2.0, 14.0, 14.0],
                    [4.0, 2.0, 12.0, 14.0],
                    [4.0, 2.0, 12.0, 14.0],
                ),
            ];
            let rx = match face {
                1 => rot_x(-90.0), // wall-mounted: base legs attach flush to back wall, wheel projects outward!
                2 => rot_x(180.0), // ceiling-mounted: base legs attach flush to ceiling, wheel hangs down!
                _ => rot_x(0.0),   // floor-mounted
            };
            let ry = match facing {
                1 => rot_y(180.0), // south (+Z)
                2 => rot_y(90.0),  // west (-X)
                3 => rot_y(-90.0), // east (+X)
                _ => rot_y(0.0),   // north (-Z)
            };
            let rot = mat3_mul(ry, rx);
            let need_rot = face != 0 || facing != 0;
            let boxes = raw_boxes
                .into_iter()
                .map(|b| {
                    if need_rot {
                        apply_center_rot(b, rot)
                    } else {
                        b
                    }
                })
                .collect();
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::Lectern { facing } => {
            // Exact Mojang `models/block/lectern.json`:
            // 1) Base plate [0,0,0]..[16,2,16] (`lectern_base` + `oak_planks` underside)
            // 2) Pedestal post [4,2,4]..[12,15,12] (`lectern_front` N/S + `lectern_sides` E/W rotated 90°)
            // 3) -22.5° X-sloped reading desk [0.0125,12,3]..[15.9875,16,16] around [8,8,8] (`lectern_top` + `lectern_sides` + `oak_planks`)
            let mk_rot_face = |ftile: u16, uv: [f32; 4], uv_rot: u8| -> BakedFace {
                let mut f = mk_face_tile(ftile, uv);
                f.uv_rot = uv_rot;
                f
            };
            let mut base_faces = [BakedFace::default(); 6];
            base_faces[FACE_NORTH] = mk_face_tile(bottom_tile, [0.0, 14.0, 16.0, 16.0]);
            base_faces[FACE_EAST] = mk_face_tile(bottom_tile, [0.0, 6.0, 16.0, 8.0]);
            base_faces[FACE_SOUTH] = mk_face_tile(bottom_tile, [0.0, 6.0, 16.0, 8.0]);
            base_faces[FACE_WEST] = mk_face_tile(bottom_tile, [0.0, 6.0, 16.0, 8.0]);
            base_faces[FACE_UP] = mk_rot_face(bottom_tile, [0.0, 0.0, 16.0, 16.0], 2);
            base_faces[FACE_DOWN] = mk_face_tile(oak_planks_tile, [0.0, 0.0, 16.0, 16.0]);
            let base_box = BakedBox {
                bmin: [0.0, 0.0, 0.0],
                bmax: [16.0 * S, 2.0 * S, 16.0 * S],
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces: base_faces,
            };

            let mut post_faces = [BakedFace::default(); 6];
            post_faces[FACE_NORTH] = mk_face_tile(tile, [0.0, 0.0, 8.0, 13.0]);
            post_faces[FACE_SOUTH] = mk_face_tile(tile, [8.0, 3.0, 16.0, 16.0]);
            post_faces[FACE_EAST] = mk_rot_face(lectern_sides_tile, [2.0, 16.0, 15.0, 8.0], 1);
            post_faces[FACE_WEST] = mk_rot_face(lectern_sides_tile, [2.0, 8.0, 15.0, 16.0], 1);
            let post_box = BakedBox {
                bmin: [4.0 * S, 2.0 * S, 4.0 * S],
                bmax: [12.0 * S, 15.0 * S, 12.0 * S],
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces: post_faces,
            };

            let mut desk_faces = [BakedFace::default(); 6];
            desk_faces[FACE_NORTH] = mk_face_tile(lectern_sides_tile, [0.0, 0.0, 16.0, 4.0]);
            desk_faces[FACE_SOUTH] = mk_face_tile(lectern_sides_tile, [0.0, 4.0, 16.0, 8.0]);
            desk_faces[FACE_EAST] = mk_face_tile(lectern_sides_tile, [0.0, 4.0, 13.0, 8.0]);
            desk_faces[FACE_WEST] = mk_face_tile(lectern_sides_tile, [0.0, 4.0, 13.0, 8.0]);
            desk_faces[FACE_UP] = mk_rot_face(top_tile, [0.0, 1.0, 16.0, 14.0], 2);
            desk_faces[FACE_DOWN] = mk_face_tile(oak_planks_tile, [0.0, 0.0, 16.0, 13.0]);
            let desk_box = BakedBox {
                bmin: [0.0125 * S, 12.0 * S, 3.0 * S],
                bmax: [15.9875 * S, 16.0 * S, 16.0 * S],
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces: desk_faces,
            };

            // MC blockstate `lectern.json`: north=0°, east=90° CW, south=180°, west=270° CW
            let y_ccw = match facing {
                3 => -90.0f32, // east
                1 => 180.0f32, // south
                2 => 90.0f32,  // west
                _ => 0.0f32,   // north
            };
            let ry = rot_y(y_ccw);
            let desk_r = mat3_mul(ry, rot_x(-22.5));
            let boxes = if y_ccw != 0.0 {
                vec![
                    apply_center_rot(base_box, ry),
                    apply_center_rot(post_box, ry),
                    apply_center_rot(desk_box, desk_r),
                ]
            } else {
                vec![base_box, post_box, apply_center_rot(desk_box, rot_x(-22.5))]
            };
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::FlowerPot { potted } => {
            // Exact Mojang 5-element hollow `models/block/flower_pot.json` (4 solid 1px rim walls + inner dirt cube!)
            let mk_pot_wall = |bmin: [f32; 3],
                               bmax: [f32; 3],
                               up_uv: [f32; 4],
                               dn_uv: [f32; 4],
                               n_uv: [f32; 4],
                               s_uv: [f32; 4],
                               ew_uv: Option<[f32; 4]>|
             -> BakedBox {
                let mut faces = [BakedFace::default(); 6];
                faces[FACE_UP] = mk_face(up_uv);
                faces[FACE_DOWN] = mk_face(dn_uv);
                faces[FACE_NORTH] = mk_face(n_uv);
                faces[FACE_SOUTH] = mk_face(s_uv);
                if let Some(ew) = ew_uv {
                    faces[FACE_WEST] = mk_face(ew);
                    faces[FACE_EAST] = mk_face(ew);
                }
                BakedBox {
                    bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
                    bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces,
                }
            };
            let mut boxes = Vec::with_capacity(if potted { 7 } else { 5 });
            // West wall [5,0,5]..[6,6,11]
            boxes.push(mk_pot_wall(
                [5.0, 0.0, 5.0],
                [6.0, 6.0, 11.0],
                [5.0, 5.0, 6.0, 11.0],
                [5.0, 5.0, 6.0, 11.0],
                [10.0, 10.0, 11.0, 16.0],
                [5.0, 10.0, 6.0, 16.0],
                Some([5.0, 10.0, 11.0, 16.0]),
            ));
            // East wall [10,0,5]..[11,6,11]
            boxes.push(mk_pot_wall(
                [10.0, 0.0, 5.0],
                [11.0, 6.0, 11.0],
                [10.0, 5.0, 11.0, 11.0],
                [10.0, 5.0, 11.0, 11.0],
                [5.0, 10.0, 6.0, 16.0],
                [10.0, 10.0, 11.0, 16.0],
                Some([5.0, 10.0, 11.0, 16.0]),
            ));
            // North wall [6,0,5]..[10,6,6]
            boxes.push(mk_pot_wall(
                [6.0, 0.0, 5.0],
                [10.0, 6.0, 6.0],
                [6.0, 5.0, 10.0, 6.0],
                [6.0, 10.0, 10.0, 11.0],
                [6.0, 10.0, 10.0, 16.0],
                [6.0, 10.0, 10.0, 16.0],
                None,
            ));
            // South wall [6,0,10]..[10,6,11]
            boxes.push(mk_pot_wall(
                [6.0, 0.0, 10.0],
                [10.0, 6.0, 11.0],
                [6.0, 10.0, 10.0, 11.0],
                [6.0, 5.0, 10.0, 6.0],
                [6.0, 10.0, 10.0, 16.0],
                [6.0, 10.0, 10.0, 16.0],
                None,
            ));
            // Inner dirt fill [6,0,6]..[10,4,10] (real dirt top + terracotta bottom)
            let mut dirt_faces = [BakedFace::default(); 6];
            dirt_faces[FACE_UP] = mk_face_tile(dirt_tile, [6.0, 6.0, 10.0, 10.0]);
            dirt_faces[FACE_DOWN] = mk_face([6.0, 12.0, 10.0, 16.0]);
            boxes.push(BakedBox {
                bmin: [6.0 * S, 0.0, 6.0 * S],
                bmax: [10.0 * S, 4.0 * S, 10.0 * S],
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces: dirt_faces,
            });
            // Optional potted plant sitting inside the soil (`potted_*`)
            if potted && let Some((ptile, ptint)) = potted_plant_tile {
                if matches!(base, "potted_azalea_bush" | "potted_flowering_azalea_bush") {
                    // Authentic Mojang `template_potted_azalea_bush`: crossed stem + 8x6x8 top foliage canopy!
                    let mut pf = mk_face_tile(ptile, [0.0, 0.0, 16.0, 16.0]);
                    pf.tint = ptint;
                    let mut pfaces = [BakedFace::default(); 6];
                    pfaces[FACE_SOUTH] = pf;
                    pfaces[FACE_NORTH] = pf;
                    let stem = BakedBox {
                        bmin: [4.0 * S, 4.0 * S, 7.96 * S],
                        bmax: [12.0 * S, 10.0 * S, 8.04 * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces: pfaces,
                    };
                    boxes.push(apply_center_rot(stem.clone(), rot_y(45.0)));
                    boxes.push(apply_center_rot(stem, rot_y(-45.0)));
                    boxes.push(mk_box_tile(
                        ptile,
                        [4.0, 10.0, 4.0],
                        [12.0, 16.0, 12.0],
                        [0.0, 0.0, 16.0, 12.0],
                        [0.0, 0.0, 16.0, 16.0],
                        [0.0, 0.0, 16.0, 16.0],
                    ));
                } else {
                    let mut pf = mk_face_tile(ptile, [0.0, 0.0, 16.0, 16.0]);
                    pf.tint = ptint;
                    let mut pfaces = [BakedFace::default(); 6];
                    pfaces[FACE_SOUTH] = pf;
                    pfaces[FACE_NORTH] = pf;
                    let sprig = BakedBox {
                        bmin: [2.6 * S, 4.0 * S, 7.96 * S],
                        bmax: [13.4 * S, 16.0 * S, 8.04 * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces: pfaces,
                    };
                    boxes.push(apply_center_rot(sprig.clone(), rot_y(45.0)));
                    boxes.push(apply_center_rot(sprig, rot_y(-45.0)));
                }
            }
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::Door { facing, open } => {
            // Exact Mojang `door_{top,bottom}_{left,right}[_open].json` + `iron_door.json` blockstate rotations!
            let is_upper = matches!(extract_prop(full_spec, "half"), Some("upper"));
            let is_right = matches!(extract_prop(full_spec, "hinge"), Some("right"));
            let dtile = if is_upper { top_tile } else { bottom_tile };

            let mut faces = [BakedFace::default(); 6];
            let flip_face = is_right ^ open;
            faces[FACE_WEST] = mk_face_tile(
                dtile,
                if flip_face {
                    [16.0, 0.0, 0.0, 16.0]
                } else {
                    [0.0, 0.0, 16.0, 16.0]
                },
            );
            faces[FACE_EAST] = mk_face_tile(
                dtile,
                if flip_face {
                    [0.0, 0.0, 16.0, 16.0]
                } else {
                    [16.0, 0.0, 0.0, 16.0]
                },
            );
            let (n_uv, s_uv) = if !open {
                ([3.0, 0.0, 0.0, 16.0], [0.0, 0.0, 3.0, 16.0])
            } else if !is_right {
                ([0.0, 0.0, 3.0, 16.0], [0.0, 0.0, 3.0, 16.0])
            } else {
                ([3.0, 0.0, 0.0, 16.0], [3.0, 0.0, 0.0, 16.0])
            };
            faces[FACE_NORTH] = mk_face_tile(dtile, n_uv);
            faces[FACE_SOUTH] = mk_face_tile(dtile, s_uv);
            if is_upper {
                let mut up_f = mk_face_tile(
                    dtile,
                    if is_right {
                        [0.0, 0.0, 16.0, 3.0]
                    } else {
                        [0.0, 3.0, 16.0, 0.0]
                    },
                );
                up_f.uv_rot = if flip_face { 3 } else { 1 };
                faces[FACE_UP] = up_f;
            } else {
                let mut dn_f = mk_face_tile(
                    dtile,
                    if is_right {
                        [0.0, 13.0, 16.0, 16.0]
                    } else {
                        [0.0, 16.0, 16.0, 13.0]
                    },
                );
                dn_f.uv_rot = if flip_face { 3 } else { 1 };
                faces[FACE_DOWN] = dn_f;
            }

            let base_y_cw: i32 = match facing {
                3 => 0,   // east
                1 => 90,  // south
                2 => 180, // west
                _ => 270, // north
            };
            let y_cw = if !open {
                base_y_cw
            } else if is_right {
                (base_y_cw + 270) % 360
            } else {
                (base_y_cw + 90) % 360
            };
            let mut door_box = BakedBox {
                bmin: [0.0, 0.0, 0.0],
                bmax: [3.0 * S, 16.0 * S, 16.0 * S],
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces,
            };
            if y_cw != 0 {
                door_box = apply_center_rot(door_box, rot_y(-(y_cw as f32)));
            }
            Some(Arc::new(BakedBlockModel {
                boxes: vec![door_box],
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::WallFlat { facing } => {
            // Authentic Mojang zero-edge-cap double-sided plane at 15.2/16 (ladder, vine, glow_lichen)!
            // ONLY front + back faces are present (zero top/bottom/side bars, zero 2px double-rung shadow box!).
            let tinted = base == "vine";
            let mut f_front = mk_face([0.0, 0.0, 16.0, 16.0]);
            f_front.tint = tinted;
            let mut f_back = mk_face([16.0, 0.0, 0.0, 16.0]);
            f_back.tint = tinted;
            let mut faces = [BakedFace::default(); 6];
            let (bmin, bmax) = match facing {
                1 => {
                    // south (+Z): clings to north wall (z ≈ 0.05)
                    faces[FACE_SOUTH] = f_front;
                    faces[FACE_NORTH] = f_back;
                    ([0.0, 0.0, 0.76 * S], [1.0, 1.0, 0.84 * S])
                }
                2 => {
                    // west (-X): clings to east wall (x ≈ 0.95)
                    faces[FACE_WEST] = f_front;
                    faces[FACE_EAST] = f_back;
                    ([15.16 * S, 0.0, 0.0], [15.24 * S, 1.0, 1.0])
                }
                3 => {
                    // east (+X): clings to west wall (x ≈ 0.05)
                    faces[FACE_EAST] = f_front;
                    faces[FACE_WEST] = f_back;
                    ([0.76 * S, 0.0, 0.0], [0.84 * S, 1.0, 1.0])
                }
                _ => {
                    // north (-Z): clings to south wall (z ≈ 0.95)
                    faces[FACE_NORTH] = f_front;
                    faces[FACE_SOUTH] = f_back;
                    ([0.0, 0.0, 15.16 * S], [1.0, 1.0, 15.24 * S])
                }
            };
            let b = BakedBox {
                bmin,
                bmax,
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces,
            };
            Some(Arc::new(BakedBlockModel {
                boxes: vec![b],
                casts_shadow: false,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::FenceGate { facing, open } => {
            // Exact Mojang 8-element `template_fence_gate[_wall][_open].json` (honors facing, open, in_wall!)
            let in_wall = matches!(extract_prop(full_spec, "in_wall"), Some("true"));
            let dy = if in_wall { -3.0f32 } else { 0.0f32 };
            let mk_fg_box = |bmin: [f32; 3],
                             bmax: [f32; 3],
                             down_uv: [f32; 4],
                             up_uv: [f32; 4],
                             n_uv: Option<[f32; 4]>,
                             s_uv: Option<[f32; 4]>,
                             w_uv: Option<([f32; 4], u8)>,
                             e_uv: Option<([f32; 4], u8)>|
             -> BakedBox {
                let mut faces = [BakedFace::default(); 6];
                faces[FACE_DOWN] = mk_face(down_uv);
                faces[FACE_UP] = mk_face(up_uv);
                if let Some(uv) = n_uv {
                    faces[FACE_NORTH] = mk_face(uv);
                }
                if let Some(uv) = s_uv {
                    faces[FACE_SOUTH] = mk_face(uv);
                }
                if let Some((uv, cf)) = w_uv {
                    let mut f = mk_face(uv);
                    f.cullface = cf;
                    faces[FACE_WEST] = f;
                }
                if let Some((uv, cf)) = e_uv {
                    let mut f = mk_face(uv);
                    f.cullface = cf;
                    faces[FACE_EAST] = f;
                }
                BakedBox {
                    bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
                    bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces,
                }
            };
            let mut boxes = Vec::with_capacity(8);
            // Left & right outer posts ([0..2] & [14..16], y=5..16 + dy, z=7..9)
            boxes.push(mk_fg_box(
                [0.0, 5.0 + dy, 7.0],
                [2.0, 16.0 + dy, 9.0],
                [0.0, 7.0, 2.0, 9.0],
                [0.0, 7.0, 2.0, 9.0],
                Some([0.0, 0.0, 2.0, 11.0]),
                Some([0.0, 0.0, 2.0, 11.0]),
                Some(([7.0, 0.0, 9.0, 11.0], FACE_WEST as u8)),
                Some(([7.0, 0.0, 9.0, 11.0], 255)),
            ));
            boxes.push(mk_fg_box(
                [14.0, 5.0 + dy, 7.0],
                [16.0, 16.0 + dy, 9.0],
                [14.0, 7.0, 16.0, 9.0],
                [14.0, 7.0, 16.0, 9.0],
                Some([14.0, 0.0, 16.0, 11.0]),
                Some([14.0, 0.0, 16.0, 11.0]),
                Some(([7.0, 0.0, 9.0, 11.0], 255)),
                Some(([7.0, 0.0, 9.0, 11.0], FACE_EAST as u8)),
            ));
            if !open {
                // Closed double-door leaves: 2 inner vertical stiles + 4 horizontal rails (leaving 2 open windows!)
                boxes.push(mk_fg_box(
                    [6.0, 6.0 + dy, 7.0],
                    [8.0, 15.0 + dy, 9.0],
                    [6.0, 7.0, 8.0, 9.0],
                    [6.0, 7.0, 8.0, 9.0],
                    Some([6.0, 1.0, 8.0, 10.0]),
                    Some([6.0, 1.0, 8.0, 10.0]),
                    Some(([7.0, 1.0, 9.0, 10.0], 255)),
                    Some(([7.0, 1.0, 9.0, 10.0], 255)),
                ));
                boxes.push(mk_fg_box(
                    [8.0, 6.0 + dy, 7.0],
                    [10.0, 15.0 + dy, 9.0],
                    [8.0, 7.0, 10.0, 9.0],
                    [8.0, 7.0, 10.0, 9.0],
                    Some([8.0, 1.0, 10.0, 10.0]),
                    Some([8.0, 1.0, 10.0, 10.0]),
                    Some(([7.0, 1.0, 9.0, 10.0], 255)),
                    Some(([7.0, 1.0, 9.0, 10.0], 255)),
                ));
                for &(x0, x1) in &[(2.0f32, 6.0f32), (10.0f32, 14.0f32)] {
                    boxes.push(mk_fg_box(
                        [x0, 6.0 + dy, 7.0],
                        [x1, 9.0 + dy, 9.0],
                        [x0, 7.0, x1, 9.0],
                        [x0, 7.0, x1, 9.0],
                        Some([x0, 7.0, x1, 10.0]),
                        Some([x0, 7.0, x1, 10.0]),
                        None,
                        None,
                    ));
                    boxes.push(mk_fg_box(
                        [x0, 12.0 + dy, 7.0],
                        [x1, 15.0 + dy, 9.0],
                        [x0, 7.0, x1, 9.0],
                        [x0, 7.0, x1, 9.0],
                        Some([x0, 1.0, x1, 4.0]),
                        Some([x0, 1.0, x1, 4.0]),
                        None,
                        None,
                    ));
                }
            } else {
                // Open double-door leaves swung 90° toward +Z (`facing=south` canonical): z=9..15!
                for &(x0, x1) in &[(0.0f32, 2.0f32), (14.0f32, 16.0f32)] {
                    boxes.push(mk_fg_box(
                        [x0, 6.0 + dy, 13.0],
                        [x1, 15.0 + dy, 15.0],
                        [x0, 13.0, x1, 15.0],
                        [x0, 13.0, x1, 15.0],
                        Some([x0, 1.0, x1, 10.0]),
                        Some([x0, 1.0, x1, 10.0]),
                        Some(([13.0, 1.0, 15.0, 10.0], 255)),
                        Some(([13.0, 1.0, 15.0, 10.0], 255)),
                    ));
                    boxes.push(mk_fg_box(
                        [x0, 6.0 + dy, 9.0],
                        [x1, 9.0 + dy, 13.0],
                        [x0, 9.0, x1, 13.0],
                        [x0, 9.0, x1, 13.0],
                        None,
                        None,
                        Some(([13.0, 7.0, 15.0, 10.0], 255)),
                        Some(([13.0, 7.0, 15.0, 10.0], 255)),
                    ));
                    boxes.push(mk_fg_box(
                        [x0, 12.0 + dy, 9.0],
                        [x1, 15.0 + dy, 13.0],
                        [x0, 9.0, x1, 13.0],
                        [x0, 9.0, x1, 13.0],
                        None,
                        None,
                        Some(([13.0, 1.0, 15.0, 4.0], 255)),
                        Some(([13.0, 1.0, 15.0, 4.0], 255)),
                    ));
                }
            }
            // Mojang blockstate: south=0°, west=90° CW, north=180°, east=270° CW
            let y_cw: i32 = match facing {
                1 => 0,   // south
                2 => 90,  // west
                0 => 180, // north
                _ => 270, // east
            };
            if y_cw != 0 {
                let r = rot_y(-(y_cw as f32));
                boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
            }
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::Trapdoor { facing, top, open } => {
            // Exact Mojang `template_orientable_trapdoor_{bottom,top,open}.json` & `template_trapdoor_{bottom,top,open}.json`!
            let is_orientable = matches!(
                base,
                "spruce_trapdoor"
                    | "birch_trapdoor"
                    | "jungle_trapdoor"
                    | "acacia_trapdoor"
                    | "mangrove_trapdoor"
                    | "cherry_trapdoor"
                    | "bamboo_trapdoor"
                    | "crimson_trapdoor"
                    | "warped_trapdoor"
                    | "pale_oak_trapdoor"
            );
            let mk_td_face = |uv: [f32; 4], uv_rot: u8, cull: u8| -> BakedFace {
                let mut f = mk_face(uv);
                f.uv_rot = uv_rot;
                f.cullface = cull;
                f
            };
            let mut faces = [BakedFace::default(); 6];
            let (bmin, bmax, x_cw, y_cw) = if !open {
                let (y0, y1, up_cf, dn_cf) = if top {
                    (13.0f32, 16.0f32, FACE_UP as u8, 255u8)
                } else {
                    (0.0f32, 3.0f32, 255u8, FACE_DOWN as u8)
                };
                if is_orientable {
                    faces[FACE_DOWN] = mk_td_face([0.0, 0.0, 16.0, 16.0], 0, dn_cf);
                    faces[FACE_UP] = mk_td_face([0.0, 16.0, 16.0, 0.0], 0, up_cf);
                    faces[FACE_NORTH] = mk_td_face([0.0, 0.0, 16.0, 3.0], 0, FACE_NORTH as u8);
                    faces[FACE_SOUTH] = mk_td_face([0.0, 0.0, 16.0, 3.0], 0, FACE_SOUTH as u8);
                    faces[FACE_WEST] = mk_td_face([0.0, 0.0, 16.0, 3.0], 0, FACE_WEST as u8);
                    faces[FACE_EAST] = mk_td_face([0.0, 0.0, 16.0, 3.0], 0, FACE_EAST as u8);
                    let yc = match facing {
                        3 => 90,
                        1 => 180,
                        2 => 270,
                        _ => 0,
                    };
                    ([0.0, y0, 0.0], [16.0, y1, 16.0], 0i32, yc)
                } else {
                    faces[FACE_DOWN] = mk_td_face([0.0, 0.0, 16.0, 16.0], 0, dn_cf);
                    faces[FACE_UP] = mk_td_face([0.0, 0.0, 16.0, 16.0], 0, up_cf);
                    faces[FACE_NORTH] = mk_td_face([0.0, 16.0, 16.0, 13.0], 0, FACE_NORTH as u8);
                    faces[FACE_SOUTH] = mk_td_face([0.0, 16.0, 16.0, 13.0], 0, FACE_SOUTH as u8);
                    faces[FACE_WEST] = mk_td_face([0.0, 16.0, 16.0, 13.0], 0, FACE_WEST as u8);
                    faces[FACE_EAST] = mk_td_face([0.0, 16.0, 16.0, 13.0], 0, FACE_EAST as u8);
                    ([0.0, y0, 0.0], [16.0, y1, 16.0], 0i32, 0i32)
                }
            } else if is_orientable {
                faces[FACE_DOWN] = mk_td_face([0.0, 0.0, 16.0, 3.0], 0, FACE_DOWN as u8);
                faces[FACE_UP] = mk_td_face([0.0, 3.0, 16.0, 0.0], 0, FACE_UP as u8);
                faces[FACE_NORTH] = mk_td_face([0.0, 16.0, 16.0, 0.0], 0, 255);
                faces[FACE_SOUTH] = mk_td_face([0.0, 16.0, 16.0, 0.0], 0, FACE_SOUTH as u8);
                faces[FACE_WEST] = mk_td_face([0.0, 0.0, 16.0, 3.0], 1, FACE_WEST as u8);
                faces[FACE_EAST] = mk_td_face([0.0, 3.0, 16.0, 0.0], 1, FACE_EAST as u8);
                let (xc, yc) = if top {
                    let y = match facing {
                        3 => 270,
                        1 => 0,
                        2 => 90,
                        _ => 180,
                    };
                    (180i32, y)
                } else {
                    let y = match facing {
                        3 => 90,
                        1 => 180,
                        2 => 270,
                        _ => 0,
                    };
                    (0i32, y)
                };
                ([0.0, 0.0, 13.0], [16.0, 16.0, 16.0], xc, yc)
            } else {
                faces[FACE_DOWN] = mk_td_face([0.0, 13.0, 16.0, 16.0], 0, FACE_DOWN as u8);
                faces[FACE_UP] = mk_td_face([0.0, 16.0, 16.0, 13.0], 0, FACE_UP as u8);
                faces[FACE_NORTH] = mk_td_face([0.0, 0.0, 16.0, 16.0], 0, 255);
                faces[FACE_SOUTH] = mk_td_face([0.0, 0.0, 16.0, 16.0], 0, FACE_SOUTH as u8);
                faces[FACE_WEST] = mk_td_face([16.0, 0.0, 13.0, 16.0], 0, FACE_WEST as u8);
                faces[FACE_EAST] = mk_td_face([13.0, 0.0, 16.0, 16.0], 0, FACE_EAST as u8);
                let yc = match facing {
                    3 => 90,
                    1 => 180,
                    2 => 270,
                    _ => 0,
                };
                ([0.0, 0.0, 13.0], [16.0, 16.0, 16.0], 0i32, yc)
            };
            let mut td_box = BakedBox {
                bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
                bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces,
            };
            if x_cw != 0 || y_cw != 0 {
                let rx = if x_cw != 0 {
                    rot_x(-(x_cw as f32))
                } else {
                    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
                };
                let ry = if y_cw != 0 {
                    rot_y(-(y_cw as f32))
                } else {
                    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
                };
                td_box = apply_center_rot(td_box, mat3_mul(ry, rx));
            }
            Some(Arc::new(BakedBlockModel {
                boxes: vec![td_box],
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::Cauldron => {
            // Exact Mojang 13-element `cauldron.json` + optional liquid plane (`water`/`lava`/`powder_snow` level 1..=3)!
            let auto_uv = |fidx: usize, bmin: [f32; 3], bmax: [f32; 3]| -> [f32; 4] {
                match fidx {
                    FACE_UP => [bmin[0], bmin[2], bmax[0], bmax[2]],
                    FACE_DOWN => [bmin[0], 16.0 - bmax[2], bmax[0], 16.0 - bmin[2]],
                    FACE_NORTH => [
                        16.0 - bmax[0],
                        16.0 - bmax[1],
                        16.0 - bmin[0],
                        16.0 - bmin[1],
                    ],
                    FACE_SOUTH => [bmin[0], 16.0 - bmax[1], bmax[0], 16.0 - bmin[1]],
                    FACE_WEST => [bmin[2], 16.0 - bmax[1], bmax[2], 16.0 - bmin[1]],
                    _ => [
                        16.0 - bmax[2],
                        16.0 - bmax[1],
                        16.0 - bmin[2],
                        16.0 - bmin[1],
                    ],
                }
            };
            let mk_caul =
                |bmin: [f32; 3], bmax: [f32; 3], fspecs: &[(usize, u16, u8)]| -> BakedBox {
                    let mut faces = [BakedFace::default(); 6];
                    for &(fidx, ftile, cf) in fspecs {
                        let mut f = mk_face_tile(ftile, auto_uv(fidx, bmin, bmax));
                        f.cullface = cf;
                        faces[fidx] = f;
                    }
                    BakedBox {
                        bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
                        bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces,
                    }
                };
            let mut boxes = Vec::with_capacity(14);
            // 4 outer rim walls (y=3..16, 2px thick)
            boxes.push(mk_caul(
                [0.0, 3.0, 0.0],
                [2.0, 16.0, 16.0],
                &[
                    (FACE_NORTH, tile, FACE_NORTH as u8),
                    (FACE_EAST, tile, 255),
                    (FACE_SOUTH, tile, FACE_SOUTH as u8),
                    (FACE_WEST, tile, FACE_WEST as u8),
                    (FACE_UP, top_tile, FACE_UP as u8),
                    (FACE_DOWN, cauldron_inner_tile, 255),
                ],
            ));
            boxes.push(mk_caul(
                [14.0, 3.0, 0.0],
                [16.0, 16.0, 16.0],
                &[
                    (FACE_NORTH, tile, FACE_NORTH as u8),
                    (FACE_EAST, tile, FACE_EAST as u8),
                    (FACE_SOUTH, tile, FACE_SOUTH as u8),
                    (FACE_WEST, tile, 255),
                    (FACE_UP, top_tile, FACE_UP as u8),
                    (FACE_DOWN, cauldron_inner_tile, 255),
                ],
            ));
            boxes.push(mk_caul(
                [2.0, 3.0, 0.0],
                [14.0, 16.0, 2.0],
                &[
                    (FACE_NORTH, tile, FACE_NORTH as u8),
                    (FACE_SOUTH, tile, 255),
                    (FACE_UP, top_tile, FACE_UP as u8),
                    (FACE_DOWN, cauldron_inner_tile, 255),
                ],
            ));
            boxes.push(mk_caul(
                [2.0, 3.0, 14.0],
                [14.0, 16.0, 16.0],
                &[
                    (FACE_NORTH, tile, 255),
                    (FACE_SOUTH, tile, FACE_SOUTH as u8),
                    (FACE_UP, top_tile, FACE_UP as u8),
                    (FACE_DOWN, cauldron_inner_tile, 255),
                ],
            ));
            // Inner basin floor [2,3,2]..[14,4,14]
            boxes.push(mk_caul(
                [2.0, 3.0, 2.0],
                [14.0, 4.0, 14.0],
                &[
                    (FACE_UP, cauldron_inner_tile, 255),
                    (FACE_DOWN, cauldron_inner_tile, 255),
                ],
            ));
            // 4 notched L-shaped feet (y=0..3)
            type FootSpec<'a> = ([f32; 3], [f32; 3], &'a [(usize, u8)]);
            let feet: &[FootSpec<'_>] = &[
                (
                    [0.0, 0.0, 0.0],
                    [4.0, 3.0, 2.0],
                    &[
                        (FACE_NORTH, FACE_NORTH as u8),
                        (FACE_EAST, 255),
                        (FACE_SOUTH, 255),
                        (FACE_WEST, FACE_WEST as u8),
                    ],
                ),
                (
                    [0.0, 0.0, 2.0],
                    [2.0, 3.0, 4.0],
                    &[
                        (FACE_EAST, 255),
                        (FACE_SOUTH, 255),
                        (FACE_WEST, FACE_WEST as u8),
                    ],
                ),
                (
                    [12.0, 0.0, 0.0],
                    [16.0, 3.0, 2.0],
                    &[
                        (FACE_NORTH, FACE_NORTH as u8),
                        (FACE_EAST, FACE_EAST as u8),
                        (FACE_SOUTH, 255),
                        (FACE_WEST, 255),
                    ],
                ),
                (
                    [14.0, 0.0, 2.0],
                    [16.0, 3.0, 4.0],
                    &[
                        (FACE_EAST, FACE_EAST as u8),
                        (FACE_SOUTH, 255),
                        (FACE_WEST, 255),
                    ],
                ),
                (
                    [0.0, 0.0, 14.0],
                    [4.0, 3.0, 16.0],
                    &[
                        (FACE_NORTH, 255),
                        (FACE_EAST, 255),
                        (FACE_SOUTH, FACE_SOUTH as u8),
                        (FACE_WEST, FACE_WEST as u8),
                    ],
                ),
                (
                    [0.0, 0.0, 12.0],
                    [2.0, 3.0, 14.0],
                    &[
                        (FACE_NORTH, 255),
                        (FACE_EAST, 255),
                        (FACE_WEST, FACE_WEST as u8),
                    ],
                ),
                (
                    [12.0, 0.0, 14.0],
                    [16.0, 3.0, 16.0],
                    &[
                        (FACE_NORTH, 255),
                        (FACE_EAST, FACE_EAST as u8),
                        (FACE_SOUTH, FACE_SOUTH as u8),
                        (FACE_WEST, 255),
                    ],
                ),
                (
                    [14.0, 0.0, 12.0],
                    [16.0, 3.0, 14.0],
                    &[
                        (FACE_NORTH, 255),
                        (FACE_EAST, FACE_EAST as u8),
                        (FACE_WEST, 255),
                    ],
                ),
            ];
            for &(fmin, fmax, side_list) in feet {
                let mut fspecs: Vec<(usize, u16, u8)> =
                    side_list.iter().map(|&(fi, cf)| (fi, tile, cf)).collect();
                fspecs.push((FACE_DOWN, bottom_tile, FACE_DOWN as u8));
                boxes.push(mk_caul(fmin, fmax, &fspecs));
            }
            // Optional liquid / snow fill inside cauldron (`water_cauldron` / `lava_cauldron` / `powder_snow_cauldron`)
            if let Some((ctile, _is_lava)) = cauldron_content_tile {
                let lvl = if base == "lava_cauldron" {
                    3u8
                } else {
                    extract_prop(full_spec, "level")
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(3)
                        .clamp(1, 3)
                };
                let cy = match lvl {
                    1 => 9.0f32,
                    2 => 12.0f32,
                    _ => 15.0f32,
                };
                boxes.push(mk_caul(
                    [2.0, 4.0, 2.0],
                    [14.0, cy, 14.0],
                    &[(FACE_UP, ctile, 255)],
                ));
            }
            Some(Arc::new(BakedBlockModel {
                boxes,
                casts_shadow: true,
                is_opaque_full_cube: false,
            }))
        }
        BlockShape::CrossPlant => {
            if matches!(
                base,
                "wheat" | "carrots" | "potatoes" | "beetroots" | "nether_wart"
            ) {
                // Exact Mojang `models/block/crop.json`: 4 parallel hash-grid (`#`) double-sided planes at x=4, x=12, z=4, z=12!
                let f_fwd = mk_face([0.0, 0.0, 16.0, 16.0]);
                let f_rev = mk_face([16.0, 0.0, 0.0, 16.0]);
                let mk_x_plane = |x_px: f32, flip: bool| -> BakedBox {
                    let mut faces = [BakedFace::default(); 6];
                    faces[FACE_WEST] = if flip { f_rev } else { f_fwd };
                    faces[FACE_EAST] = if flip { f_fwd } else { f_rev };
                    BakedBox {
                        bmin: [(x_px - 0.04) * S, 0.0, 0.0],
                        bmax: [(x_px + 0.04) * S, 16.0 * S, 16.0 * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces,
                    }
                };
                let mk_z_plane = |z_px: f32, flip: bool| -> BakedBox {
                    let mut faces = [BakedFace::default(); 6];
                    faces[FACE_NORTH] = if flip { f_rev } else { f_fwd };
                    faces[FACE_SOUTH] = if flip { f_fwd } else { f_rev };
                    BakedBox {
                        bmin: [0.0, 0.0, (z_px - 0.04) * S],
                        bmax: [16.0 * S, 16.0 * S, (z_px + 0.04) * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces,
                    }
                };
                return Some(Arc::new(BakedBlockModel {
                    boxes: vec![
                        mk_x_plane(4.0, false),
                        mk_x_plane(12.0, true),
                        mk_z_plane(4.0, false),
                        mk_z_plane(12.0, true),
                    ],
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }
            if base == "bamboo" {
                // Authentic Mojang vertical 3x3px bamboo stalk (using bamboo_block texture) + optional crossed foliage sprigs
                let mut boxes = Vec::with_capacity(3);
                boxes.push(mk_box_tile(
                    bamboo_stalk_tile,
                    [6.5, 0.0, 6.5],
                    [9.5, 16.0, 9.5],
                    [6.5, 0.0, 9.5, 16.0],
                    [6.5, 6.5, 9.5, 9.5],
                    [6.5, 6.5, 9.5, 9.5],
                ));
                if !matches!(extract_prop(full_spec, "leaves"), Some("none")) {
                    let mut f = mk_face([0.0, 0.0, 16.0, 16.0]);
                    f.tint = true;
                    let mut faces = [BakedFace::default(); 6];
                    faces[FACE_SOUTH] = f;
                    faces[FACE_NORTH] = f;
                    let leaf_plane = BakedBox {
                        bmin: [0.8 * S, 0.0, 7.96 * S],
                        bmax: [15.2 * S, 16.0 * S, 8.04 * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces,
                    };
                    boxes.push(apply_center_rot(leaf_plane.clone(), rot_y(45.0)));
                    boxes.push(apply_center_rot(leaf_plane, rot_y(-45.0)));
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }
            // Authentic Mojang `models/block/cross.json` / `tinted_cross.json` (sugar_cane, grass, ferns, flowers, saplings!):
            // Full 0..16 height ±45° double-sided X-planes — seamless vertical stacking, zero box thickness, zero self-shadow acne!
            let tinted = block_tint_kind(base, 1) != 0;
            let mut f = mk_face([0.0, 0.0, 16.0, 16.0]);
            f.tint = tinted;
            let mut faces = [BakedFace::default(); 6];
            faces[FACE_SOUTH] = f;
            faces[FACE_NORTH] = f;
            let plane = BakedBox {
                // Exact Mojang `models/block/cross.json` with `"rescale": true` (`[0.8..15.2]` scaled by 1/cos(45°) around 8.0 -> `[-2.18..18.18]`)!
                bmin: [-2.18 * S, 0.0, 7.96 * S],
                bmax: [18.18 * S, 16.0 * S, 8.04 * S],
                has_rot: false,
                rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                trans: [0.0, 0.0, 0.0],
                faces,
            };
            Some(Arc::new(BakedBlockModel {
                boxes: vec![
                    apply_center_rot(plane.clone(), rot_y(45.0)),
                    apply_center_rot(plane, rot_y(-45.0)),
                ],
                casts_shadow: false,
                is_opaque_full_cube: false,
            }))
        }
        _ => {
            // Special authentic Mojang 3D models for packed-sprite vanilla blocks!
            if base == "brewing_stand" {
                let mut boxes = Vec::with_capacity(7);
                // 1) Three 2px-tall base feet using authentic `brewing_stand_base` texture & exact Mojang footprints!
                let mk_foot = |bmin: [f32; 3],
                               bmax: [f32; 3],
                               up_uv: [f32; 4],
                               ns_uv: [f32; 4],
                               we_uv: [f32; 4]|
                 -> BakedBox {
                    let mut faces = [BakedFace::default(); 6];
                    faces[FACE_UP] = mk_face_tile(brewing_stand_base_tile, up_uv);
                    let mut dn = mk_face_tile(brewing_stand_base_tile, up_uv);
                    dn.cullface = FACE_DOWN as u8;
                    faces[FACE_DOWN] = dn;
                    faces[FACE_NORTH] = mk_face_tile(brewing_stand_base_tile, ns_uv);
                    faces[FACE_SOUTH] = mk_face_tile(brewing_stand_base_tile, ns_uv);
                    faces[FACE_WEST] = mk_face_tile(brewing_stand_base_tile, we_uv);
                    faces[FACE_EAST] = mk_face_tile(brewing_stand_base_tile, we_uv);
                    BakedBox {
                        bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
                        bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces,
                    }
                };
                boxes.push(mk_foot(
                    [9.0, 0.0, 5.0],
                    [15.0, 2.0, 11.0],
                    [9.0, 5.0, 15.0, 11.0],
                    [9.0, 14.0, 15.0, 16.0],
                    [5.0, 14.0, 11.0, 16.0],
                ));
                boxes.push(mk_foot(
                    [1.0, 0.0, 1.0],
                    [7.0, 2.0, 7.0],
                    [1.0, 1.0, 7.0, 7.0],
                    [1.0, 14.0, 7.0, 16.0],
                    [1.0, 14.0, 7.0, 16.0],
                ));
                boxes.push(mk_foot(
                    [1.0, 0.0, 9.0],
                    [7.0, 2.0, 15.0],
                    [1.0, 9.0, 7.0, 15.0],
                    [1.0, 14.0, 7.0, 16.0],
                    [9.0, 14.0, 15.0, 16.0],
                ));
                // 2) Central vertical blaze rod (2x14x2 px) with exact Mojang side [7,2,9,16] & cap [7,7,9,9] UVs!
                boxes.push(mk_box(
                    [7.0, 0.0, 7.0],
                    [9.0, 14.0, 9.0],
                    [7.0, 2.0, 9.0, 16.0],
                    [7.0, 7.0, 9.0, 9.0],
                    [7.0, 7.0, 9.0, 9.0],
                ));
                // 3) Three radial hanger arms matching exact Mojang `brewing_stand_{empty,bottle}{0,1,2}.json`!
                let mk_arm =
                    |x0: f32, x1: f32, deg: f32, uv_n: [f32; 4], uv_s: [f32; 4]| -> BakedBox {
                        let mut faces = [BakedFace::default(); 6];
                        faces[FACE_NORTH] = mk_face(uv_n);
                        faces[FACE_SOUTH] = mk_face(uv_s);
                        let arm = BakedBox {
                            bmin: [x0 * S, 0.0, 7.96 * S],
                            bmax: [x1 * S, 16.0 * S, 8.04 * S],
                            has_rot: false,
                            rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                            trans: [0.0, 0.0, 0.0],
                            faces,
                        };
                        if deg != 0.0 {
                            apply_center_rot(arm, rot_y(deg))
                        } else {
                            arm
                        }
                    };
                let b0 = matches!(extract_prop(full_spec, "has_bottle_0"), Some("true"));
                let (n0, s0) = if b0 {
                    ([0.0, 0.0, 8.0, 16.0], [8.0, 0.0, 0.0, 16.0])
                } else {
                    ([16.0, 0.0, 8.0, 16.0], [8.0, 0.0, 16.0, 16.0])
                };
                boxes.push(mk_arm(8.0, 16.0, 0.0, n0, s0));
                for (prop_k, deg) in [("has_bottle_1", -45.0f32), ("has_bottle_2", 45.0f32)] {
                    let hb = matches!(extract_prop(full_spec, prop_k), Some("true"));
                    let (un, us) = if hb {
                        ([8.0, 0.0, 0.0, 16.0], [0.0, 0.0, 8.0, 16.0])
                    } else {
                        ([8.0, 0.0, 16.0, 16.0], [16.0, 0.0, 8.0, 16.0])
                    };
                    boxes.push(mk_arm(-0.41, 7.59, deg, un, us));
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: true,
                    is_opaque_full_cube: false,
                }));
            }

            if base == "tripwire_hook" {
                // Exact Mojang `tripwire_hook.json` / `tripwire_hook_attached.json` 3D wall-mounted wooden base + lever + iron ring!
                let attached = matches!(extract_prop(full_spec, "attached"), Some("true"));
                let powered = matches!(extract_prop(full_spec, "powered"), Some("true"));
                let mut boxes = Vec::with_capacity(7);

                // 1) Wall-mounted oak wood backing plate [6,1,14]..[10,9,16]
                let mut base_faces = [BakedFace::default(); 6];
                base_faces[FACE_DOWN] = mk_face_tile(oak_planks_tile, [6.0, 14.0, 10.0, 16.0]);
                base_faces[FACE_UP] = mk_face_tile(oak_planks_tile, [6.0, 0.0, 10.0, 2.0]);
                base_faces[FACE_NORTH] = mk_face_tile(oak_planks_tile, [6.0, 7.0, 10.0, 15.0]);
                let mut bs = mk_face_tile(oak_planks_tile, [6.0, 7.0, 10.0, 15.0]);
                bs.cullface = FACE_SOUTH as u8;
                base_faces[FACE_SOUTH] = bs;
                base_faces[FACE_WEST] = mk_face_tile(oak_planks_tile, [0.0, 7.0, 2.0, 15.0]);
                base_faces[FACE_EAST] = mk_face_tile(oak_planks_tile, [14.0, 7.0, 16.0, 15.0]);
                boxes.push(BakedBox {
                    bmin: [6.0 * S, 1.0 * S, 14.0 * S],
                    bmax: [10.0 * S, 9.0 * S, 16.0 * S],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces: base_faces,
                });

                // 2) Wooden lever arm [7.4,5.2,10]..[8.8,6.8,14]
                let mut arm_faces = [BakedFace::default(); 6];
                arm_faces[FACE_DOWN] = mk_face_tile(oak_planks_tile, [7.0, 9.0, 9.0, 14.0]);
                arm_faces[FACE_UP] = mk_face_tile(oak_planks_tile, [7.0, 2.0, 9.0, 7.0]);
                arm_faces[FACE_NORTH] = mk_face_tile(oak_planks_tile, [7.0, 9.0, 9.0, 11.0]);
                arm_faces[FACE_SOUTH] = mk_face_tile(oak_planks_tile, [7.0, 9.0, 9.0, 11.0]);
                arm_faces[FACE_WEST] = mk_face_tile(oak_planks_tile, [2.0, 9.0, 7.0, 11.0]);
                arm_faces[FACE_EAST] = mk_face_tile(oak_planks_tile, [9.0, 9.0, 14.0, 11.0]);
                let mut arm_box = BakedBox {
                    bmin: [7.4 * S, 5.2 * S, 10.0 * S],
                    bmax: [8.8 * S, 6.8 * S, 14.0 * S],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces: arm_faces,
                };
                if powered {
                    arm_box = apply_pivot_rot(arm_box, [8.0, 6.0, 14.0], rot_x(-22.5));
                } else if !attached {
                    arm_box = apply_pivot_rot(arm_box, [8.0, 6.0, 14.0], rot_x(45.0));
                }
                boxes.push(arm_box);

                // 3) Iron ring hook + 4 inner cutout hole walls
                let (ring_min, ring_max, ring_pivot, ring_angle) = if attached {
                    (
                        [6.2f32, 4.2, 6.7],
                        [9.8f32, 5.0, 10.3],
                        [8.0, 4.2, 6.7],
                        -22.5f32,
                    )
                } else {
                    (
                        [6.2f32, 3.8, 7.9],
                        [9.8f32, 4.6, 11.5],
                        [8.0, 6.0, 5.2],
                        -45.0f32,
                    )
                };
                let mut ring_faces = [BakedFace::default(); 6];
                ring_faces[FACE_DOWN] = mk_face([5.0, 3.0, 11.0, 9.0]);
                ring_faces[FACE_UP] = mk_face([5.0, 3.0, 11.0, 9.0]);
                ring_faces[FACE_NORTH] = mk_face([5.0, 3.0, 11.0, 4.0]);
                ring_faces[FACE_SOUTH] = mk_face([5.0, 8.0, 11.0, 9.0]);
                ring_faces[FACE_WEST] = mk_face([5.0, 8.0, 11.0, 9.0]);
                ring_faces[FACE_EAST] = mk_face([5.0, 3.0, 11.0, 4.0]);
                let ring_r = rot_x(ring_angle);
                boxes.push(apply_pivot_rot(
                    BakedBox {
                        bmin: [ring_min[0] * S, ring_min[1] * S, ring_min[2] * S],
                        bmax: [ring_max[0] * S, ring_max[1] * S, ring_max[2] * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces: ring_faces,
                    },
                    ring_pivot,
                    ring_r,
                ));
                let z_in0 = ring_min[2] + 1.2;
                let z_in1 = ring_max[2] - 1.2;
                type RingInnerSpec = ([f32; 3], [f32; 3], usize, [f32; 4]);
                let inner_specs: &[RingInnerSpec] = &[
                    (
                        [7.4, ring_min[1], z_in1 - 0.04],
                        [8.6, ring_max[1], z_in1 + 0.04],
                        FACE_NORTH,
                        [7.0, 8.0, 9.0, 9.0],
                    ),
                    (
                        [7.4, ring_min[1], z_in0 - 0.04],
                        [8.6, ring_max[1], z_in0 + 0.04],
                        FACE_SOUTH,
                        [7.0, 3.0, 9.0, 4.0],
                    ),
                    (
                        [7.36, ring_min[1], z_in0],
                        [7.44, ring_max[1], z_in1],
                        FACE_EAST,
                        [7.0, 8.0, 9.0, 9.0],
                    ),
                    (
                        [8.56, ring_min[1], z_in0],
                        [8.64, ring_max[1], z_in1],
                        FACE_WEST,
                        [7.0, 3.0, 9.0, 4.0],
                    ),
                ];
                for &(imin, imax, fidx, uv) in inner_specs {
                    let mut ifaces = [BakedFace::default(); 6];
                    ifaces[fidx] = mk_face(uv);
                    boxes.push(apply_pivot_rot(
                        BakedBox {
                            bmin: [imin[0] * S, imin[1] * S, imin[2] * S],
                            bmax: [imax[0] * S, imax[1] * S, imax[2] * S],
                            has_rot: false,
                            rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                            trans: [0.0, 0.0, 0.0],
                            faces: ifaces,
                        },
                        ring_pivot,
                        ring_r,
                    ));
                }

                // Mojang blockstate: north=0°, east=90° CW, south=180°, west=270° CW
                let y_cw: i32 = match extract_prop(full_spec, "facing") {
                    Some("east") => 90,
                    Some("south") => 180,
                    Some("west") => 270,
                    _ => 0,
                };
                if y_cw != 0 {
                    let r = rot_y(-(y_cw as f32));
                    boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }

            if matches!(base, "carved_pumpkin" | "jack_o_lantern") {
                // Exact Mojang `orientable`: carved/lit face ONLY on `facing` side, `pumpkin_side` on other 3 sides, `pumpkin_top` on top/bottom!
                let front_face = match extract_prop(full_spec, "facing") {
                    Some("south") => FACE_SOUTH,
                    Some("west") => FACE_WEST,
                    Some("east") => FACE_EAST,
                    _ => FACE_NORTH,
                };
                let mut faces = [BakedFace::default(); 6];
                for (fidx, slot) in faces.iter_mut().enumerate() {
                    let ftile = if fidx == FACE_UP {
                        top_tile
                    } else if fidx == FACE_DOWN {
                        bottom_tile
                    } else if fidx == front_face {
                        tile
                    } else {
                        pumpkin_side_tile
                    };
                    let mut f = mk_face_tile(ftile, [0.0, 0.0, 16.0, 16.0]);
                    f.cullface = fidx as u8;
                    *slot = f;
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes: vec![BakedBox {
                        bmin: [0.0, 0.0, 0.0],
                        bmax: [1.0, 1.0, 1.0],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces,
                    }],
                    casts_shadow: true,
                    is_opaque_full_cube: true,
                }));
            }

            if base == "candle" || base.ends_with("_candle") {
                let count = extract_prop(full_spec, "candles")
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(1)
                    .clamp(1, 4);
                // Authentic Mojang candle cluster placements (cx, cz, height_px)
                let specs: &[(f32, f32, f32)] = match count {
                    1 => &[(8.0, 8.0, 6.0)],
                    2 => &[(6.0, 8.0, 6.0), (10.0, 7.0, 5.0)],
                    3 => &[(6.0, 7.0, 6.0), (10.0, 7.0, 5.0), (8.0, 10.0, 3.5)],
                    _ => &[
                        (6.0, 6.0, 6.0),
                        (10.0, 6.0, 5.0),
                        (6.0, 10.0, 4.0),
                        (10.0, 10.0, 6.5),
                    ],
                };
                let mut boxes = Vec::with_capacity(specs.len() * 2);
                for &(cx, cz, h_px) in specs {
                    boxes.push(mk_box(
                        [cx - 1.0, 0.0, cz - 1.0],
                        [cx + 1.0, h_px, cz + 1.0],
                        [0.0, 8.0, 2.0, 14.0],
                        [0.0, 6.0, 2.0, 8.0],
                        [0.0, 14.0, 2.0, 16.0],
                    ));
                    // Wick on top (0.6x1.4x0.6 px)
                    boxes.push(mk_box(
                        [cx - 0.3, h_px, cz - 0.3],
                        [cx + 0.3, h_px + 1.4, cz + 0.3],
                        [0.0, 5.0, 1.0, 6.0],
                        [0.0, 5.0, 1.0, 6.0],
                        [0.0, 5.0, 1.0, 6.0],
                    ));
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }

            if base == "azalea" || base == "flowering_azalea" {
                // Exact Mojang `models/block/template_azalea.json`:
                // Top foliage cap + 4 hanging side foliage curtains (y=5..16) + crossed woody stem (`azalea_plant`)!
                let mut boxes = Vec::with_capacity(7);
                let mut top_faces = [BakedFace::default(); 6];
                top_faces[FACE_UP] = mk_face_tile(top_tile, [0.0, 0.0, 16.0, 16.0]);
                top_faces[FACE_DOWN] = mk_face_tile(top_tile, [0.0, 16.0, 16.0, 0.0]);
                boxes.push(BakedBox {
                    bmin: [0.0, 15.96 * S, 0.0],
                    bmax: [16.0 * S, 16.0 * S, 16.0 * S],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces: top_faces,
                });
                let mk_curtain = |bmin: [f32; 3], bmax: [f32; 3], f_out: usize, f_in: usize| {
                    let mut faces = [BakedFace::default(); 6];
                    faces[f_out] = mk_face_tile(tile, [0.0, 0.0, 16.0, 11.0]);
                    faces[f_in] = mk_face_tile(tile, [16.0, 0.0, 0.0, 11.0]);
                    BakedBox {
                        bmin: [bmin[0] * S, bmin[1] * S, bmin[2] * S],
                        bmax: [bmax[0] * S, bmax[1] * S, bmax[2] * S],
                        has_rot: false,
                        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        trans: [0.0, 0.0, 0.0],
                        faces,
                    }
                };
                boxes.push(mk_curtain(
                    [0.0, 5.0, 0.0],
                    [16.0, 16.0, 0.04],
                    FACE_NORTH,
                    FACE_SOUTH,
                ));
                boxes.push(mk_curtain(
                    [0.0, 5.0, 15.96],
                    [16.0, 16.0, 16.0],
                    FACE_SOUTH,
                    FACE_NORTH,
                ));
                boxes.push(mk_curtain(
                    [0.0, 5.0, 0.0],
                    [0.04, 16.0, 16.0],
                    FACE_WEST,
                    FACE_EAST,
                ));
                boxes.push(mk_curtain(
                    [15.96, 5.0, 0.0],
                    [16.0, 16.0, 16.0],
                    FACE_EAST,
                    FACE_WEST,
                ));
                let mut stem_faces = [BakedFace::default(); 6];
                let sf = mk_face_tile(bottom_tile, [0.0, 0.0, 16.0, 16.0]);
                stem_faces[FACE_SOUTH] = sf;
                stem_faces[FACE_NORTH] = sf;
                let stem_plane = BakedBox {
                    bmin: [0.1 * S, 0.0, 7.96 * S],
                    bmax: [15.9 * S, 15.9 * S, 8.04 * S],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces: stem_faces,
                };
                boxes.push(apply_center_rot(stem_plane.clone(), rot_y(45.0)));
                boxes.push(apply_center_rot(stem_plane, rot_y(-45.0)));
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: true,
                    is_opaque_full_cube: false,
                }));
            }

            if base == "honey_block" {
                // Exact Mojang `models/block/honey_block.json`:
                // 1) Translucent outer shell [0,0,0]..[16,16,16] (`honey_block_bottom` + cullface on all 6 faces)
                // 2) Suspended inner golden core [1,1,1]..[15,15,15] (`honey_block_top`/`side`/`bottom`)
                let mut outer_faces = [BakedFace::default(); 6];
                for (fidx, slot) in outer_faces.iter_mut().enumerate() {
                    let mut f = mk_face_tile(bottom_tile, [0.0, 0.0, 16.0, 16.0]);
                    f.cullface = fidx as u8;
                    *slot = f;
                }
                let outer = BakedBox {
                    bmin: [0.0, 0.0, 0.0],
                    bmax: [1.0, 1.0, 1.0],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces: outer_faces,
                };
                let mut inner_faces = [BakedFace::default(); 6];
                inner_faces[FACE_UP] = mk_face_tile(top_tile, [1.0, 1.0, 15.0, 15.0]);
                inner_faces[FACE_DOWN] = mk_face_tile(bottom_tile, [1.0, 1.0, 15.0, 15.0]);
                for &fidx in &[FACE_EAST, FACE_WEST, FACE_SOUTH, FACE_NORTH] {
                    inner_faces[fidx] = mk_face_tile(tile, [1.0, 1.0, 15.0, 15.0]);
                }
                let inner = BakedBox {
                    bmin: [1.0 * S, 1.0 * S, 1.0 * S],
                    bmax: [15.0 * S, 15.0 * S, 15.0 * S],
                    has_rot: false,
                    rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    trans: [0.0, 0.0, 0.0],
                    faces: inner_faces,
                };
                return Some(Arc::new(BakedBlockModel {
                    boxes: vec![outer, inner],
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }

            if base == "conduit" {
                let boxes = vec![mk_box(
                    [5.0, 5.0, 5.0],
                    [11.0, 11.0, 11.0],
                    [2.0, 2.0, 14.0, 14.0],
                    [2.0, 2.0, 14.0, 14.0],
                    [2.0, 2.0, 14.0, 14.0],
                )];
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }

            if base == "heavy_core" {
                let boxes = vec![mk_box(
                    [4.0, 0.0, 4.0],
                    [12.0, 8.0, 12.0],
                    [0.0, 8.0, 8.0, 16.0],
                    [0.0, 0.0, 8.0, 8.0],
                    [8.0, 0.0, 16.0, 8.0],
                )];
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: true,
                    is_opaque_full_cube: false,
                }));
            }

            if base == "lever" {
                let mut boxes = Vec::with_capacity(2);
                boxes.push(mk_box_tile(
                    cobble_tile,
                    [5.0, 0.0, 4.0],
                    [11.0, 3.0, 12.0],
                    [0.0, 13.0, 8.0, 16.0],
                    [5.0, 4.0, 11.0, 12.0],
                    [5.0, 4.0, 11.0, 12.0],
                ));
                let stick = mk_box(
                    [7.0, 1.0, 7.0],
                    [9.0, 11.0, 9.0],
                    [7.0, 6.0, 9.0, 16.0],
                    [7.0, 6.0, 9.0, 8.0],
                    [7.0, 14.0, 9.0, 16.0],
                );
                let powered = matches!(extract_prop(full_spec, "powered"), Some("true"));
                let tilt = if powered { rot_x(-35.0) } else { rot_x(35.0) };
                boxes.push(apply_center_rot(stick, tilt));
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }

            // Helper: compose an extra center-pivot rotation onto an already-optionally-rotated BakedBox.
            let compose_center_rot = |mut b: BakedBox, r: [[f32; 3]; 3]| -> BakedBox {
                let pivot = [0.5, 0.5, 0.5];
                if !b.has_rot {
                    apply_center_rot(b, r)
                } else {
                    let dt = [
                        b.trans[0] - pivot[0],
                        b.trans[1] - pivot[1],
                        b.trans[2] - pivot[2],
                    ];
                    let rdt = mat3_vec(r, dt);
                    b.rot = mat3_mul(r, b.rot);
                    b.trans = [rdt[0] + pivot[0], rdt[1] + pivot[1], rdt[2] + pivot[2]];
                    b
                }
            };

            // MC 1.21.9+ / 26.x `*_shelf`: authentic 5/16-deep wall-mounted recessed 3-cubby shelf!
            // Canonical orientation: `facing=south` (backboard against z=0..2, cubbies open toward +Z at z=2..5).
            if base.ends_with("_shelf") {
                let side_chain = extract_prop(full_spec, "side_chain").unwrap_or("unconnected");
                let has_left_cheek = !matches!(side_chain, "right" | "center");
                let has_right_cheek = !matches!(side_chain, "left" | "center");
                let mut boxes = Vec::with_capacity(7);
                // Backboard (16x16x2 px)
                boxes.push(mk_box(
                    [0.0, 0.0, 0.0],
                    [16.0, 16.0, 2.0],
                    [0.0, 0.0, 16.0, 16.0],
                    [0.0, 0.0, 16.0, 2.0],
                    [0.0, 0.0, 16.0, 2.0],
                ));
                // Bottom shelf lip (16x2x3 px)
                boxes.push(mk_box(
                    [0.0, 0.0, 2.0],
                    [16.0, 2.0, 5.0],
                    [0.0, 14.0, 16.0, 16.0],
                    [0.0, 2.0, 16.0, 5.0],
                    [0.0, 2.0, 16.0, 5.0],
                ));
                // Top shelf lip (16x2x3 px)
                boxes.push(mk_box(
                    [0.0, 14.0, 2.0],
                    [16.0, 16.0, 5.0],
                    [0.0, 0.0, 16.0, 2.0],
                    [0.0, 2.0, 16.0, 5.0],
                    [0.0, 2.0, 16.0, 5.0],
                ));
                if has_left_cheek {
                    boxes.push(mk_box(
                        [0.0, 2.0, 2.0],
                        [1.5, 14.0, 5.0],
                        [0.0, 2.0, 3.0, 14.0],
                        [0.0, 2.0, 1.5, 5.0],
                        [0.0, 2.0, 1.5, 5.0],
                    ));
                }
                if has_right_cheek {
                    boxes.push(mk_box(
                        [14.5, 2.0, 2.0],
                        [16.0, 14.0, 5.0],
                        [13.0, 2.0, 16.0, 14.0],
                        [14.5, 2.0, 16.0, 5.0],
                        [14.5, 2.0, 16.0, 5.0],
                    ));
                }
                // Two recessed inner cubby dividers (separating slots 0, 1, 2)
                boxes.push(mk_box(
                    [5.2, 2.0, 2.0],
                    [5.8, 14.0, 4.5],
                    [5.0, 2.0, 7.5, 14.0],
                    [5.0, 2.0, 6.0, 4.5],
                    [5.0, 2.0, 6.0, 4.5],
                ));
                boxes.push(mk_box(
                    [10.2, 2.0, 2.0],
                    [10.8, 14.0, 4.5],
                    [10.0, 2.0, 12.5, 14.0],
                    [10.0, 2.0, 11.0, 4.5],
                    [10.0, 2.0, 11.0, 4.5],
                ));
                let rot_deg = match extract_prop(full_spec, "facing") {
                    Some("east") => 90.0f32,
                    Some("north") => 180.0f32,
                    Some("west") => -90.0f32,
                    _ => 0.0f32, // south (+Z)
                };
                if rot_deg != 0.0 {
                    let r = rot_y(rot_deg);
                    boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: true,
                    is_opaque_full_cube: false,
                }));
            }

            // MC 1.21.9+ / 26.x `*copper_golem_statue`: articulated miniature copper statue with antenna & nose!
            // Honors `facing=north|south|east|west` and `copper_golem_pose=standing|sitting|running|star`.
            if base.ends_with("copper_golem_statue") {
                let pose = extract_prop(full_spec, "copper_golem_pose").unwrap_or("standing");
                let mut boxes = Vec::with_capacity(9);
                let y_off = if pose == "sitting" { -1.5f32 } else { 0.0f32 };
                // Head + iconic nose + top lightning-rod antenna
                boxes.push(mk_box(
                    [4.2, 9.2 + y_off, 5.2],
                    [11.8, 13.8 + y_off, 10.8],
                    [2.0, 2.0, 14.0, 14.0],
                    [2.0, 2.0, 14.0, 14.0],
                    [2.0, 2.0, 14.0, 14.0],
                ));
                boxes.push(mk_box(
                    [7.1, 8.8 + y_off, 10.8],
                    [8.9, 11.1 + y_off, 12.5],
                    [4.0, 4.0, 12.0, 12.0],
                    [4.0, 4.0, 12.0, 12.0],
                    [4.0, 4.0, 12.0, 12.0],
                ));
                boxes.push(mk_box(
                    [7.4, 13.8 + y_off, 7.4],
                    [8.6, 15.0 + y_off, 8.6],
                    [6.0, 4.0, 10.0, 12.0],
                    [6.0, 6.0, 10.0, 10.0],
                    [6.0, 6.0, 10.0, 10.0],
                ));
                boxes.push(mk_box(
                    [6.8, 15.0 + y_off, 6.8],
                    [9.2, 16.0 + y_off, 9.2],
                    [5.0, 5.0, 11.0, 11.0],
                    [5.0, 5.0, 11.0, 11.0],
                    [5.0, 5.0, 11.0, 11.0],
                ));
                // Compact torso
                boxes.push(mk_box(
                    [4.4, 4.0 + y_off, 5.8],
                    [11.6, 9.2 + y_off, 10.2],
                    [1.0, 1.0, 15.0, 15.0],
                    [1.0, 1.0, 15.0, 15.0],
                    [1.0, 1.0, 15.0, 15.0],
                ));
                match pose {
                    "sitting" => {
                        // Seated legs extended forward toward +Z, arms resting down
                        boxes.push(mk_box(
                            [4.6, 0.0, 8.8],
                            [7.4, 2.8, 13.8],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                        boxes.push(mk_box(
                            [8.6, 0.0, 8.8],
                            [11.4, 2.8, 13.8],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                        boxes.push(mk_box(
                            [2.2, 2.0, 6.5],
                            [4.4, 7.6, 9.5],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                        boxes.push(mk_box(
                            [11.6, 2.0, 6.5],
                            [13.8, 7.6, 9.5],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                    }
                    "star" => {
                        // Arms & legs spread wide in cheerful star pose
                        let l_arm = mk_box(
                            [1.8, 5.5, 6.6],
                            [4.2, 11.2, 9.4],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        let r_arm = mk_box(
                            [11.8, 5.5, 6.6],
                            [14.2, 11.2, 9.4],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        boxes.push(apply_center_rot(l_arm, rot_z(-42.0)));
                        boxes.push(apply_center_rot(r_arm, rot_z(42.0)));
                        let l_leg = mk_box(
                            [4.2, 0.2, 6.4],
                            [7.0, 4.2, 9.6],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        let r_leg = mk_box(
                            [9.0, 0.2, 6.4],
                            [11.8, 4.2, 9.6],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        boxes.push(apply_center_rot(l_leg, rot_z(-18.0)));
                        boxes.push(apply_center_rot(r_leg, rot_z(18.0)));
                    }
                    "running" => {
                        // Mid-stride running pose: opposite arm/leg swing along Z
                        let l_arm = mk_box(
                            [2.2, 3.6, 6.6],
                            [4.4, 9.2, 9.4],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        let r_arm = mk_box(
                            [11.6, 3.6, 6.6],
                            [13.8, 9.2, 9.4],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        boxes.push(apply_center_rot(l_arm, rot_x(-30.0)));
                        boxes.push(apply_center_rot(r_arm, rot_x(30.0)));
                        let l_leg = mk_box(
                            [4.6, 0.2, 6.4],
                            [7.4, 4.2, 9.6],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        let r_leg = mk_box(
                            [8.6, 0.2, 6.4],
                            [11.4, 4.2, 9.6],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        );
                        boxes.push(apply_center_rot(l_leg, rot_x(26.0)));
                        boxes.push(apply_center_rot(r_leg, rot_x(-26.0)));
                    }
                    _ => {
                        // Standing pose
                        boxes.push(mk_box(
                            [4.6, 0.0, 6.4],
                            [7.4, 4.0, 9.6],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                        boxes.push(mk_box(
                            [8.6, 0.0, 6.4],
                            [11.4, 4.0, 9.6],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                        boxes.push(mk_box(
                            [2.2, 3.2, 6.6],
                            [4.4, 9.2, 9.4],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                        boxes.push(mk_box(
                            [11.6, 3.2, 6.6],
                            [13.8, 9.2, 9.4],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                            [2.0, 2.0, 14.0, 14.0],
                        ));
                    }
                }
                let rot_deg = match extract_prop(full_spec, "facing") {
                    Some("east") => 90.0f32,
                    Some("north") => 180.0f32,
                    Some("west") => -90.0f32,
                    _ => 0.0f32, // south (+Z)
                };
                if rot_deg != 0.0 {
                    let r = rot_y(rot_deg);
                    boxes = boxes
                        .into_iter()
                        .map(|b| compose_center_rot(b, r))
                        .collect();
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: true,
                    is_opaque_full_cube: false,
                }));
            }

            // Authentic `piston_head`: 16x4x16 wooden head plate + slim 4x12x4 central stem rotated for all 6 facings!
            if base == "piston_head" {
                let mut boxes = vec![
                    mk_box(
                        [0.0, 12.0, 0.0],
                        [16.0, 16.0, 16.0],
                        [0.0, 0.0, 16.0, 4.0],
                        [0.0, 0.0, 16.0, 16.0],
                        [0.0, 0.0, 16.0, 16.0],
                    ),
                    mk_box(
                        [6.0, 0.0, 6.0],
                        [10.0, 12.0, 10.0],
                        [6.0, 0.0, 10.0, 12.0],
                        [6.0, 6.0, 10.0, 10.0],
                        [6.0, 6.0, 10.0, 10.0],
                    ),
                ];
                let rot_m: Option<[[f32; 3]; 3]> = match extract_prop(full_spec, "facing") {
                    Some("down") => Some(rot_x(180.0)),
                    Some("south") => Some(rot_x(90.0)),
                    Some("north") => Some(rot_x(-90.0)),
                    Some("east") => Some(rot_z(-90.0)),
                    Some("west") => Some(rot_z(90.0)),
                    _ => None, // up (+Y)
                };
                if let Some(r) = rot_m {
                    boxes = boxes.into_iter().map(|b| apply_center_rot(b, r)).collect();
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: true,
                    is_opaque_full_cube: false,
                }));
            }

            // Authentic `turtle_egg` cluster (1..4 miniature tapered eggs honoring `eggs=1..4`)!
            if base == "turtle_egg" {
                let count = extract_prop(full_spec, "eggs")
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(1)
                    .clamp(1, 4);
                let specs: &[(f32, f32, f32, f32, f32)] = match count {
                    1 => &[(6.0, 6.0, 10.0, 10.0, 6.5)],
                    2 => &[(3.0, 7.0, 7.0, 11.0, 6.5), (9.0, 5.0, 13.0, 9.0, 5.5)],
                    3 => &[
                        (2.0, 8.0, 6.0, 12.0, 6.5),
                        (7.0, 3.0, 11.0, 7.0, 5.5),
                        (10.0, 9.0, 14.0, 13.0, 6.0),
                    ],
                    _ => &[
                        (2.0, 2.0, 6.0, 6.0, 6.5),
                        (9.0, 2.0, 13.0, 6.0, 5.5),
                        (2.0, 9.0, 6.0, 13.0, 6.0),
                        (9.0, 9.0, 13.0, 13.0, 5.0),
                    ],
                };
                let mut boxes = Vec::with_capacity(specs.len() * 2);
                for &(x0, z0, x1, z1, h) in specs {
                    boxes.push(mk_box(
                        [x0, 0.0, z0],
                        [x1, h, z1],
                        [0.0, 0.0, 8.0, 10.0],
                        [0.0, 0.0, 8.0, 8.0],
                        [0.0, 0.0, 8.0, 8.0],
                    ));
                    boxes.push(mk_box(
                        [x0 + 0.6, h, z0 + 0.6],
                        [x1 - 0.6, h + 0.8, z1 - 0.6],
                        [2.0, 2.0, 6.0, 6.0],
                        [2.0, 2.0, 6.0, 6.0],
                        [2.0, 2.0, 6.0, 6.0],
                    ));
                }
                return Some(Arc::new(BakedBlockModel {
                    boxes,
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                }));
            }

            None
        }
    }
}
