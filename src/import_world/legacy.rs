// ============================================================================
// Legacy MC 1.7–1.12.2 Numeric ID + Meta -> MC 1.21.11 Blockstate Flattening
// (For MCEdit / WorldEdit .schematic files)
// ============================================================================
pub(crate) const DYE_COLORS: [&str; 16] = [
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

pub(crate) fn legacy_stair(base: &str, meta: u8) -> String {
    let facing = match meta & 3 {
        0 => "east",
        1 => "west",
        2 => "south",
        _ => "north",
    };
    let half = if (meta & 4) != 0 { "top" } else { "bottom" };
    format!("minecraft:{}[facing={},half={}]", base, facing, half)
}

pub(crate) fn legacy_door(base: &str, meta: u8) -> String {
    if (meta & 8) != 0 {
        let hinge = if (meta & 1) != 0 { "right" } else { "left" };
        format!(
            "minecraft:{}[half=upper,hinge={},powered={}]",
            base,
            hinge,
            (meta & 2) != 0
        )
    } else {
        let facing = match meta & 3 {
            0 => "east",
            1 => "south",
            2 => "west",
            _ => "north",
        };
        let open = if (meta & 4) != 0 { "true" } else { "false" };
        format!(
            "minecraft:{}[facing={},half=lower,open={}]",
            base, facing, open
        )
    }
}

pub(crate) fn legacy_fence_gate(base: &str, meta: u8) -> String {
    let facing = match meta & 3 {
        0 => "south",
        1 => "west",
        2 => "north",
        _ => "east",
    };
    let open = if (meta & 4) != 0 { "true" } else { "false" };
    let powered = (meta & 8) != 0;
    format!("minecraft:{base}[facing={facing},open={open},powered={powered}]")
}

/// Horizontal facing of chests / furnaces / ladders-like metas (2 north, 3 south, 4 west, 5 east).
fn legacy_facing_h(m: u8) -> &'static str {
    match m {
        3 => "south",
        4 => "west",
        5 => "east",
        _ => "north",
    }
}

/// 6-way facing of dispensers / droppers / pistons / observers (0 down, 1 up, 2 north, 3 south, 4 west, 5 east).
fn legacy_facing6(m: u8) -> &'static str {
    match m & 7 {
        0 => "down",
        1 => "up",
        3 => "south",
        4 => "west",
        5 => "east",
        _ => "north",
    }
}

/// Facing stored as a horizontal index (0 south, 1 west, 2 north, 3 east): repeaters, pumpkins, anvils...
fn legacy_facing4(m: u8) -> &'static str {
    ["south", "west", "north", "east"][(m & 3) as usize]
}

/// Axis bits of bone blocks, hay bales and purpur pillars (0 y, 4 x, 8 z).
fn legacy_axis(m: u8) -> &'static str {
    ["y", "x", "z", "y"][(m >> 2) as usize]
}

/// Levers and buttons: 1-4 on a wall, 5/6 on the floor, 0/7 under a ceiling, +8 powered.
fn legacy_switch(base: &str, m: u8) -> String {
    let (face, facing) = match m & 7 {
        1 => ("wall", "east"),
        2 => ("wall", "west"),
        3 => ("wall", "south"),
        4 => ("wall", "north"),
        6 if base == "lever" => ("floor", "west"),
        5 | 6 => ("floor", "north"),
        0 if base == "lever" => ("ceiling", "west"),
        _ => ("ceiling", "north"),
    };
    let powered = (m & 8) != 0;
    format!("minecraft:{base}[face={face},facing={facing},powered={powered}]")
}

/// `m` = track shape without the powered bit; only plain rails have the curves 6-9.
fn legacy_rail_shape(m: u8) -> &'static str {
    match m {
        1 => "east_west",
        2 => "ascending_east",
        3 => "ascending_west",
        4 => "ascending_north",
        5 => "ascending_south",
        6 => "south_east",
        7 => "south_west",
        8 => "north_west",
        9 => "north_east",
        _ => "north_south",
    }
}

