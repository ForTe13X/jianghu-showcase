//! Shared boss / target meters, combo counter and directed caption.
use super::{
    ActiveUiLocale, HudHpEaseState, Palette, SHOWCASE_COLUMN_LEFT, SHOWCASE_COLUMN_WIDTH, SimRes,
    font_px, ink_shadow, set_text_if_changed,
};
use crate::{
    FrameSimDelta, character_ui::CharacterDrawerState, showcase::ShowcaseDirector,
    world_map::WorldMapState,
};
use bevy::prelude::*;
use jianghu_sim::AI_DEAD;

#[derive(Component)]
pub struct HudCaptionWrap;
#[derive(Component)]
pub struct HudCaptionText;
#[derive(Component)]
pub struct HudBossWrap;
#[derive(Component)]
pub struct HudBossRankText;
#[derive(Component)]
pub struct HudBossName;
#[derive(Component)]
pub struct HudBossEnrage;
#[derive(Component)]
pub struct HudBossHpPct;
#[derive(Component)]
pub struct HudBossCast;
#[derive(Component)]
pub struct HudBossHpGhost;
#[derive(Component)]
pub struct HudBossHpFill;
#[derive(Component)]
pub struct HudBossPostureFill;
#[derive(Component)]
pub struct HudBossCastTrack;
#[derive(Component)]
pub struct HudBossCastFill;
#[derive(Component)]
pub struct HudComboWrap;
#[derive(Component)]
pub struct HudComboCount;
#[derive(Component)]
pub struct HudComboRank;
#[derive(Component)]
pub struct HudComboTimerBar;

