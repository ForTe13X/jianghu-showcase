//! The road, a conversation and a fight have different information needs.
//! Input, camera and simulation all settle before this pass. The same
//! systems run in normal play and in the recorder.

pub(crate) mod bearing;
#[allow(dead_code)]
mod charts;
mod combat;
mod dialogue;
mod ink;
mod journey;
mod labels;
#[allow(dead_code)]
mod map;
mod minimap;
mod notice;
mod region;
pub(crate) use notice::Feedback;
pub(crate) mod presentation;
mod target;
pub(crate) use target::HudBossWrap;

use crate::{SimRes, ui_icons::WuxiaIconAtlas};
use bevy::{
    ecs::{schedule::ScheduleConfigs, system::ScheduleSystem},
    prelude::*,
    text::{FontSize, FontSource},
};
use ink::Ink;
pub(crate) use ink::pendant;
use jianghu_world::SettlementScene;
use minimap::MinimapCharts;
pub(crate) use presentation::Panel;
pub(crate) use presentation::Presentation;

#[derive(Clone, Copy, Default)]
struct DamageTrail {
    value: f32,
    last: f32,
    hold: f32,
}

impl DamageTrail {
    fn snap(&mut self, pct: f32) {
        *self = Self {
            value: pct,
            last: pct,
            hold: 0.,
        };
    }

    fn advance(&mut self, pct: f32, dt: f32) {
        if pct >= self.value {
            self.snap(pct);
            return;
        }
        // Hold once per hit. Expiry is not another hit, and GPU waits
        // must not move the end of the trail.
        if pct < self.last {
            self.hold = 0.22
        }
        self.last = pct;
        let spend = dt.min(self.hold);
        self.hold -= spend;
        self.value = (self.value - 34. * (dt - spend)).max(pct);
    }
}

#[derive(Resource, Default)]
pub(crate) struct HudHpEaseState {
    player: DamageTrail,
    target: DamageTrail,
    last_target_id: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_damage_hold_is_once_per_hit() {
        let mut tail = DamageTrail::default();
        tail.snap(100.);
        tail.advance(70., 0.1);
        for _ in 0..120 {
            tail.advance(70., 0.)
        }
        assert_eq!(tail.value, 100.);
        tail.advance(70., 0.1);
        assert_eq!(tail.value, 100.);
        for _ in 0..10 {
            tail.advance(70., 0.1)
        }
        assert_eq!(tail.value, 70.);
        tail.advance(84., 0.05);
        assert_eq!(tail.value, 84.);
        tail.advance(71., 0.05);
        assert_eq!(tail.value, 84.);
    }

    #[test]
    fn hud_options_btn_labels_and_vertical_clearance_are_clean() {
        assert_eq!(ActiveUiLocale::default().0, jianghu_core::UiLocale::Zh);
        assert_eq!(options_btn_label(ActiveUiLocale::default().0), "选项 [O]");
        assert_eq!(
            options_btn_label(jianghu_core::UiLocale::Bilingual),
            "Options [O] · 选项"
        );
        assert_eq!(options_btn_label(jianghu_core::UiLocale::En), "Options [O]");
        assert_eq!(options_btn_label(jianghu_core::UiLocale::Zh), "选项 [O]");
        assert_eq!(
            crate::world_render::CameraMode::IsometricOrtho.pill_label(ActiveUiLocale::default().0),
            "等距实战 [F10]"
        );
        assert_eq!(
            crate::world_render::CameraMode::ArchVizPerspective
                .pill_label(ActiveUiLocale::default().0),
            "建筑检视 [F10]"
        );
        assert_eq!(jianghu_sim::WeatherRegime::ClearSunlit.name_zh(), "晴朗");
        // Verify [F11] live cycle Zh -> Bilingual -> En -> Zh switches labels cleanly.
        let l0 = ActiveUiLocale::default().0;
        let l1 = l0.next();
        let l2 = l1.next();
        assert_eq!(l0, jianghu_core::UiLocale::Zh);
        assert_eq!(l1, jianghu_core::UiLocale::Bilingual);
        assert_eq!(l2, jianghu_core::UiLocale::En);
        assert_eq!(l2.next(), jianghu_core::UiLocale::Zh);
        assert_ne!(options_btn_label(l0), options_btn_label(l1));
        assert_ne!(options_btn_label(l1), options_btn_label(l2));
        // Minimap ends at 156 px; HudViewModeBtn spans 156..182 px; HudOptionsBtn starts at 188 px.
        const {
            let view_btn_bottom = 156.0 + 26.0;
            assert!(HUD_OPTIONS_BTN_TOP_PX >= view_btn_bottom + 6.0);
            assert!(HUD_OPTIONS_BTN_TOP_PX + HUD_OPTIONS_BTN_HEIGHT_PX <= 220.0);
        }
        // Must hide whenever `deck` (including `deck && guide`) is active so buff tray never overlaps.
        let normal = Presentation::default();
        assert!(show_options_btn(&normal));
        let deck_and_guide = Presentation {
            deck: true,
            guide: true,
            ..default()
        };
        assert!(!show_options_btn(&deck_and_guide));
        let pad_ui = Presentation {
            pad: true,
            ..default()
        };
        assert!(!show_options_btn(&pad_ui));
    }

