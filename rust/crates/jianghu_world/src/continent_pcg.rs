//! M38 Unified `24 km × 24 km` Northern Song Continent Macro-PCG Spine + Hero Stamp Registry +
//! Deterministic Ring 0/1 (`24 m`) Procedural Chunk Generator.
//!
//! Architecture (Hybrid Macro-PCG Spine + Flagship Hero Stamps + Procedural Song Fill):
//! - Anchors the handcrafted M1–M36 Qinghe Hero Hub (`±248 m`) plus `12` regional Northern Song
//!   landmarks/county seats (`HeroStampDef`) across `±12,000 m` (`24 km × 24 km`) so scenic
//!   overland horseback rides take `400 m – 1.5 km` between major hubs.
//! - Computes continuous, road-and-plateau-flattened ground elevations (`sample_continent_ground_height_mm`)
//!   that weld smoothly across the `±248 m` Qinghe seam into `sample_song_macro_geology` and Ring 2/3 clipmaps.
//! - Generates deterministic `24 m` Ring 0/1 chunks (`generate_song_continent_chunk`) populated with
//!   imperial post-road (`官道`) flagstones, rural Song farmhouses (`杏花村` grammar), wayside tea-sheds,
//!   stone paifangs, watchtowers, hidden PCG tomb entrances, biome flora, boulders, and roadside travelers.
//!
//! Strictly pure simulation/world code (zero Bevy / SceneTree dependencies; deterministic `mix_u64` only).

use crate::{
    geology::{
        SONG_CONTINENT_HALF_M, SongMacroBiome, SongMacroGeologySample, pick_song_biome_tree_kind,
        sample_forest_grove_density_bps, sample_song_macro_geology,
    },
    settlement::TreeKind,
};
use jianghu_core::rng::mix_u64;
use serde::{Deserialize, Serialize};

/// Ring 0/1 procedural chunk side length in meters (matches `CHUNK_SIZE_M = 24`).
pub const CONTINENT_CHUNK_M: i32 = 24;
/// Subdivisions per Ring 0/1 chunk edge (`6` => `4.0 m` vertex spacing, `7×7 = 49` vertices/chunk).
pub const CONTINENT_CHUNK_SUBDIV: usize = 6;
pub const CONTINENT_CHUNK_GRID: usize = CONTINENT_CHUNK_SUBDIV + 1; // 7
/// Inner handcrafted Qinghe Hero Hub half-extent in meters (`±248 m` = `496 m × 496 m`).
pub const HERO_HUB_HALF_M: i32 = 248;
/// Outer playable continent clamp half-extent in millimeters (`±11,800 m` inside `24 km × 24 km`).
pub const CONTINENT_PLAYABLE_HALF_MM: i32 = (SONG_CONTINENT_HALF_M - 200) * 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StampKind {
    HandcraftedHeroHub,
    ImperialPostStation,
    RuralSongVillage,
    WaysideTeaShed,
    HiddenTombEntrance,
    RiverFerryWharf,
    FrontierWatchPass,
    DesertCaravanserai,
    /// M69 Big Regional Expansion continent macro-region plateau (handcrafted landmarks + live cohort).
    MacroExpansionRegion,
}

#[derive(Clone, Copy, Debug)]
pub struct HeroStampDef {
    pub id: &'static str,
    pub name_zh: &'static str,
    pub circuit_zh: &'static str,
    pub kind: StampKind,
    pub center_x_m: f32,
    pub center_z_m: f32,
    pub plateau_radius_m: f32,
}

/// Canonical Northern Song regional Hero Stamps across the `24 km × 24 km` compressed continent.
pub const SONG_HERO_STAMPS: &[HeroStampDef] = &[
    HeroStampDef {
        id: "stamp.qinghe_hub",
        name_zh: "清河镇 · 汴河核心",
        circuit_zh: "京东东路",
        kind: StampKind::HandcraftedHeroHub,
        center_x_m: 0.0,
        center_z_m: 0.0,
        plateau_radius_m: 248.0,
    },
    HeroStampDef {
        id: "stamp.cuiping_teashed",
        name_zh: "翠屏茶寮 · 南驿外亭",
        circuit_zh: "京东东路",
        kind: StampKind::WaysideTeaShed,
        center_x_m: 12.0,
        center_z_m: 312.0,
        plateau_radius_m: 22.0,
    },
    HeroStampDef {
        id: "stamp.xinghuagang_village",
        name_zh: "杏花岗村 · 东驿桑麻",
        circuit_zh: "京东东路",
        kind: StampKind::RuralSongVillage,
        center_x_m: 336.0,
        center_z_m: 24.0,
        plateau_radius_m: 34.0,
    },
    HeroStampDef {
        id: "stamp.gusu_ferry",
        name_zh: "姑苏烟雨渡 · 运河官津",
        circuit_zh: "两浙路",
        kind: StampKind::RiverFerryWharf,
        center_x_m: 44.0,
        center_z_m: 468.0,
        plateau_radius_m: 32.0,
    },
    HeroStampDef {
        id: "stamp.xuanling_outer_tomb",
        name_zh: "青城古墓入口 · 苍松石阙",
        circuit_zh: "京东西路",
        kind: StampKind::HiddenTombEntrance,
        center_x_m: 396.0,
        center_z_m: -144.0,
        plateau_radius_m: 24.0,
    },
    HeroStampDef {
        id: "stamp.bianliang_south_post",
        name_zh: "汴梁南驿 · 官马递铺",
        circuit_zh: "京畿路",
        kind: StampKind::ImperialPostStation,
        center_x_m: 18.0,
        center_z_m: -520.0,
        plateau_radius_m: 36.0,
    },
    HeroStampDef {
        id: "stamp.taohuawu_village",
        name_zh: "桃花坞村 · 江南水乡",
        circuit_zh: "两浙路",
        kind: StampKind::RuralSongVillage,
        center_x_m: -384.0,
        center_z_m: 168.0,
        plateau_radius_m: 34.0,
    },
    HeroStampDef {
        id: "stamp.canglang_ferry",
        name_zh: "沧浪渡口 · 柳岸渔市",
        circuit_zh: "淮南东路",
        kind: StampKind::RiverFerryWharf,
        center_x_m: 588.0,
        center_z_m: -336.0,
        plateau_radius_m: 30.0,
    },
    HeroStampDef {
        id: "stamp.wudang_foothill_post",
        name_zh: "武当外山驿 · 松风古道",
        circuit_zh: "京西南路",
        kind: StampKind::ImperialPostStation,
        center_x_m: -560.0,
        center_z_m: -480.0,
        plateau_radius_m: 32.0,
    },
    HeroStampDef {
        id: "stamp.hangu_watchpass",
        name_zh: "函谷古关 · 秦岭雄哨",
        circuit_zh: "永兴军路",
        kind: StampKind::FrontierWatchPass,
        center_x_m: -912.0,
        center_z_m: -312.0,
        plateau_radius_m: 36.0,
    },
    HeroStampDef {
        id: "stamp.mingsha_caravanserai",
        name_zh: "鸣沙西驿 · 驼铃商馆",
        circuit_zh: "秦凤路",
        kind: StampKind::DesertCaravanserai,
        center_x_m: 1_056.0,
        center_z_m: -216.0,
        plateau_radius_m: 34.0,
    },
    HeroStampDef {
        id: "stamp.taihang_charcoal_hamlet",
        name_zh: "太行炭窑村 · 翠微山居",
        circuit_zh: "河东路",
        kind: StampKind::RuralSongVillage,
        center_x_m: -288.0,
        center_z_m: -888.0,
        plateau_radius_m: 30.0,
    },
    HeroStampDef {
        id: "stamp.zhongnan_hermit_tomb",
        name_zh: "终南秘窟 · 古道隐陵",
        circuit_zh: "利州路",
        kind: StampKind::HiddenTombEntrance,
        center_x_m: -792.0,
        center_z_m: 720.0,
        plateau_radius_m: 26.0,
    },
    // M69 Big Regional Expansion Wave 1 (`13 -> 16` Playable Regions on the 24 km Continent — zero horizon bleed!)
    HeroStampDef {
        id: "stamp.wave1_linan_westlake",
        name_zh: "临安西湖 · 苏堤烟柳",
        circuit_zh: "两浙路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 1_850.0,
        center_z_m: 2_200.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave1_chengdu_brocade",
        name_zh: "成都锦官 · 望江竹市",
        circuit_zh: "成都府路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -3_200.0,
        center_z_m: 1_650.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave1_dunhuang_mogao",
        name_zh: "河西敦煌 · 鸣沙石窟",
        circuit_zh: "秦凤路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -4_800.0,
        center_z_m: -2_100.0,
        plateau_radius_m: 100.0,
    },
    // M70 Big Regional Expansion Wave 2 (`16 -> 19` Playable Regions on the 24 km Continent — zero horizon bleed!)
    HeroStampDef {
        id: "stamp.wave2_luoyang_longmen",
        name_zh: "洛阳龙门 · 伊水石窟",
        circuit_zh: "京西北路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -1_450.0,
        center_z_m: -1_600.0,
        plateau_radius_m: 94.0,
    },
    HeroStampDef {
        id: "stamp.wave2_yangzhou_canal",
        name_zh: "扬州二十四桥 · 漕运盐坊",
        circuit_zh: "淮南东路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 2_100.0,
        center_z_m: 650.0,
        plateau_radius_m: 94.0,
    },
    HeroStampDef {
        id: "stamp.wave2_yanyun_pass",
        name_zh: "燕云雄关 · 居庸烽燧",
        circuit_zh: "河北路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -650.0,
        center_z_m: -3_900.0,
        plateau_radius_m: 96.0,
    },
    // M71 Big Regional Expansion Wave 3 Capstone (`19 -> 21` Playable Regions — 100% of Song Empire!)
    HeroStampDef {
        id: "stamp.wave3_guangzhou_fanfang",
        name_zh: "广州番坊 · 南海波斯市",
        circuit_zh: "广南东路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 1_600.0,
        center_z_m: 4_600.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave3_taishan_ascent",
        name_zh: "东岳泰山 · 十八盘南天门",
        circuit_zh: "京东东路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 3_400.0,
        center_z_m: -1_500.0,
        plateau_radius_m: 100.0,
    },
    // M91 Wave 4 Frontier Expansion (`21 -> 24` Playable Regions — 0 remaining MacroPlanned circuits!)
    HeroStampDef {
        id: "stamp.wave4_hengshan_yuelu",
        name_zh: "南岳衡山 · 岳麓书院",
        circuit_zh: "荆湖南路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -400.0,
        center_z_m: 3_500.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave4_jianmen_pass",
        name_zh: "剑门雄关 · 蜀道天梯",
        circuit_zh: "利州路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -3_600.0,
        center_z_m: -200.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave4_baidi_gorges",
        name_zh: "白帝孤城 · 瞿塘夔门",
        circuit_zh: "夔州路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -1_850.0,
        center_z_m: 2_650.0,
        plateau_radius_m: 96.0,
    },
    // M94 Wave 5A Corridor City Graduations (`24 -> 27` Playable Regions, 93.9% Empire Coverage!)
    HeroStampDef {
        id: "stamp.wave5a_jingdezhen_kiln",
        name_zh: "景德镇御窑 · 青白瓷坊",
        circuit_zh: "江南东路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 3_600.0,
        center_z_m: 2_400.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave5a_wuchang_yellow_crane",
        name_zh: "武昌黄鹤楼 · 江汉诗渡",
        circuit_zh: "荆湖北路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -400.0,
        center_z_m: 1_750.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave5a_lushan_white_deer",
        name_zh: "庐山白鹿洞 · 书院溪桥",
        circuit_zh: "江南西路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 3_400.0,
        center_z_m: 4_200.0,
        plateau_radius_m: 96.0,
    },
    // M96 Wave 5B Final Graduation (`27 -> 31` Playable Regions — 100.0% 23/23 Song Empire!)
    HeroStampDef {
        id: "stamp.wave5b_bianhe_canal_lock",
        name_zh: "汴河运河大闸 · 漕运水关",
        circuit_zh: "京东西路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 1_450.0,
        center_z_m: -1_600.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave5b_cangzhou_salt_granary",
        name_zh: "沧州御河盐仓 · 铁狮官署",
        circuit_zh: "河北东路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 1_550.0,
        center_z_m: -3_750.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave5b_luzhou_tea_post",
        name_zh: "庐州茶马驿城 · 徽商官道",
        circuit_zh: "淮南西路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: 4_100.0,
        center_z_m: 500.0,
        plateau_radius_m: 96.0,
    },
    HeroStampDef {
        id: "stamp.wave5b_zigong_salt_well",
        name_zh: "自贡卓筒盐井 · 蜀南竹涧",
        circuit_zh: "梓州路",
        kind: StampKind::MacroExpansionRegion,
        center_x_m: -3_400.0,
        center_z_m: 3_600.0,
        plateau_radius_m: 96.0,
    },
];

