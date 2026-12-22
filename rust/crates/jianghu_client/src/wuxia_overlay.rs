//! World-space names and feedback. Only the focused neighbour gets
//! a calm street label. Combat and the guide allow more detail.
use crate::{
    FrameSimDelta, SimRes,
    actors::m,
    hud::{ActiveUiLocale, Presentation, set_text_if_changed},
    ui_icons::WuxiaIconAtlas,
    world_render::CinemaScopeState,
};
use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
};
use jianghu_core::Faction;
use jianghu_sim::{AI_DEAD, DamagePopupKind, SimDamagePopup};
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
pub struct HudBuffSlot(pub usize);
#[derive(Component)]
pub struct HudBuffIcon(pub usize);
#[derive(Component)]
pub struct HudBuffTag(pub usize);
#[derive(Component)]
pub(crate) enum HeroPlateRoot {
    Name,
    Pendant,
}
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PopupSig {
    x_mm: i32,
    y_mm: i32,
    z_mm: i32,
    amount: i32,
    kind: u8,
}

impl From<&SimDamagePopup> for PopupSig {
    #[inline]
    fn from(ev: &SimDamagePopup) -> Self {
        Self {
            x_mm: ev.x_mm,
            y_mm: ev.y_mm,
            z_mm: ev.z_mm,
            amount: ev.amount,
            kind: ev.kind as u8,
        }
    }
}

#[derive(Resource)]
pub struct PopupPool {
    slots: [ActivePopup; MAX_POPUPS],
    cursor: usize,
    last_seen_tick: u64,
    observed_len: usize,
    last_tail_window: Vec<PopupSig>,
}

impl Default for PopupPool {
    fn default() -> Self {
        Self {
            slots: [ActivePopup::default(); MAX_POPUPS],
            cursor: 0,
            last_seen_tick: 0,
            observed_len: 0,
            last_tail_window: Vec::with_capacity(16),
        }
    }
}