    #[test]
    fn hud_top_compass_strip_has_zero_collision_with_top_corners() {
        // Top-left HUD heading (`hud/journey.rs`): left=30, seal=43, gap=12, max_width=370 => right edge <= 455.0
        const TOP_LEFT_MAX_RIGHT_PX: f32 = 30.0 + 43.0 + 12.0 + 370.0;
        // Top-right minimap (`hud/map.rs`): right=20, width=144 => reserved width 164.0
        const TOP_RIGHT_RESERVED_PX: f32 = 20.0 + 144.0;

        for (w, h) in [
            (640.0_f32, 360.0_f32),
            (960.0, 540.0),
            (1024.0, 768.0),
            (1280.0_f32, 720.0_f32),
            (1280.0, 800.0),
            (1440.0, 960.0),
            (1600.0, 900.0),
            (1920.0, 1080.0),
            (1920.0, 1200.0),
            (2560.0, 1080.0),
            (3840.0, 2160.0),
        ] {
            let scale = presentation::design_scale(w, h);
            let virtual_w = w / scale;
            let span = bearing::width(virtual_w);
            assert!((108. ..=GUOMAN_COMPASS_WIDTH_PX).contains(&span));
            let compass_left = virtual_w * 0.5 - span * 0.5;
            let compass_right = virtual_w * 0.5 + span * 0.5;
            let top_right_left = virtual_w - TOP_RIGHT_RESERVED_PX;
            assert!(
                compass_left >= TOP_LEFT_MAX_RIGHT_PX,
                "compass left ({compass_left}) overlaps top-left HUD ({TOP_LEFT_MAX_RIGHT_PX}) at {w}x{h}"
            );
            assert!(
                compass_right <= top_right_left,
                "compass right ({compass_right}) overlaps top-right minimap ({top_right_left}) at {w}x{h}"
            );
        }
        const {
            assert!(GUOMAN_COMPASS_TOP_PX >= 6.0 && GUOMAN_COMPASS_HEIGHT_PX <= 40.0);
        }
    }
}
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

/// M41 Live Internationalization Locale (`[F11]` cycles `中` -> `中/EN` -> `EN`).
#[derive(Resource, Default, Clone, Copy)]
pub struct ActiveUiLocale(pub jianghu_core::UiLocale);

/// The controls the player has actually used, independent of how many
/// pads are connected. This is local presentation state, never saved.
#[derive(Resource, Default, Clone, Copy)]
pub struct QuickBar {
    pub active_menpai_slot: u8,
    pub active_recipe_slot: u8,
    pub pouch_held: bool,
    pub shoulder_mod: u8,
    pub pad: bool,
    pub guide: bool,
    was_analog: bool,
    pub show_tools_until: u64,
}

impl QuickBar {
    pub fn recipe(&self) -> jianghu_core::RecipeId {
        jianghu_core::RecipeId::ALL[usize::from(self.active_recipe_slot) % 4]
    }

    /// Show exactly the action the next up/down edge would take.
    /// The bag uses the active entry, bare presses advance first.
    pub fn offered_skill(&self) -> jianghu_core::MenpaiSkillId {
        let i = (self.active_menpai_slot % 6 + u8::from(!self.pouch_held)) % 6;
        jianghu_core::MenpaiSkillId::from_u8(i)
    }

    pub fn offered_recipe(&self) -> jianghu_core::RecipeId {
        if self.pouch_held {
            self.recipe()
        } else {
            jianghu_core::RecipeId::ALL[(usize::from(self.active_recipe_slot) + 1) % 4]
        }
    }

