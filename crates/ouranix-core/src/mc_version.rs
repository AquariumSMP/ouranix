use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Supported Minecraft Java Edition target versions in Ouranix (8 discrete targets, not a continuous range;
/// intermediate releases such as 1.21.2–1.21.10 are not separately modeled).
/// Default is `1.21.11` unless the user explicitly chooses another target.
/// NOTE: variant order is NOT chronological (legacy targets were appended); never derive `PartialOrd`,
/// use [`McVersion::rank`] / explicit `matches!` arms instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum McVersion {
    /// Pre-flattening target (numeric ids + meta). Only the legacy `.schematic` export is supported.
    #[serde(rename = "1.12.2")]
    V1_12_2,
    #[serde(rename = "1.17.1")]
    V1_17_1,
    #[serde(rename = "1.18.1")]
    V1_18_1,
    #[serde(rename = "1.19.4")]
    V1_19_4,
    #[serde(rename = "1.20.1")]
    V1_20_1,
    #[serde(rename = "1.21.1")]
    V1_21_1,
    #[serde(rename = "1.21.11")]
    #[default]
    V1_21_11,
    /// Preview / 26.x target (`26.1` / `26.2` / `26.3` / `latest` fold to `V26_3`).
    /// Block IDs added in 26.x (e.g. `poplar_*`, `sulfur_*`, `cinnabar_*`) are preserved in NBT/exports;
    /// blocks absent from built-in `assets/atlas_meta.json` render with clean-room fallback textures
    /// until a matching local client `.jar` is provided.
    #[serde(rename = "26.3")]
    V26_3,
}

