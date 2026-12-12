//! Interactive modern Song-ink minimalist `KeyC` Character, Cultivation & Hoarding Workbench
//! (`行囊 · 心法`).
//!
//! Right column provides four clickable gallery tabs — every mutating click writes into
//! `PendingUiIntent` which `main.rs` drains straight into `SimWorld::step(PlayerIntent)` so all
//! state transitions strictly obey the deterministic reducer invariant:
//! - `已穿戴` (Equipped): 8 Song slots color-coded by 5-tier rarity; click any row to focus it
//!   for zero-break artisan reforging (`G`) or lossless `灵玉` gem socketing.
//! - `战利藏器` (Stash): raided & looted spare equipment showing provenance, stars, and live
//!   inline elemental-attack diff (`+攻` / `-攻`) vs. the currently equipped slot; click to equip.
//! - `灵玉匣` (Gems): hoarded `I–VI` graded `灵玉` gems; click to losslessly inlay into the
//!   focused slot's next open socket (or slot 0), or click `三合升玉` (`H`) for 3-into-1 fusion.
//! - `奇珍阁` (Curios): collected Northern Song antiquities with raid provenance & appraisal `文`.

use crate::SimRes;
use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
    window::PrimaryWindow,
};
use jianghu_core::{
    ELEM_STAT_CAP_BPS, EQUIP_SLOT_COUNT, ElemAxis, MAX_JADE_SOCKETS, MaterialKind, RecipeId,
    STRONGHOLD_PROVENANCE,
};

