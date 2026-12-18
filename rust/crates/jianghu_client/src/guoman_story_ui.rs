//! M110 — *河洛群侠传2*-Style *水墨国漫* Cutscene + *立绘* Portrait + Multi-Solution Branching
//! RPG Choice UI + Minimalist Top *十二时辰* Compass Strip (`guoman_story_ui.rs`).
//!
//! Renders two cohesive *国漫绘卷* narrative/HUD surfaces driven directly by
//! `GuomanArtStyleLibrary` (`rust/assets/specs/art_style_presets.json`):
//! 1. **Minimalist Top *十二时辰* Compass Strip**: sleek translucent charcoal-ink pill centered
//!    at `top: 8px` (`width: 368px`, strictly clear of top-left HUD weather pill and top-right
//!    minimap/buttons), displaying `◆ 辰时 08:36  |  西 · 北 · 东 · 南` with live *十二时辰*
//!    timekeeping and live cardinal heading rotation driven by `CameraRig.orbit_rad`.
//! 2. ***水墨国漫* Narrative Theatre (`[G]` cycle / `--guoman-story-shot`)**:
//!    - Upper-center widescreen `2:1` *水墨国漫* cutscene plate (`1024x512` -> `620x310` logical
//!      = `~881x441` physical px at 1080p) inside a charcoal-ink frame with champagne-gold hairline
//!      border (`#CAA96E`) and encounter title badge.
//!    - Bottom charcoal-ink dialogue bar (`rgba(15,16,20,0.88)`, champagne-gold top hairline) with
//!      speaker nameplate (`#E8CFA0`), crisp Noto CJK narration, reputation delta badge, and
//!      bottom-right `[F] 继续` prompt.
//!    - Bottom-left painted half-body *立绘* portrait (`512x512` RGBA transparent cutout,
//!      `242x242` logical = `~344x344` physical px at 1080p) rising smoothly above the dialogue bar.
//!    - Right-aligned 4-option branching choice stack with skill tags (`[庖厨][20]`, `[武学][25]`,
//!      `[驭兽][1]`, etc.) and *河洛群侠传2*'s iconic **teal-cyan hover/selection highlight
//!      (`rgba(28,118,128,0.88)` + `#4ED0DA` left accent & border)** in `国漫绘卷` mode (or warm
//!      bronze-gold in `写实古韵` mode).
//! 3. **Deterministic 1080p Offscreen Shot Capture (`GuomanShotCapture`)** powering
//!    `--guoman-story-shot <abs.png>` and `--guoman-world-shot <abs.png>` with full asset-load
//!    synchronization and WebGPU row-alignment unpadding.

use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

use bevy::{
    prelude::*,
    render::{
        gpu_readback::{ReadbackComplete, ReadbackOnce},
        render_resource::{TextureFormat, TextureUsages},
        renderer::RenderDevice,
    },
    text::{FontSize, FontSource},
    window::PrimaryWindow,
};
use jianghu_core::{UiLocale, user_options::ArtStyleOption, validate_persistence_path};
use jianghu_sim::sim::confection::Sale;

use crate::{
    CAMERA_OFFSET, CameraRig, FrameSimDelta, SimRes,
    anatomy_hud::SongAnatomyHudState,
    character_ui::CharacterDrawerState,
    guoman_style::{
        ActiveArtStyle, CompassConfig, GuomanArtStyleLibrary, StoryEncounterSpec, rgba_u8_to_color,
    },
    hud::{
        ActiveUiLocale, GUOMAN_COMPASS_HEIGHT_PX, GUOMAN_COMPASS_TOP_PX, GUOMAN_COMPASS_WIDTH_PX,
        HudBossWrap, set_text_if_changed,
    },
    live_input,
    options_menu::UserOptionsState,
    showcase::ShowcaseDirector,
    textures::ProceduralTextures,
    world_map::WorldMapState,
    world_render::{CinemaScopeState, TimeOfDay},
};

/// Maximum number of choice slots spawned for the branching RPG choice stack.
pub const MAX_STORY_CHOICES: usize = 4;

const COMPASS_Z_INDEX: i32 = 94;
const STORY_OVERLAY_Z_INDEX: i32 = 105;
const SHOT_READY_LIMIT: Duration = Duration::from_secs(180);
const SHOT_READBACK_LIMIT: Duration = Duration::from_secs(30);

/// Preloaded handles for all *水墨国漫* cutscene plates, RGBA *立绘* portraits, and Noto CJK fonts.
#[derive(Resource, Clone)]
pub struct StoryUiAssets {
    pub title_font: Handle<Font>,
    pub ui_font: Handle<Font>,
    pub images: HashMap<String, Handle<Image>>,
}

impl StoryUiAssets {
    pub fn load(asset_server: &AssetServer, library: &GuomanArtStyleLibrary) -> Self {
        let title_font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
        let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
        let mut images = HashMap::new();
        for enc in library.encounters() {
            images
                .entry(enc.cutscene_plate.clone())
                .or_insert_with(|| asset_server.load(enc.cutscene_plate.clone()));
            images
                .entry(enc.portrait_asset.clone())
                .or_insert_with(|| asset_server.load(enc.portrait_asset.clone()));
        }
        Self {
            title_font,
            ui_font,
            images,
        }
    }

    pub fn image(&self, path: &str) -> Option<Handle<Image>> {
        self.images.get(path).cloned()
    }

    pub fn all_loaded(&self, asset_server: &AssetServer) -> bool {
        asset_server.is_loaded_with_dependencies(&self.title_font)
            && asset_server.is_loaded_with_dependencies(&self.ui_font)
            && self
                .images
                .values()
                .all(|h| asset_server.is_loaded_with_dependencies(h))
    }
}

/// Interactive state resource for the *河洛群侠传2* *水墨国漫* Cutscene + Branching Choice modal.
#[derive(Resource, Clone, Debug, Default)]
pub struct StoryOverlayState {
    pub open: bool,
    pub just_toggled: bool,
    pub encounter_idx: usize,
    pub hovered_choice: usize,
    pub resolved_choice: Option<usize>,
    pub total_reputation_gained: i32,
    pub resolved_outcomes: Vec<(String, String, i16)>,
    /// True when forced open by `--guoman-story-shot` deterministic offscreen capture.
    pub force_shot_open: bool,
}

impl StoryOverlayState {
    /// Opens the overlay directly to encounter `idx` (clamped modulo `total`).
    pub fn open_encounter(&mut self, idx: usize, total: usize) {
        if total == 0 {
            return;
        }
        self.open = true;
        self.just_toggled = true;
        self.encounter_idx = idx % total;
        self.hovered_choice = 0;
        self.resolved_choice = None;
    }