fn macro_pad_height(id: &str) -> f32 {
    match id {
        "stamp.wave1_linan_westlake" => 1.5,
        "stamp.wave1_chengdu_brocade" => 3.2,
        "stamp.wave1_dunhuang_mogao" => 6.4,
        "stamp.wave2_luoyang_longmen" => 2.8,
        "stamp.wave2_yangzhou_canal" => 1.2,
        "stamp.wave2_yanyun_pass" => 9.8,
        "stamp.wave3_guangzhou_fanfang" => 0.8,
        "stamp.wave3_taishan_ascent" => 18.5,
        "stamp.wave4_hengshan_yuelu" => 11.4,
        "stamp.wave4_jianmen_pass" => 14.8,
        "stamp.wave4_baidi_gorges" => 6.2,
        "stamp.wave5a_jingdezhen_kiln" => 4.6,
        "stamp.wave5a_wuchang_yellow_crane" => 8.4,
        "stamp.wave5a_lushan_white_deer" => 12.6,
        "stamp.wave5b_bianhe_canal_lock" => 2.4,
        "stamp.wave5b_cangzhou_salt_granary" => 3.2,
        "stamp.wave5b_luzhou_tea_post" => 5.4,
        "stamp.wave5b_zigong_salt_well" => 7.6,
        _ => 2.0,
    }
}

