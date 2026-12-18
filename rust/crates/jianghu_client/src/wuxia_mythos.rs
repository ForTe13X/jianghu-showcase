//! M35 — Hyperbolic Mythological Wuxia Manifestation Scripts, Museum-Grade CG Cut-In Plates,
//! Strict Housing-Agency Archviz Inspection HUD & Dual-Stick Controller Telemetry Strip.

use crate::{character_ui::CharacterDrawerState, world_map::WorldMapState};
use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
};
use jianghu_sim::SimVfxKind;
use jianghu_world::{
    ArchvizReport, ArchvizRoomInspection, SettlementScene, audit_interior_archviz,
};

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MythicCgPlate {
    QingheDawnPanorama = 0,
    TombBossXuanjia = 1,
    AzureDragonClimax = 2,
}

impl MythicCgPlate {
    pub const fn caption_zh(self) -> (&'static str, &'static str) {
        match self {
            Self::QingheDawnPanorama => (
                "绘卷 · 清明清河 · 漕市百业图",
                "卯时薄雾散，虹桥百舸集；农渔矿炭桑蚕五脉相生，十万宋民各安其业。",
            ),
            Self::TombBossXuanjia => (
                "绘卷 · 玄甲镇陵 · 古墓霸主苏醒",
                "玄石裂隙幽火骤燃，铁甲重戟震彻幽冥——识破雷水弱点，方破其霸体！",
            ),
            Self::AzureDragonClimax => (
                "绘卷 · 苍龙破九霄 · 应龙裂穹绝学",
                "天河倒悬，玄云裂帛；百丈应龙衔雷破渊，金鳞碎金照彻千丈幽宫！",
            ),
        }
    }
}

/// Hyperbolic mythological manifestation brief instantiated directly into radiant HDR VFX & physics.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct MythicManifestation {
    pub title_zh: &'static str,
    pub verse_zh: &'static str,
    pub core_hdr: [f32; 3],
    pub halo_hdr: [f32; 3],
    pub flash_lumens: f32,
    pub flash_range_m: f32,
    pub fine_sparks: usize,
    pub scale_or_plume_motes: usize,
    pub rune_flares: usize,
}