    /// Opens the overlay by canonical encounter ID (e.g. `"enc_qinghe_hearth_oath"`).
    pub fn open_by_id(&mut self, library: &GuomanArtStyleLibrary, id: &str) -> bool {
        let total = library.encounters().len();
        if let Some(idx) = library.encounter_index_by_id(id) {
            self.open_encounter(idx, total);
            true
        } else {
            false
        }
    }

    /// Cycles `enc_0 -> enc_1 -> enc_2 -> closed` on `[G]` hotkey press.
    pub fn cycle_next_or_close(&mut self, total: usize) {
        if total == 0 {
            self.open = false;
            return;
        }
        if !self.open {
            self.open_encounter(0, total);
        } else if self.encounter_idx + 1 < total {
            self.encounter_idx += 1;
            self.hovered_choice = 0;
            self.resolved_choice = None;
            self.just_toggled = true;
        } else {
            self.close();
        }
    }

    pub fn close(&mut self) {
        self.open = false;
        self.just_toggled = true;
        self.resolved_choice = None;
    }

    #[inline]
    pub fn is_modal_blocking(&self) -> bool {
        self.open || self.just_toggled
    }

    /// Resolves `choice_idx` against `encounter` deterministically, recording outcome & reputation delta.
    pub fn pick_choice(
        &mut self,
        choice_idx: usize,
        encounter: &StoryEncounterSpec,
    ) -> Option<(String, i16)> {
        let choice = encounter.choices.get(choice_idx)?;
        self.hovered_choice = choice_idx;
        self.resolved_choice = Some(choice_idx);
        self.total_reputation_gained = self
            .total_reputation_gained
            .saturating_add(i32::from(choice.reputation_delta));
        self.resolved_outcomes.push((
            encounter.id.clone(),
            choice.outcome_tag.clone(),
            choice.reputation_delta,
        ));
        Some((choice.outcome_tag.clone(), choice.reputation_delta))
    }
}

/// Pure integer *十二时辰* + 24-hour clock formatter derived from `SimWorld.solar_hour_bps`.
///
/// `solar_hour_bps = 0` corresponds to `05:00` (start of 卯时), matching
/// `jianghu_sim::society::SongSocietyState::shichen_index_from_solar`.
/// Default startup `solar_hour_bps = 1500` formats cleanly as `("辰时", 8, 36)`.
pub fn compute_shichen_clock(solar_hour_bps: u16, compass: &CompassConfig) -> (&str, u8, u8) {
    let clamped = u32::from(solar_hour_bps.min(9_999));
    let total_minutes = (5 * 60 + (clamped * 1_440) / 10_000) % 1_440;
    let hour = (total_minutes / 60) as u8;
    let minute = (total_minutes % 60) as u8;
    // Traditional shichen boundaries: 子时 23:00-01:00 (0), 丑时 01:00-03:00 (1), ..., 辰时 07:00-09:00 (4).
    let shichen_idx = (usize::from(hour) + 1) % 24 / 2;
    let label = compass
        .shichen_labels_zh
        .get(shichen_idx)
        .map(String::as_str)
        .unwrap_or("辰时");
    (label, hour, minute)
}

const SHICHEN_EN: [&str; 12] = [
    "Zi", "Chou", "Yin", "Mao", "Chen", "Si", "Wu", "Wei", "Shen", "You", "Xu", "Hai",
];

/// Rotates the 4 cardinal compass labels smoothly from `CameraRig.orbit_rad`.
///
/// At default `orbit_rad = 0.0` (NW/N-facing isometric camera), returns `["西", "北", "东", "南"]`
/// with index `1` (`北`) as the active facing cardinal — matching `art_style_presets.json`!
pub fn rotated_cardinals(orbit_rad: f32, compass: &CompassConfig, locale: UiLocale) -> [String; 4] {
    let offset = Quat::from_rotation_y(orbit_rad) * CAMERA_OFFSET;
    let fwd = Vec2::new(-offset.x, -offset.z).normalize_or_zero();
    // 0 deg = North (-Z), 90 deg = East (+X), 180 deg = South (+Z), 270 deg = West (-X).
    let heading_deg = fwd.x.atan2(-fwd.y).to_degrees().rem_euclid(360.0);
    let q = (((heading_deg + 45.0) as u32) / 90) % 4;
    let zh = &compass.cardinals_zh;
    // `cardinals_zh` is `["西", "北", "东", "南"]`; map into clockwise N, E, S, W ring:
    let ring_zh: [&str; 4] = [
        zh.get(1).map_or("北", String::as_str),
        zh.get(2).map_or("东", String::as_str),
        zh.get(3).map_or("南", String::as_str),
        zh.first().map_or("西", String::as_str),
    ];
    let ring = match locale {
        UiLocale::En => ["N", "E", "S", "W"],
        UiLocale::Zh | UiLocale::Bilingual => ring_zh,
    };
    let qi = q as usize;
    [
        ring[(qi + 3) % 4].to_owned(),
        ring[qi].to_owned(),
        ring[(qi + 1) % 4].to_owned(),
        ring[(qi + 2) % 4].to_owned(),
    ]
}

/// Formats the sleek single-line top *十二时辰* compass text (`◆ 辰时 08:36  |  西 · 北 · 东 · 南`).
pub fn format_compass_strip_text(
    solar_hour_bps: u16,
    orbit_rad: f32,
    compass: &CompassConfig,
    locale: UiLocale,
) -> (String, [String; 4]) {
    let (shichen_zh, hour, minute) = compute_shichen_clock(solar_hour_bps, compass);
    let shichen_idx = (usize::from(hour) + 1) % 24 / 2;
    let clock_part = match locale {
        UiLocale::En => format!("◆ {} {:02}:{:02}", SHICHEN_EN[shichen_idx], hour, minute),
        UiLocale::Zh | UiLocale::Bilingual => {
            format!("◆ {shichen_zh} {:02}:{:02}", hour, minute)
        }
    };
    let cards = rotated_cardinals(orbit_rad, compass, locale);
    (clock_part, cards)
}

#[derive(Component)]
pub struct GuomanCompassRoot;
#[derive(Component)]
pub struct GuomanCompassClockText;
#[derive(Component)]
pub struct GuomanCompassCardinalText(pub usize);

#[derive(Component)]
pub struct StoryOverlayRoot;
#[derive(Component)]
pub struct StoryCutsceneFrame;
#[derive(Component)]
pub struct StoryEncounterTitleText;
#[derive(Component)]
pub struct StoryEncounterBadgeText;
#[derive(Component)]
pub struct StoryCutsceneImage;
#[derive(Component)]
pub struct StoryPortraitImage;
#[derive(Component)]
pub struct StoryDialogueBar;
#[derive(Component)]
pub struct StorySpeakerText;
#[derive(Component)]
pub struct StoryReputationBadgeText;
#[derive(Component)]
pub struct StoryNarrationText;
#[derive(Component)]
pub struct StoryHintText;
#[derive(Component)]
pub struct StoryContinueCapText;
#[derive(Component)]
pub struct StoryContinueLabelText;
#[derive(Component)]
pub struct StoryChoicesWrap;
#[derive(Component, Clone, Copy)]
pub struct StoryChoiceRow(pub usize);
#[derive(Component, Clone, Copy)]
pub struct StoryChoiceAccent(pub usize);
#[derive(Component, Clone, Copy)]
pub struct StoryChoiceKeycap;
#[derive(Component, Clone, Copy)]
pub struct StoryChoiceLabel(pub usize);

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