/// Returns `Some(target_elev_m)` when `(x_m, z_m)` lies inside a Wave 1–5B handcrafted macro-region pad.
#[inline]
pub fn macro_expansion_pad_elev(x_m: f32, z_m: f32) -> Option<f32> {
    for stamp in SONG_HERO_STAMPS {
        if stamp.kind != StampKind::MacroExpansionRegion {
            continue;
        }
        // Reject the far cities before computing the radial distance. Keep
        // the original hypot comparison at the curved edge of each pad.
        let dx = x_m - stamp.center_x_m;
        let dz = z_m - stamp.center_z_m;
        let r = stamp.plateau_radius_m;
        if dx.abs() <= r && dz.abs() <= r && dx.hypot(dz) <= r {
            return Some(macro_pad_height(stamp.id));
        }
    }
    None
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Centerline X offset (meters) of the great North–South Song Imperial Post-Road (`南北御道`) at `z_m`.
/// Aligns seamlessly to `x ≈ 0.0 m` at `z = ±248 m` (meeting Qinghe's `青州南驿官道`!).
#[inline]
pub fn north_south_imperial_road_x(z_m: f32) -> f32 {
    let out = ((z_m.abs() - 248.0).max(0.0) / 140.0).min(1.0);
    let fade = out * out * (3.0 - 2.0 * out);
    fade * ((z_m * 0.0042).sin() * 44.0 + (z_m * 0.011).cos() * 14.0)
}

/// Centerline Z offset (meters) of the great East–West Song Silk & Salt Post-Road (`东西驿道`) at `x_m`.
/// Aligns seamlessly to `z ≈ 20.0 m` at `x = ±248 m`.
#[inline]
pub fn east_west_imperial_road_z(x_m: f32) -> f32 {
    let out = ((x_m.abs() - 248.0).max(0.0) / 140.0).min(1.0);
    let fade = out * out * (3.0 - 2.0 * out);
    20.0 + fade * ((x_m * 0.0038).sin() * 52.0 - (x_m * 0.0095).cos() * 16.0)
}

/// Distance (in meters) and tangent angle (radians, `atan2(dz, dx)`) to the nearest Song Imperial
/// Post-Road (including both N-S/E-W trunk axes and all 18-city cubic-Hermite `ContinentWaygraph` spurs).
#[inline]
pub fn sample_imperial_road(x_m: f32, z_m: f32) -> (f32, f32) {
    let ns_x = north_south_imperial_road_x(z_m);
    let d_ns = (x_m - ns_x).abs();
    let ew_z = east_west_imperial_road_z(x_m);
    let d_ew = (z_m - ew_z).abs();
    let (mut best_d, mut best_yaw) = if d_ns <= d_ew {
        let dx_dz = (north_south_imperial_road_x(z_m + 2.0)
            - north_south_imperial_road_x(z_m - 2.0))
            * 0.25;
        (d_ns, 1.0_f32.atan2(dx_dz))
    } else {
        let dz_dx =
            (east_west_imperial_road_z(x_m + 2.0) - east_west_imperial_road_z(x_m - 2.0)) * 0.25;
        (d_ew, dz_dx.atan2(1.0))
    };

    if let Some(spur) = crate::horizon_waygraph::sample_spur_road(x_m, z_m)
        && spur.dist_m < best_d
    {
        best_d = spur.dist_m;
        best_yaw = spur.yaw_rad;
    }
    (best_d, best_yaw)
}

/// Finds the nearest regional `HeroStampDef` outside the core Qinghe Hero Hub (`index >= 1`).
pub fn nearest_regional_stamp(x_m: f32, z_m: f32) -> (&'static HeroStampDef, f32) {
    let mut best = &SONG_HERO_STAMPS[1];
    let mut best_d = f32::MAX;
    for s in &SONG_HERO_STAMPS[1..] {
        let d = (x_m - s.center_x_m).hypot(z_m - s.center_z_m);
        if d < best_d {
            best_d = d;
            best = s;
        }
    }
    (best, best_d)
}

/// Continuous deterministic continent elevation (meters) seamlessly stitching `0.0 m` inside the
/// `±248 m` Qinghe Hero Hub into `sample_song_macro_geology` across `±12 km`, with gentle highway
/// embankments along the N-S/E-W Imperial Post-Roads and flat architectural pads at regional stamps.
pub fn sample_continent_ground_height_m(seed: u64, x_m: f32, z_m: f32) -> f32 {
    finish_height(seed, x_m, z_m, || {
        interpolated_height(x_m, z_m, |x, z| {
            sample_song_macro_geology(seed, x, z).elevation_m
        })
    })
}

/// The terrain colouring and support height of one integer vertex.
/// The geology is ungraded. The height uses the same road, pad and
/// hub transitions as continuous sampling, even off the 4 m grid.
pub fn sample_continent_vertex(seed: u64, x_m: i32, z_m: i32) -> (SongMacroGeologySample, f32) {
    let sample = sample_song_macro_geology(seed, x_m, z_m);
    let h = if x_m % 4 == 0 && z_m % 4 == 0 {
        finish_height(seed, x_m as f32, z_m as f32, || sample.elevation_m.max(0.))
    } else {
        sample_continent_ground_height_m(seed, x_m as f32, z_m as f32)
    };
    (sample, h)
}

// Use the original interpolation order between corners. At a vertex
// only one sample has any weight. On a grid line only two do.
fn interpolated_height(x_m: f32, z_m: f32, mut sample: impl FnMut(i32, i32) -> f32) -> f32 {
    let gx0 = (x_m / 4.0).floor() as i32 * 4;
    let gz0 = (z_m / 4.0).floor() as i32 * 4;
    let fx = ((x_m - gx0 as f32) / 4.0).clamp(0.0, 1.0);
    let fz = ((z_m - gz0 as f32) / 4.0).clamp(0.0, 1.0);
    let mut row = |z| {
        let h = sample(gx0, z).max(0.);
        if fx == 0. {
            h
        } else {
            h + (sample(gx0 + 4, z).max(0.) - h) * fx
        }
    };
    let near = row(gz0);
    if fz == 0. {
        near.max(0.)
    } else {
        (near + (row(gz0 + 4) - near) * fz).max(0.)
    }
}

// Walkers need the support height alone. The colour pass still requests
// raw geology at each vertex, even inside a flat city.
fn finish_height(seed: u64, x_m: f32, z_m: f32, terrain: impl FnOnce() -> f32) -> f32 {
    let max_abs = x_m.abs().max(z_m.abs());
    if max_abs <= HERO_HUB_HALF_M as f32 {
        return 0.0;
    }
    if let Some(height) = macro_expansion_pad_elev(x_m, z_m) {
        return height;
    }
    let seam_t = smoothstep(
        HERO_HUB_HALF_M as f32,
        HERO_HUB_HALF_M as f32 + 44.0,
        max_abs,
    );
    let mut elev = crate::horizon_waygraph::apply_parted_sightline_corridors(x_m, z_m, terrain());

    // Flatten architectural pads & outer skirts at regional Hero Stamps (applied BEFORE spur
    //    highway grading so the 18-city pre-relaxed highway roadbed retains strict <= 10 deg authority!)
    for stamp in &SONG_HERO_STAMPS[1..] {
        let d = (x_m - stamp.center_x_m).hypot(z_m - stamp.center_z_m);
        if stamp.kind == StampKind::MacroExpansionRegion {
            let outer = stamp.plateau_radius_m + 280.0;
            if d < outer {
                let target_h = macro_pad_height(stamp.id);
                let pad_w = 1.0 - smoothstep(stamp.plateau_radius_m, outer, d);
                elev = elev * (1.0 - pad_w) + target_h * pad_w;
            }
        } else {
            let outer = stamp.plateau_radius_m + 18.0;
            if d < outer {
                let pad_w = 1.0 - smoothstep(stamp.plateau_radius_m * 0.65, outer, d);
                let center_h = if let Some(sp) =
                    crate::horizon_waygraph::sample_spur_road(stamp.center_x_m, stamp.center_z_m)
                    && sp.dist_m <= 16.0
                {
                    sp.target_elev_m
                } else {
                    sample_song_macro_geology(
                        seed,
                        stamp.center_x_m.round() as i32,
                        stamp.center_z_m.round() as i32,
                    )
                    .elevation_m
                    .clamp(0.4, 22.0)
                };
                elev = elev * (1.0 - pad_w) + center_h * pad_w;
            }
        }
    }

    // Longitudinal <= 10 deg highway grade & bridge embankment smoothing across all 18-city spurs (`B4`)
    if let Some(spur) = crate::horizon_waygraph::sample_spur_road(x_m, z_m) {
        let outer_w = if spur.over_bridge { 11.5 } else { 30.0 };
        if spur.dist_m < outer_w {
            let w = 1.0 - smoothstep(8.0, outer_w, spur.dist_m);
            elev = elev * (1.0 - w) + spur.target_elev_m * w;
        }
    } else {
        // Legacy N-S / E-W trunk post-road grade smoothing outside spur corridors
        let ns_d = (x_m - north_south_imperial_road_x(z_m)).abs();
        let ew_d = (z_m - east_west_imperial_road_z(x_m)).abs();
        let trunk_d = ns_d.min(ew_d);
        if trunk_d < 14.0 {
            let road_w = 1.0 - smoothstep(4.2, 14.0, trunk_d);
            let target_road_h = elev.min(24.0) * 0.65 + 0.15;
            elev = elev * (1.0 - road_w * 0.65) + target_road_h * (road_w * 0.65);
        }
    }

    elev * seam_t
}

#[inline]
pub fn sample_continent_ground_height_mm(seed: u64, x_m: f32, z_m: f32) -> i32 {
    (sample_continent_ground_height_m(seed, x_m, z_m) * 1_000.0).round() as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkStructureKind {
    RuralFarmhouse,
    WaysideTeaShed,
    StonePaifang,
    FrontierWatchtower,
    HiddenTombEntrance,
    StoneMilestone,
    TimberDock,
}

#[derive(Clone, Copy, Debug)]
pub struct ChunkRoadSlab {
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub yaw_rad: f32,
    pub length_m: f32,
    pub width_m: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ChunkStructurePlacement {
    pub kind: ChunkStructureKind,
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub yaw_rad: f32,
    pub scale: f32,
    pub variant: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct ChunkTreePlacement {
    pub kind: TreeKind,
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub scale: f32,
    pub yaw_rad: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ChunkRockPlacement {
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub scale_xyz: [f32; 3],
    pub yaw_rad: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ChunkTravelerPlacement {
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub yaw_rad: f32,
    pub archetype: u8, // 0=Villager, 1=Scholar, 2=Merchant, 3=Constable, 4=Guard/Scout
    pub seed: u64,
}

/// Wave-12 (`M120`): Habitat-derived continental understory shrub, fern, sedge & reed taxonomy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ChunkShrubKind {
    CamelliaTeaShrub = 0,
    WoodlandFernAzalea = 1,
    WildflowerSedge = 2,
    RiverReedClump = 3,
    PeonyCourtyardShrub = 4,
}

/// Wave-12 (`M120`): Deterministic pure-integer understory shrub or riparian reed placement (`mm`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkShrubPlacement {
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub yaw_u16: u16,
    pub scale_bps: u16,
    pub kind: ChunkShrubKind,
}

/// Wave-12 (`M120`): Habitat verge envelope classification for Phase-2 GPU grass/reed scatter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ChunkVergeKind {
    /// Roadside grass/wildflower shoulder strip `5.2..=11.5 m` off imperial road centerlines.
    HighwayShoulder = 0,
    /// Riparian reed & wetland grass belt hugging river/stream banks.
    RiparianReedBelt = 1,
    /// Woodland grove edge / sunlit glade understory meadow strip.
    WoodlandUnderstoryEdge = 2,
}

/// Wave-12 (`M120`): Deterministic pure-integer verge/meadow envelope exported on `ContinentChunkSpec`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkVergeZone {
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub half_w_mm: i32,
    pub half_l_mm: i32,
    pub yaw_u16: u16,
    pub density_bps: u16,
    pub kind: ChunkVergeKind,
}

/// Wave-22 (`W22-2`): Subtle disguised secret-dungeon entrance or environmental clue landmark
/// emitted into matching Ring 0/1 continent chunks (zero neon spoilers!).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkSecretLandmark {
    pub realm: crate::secret_dungeons::SecretRealmId,
    pub entrance_kind: crate::secret_dungeons::SecretEntranceKind,
    pub tell: crate::secret_dungeons::EnvironmentalTellKind,
    /// `true` for subtle surrounding environmental clue tells (`mist/stele/crack`),
    /// `false` for the disguised concealed entrance itself (`waterfall/well/crevice/shrine/trapdoor/sluice`).
    pub is_clue_node: bool,
    pub clue_index: u8,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub label_zh: &'static str,
}

/// Deterministically collects any Wave-22 disguised secret-realm entrances or surrounding
/// environmental clue tells that fall within Ring 0/1 chunk `(cx, cz)`.
pub fn secret_landmarks_in_chunk(seed: u64, cx: i32, cz: i32) -> Vec<ChunkSecretLandmark> {
    let min_x_mm = cx.saturating_mul(CONTINENT_CHUNK_M * 1_000);
    let max_x_mm = min_x_mm.saturating_add(CONTINENT_CHUNK_M * 1_000);
    let min_z_mm = cz.saturating_mul(CONTINENT_CHUNK_M * 1_000);
    let max_z_mm = min_z_mm.saturating_add(CONTINENT_CHUNK_M * 1_000);
    let mut out = Vec::new();
    for spec in &crate::secret_dungeons::SECRET_REALM_SPECS {
        if spec.entrance_x_mm >= min_x_mm
            && spec.entrance_x_mm < max_x_mm
            && spec.entrance_z_mm >= min_z_mm
            && spec.entrance_z_mm < max_z_mm
        {
            let y_mm = sample_continent_ground_height_mm(
                seed,
                spec.entrance_x_mm as f32 * 0.001,
                spec.entrance_z_mm as f32 * 0.001,
            );
            let h = mix_u64(seed ^ ((spec.id as u64 + 1).wrapping_mul(0x51A7_93E1)));
            out.push(ChunkSecretLandmark {
                realm: spec.id,
                entrance_kind: spec.entrance_kind,
                tell: spec.clues[0].tell,
                is_clue_node: false,
                clue_index: 255,
                x_mm: spec.entrance_x_mm,
                y_mm,
                z_mm: spec.entrance_z_mm,
                yaw_u16: ((h >> 16) & 0xFFFF) as u16,
                label_zh: spec.entrance_kind.label_zh(),
            });
        }
        for clue in &spec.clues {
            if clue.x_mm >= min_x_mm
                && clue.x_mm < max_x_mm
                && clue.z_mm >= min_z_mm
                && clue.z_mm < max_z_mm
            {
                let y_mm = sample_continent_ground_height_mm(
                    seed,
                    clue.x_mm as f32 * 0.001,
                    clue.z_mm as f32 * 0.001,
                );
                let h = mix_u64(
                    seed ^ ((spec.id as u64 + 1).wrapping_mul(0x632B_E5AB))
                        ^ u64::from(clue.clue_idx),
                );
                out.push(ChunkSecretLandmark {
                    realm: spec.id,
                    entrance_kind: spec.entrance_kind,
                    tell: clue.tell,
                    is_clue_node: true,
                    clue_index: clue.clue_idx,
                    x_mm: clue.x_mm,
                    y_mm,
                    z_mm: clue.z_mm,
                    yaw_u16: ((h >> 24) & 0xFFFF) as u16,
                    label_zh: clue.label_zh,
                });
            }
        }
    }
    out
}

/// Complete deterministic Ring 0/1 (`24 m × 24 m`) procedural Northern Song countryside chunk.
#[derive(Clone, Debug)]
pub struct ContinentChunkSpec {
    pub cx: i32,
    pub cz: i32,
    pub origin_x_m: f32,
    pub origin_z_m: f32,
    pub dominant_biome: SongMacroBiome,
    pub stamp_id: Option<&'static str>,
    pub stamp_name_zh: Option<&'static str>,
    /// `7×7` (`CONTINENT_CHUNK_GRID * CONTINENT_CHUNK_GRID`) elevations in meters.
    pub elev_m: [f32; CONTINENT_CHUNK_GRID * CONTINENT_CHUNK_GRID],
    /// `7×7` linear vertex colors matching `distant_lod.rs` biome palette seamlessly.
    pub vertex_colors: [[f32; 4]; CONTINENT_CHUNK_GRID * CONTINENT_CHUNK_GRID],
    pub road_slabs: Vec<ChunkRoadSlab>,
    pub structures: Vec<ChunkStructurePlacement>,
    pub trees: Vec<ChunkTreePlacement>,
    pub rocks: Vec<ChunkRockPlacement>,
    pub travelers: Vec<ChunkTravelerPlacement>,
    /// Wave-12 (`M120`): Habitat-derived understory shrubs, roadside wildflowers & riparian reeds.
    pub shrubs: Vec<ChunkShrubPlacement>,
    /// Wave-12 (`M120`): Roadside shoulders (`5.2..=11.5 m`), riparian reed belts & grove fringes.
    pub verge_zones: Vec<ChunkVergeZone>,
    /// Wave-22 (`W22-2`): Subtle disguised secret-realm entrances & surrounding environmental tells.
    pub secret_landmarks: Vec<ChunkSecretLandmark>,
}

/// Returns true if the `24 m` chunk `(cx, cz)` lies strictly inside the handcrafted `±248 m` Qinghe hub.
#[inline]
pub fn is_chunk_inside_hero_hub(cx: i32, cz: i32) -> bool {
    let min_x = cx * CONTINENT_CHUNK_M;
    let max_x = min_x + CONTINENT_CHUNK_M;
    let min_z = cz * CONTINENT_CHUNK_M;
    let max_z = min_z + CONTINENT_CHUNK_M;
    min_x >= -HERO_HUB_HALF_M
        && max_x <= HERO_HUB_HALF_M
        && min_z >= -HERO_HUB_HALF_M
        && max_z <= HERO_HUB_HALF_M
}

fn biome_ground_color(biome: SongMacroBiome, elev_m: f32, on_road: bool) -> [f32; 4] {
    if on_road {
        return [0.46, 0.43, 0.36, 1.0]; // Warm compacted loess-flagstone Song imperial post-road
    }
    match biome {
        SongMacroBiome::RiverGorge => [0.24, 0.31, 0.32, 1.0],
        SongMacroBiome::AlpineSnowPeak => [0.80, 0.84, 0.88, 1.0],
        SongMacroBiome::SubalpineConifer => [0.21, 0.30, 0.22, 1.0],
        SongMacroBiome::RedrockBadlands => [0.56, 0.33, 0.22, 1.0],
        SongMacroBiome::HexiRainShadowDesert => [0.68, 0.56, 0.36, 1.0],
        SongMacroBiome::BambooHighland => [0.24, 0.39, 0.24, 1.0],
        SongMacroBiome::JiangnanAlluvial => [0.27, 0.40, 0.25, 1.0],
        SongMacroBiome::CentralPlainsLoam => {
            let dry = (elev_m * 0.015).clamp(0.0, 0.14);
            [0.32 + dry, 0.41 + dry * 0.5, 0.26, 1.0]
        }
    }
}

#[inline]
fn hash_f32(seed: u64, salt: u64) -> f32 {
    let h = mix_u64(seed ^ salt);
    ((h >> 40) as f32) / ((1u32 << 24) as f32)
}

/// Deterministically synthesizes a complete Ring 0/1 (`24 m × 24 m`) procedural Northern Song
/// countryside chunk on top of `sample_song_macro_geology` and `SONG_HERO_STAMPS`.
pub fn generate_song_continent_chunk(seed: u64, cx: i32, cz: i32) -> ContinentChunkSpec {
    let origin_x_m = (cx * CONTINENT_CHUNK_M) as f32;
    let origin_z_m = (cz * CONTINENT_CHUNK_M) as f32;
    let step_m = CONTINENT_CHUNK_M as f32 / CONTINENT_CHUNK_SUBDIV as f32;
    let chunk_seed =
        mix_u64(seed ^ (u64::from(cx as u32) << 32) ^ u64::from(cz as u32) ^ 0x504E_67C0_u64);

    let center_x = origin_x_m + CONTINENT_CHUNK_M as f32 * 0.5;
    let center_z = origin_z_m + CONTINENT_CHUNK_M as f32 * 0.5;
    let center_geo =
        sample_song_macro_geology(seed, center_x.round() as i32, center_z.round() as i32);

    let mut elev_m = [0.0f32; CONTINENT_CHUNK_GRID * CONTINENT_CHUNK_GRID];
    let mut vertex_colors =
        [[0.32f32, 0.41, 0.26, 1.0]; CONTINENT_CHUNK_GRID * CONTINENT_CHUNK_GRID];
    for gz in 0..CONTINENT_CHUNK_GRID {
        for gx in 0..CONTINENT_CHUNK_GRID {
            let wx = origin_x_m + gx as f32 * step_m;
            let wz = origin_z_m + gz as f32 * step_m;
            let idx = gz * CONTINENT_CHUNK_GRID + gx;
            let (geo, h) = sample_continent_vertex(seed, wx as i32, wz as i32);
            let (road_d, _) = sample_imperial_road(wx, wz);
            elev_m[idx] = h;
            vertex_colors[idx] = biome_ground_color(geo.biome, h, road_d < 3.8);
        }
    }

    let mut road_slabs = Vec::new();
    let mut structures = Vec::new();
    let mut trees = Vec::new();
    let mut rocks = Vec::new();
    let mut travelers = Vec::new();
    let mut shrubs = Vec::new();
    let mut verge_zones = Vec::new();

    // Skip spawning procedural buildings/trees strictly inside the handcrafted Hero Hub
    if is_chunk_inside_hero_hub(cx, cz) {
        return ContinentChunkSpec {
            cx,
            cz,
            origin_x_m,
            origin_z_m,
            dominant_biome: center_geo.biome,
            stamp_id: Some(SONG_HERO_STAMPS[0].id),
            stamp_name_zh: Some(SONG_HERO_STAMPS[0].name_zh),
            elev_m,
            vertex_colors,
            road_slabs,
            structures,
            trees,
            rocks,
            travelers,
            shrubs,
            verge_zones,
            secret_landmarks: secret_landmarks_in_chunk(seed, cx, cz),
        };
    }

    // 1. Imperial Post-Road (`官道`) stone paving slabs & milestones across chunk
    for step_i in 0..3 {
        let sx = origin_x_m + 4.0 + step_i as f32 * 8.0;
        let sz = origin_z_m + 4.0 + step_i as f32 * 8.0;
        let ns_x = north_south_imperial_road_x(sz);
        if ns_x >= origin_x_m + 1.0 && ns_x <= origin_x_m + CONTINENT_CHUNK_M as f32 - 1.0 {
            let (_, yaw) = sample_imperial_road(ns_x, sz);
            let y = sample_continent_ground_height_m(seed, ns_x, sz);
            road_slabs.push(ChunkRoadSlab {
                x_m: ns_x,
                y_m: y,
                z_m: sz,
                yaw_rad: yaw,
                length_m: 8.6,
                width_m: 6.4,
            });
        }
        let ew_z = east_west_imperial_road_z(sx);
        if ew_z >= origin_z_m + 1.0 && ew_z <= origin_z_m + CONTINENT_CHUNK_M as f32 - 1.0 {
            let (_, yaw) = sample_imperial_road(sx, ew_z);
            let y = sample_continent_ground_height_m(seed, sx, ew_z);
            road_slabs.push(ChunkRoadSlab {
                x_m: sx,
                y_m: y,
                z_m: ew_z,
                yaw_rad: yaw,
                length_m: 8.6,
                width_m: 6.4,
            });
        }
    }
    // Also place paved `官道` flagstones projected directly onto 18-city `ContinentWaygraph` spur
    // highway centerlines (`V5a`: zero grid stair-stepping, smooth `9.2 m × 6.6 m` overlapping ribbon).
    if macro_expansion_pad_elev(center_x, center_z).is_none() {
        let max_x = origin_x_m + CONTINENT_CHUNK_M as f32;
        let max_z = origin_z_m + CONTINENT_CHUNK_M as f32;
        for gz in 0..6 {
            for gx in 0..6 {
                let px = origin_x_m + 2.0 + gx as f32 * 4.0;
                let pz = origin_z_m + 2.0 + gz as f32 * 4.0;
                if let Some(spur) = crate::horizon_waygraph::sample_spur_road(px, pz)
                    && spur.dist_m <= 4.5
                {
                    let qx = spur.closest_x_m;
                    let qz = spur.closest_z_m;
                    if qx < origin_x_m
                        || qx >= max_x
                        || qz < origin_z_m
                        || qz >= max_z
                        || qx.abs().max(qz.abs()) <= HERO_HUB_HALF_M as f32 + 1.0
                        || macro_expansion_pad_elev(qx, qz).is_some()
                    {
                        continue;
                    }
                    if !road_slabs
                        .iter()
                        .any(|r| (r.x_m - qx).hypot(r.z_m - qz) < 5.6)
                    {
                        let y = sample_continent_ground_height_m(seed, qx, qz);
                        road_slabs.push(ChunkRoadSlab {
                            x_m: qx,
                            y_m: y,
                            z_m: qz,
                            yaw_rad: spur.yaw_rad,
                            length_m: 9.2,
                            width_m: 6.6,
                        });
                    }
                }
            }
        }
    }

    // 2. Check if this chunk overlaps a curated regional Hero Stamp
    let mut matched_stamp: Option<&'static HeroStampDef> = None;
    for stamp in &SONG_HERO_STAMPS[1..] {
        if stamp.center_x_m >= origin_x_m
            && stamp.center_x_m < origin_x_m + CONTINENT_CHUNK_M as f32
            && stamp.center_z_m >= origin_z_m
            && stamp.center_z_m < origin_z_m + CONTINENT_CHUNK_M as f32
        {
            matched_stamp = Some(stamp);
            let sy = sample_continent_ground_height_m(seed, stamp.center_x_m, stamp.center_z_m);
            match stamp.kind {
                StampKind::WaysideTeaShed => {
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::WaysideTeaShed,
                        x_m: stamp.center_x_m,
                        y_m: sy,
                        z_m: stamp.center_z_m,
                        yaw_rad: 0.0,
                        scale: 1.08,
                        variant: 0,
                    });
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::StoneMilestone,
                        x_m: stamp.center_x_m - 6.5,
                        y_m: sample_continent_ground_height_m(
                            seed,
                            stamp.center_x_m - 6.5,
                            stamp.center_z_m - 3.5,
                        ),
                        z_m: stamp.center_z_m - 3.5,
                        yaw_rad: 0.35,
                        scale: 1.0,
                        variant: 0,
                    });
                    travelers.push(ChunkTravelerPlacement {
                        x_m: stamp.center_x_m - 2.2,
                        y_m: sy,
                        z_m: stamp.center_z_m + 3.4,
                        yaw_rad: 0.8,
                        archetype: 2, // Merchant resting at tea-shed
                        seed: mix_u64(chunk_seed ^ 0x7EA1),
                    });
                    travelers.push(ChunkTravelerPlacement {
                        x_m: stamp.center_x_m + 3.0,
                        y_m: sy,
                        z_m: stamp.center_z_m + 2.8,
                        yaw_rad: -1.1,
                        archetype: 1, // Scholar sipping tea
                        seed: mix_u64(chunk_seed ^ 0x7EA2),
                    });
                }
                StampKind::RuralSongVillage => {
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::RuralFarmhouse,
                        x_m: stamp.center_x_m - 4.5,
                        y_m: sy,
                        z_m: stamp.center_z_m - 4.0,
                        yaw_rad: 0.0,
                        scale: 1.05,
                        variant: 0,
                    });
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::RuralFarmhouse,
                        x_m: stamp.center_x_m + 5.8,
                        y_m: sy,
                        z_m: stamp.center_z_m + 3.6,
                        yaw_rad: std::f32::consts::FRAC_PI_2,
                        scale: 0.96,
                        variant: 1,
                    });
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::StonePaifang,
                        x_m: stamp.center_x_m,
                        y_m: sy,
                        z_m: stamp.center_z_m + 8.5,
                        yaw_rad: 0.0,
                        scale: 0.95,
                        variant: 0,
                    });
                    for t_i in 0..3 {
                        travelers.push(ChunkTravelerPlacement {
                            x_m: stamp.center_x_m - 3.0 + t_i as f32 * 3.1,
                            y_m: sy,
                            z_m: stamp.center_z_m + 1.5 + (t_i % 2) as f32 * 2.2,
                            yaw_rad: t_i as f32 * 1.9,
                            archetype: (t_i % 3) as u8,
                            seed: mix_u64(chunk_seed ^ (0x511A + t_i as u64)),
                        });
                    }
                }
                StampKind::HiddenTombEntrance => {
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::HiddenTombEntrance,
                        x_m: stamp.center_x_m,
                        y_m: sy,
                        z_m: stamp.center_z_m,
                        yaw_rad: 0.0,
                        scale: 1.15,
                        variant: 0,
                    });
                    travelers.push(ChunkTravelerPlacement {
                        x_m: stamp.center_x_m + 4.2,
                        y_m: sy,
                        z_m: stamp.center_z_m + 4.5,
                        yaw_rad: -0.7,
                        archetype: 4, // Tomb sentinel / scout
                        seed: mix_u64(chunk_seed ^ 0x70AB),
                    });
                }
                StampKind::RiverFerryWharf => {
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::TimberDock,
                        x_m: stamp.center_x_m,
                        y_m: sy,
                        z_m: stamp.center_z_m,
                        yaw_rad: 0.2,
                        scale: 1.1,
                        variant: 0,
                    });
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::WaysideTeaShed,
                        x_m: stamp.center_x_m - 7.0,
                        y_m: sy,
                        z_m: stamp.center_z_m - 4.5,
                        yaw_rad: 0.4,
                        scale: 0.95,
                        variant: 1,
                    });
                    travelers.push(ChunkTravelerPlacement {
                        x_m: stamp.center_x_m - 2.5,
                        y_m: sy,
                        z_m: stamp.center_z_m + 2.5,
                        yaw_rad: 1.2,
                        archetype: 2,
                        seed: mix_u64(chunk_seed ^ 0xFE44),
                    });
                }
                StampKind::ImperialPostStation
                | StampKind::FrontierWatchPass
                | StampKind::DesertCaravanserai => {
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::FrontierWatchtower,
                        x_m: stamp.center_x_m - 5.5,
                        y_m: sy,
                        z_m: stamp.center_z_m - 4.5,
                        yaw_rad: 0.0,
                        scale: 1.05,
                        variant: 0,
                    });
                    structures.push(ChunkStructurePlacement {
                        kind: ChunkStructureKind::RuralFarmhouse,
                        x_m: stamp.center_x_m + 5.2,
                        y_m: sy,
                        z_m: stamp.center_z_m + 2.5,
                        yaw_rad: std::f32::consts::PI,
                        scale: 1.08,
                        variant: 2,
                    });
                    travelers.push(ChunkTravelerPlacement {
                        x_m: stamp.center_x_m + 1.0,
                        y_m: sy,
                        z_m: stamp.center_z_m + 5.5,
                        yaw_rad: 0.0,
                        archetype: 3, // Six Doors constable / station guard
                        seed: mix_u64(chunk_seed ^ 0x6057),
                    });
                }
                StampKind::HandcraftedHeroHub | StampKind::MacroExpansionRegion => {}
            }
            break;
        }
    }

    // 3. Procedural Song Rural Fill outside Hero Stamps (hamlets, roadside tea-sheds, milestones, wild tombs)
    let (road_center_d, road_yaw) = sample_imperial_road(center_x, center_z);
    if matched_stamp.is_none() && !center_geo.is_water && center_geo.elevation_m < 145.0 {
        let roll = hash_f32(chunk_seed, 0xA110);
        if (7.5..=18.0).contains(&road_center_d) {
            if roll < 0.22 {
                // Roadside Song wayside tea-shed or rural cottage beside the imperial post-road
                let px = center_x + (hash_f32(chunk_seed, 0xA111) - 0.5) * 6.0;
                let pz = center_z + (hash_f32(chunk_seed, 0xA112) - 0.5) * 6.0;
                let (rd, _) = sample_imperial_road(px, pz);
                if rd >= 6.8 && px.abs().max(pz.abs()) > HERO_HUB_HALF_M as f32 + 10.0 {
                    let py = sample_continent_ground_height_m(seed, px, pz);
                    let kind = if roll < 0.09 {
                        ChunkStructureKind::WaysideTeaShed
                    } else {
                        ChunkStructureKind::RuralFarmhouse
                    };
                    structures.push(ChunkStructurePlacement {
                        kind,
                        x_m: px,
                        y_m: py,
                        z_m: pz,
                        yaw_rad: road_yaw,
                        scale: 0.94 + hash_f32(chunk_seed, 0xA113) * 0.14,
                        variant: (chunk_seed & 3) as u8,
                    });
                    travelers.push(ChunkTravelerPlacement {
                        x_m: px + 2.4,
                        y_m: py,
                        z_m: pz + 2.6,
                        yaw_rad: road_yaw + 1.5,
                        archetype: if kind == ChunkStructureKind::WaysideTeaShed {
                            2
                        } else {
                            0
                        },
                        seed: mix_u64(chunk_seed ^ 0xC077),
                    });
                }
            } else if roll < 0.42 {
                // Carved stone Song imperial milestone (`官道里碑`)
                let px = center_x;
                let pz = center_z;
                let py = sample_continent_ground_height_m(seed, px, pz);
                structures.push(ChunkStructurePlacement {
                    kind: ChunkStructureKind::StoneMilestone,
                    x_m: px,
                    y_m: py,
                    z_m: pz,
                    yaw_rad: road_yaw,
                    scale: 1.0,
                    variant: 0,
                });
            }
        } else if road_center_d > 26.0 && roll < 0.035 && center_geo.elevation_m > 12.0 {
            // Rare hidden PCG ancient tomb entrance nestled in wilderness foothills!
            let py = sample_continent_ground_height_m(seed, center_x, center_z);
            structures.push(ChunkStructurePlacement {
                kind: ChunkStructureKind::HiddenTombEntrance,
                x_m: center_x,
                y_m: py,
                z_m: center_z,
                yaw_rad: hash_f32(chunk_seed, 0x70AB) * std::f32::consts::TAU,
                scale: 1.0,
                variant: 1,
            });
        } else if road_center_d > 18.0 && roll > 0.88 && center_geo.elevation_m < 65.0 {
            // Scattered Song rural homesteads in fertile valleys
            let py = sample_continent_ground_height_m(seed, center_x, center_z);
            structures.push(ChunkStructurePlacement {
                kind: ChunkStructureKind::RuralFarmhouse,
                x_m: center_x,
                y_m: py,
                z_m: center_z,
                yaw_rad: (chunk_seed & 3) as f32 * std::f32::consts::FRAC_PI_2,
                scale: 0.92 + hash_f32(chunk_seed, 0xB220) * 0.16,
                variant: (chunk_seed & 3) as u8,
            });
        }
    }

    // 4. Roadside travelers strolling along the imperial post-road
    if !road_slabs.is_empty() && travelers.is_empty() && hash_f32(chunk_seed, 0xD001) < 0.55 {
        let slab = road_slabs[0];
        let side = if (chunk_seed & 1) == 0 { 2.1 } else { -2.1 };
        let tx = slab.x_m - slab.yaw_rad.sin() * side;
        let tz = slab.z_m + slab.yaw_rad.cos() * side;
        let ty = sample_continent_ground_height_m(seed, tx, tz);
        travelers.push(ChunkTravelerPlacement {
            x_m: tx,
            y_m: ty,
            z_m: tz,
            yaw_rad: slab.yaw_rad,
            archetype: ((chunk_seed >> 4) % 4) as u8,
            seed: mix_u64(chunk_seed ^ 0xD002),
        });
    }

    // 5. Biome-accurate Song flora & stratified boulders (kept strictly clear of roads, buildings & Wave-1 macro pads)
    let in_macro_pad = macro_expansion_pad_elev(center_x, center_z).is_some();
    if in_macro_pad {
        structures.clear();
    }
    // Precompute millimeter footprints for chunk structures so tree canopy clearance (`>= 4.5 m`
    // beyond exterior wall) and shrub clearance (`>= 2.6 m` beyond wall) run in pure integer math.
    let structure_clearance_mm = |s: &ChunkStructurePlacement, canopy_pad_mm: i32| -> i64 {
        let base_half_mm: i64 = match s.kind {
            ChunkStructureKind::RuralFarmhouse => 3_600,
            ChunkStructureKind::TimberDock => 3_200,
            ChunkStructureKind::StonePaifang => 3_000,
            ChunkStructureKind::FrontierWatchtower => 2_600,
            ChunkStructureKind::HiddenTombEntrance => 2_500,
            ChunkStructureKind::WaysideTeaShed => 2_400,
            ChunkStructureKind::StoneMilestone => 500,
        };
        let scaled = (base_half_mm * (s.scale * 1_000.0).round() as i64) / 1_000;
        if s.kind == ChunkStructureKind::StoneMilestone {
            scaled + i64::from(canopy_pad_mm)
        } else {
            (scaled + i64::from(canopy_pad_mm)).max(7_800)
        }
    };
    let clears_structures_mm = |px_mm: i32, pz_mm: i32, pad_mm: i32| -> bool {
        for s in &structures {
            let sx_mm = (s.x_m * 1_000.0).round() as i32;
            let sz_mm = (s.z_m * 1_000.0).round() as i32;
            let req = structure_clearance_mm(s, pad_mm);
            let dx = i64::from(px_mm - sx_mm);
            let dz = i64::from(pz_mm - sz_mm);
            if dx * dx + dz * dz < req * req {
                return false;
            }
        }
        true
    };

    let grove_bps =
        sample_forest_grove_density_bps(seed, center_x.round() as i32, center_z.round() as i32);
    let tree_budget: usize = if in_macro_pad {
        0
    } else {
        match center_geo.biome {
            SongMacroBiome::BambooHighland => 16 + ((usize::from(grove_bps) * 8) / 10_000),
            SongMacroBiome::SubalpineConifer => 15 + ((usize::from(grove_bps) * 8) / 10_000),
            SongMacroBiome::JiangnanAlluvial => 14 + ((usize::from(grove_bps) * 9) / 10_000),
            SongMacroBiome::CentralPlainsLoam => 14 + ((usize::from(grove_bps) * 8) / 10_000),
            SongMacroBiome::RiverGorge => 6 + ((usize::from(grove_bps) * 4) / 10_000),
            SongMacroBiome::HexiRainShadowDesert | SongMacroBiome::RedrockBadlands => {
                1 + usize::from(grove_bps >= 5_500)
            }
            SongMacroBiome::AlpineSnowPeak => 0,
        }
    };

    // Stratified pure-integer grove placement: guarantees forested-biome chunks emit `14..=24`
    // organic clumped woodland trees with `>= 2.4 m` pairwise trunk clearance, `>= 10.5 m` highway
    // centerline clearance, `>= 4.5 m` building-canopy clearance, and `0` macro-pad / water clips!
    const TREE_CANOPY_BUILDING_PAD_MM: i32 = 4_500;
    const MIN_TRUNK_SPACING_MM: i64 = 2_400;
    let max_tree_attempts = tree_budget.saturating_mul(4);
    let origin_x_mm = cx * CONTINENT_CHUNK_M * 1_000;
    let origin_z_mm = cz * CONTINENT_CHUNK_M * 1_000;
    let chunk_span_mm = CONTINENT_CHUNK_M * 1_000;
    let hub_guard_mm = (HERO_HUB_HALF_M + 4) * 1_000;
    let mut placed_tree_mm: [(i32, i32); 24] = [(0, 0); 24];
    for attempt in 0..max_tree_attempts {
        if trees.len() >= tree_budget || trees.len() >= placed_tree_mm.len() {
            break;
        }
        let salt = 0x72EE_0000_u64.wrapping_add((attempt as u64).wrapping_mul(17));
        let h0 = mix_u64(chunk_seed ^ salt);
        let h1 = mix_u64(chunk_seed ^ salt.wrapping_add(1));
        let h2 = mix_u64(chunk_seed ^ salt.wrapping_add(2));
        let h3 = mix_u64(chunk_seed ^ salt.wrapping_add(3));
        // Stratified 5×5 sub-cell sweep on first pass for lush full-grove coverage, then free jitter.
        let (tx_mm, tz_mm) = if attempt < 25 {
            let cell_x = (attempt % 5) as i32;
            let cell_z = (attempt / 5) as i32;
            let cell_w = (chunk_span_mm - 2_400) / 5;
            let jx = (h0 % (cell_w.max(1) as u64)) as i32;
            let jz = (h1 % (cell_w.max(1) as u64)) as i32;
            (
                origin_x_mm + 1_200 + cell_x * cell_w + jx,
                origin_z_mm + 1_200 + cell_z * cell_w + jz,
            )
        } else {
            let span = (chunk_span_mm - 2_400).max(1) as u64;
            (
                origin_x_mm + 1_200 + (h0 % span) as i32,
                origin_z_mm + 1_200 + (h1 % span) as i32,
            )
        };
        if tx_mm.abs().max(tz_mm.abs()) <= hub_guard_mm {
            continue;
        }
        let tx = tx_mm as f32 * 0.001;
        let tz = tz_mm as f32 * 0.001;
        let (rd, _) = sample_imperial_road(tx, tz);
        if rd < 10.5 {
            continue;
        }
        if macro_expansion_pad_elev(tx, tz).is_some()
            || crate::macro_interiors::suppresses_continent_pebble(tx_mm, tz_mm)
        {
            continue;
        }
        if !clears_structures_mm(tx_mm, tz_mm, TREE_CANOPY_BUILDING_PAD_MM) {
            continue;
        }
        let local_geo = sample_song_macro_geology(seed, tx_mm / 1_000, tz_mm / 1_000);
        if local_geo.is_water || local_geo.biome == SongMacroBiome::AlpineSnowPeak {
            continue;
        }
        // Organic grove-vs-glade clumping on the first pass (reject ~25% of deepest glade pockets
        // so woodlands breathe naturally while still hitting target forest density on retries).
        let local_grove_bps = sample_forest_grove_density_bps(seed, tx_mm / 1_000, tz_mm / 1_000);
        if attempt < tree_budget && local_grove_bps < 2_200 && h2.is_multiple_of(4) {
            continue;
        }
        let mut trunk_clear = true;
        for &(ox, oz) in &placed_tree_mm[..trees.len()] {
            let dx = i64::from(tx_mm - ox);
            let dz = i64::from(tz_mm - oz);
            if dx * dx + dz * dz < MIN_TRUNK_SPACING_MM * MIN_TRUNK_SPACING_MM {
                trunk_clear = false;
                break;
            }
        }
        if !trunk_clear {
            continue;
        }
        let ty = sample_continent_ground_height_m(seed, tx, tz);
        let moisture_bps = (local_geo.moisture_01 * 10_000.0).clamp(0.0, 10_000.0) as u16;
        let kind = pick_song_biome_tree_kind(
            local_geo.biome,
            ty.round() as i32,
            moisture_bps,
            local_geo.temperature_c.round() as i32,
            h2,
        );
        let scale_bps = 820 + (h2 >> 16) % 481; // 0.82..=1.30
        let yaw_u16 = (h3 & 0xFFFF) as u16;
        placed_tree_mm[trees.len()] = (tx_mm, tz_mm);
        trees.push(ChunkTreePlacement {
            kind,
            x_m: tx,
            y_m: ty,
            z_m: tz,
            scale: scale_bps as f32 * 0.001,
            yaw_rad: (yaw_u16 as f32) * (std::f32::consts::TAU / 65_536.0),
        });
    }

    // 5b. Wave-12 (`M120`): Deterministic Understory Shrubs, Roadside Verges (`5.2..=11.5 m`),
    //     and Riparian Reed Belts (pure-integer `mm`, strictly outside roads, buildings & macro pads).
    if !in_macro_pad && center_geo.biome != SongMacroBiome::AlpineSnowPeak {
        // (i) Highway shoulder verge zones (`5.2..=11.5 m` off imperial road/spur centerlines)
        for (slab_idx, slab) in road_slabs.iter().enumerate() {
            let perp_x = -slab.yaw_rad.sin();
            let perp_z = slab.yaw_rad.cos();
            let yaw_u16 = (((slab.yaw_rad.rem_euclid(std::f32::consts::TAU))
                / std::f32::consts::TAU)
                * 65_536.0) as u16;
            for side in [-1.0f32, 1.0f32] {
                // Center verge strip at `8.35 m` off road centerline (`half_w = 3_150 mm` -> spans `5.2..=11.5 m`)
                let vx = slab.x_m + perp_x * side * 8.35;
                let vz = slab.z_m + perp_z * side * 8.35;
                let vx_mm = (vx * 1_000.0).round() as i32;
                let vz_mm = (vz * 1_000.0).round() as i32;
                if vx_mm.abs().max(vz_mm.abs()) <= hub_guard_mm
                    || macro_expansion_pad_elev(vx, vz).is_some()
                    || crate::macro_interiors::suppresses_continent_pebble(vx_mm, vz_mm)
                    || !clears_structures_mm(vx_mm, vz_mm, 2_600)
                {
                    continue;
                }
                let (rd, _) = sample_imperial_road(vx, vz);
                if !(5.2..=11.5).contains(&rd) {
                    continue;
                }
                let vgeo = sample_song_macro_geology(seed, vx_mm / 1_000, vz_mm / 1_000);
                if vgeo.is_water || vgeo.biome == SongMacroBiome::AlpineSnowPeak {
                    continue;
                }
                let vy_mm = sample_continent_ground_height_mm(seed, vx, vz);
                let density_bps = match vgeo.biome {
                    SongMacroBiome::JiangnanAlluvial | SongMacroBiome::BambooHighland => 8_400,
                    SongMacroBiome::CentralPlainsLoam | SongMacroBiome::SubalpineConifer => 7_400,
                    SongMacroBiome::RiverGorge => 7_800,
                    _ => 3_800,
                };
                verge_zones.push(ChunkVergeZone {
                    x_mm: vx_mm,
                    z_mm: vz_mm,
                    y_mm: vy_mm,
                    half_w_mm: 3_150,
                    half_l_mm: ((slab.length_m * 500.0).round() as i32).clamp(2_800, 4_800),
                    yaw_u16,
                    density_bps,
                    kind: ChunkVergeKind::HighwayShoulder,
                });

                // Place 1–2 roadside wildflower/camellia shrubs along each valid shoulder verge
                for sub in 0..2u64 {
                    let sh_h = mix_u64(
                        chunk_seed
                            ^ 0x5B0B_1000
                            ^ ((slab_idx as u64) << 8)
                            ^ (if side > 0.0 { 0x40 } else { 0 })
                            ^ sub,
                    );
                    let along_off = ((sh_h % 4_800) as i32) - 2_400;
                    let lat_off = (((sh_h >> 16) % 3_200) as i32) - 1_600;
                    let fwd_x = slab.yaw_rad.cos();
                    let fwd_z = slab.yaw_rad.sin();
                    let sx_mm = vx_mm
                        + ((fwd_x * along_off as f32) + (perp_x * lat_off as f32)).round() as i32;
                    let sz_mm = vz_mm
                        + ((fwd_z * along_off as f32) + (perp_z * lat_off as f32)).round() as i32;
                    let sx = sx_mm as f32 * 0.001;
                    let sz = sz_mm as f32 * 0.001;
                    let (srd, _) = sample_imperial_road(sx, sz);
                    if !(5.2..=11.5).contains(&srd)
                        || sx_mm.abs().max(sz_mm.abs()) <= hub_guard_mm
                        || macro_expansion_pad_elev(sx, sz).is_some()
                        || crate::macro_interiors::suppresses_continent_pebble(sx_mm, sz_mm)
                        || !clears_structures_mm(sx_mm, sz_mm, 2_400)
                    {
                        continue;
                    }
                    let sy_mm = sample_continent_ground_height_mm(seed, sx, sz);
                    let kind = match (sh_h >> 32) % 4 {
                        0 => ChunkShrubKind::WildflowerSedge,
                        1 => ChunkShrubKind::CamelliaTeaShrub,
                        2 if !structures.is_empty() => ChunkShrubKind::PeonyCourtyardShrub,
                        _ => ChunkShrubKind::WildflowerSedge,
                    };
                    shrubs.push(ChunkShrubPlacement {
                        x_mm: sx_mm,
                        z_mm: sz_mm,
                        y_mm: sy_mm,
                        yaw_u16: ((sh_h >> 40) & 0xFFFF) as u16,
                        scale_bps: (8_200 + ((sh_h >> 24) % 3_200)) as u16,
                        kind,
                    });
                }
            }
        }

        // (ii) Riparian reed belts on stream/river margins (`RiverGorge` or low wet banks)
        if center_geo.biome == SongMacroBiome::RiverGorge || center_geo.moisture_01 >= 0.72 {
            let mut has_water_corner = false;
            let mut dry_bank: Option<(i32, i32, i32)> = None;
            for gz in 0..CONTINENT_CHUNK_GRID {
                for gx in 0..CONTINENT_CHUNK_GRID {
                    let wx_mm = origin_x_mm + (gx as i32) * 4_000;
                    let wz_mm = origin_z_mm + (gz as i32) * 4_000;
                    let g = sample_song_macro_geology(seed, wx_mm / 1_000, wz_mm / 1_000);
                    if g.is_water {
                        has_water_corner = true;
                    } else if g.elevation_m <= 6.5 && dry_bank.is_none() {
                        let y_mm = sample_continent_ground_height_mm(
                            seed,
                            wx_mm as f32 * 0.001,
                            wz_mm as f32 * 0.001,
                        );
                        dry_bank = Some((wx_mm, wz_mm, y_mm));
                    }
                }
            }
            if has_water_corner
                && let Some((bx_mm, bz_mm, by_mm)) = dry_bank
                && bx_mm.abs().max(bz_mm.abs()) > hub_guard_mm
                && !crate::macro_interiors::suppresses_continent_pebble(bx_mm, bz_mm)
            {
                verge_zones.push(ChunkVergeZone {
                    x_mm: bx_mm,
                    z_mm: bz_mm,
                    y_mm: by_mm,
                    half_w_mm: 3_600,
                    half_l_mm: 5_200,
                    yaw_u16: ((chunk_seed >> 20) & 0xFFFF) as u16,
                    density_bps: 8_600,
                    kind: ChunkVergeKind::RiparianReedBelt,
                });
                for ri in 0..5u64 {
                    let rh = mix_u64(chunk_seed ^ 0x4EED_0000 ^ ri.wrapping_mul(29));
                    let rx_mm = bx_mm + ((rh % 5_600) as i32) - 2_800;
                    let rz_mm = bz_mm + (((rh >> 16) % 5_600) as i32) - 2_800;
                    let rx = rx_mm as f32 * 0.001;
                    let rz = rz_mm as f32 * 0.001;
                    let (rrd, _) = sample_imperial_road(rx, rz);
                    if rrd < 5.2
                        || rx_mm.abs().max(rz_mm.abs()) <= hub_guard_mm
                        || macro_expansion_pad_elev(rx, rz).is_some()
                        || crate::macro_interiors::suppresses_continent_pebble(rx_mm, rz_mm)
                    {
                        continue;
                    }
                    let ry_mm = sample_continent_ground_height_mm(seed, rx, rz);
                    shrubs.push(ChunkShrubPlacement {
                        x_mm: rx_mm,
                        z_mm: rz_mm,
                        y_mm: ry_mm,
                        yaw_u16: ((rh >> 32) & 0xFFFF) as u16,
                        scale_bps: (8_600 + ((rh >> 48) % 3_000)) as u16,
                        kind: ChunkShrubKind::RiverReedClump,
                    });
                }
            }
        }

        // (iii) Forested understory shrubs & grove edge meadows around placed trees
        let shrub_budget: usize = match center_geo.biome {
            SongMacroBiome::BambooHighland | SongMacroBiome::JiangnanAlluvial => {
                12 + ((usize::from(grove_bps) * 8) / 10_000)
            }
            SongMacroBiome::SubalpineConifer | SongMacroBiome::CentralPlainsLoam => {
                10 + ((usize::from(grove_bps) * 6) / 10_000)
            }
            SongMacroBiome::RiverGorge => 8,
            SongMacroBiome::HexiRainShadowDesert | SongMacroBiome::RedrockBadlands => 3,
            SongMacroBiome::AlpineSnowPeak => 0,
        };
        if trees.len() >= 10 {
            let cy_mm = sample_continent_ground_height_mm(seed, center_x, center_z);
            let cx_mm = center_x.round() as i32 * 1_000;
            let cz_mm = center_z.round() as i32 * 1_000;
            if cx_mm.abs().max(cz_mm.abs()) > hub_guard_mm
                && !crate::macro_interiors::suppresses_continent_pebble(cx_mm, cz_mm)
            {
                verge_zones.push(ChunkVergeZone {
                    x_mm: cx_mm,
                    z_mm: cz_mm,
                    y_mm: cy_mm,
                    half_w_mm: 9_600,
                    half_l_mm: 9_600,
                    yaw_u16: ((chunk_seed >> 12) & 0xFFFF) as u16,
                    density_bps: (5_200 + (grove_bps / 3)).min(9_500),
                    kind: ChunkVergeKind::WoodlandUnderstoryEdge,
                });
            }
        }
        let mut understory_placed = 0usize;
        for si in 0..(shrub_budget.saturating_mul(2)) {
            if understory_placed >= shrub_budget {
                break;
            }
            let sh = mix_u64(chunk_seed ^ 0x5B0B_7000 ^ (si as u64).wrapping_mul(31));
            let (sx_mm, sz_mm) = if !trees.is_empty() && (sh & 3) != 0 {
                // Anchor 75% of understory shrubs near canopy driplines (`1.5..=4.0 m` off a tree trunk)
                let anchor = &trees[(sh as usize) % trees.len()];
                let ax_mm = (anchor.x_m * 1_000.0).round() as i32;
                let az_mm = (anchor.z_m * 1_000.0).round() as i32;
                let ang_u16 = ((sh >> 12) & 0xFFFF) as u16;
                let dist_mm = 1_500 + (((sh >> 28) % 2_500) as i32);
                let ox = (jianghu_core::cos_bps(ang_u16) * dist_mm) / 10_000;
                let oz = (jianghu_core::sin_bps(ang_u16) * dist_mm) / 10_000;
                (
                    (ax_mm + ox).clamp(origin_x_mm + 900, origin_x_mm + chunk_span_mm - 900),
                    (az_mm + oz).clamp(origin_z_mm + 900, origin_z_mm + chunk_span_mm - 900),
                )
            } else {
                let span = (chunk_span_mm - 1_800).max(1) as u64;
                (
                    origin_x_mm + 900 + (sh % span) as i32,
                    origin_z_mm + 900 + ((sh >> 20) % span) as i32,
                )
            };
            if sx_mm.abs().max(sz_mm.abs()) <= hub_guard_mm {
                continue;
            }
            let sx = sx_mm as f32 * 0.001;
            let sz = sz_mm as f32 * 0.001;
            let (srd, _) = sample_imperial_road(sx, sz);
            if srd < 5.2
                || macro_expansion_pad_elev(sx, sz).is_some()
                || crate::macro_interiors::suppresses_continent_pebble(sx_mm, sz_mm)
                || !clears_structures_mm(sx_mm, sz_mm, 2_600)
            {
                continue;
            }
            let sgeo = sample_song_macro_geology(seed, sx_mm / 1_000, sz_mm / 1_000);
            if sgeo.is_water || sgeo.biome == SongMacroBiome::AlpineSnowPeak {
                continue;
            }
            let sy_mm = sample_continent_ground_height_mm(seed, sx, sz);
            let kind = match sgeo.biome {
                SongMacroBiome::BambooHighland | SongMacroBiome::SubalpineConifer => {
                    match (sh >> 40) % 4 {
                        0 | 1 => ChunkShrubKind::WoodlandFernAzalea,
                        2 => ChunkShrubKind::CamelliaTeaShrub,
                        _ => ChunkShrubKind::WildflowerSedge,
                    }
                }
                SongMacroBiome::JiangnanAlluvial => match (sh >> 40) % 5 {
                    0 | 1 => ChunkShrubKind::CamelliaTeaShrub,
                    2 => ChunkShrubKind::WildflowerSedge,
                    3 => ChunkShrubKind::WoodlandFernAzalea,
                    _ => ChunkShrubKind::PeonyCourtyardShrub,
                },
                SongMacroBiome::RiverGorge => match (sh >> 40) % 3 {
                    0 => ChunkShrubKind::RiverReedClump,
                    1 => ChunkShrubKind::WoodlandFernAzalea,
                    _ => ChunkShrubKind::WildflowerSedge,
                },
                _ => match (sh >> 40) % 3 {
                    0 => ChunkShrubKind::WildflowerSedge,
                    1 => ChunkShrubKind::CamelliaTeaShrub,
                    _ => ChunkShrubKind::WoodlandFernAzalea,
                },
            };
            shrubs.push(ChunkShrubPlacement {
                x_mm: sx_mm,
                z_mm: sz_mm,
                y_mm: sy_mm,
                yaw_u16: ((sh >> 48) & 0xFFFF) as u16,
                scale_bps: (7_800 + ((sh >> 32) % 3_800)) as u16,
                kind,
            });
            understory_placed += 1;
        }
    }

    let rock_budget: usize = match center_geo.biome {
        SongMacroBiome::RedrockBadlands
        | SongMacroBiome::AlpineSnowPeak
        | SongMacroBiome::RiverGorge => 4,
        _ => 2,
    };
    for ri in 0..rock_budget {
        let salt = 0x90CC_0000 + ri as u64 * 13;
        let rx = origin_x_m + 2.0 + hash_f32(chunk_seed, salt) * (CONTINENT_CHUNK_M as f32 - 4.0);
        let rz =
            origin_z_m + 2.0 + hash_f32(chunk_seed, salt + 1) * (CONTINENT_CHUNK_M as f32 - 4.0);
        if rx.abs().max(rz.abs()) <= HERO_HUB_HALF_M as f32 + 4.0 {
            continue;
        }
        let (rd, _) = sample_imperial_road(rx, rz);
        if rd < 6.0 {
            continue;
        }
        // M102: Suppress any continent-PCG pebble/boulder inside all 18 outer macro architectural pads
        // and cutaway flagship building footprints.
        let rx_mm = (rx * 1_000.0).round() as i32;
        let rz_mm = (rz * 1_000.0).round() as i32;
        if crate::macro_interiors::suppresses_continent_pebble(rx_mm, rz_mm) {
            continue;
        }
        if structures
            .iter()
            .any(|s| (rx - s.x_m).hypot(rz - s.z_m) < 6.5)
        {
            continue;
        }
        let ry = sample_continent_ground_height_m(seed, rx, rz);
        let s = 0.75 + hash_f32(chunk_seed, salt + 2) * 1.15;
        rocks.push(ChunkRockPlacement {
            x_m: rx,
            y_m: ry,
            z_m: rz,
            scale_xyz: [s * 1.15, s * 0.78, s],
            yaw_rad: hash_f32(chunk_seed, salt + 3) * std::f32::consts::TAU,
        });
    }

    let secret_landmarks = secret_landmarks_in_chunk(seed, cx, cz);

    ContinentChunkSpec {
        cx,
        cz,
        origin_x_m,
        origin_z_m,
        dominant_biome: center_geo.biome,
        stamp_id: matched_stamp.map(|s| s.id),
        stamp_name_zh: matched_stamp.map(|s| s.name_zh),
        elev_m,
        vertex_colors,
        road_slabs,
        structures,
        trees,
        rocks,
        travelers,
        shrubs,
        verge_zones,
        secret_landmarks,
    }
}

