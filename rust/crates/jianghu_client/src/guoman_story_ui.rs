//! Story panels, journal choices and the offscreen story review.
//! The road, clock and compass are drawn by the HUD.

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
use jianghu_core::{UiLocale, validate_persistence_path};

use crate::{
    CameraRig, FrameSimDelta, SimRes,
    character_ui::CharacterDrawerState,
    guoman_style::{ActiveArtStyle, GuomanArtStyleLibrary, StoryEncounterSpec, rgba_u8_to_color},
    hud::{ActiveUiLocale, set_text_if_changed},
    live_input,
    options_menu::UserOptionsState,
    textures::ProceduralTextures,
    world_map::WorldMapState,
    world_render::TimeOfDay,
};

/// Maximum number of choice slots spawned for the branching RPG choice stack.
pub const MAX_STORY_CHOICES: usize = 4;

const STORY_OVERLAY_Z_INDEX: i32 = 105;
const SHOT_READY_LIMIT: Duration = Duration::from_secs(180);
const SHOT_READBACK_LIMIT: Duration = Duration::from_secs(30);

// Canonical vertical & horizontal layout constants tuned so cutscene plate, choice stack,
// portrait bust, and dialogue bar never overlap at 1280x720 or 1920x1080 (`VIS-18`).
const STORY_CUTSCENE_TOP_PX: f32 = 12.0;
const STORY_CUTSCENE_FRAME_W_PX: f32 = 548.0;
const STORY_CUTSCENE_FRAME_PAD_PX: f32 = 6.0;
const STORY_CUTSCENE_FRAME_BORDER_PX: f32 = 1.5;
#[cfg(test)]
const STORY_CUTSCENE_HEADER_H_PX: f32 = 22.0;
const STORY_CUTSCENE_ROW_GAP_PX: f32 = 4.0;
const STORY_CUTSCENE_IMG_W_PX: f32 = 536.0;
const STORY_CUTSCENE_IMG_H_PX: f32 = 268.0; // Exact 2:1 aspect for 1024x512 plates
const STORY_CHOICES_BOTTOM_PX: f32 = 164.0;
const STORY_CHOICES_RIGHT_PX: f32 = 44.0;
const STORY_CHOICES_W_PX: f32 = 548.0;
const STORY_CHOICES_ROW_GAP_PX: f32 = 5.0;
const STORY_CHOICES_WRAP_PAD_PX: f32 = 4.0;
const STORY_CHOICE_MIN_H_PX: f32 = 32.0;
const STORY_DIALOGUE_BOTTOM_PX: f32 = 18.0;
const STORY_DIALOGUE_MIN_H_PX: f32 = 130.0;
const STORY_DIALOGUE_PAD_LEFT_PORTRAIT_PX: f32 = 248.0;
const STORY_DIALOGUE_PAD_LEFT_NARRATOR_PX: f32 = 28.0;
const STORY_PORTRAIT_SIZE_PX: f32 = 224.0;
const STORY_PORTRAIT_LEFT_PX: f32 = 32.0;

/// ADV-01 dark charcoal-ink modal dimming scrim on `StoryOverlayRoot` strictly behind
/// cutscene art, portrait, choice stack, and dialogue (`L*_bg_modal <= 0.65 * L*_world_median`).
pub const STORY_MODAL_SCRIM_RGBA: [f32; 4] = [0.018, 0.024, 0.036, 0.74];
/// Subtle ink tray behind the branching choice cards so choices 2–4 sit over calm ink.
pub const STORY_CHOICES_BACKDROP_RGBA: [f32; 4] = [0.016, 0.022, 0.034, 0.72];

