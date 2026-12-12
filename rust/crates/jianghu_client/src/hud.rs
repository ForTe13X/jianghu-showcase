//! Artistic modern Song-ink minimalist HUD (*Black Myth: Wukong* × *Where Winds Meet* ethos).
//!
//! Layout reserves ~86%+ of the frame for unobstructed world scenery & chromatic combat VFX:
//! - Top-left: bare cinnabar chop seal (`宋`) + ink-shadowed location typography + solar-hour
//!   sub-line + compact vermilion heat pips appearing only when wanted. Optional `[F3]` technical
//!   telemetry drawer stays hidden by default.
//! - Top-center (showcase only): whisper-thin editorial cinema ribbon framed solely by delicate
//!   champagne-gold top/bottom hairline rules.
//! - Bottom-left: borderless fading 2-line poetic rumor/action whisper perched cleanly over slender
//!   cinnabar HP (`5 px`) & celadon-jade Qi (`3 px`) vital hairlines + subtle uniform/stance mark.
//! - Bottom-right: modern minimalist 3-page × 3-slot Offering Deck (`86×42 px` obsidian glass tiles
//!   with left pigment hairlines, `dc` delay-cancel jade rim gleam, `蓄劲` golden focus border, and
//!   a razor `2.5 px` trigger charge line) anchored beside a circular `56×56 px` molten `绝学` seal.
//! - Center-right: pure calligraphic combo stamp revealed only while `combo_hits >= 2`.

use crate::{
    SimRes, actors::ActorMaterials, character_ui::CharacterDrawerState, showcase::ShowcaseDirector,
};
use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
};
use jianghu_sim::{
    RAGE_MAX_BPS,
    deck::{OFFERINGS_PER_PAGE, PAGE_COUNT},
};

const PAGE_LABELS_MIN: [&str; PAGE_COUNT] = ["一 锋刃", "二 五行", "三 擒拿"];
const SLOT_KEYS_MIN: [&str; OFFERINGS_PER_PAGE] = ["X", "Y", "B"];
const ULT_SIGILS: [&str; PAGE_COUNT] = ["剑", "焚", "雷"];

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

fn ink_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.8, 1.35),
        color: Color::srgba(0.0, 0.0, 0.0, 0.96),
    }
}

#[derive(Resource, Default)]
pub struct HudDebugState {
    pub visible: bool,
}

/// Live state for the **Elden Ring 4-Slot Cross-HUD (`十字御器槽`)** + **Soul Sacrifice Delta**
/// shoulder-hold modifier indicator (`LB`/`RB`).
#[derive(Resource, Default, Clone, Copy)]
pub struct EldenCrossState {
    /// Active cycled Menpai Ultimate (`0..6`: 天下无狗 / 飞龙在天 / 六脉神剑 / 中冲剑 / 少商剑 / 北斗天象).
    pub active_menpai_slot: u8,
    /// Active cycled Quick Elixir/Dish (`0..4`: 清蒸河鲤 / 灵芝回春丹 / 参茸暖身锅 / 清水囊).
    pub active_elixir_slot: u8,
    /// `true` while holding `Y` (Elden Ring Pouch modifier) or `LT` (quick-art cast).
    pub pouch_held: bool,
    /// `0` = none, `1` = LB held (Page III quick-cast), `2` = RB held (Page II quick-cast).
    pub shoulder_mod: u8,
}

pub const CROSS_MENPAI_NAMES: [&str; 6] = [
    "天下无狗",
    "飞龙在天",
    "六脉神剑",
    "中冲剑",
    "少商剑",
    "北斗天象",
];

pub const CROSS_MENPAI_RGB: [[f32; 3]; 6] = [
    [0.98, 0.78, 0.28],
    [0.96, 0.50, 0.22],
    [0.36, 0.84, 0.98],
    [0.44, 0.66, 0.98],
    [0.40, 0.92, 0.70],
    [0.78, 0.66, 0.98],
];

pub const CROSS_ELIXIR_NAMES: [&str; 4] = ["清蒸河鲤", "灵芝回春", "参茸暖锅", "行旅水囊"];

#[derive(Component)]
pub struct HudMainLayer;
#[derive(Component)]
pub struct HudDebugPanel;
#[derive(Component)]
pub struct HudDebugText;
#[derive(Component)]
pub struct HudPlaceTitle;
#[derive(Component)]
pub struct HudPlaceSub;
#[derive(Component)]
pub struct HudStatusChipWrap;
#[derive(Component)]
pub struct HudStatusChipText;
#[derive(Component)]
pub struct HudStatusChipBar;
#[derive(Component)]
pub struct HudWantedPip(pub u8);
#[derive(Component)]
pub struct HudCaptionWrap;
#[derive(Component)]
pub struct HudCaptionText;
#[derive(Component)]
pub struct HudBossWrap;
#[derive(Component)]
pub struct HudBossName;
#[derive(Component)]
pub struct HudBossEnrage;
#[derive(Component)]
pub struct HudBossCast;
#[derive(Component)]
pub struct HudBossHpFill;
#[derive(Component)]
pub struct HudBossPostureFill;
#[derive(Component)]
pub struct HudWhisperLine(pub usize);
#[derive(Component)]
pub struct HudBuildMark;
#[derive(Component)]
pub struct HudFuryPip(pub u8);
#[derive(Component)]
pub struct HudFuryPill;
#[derive(Component)]
pub struct HudEmpowerPill;
#[derive(Component)]
pub struct HudHpBar;
#[derive(Component)]
pub struct HudHpNum;
#[derive(Component)]
pub struct HudQiBar;
#[derive(Component)]
pub struct HudQiNum;
#[derive(Component)]
pub struct HudComboWrap;
#[derive(Component)]
pub struct HudComboCount;
#[derive(Component)]
pub struct HudComboRank;
#[derive(Component)]
pub struct HudComboTimerBar;
#[derive(Component)]
pub struct HudInteractWrap;
#[derive(Component)]
pub struct HudInteractText;
#[derive(Component)]
pub struct HudPageLabel(pub usize);
#[derive(Component)]
pub struct HudPageRule(pub usize);
#[derive(Component)]
pub struct HudSlotCard(pub usize);
#[derive(Component)]
pub struct HudSlotStripe(pub usize);
#[derive(Component)]
pub struct HudSlotTitle(pub usize);
#[derive(Component)]
pub struct HudSlotKey(pub usize);
#[derive(Component)]
pub struct HudChargeFill;
#[derive(Component)]
pub struct HudChargeHint;
#[derive(Component)]
pub struct HudRageRing;
#[derive(Component)]
pub struct HudRageFill;
#[derive(Component)]
pub struct HudRageSigil;
#[derive(Component)]
pub struct HudRageCaption;
#[derive(Component)]
pub struct HudLifePillsText;
#[derive(Component)]
pub struct HudCrossCard(pub u8); // 0=Up(Menpai), 1=Left(Stance), 2=Right(Weapon), 3=Down(Elixir)
#[derive(Component)]
pub struct HudCrossTitle(pub u8);
#[derive(Component)]
pub struct HudCrossStripe(pub u8);
#[derive(Component)]
pub struct HudShoulderBadge(pub u8); // 0=LB, 1=RB