fn ink_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.9, 1.3),
        color: Color::srgba(0.0, 0.0, 0.0, 0.94),
    }
}

/// Spawns both the minimalist top *十二时辰* compass strip and the *河洛群侠传2* *水墨国漫*
/// cutscene + *立绘* + branching choice modal overlay.
pub fn spawn_guoman_story_and_compass_ui(
    commands: &mut Commands,
    asset_server: &AssetServer,
    library: &GuomanArtStyleLibrary,
    initial_story: StoryOverlayState,
) {
    let assets = StoryUiAssets::load(asset_server, library);
    let theme = &library.guoman().ui_theme;
    let shadow = ink_shadow();

    let gold_accent = rgba_u8_to_color(theme.gold_accent_rgba);
    let text_primary = rgba_u8_to_color(theme.text_primary_rgba);
    let text_speaker = rgba_u8_to_color(theme.text_speaker_rgba);
    let compass_accent = rgba_u8_to_color(theme.compass_accent_rgba);
    let dialogue_bg = Color::srgba(
        f32::from(theme.dialogue_bg_rgba[0]) / 255.0,
        f32::from(theme.dialogue_bg_rgba[1]) / 255.0,
        f32::from(theme.dialogue_bg_rgba[2]) / 255.0,
        (f32::from(theme.dialogue_bg_rgba[3]) / 255.0).max(0.88),
    );
    let compass_bg = Color::srgba(
        f32::from(theme.compass_bg_top_rgba[0]) / 255.0,
        f32::from(theme.compass_bg_top_rgba[1]) / 255.0,
        f32::from(theme.compass_bg_top_rgba[2]) / 255.0,
        0.74,
    );

    // 1. Minimalist Top *十二时辰* Compass Strip (`top: 8px`, `width: 368px`, strictly clear of corners)
    commands
        .spawn((
            GuomanCompassRoot,
            GlobalZIndex(COMPASS_Z_INDEX),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(GUOMAN_COMPASS_TOP_PX),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-0.5 * GUOMAN_COMPASS_WIDTH_PX)),
                width: Val::Px(GUOMAN_COMPASS_WIDTH_PX),
                height: Val::Px(GUOMAN_COMPASS_HEIGHT_PX),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(17.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(compass_bg),
            BorderColor::all(Color::srgba(0.79, 0.66, 0.43, 0.48)),
        ))
        .with_children(|pill| {
            pill.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    GuomanCompassClockText,
                    Text::new("◆ 辰时 08:36"),
                    font_px(&assets.title_font, 13.0),
                    TextColor(text_speaker),
                    shadow,
                ));
                row.spawn((
                    Text::new("|"),
                    font_px(&assets.ui_font, 12.0),
                    TextColor(Color::srgba(0.79, 0.66, 0.43, 0.62)),
                    shadow,
                ));
                row.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|cards| {
                    let initial_cards = ["西", "北", "东", "南"];
                    for (idx, glyph) in initial_cards.iter().enumerate() {
                        if idx > 0 {
                            cards.spawn((
                                Text::new("·"),
                                font_px(&assets.ui_font, 11.5),
                                TextColor(Color::srgba(0.82, 0.78, 0.70, 0.55)),
                                shadow,
                            ));
                        }
                        let is_facing = idx == 1;
                        cards.spawn((
                            GuomanCompassCardinalText(idx),
                            Text::new(*glyph),
                            font_px(&assets.title_font, if is_facing { 14.0 } else { 12.2 }),
                            TextColor(if is_facing {
                                text_speaker
                            } else {
                                compass_accent
                            }),
                            shadow,
                        ));
                    }
                });
            });
            // Subtle bottom center facing chevron (`▲`) echoing ref `_95`
            pill.spawn((
                Text::new("▲"),
                font_px(&assets.ui_font, 7.0),
                TextColor(gold_accent),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(-1.0),
                    left: Val::Percent(62.0),
                    ..default()
                },
            ));
        });

    // 2. *河洛群侠传2*-Style *水墨国漫* Cutscene + *立绘* Portrait + Teal-Cyan Choice Overlay
    let init_enc = library.encounters().first();
    let init_cutscene = init_enc
        .and_then(|e| assets.image(&e.cutscene_plate))
        .unwrap_or_default();
    let init_portrait = init_enc
        .and_then(|e| assets.image(&e.portrait_asset))
        .unwrap_or_default();

    commands
        .spawn((
            StoryOverlayRoot,
            GlobalZIndex(STORY_OVERLAY_Z_INDEX),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: if initial_story.open {
                    Display::Flex
                } else {
                    Display::None
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.032, 0.044, 0.36)),
        ))
        .with_children(|root| {
            // 2A. Upper-Center Widescreen *水墨国漫* Cutscene Frame (`620x310` logical = `~881x441` px at 1080p)
            root.spawn((
                StoryCutsceneFrame,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(14.0),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-317.0)),
                    width: Val::Px(634.0),
                    padding: UiRect::all(Val::Px(6.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.042, 0.046, 0.058, 0.92)),
                BorderColor::all(gold_accent),
            ))
            .with_children(|frame| {
                // Encounter title header strip inside the frame
                frame
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            StoryEncounterTitleText,
                            Text::new(init_enc.map_or("", |e| e.title_zh.as_str())),
                            font_px(&assets.title_font, 14.2),
                            TextColor(text_speaker),
                            shadow,
                        ));
                        hdr.spawn((
                            StoryEncounterBadgeText,
                            Text::new("国漫绘卷 · 卷 1/3 · [G] 换卷"),
                            font_px(&assets.ui_font, 10.6),
                            TextColor(Color::srgba(0.76, 0.88, 0.86, 0.92)),
                            shadow,
                        ));
                    });
                // 2:1 widescreen *水墨国漫* hand-painted plate (`1024x512` aspect)
                frame.spawn((
                    StoryCutsceneImage,
                    ImageNode::new(init_cutscene),
                    Node {
                        width: Val::Px(620.0),
                        height: Val::Px(310.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(0.79, 0.66, 0.43, 0.42)),
                ));
            });

            // 2B. Right-Aligned Multi-Solution Branching RPG Choice Stack (`4` slots)
            root.spawn((
                StoryChoicesWrap,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(48.0),
                    bottom: Val::Px(180.0),
                    width: Val::Px(512.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|stack| {
                for idx in 0..MAX_STORY_CHOICES {
                    stack
                        .spawn((
                            StoryChoiceRow(idx),
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(35.0),
                                padding: UiRect {
                                    left: Val::Px(0.0),
                                    right: Val::Px(12.0),
                                    top: Val::Px(6.0),
                                    bottom: Val::Px(6.0),
                                },
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                border: UiRect::all(Val::Px(1.2)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(rgba_u8_to_color(theme.choice_idle_rgba)),
                            BorderColor::all(Color::srgba(0.79, 0.66, 0.43, 0.30)),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                StoryChoiceAccent(idx),
                                Node {
                                    width: Val::Px(4.0),
                                    height: Val::Px(22.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.79, 0.66, 0.43, 0.42)),
                            ));
                            row.spawn((
                                StoryChoiceKeycap,
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(2.5)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.08, 0.11, 0.14, 0.85)),
                                BorderColor::all(Color::srgba(0.84, 0.78, 0.66, 0.55)),
                            ))
                            .with_children(|cap| {
                                cap.spawn((
                                    Text::new(format!("{}", idx + 1)),
                                    font_px(&assets.ui_font, 11.2),
                                    TextColor(text_primary),
                                    shadow,
                                ));
                            });
                            row.spawn((
                                StoryChoiceLabel(idx),
                                Text::new(""),
                                font_px(&assets.ui_font, 12.6),
                                TextColor(text_primary),
                                shadow,
                            ));
                        });
                }
            });

            // 2C. Bottom Charcoal-Ink Dialogue Bar (with champagne-gold top hairline)
            root.spawn((
                StoryDialogueBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(44.0),
                    right: Val::Px(44.0),
                    bottom: Val::Px(22.0),
                    min_height: Val::Px(140.0),
                    padding: UiRect {
                        left: Val::Px(258.0),
                        right: Val::Px(26.0),
                        top: Val::Px(14.0),
                        bottom: Val::Px(12.0),
                    },
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(8.0),
                    border: UiRect {
                        top: Val::Px(2.0),
                        left: Val::Px(1.0),
                        right: Val::Px(1.0),
                        bottom: Val::Px(1.0),
                    },
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(dialogue_bg),
                BorderColor {
                    top: gold_accent,
                    left: Color::srgba(0.79, 0.66, 0.43, 0.28),
                    right: Color::srgba(0.79, 0.66, 0.43, 0.28),
                    bottom: Color::srgba(0.79, 0.66, 0.43, 0.28),
                },
            ))
            .with_children(|bar| {
                // Speaker nameplate + optional reputation outcome badge
                bar.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|top_row| {
                    top_row.spawn((
                        StorySpeakerText,
                        Text::new(init_enc.map_or("旁白", |e| e.speaker_name_zh.as_str())),
                        font_px(&assets.title_font, 18.0),
                        TextColor(text_speaker),
                        shadow,
                    ));
                    top_row.spawn((
                        StoryReputationBadgeText,
                        Text::new(""),
                        font_px(&assets.ui_font, 12.2),
                        TextColor(Color::srgb(0.36, 0.90, 0.86)),
                        shadow,
                    ));
                });

                // Crisp Chinese narration / outcome text
                bar.spawn((
                    StoryNarrationText,
                    Text::new(init_enc.map_or("", |e| e.prompt_zh.as_str())),
                    font_px(&assets.title_font, 14.5),
                    TextColor(text_primary),
                    shadow,
                ));

                // Bottom-right controls & `[F] 继续` badge
                bar.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|foot| {
                    foot.spawn((
                        StoryHintText,
                        Text::new("[1-4] 择策 · [↑/↓] 移选 · [G] 换卷 · [Esc] 收卷"),
                        font_px(&assets.ui_font, 10.6),
                        TextColor(Color::srgba(0.76, 0.80, 0.82, 0.82)),
                        shadow,
                    ));
                    foot.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|cont| {
                        cont.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(7.0), Val::Px(1.5)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.08, 0.10, 0.13, 0.88)),
                            BorderColor::all(Color::srgba(0.86, 0.84, 0.78, 0.88)),
                        ))
                        .with_children(|k| {
                            k.spawn((
                                StoryContinueCapText,
                                Text::new(&theme.continue_key_cap),
                                font_px(&assets.ui_font, 11.4),
                                TextColor(text_primary),
                                shadow,
                            ));
                        });
                        cont.spawn((
                            StoryContinueLabelText,
                            Text::new(&theme.continue_key_label_zh),
                            font_px(&assets.ui_font, 12.2),
                            TextColor(text_primary),
                            shadow,
                        ));
                    });
                });
            });

            // 2D. Bottom-Left Painted Half-Body *立绘* Portrait (`242x242` logical = `~344x344` px at 1080p)
            // Spawned AFTER the dialogue bar so transparent RGBA cutout smoothly overlaps the gold hairline!
            root.spawn((
                StoryPortraitImage,
                ImageNode::new(init_portrait),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(34.0),
                    bottom: Val::Px(22.0),
                    width: Val::Px(242.0),
                    height: Val::Px(242.0),
                    ..default()
                },
            ));
        });

    commands.insert_resource(assets);
    commands.insert_resource(initial_story);
}