const VISIBLE_ROWS: usize = 8;
const TAB_LABELS: [&str; 5] = ["已穿戴", "战利藏器", "灵玉匣", "奇珍阁", "行旅市井"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DrawerTab {
    #[default]
    Equipped = 0,
    Stash = 1,
    Gems = 2,
    Curios = 3,
    Life = 4,
}

#[derive(Resource)]
pub struct CharacterDrawerState {
    pub open: bool,
    pub tab: DrawerTab,
    pub selected_slot: usize,
    pub save_slot: u8,
}

impl Default for CharacterDrawerState {
    fn default() -> Self {
        Self {
            open: false,
            tab: DrawerTab::Equipped,
            selected_slot: 0,
            save_slot: 1,
        }
    }
}

/// Click-generated deterministic actions queued cleanly for the next `SimWorld::step`.
#[derive(Resource, Default, Clone, Copy)]
pub struct PendingUiIntent {
    pub cycle_uniform: bool,
    pub cycle_meridian: bool,
    pub reforge_slot: Option<u8>,
    pub fuse_jades: bool,
    pub salvage_oldest_stash: bool,
    pub equip_stash_idx: Option<u8>,
    pub swap_inlay: Option<(u8, u8, u8)>,
    pub reset_raids: bool,
    pub save_snapshot: bool,
    pub load_snapshot: bool,
    pub cycle_save_slot: bool,
    pub cook_recipe: Option<u8>,
    pub sell_material: Option<u8>,
    pub ore_forge_slot: Option<u8>,
    pub travel_region: Option<u8>,
}

#[derive(Component)]
pub struct DrawerRoot;
#[derive(Component)]
pub struct DrawerIdentityText;
#[derive(Component)]
pub struct DrawerSummaryStatsText;
#[derive(Component)]
pub struct DrawerElemNums(pub usize);
#[derive(Component)]
pub struct DrawerElemBar(pub usize);
#[derive(Component)]
pub struct DrawerManualTitle(pub usize);
#[derive(Component)]
pub struct DrawerManualMeta(pub usize);
#[derive(Component)]
pub struct DrawerManualBar(pub usize);
#[derive(Component)]
pub struct DrawerSatchelText;
#[derive(Component)]
pub struct DrawerTabBtn(pub DrawerTab);
#[derive(Component)]
pub struct DrawerTabText(pub DrawerTab);
#[derive(Component)]
pub struct DrawerActionBtn(pub u8); // 0=uniform, 1=meridian, 2=reforge, 3=fuse, 4=reset, 5=save, 6=load, 7=slot, 8=salvage
#[derive(Component)]
pub struct DrawerSaveSlotText;
#[derive(Component)]
pub struct DrawerRightSub;
#[derive(Component)]
pub struct DrawerRowBtn(pub usize);
#[derive(Component)]
pub struct DrawerRowTitle(pub usize);
#[derive(Component)]
pub struct DrawerRowMeta(pub usize);

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

#[allow(clippy::too_many_lines)]
pub fn spawn_character_drawer(commands: &mut Commands, asset_server: &AssetServer) {
    commands.insert_resource(CharacterDrawerState::default());
    commands.insert_resource(PendingUiIntent::default());
    let font: Handle<Font> = asset_server.load("fonts/fusion-pixel-12px-monospaced-zh_hans.ttf");
    let ivory = Color::srgb(0.95, 0.92, 0.86);
    let gold = Color::srgb(0.86, 0.76, 0.56);
    let muted = Color::srgb(0.64, 0.65, 0.63);
    let rule = Color::srgba(0.85, 0.74, 0.52, 0.22);
    let rule_soft = Color::srgba(0.85, 0.74, 0.52, 0.12);
    let cinnabar = Color::srgb(0.76, 0.22, 0.17);

    commands
        .spawn((
            DrawerRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.025, 0.035, 0.48)),
            GlobalZIndex(20),
            Visibility::Hidden,
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Px(948.0),
                        padding: UiRect {
                            left: Val::Px(30.0),
                            right: Val::Px(30.0),
                            top: Val::Px(22.0),
                            bottom: Val::Px(22.0),
                        },
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(15.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.036, 0.042, 0.054, 0.92)),
                    BorderColor::all(Color::srgba(0.85, 0.74, 0.52, 0.44)),
                ))
                .with_children(|sheet| {
                    // Header: cinnabar stamp + clickable minimalist utility actions
                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|hdr| {
                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(11.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn((
                                    Node {
                                        width: Val::Px(22.0),
                                        height: Val::Px(22.0),
                                        border_radius: BorderRadius::all(Val::Px(2.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(cinnabar),
                                ))
                                .with_children(|seal| {
                                    seal.spawn((
                                        Text::new("谱"),
                                        font_px(&font, 12.0),
                                        TextColor(ivory),
                                    ));
                                });
                                left.spawn((
                                    Text::new("行囊 · 心法"),
                                    font_px(&font, 16.0),
                                    TextColor(ivory),
                                ));
                                left.spawn((
                                    Text::new("零氪秘境 · 无损镶嵌"),
                                    font_px(&font, 9.6),
                                    TextColor(muted),
                                ));
                            });
                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.5),
                                ..default()
                            })
                            .with_children(|acts| {
                                for (code, lbl) in [
                                    (0u8, "U 易装"),
                                    (1, "M 调脉"),
                                    (2, "G 重铸"),
                                    (3, "H 升玉"),
                                    (8, "X 熔炼"),
                                    (4, "R 重置"),
                                    (7, "档一"),
                                    (5, "F5 存"),
                                    (6, "F9 读"),
                                ] {
                                    acts.spawn((
                                        DrawerActionBtn(code),
                                        Node {
                                            padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(2.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.10, 0.11, 0.14, 0.65)),
                                        BorderColor::all(Color::srgba(0.85, 0.74, 0.52, 0.30)),
                                    ))
                                    .with_children(|b| {
                                        let mut t = b.spawn((
                                            Text::new(lbl),
                                            font_px(&font, 9.4),
                                            TextColor(gold),
                                        ));
                                        if code == 7 {
                                            t.insert(DrawerSaveSlotText);
                                        }
                                    });
                                }
                                acts.spawn((
                                    Text::new("C 归鞘"),
                                    font_px(&font, 9.5),
                                    TextColor(muted),
                                ));
                            });
                        });

                    sheet.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(1.0),
                            ..default()
                        },
                        BackgroundColor(rule),
                    ));

                    // Three balanced gallery columns
                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(20.0),
                            align_items: AlignItems::Stretch,
                            ..default()
                        })
                        .with_children(|cols| {
                            // Column 1: Identity, Meridian & Bounded 4-Element Profile
                            cols.spawn(Node {
                                width: Val::Px(204.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(11.0),
                                ..default()
                            })
                            .with_children(|c1| {
                                c1.spawn((
                                    Text::new("衣冠与经脉"),
                                    font_px(&font, 10.5),
                                    TextColor(gold),
                                ));
                                c1.spawn((
                                    DrawerIdentityText,
                                    Text::new(""),
                                    font_px(&font, 11.8),
                                    TextColor(ivory),
                                ));
                                c1.spawn((
                                    DrawerSummaryStatsText,
                                    Text::new(""),
                                    font_px(&font, 10.2),
                                    TextColor(muted),
                                ));
                                c1.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(1.0),
                                        ..default()
                                    },
                                    BackgroundColor(rule_soft),
                                ));
                                c1.spawn((
                                    Text::new("四象攻防（秘境上限 65%）"),
                                    font_px(&font, 10.2),
                                    TextColor(gold),
                                ));
                                for axis in ElemAxis::ALL {
                                    let idx = axis as usize;
                                    let rgb = axis.color_rgb();
                                    let col = Color::srgb(rgb[0], rgb[1], rgb[2]);
                                    c1.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(4.0),
                                        ..default()
                                    })
                                    .with_children(|er| {
                                        er.spawn(Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Row,
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        })
                                        .with_children(
                                            |top| {
                                                top.spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(6.0),
                                                    ..default()
                                                })
                                                .with_children(|tag| {
                                                    tag.spawn((
                                                        Node {
                                                            width: Val::Px(6.0),
                                                            height: Val::Px(6.0),
                                                            border_radius: BorderRadius::all(
                                                                Val::Px(3.0),
                                                            ),
                                                            ..default()
                                                        },
                                                        BackgroundColor(col),
                                                    ));
                                                    tag.spawn((
                                                        Text::new(axis.label_zh()),
                                                        font_px(&font, 11.2),
                                                        TextColor(ivory),
                                                    ));
                                                });
                                                top.spawn((
                                                    DrawerElemNums(idx),
                                                    Text::new(""),
                                                    font_px(&font, 9.2),
                                                    TextColor(muted),
                                                ));
                                            },
                                        );
                                        er.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(3.0),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)),
                                        ))
                                        .with_children(
                                            |tr| {
                                                tr.spawn((
                                                    DrawerElemBar(idx),
                                                    Node {
                                                        width: Val::Percent(25.0),
                                                        height: Val::Percent(100.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(col),
                                                ));
                                            },
                                        );
                                    });
                                }
                            });

                            cols.spawn((
                                Node {
                                    width: Val::Px(1.0),
                                    ..default()
                                },
                                BackgroundColor(rule_soft),
                            ));

                            // Column 2: Heart-Methods (`心法`) + Live Loot Ledger Summary
                            cols.spawn(Node {
                                width: Val::Px(210.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                row_gap: Val::Px(12.0),
                                ..default()
                            })
                            .with_children(|c2| {
                                c2.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(12.0),
                                    ..default()
                                })
                                .with_children(|list| {
                                    list.spawn((
                                        Text::new("门派心法 · 实战悟道"),
                                        font_px(&font, 10.5),
                                        TextColor(gold),
                                    ));
                                    for idx in 0..4usize {
                                        list.spawn(Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        })
                                        .with_children(
                                            |mnode| {
                                                mnode
                                                    .spawn(Node {
                                                        width: Val::Percent(100.0),
                                                        flex_direction: FlexDirection::Row,
                                                        justify_content:
                                                            JustifyContent::SpaceBetween,
                                                        ..default()
                                                    })
                                                    .with_children(|head| {
                                                        head.spawn((
                                                            DrawerManualTitle(idx),
                                                            Text::new(""),
                                                            font_px(&font, 11.2),
                                                            TextColor(ivory),
                                                        ));
                                                        head.spawn((
                                                            DrawerManualMeta(idx),
                                                            Text::new(""),
                                                            font_px(&font, 9.2),
                                                            TextColor(gold),
                                                        ));
                                                    });
                                                mnode
                                                    .spawn((
                                                        Node {
                                                            width: Val::Percent(100.0),
                                                            height: Val::Px(2.5),
                                                            ..default()
                                                        },
                                                        BackgroundColor(Color::srgba(
                                                            1.0, 1.0, 1.0, 0.08,
                                                        )),
                                                    ))
                                                    .with_children(|tr| {
                                                        tr.spawn((
                                                            DrawerManualBar(idx),
                                                            Node {
                                                                width: Val::Percent(40.0),
                                                                height: Val::Percent(100.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(gold),
                                                        ));
                                                    });
                                            },
                                        );
                                    }
                                });
                                c2.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(5.0),
                                        padding: UiRect::top(Val::Px(10.0)),
                                        border: UiRect::top(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BorderColor::all(rule_soft),
                                ))
                                .with_children(|bag| {
                                    bag.spawn((
                                        Text::new("秘境收获总览"),
                                        font_px(&font, 9.6),
                                        TextColor(gold),
                                    ));
                                    bag.spawn((
                                        DrawerSatchelText,
                                        Text::new(""),
                                        font_px(&font, 9.2),
                                        TextColor(muted),
                                    ));
                                });
                            });

                            cols.spawn((
                                Node {
                                    width: Val::Px(1.0),
                                    ..default()
                                },
                                BackgroundColor(rule_soft),
                            ));

                            // Column 3: Interactive 4-tab Workbench (已穿戴 / 战利藏器 / 灵玉匣 / 奇珍阁)
                            cols.spawn(Node {
                                flex_grow: 1.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|c3| {
                                c3.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    margin: UiRect::bottom(Val::Px(2.0)),
                                    ..default()
                                })
                                .with_children(|th| {
                                    th.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|tabs| {
                                        let all_tabs = [
                                            DrawerTab::Equipped,
                                            DrawerTab::Stash,
                                            DrawerTab::Gems,
                                            DrawerTab::Curios,
                                            DrawerTab::Life,
                                        ];
                                        for tab in all_tabs {
                                            tabs.spawn((
                                                DrawerTabBtn(tab),
                                                Node {
                                                    padding: UiRect::axes(
                                                        Val::Px(6.0),
                                                        Val::Px(3.0),
                                                    ),
                                                    border: UiRect::bottom(Val::Px(1.5)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::NONE),
                                                BorderColor::all(Color::NONE),
                                            ))
                                            .with_children(|tb| {
                                                tb.spawn((
                                                    DrawerTabText(tab),
                                                    Text::new(TAB_LABELS[tab as usize]),
                                                    font_px(&font, 10.0),
                                                    TextColor(muted),
                                                ));
                                            });
                                        }
                                    });
                                    th.spawn((
                                        DrawerRightSub,
                                        Text::new(""),
                                        font_px(&font, 9.2),
                                        TextColor(gold),
                                    ));
                                });

                                for idx in 0..VISIBLE_ROWS {
                                    c3.spawn((
                                        DrawerRowBtn(idx),
                                        Node {
                                            width: Val::Percent(100.0),
                                            min_height: Val::Px(35.0),
                                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                            border: UiRect {
                                                left: Val::Px(2.0),
                                                bottom: Val::Px(1.0),
                                                ..default()
                                            },
                                            flex_direction: FlexDirection::Column,
                                            justify_content: JustifyContent::Center,
                                            row_gap: Val::Px(1.5),
                                            ..default()
                                        },
                                        BackgroundColor(Color::NONE),
                                        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.05)),
                                    ))
                                    .with_children(|row| {
                                        row.spawn((
                                            DrawerRowTitle(idx),
                                            Text::new(""),
                                            font_px(&font, 10.8),
                                            TextColor(ivory),
                                        ));
                                        row.spawn((
                                            DrawerRowMeta(idx),
                                            Text::new(""),
                                            font_px(&font, 8.9),
                                            TextColor(muted),
                                        ));
                                    });
                                }
                            });
                        });
                });
        });
}

