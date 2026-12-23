use super::*;

// ============================================================================
// 3D Rotation Math & Exact BlockState Baking (Variants + Multipart + Rotations)
// ============================================================================

#[inline]
pub(super) fn mat3_mul(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0f32; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    o
}

#[inline]
pub fn mat3_vec(m: [[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

#[inline]
pub fn mat3_transpose_vec(m: [[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}

pub(super) const MAT3_IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Right-handed CCW rotation matrix around +X (0), +Y (1), or +Z (2) by `deg` degrees.
pub(super) fn rot_axis_ccw(axis: u8, deg: f32) -> [[f32; 3]; 3] {
    let rad = deg.to_radians();
    let (s, c) = rad.sin_cos();
    // Snap near-exact 90° multiples to exact integers for crisp precision
    let s = if s.abs() < 1e-6 {
        0.0
    } else if (s - 1.0).abs() < 1e-6 {
        1.0
    } else if (s + 1.0).abs() < 1e-6 {
        -1.0
    } else {
        s
    };
    let c = if c.abs() < 1e-6 {
        0.0
    } else if (c - 1.0).abs() < 1e-6 {
        1.0
    } else if (c + 1.0).abs() < 1e-6 {
        -1.0
    } else {
        c
    };
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}

/// Canonical `(u_axis, v_axis)` unit vectors for increasing `(s, t)` on each local face `0..5`
/// matching `box_face_corners` & `default_face_uv`.
fn face_uv_axes(face_idx: usize) -> ([f32; 3], [f32; 3]) {
    match face_idx {
        FACE_UP => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        FACE_DOWN => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        FACE_EAST => ([0.0, 0.0, -1.0], [0.0, -1.0, 0.0]),
        FACE_WEST => ([0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
        FACE_SOUTH => ([1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
        _ => ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]), // FACE_NORTH
    }
}

/// Exact Mojang `FaceBakery` `uvlock: true` transform for any axis-aligned blockstate rotation `r_bs`.
/// Rotates the UV rectangle around `(0.5, 0.5)` and updates `uv_rot` so textures remain upright and
/// world-space locked across all `x`/`y` 90°-multiple rotations (walls, upside-down stairs, wall buttons, chorus plant).
fn apply_uvlock(fidx: usize, r_bs: [[f32; 3]; 3], uv: [f32; 4], uv_rot: u8) -> ([f32; 4], u8) {
    let wface = rotate_cullface(fidx as u8, r_bs) as usize;
    if wface >= 6 {
        return (uv, uv_rot);
    }
    let (u_loc, _) = face_uv_axes(fidx);
    let (u_w, v_w) = face_uv_axes(wface);
    let u_rot = mat3_vec(r_bs, u_loc);
    let c = (u_rot[0] * u_w[0] + u_rot[1] * u_w[1] + u_rot[2] * u_w[2]).round() as i32;
    let s = (u_rot[0] * v_w[0] + u_rot[1] * v_w[1] + u_rot[2] * v_w[2]).round() as i32;
    match (c, s) {
        (1, 0) => (uv, uv_rot),
        (-1, 0) => ([1.0 - uv[0], 1.0 - uv[1], 1.0 - uv[2], 1.0 - uv[3]], uv_rot),
        (0, 1) => ([1.0 - uv[3], uv[0], 1.0 - uv[1], uv[2]], (uv_rot + 3) & 3),
        (0, -1) => ([uv[1], 1.0 - uv[2], uv[3], 1.0 - uv[0]], (uv_rot + 1) & 3),
        _ => (uv, uv_rot),
    }
}

/// Rotate an axis-aligned face index `0..5` by matrix `m` (returns `255` if not axis-aligned).
pub(super) fn rotate_cullface(cullface: u8, m: [[f32; 3]; 3]) -> u8 {
    if cullface >= 6 {
        return 255;
    }
    let n = mat3_vec(m, face_normal(cullface as usize));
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
}

pub(super) fn bake_element(el: &CompiledElement, mref: ModelRefTransform) -> BakedBox {
    let mut bmin = el.from;
    let mut bmax = el.to;

    // 1. Apply element.rotation (classic single-axis + MC rescale, OR MC 26.3+ Euler [x, y, z]!)
    let (r_elem, t_elem, elem_has_rot) = if let Some(er) = el.rot {
        let r = if let Some([ex, ey, ez]) = er.euler_deg {
            let rx = if ex.abs() > 1e-4 {
                rot_axis_ccw(0, ex)
            } else {
                MAT3_IDENTITY
            };
            let ry = if ey.abs() > 1e-4 {
                rot_axis_ccw(1, ey)
            } else {
                MAT3_IDENTITY
            };
            let rz = if ez.abs() > 1e-4 {
                rot_axis_ccw(2, ez)
            } else {
                MAT3_IDENTITY
            };
            mat3_mul(rz, mat3_mul(ry, rx))
        } else {
            if er.rescale && er.angle_deg.abs() <= 45.5 {
                let cos_a = er.angle_deg.to_radians().cos().abs().max(0.5);
                let scale = 1.0 / cos_a;
                for a in 0..3 {
                    if a as u8 != er.axis {
                        bmin[a] = er.origin[a] + (bmin[a] - er.origin[a]) * scale;
                        bmax[a] = er.origin[a] + (bmax[a] - er.origin[a]) * scale;
                    }
                }
            }
            rot_axis_ccw(er.axis, er.angle_deg)
        };
        let ro = mat3_vec(r, er.origin);
        let t = [
            er.origin[0] - ro[0],
            er.origin[1] - ro[1],
            er.origin[2] - ro[2],
        ];
        (r, t, true)
    } else {
        (MAT3_IDENTITY, [0.0, 0.0, 0.0], false)
    };

    // 2. Apply blockstate rotation: MC applies X clockwise first, THEN Y clockwise, around (0.5, 0.5, 0.5)!
    let bs_has_rot = mref.rot_x != 0 || mref.rot_y != 0;
    let (r_total, t_total, has_rot) = if bs_has_rot {
        let rx = if mref.rot_x != 0 {
            rot_axis_ccw(0, -(mref.rot_x as f32))
        } else {
            MAT3_IDENTITY
        };
        let ry = if mref.rot_y != 0 {
            rot_axis_ccw(1, -(mref.rot_y as f32))
        } else {
            MAT3_IDENTITY
        };
        let r_bs = mat3_mul(ry, rx);
        let c = [0.5f32, 0.5, 0.5];
        let rc = mat3_vec(r_bs, c);
        let t_bs = [c[0] - rc[0], c[1] - rc[1], c[2] - rc[2]];

        // Compose: p_world = r_bs * (r_elem * p + t_elem) + t_bs
        let r_all = mat3_mul(r_bs, r_elem);
        let r_bs_te = mat3_vec(r_bs, t_elem);
        let t_all = [
            r_bs_te[0] + t_bs[0],
            r_bs_te[1] + t_bs[1],
            r_bs_te[2] + t_bs[2],
        ];
        (r_all, t_all, true)
    } else {
        (r_elem, t_elem, elem_has_rot)
    };

    // 3. Build per-face descriptors (adjusting cullface and exact Mojang uvlock!)
    let mut faces = [BakedFace::default(); 6];
    for (fidx, fopt) in el.faces.iter().enumerate() {
        let Some(cf) = fopt else { continue };
        let (uv, uv_rot) = if mref.uvlock && bs_has_rot && !elem_has_rot {
            apply_uvlock(fidx, r_total, cf.uv, cf.uv_rot)
        } else {
            (cf.uv, cf.uv_rot)
        };
        let cull = if elem_has_rot {
            255
        } else if bs_has_rot {
            rotate_cullface(cf.cullface, r_total)
        } else {
            cf.cullface
        };
        faces[fidx] = BakedFace {
            present: true,
            tile: cf.tile,
            uv,
            uv_rot,
            tint: cf.tint,
            cullface: cull,
            translucent: cf.translucent,
        };
    }

    BakedBox {
        bmin,
        bmax,
        has_rot,
        rot: r_total,
        trans: t_total,
        faces,
    }
}

/// Extract blockstate properties `[k1=v1,k2=v2]` from a full block spec string.
pub fn parse_spec_props(full_spec: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Some(start) = full_spec.find('[') else {
        return map;
    };
    let inner = full_spec[start + 1..].trim_end_matches(']');
    for kv in inner.split(',') {
        if let Some(eq) = kv.find('=') {
            let k = kv[..eq].trim().to_lowercase();
            let v = kv[eq + 1..].trim().to_lowercase();
            if !k.is_empty() && !v.is_empty() {
                map.insert(k, v);
            }
        }
    }
    map
}

/// Vanilla defaults that differ from the generic guesses below (`north` / `floor`), so a bare
/// `end_rod` stands upright here exactly as it does in game.
pub(crate) fn vanilla_orientation_default(block_local: &str, key: &str) -> Option<&'static str> {
    match key {
        "facing" => match block_local {
            "end_rod" | "amethyst_cluster" => Some("up"),
            "hopper" => Some("down"),
            "observer" => Some("south"),
            b if b.ends_with("lightning_rod")
                || b.ends_with("_amethyst_bud")
                || b.ends_with("shulker_box") =>
            {
                Some("up")
            }
            _ => None,
        },
        "face"
            if matches!(block_local, "lever" | "grindstone")
                || block_local.ends_with("_button") =>
        {
            Some("wall")
        }
        _ => None,
    }
}

pub(super) fn default_prop_value<'a>(
    block_local: &str,
    key: &str,
    declared: &'a BTreeMap<String, Vec<String>>,
) -> &'a str {
    if let Some(vals) = declared.get(key) {
        if let Some(def) = vanilla_orientation_default(block_local, key)
            && vals.iter().any(|s| s == def)
        {
            return def;
        }
        // Mushroom blocks (`red_mushroom_block`, `brown_mushroom_block`, `mushroom_stem`) default all 6 faces to `true` (outer skin)!
        if matches!(
            block_local,
            "red_mushroom_block" | "brown_mushroom_block" | "mushroom_stem"
        ) && matches!(key, "up" | "down" | "north" | "south" | "east" | "west")
            && vals.iter().any(|s| s == "true")
        {
            return "true";
        }
        // Lit-by-default blocks (`redstone_torch`, `redstone_wall_torch`, `campfire`, `soul_campfire`)
        if key == "lit"
            && matches!(
                block_local,
                "redstone_torch" | "redstone_wall_torch" | "campfire" | "soul_campfire"
            )
            && vals.iter().any(|s| s == "true")
        {
            return "true";
        }
        // Wall & railing center posts default `up=true` in Minecraft (standalone wall/post has a center pillar!)
        if key == "up" && vals.iter().any(|s| s == "true") && !declared.contains_key("down") {
            let has_wall_arm = ["north", "south", "east", "west"].iter().any(|d| {
                declared
                    .get(*d)
                    .is_some_and(|nv| nv.iter().any(|s| s == "low" || s == "tall"))
            });
            let has_4dir_rail = ["north", "south", "east", "west"].iter().all(|d| {
                declared
                    .get(*d)
                    .is_some_and(|nv| nv.iter().any(|s| s == "true"))
            });
            if has_wall_arm || has_4dir_rail {
                return "true";
            }
        }
        // Stackable tanks (e.g. create:fluid_tank) have `top=true, bottom=true` when standalone
        if (key == "top" || key == "bottom")
            && vals.iter().any(|s| s == "true")
            && declared
                .get("shape")
                .is_some_and(|sv| sv.iter().any(|s| s == "plain" || s == "window"))
        {
            return "true";
        }
        for pref in [
            "false",
            "none",
            "bottom",
            "straight",
            "north_south",
            "compare",
            "single",
            "lower",
            "normal",
            "north",
            "y",
            "0",
            "1",
        ] {
            if let Some(found) = vals.iter().find(|s| s.as_str() == pref) {
                return found.as_str();
            }
        }
        if let Some(first) = vals.first() {
            return first.as_str();
        }
    }
    "false"
}

pub(super) fn eval_when(
    block_local: &str,
    expr: &WhenExpr,
    spec_props: &BTreeMap<String, String>,
    declared: &BTreeMap<String, Vec<String>>,
) -> bool {
    match expr {
        WhenExpr::Always => true,
        WhenExpr::And(subs) => subs
            .iter()
            .all(|s| eval_when(block_local, s, spec_props, declared)),
        WhenExpr::Or(subs) => subs
            .iter()
            .any(|s| eval_when(block_local, s, spec_props, declared)),
        WhenExpr::Match(pairs) => pairs.iter().all(|(k, allowed)| {
            let actual = spec_props
                .get(k)
                .map(|s| s.as_str())
                .unwrap_or_else(|| default_prop_value(block_local, k, declared));
            allowed.iter().any(|a| a == actual)
        }),
    }
}

pub(super) fn block_local_from_spec(full_spec: &str) -> &str {
    let base = full_spec.split('[').next().unwrap_or(full_spec);
    base.split_once(':').map(|(_, r)| r).unwrap_or(base)
}

pub(super) fn is_preferred_default_val_for(block_local: &str, key: &str, v: &str) -> bool {
    if let Some(def) = vanilla_orientation_default(block_local, key) {
        return v == def;
    }
    if (key == "on" || key == "lit")
        && (block_local.ends_with("_on")
            || block_local.ends_with("_lit")
            || matches!(
                block_local,
                "redstone_torch" | "redstone_wall_torch" | "campfire" | "soul_campfire"
            ))
    {
        return v == "true";
    }
    matches!(
        v,
        "bottom"
            | "straight"
            | "north_south"
            | "compare"
            | "false"
            | "none"
            | "0"
            | "1"
            | "normal"
            | "single"
            | "lower"
            | "north"
            | "y"
            | "floor"
            | "default"
    )
}

impl ModBlockModelDef {
    fn select_transforms(
        &self,
        full_spec: &str,
        declared_props: &BTreeMap<String, Vec<String>>,
    ) -> Vec<ModelRefTransform> {
        let spec_props = parse_spec_props(full_spec);
        let block_local = block_local_from_spec(full_spec);
        let mut chosen: Vec<ModelRefTransform> = Vec::new();

        match &self.rule {
            BlockstateRule::Variants(rules) => {
                if rules.is_empty() {
                    return chosen;
                }
                let mut best_idx: Option<usize> = None;
                let mut best_score: i32 = i32::MIN;
                for (i, (pairs, _)) in rules.iter().enumerate() {
                    let mut exact_matches = 0i32;
                    let mut mismatches = 0i32;
                    let mut default_bonus = 0i32;
                    for (pk, pv) in pairs {
                        if let Some(sv) = spec_props.get(pk) {
                            if sv == pv {
                                exact_matches += 1;
                            } else {
                                mismatches += 1;
                            }
                        } else if is_preferred_default_val_for(block_local, pk, pv) {
                            default_bonus += 1;
                        }
                    }
                    // Heavily penalize any explicit property mismatch so matching variants always win!
                    let score = exact_matches * 100 - mismatches * 10_000 + default_bonus * 2
                        - (pairs.len() as i32);
                    if score > best_score {
                        best_score = score;
                        best_idx = Some(i);
                    }
                }
                if let Some(i) = best_idx {
                    chosen.push(rules[i].1);
                }
            }
            BlockstateRule::Multipart(clauses) => {
                for (when, mref) in clauses {
                    if eval_when(block_local, when, &spec_props, declared_props) {
                        chosen.push(*mref);
                    }
                }
            }
        }
        chosen
    }

    /// When a stateful mod block resolves to a single unrotated uniform full cube (e.g., `on=true` vs `on=false`
    /// lit/unlit lamp blocks), extract that exact state's `(top_tile, side_tile, bottom_tile)` so Pass 1 Greedy
    /// Meshing renders the exact per-state texture at full speed!
    pub fn resolve_uniform_cube_tiles(
        &self,
        full_spec: &str,
        declared_props: &BTreeMap<String, Vec<String>>,
    ) -> Option<(u16, u16, u16)> {
        let chosen = self.select_transforms(full_spec, declared_props);
        if chosen.len() != 1 {
            return None;
        }
        let mref = chosen[0];
        if mref.rot_x != 0 || mref.rot_y != 0 {
            return None;
        }
        let cm = self.models.get(mref.model_idx)?;
        if !cm.is_uniform_full_cube {
            return None;
        }
        let el = cm.elements.first()?;
        let top = el.faces[FACE_UP]?.tile;
        let bot = el.faces[FACE_DOWN]?.tile;
        let side = el.faces[FACE_NORTH]
            .or(el.faces[FACE_SOUTH])
            .or(el.faces[FACE_EAST])
            .or(el.faces[FACE_WEST])?
            .tile;
        Some((top, side, bot))
    }

    /// Bake the exact `BakedBlockModel` for a specific blockstate `full_spec` (e.g. `"mod:chair[facing=east]"`).
    /// Returns `None` if this state resolves to a plain uniform FullCube (fast-path Greedy Meshing) or has no boxes.
    pub fn bake_for_spec(
        &self,
        full_spec: &str,
        declared_props: &BTreeMap<String, Vec<String>>,
        transparent: bool,
        emissive: bool,
        has_cutout: bool,
    ) -> Option<BakedBlockModel> {
        let chosen = self.select_transforms(full_spec, declared_props);

        if chosen.is_empty() {
            return None;
        }

        // Fast-path check: single unrotated uniform FullCube -> let Pass 1 Greedy Meshing handle it!
        if chosen.len() == 1 {
            let mref = chosen[0];
            if mref.rot_x == 0
                && mref.rot_y == 0
                && let Some(cm) = self.models.get(mref.model_idx)
                && cm.is_uniform_full_cube
            {
                return None;
            }
        }

        let mut boxes: Vec<BakedBox> = Vec::new();
        for mref in chosen {
            let Some(cm) = self.models.get(mref.model_idx) else {
                continue;
            };
            for el in &cm.elements {
                if boxes.len() >= MAX_BAKED_BOXES_PER_BLOCK {
                    break;
                }
                boxes.push(bake_element(el, mref));
            }
        }

        if boxes.is_empty() {
            // Preserve intentionally empty variants (e.g. `pitcher_crop[age=0..2,half=upper]`) as invisible
            // instead of returning `None` (which falls back to a Pass 1 FullCube)!
            if self.models.iter().any(|m| !m.elements.is_empty()) {
                return Some(BakedBlockModel {
                    boxes: Vec::new(),
                    casts_shadow: false,
                    is_opaque_full_cube: false,
                });
            }
            return None;
        }

        // Estimate solid volume for shadow casting & full-cube occlusion check
        let mut vol_sum = 0.0f32;
        for b in &boxes {
            let dx = (b.bmax[0] - b.bmin[0]).abs();
            let dy = (b.bmax[1] - b.bmin[1]).abs();
            let dz = (b.bmax[2] - b.bmin[2]).abs();
            vol_sum += dx * dy * dz;
        }
        let casts_shadow = !transparent && !emissive && vol_sum >= 0.12;
        let is_axis_perm_rot = |m: [[f32; 3]; 3]| {
            m.iter().all(|row| {
                row.iter()
                    .all(|&v| v.abs() < 1e-4 || (v.abs() - 1.0).abs() < 1e-4)
            })
        };
        let is_opaque_full_cube = !transparent
            && !has_cutout
            && boxes.len() == 1
            && (!boxes[0].has_rot || is_axis_perm_rot(boxes[0].rot))
            && (boxes[0].bmin[0] <= 0.002
                && boxes[0].bmin[1] <= 0.002
                && boxes[0].bmin[2] <= 0.002)
            && (boxes[0].bmax[0] >= 0.998
                && boxes[0].bmax[1] >= 0.998
                && boxes[0].bmax[2] >= 0.998)
            && boxes[0].faces.iter().all(|f| f.present);

        Some(BakedBlockModel {
            boxes,
            casts_shadow,
            is_opaque_full_cube,
        })
    }
}