/// Handles `[G]` cutscene toggle/cycle, `[1]`-`[4]`, `Up`/`Down`, `Enter`/`F`, `Esc`, mouse
/// hover/click on choices, and strict modal exclusivity against `[O]` Options / `[M]` Map / `[C]` Drawer.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_story_overlay_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    library: Res<GuomanArtStyleLibrary>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    options_state: Res<UserOptionsState>,
    mut story: ResMut<StoryOverlayState>,
    mut sim_res: ResMut<SimRes>,
    choice_q: Query<(&ComputedNode, &UiGlobalTransform, &StoryChoiceRow)>,
) {
    story.just_toggled = false;
    if story.force_shot_open {
        return;
    }

    // Strict modal exclusivity: never overlap [O] Options Drawer, [M] World Map, or [C] Drawer!
    if drawer.open || world_map.open || options_state.open {
        if story.open {
            story.close();
        }
        return;
    }

    let Ok(win) = window_q.single() else {
        return;
    };
    if !win.focused {
        return;
    }

    let total_encounters = library.encounters().len();
    let plain = live_input::unmodified(&keys);

    // `[G]` cycles enc_qinghe_hearth_oath -> enc_jianmen_crypt_boulder -> enc_yuelu_stele_bell -> closed
    if plain && keys.just_pressed(KeyCode::KeyG) {
        story.cycle_next_or_close(total_encounters);
        return;
    }

    if !story.open {
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        story.close();
        return;
    }

    let Some(enc) = library.encounters().get(story.encounter_idx) else {
        story.close();
        return;
    };
    let num_choices = enc.choices.len().min(MAX_STORY_CHOICES);
    if num_choices == 0 {
        story.close();
        return;
    }

    // If an outcome is already displayed, `[F]`, `[Enter]`, or Left Click closes cleanly.
    if story.resolved_choice.is_some() {
        if keys.just_pressed(KeyCode::KeyF)
            || keys.just_pressed(KeyCode::Enter)
            || mouse.just_pressed(MouseButton::Left)
        {
            story.close();
        }
        return;
    }

    // Keyboard navigation (`Up`/`Down`, `W`/`S`)
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        story.hovered_choice = (story.hovered_choice + num_choices - 1) % num_choices;
    } else if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
        story.hovered_choice = (story.hovered_choice + 1) % num_choices;
    }

    // Direct `[1]`-`[4]` selection
    let direct_pick = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ]
    .iter()
    .enumerate()
    .find_map(|(i, &code)| (i < num_choices && keys.just_pressed(code)).then_some(i));

    let mut chosen = direct_pick;
    if chosen.is_none() && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::KeyF)) {
        chosen = Some(story.hovered_choice.min(num_choices - 1));
    }

    // Mouse hover & click on choice rows
    if let Some(cursor) = win.cursor_position() {
        let phys_cursor = cursor * win.scale_factor();
        for (node, tf, row) in &choice_q {
            if row.0 < num_choices && node.contains_point(*tf, phys_cursor) {
                story.hovered_choice = row.0;
                if mouse.just_pressed(MouseButton::Left) {
                    chosen = Some(row.0);
                }
                break;
            }
        }
    }

    if let Some(idx) = chosen
        && let Some((outcome_tag, rep_delta)) = story.pick_choice(idx, enc)
    {
        let log_line = if rep_delta > 0 {
            format!(
                "【{}】{} (+{} 声望)",
                enc.title_zh, enc.choices[idx].result_narration_zh, rep_delta
            )
        } else {
            format!(
                "【{}】{}",
                enc.title_zh, enc.choices[idx].result_narration_zh
            )
        };
        sim_res.0.push_log(log_line, [0.32, 0.88, 0.84]);
        let _ = outcome_tag;
    }
}