impl McVersion {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let s = raw.trim().to_lowercase();
        let clean = s
            .strip_prefix("mc")
            .unwrap_or(&s)
            .trim()
            .trim_start_matches('v');
        match clean {
            "" | "default" | "1.21.11" => Ok(McVersion::V1_21_11),
            "26.3" | "26.2" | "26.1" | "26" | "26.x" | "latest" => Ok(McVersion::V26_3),
            "1.21.1" | "1.21" => Ok(McVersion::V1_21_1),
            "1.20.1" | "1.20" => Ok(McVersion::V1_20_1),
            "1.19.4" | "1.19" => Ok(McVersion::V1_19_4),
            "1.18.1" | "1.18" => Ok(McVersion::V1_18_1),
            "1.17.1" | "1.17" => Ok(McVersion::V1_17_1),
            "1.12.2" | "1.12" => Ok(McVersion::V1_12_2),
            other => Err(format!(
                "不支持的 Minecraft 版本 '{}'（支持: 1.12.2 / 1.17.1 / 1.18.1 / 1.19.4 / 1.20.1 / 1.21.1 / 1.21.11 / 26.3，默认 1.21.11）",
                other
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            McVersion::V1_12_2 => "1.12.2",
            McVersion::V1_17_1 => "1.17.1",
            McVersion::V1_18_1 => "1.18.1",
            McVersion::V1_19_4 => "1.19.4",
            McVersion::V1_20_1 => "1.20.1",
            McVersion::V1_21_1 => "1.21.1",
            McVersion::V1_21_11 => "1.21.11",
            McVersion::V26_3 => "26.3",
        }
    }

    /// Chronological position (oldest = 0); the enum order itself is not chronological.
    pub fn rank(&self) -> u8 {
        match self {
            McVersion::V1_12_2 => 0,
            McVersion::V1_17_1 => 1,
            McVersion::V1_18_1 => 2,
            McVersion::V1_19_4 => 3,
            McVersion::V1_20_1 => 4,
            McVersion::V1_21_1 => 5,
            McVersion::V1_21_11 => 6,
            McVersion::V26_3 => 7,
        }
    }

    /// `false` only for MC 1.12.2 (pre-1.13 numeric block ids + meta, no namespaced blockstates).
    pub fn is_flattened(&self) -> bool {
        !matches!(self, McVersion::V1_12_2)
    }

    /// Inclusive build height `(min_y, max_y)` of the default overworld: 1.12.2 / 1.17.1 = `(0, 255)`,
    /// 1.18+ = `(-64, 319)`. Blocks outside the range are never deleted, only reported as warnings.
    pub fn y_range(&self) -> (i32, i32) {
        match self {
            McVersion::V1_12_2 | McVersion::V1_17_1 => (0, 255),
            _ => (-64, 319),
        }
    }

    /// Display entities (`block_display` / `text_display` / `item_display`) exist since MC 1.19.4.
    pub fn supports_display_entities(&self) -> bool {
        self.rank() >= McVersion::V1_19_4.rank()
    }

    /// Sign block entities store `front_text` / `back_text` compounds since MC 1.20 (before: `Text1..Text4`).
    pub fn uses_front_back_sign_text(&self) -> bool {
        self.rank() >= McVersion::V1_20_1.rank()
    }

    /// Paintings store a `variant` string since MC 1.19 (before: `Motive`).
    pub fn uses_painting_variant(&self) -> bool {
        self.rank() >= McVersion::V1_19_4.rank()
    }

    /// Why `format` (`litematic` | `schem` | `world` | `datapack` | `schematic` | `mod import`) cannot be written for
    /// `self`, or `None` when it is supported. `world` also covers in-place world patching.
    /// `.mca` is only written for the chunk/level schema Ouranix was verified against (1.20.1+): 1.18.1 /
    /// 1.19.4 differ in `level.dat` flat-generator settings, sign block entities and dimension_type
    /// fields, and 1.17.1 / 1.12.2 use another chunk layout altogether.
    pub fn export_refusal(&self, format: &str) -> Option<String> {
        let fmt = format.trim_start_matches('.');
        match (self, fmt) {
            (McVersion::V1_12_2, "schematic") => None,
            (McVersion::V1_12_2, other) => Some(format!(
                "MC 1.12.2 only supports exporting the legacy `.schematic` format (WorldEdit/MCEdit); \
                 '{}' is not available because 1.12.2 predates blockstate flattening (no .litematic, .schem v3, \
                 .mca world save, datapack or mod import)",
                other
            )),
            (McVersion::V1_17_1 | McVersion::V1_18_1 | McVersion::V1_19_4, "world") => {
                Some(format!(
                    "MC {} world-save (.mca) export is not supported (chunk/level schema not verified for this version);                  export `.litematic` or `.schem` instead",
                    self.as_str()
                ))
            }
            _ => None,
        }
    }

    /// Minecraft Java Anvil `DataVersion`:
    /// - `1.12.2`: 1343 | `1.17.1`: 2730 | `1.18.1`: 2865 | `1.19.4`: 3337 (official releases)
    /// - `1.20.1`: 3465 (official release)
    /// - `1.21.1`: 3955 (official release)
    /// - `1.21.11`: 4671 (official release)
    /// - `26.3`: 5023 (26.x preview/drop target; verify against your target client `.jar` `version.json` if needed)
    pub fn data_version(&self) -> i32 {
        match self {
            McVersion::V1_12_2 => 1343,
            McVersion::V1_17_1 => 2730,
            McVersion::V1_18_1 => 2865,
            McVersion::V1_19_4 => 3337,
            McVersion::V1_20_1 => 3465,
            McVersion::V1_21_1 => 3955,
            McVersion::V1_21_11 => 4671,
            McVersion::V26_3 => 5023,
        }
    }

    /// Minecraft Datapack `pack_format`:
    /// - `1.17.1`: 7 | `1.18.1`: 8 | `1.19.4`: 12 | `1.12.2`: 3 (no datapacks exist; value is informational)
    /// - `1.20.1`: 15 | `1.21.1`: 48 | `1.21.11`: 94 | `26.3`: 121 (26.x preview target)
    pub fn pack_format(&self) -> i32 {
        match self {
            McVersion::V1_12_2 => 3,
            McVersion::V1_17_1 => 7,
            McVersion::V1_18_1 => 8,
            McVersion::V1_19_4 => 12,
            McVersion::V1_20_1 => 15,
            McVersion::V1_21_1 => 48,
            McVersion::V1_21_11 => 94,
            McVersion::V26_3 => 121,
        }
    }

    /// Official Litematica schematic format version for this Minecraft release:
    /// - MC 1.12.2: v4 (never written: `.litematic` is refused for 1.12.2)
    /// - MC 1.17.1: v5 | MC 1.18.1 / 1.19.4 / 1.20.1 (<=1.20.4): v6
    /// - MC 1.21.1 / 1.21.11 / 26.3 (>=1.20.5 data-component era): Litematica v7 (SubVersion 1)
    pub fn default_litematic_version(&self) -> i32 {
        match self {
            McVersion::V1_12_2 => 4,
            McVersion::V1_17_1 => 5,
            McVersion::V1_18_1 | McVersion::V1_19_4 | McVersion::V1_20_1 => 6,
            McVersion::V1_21_1 | McVersion::V1_21_11 | McVersion::V26_3 => 7,
        }
    }

    /// MC 1.20.1 & 1.21.1 use JSON-encoded text strings in Sign & TextDisplay NBT;
    /// MC 1.21.5+ (1.21.11 & 26.3) uses native NBT strings / NBT text compounds!
    pub fn uses_json_text_components(&self) -> bool {
        self.rank() <= McVersion::V1_21_1.rank()
    }

    /// MC 1.20.1 uses Byte `Count` in item stacks; MC 1.20.5+ (1.21.1, 1.21.11, 26.3) uses Int `count`!
    pub fn uses_legacy_item_count(&self) -> bool {
        self.rank() <= McVersion::V1_20_1.rank()
    }

    /// MC 1.20.1 uses legacy `Patterns: [{Pattern: "cr", Color: 4}]` on banners;
    /// MC 1.20.5+ (1.21.1, 1.21.11, 26.3) uses `patterns: [{pattern: "minecraft:cross", color: "yellow"}]`!
    pub fn uses_legacy_banner_patterns(&self) -> bool {
        self.rank() <= McVersion::V1_20_1.rank()
    }

    /// MC 1.21.9+ (`1.21.11` & `26.3`) uses `spawn` compound & namespaced `game_rules`
    pub fn uses_12111_level_schema(&self) -> bool {
        matches!(self, McVersion::V1_21_11 | McVersion::V26_3)
    }

    /// MC 26.1+ (`26.3`) decentralized save layout (`dimensions/minecraft/overworld/region`,
    /// `data/minecraft/game_rules.dat`, `data/minecraft/world_gen_settings.dat`, `difficulty_settings`)
    pub fn uses_26_world_layout(&self) -> bool {
        matches!(self, McVersion::V26_3)
    }

    /// Recognize vanilla blocks introduced in MC 26.1–26.3 (Tiny Takeover / Chaos Cubed / Wilderness Bound)
    /// so `26.3` worlds and Litematica v7 imports preserve them natively without falling back to stone_bricks!
    pub fn is_26_3_vanilla_block(b: &str) -> bool {
        const DYE_PREFIXES: &[&str] = &[
            "white_",
            "orange_",
            "magenta_",
            "light_blue_",
            "yellow_",
            "lime_",
            "pink_",
            "gray_",
            "light_gray_",
            "cyan_",
            "purple_",
            "blue_",
            "brown_",
            "green_",
            "red_",
            "black_",
        ];
        if (b.ends_with("_wool_stairs")
            || b.ends_with("_wool_slab")
            || b.ends_with("_concrete_stairs")
            || b.ends_with("_concrete_slab")
            || b.ends_with("_cushion"))
            && DYE_PREFIXES.iter().any(|p| b.starts_with(p))
        {
            return true;
        }
        matches!(
            b,
            // 26.1 Tiny Takeover
            "golden_dandelion" | "potted_golden_dandelion"
            // 26.2 Chaos Cubed
            | "sulfur_block" | "sulfur_ore" | "deepslate_sulfur_ore" | "sulfur_crystal"
            | "cinnabar_block" | "cinnabar_bricks" | "cinnabar_brick_stairs"
            | "cinnabar_brick_slab" | "cinnabar_brick_wall" | "polished_cinnabar"
            | "chiseled_cinnabar"
            // 26.3 Wilderness Bound (Poplar wood set, Dappled Forest flora, Camping)
            | "poplar_log" | "poplar_wood" | "stripped_poplar_log" | "stripped_poplar_wood"
            | "poplar_planks" | "poplar_stairs" | "poplar_slab" | "poplar_fence"
            | "poplar_fence_gate" | "poplar_door" | "poplar_trapdoor"
            | "poplar_pressure_plate" | "poplar_button" | "poplar_sign" | "poplar_wall_sign"
            | "poplar_hanging_sign" | "poplar_wall_hanging_sign" | "poplar_shelf"
            | "poplar_leaves" | "red_poplar_leaves" | "orange_poplar_leaves" | "yellow_poplar_leaves"
            | "poplar_sapling" | "potted_poplar_sapling"
            | "shelf_mushroom" | "red_shrub" | "straw_bed" | "cushion"
        )
    }

    /// Blocks introduced in MC 26.1–26.3 -> closest MC 1.21.11 native equivalent (used for downgrades
    /// AND as visual texture fallback in Ouranix's 1.21.11 vanilla atlas).
    pub fn sub_post_12111(b: &str) -> Option<&'static str> {
        if b.ends_with("_wool_stairs") || b.ends_with("_concrete_stairs") {
            return Some(if b.starts_with("white_") || b.starts_with("light_gray_") {
                "smooth_quartz_stairs"
            } else if b.starts_with("black_") || b.starts_with("gray_") {
                "polished_deepslate_stairs"
            } else if b.starts_with("red_") || b.starts_with("pink_") {
                "brick_stairs"
            } else if b.starts_with("orange_") || b.starts_with("yellow_") {
                "smooth_red_sandstone_stairs"
            } else if b.starts_with("cyan_")
                || b.starts_with("blue_")
                || b.starts_with("light_blue_")
            {
                "prismarine_brick_stairs"
            } else if b.starts_with("green_") || b.starts_with("lime_") {
                "dark_prismarine_stairs"
            } else if b.starts_with("purple_") || b.starts_with("magenta_") {
                "purpur_stairs"
            } else if b.starts_with("brown_") {
                "mud_brick_stairs"
            } else {
                "stone_brick_stairs"
            });
        }
        if b.ends_with("_wool_slab") || b.ends_with("_concrete_slab") {
            return Some(if b.starts_with("white_") || b.starts_with("light_gray_") {
                "smooth_quartz_slab"
            } else if b.starts_with("black_") || b.starts_with("gray_") {
                "polished_deepslate_slab"
            } else if b.starts_with("red_") || b.starts_with("pink_") {
                "brick_slab"
            } else if b.starts_with("orange_") || b.starts_with("yellow_") {
                "smooth_red_sandstone_slab"
            } else if b.starts_with("cyan_")
                || b.starts_with("blue_")
                || b.starts_with("light_blue_")
            {
                "prismarine_brick_slab"
            } else if b.starts_with("green_") || b.starts_with("lime_") {
                "dark_prismarine_slab"
            } else if b.starts_with("purple_") || b.starts_with("magenta_") {
                "purpur_slab"
            } else if b.starts_with("brown_") {
                "mud_brick_slab"
            } else {
                "stone_brick_slab"
            });
        }
        if b == "cushion" || b.ends_with("_cushion") {
            return Some("white_carpet");
        }
        match b {
            "golden_dandelion" => Some("dandelion"),
            "potted_golden_dandelion" => Some("potted_dandelion"),
            "sulfur_block" => Some("yellow_terracotta"),
            "sulfur_ore" => Some("gold_ore"),
            "deepslate_sulfur_ore" => Some("deepslate_gold_ore"),
            "sulfur_crystal" => Some("amethyst_cluster"),
            "cinnabar_block" | "polished_cinnabar" => Some("red_terracotta"),
            "cinnabar_bricks" | "chiseled_cinnabar" => Some("red_nether_bricks"),
            "cinnabar_brick_stairs" => Some("red_nether_brick_stairs"),
            "cinnabar_brick_slab" => Some("red_nether_brick_slab"),
            "cinnabar_brick_wall" => Some("red_nether_brick_wall"),
            "poplar_log" => Some("birch_log"),
            "poplar_wood" => Some("birch_wood"),
            "stripped_poplar_log" => Some("stripped_birch_log"),
            "stripped_poplar_wood" => Some("stripped_birch_wood"),
            "poplar_planks" => Some("birch_planks"),
            "poplar_stairs" => Some("birch_stairs"),
            "poplar_slab" => Some("birch_slab"),
            "poplar_fence" => Some("birch_fence"),
            "poplar_fence_gate" => Some("birch_fence_gate"),
            "poplar_door" => Some("birch_door"),
            "poplar_trapdoor" => Some("birch_trapdoor"),
            "poplar_pressure_plate" => Some("birch_pressure_plate"),
            "poplar_button" => Some("birch_button"),
            "poplar_sign" => Some("birch_sign"),
            "poplar_wall_sign" => Some("birch_wall_sign"),
            "poplar_hanging_sign" => Some("birch_hanging_sign"),
            "poplar_wall_hanging_sign" => Some("birch_wall_hanging_sign"),
            "poplar_shelf" => Some("birch_shelf"),
            "poplar_leaves" | "yellow_poplar_leaves" => Some("birch_leaves"),
            "red_poplar_leaves" | "orange_poplar_leaves" => Some("azalea_leaves"),
            "poplar_sapling" => Some("birch_sapling"),
            "potted_poplar_sapling" => Some("potted_birch_sapling"),
            "shelf_mushroom" => Some("brown_mushroom_block"),
            "red_shrub" => Some("sweet_berry_bush"),
            "straw_bed" => Some("yellow_bed"),
            _ => None,
        }
    }