#[cfg(test)]
fn srgb_to_linear(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
fn linear_y_to_cie_lstar(y: f32) -> f32 {
    let yn = y.clamp(0.0, 1.0);
    if yn > 0.008_856 {
        116.0 * yn.cbrt() - 16.0
    } else {
        903.3 * yn
    }
}

/// Evaluates `L*_bg_modal / L*_world` when `scrim_rgba` alpha-blends in linear space over
/// a world backdrop of neutral sRGB luminance `world_srgb` (`ADV-01` modal dimming scrim audit).
#[cfg(test)]
pub fn eval_scrim_lightness_ratio(world_srgb: f32, scrim_rgba: [f32; 4]) -> f32 {
    let y_world = srgb_to_linear(world_srgb);
    let l_world = linear_y_to_cie_lstar(y_world).max(1e-4);
    let y_scrim = 0.2126 * srgb_to_linear(scrim_rgba[0])
        + 0.7152 * srgb_to_linear(scrim_rgba[1])
        + 0.0722 * srgb_to_linear(scrim_rgba[2]);
    let alpha = scrim_rgba[3].clamp(0.0, 1.0);
    let y_out = (1.0 - alpha) * y_world + alpha * y_scrim;
    linear_y_to_cie_lstar(y_out) / l_world
}

/// Formats live M49 `NarrativeExam` standing for the story overlay badge (zero hardcoded `%`).
pub fn format_narrative_exam_badge(
    exam: &jianghu_sim::sim::NarrativeExam,
    locale: UiLocale,
) -> String {
    if exam.exams_completed == 0 {
        return String::new();
    }
    let passed = exam.passed_count();
    let total = jianghu_sim::narrative_exam::EXAM_INVARIANT_COUNT;
    match locale {
        UiLocale::En => format!("Exam {} ({passed}/{total})", exam.title().label_en()),
        UiLocale::Bilingual => format!(
            "策试 {} · {} ({passed}/{total})",
            exam.title().label_zh(),
            exam.title().label_en()
        ),
        UiLocale::Zh => format!("策试 · {} ({passed}/{total})", exam.title().label_zh()),
    }
}

/// Returns true when the portrait bust must be hidden (`VIS-21`: narrator / `旁白` lines).
#[inline]
pub fn should_hide_portrait(speaker_id: &str, active_speaker_name: &str) -> bool {
    let id = speaker_id.trim();
    let name = active_speaker_name.trim();
    id.eq_ignore_ascii_case("narrator")
        || id.is_empty()
        || name == "旁白"
        || name.eq_ignore_ascii_case("narrator")
}

/// Deterministic vertical layout bounds for story panels at a given logical viewport height.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoryPanelVerticalBounds {
    pub cutscene_top: f32,
    pub cutscene_bottom: f32,
    pub choices_top: f32,
    pub choices_bottom: f32,
    pub dialogue_top: f32,
    pub dialogue_bottom: f32,
    pub cutscene_to_choices_gap: f32,
    pub choices_to_dialogue_gap: f32,
}

/// Computes exact vertical panel coordinates from the live spawn constants for layout auditing.
#[cfg(test)]
pub fn compute_story_panel_vertical_bounds(
    viewport_h: f32,
    choice_count: usize,
    estimated_row_h: f32,
) -> StoryPanelVerticalBounds {
    let cutscene_top = STORY_CUTSCENE_TOP_PX;
    let cutscene_h = STORY_CUTSCENE_FRAME_PAD_PX * 2.0
        + STORY_CUTSCENE_FRAME_BORDER_PX * 2.0
        + STORY_CUTSCENE_HEADER_H_PX
        + STORY_CUTSCENE_ROW_GAP_PX
        + STORY_CUTSCENE_IMG_H_PX
        + 2.0; // image 1px top/bottom border
    let cutscene_bottom = cutscene_top + cutscene_h;

    let dialogue_bottom = viewport_h - STORY_DIALOGUE_BOTTOM_PX;
    let dialogue_top = dialogue_bottom - STORY_DIALOGUE_MIN_H_PX;

    let count = choice_count.min(MAX_STORY_CHOICES);
    let row_h = estimated_row_h.max(STORY_CHOICE_MIN_H_PX);
    let choices_h = if count == 0 {
        0.0
    } else {
        STORY_CHOICES_WRAP_PAD_PX * 2.0
            + (count as f32) * row_h
            + ((count - 1) as f32) * STORY_CHOICES_ROW_GAP_PX
    };
    let choices_bottom = viewport_h - STORY_CHOICES_BOTTOM_PX;
    let choices_top = choices_bottom - choices_h;

    StoryPanelVerticalBounds {
        cutscene_top,
        cutscene_bottom,
        choices_top,
        choices_bottom,
        dialogue_top,
        dialogue_bottom,
        cutscene_to_choices_gap: choices_top - cutscene_bottom,
        choices_to_dialogue_gap: dialogue_top - choices_bottom,
    }
}