/// Updates the minimalist top *十二时辰* compass strip visibility, clock, and rotated cardinals.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_guoman_compass_strip(
    active_style: Res<ActiveArtStyle>,
    library: Res<GuomanArtStyleLibrary>,
    sim_res: Res<SimRes>,
    rig: Res<CameraRig>,
    locale: Res<ActiveUiLocale>,
    options_state: Res<UserOptionsState>,
    world_map: Res<WorldMapState>,
    drawer: Res<CharacterDrawerState>,
    story: Res<StoryOverlayState>,
    cinema: Res<CinemaScopeState>,
    anatomy_hud: Res<SongAnatomyHudState>,
    director: Option<Res<ShowcaseDirector>>,
    boss_q: Query<&Visibility, With<HudBossWrap>>,
    mut root_q: Query<(&mut Node, &mut BackgroundColor), With<GuomanCompassRoot>>,
    mut clock_q: Query<
        &mut Text,
        (
            With<GuomanCompassClockText>,
            Without<GuomanCompassCardinalText>,
        ),
    >,
    mut card_q: Query<(&GuomanCompassCardinalText, &mut Text), Without<GuomanCompassClockText>>,
) {
    let boss_visible = boss_q
        .single()
        .is_ok_and(|v| !matches!(*v, Visibility::Hidden));
    let show = active_style.style == ArtStyleOption::GuomanHuijuan
        && !options_state.open
        && !world_map.open
        && !drawer.open
        && !story.open
        && !cinema.hud_clean
        && !anatomy_hud.open
        && sim_res.0.counter.phase == Sale::Ready
        && director.is_none()
        && !boss_visible;

    if let Ok((mut node, mut bg)) = root_q.single_mut() {
        let want = if show { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
        let preset_bg = library
            .preset(active_style.style)
            .ui_theme
            .compass_bg_top_rgba;
        bg.0 = Color::srgba(
            f32::from(preset_bg[0]) / 255.0,
            f32::from(preset_bg[1]) / 255.0,
            f32::from(preset_bg[2]) / 255.0,
            0.74,
        );
    }
    if !show {
        return;
    }

    let (clock_line, cardinals) = format_compass_strip_text(
        sim_res.0.solar_hour_bps,
        rig.orbit_rad,
        library.compass(),
        locale.0,
    );
    if let Ok(mut clock_txt) = clock_q.single_mut() {
        set_text_if_changed(&mut clock_txt, &clock_line);
    }
    for (slot, mut txt) in &mut card_q {
        if let Some(label) = cardinals.get(slot.0) {
            set_text_if_changed(&mut txt, label);
        }
    }
}

/// Refreshes the *河洛群侠传2* *水墨国漫* cutscene plate, RGBA *立绘* portrait, dialogue text,
/// and teal-cyan / bronze-gold highlighted branching choices every frame while visible.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_story_overlay_ui(
    story: Res<StoryOverlayState>,
    active_style: Res<ActiveArtStyle>,
    library: Res<GuomanArtStyleLibrary>,
    assets: Res<StoryUiAssets>,
    locale: Res<ActiveUiLocale>,
    mut root_q: Query<
        &mut Node,
        (
            With<StoryOverlayRoot>,
            Without<StoryChoicesWrap>,
            Without<StoryChoiceRow>,
        ),
    >,
    mut frame_q: Query<
        &mut BorderColor,
        (
            With<StoryCutsceneFrame>,
            Without<StoryDialogueBar>,
            Without<StoryChoiceRow>,
        ),
    >,
    mut cutscene_img_q: Query<
        &mut ImageNode,
        (With<StoryCutsceneImage>, Without<StoryPortraitImage>),
    >,
    mut portrait_img_q: Query<
        &mut ImageNode,
        (With<StoryPortraitImage>, Without<StoryCutsceneImage>),
    >,
    mut dialogue_bar_q: Query<
        (&mut BackgroundColor, &mut BorderColor),
        (
            With<StoryDialogueBar>,
            Without<StoryCutsceneFrame>,
            Without<StoryChoiceRow>,
            Without<StoryChoiceAccent>,
        ),
    >,
    mut choices_wrap_q: Query<
        &mut Node,
        (
            With<StoryChoicesWrap>,
            Without<StoryOverlayRoot>,
            Without<StoryChoiceRow>,
        ),
    >,
    mut choice_row_q: Query<
        (
            &StoryChoiceRow,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            Without<StoryOverlayRoot>,
            Without<StoryChoicesWrap>,
            Without<StoryDialogueBar>,
            Without<StoryCutsceneFrame>,
            Without<StoryChoiceAccent>,
        ),
    >,
    mut choice_accent_q: Query<
        (&StoryChoiceAccent, &mut BackgroundColor),
        (Without<StoryDialogueBar>, Without<StoryChoiceRow>),
    >,
    mut choice_label_q: Query<
        (&StoryChoiceLabel, &mut Text, &mut TextColor),
        (
            Without<StoryEncounterTitleText>,
            Without<StoryEncounterBadgeText>,
            Without<StorySpeakerText>,
            Without<StoryReputationBadgeText>,
            Without<StoryNarrationText>,
            Without<StoryHintText>,
            Without<StoryContinueCapText>,
            Without<StoryContinueLabelText>,
        ),
    >,
    mut text_q: Query<
        (
            &mut Text,
            &mut TextColor,
            Option<&StoryEncounterTitleText>,
            Option<&StoryEncounterBadgeText>,
            Option<&StorySpeakerText>,
            Option<&StoryReputationBadgeText>,
            Option<&StoryNarrationText>,
            Option<&StoryHintText>,
            Option<&StoryContinueCapText>,
            Option<&StoryContinueLabelText>,
        ),
        Without<StoryChoiceLabel>,
    >,
) {
    let show = story.open;
    if let Ok(mut root) = root_q.single_mut() {
        let want = if show { Display::Flex } else { Display::None };
        if root.display != want {
            root.display = want;
        }
    }
    if !show {
        return;
    }

    let Some(enc) = library.encounters().get(story.encounter_idx) else {
        return;
    };
    let preset = library.preset(active_style.style);
    let theme = &preset.ui_theme;

    let gold_accent = rgba_u8_to_color(theme.gold_accent_rgba);
    let text_primary = rgba_u8_to_color(theme.text_primary_rgba);
    let text_speaker = rgba_u8_to_color(theme.text_speaker_rgba);
    let choice_idle_bg = rgba_u8_to_color(theme.choice_idle_rgba);
    let choice_hi_bg = rgba_u8_to_color(theme.choice_highlight_rgba);
    let choice_hi_edge = rgba_u8_to_color(theme.choice_highlight_edge_rgba);
    let dialogue_bg = Color::srgba(
        f32::from(theme.dialogue_bg_rgba[0]) / 255.0,
        f32::from(theme.dialogue_bg_rgba[1]) / 255.0,
        f32::from(theme.dialogue_bg_rgba[2]) / 255.0,
        (f32::from(theme.dialogue_bg_rgba[3]) / 255.0).max(0.88),
    );

    if let Ok(mut border) = frame_q.single_mut() {
        *border = BorderColor::all(gold_accent);
    }
    if let Ok((mut bg, mut border)) = dialogue_bar_q.single_mut() {
        bg.0 = dialogue_bg;
        border.top = gold_accent;
    }

    if let Some(handle) = assets.image(&enc.cutscene_plate)
        && let Ok(mut img) = cutscene_img_q.single_mut()
        && img.image != handle
    {
        img.image = handle;
    }
    if let Some(handle) = assets.image(&enc.portrait_asset)
        && let Ok(mut img) = portrait_img_q.single_mut()
        && img.image != handle
    {
        img.image = handle;
    }

    let resolved = story.resolved_choice.and_then(|idx| enc.choices.get(idx));

    // Show choice stack while choosing; hide cleanly once outcome narration is shown
    if let Ok(mut wrap) = choices_wrap_q.single_mut() {
        let want = if resolved.is_none() {
            Display::Flex
        } else {
            Display::None
        };
        if wrap.display != want {
            wrap.display = want;
        }
    }

    let num_choices = enc.choices.len().min(MAX_STORY_CHOICES);
    let focused_idx = story.hovered_choice.min(num_choices.saturating_sub(1));

    for (row, mut node, mut bg, mut border) in &mut choice_row_q {
        let visible = row.0 < num_choices;
        let want = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
        if !visible {
            continue;
        }
        let selected = row.0 == focused_idx;
        if selected {
            bg.0 = choice_hi_bg;
            *border = BorderColor::all(choice_hi_edge);
        } else {
            bg.0 = choice_idle_bg;
            *border = BorderColor::all(Color::srgba(0.79, 0.66, 0.43, 0.28));
        }
    }
    for (acc, mut bg) in &mut choice_accent_q {
        let selected = acc.0 == focused_idx;
        bg.0 = if selected {
            choice_hi_edge
        } else {
            Color::srgba(0.79, 0.66, 0.43, 0.36)
        };
    }
    for (lbl, mut txt, mut col) in &mut choice_label_q {
        if let Some(choice) = enc.choices.get(lbl.0) {
            set_text_if_changed(&mut txt, &choice.label_zh);
            col.0 = if lbl.0 == focused_idx {
                Color::WHITE
            } else {
                text_primary
            };
        }
    }

    let total = library.encounters().len();
    let badge_line = match locale.0 {
        UiLocale::En => format!(
            "{} · Scroll {}/{} · [G] Next",
            preset.display_name_en,
            story.encounter_idx + 1,
            total
        ),
        UiLocale::Bilingual => format!(
            "{} / {} · 卷 {}/{} · [G] 换卷",
            preset.display_name_zh,
            preset.display_name_en,
            story.encounter_idx + 1,
            total
        ),
        UiLocale::Zh => format!(
            "{} · 卷 {}/{} · [G] 换卷",
            preset.display_name_zh,
            story.encounter_idx + 1,
            total
        ),
    };
    let speaker_str = resolved.map_or(enc.speaker_name_zh.as_str(), |c| {
        c.result_speaker_zh.as_str()
    });
    let narration_str = resolved.map_or(enc.prompt_zh.as_str(), |c| c.result_narration_zh.as_str());
    let rep_badge = match resolved {
        Some(c) if c.reputation_delta > 0 => match locale.0 {
            UiLocale::En => format!("+{} Rep", c.reputation_delta),
            UiLocale::Bilingual => format!("+{} 声望 · Rep", c.reputation_delta),
            UiLocale::Zh => format!("+{} 声望", c.reputation_delta),
        },
        Some(_) => match locale.0 {
            UiLocale::En => "Outcome Recorded".to_owned(),
            UiLocale::Bilingual => "江湖已记 · Recorded".to_owned(),
            UiLocale::Zh => "江湖已记".to_owned(),
        },
        None => String::new(),
    };
    let hint_line = if resolved.is_some() {
        match locale.0 {
            UiLocale::En => "[F] / [Enter] / [Esc] Close  ·  [G] Next Scroll",
            UiLocale::Bilingual => "[F] 继续收卷 · [G] 换卷 · Close",
            UiLocale::Zh => "按 [F] 或 [Esc] 收卷 · [G] 切换下一绘卷",
        }
    } else {
        match locale.0 {
            UiLocale::En => "[1-4] Choose  ·  [Up/Down] Select  ·  [G] Next Scroll  ·  [Esc] Close",
            UiLocale::Bilingual => "[1-4] 择策 · [↑/↓] 移选 · [G] 换卷 · [Esc] 收卷",
            UiLocale::Zh => "[1-4] 择策 · [↑/↓] 移选 · [F] 确认 · [G] 换卷 · [Esc] 收卷",
        }
    };
    let continue_label = match locale.0 {
        UiLocale::En => "Continue",
        UiLocale::Bilingual => "继续 · Continue",
        UiLocale::Zh => theme.continue_key_label_zh.as_str(),
    };

    for (
        mut txt,
        mut col,
        is_title,
        is_badge,
        is_speaker,
        is_rep,
        is_narr,
        is_hint,
        is_cap,
        is_cont,
    ) in &mut text_q
    {
        if is_title.is_some() {
            set_text_if_changed(&mut txt, &enc.title_zh);
            col.0 = text_speaker;
        } else if is_badge.is_some() {
            set_text_if_changed(&mut txt, &badge_line);
        } else if is_speaker.is_some() {
            set_text_if_changed(&mut txt, speaker_str);
            col.0 = text_speaker;
        } else if is_rep.is_some() {
            set_text_if_changed(&mut txt, &rep_badge);
        } else if is_narr.is_some() {
            set_text_if_changed(&mut txt, narration_str);
            col.0 = text_primary;
        } else if is_hint.is_some() {
            set_text_if_changed(&mut txt, hint_line);
        } else if is_cap.is_some() {
            set_text_if_changed(&mut txt, &theme.continue_key_cap);
        } else if is_cont.is_some() {
            set_text_if_changed(&mut txt, continue_label);
        }
    }
}

