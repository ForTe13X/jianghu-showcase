//! Modern Song-ink minimalist spatial overlays:
//! - Circular antique bronze-mirror compass minimap (`铜镜`, `98×98 px`, top-right open sky)
//!   with muted mineral water ribbon, vermilion *Hongqiao* accent, hall footprints, cruising barges,
//!   round faction dots, and a quiet centered coordinate subtitle beneath.
//! - Borderless ink-shadowed projected overhead titles strictly culled by indoor/outdoor building
//!   parity (`npc_building == sim.player.active_building`), suppressed at frame 0, in dense crowd
//!   stress mode, and while the `KeyC` cultivation drawer is open.
//! - Borderless rising floating combat damage callouts including `融爆` (Melt) and `感电`
//!   (Superconduct) elemental reaction labels.

use crate::{
    FrameSimDelta, SimRes, actors::m, character_ui::CharacterDrawerState, hud::ActiveUiLocale,
    ui_icons::WuxiaIconAtlas, world_map::WorldMapState, world_render::CinemaScopeState,
};
use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
};
use jianghu_core::Faction;
use jianghu_sim::{AI_DEAD, DamagePopupKind};
use jianghu_world::SettlementScene;
use std::f32::consts::TAU;

const MAP_PX: f32 = 104.0;
const MAP_HALF_SPAN_M: f32 = 44.0;
const MAX_MINIMAP_NPCS: usize = 18;
const MAX_MINIMAP_BOATS: usize = 5;
const MAX_NAMEPLATES: usize = 6;
const MAX_POPUPS: usize = 18;
const MAX_BUFF_SLOTS: usize = 5;
const PLATE_HALF_W: f32 = 50.0;

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

fn ink_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.0, 1.1),
        color: Color::srgba(0.015, 0.02, 0.028, 0.94),
    }
}

#[derive(Component)]
pub struct MinimapRoot;
#[derive(Component)]
pub struct MinimapCoordText;
#[derive(Component)]
pub struct MinimapHotkeyText;
#[derive(Component)]
pub struct HudBuffSlot(pub usize);
#[derive(Component)]
pub struct HudBuffIcon(pub usize);
#[derive(Component)]
pub struct HudBuffTag(pub usize);
#[derive(Component)]
pub struct MinimapStaticRect {
    pub cx: f32,
    pub cz: f32,
    pub w: f32,
    pub d: f32,
}
#[derive(Component)]
pub struct MinimapAimPip;
#[derive(Component)]
pub struct MinimapBoatPip(pub usize);
#[derive(Component)]
pub struct MinimapNpcPip(pub usize);
#[derive(Component)]
pub struct MinimapNodePip(pub usize);
#[derive(Component)]
pub struct MinimapCluePip(pub usize);
#[derive(Component)]
pub struct HeroPlateRoot;
#[derive(Component)]
pub struct HeroPlateTitle;
#[derive(Component)]
pub struct NpcPlateRoot(pub usize);
#[derive(Component)]
pub struct NpcPlateTitle(pub usize);
#[derive(Component)]
pub struct NpcPlateName(pub usize);
#[derive(Component)]
pub struct DamagePopupNode(pub usize);
#[derive(Component)]
pub struct CinemaScopeBar;
#[derive(Component)]
pub struct CinemaTitleCardRoot;
#[derive(Component)]
pub struct CinemaTitleCardMain;
#[derive(Component)]
pub struct CinemaTitleCardSub;

#[derive(Clone, Copy)]
struct ActivePopup {
    active: bool,
    world_pos: Vec3,
    age: f32,
    lifetime: f32,
    amount: i32,
    kind: DamagePopupKind,
    drift_x: f32,
}

impl Default for ActivePopup {
    fn default() -> Self {
        Self {
            active: false,
            world_pos: Vec3::ZERO,
            age: 0.0,
            lifetime: 0.82,
            amount: 0,
            kind: DamagePopupKind::Normal,
            drift_x: 0.0,
        }
    }
}

#[derive(Resource)]
pub struct PopupPool {
    slots: [ActivePopup; MAX_POPUPS],
    cursor: usize,
}

impl Default for PopupPool {
    fn default() -> Self {
        Self {
            slots: [ActivePopup::default(); MAX_POPUPS],
            cursor: 0,
        }
    }
}

#[inline]
fn world_to_map(wx: f32, wz: f32, px: f32, pz: f32) -> (f32, f32) {
    let scale = (MAP_PX * 0.5) / MAP_HALF_SPAN_M;
    (
        MAP_PX * 0.5 + (wx - px) * scale,
        MAP_PX * 0.5 + (wz - pz) * scale,
    )
}