/// Routes a resolved M110 story choice strictly through `SimWorld::step(PlayerIntent)` (`SYS-09`).
pub fn dispatch_story_choice_to_sim(
    sim: &mut jianghu_sim::SimWorld,
    encounter_idx: usize,
    choice_idx: usize,
    outcome_tag: &str,
    reputation_delta: i16,
) {
    sim.step(jianghu_sim::PlayerIntent {
        story_choice: Some(jianghu_sim::sim::StoryChoiceIntent {
            encounter_idx: encounter_idx as u8,
            choice_idx: choice_idx as u8,
            outcome: jianghu_sim::sim::StoryOutcomeKind::from_tag(outcome_tag),
            reputation_delta,
        }),
        ..Default::default()
    });
}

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

    /// Cycles `enc_0 -> enc_1 -> enc_2 -> closed` on `[Ctrl+G]` hotkey press.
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

// Compare the data-authored clock labels with the same local minutes as
// the almanac. The live heading is now owned by hud::bearing.
#[cfg(test)]
fn compute_shichen_clock(
    solar_hour_bps: u16,
    compass: &crate::guoman_style::CompassConfig,
) -> (&str, u8, u8) {
    let (hour, minute) = jianghu_sim::society::SongSocietyState::clock_from_solar(solar_hour_bps);
    // Civil labels start at 子时 (23:00), the work day starts at 卯时.
    let shichen_idx = (usize::from(hour) + 1) % 24 / 2;
    let label = compass
        .shichen_labels_zh
        .get(shichen_idx)
        .map(String::as_str)
        .unwrap_or("辰时");
    (label, hour, minute)
}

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