/// Deterministic offscreen single-frame PNG capture powering `--guoman-story-shot` &
/// `--guoman-world-shot` (strictly E:-local paths, zero `C:`/`D:` writes).
#[derive(Resource)]
pub struct GuomanShotCapture {
    pub target: Handle<Image>,
    pub output_png: PathBuf,
    pub width: u32,
    pub height: u32,
    pub warmup_frames: u32,
    pub probes: u32,
    pub in_flight: Option<Instant>,
    pub started_at: Instant,
    pub finished: bool,
    pub story_mode: bool,
}

impl GuomanShotCapture {
    pub fn start(
        images: &mut Assets<Image>,
        output_png: PathBuf,
        width: u32,
        height: u32,
        story_mode: bool,
    ) -> Result<Self, String> {
        validate_persistence_path(&output_png)?;
        let width = (width.clamp(640, 3840) / 2) * 2;
        let height = (height.clamp(360, 2160) / 2) * 2;
        if let Some(parent) = output_png.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| {
                format!("failed creating output dir `{}`: {err}", parent.display())
            })?;
        }
        let mut img = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        Ok(Self {
            target: images.add(img),
            output_png,
            width,
            height,
            warmup_frames: 40,
            probes: 0,
            in_flight: None,
            started_at: Instant::now(),
            finished: false,
            story_mode,
        })
    }
}