    pub fn observe(
        &mut self,
        pad: Option<&Gamepad>,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
        playing: bool,
    ) {
        self.guide = playing && crate::live_input::unmodified(keys) && keys.pressed(KeyCode::KeyH);
        let Some(g) = pad else {
            self.pad = false;
            self.was_analog = false;
            return;
        };
        let moved = g.left_stick().length_squared() > 0.04
            || g.right_stick().length_squared() > 0.05
            || [GamepadButton::LeftTrigger2, GamepadButton::RightTrigger2]
                .iter()
                .any(|&trigger| g.get(trigger).unwrap_or_default() > 0.25);
        if playing {
            if keys
                .get_just_pressed()
                .any(|&key| !self.guide || key != KeyCode::KeyH)
                || mouse.get_just_pressed().next().is_some()
            {
                self.pad = false;
            } else if g.get_just_pressed().next().is_some() || (moved && !self.was_analog) {
                self.pad = true;
            }
        }
        self.was_analog = moved;
    }
}
/// M46 Zero-re-layout Bevy `Text` updater: inspects `as_ref().0` before mutating so unchanged
/// strings never trip Bevy's `Changed<Text>` / `cosmic-text` glyph-reshaping pipeline.
#[inline]
pub(crate) fn set_text_if_changed(txt: &mut Mut<'_, Text>, next: &str) {
    if txt.as_ref().0 != next {
        txt.0.clear();
        txt.0.push_str(next);
    }
}
#[derive(Component)]
pub struct HudViewModeBtn;

/// M104A Compact clickable top-right HUD button opening the `[O]` Options & Mode Settings Drawer,
/// stacked cleanly below `HudViewModeBtn` (`top: 188 px`, 6 px gap) with zero HUD overlap.
#[derive(Component)]
pub struct HudOptionsBtn;

#[derive(Component)]
struct HudOptionsBtnLabel;

pub(crate) const HUD_OPTIONS_BTN_TOP_PX: f32 = 188.0;
pub(crate) const HUD_OPTIONS_BTN_HEIGHT_PX: f32 = 26.0;

/// The maximum width is reduced when the street title needs more room.
pub(crate) const GUOMAN_COMPASS_TOP_PX: f32 = 8.0;
pub(crate) const GUOMAN_COMPASS_WIDTH_PX: f32 = 368.0;
pub(crate) const GUOMAN_COMPASS_HEIGHT_PX: f32 = 34.0;

#[inline]
pub(crate) const fn options_btn_label(locale: jianghu_core::UiLocale) -> &'static str {
    match locale {
        jianghu_core::UiLocale::Bilingual => "Options [O] · 选项",
        jianghu_core::UiLocale::En => "Options [O]",
        jianghu_core::UiLocale::Zh => "选项 [O]",
    }
}

#[inline]
pub(crate) fn show_options_btn(ui: &Presentation) -> bool {
    ui.show(Panel::ViewButton) && !ui.deck
}