pub(super) fn spawn(root: &mut ChildSpawnerCommands, palette: &Palette, show_caption: bool) {
    let font = palette.title.clone();
    let ui_font = palette.ui.clone();
    let ivory = super::CREAM;
    let shadow = ink_shadow();
    if show_caption {
        root.spawn((
            HudCaptionWrap,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(18.0),
                left: Val::Percent(SHOWCASE_COLUMN_LEFT),
                width: Val::Percent(SHOWCASE_COLUMN_WIDTH),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.5)),
                border: UiRect::vertical(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.024, 0.030, 0.042, 0.64)),
            BorderColor::all(Color::srgba(0.88, 0.77, 0.54, 0.50)),
        ))
        .with_children(|cap| {
            cap.spawn((
                HudCaptionText,
                Text::new(""),
                font_px(&font, 12.6),
                TextColor(ivory),
                shadow,
            ));
        });
    }

    let boss_top = if show_caption { 54.0 } else { 20.0 };
    root.spawn((
        HudBossWrap,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(boss_top),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-224.0)),
            width: Val::Px(448.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.022, 0.028, 0.040, 0.82)),
        BorderColor::all(Color::srgba(0.90, 0.74, 0.44, 0.56)),
        Visibility::Hidden,
    ))
    .with_children(|bb| {
        bb.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.5),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(5.5), Val::Px(1.5)),
                        border: UiRect::all(Val::Px(0.8)),
                        border_radius: BorderRadius::all(Val::Px(2.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.56, 0.14, 0.11, 0.90)),
                    BorderColor::all(Color::srgba(0.98, 0.82, 0.44, 0.72)),
                ))
                .with_children(|rk| {
                    rk.spawn((
                        HudBossRankText,
                        Text::new("宗师首领"),
                        font_px(&ui_font, 8.8),
                        TextColor(Color::srgb(0.99, 0.92, 0.74)),
                    ));
                });
                left.spawn((
                    HudBossName,
                    Text::new(""),
                    font_px(&font, 12.8),
                    TextColor(ivory),
                    shadow,
                ));
                left.spawn((
                    HudBossEnrage,
                    Text::new("狂暴"),
                    font_px(&ui_font, 9.8),
                    TextColor(Color::srgb(0.99, 0.36, 0.24)),
                    shadow,
                    Visibility::Hidden,
                ));
            });
            row.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|right| {
                right.spawn((
                    HudBossCast,
                    Text::new(""),
                    font_px(&ui_font, 10.2),
                    TextColor(Color::srgb(0.99, 0.82, 0.38)),
                    shadow,
                ));
                right.spawn((
                    HudBossHpPct,
                    Text::new("100%"),
                    font_px(&ui_font, 10.6),
                    TextColor(Color::srgb(0.96, 0.92, 0.84)),
                    shadow,
                ));
            });
        });
        // Layered Boss HP Track: Trailing Champagne Ghost Ease + Crimson Fill + 25/50/75% Ticks
        bb.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(8.0),
                border: UiRect::all(Val::Px(0.8)),
                border_radius: BorderRadius::all(Val::Px(2.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.05, 0.05, 0.90)),
            BorderColor::all(Color::srgba(0.86, 0.72, 0.44, 0.38)),
        ))
        .with_children(|trk| {
            trk.spawn((
                HudBossHpGhost,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.96, 0.86, 0.56)),
            ));
            trk.spawn((
                HudBossHpFill,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.80, 0.17, 0.14)),
            ));
            for pct in [25.0f32, 50.0, 75.0] {
                trk.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(pct),
                        top: Val::Px(0.0),
                        width: Val::Px(1.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.04, 0.05, 0.58)),
                ));
            }
        });
        // Posture gauge
        bb.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(3.0),
                border_radius: BorderRadius::all(Val::Px(1.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.06, 0.07, 0.82)),
        ))
        .with_children(|ptrk| {
            ptrk.spawn((
                HudBossPostureFill,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.90, 0.72, 0.34)),
            ));
        });
        // Telegraph Cast Progress Bar (shown only while target is winding up a martial art)
        bb.spawn((
            HudBossCastTrack,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(3.0),
                border_radius: BorderRadius::all(Val::Px(1.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.07, 0.05, 0.04, 0.85)),
            Visibility::Hidden,
        ))
        .with_children(|ctrk| {
            ctrk.spawn((
                HudBossCastFill,
                Node {
                    width: Val::Percent(0.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.99, 0.74, 0.24)),
            ));
        });
    });

    root.spawn((
        HudComboWrap,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(39.0),
            right: Val::Px(32.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(3.0),
            ..default()
        },
        Visibility::Hidden,
    ))
    .with_children(|cw| {
        cw.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::FlexEnd,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|num_row| {
            num_row.spawn((
                HudComboCount,
                Text::new("2"),
                font_px(&font, 28.0),
                TextColor(ivory),
                shadow,
            ));
            num_row.spawn((
                Text::new("连"),
                font_px(&font, 11.5),
                TextColor(Color::srgb(0.95, 0.76, 0.40)),
                shadow,
            ));
        });
        cw.spawn((
            Node {
                width: Val::Px(54.0),
                height: Val::Px(1.8),
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.09, 0.11, 0.48)),
        ))
        .with_children(|trk| {
            trk.spawn((
                HudComboTimerBar,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.95, 0.78, 0.42, 0.88)),
            ));
        });
        cw.spawn((
            HudComboRank,
            Text::new("锋芒初露"),
            font_px(&font, 11.0),
            TextColor(Color::srgb(0.95, 0.84, 0.56)),
            shadow,
        ));
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_caption_and_combo(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    director: Option<Res<ShowcaseDirector>>,
    mut cap_q: Query<
        &mut Text,
        (
            With<HudCaptionText>,
            Without<HudComboCount>,
            Without<HudComboRank>,
        ),
    >,
    mut combo_vis_q: Query<&mut Visibility, With<HudComboWrap>>,
    mut combo_txt_q: Query<
        &mut Text,
        (
            With<HudComboCount>,
            Without<HudCaptionText>,
            Without<HudComboRank>,
        ),
    >,
    mut combo_rank_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<HudComboRank>,
            Without<HudCaptionText>,
            Without<HudComboCount>,
        ),
    >,
    mut combo_bar_q: Query<&mut Node, With<HudComboTimerBar>>,
) {
    if drawer.open {
        return;
    }
    let sim = &sim_res.0;
    if let Some(dir) = director
        && let Ok(mut txt) = cap_q.single_mut()
    {
        set_text_if_changed(&mut txt, dir.current_caption);
    }
    let hits = sim.player.combo_hits;
    let show_combo = hits >= 2;
    if let Ok(mut cv) = combo_vis_q.single_mut() {
        let want = if show_combo {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *cv != want {
            *cv = want;
        }
    }
    if show_combo {
        if let Ok(mut ct) = combo_txt_q.single_mut() {
            let next = hits.to_string();
            set_text_if_changed(&mut ct, &next);
        }
        if let Ok((mut rk, mut col)) = combo_rank_q.single_mut() {
            let (label, rgb) = if hits >= 50 {
                ("天下无双", Color::srgb(1.0, 0.84, 0.34))
            } else if hits >= 25 {
                ("剑意通玄", Color::srgb(0.98, 0.62, 0.32))
            } else if hits >= 10 {
                ("行云流水", Color::srgb(0.42, 0.90, 0.80))
            } else {
                ("锋芒初露", Color::srgb(0.94, 0.86, 0.66))
            };
            set_text_if_changed(&mut rk, label);
            col.0 = rgb;
        }
        if let Ok(mut bn) = combo_bar_q.single_mut() {
            let pct = (f32::from(sim.player.combo_timer) / 210.0 * 100.0).clamp(0.0, 100.0);
            bn.width = Val::Percent(pct);
        }
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_boss_bar_hud(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    locale: Res<ActiveUiLocale>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    mut ease: ResMut<HudHpEaseState>,
    mut wrap_q: Query<
        &mut Visibility,
        (
            With<HudBossWrap>,
            Without<HudBossEnrage>,
            Without<HudBossCastTrack>,
        ),
    >,
    mut texts_q: Query<(
        &mut Text,
        &mut TextColor,
        Option<&HudBossRankText>,
        Option<&HudBossName>,
        Option<&HudBossCast>,
        Option<&HudBossHpPct>,
    )>,
    mut enrage_q: Query<
        &mut Visibility,
        (
            With<HudBossEnrage>,
            Without<HudBossWrap>,
            Without<HudBossCastTrack>,
        ),
    >,
    mut bars_q: Query<(
        &mut Node,
        &mut BackgroundColor,
        Option<&HudBossHpGhost>,
        Option<&HudBossHpFill>,
        Option<&HudBossPostureFill>,
        Option<&HudBossCastFill>,
    )>,
    mut cast_track_q: Query<
        &mut Visibility,
        (
            With<HudBossCastTrack>,
            Without<HudBossWrap>,
            Without<HudBossEnrage>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let suppress = drawer.open
        || world_map.open
        || sim.agents.tier0_count >= 500
        || sim.player.floor_level > 0;

    // Resolve primary named boss OR nearest engaged hostile target during active combat
    struct TargetInfo {
        id: u32,
        is_boss: bool,
        name: String,
        hp: i32,
        max_hp: i32,
        posture: i32,
        enraged: bool,
        casting_zh: Option<&'static str>,
        cast_bps: u16,
    }
    let target = if suppress {
        None
    } else if let Some(b) = sim.nearest_awake_boss(18_500) {
        let act_suffix = if let Some(lb) = sim.wuxia_gauntlet.active_boss() {
            let orbs = sim.wuxia_gauntlet.act.focus_orbs();
            let dots = match orbs {
                0 => "○○○",
                1 => "●○○",
                2 => "●●○",
                _ => "●●●",
            };
            let phase_tag = format!("P{}/{}", lb.phase, lb.kind.max_phases());
            let ctr = if sim.wuxia_gauntlet.act.last_counter_flash_ticks > 0
                && !sim.wuxia_gauntlet.act.last_counter_zh.is_empty()
            {
                format!(" · {}", sim.wuxia_gauntlet.act.last_counter_zh)
            } else {
                String::new()
            };
            format!("  [{phase_tag} · 气势 {dots}{ctr}]")
        } else {
            String::new()
        };
        Some(TargetInfo {
            id: b.idx,
            is_boss: true,
            name: format!("{}  ·  {}{act_suffix}", b.title_zh, b.role_zh),
            hp: b.hp,
            max_hp: b.max_hp,
            posture: b.posture,
            enraged: b.enraged,
            casting_zh: b.casting_zh,
            cast_bps: b.cast_progress_bps,
        })
    } else if sim.player.combo_hits > 0 {
        let px = sim.player.x_mm;
        let pz = sim.player.z_mm;
        let max_d2 = 13_000i64 * 13_000i64;
        let mut best: Option<(i64, usize)> = None;
        for i in 0..sim.agents.tier0_count {
            if sim.agents.ai_state[i] == AI_DEAD
                || sim.agents.faction[i] != jianghu_core::Faction::BlackwindBandit as u8
            {
                continue;
            }
            let dx = i64::from(sim.agents.rel_x_mm[i] - px);
            let dz = i64::from(sim.agents.rel_z_mm[i] - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_d2 && best.is_none_or(|(bd, _)| d2 < bd) {
                best = Some((d2, i));
            }
        }
        best.map(|(_, i)| {
            let title = sim
                .agents
                .cold
                .get(&(i as u32))
                .map_or("绿林悍匪", |d| d.title_zh);
            TargetInfo {
                id: i as u32,
                is_boss: false,
                name: title.to_owned(),
                hp: i32::from(sim.agents.hp[i]).max(0),
                max_hp: i32::from(sim.agents.max_hp[i]).max(1),
                posture: 65,
                enraged: false,
                casting_zh: None,
                cast_bps: 0,
            }
        })
    } else {
        None
    };

    let Ok(mut wrap_vis) = wrap_q.single_mut() else {
        return;
    };
    let Some(t) = target else {
        *wrap_vis = Visibility::Hidden;
        ease.last_target_id = None;
        return;
    };
    *wrap_vis = Visibility::Inherited;

    let hp_pct = (t.hp as f32 / t.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
    let dt = dt_step.seconds.clamp(0.0, 0.1);
    if ease.last_target_id != Some(t.id) {
        ease.last_target_id = Some(t.id);
        ease.target.snap(hp_pct);
    } else {
        ease.target.advance(hp_pct, dt);
    }

    let en = locale.0 == jianghu_core::UiLocale::En;
    for (mut txt, mut col, rk, nm, ct, hp_p) in &mut texts_q {
        if rk.is_some() {
            txt.0 = match (t.is_boss, en) {
                (true, true) => "BOSS".to_owned(),
                (true, false) => "宗师首领".to_owned(),
                (false, true) => "FOE".to_owned(),
                (false, false) => "江湖强敌".to_owned(),
            };
        } else if nm.is_some() {
            txt.0 = t.name.clone();
        } else if hp_p.is_some() {
            txt.0 = format!("{:.0}%", hp_pct.ceil());
        } else if ct.is_some() {
            if let Some(skill_zh) = t.casting_zh {
                if t.cast_bps >= 7_000 {
                    txt.0 = if en {
                        format!("[{skill_zh}] RMB DEFLECT")
                    } else {
                        format!("【{skill_zh}】右键化解")
                    };
                    col.0 = Color::srgb(1.0, 0.88, 0.42);
                } else {
                    txt.0 = if en {
                        format!("Casting · {skill_zh}")
                    } else {
                        format!("蓄势 · {skill_zh}")
                    };
                    col.0 = Color::srgb(0.98, 0.56, 0.36);
                }
            } else {
                txt.0.clear();
            }
        }
    }
    if let Ok(mut ev) = enrage_q.single_mut() {
        *ev = if t.enraged {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut cv) = cast_track_q.single_mut() {
        *cv = if t.casting_zh.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (mut node, mut bg, is_ghost, is_hp, is_pos, is_cast) in &mut bars_q {
        if is_ghost.is_some() {
            node.width = Val::Percent(ease.target.value);
        } else if is_hp.is_some() {
            node.width = Val::Percent(hp_pct);
            bg.0 = if t.enraged {
                Color::srgb(0.94, 0.25, 0.12)
            } else {
                Color::srgb(0.80, 0.17, 0.14)
            };
        } else if is_pos.is_some() {
            node.width = Val::Percent(t.posture.clamp(0, 100) as f32);
        } else if is_cast.is_some() {
            let cp = (f32::from(t.cast_bps) / 100.0).clamp(0.0, 100.0);
            node.width = Val::Percent(cp);
            bg.0 = if t.cast_bps >= 7_000 {
                Color::srgb(1.0, 0.90, 0.42)
            } else {
                Color::srgb(0.96, 0.54, 0.24)
            };
        }
    }
}