/// Keep the story panel separate from the road compass.
pub fn spawn_story_ui(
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

    let dialogue_bg = Color::srgba(
        f32::from(theme.dialogue_bg_rgba[0]) / 255.0,
        f32::from(theme.dialogue_bg_rgba[1]) / 255.0,
        f32::from(theme.dialogue_bg_rgba[2]) / 255.0,
        (f32::from(theme.dialogue_bg_rgba[3]) / 255.0).max(0.88),
    );
    // Keep the first plate and its matching portrait together.
    let init_enc = library.encounters().first();
    let init_cutscene = init_enc
        .and_then(|e| assets.image(&e.cutscene_plate))
        .unwrap_or_default();
    let init_portrait = init_enc
        .and_then(|e| assets.image(&e.portrait_asset))
        .unwrap_or_default();
    let init_hide_portrait =
        init_enc.is_none_or(|e| should_hide_portrait(&e.speaker_id, &e.speaker_name_zh));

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
            BackgroundColor(Color::srgba(
                STORY_MODAL_SCRIM_RGBA[0],
                STORY_MODAL_SCRIM_RGBA[1],
                STORY_MODAL_SCRIM_RGBA[2],
                STORY_MODAL_SCRIM_RGBA[3],
            )),
        ))
        .with_children(|root| {
            // 2A. Upper-Center Widescreen *水墨国漫* Cutscene Frame (`536x268` exact 2:1 aspect, zero 720p overlap)
            root.spawn((
                StoryCutsceneFrame,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(STORY_CUTSCENE_TOP_PX),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-STORY_CUTSCENE_FRAME_W_PX * 0.5)),
                    width: Val::Px(STORY_CUTSCENE_FRAME_W_PX),
                    padding: UiRect::all(Val::Px(STORY_CUTSCENE_FRAME_PAD_PX)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(STORY_CUTSCENE_ROW_GAP_PX),
                    border: UiRect::all(Val::Px(STORY_CUTSCENE_FRAME_BORDER_PX)),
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
                            font_px(&assets.title_font, 13.8),
                            TextColor(text_speaker),
                            shadow,
                        ));
                        hdr.spawn((
                            StoryEncounterBadgeText,
                            Text::new("国漫绘卷 · 卷 1/3 · [Ctrl+G] 换卷"),
                            font_px(&assets.ui_font, 10.4),
                            TextColor(Color::srgba(0.76, 0.88, 0.86, 0.92)),
                            shadow,
                        ));
                    });
                // 2:1 widescreen *水墨国漫* hand-painted plate (`1024x512` aspect)
                frame.spawn((
                    StoryCutsceneImage,
                    ImageNode::new(init_cutscene),
                    Node {
                        width: Val::Px(STORY_CUTSCENE_IMG_W_PX),
                        height: Val::Px(STORY_CUTSCENE_IMG_H_PX),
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
                    right: Val::Px(STORY_CHOICES_RIGHT_PX),
                    bottom: Val::Px(STORY_CHOICES_BOTTOM_PX),
                    width: Val::Px(STORY_CHOICES_W_PX),
                    padding: UiRect::all(Val::Px(STORY_CHOICES_WRAP_PAD_PX)),
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(STORY_CHOICES_ROW_GAP_PX),
                    ..default()
                },
                BackgroundColor(Color::srgba(
                    STORY_CHOICES_BACKDROP_RGBA[0],
                    STORY_CHOICES_BACKDROP_RGBA[1],
                    STORY_CHOICES_BACKDROP_RGBA[2],
                    STORY_CHOICES_BACKDROP_RGBA[3],
                )),
            ))
            .with_children(|stack| {
                for idx in 0..MAX_STORY_CHOICES {
                    stack
                        .spawn((
                            StoryChoiceRow(idx),
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(STORY_CHOICE_MIN_H_PX),
                                padding: UiRect {
                                    left: Val::Px(0.0),
                                    right: Val::Px(12.0),
                                    top: Val::Px(4.5),
                                    bottom: Val::Px(4.5),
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
                                    height: Val::Px(20.0),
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
                                    font_px(&assets.ui_font, 11.0),
                                    TextColor(text_primary),
                                    shadow,
                                ));
                            });
                            row.spawn((
                                StoryChoiceLabel(idx),
                                Text::new(""),
                                font_px(&assets.ui_font, 12.2),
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
                    bottom: Val::Px(STORY_DIALOGUE_BOTTOM_PX),
                    min_height: Val::Px(STORY_DIALOGUE_MIN_H_PX),
                    padding: UiRect {
                        left: Val::Px(if init_hide_portrait {
                            STORY_DIALOGUE_PAD_LEFT_NARRATOR_PX
                        } else {
                            STORY_DIALOGUE_PAD_LEFT_PORTRAIT_PX
                        }),
                        right: Val::Px(26.0),
                        top: Val::Px(12.0),
                        bottom: Val::Px(10.0),
                    },
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(6.0),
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
                        font_px(&assets.title_font, 17.5),
                        TextColor(text_speaker),
                        shadow,
                    ));
                    top_row.spawn((
                        StoryReputationBadgeText,
                        Text::new(""),
                        font_px(&assets.ui_font, 12.0),
                        TextColor(Color::srgb(0.36, 0.90, 0.86)),
                        shadow,
                    ));
                });

                // Crisp Chinese narration / outcome text
                bar.spawn((
                    StoryNarrationText,
                    Text::new(init_enc.map_or("", |e| e.prompt_zh.as_str())),
                    font_px(&assets.title_font, 14.2),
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
                        Text::new("[1-4] 择策 · [↑/↓] 移选 · [Ctrl+G] 换卷 · [Esc] 收卷"),
                        font_px(&assets.ui_font, 10.4),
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
                                font_px(&assets.ui_font, 11.2),
                                TextColor(text_primary),
                                shadow,
                            ));
                        });
                        cont.spawn((
                            StoryContinueLabelText,
                            Text::new(&theme.continue_key_label_zh),
                            font_px(&assets.ui_font, 12.0),
                            TextColor(text_primary),
                            shadow,
                        ));
                    });
                });
            });

            // 2D. Bottom-Left Painted Half-Body *立绘* Portrait (hidden cleanly on narrator / `旁白` lines)
            root.spawn((
                StoryPortraitImage,
                ImageNode::new(init_portrait),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(STORY_PORTRAIT_LEFT_PX),
                    bottom: Val::Px(STORY_DIALOGUE_BOTTOM_PX),
                    width: Val::Px(STORY_PORTRAIT_SIZE_PX),
                    height: Val::Px(STORY_PORTRAIT_SIZE_PX),
                    display: if init_hide_portrait {
                        Display::None
                    } else {
                        Display::Flex
                    },
                    ..default()
                },
            ));
        });

    commands.insert_resource(assets);
    commands.insert_resource(initial_story);
}