    /// Adapt a canonical vanilla block base name to `self`, returning `Some(substitute)`
    /// whenever that block does NOT exist in `self` (across every supported MC version, 1.12.2 -> 26.3).
    /// Returns `None` if the block already natively exists in `self`!
    ///
    /// Every table newer than the target is applied in order (newest first), so the result of one
    /// downgrade (e.g. `copper_bulb` -> `ochre_froglight`) is re-run through the older tables and never
    /// ends on a block absent from the target.
    pub fn substitute_vanilla_block(&self, base_canonical: &str) -> Option<&'static str> {
        // (applies to targets strictly older than this rank, table)
        type Table = fn(&str) -> Option<&'static str>;
        const STEPS: [(u8, Table); 6] = [
            (7, McVersion::sub_post_12111),
            (6, McVersion::sub_post_1211),
            (5, McVersion::sub_post_1201),
            (4, McVersion::sub_post_1194),
            (3, McVersion::sub_post_1181),
            (1, McVersion::sub_post_1122),
        ];
        let rank = self.rank();
        let mut cur = base_canonical;
        let mut out: Option<&'static str> = None;
        for (limit, table) in STEPS {
            if rank < limit
                && let Some(next) = table(cur)
            {
                cur = next;
                out = Some(next);
            }
        }
        // A downgrade chain that lands back on the input is not a substitution.
        out.filter(|o| *o != base_canonical)
    }

    /// Blocks introduced or renamed between 1.21.2 and 1.21.11 -> closest 1.21.1 native equivalent.
    fn sub_post_1211(b: &str) -> Option<&'static str> {
        // 1.21.9 Copper Age rename: `iron_chain` -> `chain` in <=1.21.8!
        if b == "iron_chain" {
            return Some("chain");
        }
        // 1.21.9 Wood Shelves -> `chiseled_bookshelf` (preserves horizontal `facing`!)
        if b.ends_with("_shelf") {
            return Some("chiseled_bookshelf");
        }
        // 1.21.9 Copper architectural utility blocks
        if b.ends_with("copper_bars") {
            return Some("iron_bars");
        }
        if b.ends_with("copper_chain") {
            return Some("chain");
        }
        if b.ends_with("copper_lantern") {
            return Some(if b.contains("oxidized") || b.contains("weathered") {
                "soul_lantern"
            } else {
                "lantern"
            });
        }
        if b == "copper_torch" {
            return Some("torch");
        }
        if b == "copper_wall_torch" {
            return Some("wall_torch");
        }
        if b.ends_with("copper_chest") {
            return Some("chest");
        }
        if b.ends_with("copper_golem_statue") {
            return Some(if b.contains("oxidized") {
                "oxidized_cut_copper"
            } else if b.contains("weathered") {
                "weathered_cut_copper"
            } else if b.contains("exposed") {
                "exposed_cut_copper"
            } else {
                "cut_copper"
            });
        }
        if b.ends_with("_lightning_rod") && b != "lightning_rod" {
            return Some("lightning_rod");
        }

        // 1.21.4 The Garden Awakens (Pale Garden & Resin)
        match b {
            "pale_oak_log" => Some("birch_log"),
            "pale_oak_wood" => Some("birch_wood"),
            "stripped_pale_oak_log" => Some("stripped_birch_log"),
            "stripped_pale_oak_wood" => Some("stripped_birch_wood"),
            "pale_oak_planks" => Some("birch_planks"),
            "pale_oak_stairs" => Some("birch_stairs"),
            "pale_oak_slab" => Some("birch_slab"),
            "pale_oak_fence" => Some("birch_fence"),
            "pale_oak_fence_gate" => Some("birch_fence_gate"),
            "pale_oak_door" => Some("birch_door"),
            "pale_oak_trapdoor" => Some("birch_trapdoor"),
            "pale_oak_pressure_plate" => Some("birch_pressure_plate"),
            "pale_oak_button" => Some("birch_button"),
            "pale_oak_sign" => Some("birch_sign"),
            "pale_oak_wall_sign" => Some("birch_wall_sign"),
            "pale_oak_hanging_sign" => Some("birch_hanging_sign"),
            "pale_oak_wall_hanging_sign" => Some("birch_wall_hanging_sign"),
            "pale_oak_leaves" => Some("birch_leaves"),
            "pale_oak_sapling" => Some("birch_sapling"),
            "potted_pale_oak_sapling" => Some("potted_birch_sapling"),
            "pale_moss_block" => Some("moss_block"),
            "pale_moss_carpet" => Some("moss_carpet"),
            "pale_hanging_moss" => Some("hanging_roots"),
            "creaking_heart" => Some("stripped_dark_oak_log"),
            "open_eyeblossom" => Some("orange_tulip"),
            "potted_open_eyeblossom" => Some("potted_orange_tulip"),
            "closed_eyeblossom" => Some("white_tulip"),
            "potted_closed_eyeblossom" => Some("potted_white_tulip"),
            "resin_block" => Some("orange_terracotta"),
            "resin_bricks" => Some("bricks"),
            "resin_brick_stairs" => Some("brick_stairs"),
            "resin_brick_slab" => Some("brick_slab"),
            "resin_brick_wall" => Some("brick_wall"),
            "chiseled_resin_bricks" => Some("chiseled_red_sandstone"),
            "resin_clump" => Some("glow_lichen"),
            // 1.21.5 Spring to Life
            "bush" => Some("fern"),
            "firefly_bush" => Some("sweet_berry_bush"),
            "short_dry_grass" | "tall_dry_grass" => Some("dead_bush"),
            "leaf_litter" => Some("brown_carpet"),
            "wildflowers" => Some("pink_petals"),
            "cactus_flower" => Some("pink_tulip"),
            "test_block" | "test_instance_block" => Some("polished_andesite"),
            // 1.21.6 Chase the Skies
            "dried_ghast" => Some("bone_block"),
            _ => None,
        }
    }

    /// Blocks introduced or renamed between 1.20.2 and 1.21.1 -> closest 1.20.1 native equivalent.
    fn sub_post_1201(b: &str) -> Option<&'static str> {
        // 1.20.3 rename: `short_grass` -> `grass` in 1.20.1!
        if b == "short_grass" {
            return Some("grass");
        }
        // 1.21 Tricky Trials: Copper Grates, Copper Bulbs, Chiseled Copper, Copper Doors & Trapdoors
        if b.ends_with("chiseled_copper") {
            let waxed = b.starts_with("waxed_");
            return Some(
                match (
                    waxed,
                    b.contains("oxidized"),
                    b.contains("weathered"),
                    b.contains("exposed"),
                ) {
                    (true, true, _, _) => "waxed_oxidized_cut_copper",
                    (true, _, true, _) => "waxed_weathered_cut_copper",
                    (true, _, _, true) => "waxed_exposed_cut_copper",
                    (true, _, _, _) => "waxed_cut_copper",
                    (false, true, _, _) => "oxidized_cut_copper",
                    (false, _, true, _) => "weathered_cut_copper",
                    (false, _, _, true) => "exposed_cut_copper",
                    (false, _, _, _) => "cut_copper",
                },
            );
        }
        if b.ends_with("copper_grate") {
            return Some(if b.contains("oxidized") {
                "oxidized_cut_copper"
            } else if b.contains("weathered") {
                "weathered_cut_copper"
            } else if b.contains("exposed") {
                "exposed_cut_copper"
            } else {
                "cut_copper"
            });
        }
        if b.ends_with("copper_bulb") {
            return Some(if b.contains("oxidized") || b.contains("weathered") {
                "sea_lantern"
            } else {
                "ochre_froglight"
            });
        }
        if b.ends_with("copper_door") {
            return Some(if b.contains("oxidized") || b.contains("weathered") {
                "warped_door"
            } else {
                "acacia_door"
            });
        }
        if b.ends_with("copper_trapdoor") {
            return Some(if b.contains("oxidized") || b.contains("weathered") {
                "warped_trapdoor"
            } else {
                "acacia_trapdoor"
            });
        }

        // 1.21 Tricky Trials: Tuff Architectural Family & Trial Blocks
        match b {
            "tuff_stairs" => Some("andesite_stairs"),
            "tuff_slab" => Some("andesite_slab"),
            "tuff_wall" => Some("andesite_wall"),
            "polished_tuff" => Some("polished_andesite"),
            "polished_tuff_stairs" => Some("polished_andesite_stairs"),
            "polished_tuff_slab" => Some("polished_andesite_slab"),
            "polished_tuff_wall" => Some("andesite_wall"),
            "tuff_bricks" => Some("stone_bricks"),
            "tuff_brick_stairs" => Some("stone_brick_stairs"),
            "tuff_brick_slab" => Some("stone_brick_slab"),
            "tuff_brick_wall" => Some("stone_brick_wall"),
            "chiseled_tuff" | "chiseled_tuff_bricks" => Some("chiseled_stone_bricks"),
            "crafter" => Some("dropper"),
            "trial_spawner" => Some("spawner"),
            "vault" => Some("polished_deepslate"),
            "heavy_core" => Some("blackstone"),
            _ => None,
        }
    }

    /// Blocks introduced in MC 1.20 (feature-flagged in 1.19.4) -> closest 1.19.4 native equivalent.
    fn sub_post_1194(b: &str) -> Option<&'static str> {
        match b {
            "cherry_log" => Some("birch_log"),
            "cherry_wood" => Some("birch_wood"),
            "stripped_cherry_log" => Some("stripped_birch_log"),
            "stripped_cherry_wood" => Some("stripped_birch_wood"),
            "cherry_planks" => Some("birch_planks"),
            "cherry_stairs" => Some("birch_stairs"),
            "cherry_slab" => Some("birch_slab"),
            "cherry_fence" => Some("birch_fence"),
            "cherry_fence_gate" => Some("birch_fence_gate"),
            "cherry_door" => Some("birch_door"),
            "cherry_trapdoor" => Some("birch_trapdoor"),
            "cherry_pressure_plate" => Some("birch_pressure_plate"),
            "cherry_button" => Some("birch_button"),
            "cherry_sign" | "cherry_hanging_sign" => Some("birch_sign"),
            "cherry_wall_sign" | "cherry_wall_hanging_sign" => Some("birch_wall_sign"),
            "cherry_leaves" => Some("flowering_azalea_leaves"),
            "cherry_sapling" => Some("birch_sapling"),
            "potted_cherry_sapling" => Some("potted_birch_sapling"),
            "bamboo_planks" | "bamboo_mosaic" => Some("birch_planks"),
            "bamboo_stairs" | "bamboo_mosaic_stairs" => Some("birch_stairs"),
            "bamboo_slab" | "bamboo_mosaic_slab" => Some("birch_slab"),
            "bamboo_fence" => Some("birch_fence"),
            "bamboo_fence_gate" => Some("birch_fence_gate"),
            "bamboo_door" => Some("birch_door"),
            "bamboo_trapdoor" => Some("birch_trapdoor"),
            "bamboo_pressure_plate" => Some("birch_pressure_plate"),
            "bamboo_button" => Some("birch_button"),
            "bamboo_sign" | "bamboo_hanging_sign" => Some("birch_sign"),
            "bamboo_wall_sign" | "bamboo_wall_hanging_sign" => Some("birch_wall_sign"),
            "bamboo_block" => Some("birch_log"),
            "stripped_bamboo_block" => Some("stripped_birch_log"),
            "oak_hanging_sign" => Some("oak_sign"),
            "spruce_hanging_sign" => Some("spruce_sign"),
            "birch_hanging_sign" => Some("birch_sign"),
            "jungle_hanging_sign" => Some("jungle_sign"),
            "acacia_hanging_sign" => Some("acacia_sign"),
            "dark_oak_hanging_sign" => Some("dark_oak_sign"),
            "mangrove_hanging_sign" => Some("mangrove_sign"),
            "crimson_hanging_sign" => Some("crimson_sign"),
            "warped_hanging_sign" => Some("warped_sign"),
            "oak_wall_hanging_sign" => Some("oak_wall_sign"),
            "spruce_wall_hanging_sign" => Some("spruce_wall_sign"),
            "birch_wall_hanging_sign" => Some("birch_wall_sign"),
            "jungle_wall_hanging_sign" => Some("jungle_wall_sign"),
            "acacia_wall_hanging_sign" => Some("acacia_wall_sign"),
            "dark_oak_wall_hanging_sign" => Some("dark_oak_wall_sign"),
            "mangrove_wall_hanging_sign" => Some("mangrove_wall_sign"),
            "crimson_wall_hanging_sign" => Some("crimson_wall_sign"),
            "warped_wall_hanging_sign" => Some("warped_wall_sign"),
            "chiseled_bookshelf" => Some("bookshelf"),
            "decorated_pot" => Some("flower_pot"),
            "suspicious_sand" => Some("sand"),
            "suspicious_gravel" => Some("gravel"),
            "torchflower" => Some("orange_tulip"),
            "potted_torchflower" => Some("potted_orange_tulip"),
            "torchflower_crop" | "pitcher_crop" => Some("wheat"),
            "pitcher_plant" => Some("lilac"),
            "potted_pitcher_plant" => Some("potted_allium"),
            "pink_petals" => Some("pink_tulip"),
            "calibrated_sculk_sensor" => Some("sculk_sensor"),
            "sniffer_egg" => Some("turtle_egg"),
            "piglin_head" => Some("zombie_head"),
            "piglin_wall_head" => Some("zombie_wall_head"),
            _ => None,
        }
    }

    /// Blocks introduced in MC 1.19 (absent in 1.18.1 and 1.17.1) -> closest 1.18.1 native equivalent.
    /// (MC 1.18 itself added no new blocks, so 1.17.1 needs only the biome renames in `adapt_biome`.)
    fn sub_post_1181(b: &str) -> Option<&'static str> {
        match b {
            "mangrove_log" => Some("crimson_stem"),
            "mangrove_wood" => Some("crimson_hyphae"),
            "stripped_mangrove_log" => Some("stripped_crimson_stem"),
            "stripped_mangrove_wood" => Some("stripped_crimson_hyphae"),
            "mangrove_planks" => Some("crimson_planks"),
            "mangrove_stairs" => Some("crimson_stairs"),
            "mangrove_slab" => Some("crimson_slab"),
            "mangrove_fence" => Some("crimson_fence"),
            "mangrove_fence_gate" => Some("crimson_fence_gate"),
            "mangrove_door" => Some("crimson_door"),
            "mangrove_trapdoor" => Some("crimson_trapdoor"),
            "mangrove_pressure_plate" => Some("crimson_pressure_plate"),
            "mangrove_button" => Some("crimson_button"),
            "mangrove_sign" => Some("crimson_sign"),
            "mangrove_wall_sign" => Some("crimson_wall_sign"),
            "mangrove_leaves" => Some("jungle_leaves"),
            "mangrove_propagule" => Some("oak_sapling"),
            "potted_mangrove_propagule" => Some("potted_oak_sapling"),
            "mangrove_roots" => Some("dark_oak_planks"),
            "muddy_mangrove_roots" => Some("coarse_dirt"),
            "mud" => Some("dirt"),
            "packed_mud" => Some("terracotta"),
            "mud_bricks" => Some("bricks"),
            "mud_brick_stairs" => Some("brick_stairs"),
            "mud_brick_slab" => Some("brick_slab"),
            "mud_brick_wall" => Some("brick_wall"),
            "sculk" | "sculk_catalyst" | "sculk_shrieker" => Some("blackstone"),
            "sculk_vein" => Some("glow_lichen"),
            "ochre_froglight" => Some("glowstone"),
            "verdant_froglight" | "pearlescent_froglight" => Some("sea_lantern"),
            "frogspawn" => Some("lily_pad"),
            "reinforced_deepslate" => Some("deepslate"),
            _ => None,
        }
    }

    /// The 16 dye colors in 1.12.2 meta order (`wool` meta 0..15).
    const DYES_1122: [&'static str; 16] = [
        "white",
        "orange",
        "magenta",
        "light_blue",
        "yellow",
        "lime",
        "pink",
        "gray",
        "light_gray",
        "cyan",
        "purple",
        "blue",
        "brown",
        "green",
        "red",
        "black",
    ];

    /// Every block that exists in MC 1.12.2 *and* that Ouranix can write to a `.schematic`, expressed with
    /// its modern flattened name (the rest of the pipeline stays flattened; numeric ids/meta are only
    /// produced by the legacy `.schematic` writer). Colored families are added programmatically.
    const NATIVE_1122: &'static [&'static str] = &[
        "air",
        "stone",
        "granite",
        "polished_granite",
        "diorite",
        "polished_diorite",
        "andesite",
        "polished_andesite",
        "grass_block",
        "dirt",
        "coarse_dirt",
        "podzol",
        "cobblestone",
        "oak_planks",
        "spruce_planks",
        "birch_planks",
        "jungle_planks",
        "acacia_planks",
        "dark_oak_planks",
        "oak_sapling",
        "spruce_sapling",
        "birch_sapling",
        "jungle_sapling",
        "acacia_sapling",
        "dark_oak_sapling",
        "bedrock",
        "water",
        "lava",
        "sand",
        "red_sand",
        "gravel",
        "gold_ore",
        "iron_ore",
        "coal_ore",
        "oak_log",
        "spruce_log",
        "birch_log",
        "jungle_log",
        "acacia_log",
        "dark_oak_log",
        "oak_wood",
        "spruce_wood",
        "birch_wood",
        "jungle_wood",
        "acacia_wood",
        "dark_oak_wood",
        "oak_leaves",
        "spruce_leaves",
        "birch_leaves",
        "jungle_leaves",
        "acacia_leaves",
        "dark_oak_leaves",
        "sponge",
        "wet_sponge",
        "glass",
        "lapis_ore",
        "lapis_block",
        "sandstone",
        "chiseled_sandstone",
        "cut_sandstone",
        "note_block",
        "red_bed",
        "cobweb",
        "short_grass",
        "grass",
        "fern",
        "dead_bush",
        "dandelion",
        "poppy",
        "blue_orchid",
        "allium",
        "azure_bluet",
        "red_tulip",
        "orange_tulip",
        "white_tulip",
        "pink_tulip",
        "oxeye_daisy",
        "brown_mushroom",
        "red_mushroom",
        "gold_block",
        "iron_block",
        "smooth_stone_slab",
        "sandstone_slab",
        "petrified_oak_slab",
        "cobblestone_slab",
        "brick_slab",
        "stone_brick_slab",
        "nether_brick_slab",
        "quartz_slab",
        "bricks",
        "tnt",
        "bookshelf",
        "mossy_cobblestone",
        "obsidian",
        "torch",
        "wall_torch",
        "fire",
        "spawner",
        "oak_stairs",
        "chest",
        "diamond_ore",
        "diamond_block",
        "crafting_table",
        "wheat",
        "farmland",
        "furnace",
        "oak_sign",
        "oak_door",
        "ladder",
        "rail",
        "cobblestone_stairs",
        "oak_wall_sign",
        "lever",
        "stone_pressure_plate",
        "iron_door",
        "oak_pressure_plate",
        "redstone_ore",
        "redstone_torch",
        "stone_button",
        "snow",
        "ice",
        "snow_block",
        "cactus",
        "clay",
        "sugar_cane",
        "jukebox",
        "oak_fence",
        "carved_pumpkin",
        "netherrack",
        "soul_sand",
        "glowstone",
        "nether_portal",
        "jack_o_lantern",
        "oak_trapdoor",
        "iron_trapdoor",
        "stone_bricks",
        "mossy_stone_bricks",
        "cracked_stone_bricks",
        "chiseled_stone_bricks",
        "brown_mushroom_block",
        "red_mushroom_block",
        "iron_bars",
        "glass_pane",
        "melon",
        "vine",
        "oak_fence_gate",
        "brick_stairs",
        "stone_brick_stairs",
        "mycelium",
        "lily_pad",
        "nether_bricks",
        "nether_brick_fence",
        "nether_brick_stairs",
        "enchanting_table",
        "cauldron",
        "end_portal_frame",
        "end_stone",
        "redstone_lamp",
        "spruce_slab",
        "birch_slab",
        "jungle_slab",
        "acacia_slab",
        "dark_oak_slab",
        "oak_slab",
        "sandstone_stairs",
        "emerald_ore",
        "ender_chest",
        "emerald_block",
        "spruce_stairs",
        "birch_stairs",
        "jungle_stairs",
        "beacon",
        "cobblestone_wall",
        "mossy_cobblestone_wall",
        "flower_pot",
        "oak_button",
        "anvil",
        "trapped_chest",
        "redstone_block",
        "nether_quartz_ore",
        "hopper",
        "chiseled_quartz_block",
        "quartz_pillar",
        "quartz_block",
        "quartz_stairs",
        "terracotta",
        "acacia_stairs",
        "dark_oak_stairs",
        "slime_block",
        "prismarine",
        "prismarine_bricks",
        "dark_prismarine",
        "sea_lantern",
        "hay_block",
        "coal_block",
        "packed_ice",
        "sunflower",
        "lilac",
        "tall_grass",
        "large_fern",
        "rose_bush",
        "peony",
        "white_banner",
        "white_wall_banner",
        "chiseled_red_sandstone",
        "cut_red_sandstone",
        "red_sandstone",
        "red_sandstone_stairs",
        "red_sandstone_slab",
        "spruce_fence_gate",
        "birch_fence_gate",
        "jungle_fence_gate",
        "dark_oak_fence_gate",
        "acacia_fence_gate",
        "spruce_fence",
        "birch_fence",
        "jungle_fence",
        "dark_oak_fence",
        "acacia_fence",
        "spruce_door",
        "birch_door",
        "jungle_door",
        "acacia_door",
        "dark_oak_door",
        "end_rod",
        "purpur_block",
        "purpur_pillar",
        "purpur_stairs",
        "purpur_slab",
        "end_stone_bricks",
        "dirt_path",
        "frosted_ice",
        "magma_block",
        "nether_wart_block",
        "red_nether_bricks",
        "bone_block",
        "dispenser",
        "dropper",
        "piston",
        "sticky_piston",
        "observer",
        "powered_rail",
        "detector_rail",
        "activator_rail",
        "redstone_wire",
        "light_weighted_pressure_plate",
        "heavy_weighted_pressure_plate",
        "daylight_detector",
        "brewing_stand",
        "dragon_egg",
        "command_block",
        "repeating_command_block",
        "chain_command_block",
        "carrots",
        "potatoes",
        "beetroots",
        "chorus_plant",
        "chorus_flower",
        "repeater",
        "comparator",
        "tripwire",
        "tripwire_hook",
        "piston_head",
        "redstone_wall_torch",
        "water_cauldron",
        "smooth_stone",
        "smooth_sandstone",
        "smooth_red_sandstone",
        "smooth_quartz",
        "chipped_anvil",
        "damaged_anvil",
        "mushroom_stem",
        "infested_stone",
        "infested_cobblestone",
        "infested_stone_bricks",
        "infested_mossy_stone_bricks",
        "infested_cracked_stone_bricks",
        "infested_chiseled_stone_bricks",
        "cake",
        "nether_wart",
        "cocoa",
        "pumpkin_stem",
        "melon_stem",
        "skeleton_skull",
        "skeleton_wall_skull",
        "end_portal",
        "end_gateway",
        "structure_block",
    ];

    /// Names of the colored 1.12.2 families (`<dye>_<suffix>`); all 16 dyes exist for each of them.
    const COLORED_1122: &'static [&'static str] = &[
        "wool",
        "carpet",
        "terracotta",
        "stained_glass",
        "stained_glass_pane",
        "concrete",
        "concrete_powder",
        "glazed_terracotta",
        "shulker_box",
    ];

    /// Look up `name` among the blocks that exist in 1.12.2; returns the interned `'static` name.
    /// shortcut: the interned set leaks ~300 tiny strings once per process, fine for a fixed registry.
    fn native_1122(name: &str) -> Option<&'static str> {
        use std::collections::HashMap;
        use std::sync::OnceLock;
        static SET: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
        SET.get_or_init(|| {
            let mut m: HashMap<&'static str, &'static str> = HashMap::new();
            for n in Self::NATIVE_1122 {
                m.insert(n, n);
            }
            for dye in Self::DYES_1122 {
                for fam in Self::COLORED_1122 {
                    let full: &'static str = Box::leak(format!("{}_{}", dye, fam).into_boxed_str());
                    m.insert(full, full);
                }
            }
            m
        })
        .get(name)
        .copied()
    }

    /// `true` when `name` (modern flattened name) exists in MC 1.12.2.
    pub fn is_1122_vanilla_block(name: &str) -> bool {
        Self::native_1122(name).is_some()
    }

    /// All block names that exist in MC 1.12.2 (modern flattened naming), for validation / tests.
    pub fn native_1122_names() -> Vec<String> {
        let mut v: Vec<String> = Self::NATIVE_1122.iter().map(|s| s.to_string()).collect();
        for dye in Self::DYES_1122 {
            for fam in Self::COLORED_1122 {
                v.push(format!("{}_{}", dye, fam));
            }
        }
        v
    }

    /// Any modern block absent from MC 1.12.2 -> nearest block that existed there (never stone for
    /// unknown things: no sensible equivalent => `air`, which callers report as a warning).
    fn sub_post_1122(b: &str) -> Option<&'static str> {
        if Self::native_1122(b).is_some() {
            return None;
        }
        let cand = Self::to_1122(b);
        Some(Self::native_1122(&cand).unwrap_or("air"))
    }

    /// Material class (a 1.12.2 stair/slab family) for stairs / slabs of a block family absent in 1.12.2.
    fn class_1122(stem: &str) -> &'static str {
        if stem.contains("sandstone") {
            if stem.contains("red_") {
                "red_sandstone"
            } else {
                "sandstone"
            }
        } else if stem.contains("quartz") {
            "quartz"
        } else if ["nether", "blackstone", "basalt", "crimson", "warped"]
            .iter()
            .any(|k| stem.contains(k))
        {
            "nether_brick"
        } else if stem.contains("purpur") {
            "purpur"
        } else if stem.contains("copper") {
            "red_sandstone"
        } else if stem.contains("brick")
            && ![
                "stone_brick",
                "deepslate",
                "tuff",
                "end_stone",
                "prismarine",
            ]
            .iter()
            .any(|k| stem.contains(k))
        {
            "brick"
        } else if ["cobble", "tuff", "mud", "dripstone", "calcite"]
            .iter()
            .any(|k| stem.contains(k))
        {
            "cobblestone"
        } else {
            "stone_brick"
        }
    }

    /// Candidate 1.12.2 name for a modern block `b` that is not native to 1.12.2 (may itself be non-native
    /// or `air`; the caller interns it and falls back to `air`).
    fn to_1122(b: &str) -> String {
        let b = b.strip_prefix("waxed_").unwrap_or(b);
        // --- dyed families that gained members after 1.12.2 ---
        for dye in Self::DYES_1122 {
            if let Some(rest) = b.strip_prefix(dye).and_then(|r| r.strip_prefix('_')) {
                match rest {
                    "bed" => return "red_bed".into(),
                    "banner" => return "white_banner".into(),
                    "wall_banner" => return "white_wall_banner".into(),
                    "candle" => return "torch".into(),
                    "candle_cake" => return "air".into(),
                    "wool_stairs" | "concrete_stairs" => return "stone_brick_stairs".into(),
                    "wool_slab" | "concrete_slab" => return "smooth_stone_slab".into(),
                    _ => {}
                }
            }
        }
        match b {
            "candle" | "lantern" | "soul_lantern" | "soul_torch" => return "torch".into(),
            "soul_wall_torch" => return "wall_torch".into(),
            "shulker_box" => return "purple_shulker_box".into(),
            _ => {}
        }
        // --- wood sets (stripped / non-native woods / non-native shapes of native woods) ---
        let (stripped, core) = match b.strip_prefix("stripped_") {
            Some(r) => (true, r),
            None => (false, b),
        };
        for w in [
            "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry",
            "bamboo", "crimson", "warped", "pale_oak", "poplar",
        ] {
            let Some(suffix) = core.strip_prefix(w).and_then(|r| r.strip_prefix('_')) else {
                continue;
            };
            let nw = match w {
                "oak" | "spruce" | "birch" | "jungle" | "acacia" | "dark_oak" => w,
                "mangrove" | "crimson" | "warped" => "dark_oak",
                _ => "birch",
            };
            let hit = match suffix {
                "planks" | "mosaic" => format!("{}_planks", nw),
                "log" | "stem" | "block" => format!("{}_log", nw),
                "wood" | "hyphae" => format!("{}_wood", nw),
                "stairs" | "mosaic_stairs" => format!("{}_stairs", nw),
                "slab" | "mosaic_slab" => format!("{}_slab", nw),
                "fence" | "fence_gate" | "door" | "leaves" => format!("{}_{}", nw, suffix),
                "sapling" | "propagule" => format!("{}_sapling", nw),
                "trapdoor" => "oak_trapdoor".into(),
                "pressure_plate" => "oak_pressure_plate".into(),
                "button" => "oak_button".into(),
                "sign" | "hanging_sign" => "oak_sign".into(),
                "wall_sign" | "wall_hanging_sign" => "oak_wall_sign".into(),
                "fungus" if !stripped => if w == "crimson" {
                    "red_mushroom"
                } else {
                    "brown_mushroom"
                }
                .into(),
                "nylium" if !stripped => if w == "crimson" {
                    "nether_wart_block"
                } else {
                    "dark_prismarine"
                }
                .into(),
                "wart_block" if !stripped => if w == "crimson" {
                    "nether_wart_block"
                } else {
                    "dark_prismarine"
                }
                .into(),
                "roots" if !stripped => "dead_bush".into(),
                "sprouts" if !stripped => "fern".into(),
                "vines" if !stripped => "vine".into(),
                _ => continue,
            };
            return hit;
        }
        // --- shapes of block families that do not exist in 1.12.2 ---
        if let Some(stem) = b.strip_suffix("_stairs") {
            return format!("{}_stairs", Self::class_1122(stem));
        }
        if let Some(stem) = b.strip_suffix("_slab") {
            let class = Self::class_1122(stem);
            return if class == "stone_brick" && !stem.contains("brick") && !stem.contains("tile") {
                "smooth_stone_slab".into()
            } else {
                format!("{}_slab", class)
            };
        }
        if let Some(stem) = b.strip_suffix("_wall") {
            return if stem.contains("mossy") {
                "mossy_cobblestone_wall"
            } else {
                "cobblestone_wall"
            }
            .into();
        }
        if b.ends_with("_pressure_plate") {
            return "stone_pressure_plate".into();
        }
        if b.ends_with("_button") {
            return "stone_button".into();
        }
        if b.starts_with("potted_") {
            return "flower_pot".into();
        }
        // --- deepslate / stone-like / copper / misc material families ---
        if let Some(inner) = b.strip_prefix("infested_") {
            return if Self::native_1122(inner).is_some() {
                inner.to_string()
            } else {
                Self::to_1122(inner)
            };
        }
        if let Some(ore) = b.strip_prefix("deepslate_").filter(|r| r.ends_with("_ore")) {
            return if Self::native_1122(ore).is_some() {
                ore.to_string()
            } else {
                Self::to_1122(ore)
            };
        }
        if b.contains("copper") {
            if b.starts_with("raw_") || b.ends_with("_ore") {
                return if b.ends_with("_ore") {
                    "iron_ore"
                } else {
                    "orange_terracotta"
                }
                .into();
            }
            return if b.contains("oxidized") {
                "cyan_terracotta"
            } else if b.contains("weathered") {
                "green_terracotta"
            } else if b.contains("exposed") {
                "terracotta"
            } else {
                "orange_terracotta"
            }
            .into();
        }
        if b.contains("amethyst") {
            return if b.ends_with("_block") || b == "budding_amethyst" {
                "purple_stained_glass"
            } else {
                "purple_stained_glass_pane"
            }
            .into();
        }
        if b.contains("blackstone") {
            return if b.ends_with("_ore") {
                "gold_ore"
            } else {
                "coal_block"
            }
            .into();
        }
        if let Some(coral) = b.strip_prefix("dead_")
            && b.contains("coral")
        {
            return if coral.ends_with("_block") {
                "gray_wool"
            } else {
                "air"
            }
            .into();
        }
        if b.contains("coral") {
            let color = if b.starts_with("tube_") {
                "blue_wool"
            } else if b.starts_with("brain_") {
                "pink_wool"
            } else if b.starts_with("bubble_") {
                "purple_wool"
            } else if b.starts_with("fire_") {
                "red_wool"
            } else {
                "yellow_wool"
            };
            return if b.ends_with("_block") {
                color
            } else {
                "water"
            }
            .into();
        }
        let hit = match b {
            "deepslate" => "stone",
            "chiseled_nether_bricks" | "cracked_nether_bricks" => "nether_bricks",
            "cobbled_deepslate" => "cobblestone",
            "polished_deepslate" => "polished_andesite",
            "deepslate_bricks" | "deepslate_tiles" => "stone_bricks",
            "cracked_deepslate_bricks" | "cracked_deepslate_tiles" => "cracked_stone_bricks",
            "chiseled_deepslate" => "chiseled_stone_bricks",
            "reinforced_deepslate" => "obsidian",
            "tuff" | "basalt" | "polished_basalt" | "smooth_basalt" => "andesite",
            "calcite" => "diorite",
            "dripstone_block" | "rooted_dirt" => "coarse_dirt",
            "quartz_bricks" => "quartz_block",
            "tinted_glass" => "gray_stained_glass",
            "moss_block" => "grass_block",
            "moss_carpet" => "green_carpet",
            "azalea" | "flowering_azalea" => "oak_sapling",
            "azalea_leaves" | "flowering_azalea_leaves" => "oak_leaves",
            "big_dripleaf" => "green_carpet",
            "small_dripleaf" => "fern",
            "cave_vines"
            | "cave_vines_plant"
            | "glow_lichen"
            | "weeping_vines"
            | "weeping_vines_plant"
            | "twisting_vines"
            | "twisting_vines_plant" => "vine",
            "kelp" | "kelp_plant" | "seagrass" | "tall_seagrass" | "bubble_column" => "water",
            "dried_kelp_block" => "green_terracotta",
            "blue_ice" => "packed_ice",
            "powder_snow" => "snow_block",
            "powder_snow_cauldron" | "lava_cauldron" | "composter" => "cauldron",
            "honey_block" => "yellow_stained_glass",
            "honeycomb_block" => "yellow_terracotta",
            "beehive" | "bee_nest" | "target" => "hay_block",
            "conduit" => "sea_lantern",
            "nether_sprouts" => "fern",
            "shroomlight" => "glowstone",
            "barrel" => "chest",
            "smoker" | "blast_furnace" | "campfire" | "soul_campfire" | "stonecutter" => "furnace",
            "cartography_table" | "fletching_table" | "smithing_table" | "loom" | "lectern" => {
                "crafting_table"
            }
            "grindstone" => "anvil",
            "lodestone" => "iron_block",
            "chain" | "iron_chain" => "iron_bars",
            "lightning_rod" => "end_rod",
            "scaffolding" => "oak_fence",
            "bamboo" | "bamboo_sapling" => "sugar_cane",
            "sweet_berry_bush" => "fern",
            "cornflower" => "blue_orchid",
            "lily_of_the_valley" => "white_tulip",
            "wither_rose" => "poppy",
            "pumpkin" => "carved_pumpkin",
            "raw_iron_block" => "iron_block",
            "raw_gold_block" => "gold_block",
            "netherite_block" | "crying_obsidian" | "respawn_anchor" => "obsidian",
            "ancient_debris" => "red_nether_bricks",
            "nether_gold_ore" => "gold_ore",
            "soul_soil" => "soul_sand",
            "soul_fire" => "fire",
            "sculk_sensor" => "coal_block",
            "crimson_fungus" => "red_mushroom",
            "warped_fungus" => "brown_mushroom",
            _ => "air",
        };
        hit.to_string()
    }

    /// Check whether a vanilla block base name is natively valid in `self`.
    pub fn is_valid_vanilla_block(&self, base: &str, v12111_valid: &HashSet<String>) -> bool {
        match self {
            McVersion::V26_3 => v12111_valid.contains(base) || Self::is_26_3_vanilla_block(base),
            McVersion::V1_21_11 => v12111_valid.contains(base),
            // 1.12.2 has its own (much smaller) registry.
            McVersion::V1_12_2 => Self::is_1122_vanilla_block(base),
            _ => {
                // Blocks renamed away from the 1.21.11 registry that still exist in older versions.
                if base == "chain" || (base == "grass" && self.rank() <= McVersion::V1_20_1.rank())
                {
                    return true;
                }
                v12111_valid.contains(base) && self.substitute_vanilla_block(base).is_none()
            }
        }
    }

    /// Adapt biome ID to `self` (`pale_garden` requires >=1.21.4; `dappled_forest` / `sulfur_caves` require 26.x;
    /// `cherry_grove` >=1.20; `deep_dark` / `mangrove_swamp` >=1.19; 1.18 renamed many overworld biomes).
    pub fn adapt_biome<'a>(&self, biome: &'a str) -> &'a str {
        // (applies to targets strictly older than this rank, biome, replacement) newest first; the chain
        // is re-run so `cherry_grove` -> `meadow` -> `plains` on 1.17.1.
        const RENAMES: &[(u8, &str, &str)] = &[
            (7, "dappled_forest", "minecraft:forest"),
            (7, "sulfur_caves", "minecraft:dripstone_caves"),
            (6, "pale_garden", "minecraft:dark_forest"),
            (4, "cherry_grove", "minecraft:meadow"),
            (3, "deep_dark", "minecraft:dripstone_caves"),
            (3, "mangrove_swamp", "minecraft:swamp"),
            (2, "windswept_hills", "minecraft:mountains"),
            (2, "windswept_forest", "minecraft:wooded_mountains"),
            (
                2,
                "windswept_gravelly_hills",
                "minecraft:gravelly_mountains",
            ),
            (2, "windswept_savanna", "minecraft:shattered_savanna"),
            (2, "snowy_plains", "minecraft:snowy_tundra"),
            (2, "old_growth_pine_taiga", "minecraft:giant_tree_taiga"),
            (2, "old_growth_spruce_taiga", "minecraft:giant_spruce_taiga"),
            (2, "old_growth_birch_forest", "minecraft:tall_birch_forest"),
            (2, "sparse_jungle", "minecraft:jungle_edge"),
            (2, "stony_shore", "minecraft:stone_shore"),
            (2, "wooded_badlands", "minecraft:wooded_badlands_plateau"),
            (2, "meadow", "minecraft:plains"),
            (2, "grove", "minecraft:snowy_taiga"),
            (2, "snowy_slopes", "minecraft:snowy_tundra"),
            (2, "jagged_peaks", "minecraft:mountains"),
            (2, "frozen_peaks", "minecraft:mountains"),
            (2, "stony_peaks", "minecraft:mountains"),
        ];
        let rank = self.rank();
        let mut cur: &'a str = biome;
        for (limit, from, to) in RENAMES {
            if rank < *limit && cur.strip_prefix("minecraft:").unwrap_or(cur) == *from {
                cur = *to;
            }
        }
        cur
    }

    /// Detect which of the supported MC versions (`1.12.2` .. `26.3`) match a mod's
    /// declared version range or JAR filename!
    pub fn match_mod_versions(range_hint: &str, filename: &str) -> Vec<String> {
        let mut out = Vec::new();
        let combined = format!("{} {}", range_hint.to_lowercase(), filename.to_lowercase());

        // 1. Check explicit version tokens in range or filename first
        let has_1201 = combined.contains("1.20.1")
            || combined.contains("1.20.x")
            || combined.contains("1.20,");
        let has_12111 = combined.contains("1.21.11");
        let has_1211 = (combined.contains("1.21.1")
            && !combined.contains("1.21.10")
            && !combined.contains("1.21.11"))
            || combined.contains("1.21.x")
            || combined.contains("[1.21,")
            || combined.contains(">=1.21");
        let has_263 = combined.contains("26.3")
            || combined.contains("26.x")
            || combined.contains("[26.")
            || combined.contains(">=26");

        for (tok_a, tok_b, name) in [
            ("1.12.2", "1.12.x", "1.12.2"),
            ("1.17.1", "1.17.x", "1.17.1"),
            ("1.18.1", "1.18.x", "1.18.1"),
            ("1.19.4", "1.19.x", "1.19.4"),
        ] {
            if combined.contains(tok_a) || combined.contains(tok_b) {
                out.push(name.to_string());
            }
        }
        if has_1201 {
            out.push("1.20.1".to_string());
        }
        if has_1211 {
            out.push("1.21.1".to_string());
        }
        if has_12111 {
            out.push("1.21.11".to_string());
        }
        if has_263 {
            out.push("26.3".to_string());
        }

        // 2. Check Maven/SemVer range syntax (e.g. `[1.21,1.22)`, `~1.21.1`, `>=1.20.1 <1.21`)
        if out.is_empty() && !range_hint.trim().is_empty() {
            let rh = range_hint.trim();
            if rh == "*" {
                return vec![
                    "1.20.1".into(),
                    "1.21.1".into(),
                    "1.21.11".into(),
                    "26.3".into(),
                ];
            }
            if rh.contains("1.20") && rh.contains("1.22") {
                return vec!["1.20.1".into(), "1.21.1".into(), "1.21.11".into()];
            }
            if rh.contains("1.21") && (rh.contains("1.22") || rh.starts_with(">=")) {
                out.push("1.21.1".into());
                out.push("1.21.11".into());
                if rh.starts_with(">=") && !rh.contains('<') && !rh.contains("1.22") {
                    out.push("26.3".into());
                }
            } else if rh.contains("1.20") {
                out.push("1.20.1".into());
            } else if rh.contains("26.") {
                out.push("26.3".into());
            }
        }
        out
    }
}