pub const fn manifestation_for_vfx(kind: SimVfxKind) -> Option<MythicManifestation> {
    match kind {
        SimVfxKind::AzureDragonTornado
        | SimVfxKind::GaibangDragonAoE
        | SimVfxKind::FeilongOrbitBurst => Some(MythicManifestation {
            title_zh: "九霄应龙裂苍穹 · 苍龙破九霄",
            verse_zh: "天河倒悬，玄云裂帛；百丈应龙衔雷破渊，金鳞碎金卷起千重翠玉罡气与漫天星火！",
            core_hdr: [1.6, 8.8, 7.2],
            halo_hdr: [5.8, 4.2, 0.9],
            flash_lumens: 340_000.0,
            flash_range_m: 18.0,
            fine_sparks: 56,
            scale_or_plume_motes: 42,
            rune_flares: 18,
        }),
        SimVfxKind::FireMeteorLotus
        | SimVfxKind::MagmaCalderaUltimate
        | SimVfxKind::MeltReactionBurst
        | SimVfxKind::ZhongchongBazooka => Some(MythicManifestation {
            title_zh: "焚天业火燎原斩 · 金乌坠世",
            verse_zh: "赤金炎罡拖曳十丈火凤尾羽，桐油焚天青砖熔红，亿万火星随热浪旋升如银河倒流！",
            core_hdr: [9.5, 4.8, 0.9],
            halo_hdr: [7.2, 1.8, 0.25],
            flash_lumens: 310_000.0,
            flash_range_m: 16.0,
            fine_sparks: 48,
            scale_or_plume_motes: 34,
            rune_flares: 12,
        }),
        SimVfxKind::ThunderSkyBolt
        | SimVfxKind::StormJudgementUltimate
        | SimVfxKind::SuperconductChain
        | SimVfxKind::SubstanceReactionBurst => Some(MythicManifestation {
            title_zh: "紫霄天雷九重劫 · 雷水破煞",
            verse_zh: "剑指朝天引动九天紫电，白炽叉雷贯穿穹顶直劈焦土，电流借水漫涌如银蛇乱舞！",
            core_hdr: [5.8, 4.8, 10.5],
            halo_hdr: [2.2, 6.4, 9.5],
            flash_lumens: 330_000.0,
            flash_range_m: 17.5,
            fine_sparks: 44,
            scale_or_plume_motes: 24,
            rune_flares: 14,
        }),
        SimVfxKind::BladeArcWave
        | SimVfxKind::WhirlwindVortex
        | SimVfxKind::SwordRainUltimate
        | SimVfxKind::GoldenPalmBellDome
        | SimVfxKind::PeachBlossomDance => Some(MythicManifestation {
            title_zh: "青锋断云破万军 · 游龙惊鸿",
            verse_zh: "寒芒乍现若新月惊涛，墨气凝刃而白炽金锋破空，斩风裂石激起千点流萤碎玉！",
            core_hdr: [1.4, 7.6, 5.4],
            halo_hdr: [6.4, 4.8, 1.1],
            flash_lumens: 210_000.0,
            flash_range_m: 13.0,
            fine_sparks: 32,
            scale_or_plume_motes: 20,
            rune_flares: 8,
        }),
        SimVfxKind::StarChartMythicArray
        | SimVfxKind::FrostSpikeFan
        | SimVfxKind::FrostLotusEruption
        | SimVfxKind::LingboMirageRing
        | SimVfxKind::ShaoshangControlPulse => Some(MythicManifestation {
            title_zh: "千锋星斗镇山河 · 广寒天象",
            verse_zh: "北斗七星连珠成阵，三十二柄玉光飞剑悬空齐坠，寒霜晶屑随星尘漫卷四野！",
            core_hdr: [2.8, 6.8, 9.8],
            halo_hdr: [6.2, 4.6, 1.4],
            flash_lumens: 260_000.0,
            flash_range_m: 15.5,
            fine_sparks: 36,
            scale_or_plume_motes: 28,
            rune_flares: 16,
        }),
        _ => None,
    }
}

/// Live M35 overlay controller resource (CG art scroll, Housing-Agency Archviz card, Controller pill).
#[derive(Resource)]
pub struct M35OverlayState {
    pub active_plate: Option<MythicCgPlate>,
    pub cg_alpha: f32,
    pub archviz_mode: bool,
    pub controller_badge: Option<String>,
    pub archviz_report: ArchvizReport,
}

#[derive(Resource)]
pub struct MythicCgAssets {
    pub plates: [Handle<Image>; 3],
}

#[derive(Component)]
pub struct MythicCgRoot;
#[derive(Component)]
pub struct MythicCgImageNode;
#[derive(Component)]
pub struct MythicCgTitleText;
#[derive(Component)]
pub struct MythicCgVerseText;

#[derive(Component)]
pub struct ArchvizCardRoot;
#[derive(Component)]
pub struct ArchvizCardHeaderText;
#[derive(Component)]
pub struct ArchvizCardBodyText;

#[derive(Component)]
pub struct ControllerPillRoot;
#[derive(Component)]
pub struct ControllerPillText;