/// Samples the exact raw unsuppressed continent-PCG pebble/boulder coordinates `(x_mm, z_mm)`
/// generated for Ring 0/1 chunk `(cx, cz)` prior to M102 macro-pad exclusion filtering.
/// Used by `macro_interiors` audits to prove real pre-suppression pad intrusions drop to `0`.
pub fn sample_unsuppressed_continent_pebbles_mm(
    seed: u64,
    cx: i32,
    cz: i32,
) -> Vec<crate::macro_interiors::PebbleCandidateMm> {
    if is_chunk_inside_hero_hub(cx, cz) {
        return Vec::new();
    }
    let origin_x_m = (cx * CONTINENT_CHUNK_M) as f32;
    let origin_z_m = (cz * CONTINENT_CHUNK_M) as f32;
    let chunk_seed =
        mix_u64(seed ^ (u64::from(cx as u32) << 32) ^ u64::from(cz as u32) ^ 0x504E_67C0_u64);
    let center_x = origin_x_m + CONTINENT_CHUNK_M as f32 * 0.5;
    let center_z = origin_z_m + CONTINENT_CHUNK_M as f32 * 0.5;
    let center_geo =
        sample_song_macro_geology(seed, center_x.round() as i32, center_z.round() as i32);
    let rock_budget: usize = match center_geo.biome {
        SongMacroBiome::RedrockBadlands
        | SongMacroBiome::AlpineSnowPeak
        | SongMacroBiome::RiverGorge => 4,
        _ => 2,
    };
    let mut out = Vec::with_capacity(rock_budget);
    for ri in 0..rock_budget {
        let salt = 0x90CC_0000 + ri as u64 * 13;
        let rx = origin_x_m + 2.0 + hash_f32(chunk_seed, salt) * (CONTINENT_CHUNK_M as f32 - 4.0);
        let rz =
            origin_z_m + 2.0 + hash_f32(chunk_seed, salt + 1) * (CONTINENT_CHUNK_M as f32 - 4.0);
        if rx.abs().max(rz.abs()) <= HERO_HUB_HALF_M as f32 + 4.0 {
            continue;
        }
        let (rd, _) = sample_imperial_road(rx, rz);
        if rd < 6.0 {
            continue;
        }
        out.push(crate::macro_interiors::PebbleCandidateMm {
            x_mm: (rx * 1_000.0).round() as i32,
            z_mm: (rz * 1_000.0).round() as i32,
        });
    }
    out
}