/// Processes clicks inside the open `KeyC` workbench into `PendingUiIntent` for `SimWorld::step`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_character_drawer_clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    win_q: Query<&Window, With<PrimaryWindow>>,
    sim_res: Res<SimRes>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut pending: ResMut<PendingUiIntent>,
    tab_q: Query<(&ComputedNode, &UiGlobalTransform, &DrawerTabBtn)>,
    act_q: Query<(&ComputedNode, &UiGlobalTransform, &DrawerActionBtn)>,
    row_q: Query<(&ComputedNode, &UiGlobalTransform, &DrawerRowBtn)>,
) {
    if !drawer.open || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(win) = win_q.single() else {
        return;
    };
    let Some(cursor) = win.cursor_position() else {
        return;
    };
    let phys_cursor = cursor * win.scale_factor();

    for (node, tf, btn) in &tab_q {
        if node.contains_point(*tf, phys_cursor) {
            drawer.tab = btn.0;
            return;
        }
    }
    for (node, tf, btn) in &act_q {
        if node.contains_point(*tf, phys_cursor) {
            match btn.0 {
                0 => pending.cycle_uniform = true,
                1 => pending.cycle_meridian = true,
                2 => pending.reforge_slot = Some(drawer.selected_slot as u8),
                3 => pending.fuse_jades = true,
                4 => pending.reset_raids = true,
                5 => pending.save_snapshot = true,
                6 => pending.load_snapshot = true,
                7 => pending.cycle_save_slot = true,
                8 => pending.salvage_oldest_stash = true,
                _ => {}
            }
            return;
        }
    }
    let build = &sim_res.0.hero_build;
    for (node, tf, btn) in &row_q {
        if !node.contains_point(*tf, phys_cursor) {
            continue;
        }
        match drawer.tab {
            DrawerTab::Equipped if btn.0 < EQUIP_SLOT_COUNT => {
                drawer.selected_slot = btn.0;
            }
            DrawerTab::Stash if btn.0 < build.stash_gear.len() => {
                // Rows list newest high-excitement raid drops first
                let real_idx = build.stash_gear.len() - 1 - btn.0;
                pending.equip_stash_idx = Some(real_idx as u8);
            }
            DrawerTab::Gems if btn.0 < build.spare_jades.len() => {
                let real_idx = build.spare_jades.len() - 1 - btn.0;
                let slot = drawer.selected_slot.min(EQUIP_SLOT_COUNT - 1);
                let sock = build.gear[slot]
                    .sockets
                    .iter()
                    .position(|g| g.is_empty())
                    .unwrap_or(0)
                    .min(MAX_JADE_SOCKETS - 1);
                pending.swap_inlay = Some((slot as u8, sock as u8, real_idx as u8));
            }
            DrawerTab::Life => {
                let sim = &sim_res.0;
                match btn.0 {
                    1 => pending.travel_region = Some(sim.active_region.next() as u8),
                    2 | 3 => {
                        let mat = pick_top_arbitrage_material(
                            &build.pantry,
                            sim.active_region as u8,
                            sim.daily_market_flux_bps,
                            btn.0 - 2,
                        );
                        if let Some(m) = mat {
                            pending.sell_material = Some(m as u8);
                        }
                    }
                    4 => pending.cook_recipe = Some(RecipeId::SteamedCarp as u8),
                    5 => pending.cook_recipe = Some(RecipeId::ReishiElixir as u8),
                    6 => pending.cook_recipe = Some(RecipeId::GinsengHotpot as u8),
                    7 => pending.ore_forge_slot = Some(drawer.selected_slot as u8),
                    _ => {}
                }
            }
            _ => {}
        }
        return;
    }
}