pub fn spawn_m35_overlays(
    commands: &mut Commands,
    asset_server: &AssetServer,
    scene: &SettlementScene,
    initial_archviz_mode: bool,
    showcase: bool,
) {
    let font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    let plates = [
        asset_server.load("cg/cg_qinghe_song_panorama.jpg"),
        asset_server.load("cg/cg_tomb_boss_xuanjia.jpg"),
        asset_server.load("cg/cg_azure_dragon_climax.jpg"),
    ];
    let first = plates[0].clone();
    let archviz_report = audit_interior_archviz(scene);

    commands.insert_resource(MythicCgAssets { plates });
    commands.insert_resource(M35OverlayState {
        active_plate: None,
        cg_alpha: 0.0,
        archviz_mode: initial_archviz_mode,
        controller_badge: None,
        archviz_report,
    });

    // 1. Museum-Grade Wuxia CG Scroll Cut-In Card (top-right, cleanly below circular minimap)
    commands
        .spawn((
            MythicCgRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(136.0),
                right: Val::Px(22.0),
                width: Val::Px(348.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                padding: UiRect::all(Val::Px(7.0)),
                row_gap: Val::Px(4.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.045, 0.06, 0.90)),
            BorderColor::all(Color::srgba(0.88, 0.74, 0.42, 0.80)),
            GlobalZIndex(45),
        ))
        .with_children(|p| {
            p.spawn((
                MythicCgImageNode,
                ImageNode::new(first),
                Node {
                    width: Val::Px(331.0),
                    height: Val::Px(186.0),
                    ..default()
                },
            ));
            p.spawn((
                MythicCgTitleText,
                Text::new(""),
                font_px(&font, 13.5),
                TextColor(Color::srgb(0.98, 0.86, 0.52)),
            ));
            p.spawn((
                MythicCgVerseText,
                Text::new(""),
                font_px(&font, 10.5),
                TextColor(Color::srgb(0.86, 0.88, 0.86)),
            ));
        });

    // 2. Strict Housing-Agency Interior Archviz Inspection Spec Card (top-left below location chop + status chip)
    commands
        .spawn((
            ArchvizCardRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(120.0),
                left: Val::Px(24.0),
                width: Val::Px(322.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::left(Val::Px(2.5)),
                border_radius: BorderRadius::right(Val::Px(4.0)),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                row_gap: Val::Px(3.5),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.045, 0.06, 0.84)),
            BorderColor::all(Color::srgba(0.32, 0.86, 0.74, 0.85)),
            GlobalZIndex(44),
        ))
        .with_children(|p| {
            p.spawn((
                ArchvizCardHeaderText,
                Text::new(""),
                font_px(&font, 12.5),
                TextColor(Color::srgb(0.42, 0.96, 0.84)),
            ));
            p.spawn((
                ArchvizCardBodyText,
                Text::new(""),
                font_px(&ui_font, 10.2),
                TextColor(Color::srgb(0.92, 0.91, 0.86)),
            ));
        });

    // Showcases share the caption's clear column. Live controls stay centered.
    let (pill_left, pill_margin, pill_width) = if showcase {
        (
            Val::Percent(crate::hud::SHOWCASE_COLUMN_LEFT),
            UiRect::default(),
            Val::Percent(crate::hud::SHOWCASE_COLUMN_WIDTH),
        )
    } else {
        (
            Val::Percent(50.0),
            UiRect::left(Val::Px(-230.0)),
            Val::Px(460.0),
        )
    };
    commands
        .spawn((
            ControllerPillRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                left: pill_left,
                margin: pill_margin,
                width: pill_width,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.032, 0.044, 0.72)),
            BorderColor::all(Color::srgba(0.86, 0.76, 0.50, 0.42)),
            GlobalZIndex(43),
        ))
        .with_children(|p| {
            p.spawn((
                ControllerPillText,
                Text::new(""),
                font_px(&ui_font, 9.6),
                TextColor(Color::srgb(0.94, 0.88, 0.72)),
            ));
        });
}

