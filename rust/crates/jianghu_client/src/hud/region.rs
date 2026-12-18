//! Context with mechanical consequences is always available. Secondary
//! travel notes and descriptions can be consulted by holding the guide.
use bevy::prelude::*;
use jianghu_sim::SimWorld;

pub(super) fn note(sim: &SimWorld, guide: bool) -> Option<(String, Color)> {
    use jianghu_world::WorldRegionId::LinanWestLake;
    if sim.active_region == LinanWestLake {
        return None;
    }
    let active_bldg_name = sim.player.active_building.and_then(|bid| {
        sim.scene
            .buildings
            .iter()
            .find(|b| b.id == bid)
            .map(|b| b.name_zh)
    });
    if sim.player.active_activity != jianghu_core::ActivityKind::None {
        let act = sim.player.active_activity;
        let c = act.accent_rgb();
        Some((
            format!("{}  ·  {}", act.label_zh(), act.bubble_zh()),
            Color::srgba(c[0], c[1], c[2], 0.94),
        ))
    } else if sim.player.window_breach_flash > 0 {
        Some((
            format!(
                "轻功破窗 · {} · {}",
                active_bldg_name.unwrap_or("高楼"),
                sim.player.room_name_zh
            ),
            Color::srgba(1.0, 0.84, 0.34, 0.94),
        ))
    } else if sim.player.feilong_sentry_ticks > 0 {
        let secs = f32::from(sim.player.feilong_sentry_ticks) / 60.0;
        Some((
            format!("丐帮 · 飞龙在天 · 双龙护体盘旋 {secs:.1}s"),
            Color::srgba(1.0, 0.78, 0.24, 0.92),
        ))
    } else if sim.player.liumai_stream_ticks > 0 {
        let secs = f32::from(sim.player.liumai_stream_ticks) / 60.0;
        Some((
            format!("大理天龙 · 六脉神剑 · 游龙连发 {secs:.1}s"),
            Color::srgba(0.32, 0.90, 1.0, 0.92),
        ))
    } else if sim.player.on_rooftop || sim.player.vel_y_mm.abs() > 260 {
        let qg = sim.computed_stats.qinggong;
        let elev_m = sim.player.elevation_mm as f32 * 0.001;
        let c = qg.trait_kind.vfx_rgb();
        Some((
            format!(
                "轻功 · {} · {} · 海拔 {:.1}m",
                qg.trait_kind.name_zh(),
                sim.player.room_name_zh,
                elev_m.max(0.0)
            ),
            Color::srgba(c[0], c[1], c[2], 0.92),
        ))
    } else if sim.mountain_ordeal.active_mountain != jianghu_sim::SacredMountainKind::None {
        let mo = &sim.mountain_ordeal;
        let elev_m = mo.altitude_m_x10 as f32 * 0.1;
        let grip_p = mo.grip_stamina_bps / 100;
        let chill_p = mo.altitude_chill_bps / 100;
        let awe_p = mo.reverence_awe_bps / 100;
        let chain_tag = if mo.at_rest_shrine {
            " · 山亭炉火歇脚"
        } else if mo.on_iron_chain {
            " · 铁索抓附"
        } else if awe_p >= 60 {
            " · 山水敬畏澄明"
        } else {
            ""
        };
        let col = match mo.active_mountain {
            jianghu_sim::SacredMountainKind::Huashan => Color::srgba(0.84, 0.92, 0.98, 0.94),
            jianghu_sim::SacredMountainKind::Emei => Color::srgba(0.98, 0.86, 0.52, 0.94),
            jianghu_sim::SacredMountainKind::Songshan => Color::srgba(1.00, 0.78, 0.36, 0.94),
            _ => Color::srgba(0.76, 0.92, 0.96, 0.92),
        };
        Some((
            format!(
                "{} · 海拔 {:.1}m · 登攀{}% · 寒{}%{chain_tag}",
                mo.active_stage_zh, elev_m, grip_p, chill_p
            ),
            col,
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::QuanzhouPort {
        let tw = sim.weather.regime.maritime_tailwind_bps() / 100;
        let voyage_str = if let Some(v) = sim.maritime_voyage.active {
            format!(
                " · 远航【{}】{}%",
                v.route.name_zh(),
                sim.maritime_voyage.progress_pct()
            )
        } else if sim.maritime_voyage.voyages_completed > 0 {
            format!(
                " · 完航{}次 · 抽分{}文",
                sim.maritime_voyage.voyages_completed, sim.maritime_voyage.shibosi_tariffs_paid_wen
            )
        } else {
            " · 栈桥候船".to_owned()
        };
        Some((
            format!(
                "泉州刺桐港 · 市舶司海丝 · {} · 季风航速{}%{voyage_str}",
                sim.weather.regime.name_zh(),
                tw
            ),
            Color::srgba(0.46, 0.90, 0.96, 0.94),
        ))
    } else if sim.festivals.manual_override_ticks > 0 {
        let f = sim.festivals.active;
        Some((
            format!(
                "【{}】{} · 孔明河灯 {} 盏",
                f.name_zh(),
                f.verse_zh(),
                sim.festivals.lantern_count
            ),
            Color::srgba(1.00, 0.84, 0.44, 0.96),
        ))
    } else if !guide
        && active_bldg_name.is_none()
        && !sim
            .scene
            .district_at(sim.player.x_mm, sim.player.z_mm)
            .id
            .starts_with("district.raid.")
    {
        None
    } else if sim.active_region == jianghu_world::WorldRegionId::SuzhouPeachTerrace {
        let floor_tag = if sim.player.floor_level > 0 {
            format!("第{}层 · ", sim.player.floor_level + 1)
        } else {
            String::new()
        };
        Some((
            format!(
                "姑苏桃花坞 · {floor_tag}{} · {}",
                sim.player.room_name_zh,
                sim.hero_build.suit_summary_zh()
            ),
            Color::srgba(0.98, 0.62, 0.72, 0.92),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::QilianWilds {
        let elev_m = sim.player.elevation_mm as f32 * 0.001;
        let slope_deg = sim
            .scene
            .geo_field
            .sample_ecology(sim.player.x_mm, sim.player.z_mm)
            .map_or(0.0, |(s, _)| s);
        Some((
            format!(
                "祁连大漠 · {} · 海拔 {:.1}m · 坡度 {:.0}°",
                sim.player.room_name_zh,
                elev_m.max(0.0),
                slope_deg
            ),
            Color::srgba(0.95, 0.78, 0.44, 0.92),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::WindcliffCitadel {
        let elev_m = sim.player.elevation_mm as f32 * 0.001;
        if sim.citadel_gate_unlocked() {
            Some((
                format!(
                    "听风悬城 · 瓮城捷径已启 · {} · 海拔 {:.1}m",
                    sim.player.room_name_zh,
                    elev_m.max(0.0)
                ),
                Color::srgba(0.34, 0.94, 0.78, 0.92),
            ))
        } else {
            Some((
                format!(
                    "听风悬城 · 瓮城正门紧锁（绕西崖登城） · {} · 海拔 {:.1}m",
                    sim.player.room_name_zh,
                    elev_m.max(0.0)
                ),
                Color::srgba(0.98, 0.76, 0.34, 0.92),
            ))
        }
    } else if sim.active_region == jianghu_world::WorldRegionId::WudangPeak {
        let elev_m = sim.player.elevation_mm as f32 * 0.001;
        Some((
            format!(
                "武当仙山 · {} · 海拔 {:.1}m",
                sim.player.room_name_zh,
                elev_m.max(0.0)
            ),
            Color::srgba(0.36, 0.88, 0.94, 0.90),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::ChengduBrocade {
        Some((
            format!(
                "成都锦官 · 益州交子务 · {} · 濯锦蜀锦 / 望江竹市",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.68, 0.92, 0.56, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::DunhuangMogao {
        Some((
            format!(
                "河西敦煌 · 鸣沙莫高窟 · {} · 月牙绿洲 / 丝路驼队",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.98, 0.78, 0.42, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::LuoyangLongmen {
        Some((
            format!(
                "洛阳龙门 · 伊水石窟 · {} · 卢舍那大佛 / 国色牡丹园",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.94, 0.64, 0.72, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::YangzhouCanal {
        Some((
            format!(
                "扬州二十四桥 · 漕运盐坊 · {} · 真州复闸 / 两淮盐运司",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.46, 0.88, 0.88, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::YanyunPass {
        Some((
            format!(
                "燕云雄关 · 居庸烽燧 · {} · 铁甲关城 / 茶马互市",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.94, 0.76, 0.52, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::GuangzhouFanfang {
        Some((
            format!(
                "广州番坊 · 南海波斯市 · {} · 怀圣光塔 / 大食蕃舶",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.42, 0.92, 0.86, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::TaishanAscent {
        let elev_m = sim.player.elevation_mm as f32 * 0.001;
        Some((
            format!(
                "东岳泰山 · 十八盘南天门 · {} · 玉皇顶封禅坛 · 海拔 {:.0}m",
                sim.weather.regime.name_zh(),
                elev_m.max(0.0)
            ),
            Color::srgba(0.98, 0.84, 0.44, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::HengshanYuelu {
        Some((
            format!(
                "南岳衡山 · 岳麓书院 · {} · 御赐石牌坊 / 赫曦讲堂",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.96, 0.64, 0.42, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::JianmenPass {
        Some((
            format!(
                "剑门雄关 · 蜀道天梯 · {} · 金牛悬崖栈道 / 狼烟烽火台",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.92, 0.84, 0.52, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::BaidiThreeGorges {
        Some((
            format!(
                "白帝孤城 · 瞿塘夔门 · {} · 锁江铁柱绞盘 / 三峡木船",
                sim.weather.regime.name_zh()
            ),
            Color::srgba(0.46, 0.92, 0.88, 0.94),
        ))
    } else if sim.active_region == jianghu_world::WorldRegionId::BianjingMetro {
        let tag = if active_bldg_name == Some("汴京 · 樊楼") {
            format!("三层樊楼 · 第{}层", sim.player.floor_level + 1)
        } else {
            "东京大都".to_owned()
        };
        let room = sim.player.room_name_zh;
        let line = if room.starts_with("汴京御街") {
            format!("{tag} · {room}")
        } else {
            format!("{tag} · 汴京御街 · {room}")
        };
        Some((line, Color::srgba(0.96, 0.78, 0.36, 0.90)))
    } else if active_bldg_name == Some("昭陵地宫 · 秘藏偏殿") {
        let lit = sim.tomb_braziers_lit.count_ones();
        if lit >= 4 {
            Some((
                "玄宫火阵 4/4 · 石傀护甲已破".to_owned(),
                Color::srgba(0.32, 0.92, 0.78, 0.90),
            ))
        } else {
            Some((
                format!("玄宫火阵 {lit}/4 · 击燃铜炉破甲"),
                Color::srgba(0.98, 0.74, 0.34, 0.88),
            ))
        }
    } else if active_bldg_name == Some("黑风堡 · 军械议事厅") {
        Some((
            format!("火药军械库 · 已连爆 {} 桶", sim.keg_explosions_total),
            Color::srgba(0.98, 0.46, 0.24, 0.90),
        ))
    } else if active_bldg_name == Some("黑风暗窟 · 连环迷宫") {
        let pulled = (sim.maze_levers_pulled & 0b11).count_ones();
        if sim.maze_gates_unlocked() {
            Some((
                format!(
                    "五折迷宫 · 闸门已启 · {}  ·  连爆 {}",
                    sim.player.room_name_zh, sim.keg_explosions_total
                ),
                Color::srgba(0.32, 0.94, 0.78, 0.92),
            ))
        } else {
            Some((
                format!(
                    "五折迷宫 · 机关 {pulled}/2 · {}  ·  连爆 {}",
                    sim.player.room_name_zh, sim.keg_explosions_total
                ),
                Color::srgba(0.96, 0.56, 0.24, 0.90),
            ))
        }
    } else if matches!(
        active_bldg_name,
        Some("六扇门巡亭" | "回春堂药坊" | "玄铁打铁铺" | "栖霞书院 · 藏经阁")
    ) || (active_bldg_name == Some("清河酒楼") && sim.player.floor_level > 0)
    {
        let (tag, col) = match active_bldg_name {
            Some("栖霞书院 · 藏经阁") => (
                format!("三层合院 · 第{}层", sim.player.floor_level + 1),
                Color::srgba(0.46, 0.86, 0.82, 0.88),
            ),
            Some("清河酒楼") => (
                format!("二楼雅阁 · 第{}层", sim.player.floor_level + 1),
                Color::srgba(0.94, 0.78, 0.44, 0.88),
            ),
            Some("玄铁打铁铺") => {
                ("双区工坊".to_owned(), Color::srgba(0.42, 0.84, 0.72, 0.86))
            }
            _ => ("三区分间".to_owned(), Color::srgba(0.42, 0.84, 0.72, 0.86)),
        };
        Some((
            format!(
                "{tag} · {}  ·  {}",
                active_bldg_name.unwrap_or(""),
                sim.player.room_name_zh
            ),
            col,
        ))
    } else if sim
        .scene
        .district_at(sim.player.x_mm, sim.player.z_mm)
        .id
        .starts_with("district.raid.")
    {
        let cb = sim.hero_build.curio_set_bonus();
        Some((
            format!(
                "博物集 · {} {}/6  ·  破关 {}",
                cb.tier_name_zh, cb.unique_provenances, sim.raid_clears
            ),
            Color::srgba(0.92, 0.78, 0.44, 0.84),
        ))
    } else {
        None
    }
}