fn update_options_btn_label(
    locale: Res<ActiveUiLocale>,
    ui: Res<Presentation>,
    story: Option<Res<crate::guoman_story_ui::StoryOverlayState>>,
    mut btns: Query<(&mut Node, &mut Visibility), With<HudOptionsBtn>>,
    mut labels: Query<&mut Text, With<HudOptionsBtnLabel>>,
) {
    let show = show_options_btn(&ui) && !story.as_deref().is_some_and(|s| s.open);
    for (mut node, mut vis) in &mut btns {
        let want_display = if show { Display::Flex } else { Display::None };
        if node.display != want_display {
            node.display = want_display;
        }
        vis.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if !show {
        return;
    }
    let text = options_btn_label(locale.0);
    for mut t in &mut labels {
        set_text_if_changed(&mut t, text);
    }
}

// In the directed 16:9 view the bilingual location/weather block is
// wider than the map block. Reserve a shared column for both titles.
pub(crate) const SHOWCASE_COLUMN_LEFT: f32 = 35.0;
pub(crate) const SHOWCASE_COLUMN_WIDTH: f32 = 39.0;

const CREAM: Color = Color::srgb(1., 0.958, 0.858);
const AMBER: Color = Color::srgb(1., 0.831, 0.51);
const MIST: Color = Color::srgb(0.73, 0.907, 0.846);
const LOTUS: Color = Color::srgb(1., 0.609, 0.468);

struct Palette {
    title: Handle<Font>,
    ui: Handle<Font>,
    ink: Ink,
}

impl Palette {
    fn label(&self, px: f32, color: Color) -> impl Bundle + use<> {
        self.label_with("", px, color)
    }
    fn label_with(&self, text: &str, px: f32, color: Color) -> impl Bundle + use<> {
        (
            Text::new(text),
            font_px(&self.ui, px),
            TextColor(color),
            ink_shadow(),
        )
    }
    fn serif(&self, s: &str, px: f32, color: Color) -> impl Bundle + use<> {
        (
            Text::new(s),
            font_px(&self.title, px),
            TextColor(color),
            ink_shadow(),
        )
    }
    fn seal(&self, p: &mut ChildSpawnerCommands, glyph: &str, side: f32, mark: impl Bundle) {
        p.spawn((
            ImageNode::new(self.ink.seal.clone()),
            Node {
                width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            },
        ))
        .with_children(|seal| {
            seal.spawn((mark, self.serif(glyph, side * 0.60, CREAM)));
        });
    }
    fn rule(&self, p: &mut ChildSpawnerCommands, width: f32) {
        p.spawn((
            ImageNode::new(self.ink.rule.clone()).with_mode(NodeImageMode::Stretch),
            Node {
                width: px(width),
                height: px(8),
                ..default()
            },
        ));
    }
    fn wash(&self, p: &mut ChildSpawnerCommands, from_right: bool, width: f32, height: f32) {
        // Subtle obsidian-ink translucent scrim ensures bottom currency (`6420 文`), vitals,
        // and corner controls remain crisp over bright sunlit plaster, water, or lanterns.
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(-12),
                right: px(-12),
                top: px(-6),
                bottom: px(-6),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.032, 0.052, 0.058, 0.54)),
            BorderColor::all(Color::srgba(0.76, 0.64, 0.40, 0.22)),
        ));
        let mut brush = ImageNode::new(self.ink.wash.clone()).with_mode(NodeImageMode::Stretch);
        brush.flip_x = from_right;
        p.spawn((
            brush,
            Node {
                position_type: PositionType::Absolute,
                width: px(width),
                height: px(height),
                top: percent(50.),
                margin: UiRect::top(px(-height * 0.5)),
                left: if from_right { Val::Auto } else { px(-42) },
                right: if from_right { px(-42) } else { Val::Auto },
                ..default()
            },
        ));
    }
}

pub fn spawn_hud(
    commands: &mut Commands,
    asset_server: &AssetServer,
    images: &mut Assets<Image>,
    scene: &SettlementScene,
    icons: &WuxiaIconAtlas,
    show_caption: bool,
) {
    commands.insert_resource(HudDebugState::default());
    commands.insert_resource(ActiveUiLocale::default());
    commands.insert_resource(QuickBar::default());
    commands.insert_resource(Feedback::default());
    commands.insert_resource(HudHpEaseState::default());
    commands.insert_resource(Presentation::default());
    let palette = Palette {
        title: asset_server.load("fonts/noto_serif_sc_song.ttf"),
        ui: asset_server.load("fonts/noto_sans_sc_ui.otf"),
        ink: Ink::new(images),
    };
    let charts = MinimapCharts::new(images, scene);
    commands
        .spawn((
            Panel::Street,
            // Let the quiet controls use the cinema mattes. The title
            // and dedicated conversation still have their own layers.
            GlobalZIndex(91),
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                ..default()
            },
        ))
        .with_children(|root| {
            minimap::spawn(
                root,
                &palette.title,
                &palette.ui,
                &palette.ink.needle,
                &charts,
            );
            journey::spawn(root, &palette);
            bearing::spawn(root, &palette, images);
            root.spawn((
                HudOptionsBtn,
                Panel::ViewButton,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(23),
                    top: px(HUD_OPTIONS_BTN_TOP_PX),
                    width: px(146),
                    height: px(HUD_OPTIONS_BTN_HEIGHT_PX),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|control| {
                palette.wash(control, true, 204., 40.);
                control.spawn((
                    HudOptionsBtnLabel,
                    palette.label_with(
                        options_btn_label(jianghu_core::UiLocale::default()),
                        12.5,
                        CREAM,
                    ),
                ));
            });
            combat::spawn(root, &palette, icons);
            crate::wuxia_overlay::spawn_buff_tray(root, &palette.ui, icons);
            target::spawn(root, &palette, show_caption);
        });
    commands.insert_resource(charts);
    dialogue::spawn(commands, &palette);
}

pub(crate) fn systems() -> ScheduleConfigs<ScheduleSystem> {
    (
        presentation::decide,
        minimap::update,
        journey::update,
        journey::debug,
        combat::update,
        dialogue::update,
        target::update_hud_caption_and_combo,
        target::update_boss_bar_hud,
        bearing::update,
        update_options_btn_label,
    )
        .chain()
}