fn unpad_shot_rgba(data: &mut Vec<u8>, width: u32, height: u32) -> Result<(), String> {
    let row = width as usize * 4;
    let rows = height as usize;
    let pitch = RenderDevice::align_copy_bytes_per_row(row);
    if data.len() == row * rows {
        return Ok(());
    }
    if data.len() != pitch * rows {
        return Err(format!(
            "unexpected readback size {} (expected {} or {})",
            data.len(),
            row * rows,
            pitch * rows
        ));
    }
    for y in 1..rows {
        let src = y * pitch;
        data.copy_within(src..src + row, y * row);
    }
    data.truncate(row * rows);
    Ok(())
}

fn shot_frame_has_detail(data: &[u8], w: u32, h: u32) -> bool {
    let mut bins = [0u8; 4096];
    let mut quarters = [0usize; 4];
    let mut colors = 0usize;
    let mut peak = 0u8;
    for y in 0..11 {
        for x in 0..17 {
            let px = (10 + x * 5) * w as usize / 100;
            let py = (24 + y * 5) * h as usize / 100;
            let i = (py * w as usize + px) * 4;
            if i + 3 >= data.len() {
                continue;
            }
            let key = (usize::from(data[i] >> 4) << 8)
                | (usize::from(data[i + 1] >> 4) << 4)
                | usize::from(data[i + 2] >> 4);
            if bins[key] == 0 {
                colors += 1;
            }
            bins[key] = bins[key].saturating_add(1);
            peak = peak.max(bins[key]);
            let q = 2 * usize::from(y >= 6) + usize::from(x >= 8);
            if bins[key] <= 4 {
                quarters[q] += 1;
            }
        }
    }
    let variation = 187usize.saturating_sub(usize::from(peak));
    let active_q = quarters.into_iter().filter(|&n| n >= 4).count();
    colors >= 22 && variation >= 40 && active_q >= 3
}

/// Deterministic Qinghe framing step for `--guoman-story-shot` / `--guoman-world-shot`.
pub fn step_guoman_shot_offscreen(
    mut sim_res: ResMut<SimRes>,
    mut rig: ResMut<CameraRig>,
    mut tod: ResMut<TimeOfDay>,
    mut active_style: ResMut<ActiveArtStyle>,
    mut dt_step: ResMut<FrameSimDelta>,
    shot: Option<Res<GuomanShotCapture>>,
) {
    let Some(shot) = shot else {
        return;
    };
    if shot.finished || shot.in_flight.is_some() {
        dt_step.seconds = 0.0;
        return;
    }
    active_style.snap_next = true;
    // Crisp golden-morning Qinghe solar angle matching `辰时 08:36` (`solar_hour_bps = 1500`)
    tod.phase = 0.08;
    tod.target_phase = 0.08;
    sim_res.0.solar_hour_bps = 1_500;
    rig.target_zoom = 1.04;
    rig.zoom = 1.04;
    rig.target_orbit_rad = 0.0;
    rig.orbit_rad = 0.0;
    if shot.warmup_frames == 40 {
        rig.snap_camera = true;
    }
    if sim_res.0.tick < 12 {
        sim_res.0.step(jianghu_sim::PlayerIntent::default());
        dt_step.seconds = 1.0 / 60.0;
    } else {
        dt_step.seconds = 0.0;
    }
}