pub(crate) fn legacy_block_to_modern(id: u16, meta: u8) -> String {
    let m = meta & 0x0F;
    let color = DYE_COLORS[m as usize];
    let bit8 = (m & 8) != 0;
    match id {
        0 => "minecraft:air".to_string(),
        1 => match m {
            1 => "minecraft:granite",
            2 => "minecraft:polished_granite",
            3 => "minecraft:diorite",
            4 => "minecraft:polished_diorite",
            5 => "minecraft:andesite",
            6 => "minecraft:polished_andesite",
            _ => "minecraft:stone",
        }
        .to_string(),
        2 => "minecraft:grass_block".to_string(),
        3 => match m {
            1 => "minecraft:coarse_dirt",
            2 => "minecraft:podzol",
            _ => "minecraft:dirt",
        }
        .to_string(),
        4 => "minecraft:cobblestone".to_string(),
        5 => match m {
            1 => "minecraft:spruce_planks",
            2 => "minecraft:birch_planks",
            3 => "minecraft:jungle_planks",
            4 => "minecraft:acacia_planks",
            5 => "minecraft:dark_oak_planks",
            _ => "minecraft:oak_planks",
        }
        .to_string(),
        6 => match m & 7 {
            1 => "minecraft:spruce_sapling",
            2 => "minecraft:birch_sapling",
            3 => "minecraft:jungle_sapling",
            4 => "minecraft:acacia_sapling",
            5 => "minecraft:dark_oak_sapling",
            _ => "minecraft:oak_sapling",
        }
        .to_string(),
        7 => "minecraft:bedrock".to_string(),
        8 | 9 => format!("minecraft:water[level={m}]"),
        10 | 11 => format!("minecraft:lava[level={m}]"),
        12 => if m == 1 {
            "minecraft:red_sand"
        } else {
            "minecraft:sand"
        }
        .to_string(),
        13 => "minecraft:gravel".to_string(),
        14 => "minecraft:gold_ore".to_string(),
        15 => "minecraft:iron_ore".to_string(),
        16 => "minecraft:coal_ore".to_string(),
        17 => {
            let wood = match m & 3 {
                1 => "spruce",
                2 => "birch",
                3 => "jungle",
                _ => "oak",
            };
            match (m >> 2) & 3 {
                1 => format!("minecraft:{}_log[axis=x]", wood),
                2 => format!("minecraft:{}_log[axis=z]", wood),
                3 => format!("minecraft:{}_wood", wood),
                _ => format!("minecraft:{}_log[axis=y]", wood),
            }
        }
        18 => match m & 3 {
            1 => "minecraft:spruce_leaves[persistent=true]",
            2 => "minecraft:birch_leaves[persistent=true]",
            3 => "minecraft:jungle_leaves[persistent=true]",
            _ => "minecraft:oak_leaves[persistent=true]",
        }
        .to_string(),
        19 => if m == 1 {
            "minecraft:wet_sponge"
        } else {
            "minecraft:sponge"
        }
        .to_string(),
        20 => "minecraft:glass".to_string(),
        21 => "minecraft:lapis_ore".to_string(),
        22 => "minecraft:lapis_block".to_string(),
        24 => match m {
            1 => "minecraft:chiseled_sandstone",
            2 => "minecraft:cut_sandstone",
            _ => "minecraft:sandstone",
        }
        .to_string(),
        23 | 158 => format!(
            "minecraft:{}[facing={},triggered={bit8}]",
            if id == 23 { "dispenser" } else { "dropper" },
            legacy_facing6(m)
        ),
        25 => "minecraft:note_block".to_string(),
        27 | 28 | 157 => format!(
            "minecraft:{}[powered={bit8},shape={}]",
            match id {
                27 => "powered_rail",
                28 => "detector_rail",
                _ => "activator_rail",
            },
            legacy_rail_shape(m & 7)
        ),
        29 | 33 => format!(
            "minecraft:{}[extended={bit8},facing={}]",
            if id == 29 { "sticky_piston" } else { "piston" },
            legacy_facing6(m)
        ),
        34 => format!(
            "minecraft:piston_head[facing={},short=false,type={}]",
            legacy_facing6(m),
            if bit8 { "sticky" } else { "normal" }
        ),
        26 => {
            let facing = match m & 3 {
                0 => "south",
                1 => "west",
                2 => "north",
                _ => "east",
            };
            let part = if (m & 8) != 0 { "head" } else { "foot" };
            format!("minecraft:red_bed[facing={},part={}]", facing, part)
        }
        30 => "minecraft:cobweb".to_string(),
        31 => match m {
            0 => "minecraft:dead_bush",
            2 => "minecraft:fern",
            _ => "minecraft:short_grass",
        }
        .to_string(),
        32 => "minecraft:dead_bush".to_string(),
        35 => format!("minecraft:{}_wool", color),
        37 => "minecraft:dandelion".to_string(),
        38 => match m {
            1 => "minecraft:blue_orchid",
            2 => "minecraft:allium",
            3 => "minecraft:azure_bluet",
            4 => "minecraft:red_tulip",
            5 => "minecraft:orange_tulip",
            6 => "minecraft:white_tulip",
            7 => "minecraft:pink_tulip",
            8 => "minecraft:oxeye_daisy",
            _ => "minecraft:poppy",
        }
        .to_string(),
        39 => "minecraft:brown_mushroom".to_string(),
        40 => "minecraft:red_mushroom".to_string(),
        41 => "minecraft:gold_block".to_string(),
        42 => "minecraft:iron_block".to_string(),
        43 if m == 8 => "minecraft:smooth_stone".to_string(),
        43 if m == 9 => "minecraft:smooth_sandstone".to_string(),
        43 if m == 15 => "minecraft:smooth_quartz".to_string(),
        43 | 44 => {
            let base = match m & 7 {
                1 => "sandstone_slab",
                2 => "petrified_oak_slab",
                3 => "cobblestone_slab",
                4 => "brick_slab",
                5 => "stone_brick_slab",
                6 => "nether_brick_slab",
                7 => "quartz_slab",
                _ => "smooth_stone_slab",
            };
            let ty = if id == 43 {
                "double"
            } else if (m & 8) != 0 {
                "top"
            } else {
                "bottom"
            };
            format!("minecraft:{}[type={}]", base, ty)
        }
        45 => "minecraft:bricks".to_string(),
        46 => "minecraft:tnt".to_string(),
        47 => "minecraft:bookshelf".to_string(),
        48 => "minecraft:mossy_cobblestone".to_string(),
        49 => "minecraft:obsidian".to_string(),
        50 => match m {
            1 => "minecraft:wall_torch[facing=east]".to_string(),
            2 => "minecraft:wall_torch[facing=west]".to_string(),
            3 => "minecraft:wall_torch[facing=south]".to_string(),
            4 => "minecraft:wall_torch[facing=north]".to_string(),
            _ => "minecraft:torch".to_string(),
        },
        51 => format!("minecraft:fire[age={m}]"),
        52 => "minecraft:spawner".to_string(),
        53 => legacy_stair("oak_stairs", m),
        54 => format!("minecraft:chest[facing={}]", legacy_facing_h(m)),
        56 => "minecraft:diamond_ore".to_string(),
        57 => "minecraft:diamond_block".to_string(),
        58 => "minecraft:crafting_table".to_string(),
        55 => format!("minecraft:redstone_wire[power={m}]"),
        59 => format!("minecraft:wheat[age={}]", m & 7),
        60 => format!("minecraft:farmland[moisture={}]", m & 7),
        61 | 62 => format!(
            "minecraft:furnace[facing={},lit={}]",
            legacy_facing_h(m),
            id == 62
        ),
        63 => format!("minecraft:oak_sign[rotation={}]", m),
        64 => legacy_door("oak_door", m),
        65 => {
            let facing = match m {
                2 => "north",
                3 => "south",
                4 => "west",
                _ => "east",
            };
            format!("minecraft:ladder[facing={}]", facing)
        }
        66 => format!("minecraft:rail[shape={}]", legacy_rail_shape(m)),
        67 => legacy_stair("cobblestone_stairs", m),
        68 => {
            let facing = match m {
                2 => "north",
                3 => "south",
                4 => "west",
                _ => "east",
            };
            format!("minecraft:oak_wall_sign[facing={}]", facing)
        }
        69 => legacy_switch("lever", m),
        70 => format!("minecraft:stone_pressure_plate[powered={}]", m & 1 != 0),
        71 => legacy_door("iron_door", m),
        72 => format!("minecraft:oak_pressure_plate[powered={}]", m & 1 != 0),
        73 | 74 => format!("minecraft:redstone_ore[lit={}]", id == 74),
        75 | 76 => {
            let lit = id == 76;
            match m {
                1 => format!("minecraft:redstone_wall_torch[facing=east,lit={lit}]"),
                2 => format!("minecraft:redstone_wall_torch[facing=west,lit={lit}]"),
                3 => format!("minecraft:redstone_wall_torch[facing=south,lit={lit}]"),
                4 => format!("minecraft:redstone_wall_torch[facing=north,lit={lit}]"),
                _ => format!("minecraft:redstone_torch[lit={lit}]"),
            }
        }
        77 => legacy_switch("stone_button", m),
        78 => format!("minecraft:snow[layers={}]", (m & 7) + 1),
        79 => "minecraft:ice".to_string(),
        80 => "minecraft:snow_block".to_string(),
        81 => format!("minecraft:cactus[age={m}]"),
        82 => "minecraft:clay".to_string(),
        83 => format!("minecraft:sugar_cane[age={m}]"),
        84 => format!("minecraft:jukebox[has_record={}]", m == 1),
        85 => "minecraft:oak_fence".to_string(),
        86 => format!("minecraft:carved_pumpkin[facing={}]", legacy_facing4(m)),
        87 => "minecraft:netherrack".to_string(),
        88 => "minecraft:soul_sand".to_string(),
        89 => "minecraft:glowstone".to_string(),
        90 => format!(
            "minecraft:nether_portal[axis={}]",
            if m == 2 { "z" } else { "x" }
        ),
        91 => format!("minecraft:jack_o_lantern[facing={}]", legacy_facing4(m)),
        92 => format!("minecraft:cake[bites={}]", m.min(6)),
        93 | 94 => format!(
            "minecraft:repeater[delay={},facing={},locked=false,powered={}]",
            (m >> 2) + 1,
            legacy_facing4(m),
            id == 94
        ),
        95 => format!("minecraft:{}_stained_glass", color),
        96 | 167 => {
            let base = if id == 167 {
                "iron_trapdoor"
            } else {
                "oak_trapdoor"
            };
            let facing = match m & 3 {
                0 => "north",
                1 => "south",
                2 => "west",
                _ => "east",
            };
            let open = if (m & 4) != 0 { "true" } else { "false" };
            let half = if (m & 8) != 0 { "top" } else { "bottom" };
            format!(
                "minecraft:{}[facing={},half={},open={}]",
                base, facing, half, open
            )
        }
        97 => match m {
            1 => "minecraft:infested_cobblestone",
            2 => "minecraft:infested_stone_bricks",
            3 => "minecraft:infested_mossy_stone_bricks",
            4 => "minecraft:infested_cracked_stone_bricks",
            5 => "minecraft:infested_chiseled_stone_bricks",
            _ => "minecraft:infested_stone",
        }
        .to_string(),
        98 => match m {
            1 => "minecraft:mossy_stone_bricks",
            2 => "minecraft:cracked_stone_bricks",
            3 => "minecraft:chiseled_stone_bricks",
            _ => "minecraft:stone_bricks",
        }
        .to_string(),
        99 | 100 => {
            // 1-9 = the cap seen from above, row by row from the north-west; the rest are uniform blocks
            let (row, col) = (m.wrapping_sub(1) / 3, m.wrapping_sub(1) % 3);
            let cap = (1..=9).contains(&m);
            let (all, stem) = (m >= 14, m == 10 || m == 15);
            format!(
                "minecraft:{}[down={},east={},north={},south={},up={},west={}]",
                if stem {
                    "mushroom_stem"
                } else if id == 99 {
                    "brown_mushroom_block"
                } else {
                    "red_mushroom_block"
                },
                all,
                all || stem || (cap && col == 2),
                all || stem || (cap && row == 0),
                all || stem || (cap && row == 2),
                all || cap,
                all || stem || (cap && col == 0),
            )
        }
        101 => "minecraft:iron_bars".to_string(),
        102 => "minecraft:glass_pane".to_string(),
        103 => "minecraft:melon".to_string(),
        104 => format!("minecraft:pumpkin_stem[age={}]", m & 7),
        105 => format!("minecraft:melon_stem[age={}]", m & 7),
        106 => {
            let mut dirs = Vec::new();
            if (m & 1) != 0 {
                dirs.push("south=true");
            }
            if (m & 2) != 0 {
                dirs.push("west=true");
            }
            if (m & 4) != 0 {
                dirs.push("north=true");
            }
            if (m & 8) != 0 {
                dirs.push("east=true");
            }
            if dirs.is_empty() {
                "minecraft:vine[east=false,north=false,south=false,up=true,west=false]".to_string()
            } else {
                format!("minecraft:vine[{}]", dirs.join(","))
            }
        }
        107 => legacy_fence_gate("oak_fence_gate", m),
        108 => legacy_stair("brick_stairs", m),
        109 => legacy_stair("stone_brick_stairs", m),
        110 => "minecraft:mycelium".to_string(),
        111 => "minecraft:lily_pad".to_string(),
        112 => "minecraft:nether_bricks".to_string(),
        113 => "minecraft:nether_brick_fence".to_string(),
        114 => legacy_stair("nether_brick_stairs", m),
        115 => format!("minecraft:nether_wart[age={}]", m & 3),
        116 => "minecraft:enchanting_table".to_string(),
        117 => format!(
            "minecraft:brewing_stand[has_bottle_0={},has_bottle_1={},has_bottle_2={}]",
            m & 1 != 0,
            m & 2 != 0,
            m & 4 != 0
        ),
        118 if m == 0 => "minecraft:cauldron".to_string(),
        118 => format!("minecraft:water_cauldron[level={}]", m.min(3)),
        119 => "minecraft:end_portal".to_string(),
        120 => format!(
            "minecraft:end_portal_frame[eye={},facing={}]",
            m & 4 != 0,
            legacy_facing4(m)
        ),
        121 => "minecraft:end_stone".to_string(),
        122 => "minecraft:dragon_egg".to_string(),
        123 | 124 => format!("minecraft:redstone_lamp[lit={}]", id == 124),
        125 | 126 => {
            let base = match m & 7 {
                1 => "spruce_slab",
                2 => "birch_slab",
                3 => "jungle_slab",
                4 => "acacia_slab",
                5 => "dark_oak_slab",
                _ => "oak_slab",
            };
            let ty = if id == 125 {
                "double"
            } else if (m & 8) != 0 {
                "top"
            } else {
                "bottom"
            };
            format!("minecraft:{}[type={}]", base, ty)
        }
        127 => format!(
            "minecraft:cocoa[age={},facing={}]",
            (m >> 2).min(2),
            legacy_facing4(m)
        ),
        128 => legacy_stair("sandstone_stairs", m),
        129 => "minecraft:emerald_ore".to_string(),
        130 => format!("minecraft:ender_chest[facing={}]", legacy_facing_h(m)),
        131 => format!(
            "minecraft:tripwire_hook[attached={},facing={},powered={bit8}]",
            m & 4 != 0,
            legacy_facing4(m)
        ),
        132 => format!(
            "minecraft:tripwire[attached={},disarmed={bit8},powered={}]",
            m & 4 != 0,
            m & 1 != 0
        ),
        133 => "minecraft:emerald_block".to_string(),
        134 => legacy_stair("spruce_stairs", m),
        135 => legacy_stair("birch_stairs", m),
        136 => legacy_stair("jungle_stairs", m),
        137 | 210 | 211 => format!(
            "minecraft:{}[conditional={bit8},facing={}]",
            match id {
                137 => "command_block",
                210 => "repeating_command_block",
                _ => "chain_command_block",
            },
            legacy_facing6(m)
        ),
        138 => "minecraft:beacon".to_string(),
        139 => if m == 1 {
            "minecraft:mossy_cobblestone_wall"
        } else {
            "minecraft:cobblestone_wall"
        }
        .to_string(),
        140 => "minecraft:flower_pot".to_string(),
        143 => legacy_switch("oak_button", m),
        141 => format!("minecraft:carrots[age={}]", m & 7),
        142 => format!("minecraft:potatoes[age={}]", m & 7),
        // which mob it is, and its rotation on the floor, live in the block entity
        144 => match m & 7 {
            2..=5 => format!(
                "minecraft:skeleton_wall_skull[facing={}]",
                legacy_facing_h(m & 7)
            ),
            _ => "minecraft:skeleton_skull".to_string(),
        },
        145 => format!(
            "minecraft:{}[facing={}]",
            match m >> 2 {
                0 => "anvil",
                1 => "chipped_anvil",
                _ => "damaged_anvil",
            },
            legacy_facing4(m)
        ),
        147 => format!("minecraft:light_weighted_pressure_plate[power={m}]"),
        148 => format!("minecraft:heavy_weighted_pressure_plate[power={m}]"),
        149 | 150 => format!(
            "minecraft:comparator[facing={},mode={},powered={bit8}]",
            legacy_facing4(m),
            if m & 4 != 0 { "subtract" } else { "compare" }
        ),
        151 | 178 => format!(
            "minecraft:daylight_detector[inverted={},power={m}]",
            id == 178
        ),
        146 => format!("minecraft:trapped_chest[facing={}]", legacy_facing_h(m)),
        152 => "minecraft:redstone_block".to_string(),
        153 => "minecraft:nether_quartz_ore".to_string(),
        154 => format!(
            "minecraft:hopper[enabled={},facing={}]",
            !bit8,
            match m & 7 {
                2..=5 => legacy_facing6(m),
                _ => "down",
            }
        ),
        155 => match m {
            1 => "minecraft:chiseled_quartz_block",
            2 => "minecraft:quartz_pillar[axis=y]",
            3 => "minecraft:quartz_pillar[axis=x]",
            4 => "minecraft:quartz_pillar[axis=z]",
            _ => "minecraft:quartz_block",
        }
        .to_string(),
        156 => legacy_stair("quartz_stairs", m),
        159 => format!("minecraft:{}_terracotta", color),
        160 => format!("minecraft:{}_stained_glass_pane", color),
        161 => match m & 3 {
            1 => "minecraft:dark_oak_leaves[persistent=true]",
            _ => "minecraft:acacia_leaves[persistent=true]",
        }
        .to_string(),
        162 => {
            let wood = if (m & 1) == 1 { "dark_oak" } else { "acacia" };
            match (m >> 2) & 3 {
                1 => format!("minecraft:{}_log[axis=x]", wood),
                2 => format!("minecraft:{}_log[axis=z]", wood),
                3 => format!("minecraft:{}_wood", wood),
                _ => format!("minecraft:{}_log[axis=y]", wood),
            }
        }
        163 => legacy_stair("acacia_stairs", m),
        164 => legacy_stair("dark_oak_stairs", m),
        165 => "minecraft:slime_block".to_string(),
        // barrier -> skip visually; piston_extension: a block in motion, it only exists in its block entity
        36 | 166 => "minecraft:air".to_string(),
        168 => match m {
            1 => "minecraft:prismarine_bricks",
            2 => "minecraft:dark_prismarine",
            _ => "minecraft:prismarine",
        }
        .to_string(),
        169 => "minecraft:sea_lantern".to_string(),
        170 => format!("minecraft:hay_block[axis={}]", legacy_axis(m)),
        171 => format!("minecraft:{}_carpet", color),
        172 => "minecraft:terracotta".to_string(),
        173 => "minecraft:coal_block".to_string(),
        174 => "minecraft:packed_ice".to_string(),
        // the upper half does not say which plant it is: same stand-in as Minecraft's own conversion
        175 => match m {
            0 => "minecraft:sunflower[half=lower]",
            1 => "minecraft:lilac[half=lower]",
            2 => "minecraft:tall_grass[half=lower]",
            3 => "minecraft:large_fern[half=lower]",
            4 => "minecraft:rose_bush[half=lower]",
            5..=7 => "minecraft:peony[half=lower]",
            _ => "minecraft:peony[half=upper]",
        }
        .to_string(),
        176 => format!("minecraft:white_banner[rotation={}]", m),
        177 => {
            let facing = match m {
                2 => "north",
                3 => "south",
                4 => "west",
                _ => "east",
            };
            format!("minecraft:white_wall_banner[facing={}]", facing)
        }
        179 => match m {
            1 => "minecraft:chiseled_red_sandstone",
            2 => "minecraft:cut_red_sandstone",
            _ => "minecraft:red_sandstone",
        }
        .to_string(),
        180 => legacy_stair("red_sandstone_stairs", m),
        181 if m == 8 => "minecraft:smooth_red_sandstone".to_string(),
        181 | 182 => {
            let ty = if id == 181 {
                "double"
            } else if (m & 8) != 0 {
                "top"
            } else {
                "bottom"
            };
            format!("minecraft:red_sandstone_slab[type={}]", ty)
        }
        183 => legacy_fence_gate("spruce_fence_gate", m),
        184 => legacy_fence_gate("birch_fence_gate", m),
        185 => legacy_fence_gate("jungle_fence_gate", m),
        186 => legacy_fence_gate("dark_oak_fence_gate", m),
        187 => legacy_fence_gate("acacia_fence_gate", m),
        188 => "minecraft:spruce_fence".to_string(),
        189 => "minecraft:birch_fence".to_string(),
        190 => "minecraft:jungle_fence".to_string(),
        191 => "minecraft:dark_oak_fence".to_string(),
        192 => "minecraft:acacia_fence".to_string(),
        193 => legacy_door("spruce_door", m),
        194 => legacy_door("birch_door", m),
        195 => legacy_door("jungle_door", m),
        196 => legacy_door("acacia_door", m),
        197 => legacy_door("dark_oak_door", m),
        198 => format!("minecraft:end_rod[facing={}]", legacy_facing6(m)),
        199 => "minecraft:chorus_plant".to_string(),
        200 => format!("minecraft:chorus_flower[age={}]", m.min(5)),
        201 => "minecraft:purpur_block".to_string(),
        202 => format!("minecraft:purpur_pillar[axis={}]", legacy_axis(m)),
        203 => legacy_stair("purpur_stairs", m),
        204 | 205 => {
            let ty = if id == 204 {
                "double"
            } else if (m & 8) != 0 {
                "top"
            } else {
                "bottom"
            };
            format!("minecraft:purpur_slab[type={}]", ty)
        }
        206 => "minecraft:end_stone_bricks".to_string(),
        207 => format!("minecraft:beetroots[age={}]", m & 3),
        208 => "minecraft:dirt_path".to_string(),
        209 => "minecraft:end_gateway".to_string(),
        212 => format!("minecraft:frosted_ice[age={}]", m & 3),
        213 => "minecraft:magma_block".to_string(),
        214 => "minecraft:nether_wart_block".to_string(),
        215 => "minecraft:red_nether_bricks".to_string(),
        216 => format!("minecraft:bone_block[axis={}]", legacy_axis(m)),
        217 => "minecraft:air".to_string(), // structure_void
        218 => format!(
            "minecraft:observer[facing={},powered={bit8}]",
            legacy_facing6(m)
        ),
        219..=234 => format!(
            "minecraft:{}_shulker_box[facing={}]",
            DYE_COLORS[(id - 219) as usize],
            legacy_facing6(m)
        ),
        235..=250 => format!(
            "minecraft:{}_glazed_terracotta[facing={}]",
            DYE_COLORS[(id - 235) as usize],
            legacy_facing4(m)
        ),
        251 => format!("minecraft:{}_concrete", color),
        252 => format!("minecraft:{}_concrete_powder", color),
        255 => format!(
            "minecraft:structure_block[mode={}]",
            ["save", "load", "corner", "data"][(m & 3) as usize]
        ),
        _ => "minecraft:stone".to_string(),
    }
}
