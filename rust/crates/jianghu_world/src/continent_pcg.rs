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
        SONG_CONTINENT_HALF_M, SongMacroBiome, SongMacroGeologySample, sample_song_macro_geology,
    },
    settlement::TreeKind,
};
use jianghu_core::rng::mix_u64;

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
        if stamp.kind == StampKind::MacroExpansionRegion
            && (x_m - stamp.center_x_m).hypot(z_m - stamp.center_z_m) <= stamp.plateau_radius_m
        {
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
    let max_abs = x_m.abs().max(z_m.abs());
    if max_abs <= HERO_HUB_HALF_M as f32 {
        return 0.0;
    }
    let elev = interpolated_height(x_m, z_m, |x, z| {
        sample_song_macro_geology(seed, x, z).elevation_m
    });
    finish_height(seed, x_m, z_m, elev)
}

/// The terrain colouring and support height of one integer vertex.
/// The geology is ungraded. The height uses the same road, pad and
/// hub transitions as continuous sampling, even off the 4 m grid.
pub fn sample_continent_vertex(seed: u64, x_m: i32, z_m: i32) -> (SongMacroGeologySample, f32) {
    let sample = sample_song_macro_geology(seed, x_m, z_m);
    let h = if x_m % 4 == 0 && z_m % 4 == 0 {
        finish_height(seed, x_m as f32, z_m as f32, sample.elevation_m.max(0.))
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

fn finish_height(seed: u64, x_m: f32, z_m: f32, mut elev: f32) -> f32 {
    let max_abs = x_m.abs().max(z_m.abs());
    if max_abs <= HERO_HUB_HALF_M as f32 {
        return 0.0;
    }
    let seam_t = smoothstep(
        HERO_HUB_HALF_M as f32,
        HERO_HUB_HALF_M as f32 + 44.0,
        max_abs,
    );

    // 1. Exact inner pad return for all 18 outer macro cities (bit-exact with `macro_expansion_pad_elev`)
    for stamp in &SONG_HERO_STAMPS[1..] {
        if stamp.kind == StampKind::MacroExpansionRegion {
            let d = (x_m - stamp.center_x_m).hypot(z_m - stamp.center_z_m);
            if d <= stamp.plateau_radius_m {
                return macro_pad_height(stamp.id);
            }
        }
    }

    // 2. Part intervening karst/mesa ridges along long-horizon monument sightline cones (`B2`)
    elev = crate::horizon_waygraph::apply_parted_sightline_corridors(x_m, z_m, elev);

    // 3. Flatten architectural pads & outer skirts at regional Hero Stamps (applied BEFORE spur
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

    // 4. Longitudinal <= 10 deg highway grade & bridge embankment smoothing across all 18-city spurs (`B4`)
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
    let tree_budget: usize = if in_macro_pad {
        0
    } else {
        match center_geo.biome {
            SongMacroBiome::BambooHighland => 8,
            SongMacroBiome::SubalpineConifer => 7,
            SongMacroBiome::JiangnanAlluvial | SongMacroBiome::CentralPlainsLoam => 6,
            SongMacroBiome::RiverGorge => 4,
            SongMacroBiome::HexiRainShadowDesert | SongMacroBiome::RedrockBadlands => 2,
            SongMacroBiome::AlpineSnowPeak => 0,
        }
    };
    for ti in 0..tree_budget {
        let salt = 0x72EE_0000 + ti as u64 * 17;
        let tx = origin_x_m + 1.5 + hash_f32(chunk_seed, salt) * (CONTINENT_CHUNK_M as f32 - 3.0);
        let tz =
            origin_z_m + 1.5 + hash_f32(chunk_seed, salt + 1) * (CONTINENT_CHUNK_M as f32 - 3.0);
        if tx.abs().max(tz.abs()) <= HERO_HUB_HALF_M as f32 + 4.0 {
            continue;
        }
        let (rd, _) = sample_imperial_road(tx, tz);
        if rd < 10.5 {
            continue;
        }
        let tx_mm = (tx * 1_000.0).round() as i32;
        let tz_mm = (tz * 1_000.0).round() as i32;
        if crate::macro_interiors::suppresses_continent_pebble(tx_mm, tz_mm) {
            continue;
        }
        if structures
            .iter()
            .any(|s| (tx - s.x_m).hypot(tz - s.z_m) < 7.8)
        {
            continue;
        }
        let ty = sample_continent_ground_height_m(seed, tx, tz);
        let kind = match center_geo.biome {
            SongMacroBiome::BambooHighland => {
                if ti % 3 == 0 {
                    TreeKind::Pine
                } else if ti % 3 == 1 {
                    TreeKind::CliffCypress
                } else {
                    TreeKind::Birch
                }
            }
            SongMacroBiome::SubalpineConifer => {
                if ti % 2 == 0 {
                    TreeKind::Pine
                } else {
                    TreeKind::CliffCypress
                }
            }
            SongMacroBiome::JiangnanAlluvial => {
                if ti % 3 == 0 {
                    TreeKind::Willow
                } else if ti % 3 == 1 {
                    TreeKind::PeachBlossom
                } else {
                    TreeKind::Ginkgo
                }
            }
            SongMacroBiome::HexiRainShadowDesert | SongMacroBiome::RedrockBadlands => {
                TreeKind::HuYangPoplar
            }
            _ => {
                if ti % 3 == 0 {
                    TreeKind::Willow
                } else if ti % 3 == 1 {
                    TreeKind::Pine
                } else {
                    TreeKind::PeachBlossom
                }
            }
        };
        trees.push(ChunkTreePlacement {
            kind,
            x_m: tx,
            y_m: ty,
            z_m: tz,
            scale: 0.82 + hash_f32(chunk_seed, salt + 2) * 0.48,
            yaw_rad: hash_f32(chunk_seed, salt + 3) * std::f32::consts::TAU,
        });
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
        finish_height(seed, x_m, z_m, elev)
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
}