#[allow(clippy::too_many_lines)]
pub fn spawn_hud(commands: &mut Commands, asset_server: &AssetServer, show_caption: bool) {
    commands.insert_resource(HudDebugState::default());
    commands.insert_resource(EldenCrossState::default());
    let font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ivory = Color::srgb(0.96, 0.94, 0.89);
    let parchment = Color::srgba(0.89, 0.85, 0.76, 0.86);
    let gold_soft = Color::srgba(0.88, 0.77, 0.54, 0.62);
    let cinnabar = Color::srgb(0.77, 0.21, 0.16);
    let shadow = ink_shadow();

    commands
        .spawn((
            HudMainLayer,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
        ))
        .with_children(|root| {
            // --- 1. Top-left: Bare poetic Song chop seal + location heading ---
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(20.0),
                    left: Val::Px(24.0),
                    padding: UiRect::axes(Val::Px(9.0), Val::Px(6.0)),
                    border: UiRect::left(Val::Px(1.5)),
                    border_radius: BorderRadius::right(Val::Px(3.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.5),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.022, 0.028, 0.036, 0.34)),
                BorderColor::all(Color::srgba(0.92, 0.80, 0.52, 0.42)),
            ))
            .with_children(|tl| {
                tl.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(9.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(cinnabar),
                        BorderColor::all(Color::srgba(0.96, 0.85, 0.56, 0.78)),
                    ))
                    .with_children(|seal| {
                        seal.spawn((Text::new("宋"), font_px(&font, 10.5), TextColor(ivory)));
                    });
                    row.spawn((
                        HudPlaceTitle,
                        Text::new("清河镇 · 长街"),
                        font_px(&font, 15.0),
                        TextColor(ivory),
                        shadow,
                    ));
                });
                // Whisper-fine champagne-gold filigree divider
                tl.spawn((
                    Node {
                        width: Val::Px(164.0),
                        height: Val::Px(1.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.92, 0.80, 0.52, 0.36)),
                ));

                tl.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    padding: UiRect::left(Val::Px(9.0)),
                    ..default()
                })
                .with_children(|sub| {
                    sub.spawn((
                        Node {
                            width: Val::Px(1.0),
                            height: Val::Px(10.0),
                            ..default()
                        },
                        BackgroundColor(gold_soft),
                    ));
                    sub.spawn((
                        HudPlaceSub,
                        Text::new("晴昼 · 申时"),
                        font_px(&font, 10.0),
                        TextColor(parchment),
                        shadow,
                    ));
                    sub.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(4.0),
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    })
                    .with_children(|pips| {
                        for lvl in 1..=4u8 {
                            pips.spawn((
                                HudWantedPip(lvl),
                                Node {
                                    width: Val::Px(5.5),
                                    height: Val::Px(5.5),
                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.92, 0.28, 0.21)),
                                Visibility::Hidden,
                            ));
                        }
                    });
                });

                // Contextual ambient raid / puzzle / museum status chip (hidden on serene opening streets)
                tl.spawn((
                    HudStatusChipWrap,
                    Node {
                        margin: UiRect::top(Val::Px(3.0)),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                        border: UiRect::left(Val::Px(2.0)),
                        border_radius: BorderRadius::right(Val::Px(2.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.022, 0.028, 0.040, 0.74)),
                    BorderColor::all(Color::srgba(0.92, 0.78, 0.44, 0.86)),
                    HudStatusChipBar,
                    Visibility::Hidden,
                ))
                .with_children(|chip| {
                    chip.spawn((
                        HudStatusChipText,
                        Text::new(""),
                        font_px(&font, 9.2),
                        TextColor(Color::srgb(0.96, 0.89, 0.72)),
                        shadow,
                    ));
                });

                // Optional [F3] technical telemetry capsule (hidden by default)
                tl.spawn((
                    HudDebugPanel,
                    Node {
                        margin: UiRect::top(Val::Px(6.0)),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                        border: UiRect::left(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.04, 0.05, 0.62)),
                    BorderColor::all(gold_soft),
                    Visibility::Hidden,
                ))
                .with_children(|dbg| {
                    dbg.spawn((
                        HudDebugText,
                        Text::new(""),
                        font_px(&font, 9.5),
                        TextColor(parchment),
                    ));
                });
            });

            // --- 2. Top-center: Delicate cinema chapter line (showcase recordings only) ---
            if show_caption {
                root.spawn((
                    HudCaptionWrap,
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(19.0),
                        left: Val::Percent(50.0),
                        margin: UiRect::left(Val::Px(-220.0)),
                        width: Val::Px(440.0),
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(5.0)),
                        border: UiRect::vertical(Val::Px(1.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.028, 0.035, 0.046, 0.54)),
                    BorderColor::all(Color::srgba(0.88, 0.77, 0.54, 0.42)),
                ))
                .with_children(|cap| {
                    cap.spawn((
                        HudCaptionText,
                        Text::new(""),
                        font_px(&font, 11.0),
                        TextColor(ivory),
                        shadow,
                    ));
                });
            }

            // --- 2b. Top-center: Minimalist Song-ink Raid Boss HP / Posture / Telegraph hairline ---
            let boss_top = if show_caption { 54.0 } else { 20.0 };
            root.spawn((
                HudBossWrap,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(boss_top),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-208.0)),
                    width: Val::Px(416.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.5),
                    border: UiRect::bottom(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.022, 0.028, 0.040, 0.70)),
                BorderColor::all(Color::srgba(0.86, 0.68, 0.42, 0.38)),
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
                        column_gap: Val::Px(7.0),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            HudBossName,
                            Text::new(""),
                            font_px(&font, 11.4),
                            TextColor(ivory),
                            shadow,
                        ));
                        left.spawn((
                            HudBossEnrage,
                            Text::new("狂暴"),
                            font_px(&font, 8.8),
                            TextColor(Color::srgb(0.98, 0.34, 0.24)),
                            shadow,
                            Visibility::Hidden,
                        ));
                    });
                    row.spawn((
                        HudBossCast,
                        Text::new(""),
                        font_px(&font, 9.5),
                        TextColor(Color::srgb(0.98, 0.78, 0.40)),
                        shadow,
                    ));
                });
                bb.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(5.2),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.05, 0.05, 0.86)),
                ))
                .with_children(|trk| {
                    trk.spawn((
                        HudBossHpFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.76, 0.16, 0.14)),
                    ));
                });
                bb.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(2.4),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.06, 0.07, 0.78)),
                ))
                .with_children(|ptrk| {
                    ptrk.spawn((
                        HudBossPostureFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.88, 0.70, 0.34)),
                    ));
                });
            });

            // --- 3. Center-right: Pure typographic floating combo stamp + rank epithet + decay hairline ---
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
                    font_px(&font, 9.2),
                    TextColor(Color::srgb(0.95, 0.84, 0.56)),
                    shadow,
                ));
            });

            // --- 4. Bottom-left: Elden Ring 4-Slot Cross-HUD (`十字御器槽`) + Poetic Whispers & Vital Hairlines ---
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(22.0),
                left: Val::Px(24.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                column_gap: Val::Px(14.0),
                ..default()
            })
            .with_children(|bl_row| {
                // 4a. Elden Ring 4-Slot Diamond Cross-HUD (`十字御器槽`) in Tale of Wuxia ink-lacquer style
                let spawn_cross_tile = |parent: &mut ChildSpawnerCommands,
                                        slot: u8,
                                        arrow: &str,
                                        init_txt: &str,
                                        accent: Color| {
                    parent
                        .spawn((
                            HudCrossCard(slot),
                            Node {
                                width: Val::Px(74.0),
                                height: Val::Px(32.0),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(2.5)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Stretch,
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.062, 0.052, 0.044, 0.78)),
                            BorderColor::all(Color::srgba(0.86, 0.72, 0.44, 0.44)),
                        ))
                        .with_children(|c| {
                            c.spawn((
                                HudCrossStripe(slot),
                                Node {
                                    width: Val::Px(2.5),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(accent),
                            ));
                            c.spawn(Node {
                                flex_grow: 1.0,
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(2.5)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            })
                            .with_children(|inn| {
                                inn.spawn((
                                    Text::new(arrow),
                                    font_px(&font, 7.6),
                                    TextColor(Color::srgba(0.90, 0.78, 0.48, 0.90)),
                                ));
                                inn.spawn((
                                    HudCrossTitle(slot),
                                    Text::new(init_txt),
                                    font_px(&font, 9.6),
                                    TextColor(ivory),
                                    shadow,
                                ));
                            });
                        });
                };

                bl_row
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(3.5),
                        ..default()
                    })
                    .with_children(|cross| {
                        // Top (`↑`): Menpai Ultimate / Heart-Method Art
                        spawn_cross_tile(
                            cross,
                            0,
                            "↑ 绝学",
                            "天下无狗",
                            Color::srgb(0.98, 0.78, 0.28),
                        );
                        // Middle row (`←` Stance + Center D-Pad Compass + `→` Weapon)
                        cross
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|mid| {
                                spawn_cross_tile(
                                    mid,
                                    1,
                                    "← 经脉",
                                    "衡脉",
                                    Color::srgb(0.32, 0.84, 0.78),
                                );
                                mid.spawn((
                                    Node {
                                        width: Val::Px(16.0),
                                        height: Val::Px(16.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(8.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.08, 0.068, 0.056, 0.84)),
                                    BorderColor::all(Color::srgba(0.86, 0.72, 0.44, 0.56)),
                                ))
                                .with_children(|hub| {
                                    hub.spawn((
                                        Text::new("十"),
                                        font_px(&font, 8.2),
                                        TextColor(Color::srgb(0.92, 0.80, 0.50)),
                                    ));
                                });
                                spawn_cross_tile(
                                    mid,
                                    2,
                                    "→ 兵刃",
                                    "长剑",
                                    Color::srgb(0.86, 0.34, 0.24),
                                );
                            });
                        // Bottom (`↓`): Quick Elixir / Dish
                        spawn_cross_tile(
                            cross,
                            3,
                            "↓ 丹食",
                            "行旅水囊",
                            Color::srgb(0.42, 0.86, 0.54),
                        );
                    });

                // 4b. Whispers, uniform/stance & HP/Qi vital ribbons
                bl_row
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.5),
                        ..default()
                    })
                    .with_children(|bl| {
                // Two quiet floating whispers resting on a soft smoke veil for crisp daylight readability
                bl.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.5),
                        margin: UiRect::bottom(Val::Px(3.0)),
                        padding: UiRect::axes(Val::Px(7.0), Val::Px(3.5)),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        max_width: Val::Px(348.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.025, 0.030, 0.038, 0.38)),
                ))
                .with_children(|feed| {
                    for line_idx in 0..2usize {
                        feed.spawn((
                            HudWhisperLine(line_idx),
                            Text::new(""),
                            font_px(&font, 9.5),
                            TextColor(parchment),
                            shadow,
                        ));
                    }
                });

                // Subtle uniform · stance line + segmented `怒火` ember pips + dynamic combat state gleams
                bl.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|meta| {
                    meta.spawn((
                        HudBuildMark,
                        Text::new("行者布衣 · 衡脉"),
                        font_px(&font, 10.0),
                        TextColor(parchment),
                        shadow,
                    ));
                    meta.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|pips| {
                        for idx in 0..8u8 {
                            pips.spawn((
                                HudFuryPip(idx),
                                Node {
                                    width: Val::Px(5.0),
                                    height: Val::Px(3.6),
                                    border_radius: BorderRadius::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.98, 0.56, 0.24)),
                                Visibility::Hidden,
                            ));
                        }
                    });
                    meta.spawn((
                        HudFuryPill,
                        Text::new(""),
                        font_px(&font, 9.0),
                        TextColor(Color::srgb(0.98, 0.62, 0.30)),
                        shadow,
                        Visibility::Hidden,
                    ));
                    meta.spawn((
                        HudEmpowerPill,
                        Text::new("蓄劲"),
                        font_px(&font, 9.5),
                        TextColor(Color::srgb(0.98, 0.84, 0.38)),
                        shadow,
                        Visibility::Hidden,
                    ));
                });

                // Slender cinnabar HP hairline ribbon + crisp tabular HP readout
                bl.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|hp_row| {
                    hp_row
                        .spawn((
                            Node {
                                width: Val::Px(224.0),
                                height: Val::Px(6.2),
                                border: UiRect::all(Val::Px(0.9)),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.036, 0.042, 0.052, 0.72)),
                            BorderColor::all(Color::srgba(0.88, 0.77, 0.54, 0.42)),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                HudHpBar,
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.82, 0.22, 0.18)),
                            ));
                        });
                    hp_row.spawn((
                        HudHpNum,
                        Text::new("600/600"),
                        font_px(&font, 8.8),
                        TextColor(Color::srgba(0.95, 0.92, 0.86, 0.86)),
                        shadow,
                    ));
                });

                // Narrower celadon-jade Qi breath ribbon + crisp Qi readout tucked delicately beneath
                bl.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|qi_row| {
                    qi_row
                        .spawn((
                            Node {
                                width: Val::Px(176.0),
                                height: Val::Px(3.6),
                                border_radius: BorderRadius::all(Val::Px(1.5)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.036, 0.052, 0.060, 0.68)),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                HudQiBar,
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.28, 0.80, 0.72)),
                            ));
                        });
                    qi_row.spawn((
                        HudQiNum,
                        Text::new("180"),
                        font_px(&font, 8.4),
                        TextColor(Color::srgba(0.68, 0.90, 0.86, 0.84)),
                        shadow,
                    ));
                });

                // M17 Song copper ledger & active culinary/lodging/case micro-emblems
                bl.spawn((
                    HudLifePillsText,
                    Text::new("5800文"),
                    font_px(&font, 8.6),
                    TextColor(Color::srgba(0.95, 0.85, 0.56, 0.92)),
                    shadow,
                ));
                    });
            });

            // --- 5. Bottom-right: Minimalist Offering Deck Trio + Sculptural Circular `绝学` Seal ---
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(20.0),
                right: Val::Px(26.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                column_gap: Val::Px(14.0),
                ..default()
            })
            .with_children(|br| {
                // Left column: contextual nearby chest prompt + page tabs + 3 slim obsidian tiles + charge bar
                br.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: Val::Px(5.5),
                    ..default()
                })
                .with_children(|deck| {
                    // Contextual vault/chest interaction capsule (shown only within 4.2 m of an unopened chest)
                    deck.spawn((
                        HudInteractWrap,
                        Node {
                            align_self: AlignSelf::FlexEnd,
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.032, 0.038, 0.050, 0.78)),
                        BorderColor::all(Color::srgba(0.96, 0.82, 0.44, 0.72)),
                        Visibility::Hidden,
                    ))
                    .with_children(|ip| {
                        ip.spawn((
                            HudInteractText,
                            Text::new(""),
                            font_px(&font, 9.6),
                            TextColor(Color::srgb(0.98, 0.88, 0.56)),
                            shadow,
                        ));
                    });

                    // Soul Sacrifice Delta Page strip (`[LB] 一 锋刃 · 二 五行 · 三 擒拿 [RB]`) on warm ink backing
                    deck.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::FlexEnd,
                            align_items: AlignItems::Center,
                            align_self: AlignSelf::FlexEnd,
                            column_gap: Val::Px(10.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(2.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.062, 0.052, 0.044, 0.68)),
                        BorderColor::all(Color::srgba(0.86, 0.72, 0.44, 0.32)),
                    ))
                    .with_children(|tabs| {
                        tabs.spawn((
                            HudShoulderBadge(0),
                            Node {
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.14, 0.11, 0.09, 0.88)),
                            BorderColor::all(Color::srgba(0.88, 0.74, 0.46, 0.56)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new("LB"),
                                font_px(&font, 8.2),
                                TextColor(Color::srgb(0.92, 0.80, 0.50)),
                            ));
                        });
                        for (page, label) in PAGE_LABELS_MIN.iter().enumerate() {
                            tabs.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(2.5),
                                ..default()
                            })
                            .with_children(|t| {
                                t.spawn((
                                    HudPageLabel(page),
                                    Text::new(*label),
                                    font_px(&font, 10.0),
                                    TextColor(ivory),
                                    shadow,
                                ));
                                t.spawn((
                                    HudPageRule(page),
                                    Node {
                                        width: Val::Px(26.0),
                                        height: Val::Px(1.5),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.92, 0.79, 0.50, 0.90)),
                                ));
                            });
                        }
                        tabs.spawn((
                            HudShoulderBadge(1),
                            Node {
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.14, 0.11, 0.09, 0.88)),
                            BorderColor::all(Color::srgba(0.88, 0.74, 0.46, 0.56)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new("RB"),
                                font_px(&font, 8.2),
                                TextColor(Color::srgb(0.92, 0.80, 0.50)),
                            ));
                        });
                    });

                    // Three sleek translucent obsidian Offering tiles
                    deck.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for (slot, key_ch) in SLOT_KEYS_MIN.iter().enumerate() {
                            row.spawn((
                                HudSlotCard(slot),
                                Node {
                                    width: Val::Px(92.0),
                                    height: Val::Px(44.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(2.5)),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Stretch,
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.032, 0.042, 0.054, 0.68)),
                                BorderColor::all(Color::srgba(0.85, 0.75, 0.54, 0.28)),
                            ))
                            .with_children(|card| {
                                card.spawn((
                                    HudSlotStripe(slot),
                                    Node {
                                        width: Val::Px(2.5),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.24, 0.84, 0.72)),
                                ));
                                card.spawn(Node {
                                    flex_grow: 1.0,
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|inner| {
                                    inner.spawn((
                                        HudSlotTitle(slot),
                                        Text::new(""),
                                        font_px(&font, 11.5),
                                        TextColor(ivory),
                                    ));
                                    inner.spawn((
                                        HudSlotKey(slot),
                                        Text::new(*key_ch),
                                        font_px(&font, 9.0),
                                        TextColor(Color::srgba(0.82, 0.78, 0.68, 0.72)),
                                    ));
                                });
                            });
                        }
                    });

                    // Razor 2.5 px trigger charge fill line
                    deck.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(2.5),
                            border_radius: BorderRadius::all(Val::Px(1.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.06, 0.075, 0.09, 0.55)),
                    ))
                    .with_children(|tr| {
                        tr.spawn((
                            HudChargeFill,
                            Node {
                                width: Val::Percent(0.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.32, 0.88, 0.78)),
                        ));
                    });

                    // Controller-first Soul Sacrifice Delta × Elden Ring × Tianlong Babu footer whisper
                    deck.spawn((
                        HudChargeHint,
                        Text::new("LB/RB 魂献翻页 · X/Y/B 择诀 · RT 蓄力释放 · 十字键 法环御器 · Start/C 侠客行卷"),
                        font_px(&font, 8.3),
                        TextColor(Color::srgba(0.95, 0.92, 0.86, 0.82)),
                        TextLayout::new(Justify::Right, LineBreak::NoWrap),
                        shadow,
                    ));
                });

                // Right adjacent: Sculptural Song lacquer chop seal (`印`) for the `绝学` Rage Gauge
                br.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    margin: UiRect::bottom(Val::Px(2.0)),
                    ..default()
                })
                .with_children(|seal_col| {
                    seal_col
                        .spawn((
                            HudRageRing,
                            Node {
                                width: Val::Px(54.0),
                                height: Val::Px(54.0),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                overflow: Overflow::clip(),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.036, 0.042, 0.054, 0.76)),
                            BorderColor::all(Color::srgba(0.88, 0.76, 0.50, 0.64)),
                        ))
                        .with_children(|ring| {
                            ring.spawn((
                                HudRageFill,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(1.5),
                                    right: Val::Px(1.5),
                                    bottom: Val::Px(1.5),
                                    height: Val::Percent(8.0),
                                    border_radius: BorderRadius::all(Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.76, 0.24, 0.16, 0.86)),
                            ));
                            ring.spawn((
                                HudRageSigil,
                                Text::new("剑"),
                                font_px(&font, 20.0),
                                TextColor(ivory),
                                shadow,
                            ));
                        });
                    seal_col.spawn((
                        HudRageCaption,
                        Text::new("8%"),
                        font_px(&font, 8.8),
                        TextColor(Color::srgb(0.95, 0.91, 0.82)),
                        shadow,
                    ));
                });
            });
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_panels(
    sim_res: Res<SimRes>,
    actor_res: Res<ActorMaterials>,
    dbg_state: Res<HudDebugState>,
    drawer: Res<CharacterDrawerState>,
    fps_res: Res<crate::PerfCounter>,
    mut main_vis_q: Query<
        &mut Visibility,
        (
            With<HudMainLayer>,
            Without<HudDebugPanel>,
            Without<HudWantedPip>,
        ),
    >,
    mut place_q: Query<
        &mut Text,
        (
            With<HudPlaceTitle>,
            Without<HudPlaceSub>,
            Without<HudDebugText>,
            Without<HudWhisperLine>,
        ),
    >,
    mut sub_q: Query<
        &mut Text,
        (
            With<HudPlaceSub>,
            Without<HudPlaceTitle>,
            Without<HudDebugText>,
            Without<HudWhisperLine>,
        ),
    >,
    mut pip_q: Query<
        (&HudWantedPip, &mut Visibility),
        (Without<HudMainLayer>, Without<HudDebugPanel>),
    >,
    mut dbg_vis_q: Query<
        &mut Visibility,
        (
            With<HudDebugPanel>,
            Without<HudMainLayer>,
            Without<HudWantedPip>,
        ),
    >,
    mut dbg_txt_q: Query<
        &mut Text,
        (
            With<HudDebugText>,
            Without<HudPlaceTitle>,
            Without<HudPlaceSub>,
            Without<HudWhisperLine>,
        ),
    >,
    mut whisper_q: Query<
        (&HudWhisperLine, &mut Text, &mut TextColor),
        (
            Without<HudPlaceTitle>,
            Without<HudPlaceSub>,
            Without<HudDebugText>,
        ),
    >,
) {
    if let Ok(mut mv) = main_vis_q.single_mut() {
        *mv = if drawer.open {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    if drawer.open {
        return;
    }
    let sim = &sim_res.0;
    let dist = sim.scene.district_at(sim.player.x_mm, sim.player.z_mm);
    if let Ok(mut txt) = place_q.single_mut() {
        txt.0 = if dist.id.starts_with("district.raid.") {
            format!("{} · 第{}重", dist.name_zh, sim.raid_tier)
        } else {
            format!(
                "{} · {}",
                sim.active_region.name_zh(),
                sim.player.room_name_zh
            )
        };
    }
    let hour_zh = sim.solar_shichen_zh();
    let space_zh = if let Some(bid) = sim.player.active_building {
        let total_floors = sim.scene.building_floors_count(bid);
        if total_floors > 1 {
            match sim.player.floor_level {
                2 => "室内 · 三层",
                1 => "室内 · 二层",
                _ => "室内 · 一层",
            }
        } else {
            "室内"
        }
    } else {
        sim.active_region.circuit_zh()
    };
    if let Ok(mut txt) = sub_q.single_mut() {
        txt.0 = format!("第{}日 · {hour_zh}  ·  {space_zh}", sim.day_count);
    }
    let stars = sim.wanted_stars();
    for (pip, mut vis) in &mut pip_q {
        *vis = if pip.0 <= stars {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut dv) = dbg_vis_q.single_mut() {
        *dv = if dbg_state.visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if dbg_state.visible
        && let Ok(mut dt) = dbg_txt_q.single_mut()
    {
        let m = sim.metrics();
        dt.0 = format!(
            "{} 人  L0:{} L1:{} L2:{}  {}us  {:.0}FPS  #{}",
            m.total_agents,
            actor_res.lod_counts[0],
            actor_res.lod_counts[1],
            actor_res.lod_counts[2],
            m.last_step_us,
            fps_res.fps,
            sim.state_hash().short_hex()
        );
    }

    let recent: Vec<&jianghu_sim::CombatLogEntry> = sim.log.iter().rev().take(2).rev().collect();
    for (line, mut txt, mut col) in &mut whisper_q {
        if let Some(entry) = recent.get(line.0) {
            let age = sim.tick.saturating_sub(entry.tick);
            let fade = if age > 320 {
                (1.0 - (age - 320) as f32 / 140.0).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let tier_alpha = if line.0 + 1 == recent.len() {
                0.88
            } else {
                0.46
            };
            txt.0 = entry.text.clone();
            col.0 = Color::srgba(
                entry.accent_rgb[0] * 0.45 + 0.55,
                entry.accent_rgb[1] * 0.45 + 0.52,
                entry.accent_rgb[2] * 0.45 + 0.46,
                fade * tier_alpha,
            );
        } else {
            txt.0.clear();
        }
    }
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
        txt.0 = dir.current_caption.to_owned();
    }
    let hits = sim.player.combo_hits;
    let show_combo = hits >= 2;
    if let Ok(mut cv) = combo_vis_q.single_mut() {
        *cv = if show_combo {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if show_combo {
        if let Ok(mut ct) = combo_txt_q.single_mut() {
            ct.0 = hits.to_string();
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
            rk.0 = label.to_owned();
            col.0 = rgb;
        }
        if let Ok(mut bn) = combo_bar_q.single_mut() {
            let pct = (f32::from(sim.player.combo_timer) / 210.0 * 100.0).clamp(0.0, 100.0);
            bn.width = Val::Percent(pct);
        }
    }
}

/// Updates M11 modern minimalist HUD vital numerals, segmented `怒火` pips, contextual raid/puzzle
/// status chip, and nearby treasure chest prompt while keeping Bevy query tuples compact.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_vitals_and_context(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut hp_num_q: Query<
        &mut Text,
        (
            With<HudHpNum>,
            Without<HudQiNum>,
            Without<HudStatusChipText>,
            Without<HudInteractText>,
        ),
    >,
    mut qi_num_q: Query<
        &mut Text,
        (
            With<HudQiNum>,
            Without<HudHpNum>,
            Without<HudStatusChipText>,
            Without<HudInteractText>,
        ),
    >,
    mut fury_pip_q: Query<
        (&HudFuryPip, &mut Visibility, &mut BackgroundColor),
        (Without<HudStatusChipWrap>, Without<HudInteractWrap>),
    >,
    mut chip_wrap_q: Query<
        (&mut Visibility, &mut BorderColor),
        (
            With<HudStatusChipWrap>,
            Without<HudFuryPip>,
            Without<HudInteractWrap>,
        ),
    >,
    mut chip_txt_q: Query<
        &mut Text,
        (
            With<HudStatusChipText>,
            Without<HudHpNum>,
            Without<HudQiNum>,
            Without<HudInteractText>,
        ),
    >,
    mut interact_wrap_q: Query<
        (&mut Visibility, &mut BorderColor),
        (
            With<HudInteractWrap>,
            Without<HudFuryPip>,
            Without<HudStatusChipWrap>,
        ),
    >,
    mut interact_txt_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<HudInteractText>,
            Without<HudHpNum>,
            Without<HudQiNum>,
            Without<HudStatusChipText>,
        ),
    >,
) {
    if drawer.open {
        return;
    }
    let sim = &sim_res.0;
    if let Ok(mut hn) = hp_num_q.single_mut() {
        hn.0 = format!("{}/{}", sim.player.hp.max(0), sim.player.max_hp);
    }
    if let Ok(mut qn) = qi_num_q.single_mut() {
        qn.0 = format!("{}", (sim.player.qi_x10 / 10).max(0));
    }
    let stacks = sim.player.fury_ramp_stacks;
    for (pip, mut vis, mut bg) in &mut fury_pip_q {
        if stacks == 0 {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Inherited;
            bg.0 = if pip.0 < stacks {
                if stacks >= 6 {
                    Color::srgb(1.0, 0.78, 0.30)
                } else {
                    Color::srgb(0.96, 0.44, 0.20)
                }
            } else {
                Color::srgba(0.24, 0.22, 0.20, 0.48)
            };
        }
    }

    // Contextual top-left status chip (suppressed on calm opening streets & crowd stress mode)
    let suppress_chip = sim.agents.tier0_count >= 500;
    let active_bldg_name = sim.player.active_building.and_then(|bid| {
        sim.scene
            .buildings
            .iter()
            .find(|b| b.id == bid)
            .map(|b| b.name_zh)
    });
    let chip_data: Option<(String, Color)> = if suppress_chip {
        None
    } else if sim.player.active_activity != jianghu_core::ActivityKind::None {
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
    } else if sim.active_region == jianghu_world::WorldRegionId::BianjingMetro {
        let tag = if active_bldg_name == Some("汴京 · 樊楼") {
            format!("三层樊楼 · 第{}层", sim.player.floor_level + 1)
        } else {
            "东京大都".to_owned()
        };
        Some((
            format!("{tag} · 汴京御街 · {}", sim.player.room_name_zh),
            Color::srgba(0.96, 0.78, 0.36, 0.90),
        ))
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
    };
    if let Ok((mut vis, mut border)) = chip_wrap_q.single_mut() {
        if let Some((text, col)) = chip_data {
            *vis = Visibility::Inherited;
            *border = BorderColor::all(col);
            if let Ok(mut ct) = chip_txt_q.single_mut() {
                ct.0 = text;
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Contextual nearby interact prompt (chests, gatherable herbs/fish/ores, inn beds, wayposts)
    let prompt = if suppress_chip {
        None
    } else {
        sim.nearby_interact_prompt()
    };
    if let Ok((mut vis, mut border)) = interact_wrap_q.single_mut() {
        if let Some((sealed, label)) = prompt {
            *vis = Visibility::Inherited;
            if sealed {
                *border = BorderColor::all(Color::srgba(0.96, 0.36, 0.24, 0.84));
                if let Ok((mut tx, mut tc)) = interact_txt_q.single_mut() {
                    tx.0 = label;
                    tc.0 = Color::srgb(0.98, 0.56, 0.42);
                }
            } else {
                *border = BorderColor::all(Color::srgba(0.98, 0.82, 0.42, 0.88));
                if let Ok((mut tx, mut tc)) = interact_txt_q.single_mut() {
                    tx.0 = label;
                    tc.0 = Color::srgb(0.99, 0.90, 0.58);
                }
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_deck(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut hp_bar_q: Query<
        &mut Node,
        (
            With<HudHpBar>,
            Without<HudQiBar>,
            Without<HudChargeFill>,
            Without<HudRageFill>,
        ),
    >,
    mut qi_bar_q: Query<
        &mut Node,
        (
            With<HudQiBar>,
            Without<HudHpBar>,
            Without<HudChargeFill>,
            Without<HudRageFill>,
        ),
    >,
    mut build_q: Query<
        &mut Text,
        (
            With<HudBuildMark>,
            Without<HudFuryPill>,
            Without<HudPageLabel>,
            Without<HudSlotTitle>,
            Without<HudSlotKey>,
            Without<HudChargeHint>,
            Without<HudRageSigil>,
            Without<HudRageCaption>,
        ),
    >,
    mut fury_q: Query<
        (&mut Text, &mut Visibility),
        (
            With<HudFuryPill>,
            Without<HudEmpowerPill>,
            Without<HudBuildMark>,
            Without<HudPageLabel>,
            Without<HudSlotTitle>,
            Without<HudSlotKey>,
            Without<HudChargeHint>,
            Without<HudRageSigil>,
            Without<HudRageCaption>,
        ),
    >,
    mut emp_q: Query<&mut Visibility, (With<HudEmpowerPill>, Without<HudFuryPill>)>,
    mut page_lbl_q: Query<
        (&HudPageLabel, &mut TextColor),
        (Without<HudSlotKey>, Without<HudRageCaption>),
    >,
    mut page_rule_q: Query<
        (&HudPageRule, &mut BackgroundColor),
        (
            Without<HudSlotCard>,
            Without<HudSlotStripe>,
            Without<HudChargeFill>,
            Without<HudRageFill>,
            Without<HudRageRing>,
        ),
    >,
    mut cards_q: Query<
        (&HudSlotCard, &mut BackgroundColor, &mut BorderColor),
        (
            Without<HudPageRule>,
            Without<HudSlotStripe>,
            Without<HudChargeFill>,
            Without<HudRageFill>,
            Without<HudRageRing>,
        ),
    >,
    mut stripes_q: Query<
        (&HudSlotStripe, &mut BackgroundColor),
        (
            Without<HudPageRule>,
            Without<HudSlotCard>,
            Without<HudChargeFill>,
            Without<HudRageFill>,
            Without<HudRageRing>,
        ),
    >,
    mut titles_q: Query<
        (&HudSlotTitle, &mut Text),
        (
            Without<HudBuildMark>,
            Without<HudFuryPill>,
            Without<HudPageLabel>,
            Without<HudSlotKey>,
            Without<HudChargeHint>,
            Without<HudRageSigil>,
            Without<HudRageCaption>,
        ),
    >,
    mut keys_q: Query<
        (&HudSlotKey, &mut Text),
        (
            Without<HudBuildMark>,
            Without<HudFuryPill>,
            Without<HudPageLabel>,
            Without<HudSlotTitle>,
            Without<HudChargeHint>,
            Without<HudRageSigil>,
            Without<HudRageCaption>,
        ),
    >,
    mut charge_fill_q: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<HudChargeFill>,
            Without<HudHpBar>,
            Without<HudQiBar>,
            Without<HudRageFill>,
            Without<HudPageRule>,
            Without<HudSlotCard>,
            Without<HudSlotStripe>,
            Without<HudRageRing>,
        ),
    >,
    mut hint_q: Query<
        &mut Text,
        (
            With<HudChargeHint>,
            Without<HudBuildMark>,
            Without<HudFuryPill>,
            Without<HudPageLabel>,
            Without<HudSlotTitle>,
            Without<HudSlotKey>,
            Without<HudRageSigil>,
            Without<HudRageCaption>,
        ),
    >,
) {
    if drawer.open {
        return;
    }
    let sim = &sim_res.0;
    if let Ok(mut node) = hp_bar_q.single_mut() {
        let pct =
            (sim.player.hp as f32 / sim.player.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
        node.width = Val::Percent(pct);
    }
    if let Ok(mut node) = qi_bar_q.single_mut() {
        let pct = (sim.player.qi_x10 as f32 / sim.player.max_qi_x10.max(1) as f32 * 100.0)
            .clamp(0.0, 100.0);
        node.width = Val::Percent(pct);
    }
    if let Ok(mut txt) = build_q.single_mut() {
        let mount_tag = sim
            .player
            .mounted_horse_idx
            .and_then(|hi| sim.horse_mounts.get(hi as usize))
            .map(|h| format!(" · 策马【{}】", h.name_zh))
            .unwrap_or_default();
        txt.0 = format!(
            "{} · {} · {} · {}{mount_tag}",
            sim.hero_build.menpai.name_zh(),
            sim.hero_build.weapon_class.short_zh(),
            sim.hero_build.uniform.name_zh(),
            sim.hero_build.suit_summary_zh()
        );
    }
    if let Ok((mut txt, mut vis)) = fury_q.single_mut() {
        if sim.player.fury_ramp_stacks > 0 {
            txt.0 = format!("×{}", sim.player.fury_ramp_stacks);
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Ok(mut vis) = emp_q.single_mut() {
        *vis = if sim.deck.empowered {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    for (lbl, mut col) in &mut page_lbl_q {
        col.0 = if lbl.0 == sim.deck.active_page {
            Color::srgb(0.99, 0.96, 0.90)
        } else {
            Color::srgba(0.92, 0.89, 0.82, 0.62)
        };
    }
    for (rule, mut bg) in &mut page_rule_q {
        bg.0 = if rule.0 == sim.deck.active_page {
            Color::srgba(0.92, 0.79, 0.48, 0.94)
        } else {
            Color::NONE
        };
    }

    let base = sim.deck.active_page * OFFERINGS_PER_PAGE;
    let dc_ready = sim.player.in_dc_window();
    for (card, mut bg, mut border) in &mut cards_q {
        let idx = base + card.0;
        let sk = &sim.deck.skills[idx];
        let active = card.0 == sim.deck.active_slot;
        let cooling = sim.deck.cooldowns[idx] > 0;
        if active {
            bg.0 = Color::srgba(0.055, 0.068, 0.084, 0.80);
            *border = if sim.deck.empowered {
                BorderColor::all(Color::srgba(0.99, 0.85, 0.36, 0.95))
            } else {
                BorderColor::all(Color::srgba(
                    sk.color_rgb[0] * 0.62 + 0.36,
                    sk.color_rgb[1] * 0.62 + 0.32,
                    sk.color_rgb[2] * 0.62 + 0.24,
                    0.86,
                ))
            };
        } else if dc_ready && !cooling {
            bg.0 = Color::srgba(0.04, 0.09, 0.08, 0.68);
            *border = BorderColor::all(Color::srgba(0.32, 0.94, 0.78, 0.78));
        } else {
            bg.0 = Color::srgba(0.032, 0.040, 0.050, if cooling { 0.40 } else { 0.56 });
            *border = BorderColor::all(Color::srgba(0.85, 0.75, 0.54, 0.19));
        }
    }
    for (st, mut bg) in &mut stripes_q {
        let idx = base + st.0;
        let sk = &sim.deck.skills[idx];
        let alpha = if st.0 == sim.deck.active_slot {
            0.96
        } else {
            0.48
        };
        bg.0 = Color::srgba(sk.color_rgb[0], sk.color_rgb[1], sk.color_rgb[2], alpha);
    }
    for (tt, mut txt) in &mut titles_q {
        txt.0 = sim.deck.skills[base + tt.0].display_name.clone();
    }
    for (kt, mut txt) in &mut keys_q {
        let idx = base + kt.0;
        let cd = sim.deck.cooldowns[idx];
        txt.0 = if cd > 0 {
            format!("{:.1}s", f32::from(cd) / 60.0)
        } else if dc_ready && kt.0 != sim.deck.active_slot {
            format!("{} · 断招", SLOT_KEYS_MIN[kt.0])
        } else {
            SLOT_KEYS_MIN[kt.0].to_owned()
        };
    }

    let ratio = sim.deck.charge_ratio();
    let stage = sim.deck.charge_stage();
    if let Ok((mut node, mut bg)) = charge_fill_q.single_mut() {
        node.width = Val::Percent(ratio * 100.0);
        bg.0 = match stage {
            2 => Color::srgb(0.98, 0.78, 0.30),
            1 => Color::srgb(0.32, 0.90, 0.78),
            _ => Color::srgb(0.92, 0.89, 0.82),
        };
    }
    if let Ok(mut txt) = hint_q.single_mut() {
        txt.0 = match (sim.deck.charging, stage) {
            (true, 2) => "墨鸣满蓄 · 霸体破阵".to_owned(),
            (true, 1) => "蓄势待发".to_owned(),
            (true, 0) => "凝气蓄锋".to_owned(),
            _ if sim.player.dc_flash_ticks > 0 => "断招衔诀 · 怒气激增".to_owned(),
            _ => "LB/RB 魂献翻页 · X/Y/B 择诀 · RT 蓄力释放 · 十字键 法环御器 · Start/C 侠客行卷"
                .to_owned(),
        };
    }
}

/// Separate lightweight update system for the circular `绝学` Rage Seal & M17 life ledger pills.
#[allow(clippy::type_complexity)]
pub fn update_hud_rage_seal(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut ring_q: Query<
        (&mut BorderColor, &mut BackgroundColor),
        (With<HudRageRing>, Without<HudRageFill>),
    >,
    mut fill_q: Query<(&mut Node, &mut BackgroundColor), (With<HudRageFill>, Without<HudRageRing>)>,
    mut sigil_q: Query<
        &mut Text,
        (
            With<HudRageSigil>,
            Without<HudRageCaption>,
            Without<HudLifePillsText>,
        ),
    >,
    mut cap_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<HudRageCaption>,
            Without<HudRageSigil>,
            Without<HudLifePillsText>,
        ),
    >,
    mut life_q: Query<
        &mut Text,
        (
            With<HudLifePillsText>,
            Without<HudRageSigil>,
            Without<HudRageCaption>,
        ),
    >,
) {
    if drawer.open {
        return;
    }
    let sim = &sim_res.0;
    if let Ok(mut lt) = life_q.single_mut() {
        let mut parts = vec![format!("{}文", sim.hero_build.copper_wen)];
        if sim.hero_build.pantry.meal_buff_ticks > 0 {
            parts.push("饱腹".to_owned());
        }
        if sim.hero_build.pantry.rest_buff_ticks > 0 {
            parts.push("安枕".to_owned());
        }
        let solved = (sim.hero_build.pantry.cases_solved & 0b11).count_ones();
        let clues = sim.hero_build.pantry.clues_found.count_ones();
        if solved > 0 {
            parts.push(format!("破案 {solved}/2"));
        } else if clues > 0 {
            parts.push(format!("证物 {clues}/6"));
        }
        lt.0 = parts.join("  ·  ");
    }
    let pct = (f32::from(sim.player.rage_bps) / f32::from(RAGE_MAX_BPS) * 100.0).clamp(0.0, 100.0);
    let ready = sim.player.rage_bps >= RAGE_MAX_BPS;
    let pulse = 0.5 + 0.5 * (sim.tick as f32 * 0.22).sin();

    if let Ok((mut border, mut bg)) = ring_q.single_mut() {
        if ready {
            *border = BorderColor::all(Color::srgba(1.0, 0.84, 0.36, 0.84 + pulse * 0.16));
            bg.0 = Color::srgba(0.16, 0.06, 0.04, 0.84);
        } else {
            *border = BorderColor::all(Color::srgba(0.86, 0.75, 0.50, 0.50));
            bg.0 = Color::srgba(0.036, 0.044, 0.056, 0.66);
        }
    }
    if let Ok((mut node, mut bg)) = fill_q.single_mut() {
        node.height = Val::Percent((pct * 0.94).clamp(0.0, 94.0));
        bg.0 = if ready {
            Color::srgba(0.90, 0.36 + pulse * 0.14, 0.14, 0.90)
        } else {
            match sim.deck.active_page {
                0 => Color::srgba(0.14, 0.56, 0.48, 0.78),
                1 => Color::srgba(0.76, 0.24, 0.15, 0.80),
                _ => Color::srgba(0.42, 0.34, 0.74, 0.80),
            }
        };
    }
    if let Ok(mut sig) = sigil_q.single_mut() {
        sig.0 = ULT_SIGILS[sim.deck.active_page.min(PAGE_COUNT - 1)].to_owned();
    }
    if let Ok((mut cap, mut col)) = cap_q.single_mut() {
        if ready {
            cap.0 = "F · 绝学".to_owned();
            col.0 = Color::srgb(1.0, 0.86, 0.40);
        } else {
            cap.0 = format!("{:.0}%", pct.floor());
            col.0 = Color::srgba(0.88, 0.84, 0.76, 0.78);
        }
    }
}

/// Shows the minimalist top-center Song-ink Raid Boss HP/posture bar when facing a named boss.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_boss_bar_hud(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut wrap_q: Query<&mut Visibility, (With<HudBossWrap>, Without<HudBossEnrage>)>,
    mut name_q: Query<&mut Text, (With<HudBossName>, Without<HudBossCast>)>,
    mut enrage_q: Query<&mut Visibility, (With<HudBossEnrage>, Without<HudBossWrap>)>,
    mut cast_q: Query<(&mut Text, &mut TextColor), (With<HudBossCast>, Without<HudBossName>)>,
    mut hp_q: Query<
        (&mut Node, &mut BackgroundColor),
        (With<HudBossHpFill>, Without<HudBossPostureFill>),
    >,
    mut posture_q: Query<&mut Node, (With<HudBossPostureFill>, Without<HudBossHpFill>)>,
) {
    let sim = &sim_res.0;
    let suppress = drawer.open || sim.agents.tier0_count >= 500 || sim.player.floor_level > 0;
    let boss = if suppress {
        None
    } else {
        sim.nearest_awake_boss(15_500)
    };
    let Ok(mut wrap_vis) = wrap_q.single_mut() else {
        return;
    };
    let Some(b) = boss else {
        *wrap_vis = Visibility::Hidden;
        return;
    };
    *wrap_vis = Visibility::Inherited;
    if let Ok(mut name) = name_q.single_mut() {
        name.0 = format!("{}  ·  {}", b.title_zh, b.role_zh);
    }
    if let Ok(mut ev) = enrage_q.single_mut() {
        *ev = if b.enraged {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok((mut ct, mut cc)) = cast_q.single_mut() {
        if let Some(skill_zh) = b.casting_zh {
            if b.cast_progress_bps >= 7_000 {
                ct.0 = format!("【{skill_zh}】右键化解");
                cc.0 = Color::srgb(1.0, 0.88, 0.42);
            } else {
                ct.0 = format!("蓄势 · {skill_zh}");
                cc.0 = Color::srgb(0.98, 0.56, 0.36);
            }
        } else {
            ct.0.clear();
        }
    }
    if let Ok((mut hn, mut hbg)) = hp_q.single_mut() {
        let hp_pct = (b.hp as f32 / b.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
        hn.width = Val::Percent(hp_pct);
        hbg.0 = if b.enraged {
            Color::srgb(0.92, 0.24, 0.12)
        } else {
            Color::srgb(0.76, 0.16, 0.14)
        };
    }
    if let Ok(mut pn) = posture_q.single_mut() {
        pn.width = Val::Percent(b.posture.clamp(0, 100) as f32);
    }
}

/// Updates the **Elden Ring 4-Slot Cross-HUD (`十字御器槽`)** & **Soul Sacrifice Delta** `[LB]/[RB]`
/// shoulder modifier highlights every frame.
#[allow(clippy::type_complexity)]
pub fn update_elden_cross_hud(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    cross: Res<EldenCrossState>,
    mut title_q: Query<(&HudCrossTitle, &mut Text)>,
    mut stripe_q: Query<
        (&HudCrossStripe, &mut BackgroundColor),
        (Without<HudCrossCard>, Without<HudShoulderBadge>),
    >,
    mut card_q: Query<
        (&HudCrossCard, &mut BorderColor),
        (Without<HudCrossStripe>, Without<HudShoulderBadge>),
    >,
    mut sh_q: Query<
        (&HudShoulderBadge, &mut BackgroundColor, &mut BorderColor),
        (Without<HudCrossCard>, Without<HudCrossStripe>),
    >,
) {
    if drawer.open {
        return;
    }
    let sim = &sim_res.0;
    let build = &sim.hero_build;
    let m_idx = (cross.active_menpai_slot as usize) % CROSS_MENPAI_NAMES.len();
    let e_idx = (cross.active_elixir_slot as usize) % CROSS_ELIXIR_NAMES.len();

    for (t, mut txt) in &mut title_q {
        txt.0 = match t.0 {
            0 => CROSS_MENPAI_NAMES[m_idx].to_owned(),
            1 => build
                .stance
                .name_zh()
                .split('·')
                .next()
                .unwrap_or("衡脉")
                .trim()
                .to_owned(),
            2 => build.weapon_class.name_zh().to_owned(),
            _ => CROSS_ELIXIR_NAMES[e_idx].to_owned(),
        };
    }
    for (st, mut bg) in &mut stripe_q {
        if st.0 == 0 {
            let c = CROSS_MENPAI_RGB[m_idx];
            bg.0 = Color::srgb(c[0], c[1], c[2]);
        }
    }
    for (card, mut border) in &mut card_q {
        let lit = cross.pouch_held && (card.0 == 0 || card.0 == 3);
        *border = if lit {
            BorderColor::all(Color::srgba(0.99, 0.85, 0.38, 0.96))
        } else {
            BorderColor::all(Color::srgba(0.86, 0.72, 0.44, 0.44))
        };
    }
    for (sh, mut bg, mut border) in &mut sh_q {
        let active =
            (sh.0 == 0 && cross.shoulder_mod == 1) || (sh.0 == 1 && cross.shoulder_mod == 2);
        bg.0 = if active {
            Color::srgba(0.68, 0.24, 0.14, 0.94)
        } else {
            Color::srgba(0.14, 0.11, 0.09, 0.88)
        };
        *border = if active {
            BorderColor::all(Color::srgba(0.99, 0.86, 0.42, 0.98))
        } else {
            BorderColor::all(Color::srgba(0.88, 0.74, 0.46, 0.56))
        };
    }
}