/// Formats the Housing-Agency ArchViz inspection card header and body cleanly for `locale`,
/// pulling all progress metrics dynamically from `UnifiedProgressSnapshot` (zero hardcoded `%`).
pub fn format_archviz_card(
    locale: jianghu_core::UiLocale,
    report: &ArchvizReport,
    room: Option<&ArchvizRoomInspection>,
    sim: &jianghu_sim::SimWorld,
    progress_snap: &jianghu_core::UnifiedProgressSnapshot,
) -> (String, String) {
    let gap_tail = progress_snap.format_archviz_gap_tail_localized(locale);
    if let Some(room) = room {
        match locale {
            jianghu_core::UiLocale::Zh => (
                format!(
                    "建筑检视 · {}级 ({}/100) · {} {}层",
                    room.grade,
                    room.score,
                    room.building_zh,
                    room.floor_level + 1
                ),
                format!(
                    "{} · 面积 {:.1} m² · 最小跨度 {:.2} m · 净高 {:.2} m\n陈设 {} · 窗/灯 {}/{} · 穿墙 {} · 重叠 {} · 通行 {}{}",
                    room.room_zh,
                    room.area_m2,
                    room.min_span_m,
                    room.ceiling_m,
                    room.prop_count,
                    room.window_walls,
                    room.light_sources,
                    room.wall_clips,
                    room.prop_overlaps,
                    if room.stair_blocks == 0 {
                        "通畅"
                    } else {
                        "受阻"
                    },
                    gap_tail,
                ),
            ),
            jianghu_core::UiLocale::En => (
                format!(
                    "ARCHVIZ Dev Inspection · Grade {} ({}/100) · {} {}F",
                    room.grade,
                    room.score,
                    room.building_zh,
                    room.floor_level + 1
                ),
                format!(
                    "{} · Area {:.1} m² · MinSpan {:.2} m · Ceil {:.2} m\nProps {} · Win/Lit {}/{} · WallClip {} · Overlap {} · Flow {}{}",
                    room.room_zh,
                    room.area_m2,
                    room.min_span_m,
                    room.ceiling_m,
                    room.prop_count,
                    room.window_walls,
                    room.light_sources,
                    room.wall_clips,
                    room.prop_overlaps,
                    if room.stair_blocks == 0 {
                        "Clear"
                    } else {
                        "Blocked"
                    },
                    gap_tail,
                ),
            ),
            jianghu_core::UiLocale::Bilingual => (
                format!(
                    "ARCHVIZ Dev Inspection · Grade {} ({}/100) · {} {}F (验房巡检)",
                    room.grade,
                    room.score,
                    room.building_zh,
                    room.floor_level + 1
                ),
                format!(
                    "{} · Area {:.1} m² · MinSpan {:.2} m · Ceil {:.2} m\nProps {} · Win/Lit {}/{} · WallClip {} · Overlap {} · Flow {}{}",
                    room.room_zh,
                    room.area_m2,
                    room.min_span_m,
                    room.ceiling_m,
                    room.prop_count,
                    room.window_walls,
                    room.light_sources,
                    room.wall_clips,
                    room.prop_overlaps,
                    if room.stair_blocks == 0 {
                        "Clear · 通畅"
                    } else {
                        "Blocked · 受阻"
                    },
                    gap_tail,
                ),
            ),
        }
    } else {
        let soc = &sim.society;
        match locale {
            jianghu_core::UiLocale::Zh => (
                format!(
                    "建筑检视与城规运维 · {}室均分 {:.1}/100",
                    report.rooms.len(),
                    report.overall_score
                ),
                format!(
                    "元丰{}年 · {}/{}域实景 · 闭环账务 {}笔\n庖厨 {} · 铸兵 {} · 丹药 {} · 织造 {} · 铜钱零漂移{}",
                    soc.year,
                    progress_snap.geo_regions_playable,
                    progress_snap.geo_regions_total,
                    soc.ledger.closed_loop_transfers,
                    soc.ledger.cooked_meals,
                    soc.ledger.forged_blades,
                    soc.ledger.healing_elixirs,
                    soc.ledger.seasonal_robes,
                    gap_tail,
                ),
            ),
            jianghu_core::UiLocale::En => (
                format!(
                    "ARCHVIZ Dev & Maintenance · {} Rooms Avg {:.1}/100",
                    report.rooms.len(),
                    report.overall_score
                ),
                format!(
                    "Yuanfeng {} · {}/{} Regions · Closed-Loop Transfers {}\nMeals {} · Blades {} · Elixirs {} · Robes {} · Zero Coin Drift{}",
                    soc.year,
                    progress_snap.geo_regions_playable,
                    progress_snap.geo_regions_total,
                    soc.ledger.closed_loop_transfers,
                    soc.ledger.cooked_meals,
                    soc.ledger.forged_blades,
                    soc.ledger.healing_elixirs,
                    soc.ledger.seasonal_robes,
                    gap_tail,
                ),
            ),
            jianghu_core::UiLocale::Bilingual => (
                format!(
                    "ARCHVIZ Dev & Maintenance · {} Rooms Avg {:.1}/100 (城规运维)",
                    report.rooms.len(),
                    report.overall_score
                ),
                format!(
                    "Yuanfeng {} · {}/{} Regions · Closed-Loop Transfers {}\nMeals {} · Blades {} · Elixirs {} · Robes {} · Zero Coin Drift{}",
                    soc.year,
                    progress_snap.geo_regions_playable,
                    progress_snap.geo_regions_total,
                    soc.ledger.closed_loop_transfers,
                    soc.ledger.cooked_meals,
                    soc.ledger.forged_blades,
                    soc.ledger.healing_elixirs,
                    soc.ledger.seasonal_robes,
                    gap_tail,
                ),
            ),
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_m35_overlays(
    sim_res: Res<crate::SimRes>,
    locale: Res<crate::hud::ActiveUiLocale>,
    state: Res<M35OverlayState>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    cinema: Res<crate::world_render::CinemaScopeState>,
    assets: Res<MythicCgAssets>,
    mut cg_root_q: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<MythicCgRoot>,
            Without<ArchvizCardRoot>,
            Without<ControllerPillRoot>,
        ),
    >,
    mut img_q: Query<&mut ImageNode, With<MythicCgImageNode>>,
    mut cg_title_q: Query<
        &mut Text,
        (
            With<MythicCgTitleText>,
            Without<MythicCgVerseText>,
            Without<ArchvizCardHeaderText>,
            Without<ArchvizCardBodyText>,
            Without<ControllerPillText>,
        ),
    >,
    mut cg_verse_q: Query<
        &mut Text,
        (
            With<MythicCgVerseText>,
            Without<MythicCgTitleText>,
            Without<ArchvizCardHeaderText>,
            Without<ArchvizCardBodyText>,
            Without<ControllerPillText>,
        ),
    >,
    mut arch_root_q: Query<
        &mut Node,
        (
            With<ArchvizCardRoot>,
            Without<MythicCgRoot>,
            Without<ControllerPillRoot>,
        ),
    >,
    mut arch_hdr_q: Query<
        &mut Text,
        (
            With<ArchvizCardHeaderText>,
            Without<MythicCgTitleText>,
            Without<MythicCgVerseText>,
            Without<ArchvizCardBodyText>,
            Without<ControllerPillText>,
        ),
    >,
    mut arch_body_q: Query<
        &mut Text,
        (
            With<ArchvizCardBodyText>,
            Without<MythicCgTitleText>,
            Without<MythicCgVerseText>,
            Without<ArchvizCardHeaderText>,
            Without<ControllerPillText>,
        ),
    >,
    mut ctrl_root_q: Query<
        &mut Node,
        (
            With<ControllerPillRoot>,
            Without<MythicCgRoot>,
            Without<ArchvizCardRoot>,
        ),
    >,
    mut ctrl_text_q: Query<
        &mut Text,
        (
            With<ControllerPillText>,
            Without<MythicCgTitleText>,
            Without<MythicCgVerseText>,
            Without<ArchvizCardHeaderText>,
            Without<ArchvizCardBodyText>,
        ),
    >,
) {
    let modal_open = drawer.open || world_map.open || cinema.hud_clean;
    // 1. Sync CG Scroll Cut-In
    if let Ok((mut node, mut bg)) = cg_root_q.single_mut() {
        if !modal_open
            && let Some(plate) = state.active_plate
            && state.cg_alpha > 0.02
        {
            node.display = Display::Flex;
            bg.0 = Color::srgba(0.04, 0.045, 0.06, 0.90 * state.cg_alpha);
            if let Ok(mut img) = img_q.single_mut() {
                img.image = assets.plates[plate as usize].clone();
                img.color = Color::srgba(1.0, 1.0, 1.0, state.cg_alpha);
            }
            let (title, verse) = plate.caption_zh();
            if let Ok(mut t) = cg_title_q.single_mut() {
                **t = title.to_owned();
            }
            if let Ok(mut v) = cg_verse_q.single_mut() {
                **v = verse.to_owned();
            }
        } else {
            node.display = Display::None;
        }
    }

    // 2. Sync Housing-Agency Archviz Inspection Card (Default Chinese + Live `[F11]` Switching + SSOT Gap Snapshot)
    if let Ok(mut node) = arch_root_q.single_mut() {
        let sim = &sim_res.0;
        if !modal_open && state.archviz_mode {
            node.display = Display::Flex;
            let progress_snap = jianghu_core::UnifiedProgressSnapshot::canonical();
            let room = sim.player.active_building.and_then(|bid| {
                state.archviz_report.lookup_room(
                    bid,
                    sim.player.floor_level,
                    sim.player.room_name_zh,
                )
            });
            let (hdr_text, body_text) =
                format_archviz_card(locale.0, &state.archviz_report, room, sim, &progress_snap);
            if let Ok(mut hdr) = arch_hdr_q.single_mut() {
                **hdr = hdr_text;
            }
            if let Ok(mut body) = arch_body_q.single_mut() {
                **body = body_text;
            }
        } else {
            node.display = Display::None;
        }
    }

    // 3. Sync Controller Gameplay & Time-Lapse Badge (hidden while modal menus or boss bar active!)
    let boss_active =
        sim_res.0.nearest_awake_boss(18_500).is_some() || sim_res.0.player.combo_hits > 0;
    if let Ok(mut node) = ctrl_root_q.single_mut() {
        if !modal_open
            && !boss_active
            && let Some(badge) = &state.controller_badge
        {
            node.display = Display::Flex;
            if let Ok(mut t) = ctrl_text_q.single_mut() {
                **t = badge.clone();
            }
        } else {
            node.display = Display::None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archviz_card_defaults_to_chinese_and_uses_ssot_without_hardcoded_percent() {
        let sim =
            jianghu_sim::SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        let report = audit_interior_archviz(&sim.scene);
        let snap = jianghu_core::UnifiedProgressSnapshot::canonical();
        let expected_prod =
            jianghu_core::CompletionRollup::fmt_pct_x10(snap.rollup.honest_overall_bps);
        let expected_geo = jianghu_core::CompletionRollup::fmt_pct_x10(snap.geo_coverage_bps);

        let (hdr_zh, body_zh) = format_archviz_card(
            jianghu_core::UiLocale::default(),
            &report,
            None,
            &sim,
            &snap,
        );
        assert!(hdr_zh.starts_with("建筑检视与城规运维"));
        assert!(body_zh.contains("元丰"));
        assert!(body_zh.contains(&expected_prod));
        assert!(body_zh.contains(&expected_geo));
        assert!(body_zh.contains("缺口总账"));

        let first_room = report.rooms.first();
        let (rhdr_zh, rbody_zh) =
            format_archviz_card(jianghu_core::UiLocale::Zh, &report, first_room, &sim, &snap);
        assert!(rhdr_zh.starts_with("建筑检视 · "));
        assert!(rbody_zh.contains(&expected_prod));

        let (hdr_en, body_en) =
            format_archviz_card(jianghu_core::UiLocale::En, &report, None, &sim, &snap);
        assert!(hdr_en.starts_with("ARCHVIZ Dev"));
        assert!(body_en.contains(&expected_prod));
    }
}