fn pick_top_arbitrage_material(
    pantry: &jianghu_core::HeroPantry,
    region_u8: u8,
    flux_bps: u16,
    rank: usize,
) -> Option<MaterialKind> {
    let mut items: Vec<(u32, MaterialKind)> = MaterialKind::ALL
        .iter()
        .copied()
        .filter(|&k| pantry.counts[k as usize] > 0)
        .map(|k| (k.regional_price_wen(region_u8, flux_bps), k))
        .collect();
    items.sort_by_key(|b| std::cmp::Reverse(b.0));
    items.get(rank).map(|&(_, k)| k)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_character_drawer_left(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut root_q: Query<&mut Visibility, With<DrawerRoot>>,
    mut id_q: Query<
        &mut Text,
        (
            With<DrawerIdentityText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut sum_q: Query<
        &mut Text,
        (
            With<DrawerSummaryStatsText>,
            Without<DrawerIdentityText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut elem_txt_q: Query<
        (&DrawerElemNums, &mut Text),
        (
            Without<DrawerIdentityText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut elem_bar_q: Query<(&DrawerElemBar, &mut Node), Without<DrawerManualBar>>,
    mut man_title_q: Query<
        (&DrawerManualTitle, &mut Text),
        (
            Without<DrawerIdentityText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerElemNums>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut man_meta_q: Query<
        (&DrawerManualMeta, &mut Text),
        (
            Without<DrawerIdentityText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut man_bar_q: Query<
        (&DrawerManualBar, &mut Node, &mut BackgroundColor),
        Without<DrawerElemBar>,
    >,
    mut satchel_q: Query<
        &mut Text,
        (
            With<DrawerSatchelText>,
            Without<DrawerIdentityText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
        ),
    >,
) {
    let Ok(mut vis) = root_q.single_mut() else {
        return;
    };
    if !drawer.open {
        *vis = Visibility::Hidden;
        return;
    }
    *vis = Visibility::Visible;
    let sim = &sim_res.0;
    let build = &sim.hero_build;
    let st = &sim.computed_stats;

    if let Ok(mut t) = id_q.single_mut() {
        t.0 = format!(
            "{} · {}\n{}",
            build.uniform.name_zh(),
            build.uniform.epithet_zh(),
            build.stance.name_zh()
        );
    }
    if let Ok(mut t) = sum_q.single_mut() {
        t.0 = format!(
            "气血 {}   内力 {}\n会心 {:.1}%   调息 {:.1}%",
            st.max_hp,
            st.max_qi_x10 / 10,
            st.crit_bps as f32 / 100.0,
            st.cdr_bps as f32 / 100.0
        );
    }
    for (tag, mut t) in &mut elem_txt_q {
        let ch = st.elem[tag.0];
        t.0 = format!(
            "攻{:.0}%  减{:.0}%  抗{:.0}%",
            ch.atk_bps as f32 / 100.0,
            ch.shred_bps as f32 / 100.0,
            ch.res_bps as f32 / 100.0
        );
    }
    for (tag, mut node) in &mut elem_bar_q {
        let ch = st.elem[tag.0];
        let pct = (ch.atk_bps as f32 / ELEM_STAT_CAP_BPS as f32 * 100.0).clamp(4.0, 100.0);
        node.width = Val::Percent(pct);
    }
    for (tag, mut t) in &mut man_title_q {
        t.0 = build.manuals[tag.0].name_zh.to_owned();
    }
    for (tag, mut t) in &mut man_meta_q {
        let m = &build.manuals[tag.0];
        t.0 = format!("{} · 第{}重", m.school_zh, m.rank);
    }
    for (tag, mut node, mut bg) in &mut man_bar_q {
        let m = &build.manuals[tag.0];
        let need = m.insight_to_next().max(1);
        let pct = (m.insight as f32 / need as f32 * 100.0).clamp(4.0, 100.0);
        node.width = Val::Percent(pct);
        let rgb = m.axis.color_rgb();
        bg.0 = Color::srgb(rgb[0], rgb[1], rgb[2]);
    }
    if let Ok(mut t) = satchel_q.single_mut() {
        let opened = sim.chest_opened.iter().filter(|&&o| o).count();
        let total = sim.chest_opened.len();
        let curio_val: u32 = build.treasures.iter().map(|r| r.value_wen).sum();
        let cb = build.curio_set_bonus();
        let solved = (build.pantry.cases_solved & 0b11).count_ones();
        let qg = sim.computed_stats.qinggong;
        t.0 = format!(
            "轻功 {}（{}段跃 · 檐速+{}%） · 破窗 {}\n劫数 第{}重 · 破关 {}  ·  宝箱 {}/{}\n铜钱 {} 文 · 藏器 {} 件 · 灵玉 {} 枚\n奇珍 {} 件（{} {}/6 · 估 {} 文）\n悬案 {}/2 · 炊烟 {} · 投宿 {}",
            qg.trait_kind.name_zh(),
            qg.max_air_jumps + 1,
            (qg.rooftop_speed_bps.saturating_sub(10_000)) / 100,
            sim.windows_breached_total,
            sim.raid_tier,
            sim.raid_clears,
            opened,
            total,
            build.copper_wen,
            build.stash_gear.len(),
            build.spare_jades.len(),
            build.treasures.len(),
            cb.tier_name_zh,
            cb.unique_provenances,
            curio_val,
            solved,
            build.pantry.dishes_cooked,
            build.pantry.lodging_nights
        );
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn update_character_drawer_right(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut tab_btn_q: Query<(&DrawerTabBtn, &mut BorderColor), Without<DrawerRowBtn>>,
    mut tab_txt_q: Query<
        (&DrawerTabText, &mut TextColor),
        (Without<DrawerRowTitle>, Without<DrawerRowMeta>),
    >,
    mut sub_q: Query<
        &mut Text,
        (
            With<DrawerRightSub>,
            Without<DrawerRowTitle>,
            Without<DrawerRowMeta>,
            Without<DrawerSaveSlotText>,
        ),
    >,
    mut row_btn_q: Query<
        (&DrawerRowBtn, &mut BackgroundColor, &mut BorderColor),
        Without<DrawerTabBtn>,
    >,
    mut row_t_q: Query<
        (&DrawerRowTitle, &mut Text, &mut TextColor),
        (
            Without<DrawerRightSub>,
            Without<DrawerRowMeta>,
            Without<DrawerTabText>,
            Without<DrawerSaveSlotText>,
        ),
    >,
    mut row_m_q: Query<
        (&DrawerRowMeta, &mut Text),
        (
            Without<DrawerRightSub>,
            Without<DrawerRowTitle>,
            Without<DrawerSaveSlotText>,
        ),
    >,
    mut slot_lbl_q: Query<
        &mut Text,
        (
            With<DrawerSaveSlotText>,
            Without<DrawerRightSub>,
            Without<DrawerRowTitle>,
            Without<DrawerRowMeta>,
            Without<DrawerTabText>,
        ),
    >,
) {
    if !drawer.open {
        return;
    }
    let build = &sim_res.0.hero_build;
    let st = &sim_res.0.computed_stats;
    let sel_slot = drawer.selected_slot.min(EQUIP_SLOT_COUNT - 1);
    if let Ok(mut sl) = slot_lbl_q.single_mut() {
        sl.0 = match drawer.save_slot {
            2 => "档二".to_owned(),
            3 => "档三".to_owned(),
            _ => "档一".to_owned(),
        };
    }

    for (btn, mut border) in &mut tab_btn_q {
        *border = if btn.0 == drawer.tab {
            BorderColor::all(Color::srgba(0.92, 0.79, 0.48, 0.94))
        } else {
            BorderColor::all(Color::NONE)
        };
    }
    for (tt, mut col) in &mut tab_txt_q {
        col.0 = if tt.0 == drawer.tab {
            Color::srgb(0.97, 0.94, 0.88)
        } else {
            Color::srgb(0.58, 0.59, 0.57)
        };
    }
    if let Ok(mut s) = sub_q.single_mut() {
        s.0 = match drawer.tab {
            DrawerTab::Equipped => format!(
                "总星 {}★ · 聚焦【{}】",
                st.gear_stars_total,
                build.gear[sel_slot].slot.label_zh()
            ),
            DrawerTab::Stash => format!("点击换装 · X 熔炼（{}件）", build.stash_gear.len()),
            DrawerTab::Gems => format!(
                "点击镶入【{}】（共 {} 枚）",
                build.gear[sel_slot].slot.label_zh(),
                build.spare_jades.len()
            ),
            DrawerTab::Curios => {
                let cb = build.curio_set_bonus();
                format!("{} {}/6", cb.tier_name_zh, cb.unique_provenances)
            }
            DrawerTab::Life => format!(
                "第{}日 · {} · 盈 {}文",
                sim_res.0.day_count,
                sim_res.0.active_region.name_zh(),
                build.pantry.trade_profit_wen
            ),
        };
    }

    for (rb, mut bg, mut border) in &mut row_btn_q {
        let focused = (drawer.tab == DrawerTab::Equipped && rb.0 == sel_slot)
            || (matches!(drawer.tab, DrawerTab::Curios | DrawerTab::Life) && rb.0 == 0);
        bg.0 = if focused {
            Color::srgba(0.86, 0.74, 0.48, 0.11)
        } else {
            Color::NONE
        };
        *border = if focused {
            BorderColor::all(Color::srgba(0.92, 0.79, 0.48, 0.76))
        } else {
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.055))
        };
    }

    let make_row = |idx: usize| -> (String, String, Color) {
        let muted_c = Color::srgb(0.48, 0.49, 0.48);
        match drawer.tab {
            DrawerTab::Equipped => {
                let g = &build.gear[idx];
                let ax = ElemAxis::from_u8(g.affixes.elem_axis);
                let gems: Vec<String> = g
                    .sockets
                    .iter()
                    .filter(|j| !j.is_empty())
                    .map(|j| j.label_short())
                    .collect();
                let gem_str = if gems.is_empty() {
                    "空槽".to_owned()
                } else {
                    gems.join("·")
                };
                let rgb = g.rarity.color_rgb();
                (
                    format!(
                        "{}  {}  {}",
                        g.slot.label_zh(),
                        g.name_zh,
                        "★".repeat(g.stars as usize)
                    ),
                    format!(
                        "{} · {}攻+{:.1}% 减抗+{:.1}% · [{}]",
                        g.maker_zh,
                        ax.label_zh(),
                        g.affixes.elem_atk_bps as f32 / 100.0,
                        g.affixes.shred_bps as f32 / 100.0,
                        gem_str
                    ),
                    Color::srgb(rgb[0], rgb[1], rgb[2]),
                )
            }
            DrawerTab::Stash => {
                let len = build.stash_gear.len();
                if idx >= len {
                    return (String::new(), String::new(), muted_c);
                }
                let g = &build.stash_gear[len - 1 - idx];
                let cur = &build.gear[g.slot as usize];
                let diff_hp = g.affixes.hp_flat - cur.affixes.hp_flat;
                let diff_atk = g.affixes.elem_atk_bps - cur.affixes.elem_atk_bps;
                let diff_crit = g.affixes.crit_bps - cur.affixes.crit_bps;
                let fmt_i = |lbl: &str, v: i32| {
                    if v >= 0 {
                        format!("{lbl}+{v}")
                    } else {
                        format!("{lbl}{v}")
                    }
                };
                let fmt_p = |lbl: &str, bps: i32| {
                    if bps >= 0 {
                        format!("{lbl}+{:.1}%", bps as f32 / 100.0)
                    } else {
                        format!("{lbl}{:.1}%", bps as f32 / 100.0)
                    }
                };
                let ax = ElemAxis::from_u8(g.affixes.elem_axis);
                let rgb = g.rarity.color_rgb();
                (
                    format!(
                        "［{}］{}  {}  {}",
                        g.rarity.label_zh(),
                        g.slot.label_zh(),
                        g.name_zh,
                        "★".repeat(g.stars as usize)
                    ),
                    format!(
                        "{} · {}攻+{:.1}% | 对比: {} {} {} · 点击换装",
                        g.maker_zh,
                        ax.label_zh(),
                        g.affixes.elem_atk_bps as f32 / 100.0,
                        fmt_i("血", diff_hp),
                        fmt_p("攻", diff_atk),
                        fmt_p("暴", diff_crit),
                    ),
                    Color::srgb(rgb[0], rgb[1], rgb[2]),
                )
            }
            DrawerTab::Gems => {
                let len = build.spare_jades.len();
                if idx >= len {
                    return (String::new(), String::new(), muted_c);
                }
                let gem = build.spare_jades[len - 1 - idx];
                let col = match gem.tier {
                    5..=6 => Color::srgb(0.98, 0.78, 0.34),
                    4 => Color::srgb(0.76, 0.56, 0.98),
                    3 => Color::srgb(0.42, 0.74, 0.98),
                    _ => Color::srgb(0.44, 0.86, 0.66),
                };
                (
                    format!("灵玉 · {}  （第{}阶）", gem.label_short(), gem.tier),
                    format!(
                        "点击无损镶入【{}】 · 同名同阶×3 按 H 合成下一阶",
                        build.gear[sel_slot].slot.label_zh()
                    ),
                    col,
                )
            }
            DrawerTab::Curios => {
                if idx == 0 {
                    let cb = build.curio_set_bonus();
                    let mask = build.curio_provenance_mask();
                    let mut have = Vec::new();
                    let mut miss = Vec::new();
                    for (bit, &(site, _)) in STRONGHOLD_PROVENANCE.iter().enumerate() {
                        if (mask & (1u8 << bit)) != 0 {
                            have.push(site);
                        } else {
                            miss.push(site);
                        }
                    }
                    let tail = if miss.is_empty() {
                        "六境奇珍尽录".to_owned()
                    } else {
                        format!("待寻:{}", miss.join("·"))
                    };
                    let cdr_part = if cb.cdr_bps > 0 {
                        format!(" 调息+{:.0}%", cb.cdr_bps as f32 / 100.0)
                    } else {
                        String::new()
                    };
                    return (
                        format!(
                            "【博物集 · {} {}/6】 气血+{} 全攻+{:.1}% 暴+{:.1}%{cdr_part}",
                            cb.tier_name_zh,
                            cb.unique_provenances,
                            cb.hp_flat,
                            cb.elem_atk_bps as f32 / 100.0,
                            cb.crit_bps as f32 / 100.0
                        ),
                        format!("已录:{}  ·  {tail}", have.join("·")),
                        Color::srgb(0.98, 0.84, 0.44),
                    );
                }
                let relic_idx = idx - 1;
                let len = build.treasures.len();
                if relic_idx >= len {
                    return (String::new(), String::new(), muted_c);
                }
                let r = &build.treasures[len - 1 - relic_idx];
                let rgb = r.rarity.color_rgb();
                (
                    format!("［{}］{}", r.rarity.label_zh(), r.name_zh),
                    format!(
                        "出土/缴获: {}  ·  鉴赏估值 {} 文",
                        r.provenance_zh, r.value_wen
                    ),
                    Color::srgb(rgb[0], rgb[1], rgb[2]),
                )
            }
            DrawerTab::Life => {
                let sim = &sim_res.0;
                let pantry = &build.pantry;
                let reg_u8 = sim.active_region as u8;
                let flux = sim.daily_market_flux_bps;
                match idx {
                    0 => {
                        let c0 = sim.case_clues_count(0);
                        let c1 = sim.case_clues_count(1);
                        let s0 = if (pantry.cases_solved & 1) != 0 {
                            "已破"
                        } else {
                            "勘察中"
                        };
                        let s1 = if (pantry.cases_solved & 2) != 0 {
                            "已破"
                        } else {
                            "勘察中"
                        };
                        (
                            format!(
                                "【悬案录】清河漕运奇案 {c0}/3（{s0}） · 昭陵秘钥考据 {c1}/3（{s1}）"
                            ),
                            format!(
                                "行囊铜钱 {}文 · 商贸盈利 {}文 · 炊烟 {} 菜 · 客栈安枕 {} 夜",
                                build.copper_wen,
                                pantry.trade_profit_wen,
                                pantry.dishes_cooked,
                                pantry.lodging_nights
                            ),
                            Color::srgb(0.98, 0.86, 0.42),
                        )
                    }
                    1 => {
                        let next_r = sim.active_region.next();
                        let flux_pct = flux as i32 / 100;
                        (
                            format!(
                                "【驿路远行】当前：{}  →  点击启程前往【{}】",
                                sim.active_region.name_zh(),
                                next_r.name_zh()
                            ),
                            format!(
                                "今日四境商市行情浮动 +{flux_pct}% · 药材进镇 / 鲜鱼北运皆享溢价（亦可用 N 键）"
                            ),
                            Color::srgb(0.42, 0.90, 0.84),
                        )
                    }
                    2 | 3 => {
                        let rank = idx - 2;
                        if let Some(mat) = pick_top_arbitrage_material(pantry, reg_u8, flux, rank) {
                            let qty = pantry.counts[mat as usize];
                            let px = mat.regional_price_wen(reg_u8, flux);
                            let rgb = mat.color_rgb();
                            (
                                format!(
                                    "［市集寄售］{} ×{qty}  ·  本境收购价 +{px}文/份",
                                    mat.label_zh()
                                ),
                                format!(
                                    "类别：{} · 点击立即售出 1 份（当前：{}）",
                                    mat.category_zh(),
                                    sim.active_region.name_zh()
                                ),
                                Color::srgb(rgb[0], rgb[1], rgb[2]),
                            )
                        } else {
                            (
                                "［市集寄售］行囊暂无可售山珍矿材".to_owned(),
                                "前往西山药谷 / 南岸渔港 / 北境关隘按 V 采集补充".to_owned(),
                                muted_c,
                            )
                        }
                    }
                    4..=6 => {
                        let rec = match idx {
                            4 => RecipeId::SteamedCarp,
                            5 => RecipeId::ReishiElixir,
                            _ => RecipeId::GinsengHotpot,
                        };
                        let (a, b) = rec.ingredients();
                        let qa = pantry.counts[a as usize];
                        let qb = pantry.counts[b as usize];
                        let ok = pantry.can_cook(rec);
                        let col = if ok {
                            Color::srgb(0.96, 0.80, 0.42)
                        } else {
                            muted_c
                        };
                        (
                            format!("［炊烟烹饪］{}  ·  {}", rec.name_zh(), rec.buff_label_zh()),
                            format!(
                                "需：{}({qa}/1) + {}({qb}/1) · {}",
                                a.label_zh(),
                                b.label_zh(),
                                if ok {
                                    "点击立烹（亦可用 B 键）"
                                } else {
                                    "食材不足"
                                }
                            ),
                            col,
                        )
                    }
                    _ => {
                        let iron = pantry.counts[MaterialKind::ColdIronOre as usize];
                        let cin = pantry.counts[MaterialKind::CinnabarOre as usize];
                        let ok = iron > 0 || cin > 0;
                        let col = if ok {
                            Color::srgb(0.98, 0.64, 0.34)
                        } else {
                            muted_c
                        };
                        (
                            format!(
                                "［精矿锻兵］耗玄铁/朱砂精铸【{}】（保底 4★–6★）",
                                build.gear[sel_slot].slot.label_zh()
                            ),
                            format!(
                                "行囊矿石：寒铁矿石 ×{iron} · 朱砂矿石 ×{cin} · {}",
                                if ok {
                                    "点击精锻（亦可用 O 键）"
                                } else {
                                    "矿石不足"
                                }
                            ),
                            col,
                        )
                    }
                }
            }
        }
    };

    for (rt, mut txt, mut col) in &mut row_t_q {
        let (title, _, c) = make_row(rt.0);
        txt.0 = title;
        col.0 = c;
    }
    for (rm, mut txt) in &mut row_m_q {
        let (_, meta, _) = make_row(rm.0);
        txt.0 = meta;
    }
}