/// Normalize mod loader string ("vanilla" | "fabric" | "neoforge" | "forge")
pub fn normalize_mod_loader(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "neoforge" | "neo" => "neoforge".to_string(),
        "fabric" | "quilt" => "fabric".to_string(),
        "forge" => "forge".to_string(),
        _ => "vanilla".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mc_version_block_substitutions() {
        assert_eq!(McVersion::default(), McVersion::V1_21_11);
        assert_eq!(McVersion::V1_20_1.data_version(), 3465);
        assert_eq!(McVersion::V1_21_1.data_version(), 3955);
        assert_eq!(McVersion::V1_20_1.y_range(), (-64, 319));
        assert_eq!(McVersion::V1_21_11.data_version(), 4671);
        assert_eq!(McVersion::V26_3.data_version(), 5023);
        assert_eq!(McVersion::V26_3.pack_format(), 121);
        assert_eq!(McVersion::V1_20_1.default_litematic_version(), 6);
        assert_eq!(McVersion::V1_21_1.default_litematic_version(), 7);
        assert_eq!(McVersion::V1_21_11.default_litematic_version(), 7);
        assert_eq!(McVersion::V26_3.default_litematic_version(), 7);
        assert_eq!(McVersion::parse("26.3").unwrap(), McVersion::V26_3);
        assert!(McVersion::V26_3.uses_26_world_layout());
        assert!(!McVersion::V1_21_11.uses_26_world_layout());

        // 26.3 keeps all 26.x and 1.21.11 blocks untouched!
        assert_eq!(
            McVersion::V26_3.substitute_vanilla_block("poplar_planks"),
            None
        );
        assert_eq!(
            McVersion::V26_3.substitute_vanilla_block("white_concrete_stairs"),
            None
        );
        assert_eq!(
            McVersion::V26_3.substitute_vanilla_block("golden_dandelion"),
            None
        );
        assert_eq!(
            McVersion::V26_3.substitute_vanilla_block("iron_chain"),
            None
        );

        // 1.21.11 keeps all 1.21.x blocks untouched, downgrades 26.3 blocks!
        assert_eq!(
            McVersion::V1_21_11.substitute_vanilla_block("iron_chain"),
            None
        );
        assert_eq!(
            McVersion::V1_21_11.substitute_vanilla_block("pale_oak_planks"),
            None
        );
        assert_eq!(
            McVersion::V1_21_11.substitute_vanilla_block("tuff_bricks"),
            None
        );
        assert_eq!(
            McVersion::V1_21_11.substitute_vanilla_block("poplar_planks"),
            Some("birch_planks")
        );
        assert_eq!(
            McVersion::V1_21_11.substitute_vanilla_block("poplar_shelf"),
            Some("birch_shelf")
        );
        assert_eq!(
            McVersion::V1_21_11.substitute_vanilla_block("white_concrete_stairs"),
            Some("smooth_quartz_stairs")
        );

        // 1.21.1 recursively downgrades 26.3 -> 1.21.11 -> 1.21.1 (e.g. poplar_shelf -> birch_shelf -> chiseled_bookshelf)!
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("poplar_shelf"),
            Some("chiseled_bookshelf")
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("iron_chain"),
            Some("chain")
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("pale_oak_planks"),
            Some("birch_planks")
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("resin_bricks"),
            Some("bricks")
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("oak_shelf"),
            Some("chiseled_bookshelf")
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("oxidized_copper_lantern"),
            Some("soul_lantern")
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("tuff_bricks"),
            None
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("copper_bulb"),
            None
        );
        assert_eq!(
            McVersion::V1_21_1.substitute_vanilla_block("short_grass"),
            None
        );

        // 1.20.1 downgrades 26.3 + 1.21.4+/1.21.9+ + 1.20.3/1.21 blocks!
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("poplar_shelf"),
            Some("chiseled_bookshelf")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("iron_chain"),
            Some("chain")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("short_grass"),
            Some("grass")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("tuff_bricks"),
            Some("stone_bricks")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("polished_tuff_wall"),
            Some("andesite_wall")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("copper_bulb"),
            Some("ochre_froglight")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("oxidized_copper_bulb"),
            Some("sea_lantern")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("oxidized_copper_door"),
            Some("warped_door")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("pale_oak_stairs"),
            Some("birch_stairs")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("oak_shelf"),
            Some("chiseled_bookshelf")
        );
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("cherry_planks"),
            None
        ); // 1.20.0 native!
    }

    const ALL: [McVersion; 8] = [
        McVersion::V1_12_2,
        McVersion::V1_17_1,
        McVersion::V1_18_1,
        McVersion::V1_19_4,
        McVersion::V1_20_1,
        McVersion::V1_21_1,
        McVersion::V1_21_11,
        McVersion::V26_3,
    ];

    #[test]
    fn test_legacy_versions_parse_strings_and_registry_numbers() {
        let rows = [
            ("1.12.2", McVersion::V1_12_2, 1343, 3, 4, (0, 255), false),
            ("1.17.1", McVersion::V1_17_1, 2730, 7, 5, (0, 255), true),
            ("1.18.1", McVersion::V1_18_1, 2865, 8, 6, (-64, 319), true),
            ("1.19.4", McVersion::V1_19_4, 3337, 12, 6, (-64, 319), true),
            ("1.20.1", McVersion::V1_20_1, 3465, 15, 6, (-64, 319), true),
        ];
        for (s, v, dv, pf, lit, yr, flat) in rows {
            assert_eq!(McVersion::parse(s).unwrap(), v, "{s}");
            assert_eq!(McVersion::parse(&format!("mc{s}")).unwrap(), v);
            assert_eq!(v.as_str(), s);
            assert_eq!(v.data_version(), dv, "{s}");
            assert_eq!(v.pack_format(), pf, "{s}");
            assert_eq!(v.default_litematic_version(), lit, "{s}");
            assert_eq!(v.y_range(), yr, "{s}");
            assert_eq!(v.is_flattened(), flat, "{s}");
            // serde name must round-trip as the version string
            assert_eq!(serde_json::to_string(&v).unwrap(), format!("\"{s}\""));
        }
        // ranks are chronological even though the enum order is not
        let mut ranks: Vec<u8> = ALL.iter().map(|v| v.rank()).collect();
        ranks.sort_unstable();
        assert_eq!(ranks, (0..8).collect::<Vec<u8>>());
        // the 1.20.1-and-older NBT dialect applies to the new targets as well
        for v in [
            McVersion::V1_12_2,
            McVersion::V1_17_1,
            McVersion::V1_18_1,
            McVersion::V1_19_4,
        ] {
            assert!(v.uses_json_text_components() && v.uses_legacy_item_count());
            assert!(v.uses_legacy_banner_patterns() && !v.uses_12111_level_schema());
            assert!(!v.uses_front_back_sign_text());
        }
        assert!(McVersion::V1_20_1.uses_front_back_sign_text());
        assert!(!McVersion::V1_18_1.supports_display_entities());
        assert!(McVersion::V1_19_4.supports_display_entities());
        let err = McVersion::parse("1.8").unwrap_err();
        assert!(
            err.contains("1.12.2 / 1.17.1 / 1.18.1 / 1.19.4 / 1.20.1 / 1.21.1 / 1.21.11 / 26.3")
        );
    }

    #[test]
    fn test_export_refusals() {
        for f in ["litematic", "schem", "world", "datapack", "mod import"] {
            let msg = McVersion::V1_12_2.export_refusal(f).expect(f);
            assert!(msg.contains(".schematic"), "{msg}");
        }
        assert!(McVersion::V1_12_2.export_refusal("schematic").is_none());
        for v in [McVersion::V1_17_1, McVersion::V1_18_1, McVersion::V1_19_4] {
            assert!(v.export_refusal("world").is_some());
            assert!(v.export_refusal("litematic").is_none());
            assert!(v.export_refusal("schem").is_none());
        }
        assert!(McVersion::V1_20_1.export_refusal("world").is_none());
    }

    #[test]
    fn test_substitution_chain_downgrades_in_order() {
        // 1.20 blocks vanish in 1.19.4 and below, 1.19 blocks in 1.18.1 and below
        assert_eq!(
            McVersion::V1_20_1.substitute_vanilla_block("cherry_planks"),
            None
        );
        assert_eq!(
            McVersion::V1_19_4.substitute_vanilla_block("cherry_planks"),
            Some("birch_planks")
        );
        assert_eq!(
            McVersion::V1_19_4.substitute_vanilla_block("oak_hanging_sign"),
            Some("oak_sign")
        );
        assert_eq!(
            McVersion::V1_19_4.substitute_vanilla_block("mangrove_planks"),
            None
        );
        assert_eq!(
            McVersion::V1_18_1.substitute_vanilla_block("mangrove_planks"),
            Some("crimson_planks")
        );
        assert_eq!(
            McVersion::V1_18_1.substitute_vanilla_block("deepslate"),
            None
        );
        assert_eq!(
            McVersion::V1_17_1.substitute_vanilla_block("deepslate"),
            None
        );
        // earlier downgrades are re-run through the later tables (never end on a missing block)
        assert_eq!(
            McVersion::V1_18_1.substitute_vanilla_block("copper_bulb"),
            Some("glowstone")
        ); // copper_bulb -> ochre_froglight (1.19) -> glowstone
        assert_eq!(
            McVersion::V1_19_4.substitute_vanilla_block("copper_bulb"),
            Some("ochre_froglight")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("heavy_core"),
            Some("coal_block")
        ); // heavy_core -> blackstone -> coal_block
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("vault"),
            Some("polished_andesite")
        ); // vault -> polished_deepslate -> polished_andesite
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("poplar_shelf"),
            Some("bookshelf")
        );
    }

    #[test]
    fn test_1122_never_holds_a_block_absent_from_1122() {
        let samples = [
            "deepslate",
            "cobbled_deepslate",
            "deepslate_bricks",
            "deepslate_diamond_ore",
            "blackstone",
            "polished_blackstone_stairs",
            "copper_block",
            "cut_copper_stairs",
            "oxidized_copper",
            "azalea",
            "moss_block",
            "stripped_oak_log",
            "stripped_crimson_stem",
            "spruce_trapdoor",
            "acacia_button",
            "dark_oak_pressure_plate",
            "birch_sign",
            "oak_hanging_sign",
            "smooth_stone",
            "tuff",
            "calcite",
            "dripstone_block",
            "amethyst_block",
            "amethyst_cluster",
            "candle",
            "white_candle",
            "kelp",
            "seagrass",
            "tube_coral_block",
            "dead_brain_coral_fan",
            "cherry_log",
            "bamboo_mosaic_slab",
            "mangrove_leaves",
            "sculk",
            "lantern",
            "chain",
            "andesite_stairs",
            "stone_slab",
            "mud_brick_wall",
            "prismarine_slab",
            "pale_oak_planks",
            "poplar_planks",
            "white_concrete_stairs",
            "light_blue_bed",
            "red_banner",
            "pumpkin",
            "grindstone",
            "bell",
        ];
        for n in samples {
            let r = McVersion::V1_12_2.substitute_vanilla_block(n).unwrap_or(n);
            assert!(
                McVersion::is_1122_vanilla_block(r),
                "{n} -> {r} is not a 1.12.2 block"
            );
            assert_eq!(
                McVersion::V1_12_2.substitute_vanilla_block(r),
                None,
                "{n} -> {r}"
            );
        }
        // unknown things become air, never stone
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("bell"),
            Some("air")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("not_a_block"),
            Some("air")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("deepslate"),
            Some("stone")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("cut_copper_stairs"),
            Some("red_sandstone_stairs")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("candle"),
            Some("torch")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("amethyst_block"),
            Some("purple_stained_glass")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("spruce_trapdoor"),
            Some("oak_trapdoor")
        );
        assert_eq!(
            McVersion::V1_12_2.substitute_vanilla_block("stripped_birch_log"),
            Some("birch_log")
        );
    }

    #[test]
    fn test_biome_adaptation_by_version() {
        assert_eq!(
            McVersion::V1_20_1.adapt_biome("minecraft:cherry_grove"),
            "minecraft:cherry_grove"
        );
        assert_eq!(
            McVersion::V1_21_11.adapt_biome("minecraft:cherry_grove"),
            "minecraft:cherry_grove"
        );
        assert_eq!(
            McVersion::V1_19_4.adapt_biome("minecraft:cherry_grove"),
            "minecraft:meadow"
        );
        assert_eq!(
            McVersion::V1_18_1.adapt_biome("minecraft:mangrove_swamp"),
            "minecraft:swamp"
        );
        assert_eq!(
            McVersion::V1_19_4.adapt_biome("minecraft:mangrove_swamp"),
            "minecraft:mangrove_swamp"
        );
        assert_eq!(
            McVersion::V1_17_1.adapt_biome("minecraft:windswept_hills"),
            "minecraft:mountains"
        );
        assert_eq!(
            McVersion::V1_17_1.adapt_biome("minecraft:cherry_grove"),
            "minecraft:plains"
        );
        assert_eq!(
            McVersion::V1_18_1.adapt_biome("minecraft:windswept_hills"),
            "minecraft:windswept_hills"
        );
        assert_eq!(
            McVersion::V1_21_1.adapt_biome("minecraft:pale_garden"),
            "minecraft:dark_forest"
        );
        assert_eq!(
            McVersion::V26_3.adapt_biome("minecraft:dappled_forest"),
            "minecraft:dappled_forest"
        );
    }
}