pub fn spawn_wuxia_overlay(
    commands: &mut Commands,
    asset_server: &AssetServer,
    scene: &SettlementScene,
    icons: &WuxiaIconAtlas,
) {
    commands.insert_resource(PopupPool::default());
    let font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    let gold_rim = Color::srgba(0.86, 0.75, 0.52, 0.56);
    let shadow = ink_shadow();
    let scale = (MAP_PX * 0.5) / MAP_HALF_SPAN_M;

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
            GlobalZIndex(-1),
        ))
        .with_children(|layer| {
            // 1. Translucent Song-ink pill Hero two-line overhead mark (crisp on bright sky & plaster!)
            layer
                .spawn((
                    HeroPlateRoot,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(PLATE_HALF_W * 2.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(4.0), Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.025, 0.032, 0.042, 0.48)),
                    Visibility::Hidden,
                ))
                .with_children(|p| {
                    p.spawn((
                        HeroPlateTitle,
                        Text::new("清河游侠"),
                        font_px(&ui_font, 9.0),
                        TextColor(Color::srgba(0.96, 0.85, 0.54, 0.96)),
                        shadow,
                    ));
                    p.spawn((
                        Text::new("行者·墨鸣"),
                        font_px(&ui_font, 10.4),
                        TextColor(Color::srgb(0.96, 0.98, 0.95)),
                        shadow,
                    ));
                });

            // 2. Subtle Song-ink pill nearby NPC two-line world titles
            for idx in 0..MAX_NAMEPLATES {
                layer
                    .spawn((
                        NpcPlateRoot(idx),
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(PLATE_HALF_W * 2.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(Val::Px(4.0), Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.025, 0.032, 0.042, 0.46)),
                        Visibility::Hidden,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            NpcPlateTitle(idx),
                            Text::new(""),
                            font_px(&ui_font, 8.8),
                            TextColor(Color::srgba(0.95, 0.86, 0.60, 0.94)),
                            shadow,
                        ));
                        p.spawn((
                            NpcPlateName(idx),
                            Text::new(""),
                            font_px(&ui_font, 10.0),
                            TextColor(Color::srgb(0.93, 0.96, 0.96)),
                            shadow,
                        ));
                    });
            }

            // 3. Borderless rising floating combat damage & elemental reaction callouts
            for idx in 0..MAX_POPUPS {
                layer.spawn((
                    DamagePopupNode(idx),
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                    Text::new(""),
                    font_px(&font, 13.0),
                    TextColor(Color::srgb(1.0, 0.95, 0.84)),
                    shadow,
                    Visibility::Hidden,
                ));
            }
        });

    // 4. Sculptural circular bronze-mirror (`铜镜`) compass minimap floating in upper-right corner
    commands
        .spawn((
            MinimapRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                right: Val::Px(26.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.0),
                ..default()
            },
        ))
        .with_children(|wrap| {
            // Outer double antique-brass bronze-mirror bezel ring
            wrap.spawn((
                Node {
                    width: Val::Px(MAP_PX + 6.0),
                    height: Val::Px(MAP_PX + 6.0),
                    border: UiRect::all(Val::Px(1.2)),
                    border_radius: BorderRadius::all(Val::Px((MAP_PX + 6.0) * 0.5)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.032, 0.038, 0.044, 0.52)),
                BorderColor::all(Color::srgba(0.92, 0.80, 0.54, 0.68)),
            ))
            .with_children(|bezel| {
                bezel
                    .spawn((
                        Node {
                            width: Val::Px(MAP_PX),
                            height: Val::Px(MAP_PX),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(MAP_PX * 0.5)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.048, 0.066, 0.068, 0.72)),
                        BorderColor::all(gold_rim),
                    ))
                    .with_children(|map| {
                        let canal_n = m(scene.canal_min_z);
                        let canal_s = m(scene.canal_max_z);
                        let mut add_rect = |cx: f32, cz: f32, w: f32, d: f32, color: Color| {
                            map.spawn((
                                MinimapStaticRect { cx, cz, w, d },
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px((w * scale).max(2.0)),
                                    height: Val::Px((d * scale).max(2.0)),
                                    ..default()
                                },
                                BackgroundColor(color),
                            ));
                        };
                        add_rect(0.0, 5.4, 116.0, 8.0, Color::srgba(0.56, 0.52, 0.44, 0.28));
                        add_rect(
                            0.0,
                            (canal_n + canal_s) * 0.5,
                            180.0,
                            canal_s - canal_n,
                            Color::srgba(0.18, 0.46, 0.46, 0.72),
                        );
                        let p_cx = m(scene.pond.min_x + scene.pond.max_x) * 0.5;
                        let p_cz = m(scene.pond.min_z + scene.pond.max_z) * 0.5;
                        add_rect(
                            p_cx,
                            p_cz,
                            m(scene.pond.max_x - scene.pond.min_x),
                            m(scene.pond.max_z - scene.pond.min_z),
                            Color::srgba(0.18, 0.48, 0.39, 0.68),
                        );
                        for br in &scene.bridges {
                            let bx = m(br.min_x + br.max_x) * 0.5;
                            let bw = m(br.max_x - br.min_x);
                            let col = if br.is_timber {
                                Color::srgba(0.72, 0.62, 0.46, 0.76)
                            } else {
                                Color::srgba(0.84, 0.30, 0.22, 0.90)
                            };
                            add_rect(
                                bx,
                                (canal_n + canal_s) * 0.5,
                                bw,
                                canal_s - canal_n + 1.2,
                                col,
                            );
                        }
                        for plat in &scene.terrain_platforms {
                            let px = m(plat.min_x + plat.max_x) * 0.5;
                            let pz = m(plat.min_z + plat.max_z) * 0.5;
                            let col = if plat.is_mountain_cliff {
                                Color::srgba(0.42, 0.64, 0.66, 0.44)
                            } else {
                                Color::srgba(0.88, 0.38, 0.24, 0.68)
                            };
                            add_rect(
                                px,
                                pz,
                                m(plat.max_x - plat.min_x),
                                m(plat.max_z - plat.min_z),
                                col,
                            );
                        }
                        for b in &scene.buildings {
                            let bx = m(b.min_x + b.max_x) * 0.5;
                            let bz = m(b.min_z + b.max_z) * 0.5;
                            let col = if b.is_background_shell {
                                Color::srgba(0.52, 0.52, 0.50, 0.26)
                            } else {
                                Color::srgba(0.82, 0.75, 0.62, 0.48)
                            };
                            add_rect(bx, bz, m(b.max_x - b.min_x), m(b.max_z - b.min_z), col);
                        }
                        for site in &scene.raid_sites {
                            let sx = m(site.min_x + site.max_x) * 0.5;
                            let sz = m(site.min_z + site.max_z) * 0.5;
                            add_rect(
                                sx,
                                sz,
                                m(site.max_x - site.min_x),
                                m(site.max_z - site.min_z),
                                Color::srgba(0.76, 0.28, 0.22, 0.34),
                            );
                        }
                        for ch in &scene.chests {
                            let col = if ch.min_stars >= 6 {
                                Color::srgb(1.0, 0.82, 0.30)
                            } else if ch.min_stars >= 5 {
                                Color::srgb(0.80, 0.56, 1.0)
                            } else {
                                Color::srgb(0.42, 0.78, 1.0)
                            };
                            add_rect(m(ch.x_mm), m(ch.z_mm), 2.8, 2.8, col);
                        }
                        for wp in &scene.wayposts {
                            add_rect(
                                m(wp.x_mm),
                                m(wp.z_mm),
                                3.2,
                                3.2,
                                Color::srgb(0.24, 0.90, 0.84),
                            );
                        }
                        // Subtle bronze-mirror cardinal hairlines
                        map.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                top: Val::Px(MAP_PX * 0.5),
                                left: Val::Px(8.0),
                                width: Val::Px(MAP_PX - 16.0),
                                height: Val::Px(1.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.90, 0.80, 0.56, 0.12)),
                        ));
                        map.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(MAP_PX * 0.5),
                                top: Val::Px(12.0),
                                width: Val::Px(1.0),
                                height: Val::Px(MAP_PX - 24.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.90, 0.80, 0.56, 0.12)),
                        ));
                        for idx in 0..scene.resource_nodes.len() {
                            map.spawn((
                                MinimapNodePip(idx),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px(3.0),
                                    height: Val::Px(3.0),
                                    border_radius: BorderRadius::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.32, 0.92, 0.52)),
                                Visibility::Hidden,
                            ));
                        }
                        for idx in 0..scene.clue_nodes.len() {
                            map.spawn((
                                MinimapCluePip(idx),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px(4.2),
                                    height: Val::Px(4.2),
                                    border_radius: BorderRadius::all(Val::Px(2.1)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(1.0, 0.88, 0.34)),
                                Visibility::Hidden,
                            ));
                        }
                        for i in 0..MAX_MINIMAP_BOATS {
                            map.spawn((
                                MinimapBoatPip(i),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px(4.5),
                                    height: Val::Px(2.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.95, 0.76, 0.38, 0.85)),
                                Visibility::Hidden,
                            ));
                        }
                        for i in 0..MAX_MINIMAP_NPCS {
                            map.spawn((
                                MinimapNpcPip(i),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px(3.5),
                                    height: Val::Px(3.5),
                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.48, 0.88, 0.78)),
                                Visibility::Hidden,
                            ));
                        }
                        // Delicate heading spark & crisp centered ivory player pip
                        map.spawn((
                            MinimapAimPip,
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(3.0),
                                height: Val::Px(3.0),
                                border_radius: BorderRadius::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.98, 0.85, 0.42)),
                        ));
                        map.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(MAP_PX * 0.5 - 2.6),
                                top: Val::Px(MAP_PX * 0.5 - 2.6),
                                width: Val::Px(5.2),
                                height: Val::Px(5.2),
                                border_radius: BorderRadius::all(Val::Px(2.6)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.97, 0.96, 0.92)),
                        ));
                        // Cardinal bronze-mirror compass stamps (`北` champagne gold + quiet `东/南/西`)
                        for &(lbl, lx, ty, col) in &[
                            (
                                "北",
                                MAP_PX * 0.5 - 4.2,
                                2.0,
                                Color::srgba(0.96, 0.86, 0.56, 0.90),
                            ),
                            (
                                "南",
                                MAP_PX * 0.5 - 4.2,
                                MAP_PX - 11.5,
                                Color::srgba(0.84, 0.78, 0.64, 0.52),
                            ),
                            (
                                "西",
                                3.5,
                                MAP_PX * 0.5 - 4.5,
                                Color::srgba(0.84, 0.78, 0.64, 0.52),
                            ),
                            (
                                "东",
                                MAP_PX - 11.5,
                                MAP_PX * 0.5 - 4.5,
                                Color::srgba(0.84, 0.78, 0.64, 0.52),
                            ),
                        ] {
                            map.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    top: Val::Px(ty),
                                    left: Val::Px(lx),
                                    ..default()
                                },
                                Text::new(lbl),
                                font_px(&font, 7.6),
                                TextColor(col),
                            ));
                        }
                    });
            });

            // Crisp Song-ink coordinate pill beneath bronze mirror
            wrap.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)),
                    border: UiRect::all(Val::Px(0.8)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.025, 0.032, 0.042, 0.62)),
                BorderColor::all(Color::srgba(0.88, 0.76, 0.50, 0.36)),
            ))
            .with_children(|cp| {
                cp.spawn((
                    MinimapCoordText,
                    Text::new("-4, 6"),
                    font_px(&ui_font, 9.8),
                    TextColor(Color::srgba(0.95, 0.91, 0.82, 0.94)),
                    shadow,
                ));
            });

            // Quick-hotkey micro-strip (`[M] 舆图 · [C] 行卷 · [F11]`)
            wrap.spawn((
                MinimapHotkeyText,
                Text::new("[M] 舆图 · [C] 行卷 · [F11]"),
                font_px(&ui_font, 9.0),
                TextColor(Color::srgba(0.92, 0.85, 0.68, 0.84)),
                shadow,
            ));

            // M43 5-Slot MMORPG Active Buff & Culinary Aura Icon Tray (Justice Online / FFXIV style)
            wrap.spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::FlexStart,
                column_gap: Val::Px(4.5),
                margin: UiRect::top(Val::Px(3.0)),
                ..default()
            })
            .with_children(|tray| {
                for slot in 0..MAX_BUFF_SLOTS {
                    tray.spawn((
                        HudBuffSlot(slot),
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(1.5),
                            ..default()
                        },
                        Visibility::Hidden,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Node {
                                width: Val::Px(26.0),
                                height: Val::Px(26.0),
                                padding: UiRect::all(Val::Px(2.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.04, 0.048, 0.058, 0.84)),
                            BorderColor::all(Color::srgba(0.92, 0.78, 0.44, 0.78)),
                        ))
                        .with_children(|ic| {
                            ic.spawn((
                                HudBuffIcon(slot),
                                ImageNode::new(icons.gastro[0].clone()),
                                Node {
                                    width: Val::Px(21.0),
                                    height: Val::Px(21.0),
                                    ..default()
                                },
                            ));
                        });
                        b.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(3.5), Val::Px(0.5)),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.025, 0.032, 0.042, 0.68)),
                        ))
                        .with_children(|tg| {
                            tg.spawn((
                                HudBuffTag(slot),
                                Text::new(""),
                                font_px(&ui_font, 8.2),
                                TextColor(Color::srgb(0.96, 0.90, 0.72)),
                                shadow,
                            ));
                        });
                    });
                }
            });
        });

    // M62 Report-49 Authentic `2.39:1` CinemaScope Anamorphic Letterbox Mattes (12.78% top & bottom = 138 px @ 1080p)
    // + Full-Screen Song-Calligraphy Theatrical Intertitle Card (toggled via `[F9]` or ShowcaseM64)
    for is_top in [true, false] {
        commands.spawn((
            CinemaScopeBar,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: if is_top { Val::Px(0.0) } else { Val::Auto },
                bottom: if is_top { Val::Auto } else { Val::Px(0.0) },
                height: Val::Percent(12.78),
                ..default()
            },
            BackgroundColor(Color::srgb(0.012, 0.012, 0.016)),
            GlobalZIndex(90),
            Visibility::Hidden,
        ));
    }
    commands
        .spawn((
            CinemaTitleCardRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.014, 0.013, 0.017, 1.0)),
            GlobalZIndex(95),
            Visibility::Hidden,
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    width: Val::Px(120.0),
                    height: Val::Px(1.5),
                    margin: UiRect::bottom(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.84, 0.24, 0.18, 0.85)),
            ));
            card.spawn((
                CinemaTitleCardMain,
                Text::new(""),
                font_px(&font, 42.0),
                TextColor(Color::srgb(0.95, 0.86, 0.66)),
                shadow,
            ));
            card.spawn((
                CinemaTitleCardSub,
                Text::new(""),
                font_px(&ui_font, 14.5),
                TextColor(Color::srgba(0.84, 0.78, 0.68, 0.88)),
                shadow,
            ));
            card.spawn((
                Node {
                    width: Val::Px(120.0),
                    height: Val::Px(1.5),
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.84, 0.24, 0.18, 0.85)),
            ));
        });
}