/// Handles `[Ctrl+G]` cutscene toggle/cycle, `[1]`-`[4]`, `Up`/`Down`, `Enter`/`F`, `Esc`, mouse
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

    // `[Ctrl+G]` cycles enc_qinghe_hearth_oath -> enc_jianmen_crypt_boulder -> enc_yuelu_stele_bell -> closed
    // leaving plain `[G]` exclusively owned by M89 companion squad orders (`live_input.rs`).
    if live_input::ctrl_only(&keys) && keys.just_pressed(KeyCode::KeyG) {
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
        dispatch_story_choice_to_sim(
            &mut sim_res.0,
            story.encounter_idx,
            idx,
            &outcome_tag,
            rep_delta,
        );
    }
}

/// Synchronize the dialogue, portrait and available choices.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_story_overlay_ui(
    story: Res<StoryOverlayState>,
    active_style: Res<ActiveArtStyle>,
    library: Res<GuomanArtStyleLibrary>,
    assets: Res<StoryUiAssets>,
    locale: Res<ActiveUiLocale>,
    sim_res: Res<SimRes>,
    mut root_q: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<StoryOverlayRoot>,
            Without<StoryChoicesWrap>,
            Without<StoryChoiceRow>,
            Without<StoryChoiceAccent>,
            Without<StoryPortraitImage>,
            Without<StoryDialogueBar>,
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
        (&mut ImageNode, &mut Node),
        (
            With<StoryPortraitImage>,
            Without<StoryCutsceneImage>,
            Without<StoryOverlayRoot>,
            Without<StoryChoicesWrap>,
            Without<StoryChoiceRow>,
            Without<StoryDialogueBar>,
        ),
    >,
    mut dialogue_bar_q: Query<
        (&mut Node, &mut BackgroundColor, &mut BorderColor),
        (
            With<StoryDialogueBar>,
            Without<StoryCutsceneFrame>,
            Without<StoryChoiceRow>,
            Without<StoryChoiceAccent>,
            Without<StoryOverlayRoot>,
            Without<StoryChoicesWrap>,
            Without<StoryPortraitImage>,
        ),
    >,
    mut choices_wrap_q: Query<
        &mut Node,
        (
            With<StoryChoicesWrap>,
            Without<StoryOverlayRoot>,
            Without<StoryChoiceRow>,
            Without<StoryChoiceAccent>,
            Without<StoryPortraitImage>,
            Without<StoryDialogueBar>,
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
            Without<StoryPortraitImage>,
        ),
    >,
    mut choice_accent_q: Query<
        (&StoryChoiceAccent, &mut BackgroundColor),
        (
            Without<StoryOverlayRoot>,
            Without<StoryChoicesWrap>,
            Without<StoryDialogueBar>,
            Without<StoryChoiceRow>,
        ),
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
    if let Ok((mut root, mut scrim_bg)) = root_q.single_mut() {
        let want = if show { Display::Flex } else { Display::None };
        if root.display != want {
            root.display = want;
        }
        let want_scrim = Color::srgba(
            STORY_MODAL_SCRIM_RGBA[0],
            STORY_MODAL_SCRIM_RGBA[1],
            STORY_MODAL_SCRIM_RGBA[2],
            STORY_MODAL_SCRIM_RGBA[3],
        );
        if scrim_bg.0 != want_scrim {
            scrim_bg.0 = want_scrim;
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

    let resolved = story.resolved_choice.and_then(|idx| enc.choices.get(idx));
    let speaker_str = resolved.map_or(enc.speaker_name_zh.as_str(), |c| {
        c.result_speaker_zh.as_str()
    });
    let hide_portrait = should_hide_portrait(&enc.speaker_id, speaker_str);

    if let Ok(mut border) = frame_q.single_mut() {
        *border = BorderColor::all(gold_accent);
    }
    if let Ok((mut bar_node, mut bg, mut border)) = dialogue_bar_q.single_mut() {
        bg.0 = dialogue_bg;
        border.top = gold_accent;
        let want_pad = Val::Px(if hide_portrait {
            STORY_DIALOGUE_PAD_LEFT_NARRATOR_PX
        } else {
            STORY_DIALOGUE_PAD_LEFT_PORTRAIT_PX
        });
        if bar_node.padding.left != want_pad {
            bar_node.padding.left = want_pad;
        }
    }

    if let Some(handle) = assets.image(&enc.cutscene_plate)
        && let Ok(mut img) = cutscene_img_q.single_mut()
        && img.image != handle
    {
        img.image = handle;
    }
    if let Ok((mut img, mut node)) = portrait_img_q.single_mut() {
        let want_disp = if hide_portrait {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != want_disp {
            node.display = want_disp;
        }
        if !hide_portrait
            && let Some(handle) = assets.image(&enc.portrait_asset)
            && img.image != handle
        {
            img.image = handle;
        }
    }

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
            "{} · Scroll {}/{} · [Ctrl+G] Next",
            preset.display_name_en,
            story.encounter_idx + 1,
            total
        ),
        UiLocale::Bilingual => format!(
            "{} / {} · 卷 {}/{} · [Ctrl+G] 换卷",
            preset.display_name_zh,
            preset.display_name_en,
            story.encounter_idx + 1,
            total
        ),
        UiLocale::Zh => format!(
            "{} · 卷 {}/{} · [Ctrl+G] 换卷",
            preset.display_name_zh,
            story.encounter_idx + 1,
            total
        ),
    };
    let narration_str = resolved.map_or(enc.prompt_zh.as_str(), |c| c.result_narration_zh.as_str());
    let exam_badge = format_narrative_exam_badge(&sim_res.0.narrative_exam, locale.0);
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
    let rep_badge = match (rep_badge.is_empty(), exam_badge.is_empty()) {
        (true, true) => String::new(),
        (true, false) => exam_badge,
        (false, true) => rep_badge,
        (false, false) => format!("{rep_badge} · {exam_badge}"),
    };
    let hint_line = if resolved.is_some() {
        match locale.0 {
            UiLocale::En => "[F] / [Enter] / [Esc] Close  ·  [Ctrl+G] Next Scroll",
            UiLocale::Bilingual => "[F] 继续收卷 · [Ctrl+G] 换卷 · Close",
            UiLocale::Zh => "按 [F] 或 [Esc] 收卷 · [Ctrl+G] 切换下一绘卷",
        }
    } else {
        match locale.0 {
            UiLocale::En => {
                "[1-4] Choose  ·  [Up/Down] Select  ·  [Ctrl+G] Next Scroll  ·  [Esc] Close"
            }
            UiLocale::Bilingual => "[1-4] 择策 · [↑/↓] 移选 · [Ctrl+G] 换卷 · [Esc] 收卷",
            UiLocale::Zh => "[1-4] 择策 · [↑/↓] 移选 · [F] 确认 · [Ctrl+G] 换卷 · [Esc] 收卷",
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
    fn qinghe_almanac_compass_and_duty_roster_agree_across_midnight() {
        use jianghu_sim::{sim::SimWorld, society::SongSocietyState};

        let lib = GuomanArtStyleLibrary::default();
        let compass = lib.compass();
        let mut w = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        for bps in 0..=u16::MAX {
            w.solar_hour_bps = bps;
            let roster = ((u32::from(bps) * 12) / 10_000).min(11) as u8;
            assert_eq!(SongSocietyState::shichen_index_from_solar(bps), roster);
            let (name, hour, minute) = compute_shichen_clock(bps, compass);
            assert_eq!(roster, ((hour + 24 - 5) % 24) / 2);
            assert_eq!(name, w.solar_shichen_zh(), "at {bps}");
            assert!(minute < 60 && hour < 24);
        }
        for (bps, expected) in [
            (5833, ("酉时", 18, 59)),
            (5834, ("戌时", 19, 0)),
            (7916, ("子时", 23, 59)),
            (7917, ("子时", 0, 0)),
            (9999, ("寅时", 4, 59)),
            (u16::MAX, ("寅时", 4, 59)),
        ] {
            assert_eq!(compute_shichen_clock(bps, compass), expected);
        }
    }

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

        use crate::hud::bearing::{directions, heading};
        let points = directions(compass, false);
        assert_eq!(points, ["北", "东", "南", "西"]);
        assert_eq!(directions(compass, true), ["N", "E", "S", "W"]);
        let ninety = Transform::from_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2));
        assert_eq!(heading(&Transform::IDENTITY), Some(0.));
        assert!((heading(&ninety).unwrap() - 1.).abs() < 0.001);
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

    #[test]
    fn story_panels_have_zero_overlap_at_720p_and_1080p_and_hide_narrator_portrait() {
        let lib = GuomanArtStyleLibrary::default();

        // VIS-18: Verify zero vertical overlap at both 1280x720 and 1920x1080 even with 4 wrapped choices.
        for &(vh, row_h, min_gap) in &[
            (720.0_f32, 34.4_f32, 60.0_f32),
            (720.0_f32, 48.0_f32, 16.0_f32),
            (1080.0_f32, 48.0_f32, 200.0_f32),
        ] {
            let b = compute_story_panel_vertical_bounds(vh, MAX_STORY_CHOICES, row_h);
            assert!(
                b.cutscene_to_choices_gap >= min_gap,
                "cutscene-to-choices gap {:.1}px < {:.1}px at vh={vh}, row_h={row_h}",
                b.cutscene_to_choices_gap,
                min_gap
            );
            assert!(
                b.choices_to_dialogue_gap >= 14.0,
                "choices-to-dialogue gap {:.1}px < 14.0px at vh={vh}",
                b.choices_to_dialogue_gap
            );
        }

        // VIS-21: Narrator speaker_id and `旁白` hide portrait; named characters show portrait.
        assert!(should_hide_portrait("narrator", "林晚"));
        assert!(should_hide_portrait("Narrator", "任意"));
        assert!(should_hide_portrait("hero.xingzhe", "旁白"));
        let enc0 = &lib.encounters()[0];
        let enc1 = &lib.encounters()[1];
        assert!(!should_hide_portrait(
            &enc0.speaker_id,
            &enc0.speaker_name_zh
        ));
        assert!(should_hide_portrait(
            &enc1.speaker_id,
            &enc1.speaker_name_zh
        ));

        // SYS-09: Story choice routes through SimWorld::step(PlayerIntent) reducer with real effects!
        let mut sim =
            jianghu_sim::SimWorld::new(42, 256, 24, &jianghu_core::ContentRegistry::default());
        let tick0 = sim.tick;
        let rep0 = sim.biopic.reputation_fame;
        dispatch_story_choice_to_sim(&mut sim, 0, 0, "m105_ch1_culinary_oath", 35);
        assert_eq!(sim.tick, tick0 + 1);
        assert_eq!(sim.story_ledger.choices_made_total, 1);
        assert_eq!(sim.story_ledger.total_reputation_delta, 35);
        assert_eq!(sim.biopic.reputation_fame, rep0 + 35);
        assert!(sim.living_campaign.biopic.chapters[0].started);
        assert!(sim.living_campaign.biopic.chapters[0].objective_counts[0] >= 1);

        // ADV-01: Story modal dimming scrim enforces L*_bg_modal <= 0.65 * L*_world_median across
        // dark, midtone, and sunlit scenes while staying cleanly translucent behind cutscene art.
        assert!(
            (0.60..=0.85).contains(&STORY_MODAL_SCRIM_RGBA[3]),
            "scrim alpha must stay smoothly translucent: {}",
            STORY_MODAL_SCRIM_RGBA[3]
        );
        for &world_srgb in &[0.25_f32, 0.45, 0.65, 0.85] {
            let ratio = eval_scrim_lightness_ratio(world_srgb, STORY_MODAL_SCRIM_RGBA);
            assert!(
                ratio <= 0.65,
                "scrim lightness ratio {ratio:.3} > 0.65 at world_srgb={world_srgb}"
            );
            // Negative control: old weak 0.36 scrim fails the 0.65 ceiling!
            let weak_ratio = eval_scrim_lightness_ratio(world_srgb, [0.025, 0.032, 0.044, 0.36]);
            assert!(
                weak_ratio > 0.65,
                "negative control weak 0.36 scrim should exceed 0.65 ceiling (got {weak_ratio:.3})"
            );
        }

        // M49: Live NarrativeExam status surfaces cleanly in story overlay badge across locales.
        assert!(format_narrative_exam_badge(&sim.narrative_exam, UiLocale::Zh).is_empty());
        sim.step(jianghu_sim::PlayerIntent {
            narrative_exam_action: Some(0),
            ..Default::default()
        });
        assert_eq!(sim.narrative_exam.exams_completed, 1);
        let badge_zh = format_narrative_exam_badge(&sim.narrative_exam, UiLocale::Zh);
        let badge_en = format_narrative_exam_badge(&sim.narrative_exam, UiLocale::En);
        assert!(badge_zh.contains("8/8"), "unexpected zh badge: {badge_zh}");
        assert!(badge_en.contains("8/8"), "unexpected en badge: {badge_en}");
    }
}