/// Triggers GPU readback once all 3D + Guoman 2D narrative assets & fonts are fully loaded.
pub fn request_guoman_shot_frame(
    mut commands: Commands,
    shot: Option<ResMut<GuomanShotCapture>>,
    textures: Res<ProceduralTextures>,
    story_assets: Res<StoryUiAssets>,
    asset_server: Res<AssetServer>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut shot) = shot else {
        return;
    };
    if shot.finished {
        return;
    }
    let elapsed = shot.started_at.elapsed();
    if elapsed >= SHOT_READY_LIMIT {
        shot.finished = true;
        eprintln!("[guoman_shot] timed out waiting for scene/assets ready");
        exit.write(AppExit::error());
        return;
    }
    if let Some(sent) = shot.in_flight {
        if sent.elapsed() >= SHOT_READBACK_LIMIT {
            shot.finished = true;
            eprintln!("[guoman_shot] GPU readback timed out");
            exit.write(AppExit::error());
        }
        return;
    }
    if !textures.all_critical_loaded(&asset_server) || !story_assets.all_loaded(&asset_server) {
        return;
    }
    if shot.warmup_frames > 0 || elapsed < Duration::from_millis(1200) {
        shot.warmup_frames = shot.warmup_frames.saturating_sub(1);
        return;
    }
    shot.in_flight = Some(Instant::now());
    commands
        .spawn(ReadbackOnce::texture(shot.target.clone()))
        .observe(on_guoman_shot_readback);
}

fn on_guoman_shot_readback(
    mut event: On<ReadbackComplete>,
    mut shot: ResMut<GuomanShotCapture>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    commands.entity(event.entity).try_despawn();
    if shot.finished {
        return;
    }
    shot.in_flight = None;
    shot.probes += 1;
    let mut data = std::mem::take(&mut event.data);
    if let Err(err) = unpad_shot_rgba(&mut data, shot.width, shot.height) {
        shot.finished = true;
        eprintln!("[guoman_shot] unpad error: {err}");
        exit.write(AppExit::error());
        return;
    }
    if !shot_frame_has_detail(&data, shot.width, shot.height) && shot.probes < 16 {
        return;
    }
    if let Err(err) = image::save_buffer_with_format(
        &shot.output_png,
        &data,
        shot.width,
        shot.height,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    ) {
        shot.finished = true;
        eprintln!(
            "[guoman_shot] failed writing `{}`: {err}",
            shot.output_png.display()
        );
        exit.write(AppExit::error());
        return;
    }
    shot.finished = true;
    println!(
        "[guoman_shot] saved {}x{} PNG (mode={}, probes={}, {:.2}s) -> {}",
        shot.width,
        shot.height,
        if shot.story_mode { "story" } else { "world" },
        shot.probes,
        shot.started_at.elapsed().as_secs_f64(),
        shot.output_png.display()
    );
    exit.write(AppExit::Success);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shichen_clock_and_compass_heading_rotate_deterministically() {
        let lib = GuomanArtStyleLibrary::default();
        let compass = lib.compass();

        // Default startup solar_hour_bps = 1500 -> 08:36 = 辰时
        let (label, hh, mm) = compute_shichen_clock(1_500, compass);
        assert_eq!(label, "辰时");
        assert_eq!((hh, mm), (8, 36));

        // 0 -> 05:00 = 卯时; 5000 -> 17:00 = 酉时; 7500 -> 23:00 = 子时
        assert_eq!(compute_shichen_clock(0, compass), ("卯时", 5, 0));
        assert_eq!(compute_shichen_clock(5_000, compass), ("酉时", 17, 0));
        assert_eq!(compute_shichen_clock(7_500, compass), ("子时", 23, 0));

        // At default orbit_rad = 0.0 -> `西 · 北 · 东 · 南` matching art_style_presets.json
        let (clock, cards0) = format_compass_strip_text(1_500, 0.0, compass, UiLocale::Zh);
        assert_eq!(clock, "◆ 辰时 08:36");
        assert_eq!(cards0, ["西", "北", "东", "南"]);

        // Rotating camera orbit by 90 degrees measurably rotates the cardinal strip!
        let (_, cards90) =
            format_compass_strip_text(1_500, std::f32::consts::FRAC_PI_2, compass, UiLocale::Zh);
        assert_ne!(cards0, cards90);

        // English locale switches cardinals cleanly with zero em-dash tofu
        let (clock_en, cards_en) = format_compass_strip_text(1_500, 0.0, compass, UiLocale::En);
        assert_eq!(clock_en, "◆ Chen 08:36");
        assert_eq!(cards_en, ["W", "N", "E", "S"]);
        assert!(!clock_en.contains('—'));
    }

    #[test]
    fn story_overlay_cycles_all_three_encounters_and_resolves_choices() {
        let lib = GuomanArtStyleLibrary::default();
        let total = lib.encounters().len();
        assert_eq!(total, 3);

        let mut state = StoryOverlayState::default();
        assert!(!state.open);

        // [G] cycle: closed -> 0 -> 1 -> 2 -> closed
        state.cycle_next_or_close(total);
        assert!(state.open);
        assert_eq!(state.encounter_idx, 0);
        assert_eq!(
            lib.encounters()[state.encounter_idx].id,
            "enc_qinghe_hearth_oath"
        );

        state.cycle_next_or_close(total);
        assert!(state.open);
        assert_eq!(state.encounter_idx, 1);
        assert_eq!(
            lib.encounters()[state.encounter_idx].id,
            "enc_jianmen_crypt_boulder"
        );

        // Pick choice 2 ([驭兽][1] giant bear smashing boulder -> +40 声望)
        let enc1 = &lib.encounters()[1];
        let picked = state.pick_choice(2, enc1).expect("choice 2 must exist");
        assert_eq!(picked, ("m106_jianmen_bear_open".to_owned(), 40));
        assert_eq!(state.resolved_choice, Some(2));
        assert_eq!(state.total_reputation_gained, 40);

        state.cycle_next_or_close(total);
        assert!(state.open);
        assert_eq!(state.encounter_idx, 2);
        assert_eq!(state.resolved_choice, None);
        assert_eq!(
            lib.encounters()[state.encounter_idx].id,
            "enc_yuelu_stele_bell"
        );

        state.cycle_next_or_close(total);
        assert!(!state.open);

        // Direct open by ID works cleanly
        assert!(state.open_by_id(&lib, "enc_jianmen_crypt_boulder"));
        assert!(state.open);
        assert_eq!(state.encounter_idx, 1);
        assert!(!state.open_by_id(&lib, "enc_nonexistent"));
    }

    #[test]
    fn guoman_story_and_cutscene_assets_exist_on_disk() {
        let lib = GuomanArtStyleLibrary::default();
        let assets_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for enc in lib.encounters() {
            let plate = assets_root.join(&enc.cutscene_plate);
            let portrait = assets_root.join(&enc.portrait_asset);
            assert!(
                plate.is_file(),
                "cutscene plate missing: {}",
                plate.display()
            );
            assert!(
                portrait.is_file(),
                "portrait asset missing: {}",
                portrait.display()
            );
            assert!(!enc.title_zh.contains('—'));
            assert!(!enc.prompt_zh.contains('—'));
        }
    }
}