/// M62/M66 Updates the `2.39:1` CinemaScope letterbox mattes, dynamic minimap safe-frame inset, and intertitle cards.
#[allow(clippy::type_complexity)]
pub fn update_cinemascope_overlay(
    cinema: Res<CinemaScopeState>,
    mut bar_q: Query<&mut Visibility, (With<CinemaScopeBar>, Without<CinemaTitleCardRoot>)>,
    mut card_q: Query<&mut Visibility, (With<CinemaTitleCardRoot>, Without<CinemaScopeBar>)>,
    mut minimap_node_q: Query<
        &mut Node,
        (
            With<MinimapRoot>,
            Without<CinemaScopeBar>,
            Without<CinemaTitleCardRoot>,
        ),
    >,
    mut main_txt_q: Query<&mut Text, (With<CinemaTitleCardMain>, Without<CinemaTitleCardSub>)>,
    mut sub_txt_q: Query<&mut Text, (With<CinemaTitleCardSub>, Without<CinemaTitleCardMain>)>,
) {
    let bar_vis = if cinema.active {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut v in &mut bar_q {
        if *v != bar_vis {
            *v = bar_vis;
        }
    }
    // M66: Shift top-right bronze-mirror minimap + buff tray cleanly below the `12.78%` CinemaScope matte!
    if let Ok(mut mn) = minimap_node_q.single_mut() {
        let want_top = if cinema.active {
            Val::Percent(14.1)
        } else {
            Val::Px(20.0)
        };
        if mn.top != want_top {
            mn.top = want_top;
        }
    }
    if let Ok(mut cv) = card_q.single_mut() {
        if let Some((zh, en)) = cinema.title_card {
            if *cv != Visibility::Inherited {
                *cv = Visibility::Inherited;
            }
            if let Ok(mut mt) = main_txt_q.single_mut()
                && mt.0 != zh
            {
                mt.0 = zh.to_owned();
            }
            if let Ok(mut st) = sub_txt_q.single_mut()
                && st.0 != en
            {
                st.0 = en.to_owned();
            }
        } else if *cv != Visibility::Hidden {
            *cv = Visibility::Hidden;
        }
    }
}

/// M43 Updates the Top-Right MMORPG Quick-Hotkey Strip & 5-Slot Active Buff / Culinary Aura Tray
/// directly beneath the bronze-mirror minimap (`饱腹 / 安枕 / 套装共鸣 / 蓄劲怒火 / 味圣天启`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_minimap_buff_tray(
    sim_res: Res<SimRes>,
    locale: Res<ActiveUiLocale>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    cinema: Res<CinemaScopeState>,
    icons: Res<WuxiaIconAtlas>,
    mut hotkey_q: Query<&mut Text, (With<MinimapHotkeyText>, Without<HudBuffTag>)>,
    mut slot_q: Query<(&HudBuffSlot, &mut Visibility)>,
    mut icon_q: Query<(&HudBuffIcon, &mut ImageNode)>,
    mut tag_q: Query<(&HudBuffTag, &mut Text, &mut TextColor), Without<MinimapHotkeyText>>,
    mut tray_cache: Local<Option<(bool, usize, u16, bool, u8, u32, bool)>>,
) {
    if drawer.open || world_map.open || cinema.hud_clean {
        return;
    }
    let sim = &sim_res.0;
    let en = locale.0 == jianghu_core::UiLocale::En;
    let set_cnt = sim.hero_build.active_set_bonuses().len();
    let meal_secs = sim.hero_build.pantry.meal_buff_ticks / 60;
    let rest_on = sim.hero_build.pantry.rest_buff_ticks > 0;
    let (combat_kind, combat_val) = if sim.player.feilong_sentry_ticks > 0 {
        (1u8, u32::from(sim.player.feilong_sentry_ticks) / 60)
    } else if sim.deck.empowered {
        (2u8, 1u32)
    } else if sim.player.fury_ramp_stacks > 0 {
        (3u8, u32::from(sim.player.fury_ramp_stacks))
    } else if sim.player.on_rooftop {
        (4u8, 1u32)
    } else {
        (0u8, 0u32)
    };
    let biopic_on = sim.biopic.divine_guidance_bps >= 5_000 || !sim.biopic.epiphanies.is_empty();
    let key = (
        en,
        set_cnt,
        meal_secs,
        rest_on,
        combat_kind,
        combat_val,
        biopic_on,
    );
    if *tray_cache == Some(key) {
        return;
    }
    *tray_cache = Some(key);

    if let Ok(mut hk) = hotkey_q.single_mut() {
        let next = if en {
            "[M] Atlas · [C] Scroll · [F11]"
        } else {
            "[M] 舆图 · [C] 行卷 · [F11]"
        };
        if hk.as_ref().0 != next {
            hk.0.clear();
            hk.0.push_str(next);
        }
    }

    let mut active: Vec<(Handle<Image>, String, Color)> = Vec::with_capacity(MAX_BUFF_SLOTS);
    // 1. Suit Set Synergy Aura (active whenever wearing >= 2 matched Song set pieces)
    if set_cnt > 0 {
        active.push((
            icons.equip[1].clone(),
            if en {
                format!("Set×{set_cnt}")
            } else {
                format!("套装{set_cnt}")
            },
            Color::srgb(0.96, 0.84, 0.46),
        ));
    }
    // 2. Culinary Meal Buff (`饱腹`)
    if sim.hero_build.pantry.meal_buff_ticks > 0 {
        let secs = sim.hero_build.pantry.meal_buff_ticks / 60;
        active.push((
            icons.gastro[0].clone(),
            if en {
                format!("Fed {secs}s")
            } else {
                format!("饱腹{secs}s")
            },
            Color::srgb(0.98, 0.78, 0.42),
        ));
    }
    // 3. Inn Lodging Rest Aura (`安枕`)
    if sim.hero_build.pantry.rest_buff_ticks > 0 {
        active.push((
            icons.misc[1].clone(),
            if en { "Rested" } else { "安枕" }.to_owned(),
            Color::srgb(0.54, 0.92, 0.78),
        ));
    }
    // 4. Active Combat Empower / Fury / Feilong / Liumai / Qinggong Buff
    if sim.player.feilong_sentry_ticks > 0 {
        let s = sim.player.feilong_sentry_ticks / 60;
        active.push((
            icons.skills[4].clone(),
            if en {
                format!("Drag {s}s")
            } else {
                format!("飞龙{s}s")
            },
            Color::srgb(1.0, 0.80, 0.30),
        ));
    } else if sim.deck.empowered {
        active.push((
            icons.skills[1].clone(),
            if en { "Charged" } else { "蓄劲" }.to_owned(),
            Color::srgb(0.99, 0.86, 0.38),
        ));
    } else if sim.player.fury_ramp_stacks > 0 {
        active.push((
            icons.skills[2].clone(),
            if en {
                format!("Fury×{}", sim.player.fury_ramp_stacks)
            } else {
                format!("怒火×{}", sim.player.fury_ramp_stacks)
            },
            Color::srgb(0.98, 0.56, 0.28),
        ));
    } else if sim.player.on_rooftop {
        active.push((
            icons.skills[5].clone(),
            if en { "Qinggong" } else { "御风" }.to_owned(),
            Color::srgb(0.42, 0.90, 0.96),
        ));
    }
    // 5. Culinary Biopic Divine Palate / Conatus Aura (`味圣天启`)
    if sim.biopic.divine_guidance_bps >= 5_000 || !sim.biopic.epiphanies.is_empty() {
        active.push((
            icons.biopic[1].clone(),
            if en { "Palate" } else { "味圣" }.to_owned(),
            Color::srgb(0.98, 0.84, 0.44),
        ));
    }

    for (slot, mut vis) in &mut slot_q {
        *vis = if slot.0 < active.len() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (ic, mut img) in &mut icon_q {
        if let Some((h, _, _)) = active.get(ic.0) {
            img.image = h.clone();
        }
    }
    for (tg, mut txt, mut col) in &mut tag_q {
        if let Some((_, label, c)) = active.get(tg.0) {
            txt.0 = label.clone();
            col.0 = *c;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_minimap_overlay(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    cinema: Res<CinemaScopeState>,
    mut root_q: Query<
        &mut Visibility,
        (
            With<MinimapRoot>,
            Without<MinimapBoatPip>,
            Without<MinimapNpcPip>,
            Without<MinimapNodePip>,
            Without<MinimapCluePip>,
        ),
    >,
    mut coord_q: Query<&mut Text, With<MinimapCoordText>>,
    mut static_q: Query<
        (&MinimapStaticRect, &mut Node),
        (
            Without<MinimapBoatPip>,
            Without<MinimapNpcPip>,
            Without<MinimapAimPip>,
            Without<MinimapNodePip>,
            Without<MinimapCluePip>,
        ),
    >,
    mut boat_q: Query<
        (&MinimapBoatPip, &mut Node, &mut Visibility),
        (
            Without<MinimapRoot>,
            Without<MinimapStaticRect>,
            Without<MinimapNpcPip>,
            Without<MinimapAimPip>,
            Without<MinimapNodePip>,
            Without<MinimapCluePip>,
        ),
    >,
    mut npc_q: Query<
        (
            &MinimapNpcPip,
            &mut Node,
            &mut BackgroundColor,
            &mut Visibility,
        ),
        (
            Without<MinimapRoot>,
            Without<MinimapStaticRect>,
            Without<MinimapBoatPip>,
            Without<MinimapAimPip>,
            Without<MinimapNodePip>,
            Without<MinimapCluePip>,
        ),
    >,
    mut aim_q: Query<
        &mut Node,
        (
            With<MinimapAimPip>,
            Without<MinimapStaticRect>,
            Without<MinimapBoatPip>,
            Without<MinimapNpcPip>,
            Without<MinimapNodePip>,
            Without<MinimapCluePip>,
        ),
    >,
    mut coord_cache: Local<Option<(i32, i32)>>,
    mut picked_buf: Local<Vec<(i32, f32, f32, Color, f32)>>,
) {
    if let Ok(mut rv) = root_q.single_mut() {
        let want = if drawer.open || world_map.open || cinema.hud_clean {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *rv != want {
            *rv = want;
        }
    }
    if drawer.open || world_map.open || cinema.hud_clean {
        return;
    }
    let sim = &sim_res.0;
    let px = m(sim.player.x_mm);
    let pz = m(sim.player.z_mm);
    let scale = (MAP_PX * 0.5) / MAP_HALF_SPAN_M;

    let coord_now = (px.round() as i32, pz.round() as i32);
    if *coord_cache != Some(coord_now) {
        *coord_cache = Some(coord_now);
        if let Ok(mut txt) = coord_q.single_mut() {
            txt.0 = format!("{}, {}", coord_now.0, coord_now.1);
        }
    }
    for (rect, mut node) in &mut static_q {
        let (mx, my) = world_to_map(rect.cx, rect.cz, px, pz);
        let rw = (rect.w * scale).max(2.0);
        let rd = (rect.d * scale).max(2.0);
        node.left = Val::Px(mx - rw * 0.5);
        node.top = Val::Px(my - rd * 0.5);
    }
    let clip_r_sq = (MAP_HALF_SPAN_M - 4.0).powi(2);
    for (bp, mut node, mut vis) in &mut boat_q {
        if let Some(b) = sim.cruising_boats.get(bp.0) {
            let bx = m(b.x_mm);
            let bz = m(b.z_mm);
            if (bx - px).powi(2) + (bz - pz).powi(2) <= clip_r_sq {
                let (mx, my) = world_to_map(bx, bz, px, pz);
                node.left = Val::Px(mx - 2.25);
                node.top = Val::Px(my - 1.0);
                *vis = Visibility::Inherited;
                continue;
            }
        }
        *vis = Visibility::Hidden;
    }
    if let Ok(mut anode) = aim_q.single_mut() {
        let yaw = (f32::from(sim.player.yaw_u16) / 65_536.0) * TAU;
        anode.left = Val::Px(MAP_PX * 0.5 + yaw.cos() * 6.2 - 1.5);
        anode.top = Val::Px(MAP_PX * 0.5 + yaw.sin() * 6.2 - 1.5);
    }

    picked_buf.clear();
    let picked = &mut *picked_buf;
    for i in 0..sim.agents.tier0_count {
        if sim.agents.ai_state[i] == AI_DEAD {
            continue;
        }
        let nx = m(sim.agents.rel_x_mm[i]);
        let nz = m(sim.agents.rel_z_mm[i]);
        let d2 = (nx - px).powi(2) + (nz - pz).powi(2);
        if d2 > clip_r_sq {
            continue;
        }
        let fac = Faction::from_u8(sim.agents.faction[i]);
        if fac.is_wildling() {
            continue;
        }
        let is_boss = sim.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
        let (prio, col, sz) = match fac {
            Faction::BlackwindBandit if is_boss => (0, Color::srgb(0.98, 0.24, 0.18), 5.0),
            Faction::BlackwindBandit => (1, Color::srgb(0.92, 0.34, 0.26), 3.4),
            Faction::SixDoorsConstable => (2, Color::srgb(0.48, 0.76, 0.96), 3.2),
            _ => (3, Color::srgba(0.68, 0.88, 0.80, 0.72), 2.5),
        };
        picked.push((prio * 10_000 + d2 as i32, nx, nz, col, sz));
    }
    picked.sort_by_key(|e| e.0);
    for (pip, mut node, mut bg, mut vis) in &mut npc_q {
        if let Some(&(_, nx, nz, col, sz)) = picked.get(pip.0) {
            let (mx, my) = world_to_map(nx, nz, px, pz);
            node.left = Val::Px(mx - sz * 0.5);
            node.top = Val::Px(my - sz * 0.5);
            node.width = Val::Px(sz);
            node.height = Val::Px(sz);
            bg.0 = col;
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

/// Synchronizes M17 emerald resource-node pins and gold site-investigation clue pins on the
/// circular bronze-mirror minimap (separate lightweight system keeps Bevy query tuples compact).
#[allow(clippy::type_complexity)]
pub fn sync_minimap_poi_pips(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut node_q: Query<(&MinimapNodePip, &mut Node, &mut Visibility), Without<MinimapCluePip>>,
    mut clue_q: Query<(&MinimapCluePip, &mut Node, &mut Visibility), Without<MinimapNodePip>>,
) {
    if drawer.open {
        return;
    }
    let sim = &sim_res.0;
    let px = m(sim.player.x_mm);
    let pz = m(sim.player.z_mm);
    let clip_r_sq = (MAP_HALF_SPAN_M - 4.0).powi(2);

    for (np, mut node, mut vis) in &mut node_q {
        let harvested = sim.node_harvested.get(np.0).copied().unwrap_or(true);
        if !harvested && let Some(rn) = sim.scene.resource_nodes.get(np.0) {
            let nx = m(rn.x_mm);
            let nz = m(rn.z_mm);
            if (nx - px).powi(2) + (nz - pz).powi(2) <= clip_r_sq {
                let (mx, my) = world_to_map(nx, nz, px, pz);
                node.left = Val::Px(mx - 1.5);
                node.top = Val::Px(my - 1.5);
                *vis = Visibility::Inherited;
                continue;
            }
        }
        *vis = Visibility::Hidden;
    }

    for (cp, mut node, mut vis) in &mut clue_q {
        if let Some(cl) = sim.scene.clue_nodes.get(cp.0) {
            let found = (sim.hero_build.pantry.clues_found & (1u8 << cl.id)) != 0;
            if !found {
                let cx = m(cl.x_mm);
                let cz = m(cl.z_mm);
                if (cx - px).powi(2) + (cz - pz).powi(2) <= clip_r_sq {
                    let (mx, my) = world_to_map(cx, cz, px, pz);
                    node.left = Val::Px(mx - 2.1);
                    node.top = Val::Px(my - 2.1);
                    *vis = Visibility::Inherited;
                    continue;
                }
            }
        }
        *vis = Visibility::Hidden;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_world_nameplates_and_popups(
    mut sim_res: ResMut<SimRes>,
    dt_step: Res<FrameSimDelta>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    cinema: Res<CinemaScopeState>,
    ui_scale: Res<UiScale>,
    mut pool: ResMut<PopupPool>,
    cam_q: Query<(&Camera, &GlobalTransform), (With<Camera3d>, With<IsDefaultUiCamera>)>,
    mut hero_root_q: Query<
        (&mut Node, &mut Visibility),
        (
            With<HeroPlateRoot>,
            Without<NpcPlateRoot>,
            Without<DamagePopupNode>,
        ),
    >,
    mut hero_title_q: Query<
        &mut Text,
        (
            With<HeroPlateTitle>,
            Without<NpcPlateTitle>,
            Without<NpcPlateName>,
            Without<DamagePopupNode>,
        ),
    >,
    mut npc_root_q: Query<
        (&NpcPlateRoot, &mut Node, &mut Visibility),
        (Without<HeroPlateRoot>, Without<DamagePopupNode>),
    >,
    mut npc_title_q: Query<
        (&NpcPlateTitle, &mut Text, &mut TextColor),
        (
            Without<HeroPlateTitle>,
            Without<NpcPlateName>,
            Without<DamagePopupNode>,
        ),
    >,
    mut npc_name_q: Query<
        (&NpcPlateName, &mut Text, &mut TextColor),
        (
            Without<HeroPlateTitle>,
            Without<NpcPlateTitle>,
            Without<DamagePopupNode>,
        ),
    >,
    mut popup_q: Query<
        (
            &DamagePopupNode,
            &mut Node,
            &mut Text,
            &mut TextColor,
            &mut Visibility,
        ),
        (Without<HeroPlateRoot>, Without<NpcPlateRoot>),
    >,
) {
    let sim = &mut sim_res.0;
    let drained: Vec<_> = sim.damage_popups.drain(..).collect();
    for ev in drained {
        let slot = pool.cursor % MAX_POPUPS;
        let drift = ((pool.cursor as i32 % 5) - 2) as f32 * 0.26;
        pool.cursor = pool.cursor.wrapping_add(1);
        pool.slots[slot] = ActivePopup {
            active: true,
            world_pos: Vec3::new(m(ev.x_mm), m(ev.y_mm), m(ev.z_mm)),
            age: 0.0,
            lifetime: if matches!(
                ev.kind,
                DamagePopupKind::Melt | DamagePopupKind::Superconduct
            ) {
                1.02
            } else {
                0.78
            },
            amount: ev.amount,
            kind: ev.kind,
            drift_x: drift,
        };
    }

    let dt = dt_step.seconds;
    if dt > 0.0 {
        for s in &mut pool.slots {
            if s.active {
                s.age += dt;
                if s.age >= s.lifetime {
                    s.active = false;
                }
            }
        }
    }

    let Ok((cam, cam_tf)) = cam_q.single() else {
        return;
    };
    let inv_ui = 1.0 / ui_scale.0.max(0.5);
    let vp_size = cam
        .logical_viewport_size()
        .unwrap_or(Vec2::new(1920.0, 1080.0))
        * inv_ui;
    let ui_w = vp_size.x;
    let ui_h = vp_size.y;
    let suppress_plates = drawer.open
        || world_map.open
        || cinema.hud_clean
        || sim.agents.tier0_count > 300
        || sim.tick == 0;
    let in_safe_frame = |vp: Vec2| {
        if !(54.0..=(ui_w - 64.0)).contains(&vp.x) || !(58.0..=(ui_h - 124.0)).contains(&vp.y) {
            return false;
        }
        // Keep clear of minimalist top-left chop header & top-right circular bronze mirror
        if vp.x < 290.0 && vp.y < 92.0 {
            return false;
        }
        if vp.x > ui_w - 176.0 && vp.y < 156.0 {
            return false;
        }
        // Keep clear of bottom-left vital ribbon & bottom-right Offering deck
        if vp.x < 310.0 && vp.y > ui_h - 150.0 {
            return false;
        }
        if vp.x > ui_w - 440.0 && vp.y > ui_h - 150.0 {
            return false;
        }
        true
    };

    if let Ok((mut node, mut vis)) = hero_root_q.single_mut() {
        let px = m(sim.player.x_mm);
        let pz = m(sim.player.z_mm);
        let py = m(sim
            .player
            .elevation_mm
            .max(sim.scene.ground_height_mm(sim.player.x_mm, sim.player.z_mm)))
            + 2.38;
        if !suppress_plates
            && sim.player.ultimate_iframe_ticks == 0
            && let Ok(vp_raw) = cam.world_to_viewport(cam_tf, Vec3::new(px, py, pz))
            && let vp = vp_raw * inv_ui
            && in_safe_frame(vp)
        {
            node.left = Val::Px(vp.x - PLATE_HALF_W);
            node.top = Val::Px(vp.y - 24.0);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Ok(mut ht) = hero_title_q.single_mut() {
        ht.0 = if sim.player.combo_hits >= 15 {
            "江湖无双".to_owned()
        } else {
            sim.hero_build.uniform.epithet_zh().to_owned()
        };
    }

    struct PlateEntry {
        vp: Vec2,
        title: &'static str,
        name: &'static str,
        title_col: Color,
        name_col: Color,
    }
    let mut entries: Vec<PlateEntry> = Vec::with_capacity(MAX_NAMEPLATES);
    if !suppress_plates {
        let mut cands: Vec<(i32, usize, Vec2, &'static str, &'static str)> = Vec::new();
        let px = m(sim.player.x_mm);
        let pz = m(sim.player.z_mm);
        let hero_vp = cam
            .world_to_viewport(cam_tf, Vec3::new(px, 2.38, pz))
            .ok()
            .map(|v| v * inv_ui);
        for i in 0..sim.agents.tier0_count {
            if sim.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            // Cull indoor occupants' titles whenever viewing outside intact roofs (and vice versa).
            let npc_building = sim
                .scene
                .building_containing(sim.agents.rel_x_mm[i], sim.agents.rel_z_mm[i])
                .map(|b| b.id);
            if npc_building != sim.player.active_building
                || (sim.player.active_building.is_some() && sim.player.floor_level > 0)
            {
                continue;
            }
            let Some((title, name)) = sim.npc_display_title(i) else {
                continue;
            };
            let nx = m(sim.agents.rel_x_mm[i]);
            let nz = m(sim.agents.rel_z_mm[i]);
            let ny = m(sim
                .scene
                .terrain_height_at(sim.agents.rel_x_mm[i], sim.agents.rel_z_mm[i], 20_000)
                .0)
                + 2.26;
            let Ok(vp_raw) = cam.world_to_viewport(cam_tf, Vec3::new(nx, ny, nz)) else {
                continue;
            };
            let vp = vp_raw * inv_ui;
            if !in_safe_frame(vp) {
                continue;
            }
            if sim.nearest_awake_boss(15_500).is_some()
                && ((ui_w * 0.32)..=(ui_w * 0.68)).contains(&vp.x)
                && vp.y < 108.0
            {
                continue;
            }
            if let Some(hvp) = hero_vp
                && (vp.x - hvp.x).abs() < 92.0
                && (vp.y - hvp.y).abs() < 36.0
            {
                continue;
            }
            let is_boss = sim.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
            let screen_d = ((vp.x - 640.0).powi(2) + (vp.y - 340.0).powi(2)) as i32;
            let prio = if is_boss { 0 } else { 1_000_000 + screen_d };
            cands.push((prio, i, vp, title, name));
        }
        cands.sort_by_key(|c| c.0);
        for (_, idx, vp, title, name) in cands {
            if entries.len() >= MAX_NAMEPLATES {
                break;
            }
            if entries.iter().any(|e| {
                e.name == name || ((e.vp.x - vp.x).abs() < 118.0 && (e.vp.y - vp.y).abs() < 40.0)
            }) {
                continue;
            }
            let fac = Faction::from_u8(sim.agents.faction[idx]);
            let (title_col, name_col) = match fac {
                Faction::BlackwindBandit => (
                    Color::srgba(0.98, 0.74, 0.42, 0.90),
                    Color::srgb(1.0, 0.56, 0.46),
                ),
                Faction::SixDoorsConstable => (
                    Color::srgba(0.90, 0.84, 0.62, 0.88),
                    Color::srgb(0.76, 0.89, 1.0),
                ),
                _ => (
                    Color::srgba(0.92, 0.85, 0.64, 0.86),
                    Color::srgb(0.94, 0.95, 0.92),
                ),
            };
            entries.push(PlateEntry {
                vp,
                title,
                name,
                title_col,
                name_col,
            });
        }
    }
    for (tag, mut node, mut vis) in &mut npc_root_q {
        if let Some(e) = entries.get(tag.0) {
            node.left = Val::Px(e.vp.x - PLATE_HALF_W);
            node.top = Val::Px(e.vp.y - 22.0);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (tag, mut txt, mut col) in &mut npc_title_q {
        if let Some(e) = entries.get(tag.0) {
            txt.0 = e.title.to_owned();
            col.0 = e.title_col;
        }
    }
    for (tag, mut txt, mut col) in &mut npc_name_q {
        if let Some(e) = entries.get(tag.0) {
            txt.0 = e.name.to_owned();
            col.0 = e.name_col;
        }
    }

    for (tag, mut node, mut txt, mut col, mut vis) in &mut popup_q {
        let s = pool.slots[tag.0];
        if !s.active || drawer.open || world_map.open || cinema.hud_clean {
            *vis = Visibility::Hidden;
            continue;
        }
        let u = (s.age / s.lifetime).clamp(0.0, 1.0);
        let rise = 1.0 - (1.0 - u).powi(2);
        let wp = s.world_pos + Vec3::new(s.drift_x * rise, rise * 1.55, 0.0);
        if let Ok(vp_raw) = cam.world_to_viewport(cam_tf, wp)
            && let vp = vp_raw * inv_ui
            && (44.0..=(ui_w - 70.0)).contains(&vp.x)
            && (54.0..=(ui_h - 130.0)).contains(&vp.y)
        {
            node.left = Val::Px(vp.x - 28.0);
            node.top = Val::Px(vp.y);
            let alpha = (1.0 - (u - 0.56).max(0.0) / 0.44).clamp(0.0, 1.0);
            let (label, rgb) = match s.kind {
                DamagePopupKind::Melt => (format!("融爆 -{}", s.amount), [1.0, 0.62, 0.24]),
                DamagePopupKind::Superconduct => (format!("感电 -{}", s.amount), [0.68, 0.84, 1.0]),
                DamagePopupKind::Crit => (format!("暴 -{}", s.amount), [1.0, 0.48, 0.22]),
                DamagePopupKind::Break => (format!("破势 -{}", s.amount), [0.90, 0.72, 1.0]),
                DamagePopupKind::Deflect => ("弹反".to_owned(), [1.0, 0.88, 0.42]),
                DamagePopupKind::Normal => (format!("-{}", s.amount), [0.98, 0.96, 0.90]),
            };
            txt.0 = label;
            col.0 = Color::srgba(rgb[0], rgb[1], rgb[2], alpha);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}