impl PopupPool {
    /// SYS-15 read-only observer: ingests newly appended `SimDamagePopup` events from
    /// `&SimWorld::damage_popups` without mutating `SimWorld` (losslessly tracks both normal
    /// appends and `SimWorld::emit_damage_popup`'s `len >= 48 -> drain(..16)` ring-buffer shift).
    pub fn observe_sim_popups(&mut self, sim_tick: u64, sim_popups: &[SimDamagePopup]) -> usize {
        if sim_tick < self.last_seen_tick || sim_popups.is_empty() {
            self.last_seen_tick = sim_tick;
            self.observed_len = 0;
            self.last_tail_window.clear();
            return 0;
        }
        let sigs: Vec<PopupSig> = sim_popups.iter().map(PopupSig::from).collect();
        let new_start = if self.observed_len == 0 || self.last_tail_window.is_empty() {
            0
        } else if sigs.len() >= self.observed_len
            && sigs[self.observed_len - self.last_tail_window.len()..self.observed_len]
                == self.last_tail_window[..]
        {
            self.observed_len
        } else {
            // `SimWorld::emit_damage_popup` drained a leading chunk (e.g. `..16`); locate the
            // latest matching overlap window so only genuinely new popups are spawned.
            let win_len = self.last_tail_window.len();
            let mut matched_end = None;
            if win_len > 0 && sigs.len() >= win_len {
                for end in (win_len..=sigs.len()).rev() {
                    if sigs[end - win_len..end] == self.last_tail_window[..] {
                        matched_end = Some(end);
                        break;
                    }
                }
            }
            if matched_end.is_none() {
                // Fallback for shorter suffix if >32 entries shifted out in one step
                for k in (1..win_len).rev() {
                    let suffix = &self.last_tail_window[win_len - k..];
                    if sigs.len() >= k && sigs[..k] == suffix[..] {
                        matched_end = Some(k);
                        break;
                    }
                }
            }
            matched_end.unwrap_or(0)
        };

        let mut ingested = 0usize;
        for ev in &sim_popups[new_start..] {
            let slot = self.cursor % MAX_POPUPS;
            let drift = ((self.cursor as i32 % 5) - 2) as f32 * 0.26;
            self.cursor = self.cursor.wrapping_add(1);
            self.slots[slot] = ActivePopup {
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
            ingested += 1;
        }

        self.last_seen_tick = sim_tick;
        self.observed_len = sigs.len();
        let keep = sigs.len().min(16);
        self.last_tail_window.clear();
        self.last_tail_window
            .extend_from_slice(&sigs[sigs.len() - keep..]);
        ingested
    }
}

pub fn spawn_wuxia_overlay(
    commands: &mut Commands,
    asset_server: &AssetServer,
    images: &mut Assets<Image>,
) {
    commands.insert_resource(PopupPool::default());
    let font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    let shadow = ink_shadow();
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
            layer.spawn((
                HeroPlateRoot::Pendant,
                ImageNode::new(crate::hud::pendant(images)),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(22),
                    height: px(16),
                    ..default()
                },
                Visibility::Hidden,
            ));
            layer
                .spawn((
                    HeroPlateRoot::Name,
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

/// Cinematic bars and intertitles.
#[allow(clippy::type_complexity)]
pub fn update_cinemascope_overlay(
    cinema: Res<CinemaScopeState>,
    mut bar_q: Query<&mut Visibility, (With<CinemaScopeBar>, Without<CinemaTitleCardRoot>)>,
    mut card_q: Query<&mut Visibility, (With<CinemaTitleCardRoot>, Without<CinemaScopeBar>)>,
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

pub(crate) fn spawn_buff_tray(
    wrap: &mut ChildSpawnerCommands,
    ui_font: &Handle<Font>,
    icons: &WuxiaIconAtlas,
) {
    let shadow = ink_shadow();
    wrap.spawn((
        crate::hud::Panel::Deck,
        Node {
            position_type: PositionType::Absolute,
            top: px(196),
            right: px(20),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::FlexStart,
            column_gap: Val::Px(4.5),
            margin: UiRect::top(Val::Px(3.0)),
            ..default()
        },
    ))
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
                        font_px(ui_font, 10.0),
                        TextColor(Color::srgb(0.96, 0.90, 0.72)),
                        shadow,
                    ));
                });
            });
        }
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_buff_tray(
    sim_res: Res<SimRes>,
    locale: Res<ActiveUiLocale>,
    ui: Res<Presentation>,
    icons: Res<WuxiaIconAtlas>,
    mut slot_q: Query<(&HudBuffSlot, &mut Visibility)>,
    mut icon_q: Query<(&HudBuffIcon, &mut ImageNode)>,
    mut tag_q: Query<(&HudBuffTag, &mut Text, &mut TextColor)>,
    mut tray_cache: Local<Option<(bool, usize, u16, bool, u8, u32, bool)>>,
) {
    if !ui.deck {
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
pub fn update_world_nameplates_and_popups(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    ui: Res<Presentation>,
    ui_scale: Res<UiScale>,
    mut pool: ResMut<PopupPool>,
    cam_q: Query<(&Camera, &GlobalTransform), (With<Camera3d>, With<IsDefaultUiCamera>)>,
    camera: Res<crate::world_render::CameraMode>,
    mut hero_root_q: Query<
        (&HeroPlateRoot, &mut Node, &mut Visibility),
        (Without<NpcPlateRoot>, Without<DamagePopupNode>),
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
    let sim = &sim_res.0;
    pool.observe_sim_popups(sim.tick, &sim.damage_popups);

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
    let merchant = if sim.approaching_shop() {
        sim.counter_server()
    } else {
        None
    };
    let labels = ui.nameplates(camera.is_archviz());
    let suppress_plates =
        !labels || (sim.agents.tier0_count > 300 && merchant.is_none()) || sim.tick == 0;
    let inset = if ui.cinema { 0.1278 * ui_h } else { 0. };
    let in_safe_frame = |vp: Vec2| {
        let left = vp.x;
        let top = vp.y - inset;
        let bottom = ui_h - inset - vp.y;
        (62.0..=(ui_w - 64.)).contains(&left)
            && top > 42.
            && bottom > 100.
            && !(left < 440. && top < if ui.guide { 253. } else { 110. })
            && !(left > ui_w - 220. && top < 205.)
            && !(left < 335. && bottom < 150.)
            && !(ui.deck && bottom < 216.)
    };
    // The player's mark is independent of the number of nearby agents.
    // Reserve the full name for the guide. A portrait or a conversation
    // never needs a locator on the face.
    let hero_at = (ui.street() && sim.player.ultimate_iframe_ticks == 0 && sim.tick > 0)
        .then(|| {
            let p = &sim.player;
            let base = p
                .elevation_mm
                .max(sim.scene.ground_height_mm(p.x_mm, p.z_mm));
            let head = Vec3::new(m(p.x_mm), m(base) + 2.38, m(p.z_mm));
            cam.world_to_viewport(cam_tf, head)
                .ok()
                .map(|vp| vp * inv_ui)
        })
        .flatten()
        .filter(|vp| in_safe_frame(*vp));
    for (kind, mut node, mut vis) in &mut hero_root_q {
        let (show, anchor) = match kind {
            HeroPlateRoot::Name => (
                labels && ui.guide && merchant.is_none(),
                Vec2::new(PLATE_HALF_W, 24.),
            ),
            HeroPlateRoot::Pendant => (
                !ui.guide && !ui.cinema && !camera.is_archviz(),
                Vec2::new(11., 15.),
            ),
        };
        if let Some(top_left) = hero_at.filter(|_| show).map(|vp| vp - anchor) {
            node.left = Val::Px(top_left.x);
            node.top = Val::Px(top_left.y);
            vis.set_if_neq(Visibility::Inherited);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
    if labels
        && ui.guide
        && let Ok(mut ht) = hero_title_q.single_mut()
    {
        let title = if sim.player.combo_hits >= 15 {
            "江湖无双"
        } else {
            sim.hero_build.uniform.epithet_zh()
        };
        set_text_if_changed(&mut ht, title);
    }

    struct PlateEntry {
        vp: Vec2,
        title: &'static str,
        name: &'static str,
        title_col: Color,
        name_col: Color,
    }
    let mut entries: Vec<PlateEntry> =
        Vec::with_capacity(if suppress_plates { 0 } else { MAX_NAMEPLATES });
    if !suppress_plates {
        let mut cands: Vec<(i32, usize, Vec2, &'static str, &'static str)> = Vec::new();
        let px = m(sim.player.x_mm);
        let pz = m(sim.player.z_mm);
        let hero_vp = cam
            .world_to_viewport(cam_tf, Vec3::new(px, m(sim.player.elevation_mm) + 2.38, pz))
            .ok()
            .map(|v| v * inv_ui);
        let boss_bar = sim.nearest_awake_boss(15_500).is_some();
        let merchant_only = sim.agents.tier0_count > 300;
        let cap = if ui.guide {
            MAX_NAMEPLATES
        } else if ui.deck {
            3
        } else {
            1
        };
        for i in 0..sim.agents.tier0_count {
            let speaker = merchant == Some(i);
            if (merchant_only && !speaker) || sim.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let dx = m(sim.agents.rel_x_mm[i]) - px;
            let dz = m(sim.agents.rel_z_mm[i]) - pz;
            let distance = dx * dx + dz * dz;
            if !speaker && !ui.deck && distance > 5.5 * 5.5 {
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
            let vp = vp_raw * inv_ui - if speaker { Vec2::Y * 12. } else { Vec2::ZERO };
            if !in_safe_frame(vp) {
                continue;
            }
            if boss_bar && ((ui_w * 0.32)..=(ui_w * 0.68)).contains(&vp.x) && vp.y < 108.0 {
                continue;
            }
            if !speaker
                && let Some(hvp) = hero_vp
                && (vp.x - hvp.x).abs() < 92.0
                && (vp.y - hvp.y).abs() < 36.0
            {
                continue;
            }
            let is_boss = sim.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
            let screen_d = ((vp.x - ui_w * 0.5).powi(2) + (vp.y - ui_h * 0.5).powi(2)) as i32;
            let prio = if speaker {
                -1
            } else if is_boss {
                0
            } else {
                1_000_000
                    + if ui.deck {
                        screen_d
                    } else {
                        (distance * 1000.) as i32
                    }
            };
            cands.push((prio, i, vp, title, name));
        }
        cands.sort_by_key(|c| c.0);
        for (_, idx, vp, title, name) in cands {
            if entries.len() >= cap {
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
            vis.set_if_neq(Visibility::Visible);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
    for (tag, mut txt, mut col) in &mut npc_title_q {
        if let Some(e) = entries.get(tag.0) {
            set_text_if_changed(&mut txt, e.title);
            col.set_if_neq(TextColor(e.title_col));
        }
    }
    for (tag, mut txt, mut col) in &mut npc_name_q {
        if let Some(e) = entries.get(tag.0) {
            set_text_if_changed(&mut txt, e.name);
            col.set_if_neq(TextColor(e.name_col));
        }
    }

    for (tag, mut node, mut txt, mut col, mut vis) in &mut popup_q {
        let s = pool.slots[tag.0];
        if !s.active || !ui.street() {
            *vis = Visibility::Hidden;
            continue;
        }
        let u = (s.age / s.lifetime).clamp(0.0, 1.0);
        let rise = 1.0 - (1.0 - u).powi(2);
        let wp = s.world_pos + Vec3::new(s.drift_x * rise, rise * 1.55, 0.0);
        if let Ok(vp_raw) = cam.world_to_viewport(cam_tf, wp)
            && let vp = vp_raw * inv_ui
            && (44.0..=(ui_w - 70.0)).contains(&vp.x)
            && ((54. + inset)..=(ui_h - inset - 130.0)).contains(&vp.y)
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
            set_text_if_changed(&mut txt, &label);
            col.0 = Color::srgba(rgb[0], rgb[1], rgb[2], alpha);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_popup(id: i32, kind: DamagePopupKind) -> SimDamagePopup {
        SimDamagePopup {
            x_mm: id * 100,
            y_mm: 1_500,
            z_mm: -id * 50,
            amount: 40 + id,
            kind,
        }
    }

    #[test]
    fn sys15_popup_observer_is_strictly_read_only_and_handles_ring_shift_and_reset() {
        let mut pool = PopupPool::default();
        let mut sim_buf: Vec<SimDamagePopup> = vec![
            mk_popup(1, DamagePopupKind::Normal),
            mk_popup(2, DamagePopupKind::Crit),
        ];

        // First observation ingests both entries without mutating `sim_buf`
        assert_eq!(pool.observe_sim_popups(10, &sim_buf), 2);
        assert_eq!(sim_buf.len(), 2);
        // Re-observing the same unchanged buffer ingests zero duplicates
        assert_eq!(pool.observe_sim_popups(11, &sim_buf), 0);

        // Append up to SimWorld's 48-entry cap and then simulate `drain(..16)` ring shift
        for i in 3..=48 {
            sim_buf.push(mk_popup(i, DamagePopupKind::Normal));
        }
        assert_eq!(pool.observe_sim_popups(12, &sim_buf), 46);
        assert_eq!(sim_buf.len(), 48);

        sim_buf.drain(..16);
        sim_buf.push(mk_popup(49, DamagePopupKind::Melt));
        sim_buf.push(mk_popup(50, DamagePopupKind::Deflect));
        assert_eq!(
            pool.observe_sim_popups(13, &sim_buf),
            2,
            "must ingest ONLY the 2 newly emitted popups after SimWorld's drain(..16) shift"
        );
        assert_eq!(pool.observe_sim_popups(14, &sim_buf), 0);

        // World reset (`sim_tick` drops back to 0) clears cursor tracking cleanly
        sim_buf.clear();
        assert_eq!(pool.observe_sim_popups(0, &sim_buf), 0);
        sim_buf.push(mk_popup(101, DamagePopupKind::Superconduct));
        assert_eq!(pool.observe_sim_popups(1, &sim_buf), 1);
    }

    #[test]
    fn sys15_update_world_nameplates_and_popups_runs_with_readonly_sim_res() {
        let mut world = World::new();
        let mut sim =
            jianghu_sim::SimWorld::new(0x5096, 512, 96, &jianghu_core::ContentRegistry::default());
        sim.tick = 12;
        sim.damage_popups.push(mk_popup(7, DamagePopupKind::Crit));
        let before_len = sim.damage_popups.len();
        world.insert_resource(SimRes(sim));
        world.insert_resource(FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: false,
        });
        world.insert_resource(Presentation::default());
        world.insert_resource(UiScale(1.0));
        world.insert_resource(PopupPool::default());
        world.insert_resource(crate::world_render::CameraMode::IsometricOrtho);

        let mut schedule = Schedule::default();
        schedule.add_systems(update_world_nameplates_and_popups);
        schedule.run(&mut world);

        // Proves SimWorld::damage_popups is NEVER drained/mutated by the overlay system
        assert_eq!(world.resource::<SimRes>().0.damage_popups.len(), before_len);
        assert_eq!(world.resource::<PopupPool>().observed_len, before_len);
    }
}