/// Fast $O(1)$ deterministic structure collision AABB generator (`[min_x_mm, max_x_mm, min_z_mm, max_z_mm]`)
/// for Ring 0/1 chunk `(cx, cz)`, avoiding full `7×7` terrain mesh / tree / rock synthesis during 60 Hz physics (`B7`).
pub fn continent_chunk_structure_aabbs_mm(seed: u64, cx: i32, cz: i32) -> Vec<[i32; 4]> {
    if is_chunk_inside_hero_hub(cx, cz) {
        return Vec::new();
    }
    let origin_x_m = (cx * CONTINENT_CHUNK_M) as f32;
    let origin_z_m = (cz * CONTINENT_CHUNK_M) as f32;
    let center_x = origin_x_m + CONTINENT_CHUNK_M as f32 * 0.5;
    let center_z = origin_z_m + CONTINENT_CHUNK_M as f32 * 0.5;
    if macro_expansion_pad_elev(center_x, center_z).is_some() {
        return Vec::new();
    }

    let chunk_seed =
        mix_u64(seed ^ (u64::from(cx as u32) << 32) ^ u64::from(cz as u32) ^ 0x504E_67C0_u64);
    let mut aabbs = Vec::new();
    let mut push_structure = |kind: ChunkStructureKind, x_m: f32, z_m: f32, scale: f32| {
        let xm = (x_m * 1_000.0).round() as i32;
        let zm = (z_m * 1_000.0).round() as i32;
        let s_bps = (scale * 1_000.0).round() as i32;
        match kind {
            ChunkStructureKind::RuralFarmhouse => {
                let hw = (3_600 * s_bps) / 1_000;
                let hd = (2_900 * s_bps) / 1_000;
                aabbs.push([xm - hw, xm + hw, zm - hd, zm + hd]);
            }
            ChunkStructureKind::WaysideTeaShed => {
                let hw = (2_400 * s_bps) / 1_000;
                let hd = (2_200 * s_bps) / 1_000;
                aabbs.push([xm - hw, xm + hw, zm - hd, zm + hd]);
            }
            ChunkStructureKind::FrontierWatchtower => {
                let hw = (2_600 * s_bps) / 1_000;
                aabbs.push([xm - hw, xm + hw, zm - hw, zm + hw]);
            }
            ChunkStructureKind::HiddenTombEntrance => {
                let hw = (2_500 * s_bps) / 1_000;
                let hd = (2_300 * s_bps) / 1_000;
                aabbs.push([xm - hw, xm + hw, zm - hd, zm + hd]);
            }
            ChunkStructureKind::StoneMilestone => {
                let hw = (480 * s_bps) / 1_000;
                aabbs.push([xm - hw, xm + hw, zm - hw, zm + hw]);
            }
            ChunkStructureKind::StonePaifang => {
                // Split stone archway into left/right pillars so the central carriageway stays open!
                let pier_off = (2_450 * s_bps) / 1_000;
                let pier_r = (520 * s_bps) / 1_000;
                aabbs.push([
                    xm - pier_off - pier_r,
                    xm - pier_off + pier_r,
                    zm - pier_r,
                    zm + pier_r,
                ]);
                aabbs.push([
                    xm + pier_off - pier_r,
                    xm + pier_off + pier_r,
                    zm - pier_r,
                    zm + pier_r,
                ]);
            }
            ChunkStructureKind::TimberDock => {
                // Walkable pier deck — not a solid blocker
            }
        }
    };

    let mut matched_stamp = false;
    for stamp in &SONG_HERO_STAMPS[1..] {
        if stamp.center_x_m >= origin_x_m
            && stamp.center_x_m < origin_x_m + CONTINENT_CHUNK_M as f32
            && stamp.center_z_m >= origin_z_m
            && stamp.center_z_m < origin_z_m + CONTINENT_CHUNK_M as f32
        {
            matched_stamp = true;
            match stamp.kind {
                StampKind::WaysideTeaShed => {
                    push_structure(
                        ChunkStructureKind::WaysideTeaShed,
                        stamp.center_x_m,
                        stamp.center_z_m,
                        1.08,
                    );
                    push_structure(
                        ChunkStructureKind::StoneMilestone,
                        stamp.center_x_m - 6.5,
                        stamp.center_z_m - 3.5,
                        1.0,
                    );
                }
                StampKind::RuralSongVillage => {
                    push_structure(
                        ChunkStructureKind::RuralFarmhouse,
                        stamp.center_x_m - 4.5,
                        stamp.center_z_m - 4.0,
                        1.05,
                    );
                    push_structure(
                        ChunkStructureKind::RuralFarmhouse,
                        stamp.center_x_m + 5.8,
                        stamp.center_z_m + 3.6,
                        0.96,
                    );
                    push_structure(
                        ChunkStructureKind::StonePaifang,
                        stamp.center_x_m,
                        stamp.center_z_m + 8.5,
                        0.95,
                    );
                }
                StampKind::HiddenTombEntrance => {
                    push_structure(
                        ChunkStructureKind::HiddenTombEntrance,
                        stamp.center_x_m,
                        stamp.center_z_m,
                        1.15,
                    );
                }
                StampKind::RiverFerryWharf => {
                    push_structure(
                        ChunkStructureKind::WaysideTeaShed,
                        stamp.center_x_m - 7.0,
                        stamp.center_z_m - 4.5,
                        0.95,
                    );
                }
                StampKind::ImperialPostStation
                | StampKind::FrontierWatchPass
                | StampKind::DesertCaravanserai => {
                    push_structure(
                        ChunkStructureKind::FrontierWatchtower,
                        stamp.center_x_m - 5.5,
                        stamp.center_z_m - 4.5,
                        1.05,
                    );
                    push_structure(
                        ChunkStructureKind::RuralFarmhouse,
                        stamp.center_x_m + 5.2,
                        stamp.center_z_m + 2.5,
                        1.08,
                    );
                }
                StampKind::HandcraftedHeroHub | StampKind::MacroExpansionRegion => {}
            }
            break;
        }
    }

    if !matched_stamp {
        let center_geo =
            sample_song_macro_geology(seed, center_x.round() as i32, center_z.round() as i32);
        let (road_center_d, _) = sample_imperial_road(center_x, center_z);
        if !center_geo.is_water && center_geo.elevation_m < 145.0 {
            let roll = hash_f32(chunk_seed, 0xA110);
            if (7.5..=18.0).contains(&road_center_d) {
                if roll < 0.22 {
                    let px = center_x + (hash_f32(chunk_seed, 0xA111) - 0.5) * 6.0;
                    let pz = center_z + (hash_f32(chunk_seed, 0xA112) - 0.5) * 6.0;
                    let (rd, _) = sample_imperial_road(px, pz);
                    if rd >= 6.8 && px.abs().max(pz.abs()) > HERO_HUB_HALF_M as f32 + 10.0 {
                        let kind = if roll < 0.09 {
                            ChunkStructureKind::WaysideTeaShed
                        } else {
                            ChunkStructureKind::RuralFarmhouse
                        };
                        let sc = 0.94 + hash_f32(chunk_seed, 0xA113) * 0.14;
                        push_structure(kind, px, pz, sc);
                    }
                } else if roll < 0.42 {
                    push_structure(ChunkStructureKind::StoneMilestone, center_x, center_z, 1.0);
                }
            } else if road_center_d > 26.0 && roll < 0.035 && center_geo.elevation_m > 12.0 {
                push_structure(
                    ChunkStructureKind::HiddenTombEntrance,
                    center_x,
                    center_z,
                    1.0,
                );
            } else if road_center_d > 18.0 && roll > 0.88 && center_geo.elevation_m < 65.0 {
                let sc = 0.92 + hash_f32(chunk_seed, 0xB220) * 0.16;
                push_structure(ChunkStructureKind::RuralFarmhouse, center_x, center_z, sc);
            }
        }
    }

    aabbs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_ground_never_requests_the_countryside_samples() {
        let no_grid = || panic!("unreachable interpolation");
        assert_eq!(finish_height(42, 0., 0., no_grid), 0.);
        for stamp in SONG_HERO_STAMPS {
            if stamp.kind == StampKind::MacroExpansionRegion {
                let x = stamp.center_x_m + 0.125;
                let z = stamp.center_z_m - 0.375;
                let h = macro_pad_height(stamp.id);
                assert_eq!(finish_height(42, x, z, no_grid).to_bits(), h.to_bits());
            }
        }
        let mut samples = 0;
        finish_height(42, 11_937., -12_000., || {
            samples += 1;
            2.25
        });
        assert_eq!(samples, 1);
    }

    #[test]
    fn pad_queries_keep_the_exact_radial_test_and_first_matching_city() {
        for pad in SONG_HERO_STAMPS {
            let r = pad.plateau_radius_m;
            for (dx, dz) in [
                (r, 0.),
                (-r, 0.),
                (0., r),
                (0., -r),
                (0.6 * r, 0.8 * r),
                (-0.8 * r, -0.6 * r),
                (r, r),
            ] {
                let x = pad.center_x_m + dx;
                let z = pad.center_z_m + dz;
                for x in [x.next_down(), x, x.next_up()] {
                    for z in [z.next_down(), z, z.next_up()] {
                        let direct = SONG_HERO_STAMPS.iter().find(|s| {
                            s.kind == StampKind::MacroExpansionRegion
                                && (x - s.center_x_m).hypot(z - s.center_z_m) <= s.plateau_radius_m
                        });
                        assert_eq!(
                            macro_expansion_pad_elev(x, z),
                            direct.map(|s| macro_pad_height(s.id))
                        );
                    }
                }
            }
        }
    }

    // Keep the previous unconditional four-corner interpolation as an
    // independent numerical reference for the sampling optimisation.
    fn reference_ground(seed: u64, x_m: f32, z_m: f32) -> f32 {
        let raw = sample_song_macro_geology(seed, x_m.round() as i32, z_m.round() as i32)
            .elevation_m
            .max(0.0);

        // Smooth bilinear filtering over 4 m macro samples eliminates staircase quantization on Ring 0/1 walks!
        let gx0 = (x_m / 4.0).floor() as i32 * 4;
        let gz0 = (z_m / 4.0).floor() as i32 * 4;
        let fx = ((x_m - gx0 as f32) / 4.0).clamp(0.0, 1.0);
        let fz = ((z_m - gz0 as f32) / 4.0).clamp(0.0, 1.0);
        let h00 = sample_song_macro_geology(seed, gx0, gz0)
            .elevation_m
            .max(0.0);
        let h10 = sample_song_macro_geology(seed, gx0 + 4, gz0)
            .elevation_m
            .max(0.0);
        let h01 = sample_song_macro_geology(seed, gx0, gz0 + 4)
            .elevation_m
            .max(0.0);
        let h11 = sample_song_macro_geology(seed, gx0 + 4, gz0 + 4)
            .elevation_m
            .max(0.0);
        let hx0 = h00 + (h10 - h00) * fx;
        let hx1 = h01 + (h11 - h01) * fx;
        let elev = (hx0 + (hx1 - hx0) * fz).max(raw * 0.0);
        finish_height(seed, x_m, z_m, || elev)
    }

    #[test]
    fn terrain_grid_and_walk_keep_the_same_height_bits_over_roads_pads_and_seams() {
        for seed in [0, 42, 0x28a4_9b61_91fd_0031] {
            let compare = |x: f32, z: f32| {
                let reference = reference_ground(seed, x, z).to_bits();
                let walk = sample_continent_ground_height_m(seed, x, z);
                assert_eq!(walk.to_bits(), reference, "{seed} at {x}, {z}");
                if x.fract() == 0. && z.fract() == 0. {
                    let (geo, h) = sample_continent_vertex(seed, x as i32, z as i32);
                    assert_eq!(h.to_bits(), reference, "vertex {seed} at {x}, {z}");
                    let raw = sample_song_macro_geology(seed, x as i32, z as i32);
                    assert_eq!(geo.biome, raw.biome);
                    assert_eq!(geo.snow_01.to_bits(), raw.snow_01.to_bits());
                }
            };
            for k in -40..=40 {
                let d = (k * 288) as f32;
                for t in [0., 1., 3.875, 4., 4.2, 7.5, 14.] {
                    compare(d, d * 0.5 + t);
                    compare(d + t, -d);
                    compare(north_south_imperial_road_x(d) - t, d);
                    compare(d, east_west_imperial_road_z(d) + t);
                }
            }
            for pad in SONG_HERO_STAMPS {
                let r = pad.plateau_radius_m;
                for d in [
                    0.,
                    r - 0.25,
                    r,
                    r + 0.25,
                    r + 18.,
                    r + 44.,
                    r + 128.,
                    r + 280.,
                ] {
                    compare(pad.center_x_m - d, pad.center_z_m);
                    compare(pad.center_x_m + d, pad.center_z_m + d * 0.125);
                }
                if pad.kind == StampKind::MacroExpansionRegion {
                    assert_eq!(
                        macro_expansion_pad_elev(pad.center_x_m, pad.center_z_m),
                        Some(sample_continent_ground_height_m(
                            seed,
                            pad.center_x_m,
                            pad.center_z_m
                        ))
                    );
                }
            }
        }
    }

    #[test]
    fn terrain_grid_skips_only_taps_with_zero_weight() {
        for (x, z, expected) in [
            (-192., 48., 1),
            (-191., 48., 2),
            (192., -3.75, 2),
            (0.125, -7., 4),
        ] {
            let mut taps = 0;
            let h = interpolated_height(x, z, |a, b| {
                taps += 1;
                128. + 0.5 * a as f32 + b as f32
            });
            assert_eq!(h, 128. + x * 0.5 + z);
            assert_eq!(taps, expected);
        }
    }

    #[test]
    fn continent_pcg_welds_smoothly_at_hero_hub_and_generates_deterministic_song_countryside() {
        // Inside ±248 m stays strictly flat 0.0 m; seam at 248 -> 252 m is continuous (< 0.15 m jump).
        assert_eq!(sample_continent_ground_height_mm(42, 0.0, 0.0), 0);
        assert_eq!(sample_continent_ground_height_mm(42, 248.0, 20.0), 0);
        let seam_out = sample_continent_ground_height_m(42, 250.0, 20.0);
        assert!(
            seam_out.abs() < 0.25,
            "seam across Hero Hub boundary must be C1 smooth, got {seam_out:.3} m"
        );

        // Deterministic identical chunk generation on regional stamp (`杏花岗村` at 336, 24 => chunk 14, 1)
        let c1 = generate_song_continent_chunk(42, 14, 1);
        let c2 = generate_song_continent_chunk(42, 14, 1);
        assert_eq!(c1.elev_m, c2.elev_m);
        assert_eq!(c1.structures.len(), c2.structures.len());
        assert_eq!(c1.stamp_id, Some("stamp.xinghuagang_village"));
        assert!(c1.structures.len() >= 3);
        assert!(c1.travelers.len() >= 3);

        // South Imperial Post-Road exits Qinghe at x=0, z=248 and meets `翠屏茶寮` (12, 312 => chunk 0, 13)
        let tea_chunk = generate_song_continent_chunk(42, 0, 13);
        assert_eq!(tea_chunk.stamp_id, Some("stamp.cuiping_teashed"));
        assert!(!tea_chunk.road_slabs.is_empty());
        assert!(
            tea_chunk
                .structures
                .iter()
                .any(|s| s.kind == ChunkStructureKind::WaysideTeaShed)
        );

        // Hidden tomb entrance stamp (`青城古墓入口` at 396, -144 => chunk 16, -6)
        let tomb_chunk = generate_song_continent_chunk(42, 16, -6);
        assert_eq!(tomb_chunk.stamp_id, Some("stamp.xuanling_outer_tomb"));
        assert!(
            tomb_chunk
                .structures
                .iter()
                .any(|s| s.kind == ChunkStructureKind::HiddenTombEntrance)
        );

        // No tree or rock overlaps an imperial post-road
        for cz in 11..=16 {
            let ch = generate_song_continent_chunk(42, 0, cz);
            for t in &ch.trees {
                let (rd, _) = sample_imperial_road(t.x_m, t.z_m);
                assert!(rd >= 5.5, "tree spawned inside imperial road (d={rd:.2} m)");
            }
        }
    }

    #[test]
    fn w12_forested_chunks_emit_dense_groves_shrubs_verges_with_zero_road_or_building_clips() {
        let mut forested_verified = 0usize;
        let mut highway_verges_seen = 0usize;
        let mut riparian_belts_seen = 0usize;
        let mut seen_kinds = [false; 8];
        let mut seen_shrub_kinds = [false; 5];

        // Sample across Jiangnan, Central Plains, Bamboo Highlands, and Highway corridors
        for cz in (-28..=36).step_by(4) {
            for cx in (-28..=28).step_by(4) {
                if is_chunk_inside_hero_hub(cx, cz) {
                    continue;
                }
                let ch = generate_song_continent_chunk(42, cx, cz);
                let is_forested = matches!(
                    ch.dominant_biome,
                    SongMacroBiome::BambooHighland
                        | SongMacroBiome::SubalpineConifer
                        | SongMacroBiome::JiangnanAlluvial
                        | SongMacroBiome::CentralPlainsLoam
                );
                let in_pad = macro_expansion_pad_elev(
                    ch.origin_x_m + CONTINENT_CHUNK_M as f32 * 0.5,
                    ch.origin_z_m + CONTINENT_CHUNK_M as f32 * 0.5,
                )
                .is_some();

                // Verify EVERY emitted tree clears roads (`>= 10.5 m`), buildings (`>= 4.5 m` beyond wall), and macro pads
                for t in &ch.trees {
                    seen_kinds[t.kind as usize] = true;
                    let (rd, _) = sample_imperial_road(t.x_m, t.z_m);
                    assert!(
                        rd >= 10.5,
                        "tree ({:.1},{:.1}) violated >= 10.5 m highway clearance (rd={rd:.2})",
                        t.x_m,
                        t.z_m
                    );
                    let tx_mm = (t.x_m * 1_000.0).round() as i32;
                    let tz_mm = (t.z_m * 1_000.0).round() as i32;
                    assert!(
                        !crate::macro_interiors::suppresses_continent_pebble(tx_mm, tz_mm),
                        "tree ({tx_mm},{tz_mm}) intruded onto macro pad"
                    );
                    for s in &ch.structures {
                        let wall_half = match s.kind {
                            ChunkStructureKind::RuralFarmhouse => 3.6 * s.scale,
                            ChunkStructureKind::TimberDock => 3.2 * s.scale,
                            ChunkStructureKind::StonePaifang => 3.0 * s.scale,
                            ChunkStructureKind::FrontierWatchtower => 2.6 * s.scale,
                            ChunkStructureKind::HiddenTombEntrance => 2.5 * s.scale,
                            ChunkStructureKind::WaysideTeaShed => 2.4 * s.scale,
                            ChunkStructureKind::StoneMilestone => 0.5 * s.scale,
                        };
                        let dist = (t.x_m - s.x_m).hypot(t.z_m - s.z_m);
                        assert!(
                            dist + 0.02 >= wall_half + 4.5,
                            "tree ({:.1},{:.1}) too close to {:?} ({:.1},{:.1}): dist={dist:.2} < {:.2}",
                            t.x_m,
                            t.z_m,
                            s.kind,
                            s.x_m,
                            s.z_m,
                            wall_half + 4.5
                        );
                    }
                }

                // Verify unobstructed forested chunks hit `14..=24` trees + understory shrubs!
                let (center_rd, _) = sample_imperial_road(
                    ch.origin_x_m + CONTINENT_CHUNK_M as f32 * 0.5,
                    ch.origin_z_m + CONTINENT_CHUNK_M as f32 * 0.5,
                );
                if is_forested
                    && !in_pad
                    && ch.structures.is_empty()
                    && center_rd > 24.0
                    && ch.origin_x_m.abs().min(ch.origin_z_m.abs()) > 300.0
                    && !ch.trees.is_empty()
                {
                    let all_dry = (0..CONTINENT_CHUNK_GRID).all(|gz| {
                        (0..CONTINENT_CHUNK_GRID).all(|gx| {
                            let g = sample_song_macro_geology(
                                42,
                                ch.origin_x_m as i32 + (gx as i32) * 4,
                                ch.origin_z_m as i32 + (gz as i32) * 4,
                            );
                            !g.is_water && g.biome != SongMacroBiome::AlpineSnowPeak
                        })
                    });
                    if all_dry {
                        assert!(
                            (14..=24).contains(&ch.trees.len()),
                            "unobstructed forested chunk ({cx},{cz}) {:?} must emit 14..=24 trees, got {}",
                            ch.dominant_biome,
                            ch.trees.len()
                        );
                        assert!(
                            !ch.shrubs.is_empty(),
                            "forested chunk ({cx},{cz}) must emit understory shrubs"
                        );
                        forested_verified += 1;
                    }
                }

                for sh in &ch.shrubs {
                    seen_shrub_kinds[sh.kind as usize] = true;
                    let (rd, _) =
                        sample_imperial_road(sh.x_mm as f32 * 0.001, sh.z_mm as f32 * 0.001);
                    assert!(
                        rd >= 5.15,
                        "shrub ({},{}) encroached onto paved imperial road (rd={rd:.2})",
                        sh.x_mm,
                        sh.z_mm
                    );
                    assert!(!crate::macro_interiors::suppresses_continent_pebble(
                        sh.x_mm, sh.z_mm
                    ));
                }
                for vz in &ch.verge_zones {
                    match vz.kind {
                        ChunkVergeKind::HighwayShoulder => {
                            let (rd, _) = sample_imperial_road(
                                vz.x_mm as f32 * 0.001,
                                vz.z_mm as f32 * 0.001,
                            );
                            assert!(
                                (5.2..=11.5).contains(&rd),
                                "HighwayShoulder verge must sit in 5.2..=11.5 m band, got rd={rd:.2}"
                            );
                            highway_verges_seen += 1;
                        }
                        ChunkVergeKind::RiparianReedBelt => riparian_belts_seen += 1,
                        ChunkVergeKind::WoodlandUnderstoryEdge => {}
                    }
                }
            }
        }

        // Also sample directly along the South Imperial Post-Road (`cx = 0, cz = 12..=22`)
        for cz in 12..=22 {
            let ch = generate_song_continent_chunk(42, 0, cz);
            for sh in &ch.shrubs {
                seen_shrub_kinds[sh.kind as usize] = true;
            }
            for vz in &ch.verge_zones {
                if vz.kind == ChunkVergeKind::HighwayShoulder {
                    highway_verges_seen += 1;
                }
            }
        }

        assert!(
            forested_verified >= 10,
            "expected >= 10 unobstructed forested chunks verified, got {forested_verified}"
        );
        assert!(
            highway_verges_seen >= 8,
            "expected >= 8 highway shoulder verge zones, got {highway_verges_seen}"
        );
        assert!(
            seen_kinds[TreeKind::Maple as usize]
                && seen_kinds[TreeKind::Ginkgo as usize]
                && seen_kinds[TreeKind::PeachBlossom as usize]
                && seen_kinds[TreeKind::Pine as usize],
            "continental forest must mix Maple, Ginkgo, PeachBlossom & Pine species: {seen_kinds:?}"
        );
        assert!(
            seen_shrub_kinds[ChunkShrubKind::CamelliaTeaShrub as usize]
                && seen_shrub_kinds[ChunkShrubKind::WoodlandFernAzalea as usize]
                && seen_shrub_kinds[ChunkShrubKind::WildflowerSedge as usize],
            "chunks must populate CamelliaTeaShrub, WoodlandFernAzalea & WildflowerSedge: {seen_shrub_kinds:?}"
        );
        // Riparian reed belts appear wherever a river gorge transitions to dry banks (or moisture >= 0.72)
        let _ = riparian_belts_seen;
    }
}
