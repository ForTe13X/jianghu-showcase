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

use crate::{
    SimRes, character_ui::CharacterDrawerState, ui_icons::WuxiaIconAtlas, world_map::WorldMapState,
};
use bevy::{
    ecs::{schedule::ScheduleConfigs, system::ScheduleSystem},
    prelude::*,
    text::{FontSize, FontSource},
};
use ink::Ink;
pub(crate) use ink::pendant;
use jianghu_sim::wuxia_boss_gauntlet::{
    BossPhaseDomainState, BossStyleProfile, MandalaStage, NineBreakKind,
};
use jianghu_world::{DiscoveryStage, SettlementScene};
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

    #[test]
    fn w25_top_bar_hud_boss_cards_never_overlap_top_left_heading_or_each_other() {
        for (w, h) in [
            (640.0_f32, 360.0_f32),
            (960.0, 540.0),
            (1024.0, 768.0),
            (1280.0, 720.0),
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
            let top_right_left = virtual_w - TOP_RIGHT_MINIMAP_RESERVED_PX;

            // Caption column at 1280 virtual width (1920x1080 / 1280x720) clears top-left heading cleanly.
            if virtual_w >= 1279.0 {
                let cap_left = virtual_w * (SHOWCASE_COLUMN_LEFT / 100.0);
                let cap_right = cap_left + virtual_w * (SHOWCASE_COLUMN_WIDTH / 100.0);
                assert!(
                    cap_left > TOP_LEFT_HUD_MAX_RIGHT_PX,
                    "caption left ({cap_left:.1}) must clear top-left ({TOP_LEFT_HUD_MAX_RIGHT_PX}) at {w}x{h}"
                );
                assert!(
                    cap_right < top_right_left,
                    "caption right ({cap_right:.1}) must clear minimap ({top_right_left:.1}) at {w}x{h}"
                );
            }

            for show_caption in [false, true] {
                let lay = compute_top_boss_hud_layout(virtual_w, show_caption);
                let boss_right = lay.left_px + lay.width_px;
                let boss_bottom = lay.boss_top_px + 78.0;

                // Boss card must NEVER overlap the top-left heading box (`x <= 455, y <= 88`).
                let overlaps_top_left = lay.left_px < TOP_LEFT_HUD_MAX_RIGHT_PX
                    && lay.boss_top_px < TOP_LEFT_HUD_BOTTOM_PX;
                assert!(
                    !overlaps_top_left,
                    "HudBossWrap overlaps top-left heading at {w}x{h} (caption={show_caption}): {lay:?}"
                );

                // Boss card must clear top-center compass (`y = 8..42`) cleanly.
                assert!(
                    lay.boss_top_px >= GUOMAN_COMPASS_TOP_PX + GUOMAN_COMPASS_HEIGHT_PX + 2.0,
                    "HudBossWrap top ({:.1}) overlaps compass at {w}x{h}",
                    lay.boss_top_px
                );

                // Boss card must NEVER overlap top-right minimap on desktop/16:9+ resolutions.
                if virtual_w >= 1000.0 {
                    assert!(
                        boss_right <= top_right_left,
                        "HudBossWrap right ({boss_right:.1}) overlaps minimap ({top_right_left:.1}) at {w}x{h}"
                    );
                }

                // Pantheon strip sits cleanly BELOW HudBossWrap with >= 10 px vertical clearance.
                assert!(
                    lay.pantheon_top_px >= boss_bottom + 10.0,
                    "HudBossPantheonWrap ({:.1}) overlaps HudBossWrap bottom ({boss_bottom:.1}) at {w}x{h}",
                    lay.pantheon_top_px
                );
            }
        }

        // Verify zero-B0001 ECS execution of `sync_w25_top_bar_hud_clearance` alongside boss nodes.
        let mut app = App::new();
        app.insert_resource(Presentation::default());
        app.insert_resource(UiScale(1.5));
        app.world_mut().spawn((HudBossWrap, Node::default()));
        app.world_mut()
            .spawn((HudBossPantheonWrap, Node::default()));
        app.add_systems(Update, sync_w25_top_bar_hud_clearance);
        app.update();
        let boss_node = app
            .world_mut()
            .query_filtered::<&Node, With<HudBossWrap>>()
            .single(app.world())
            .expect("HudBossWrap node");
        assert!(matches!(boss_node.left, Val::Px(x) if x > TOP_LEFT_HUD_MAX_RIGHT_PX));
    }

    #[test]
    fn w22_boss_pantheon_and_secret_hud_format_all_stages_and_zero_b0001() {
        use jianghu_core::{ContentRegistry, UiLocale};
        use jianghu_sim::{
            PlayerIntent, SecretDungeonIntent, SimWorld,
            wuxia_boss_gauntlet::{BossMartialStyleId, BossPhaseDomainState, NineBreakKind},
        };
        use jianghu_world::SecretRealmId;

        // 1. Verify Jiansheng 3-Phase Pips, 64-Sword Mandala & `凝时剑域` formatting across Phases 1..3
        let mut js = BossPhaseDomainState::new_for_style(BossMartialStyleId::Jiansheng, 3);
        let js_prof = BossMartialStyleId::Jiansheng.profile();
        let v1 = format_boss_pantheon_hud(&js, js_prof, UiLocale::Zh);
        assert_eq!(v1.phase_pips, "■ ■ ■");
        assert!(v1.domain_phase_tag.contains("一境"));

        js.on_phase_shift(2);
        let v2 = format_boss_pantheon_hud(&js, js_prof, UiLocale::Zh);
        assert_eq!(v2.phase_pips, "■ ■ □");
        assert!(v2.domain_phase_tag.contains("二境"));

        js.on_phase_shift(3);
        for _ in 0..40 {
            js.step_tick(3, 0);
        }
        js.grant_sword_intent_bps(8_500);
        let v3 = format_boss_pantheon_hud(&js, js_prof, UiLocale::Zh);
        assert_eq!(v3.phase_pips, "■ □ □");
        assert_eq!(v3.sword_intent_pct, 85);
        assert_eq!(v3.mandala_swords, 64);
        assert!(v3.time_freeze_active);
        assert!(
            v3.domain_phase_tag.contains("64剑万剑归宗")
                && v3.domain_phase_tag.contains("凝时剑域"),
            "expected Phase-3 64-sword + time-freeze tag, got: {}",
            v3.domain_phase_tag
        );

        // 2. Verify DuguJiujian 9-Break badge + cancel-chain `×3` + `剑意` meter
        let mut dg = BossPhaseDomainState::new_for_style(BossMartialStyleId::DuguJiujian, 3);
        dg.nine_break_active_kind = NineBreakKind::PoJian;
        dg.cancel_chain_mult = 3;
        dg.cancel_chain_window_ticks = 60;
        dg.grant_sword_intent_bps(6_000);
        let vdg =
            format_boss_pantheon_hud(&dg, BossMartialStyleId::DuguJiujian.profile(), UiLocale::Zh);
        assert_eq!(vdg.sword_intent_pct, 60);
        assert!(vdg.nine_break_badge.contains("破剑式"));
        assert!(vdg.nine_break_badge.contains("×3"));

        // 3. Verify contextual `[V]` secret-clue, puzzle, entrance & interior prompts without spoiling Hidden realms
        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
        let realm = SecretRealmId::SongImperialFloodVault;
        let spec = realm.spec();
        sim.active_region = spec.region;

        // Near Clue 0: shows `[V]` clue prompt with ZERO realm-name spoiler
        sim.player.x_mm = spec.clues[0].x_mm;
        sim.player.z_mm = spec.clues[0].z_mm;
        let clue_p = resolve_secret_dungeon_hud_prompt(&sim, UiLocale::Zh)
            .expect("expected contextual clue prompt near Clue 0");
        assert!(clue_p.body.contains("[V]"));
        assert!(!clue_p.body.contains(spec.name_zh));

        // Near Entrance while Hidden: sealed environmental hint only, zero realm-name spoiler
        sim.player.x_mm = spec.entrance_x_mm;
        sim.player.z_mm = spec.entrance_z_mm;
        let hid_p = resolve_secret_dungeon_hud_prompt(&sim, UiLocale::Zh)
            .expect("expected subtle sealed hint near Hidden entrance");
        assert!(!hid_p.body.contains(spec.name_zh));

        // Reveal & advance puzzle step 0 -> shows `[V]` multi-step puzzle prompt with next step
        fn do_sd(sim: &mut SimWorld, act: SecretDungeonIntent) {
            sim.step(PlayerIntent {
                secret_dungeon_action: Some(act),
                ..Default::default()
            });
        }
        do_sd(
            &mut sim,
            SecretDungeonIntent::InspectSecretClue {
                realm: realm as u8,
                clue_idx: 0,
            },
        );
        do_sd(
            &mut sim,
            SecretDungeonIntent::InspectSecretClue {
                realm: realm as u8,
                clue_idx: 1,
            },
        );
        let rev_p = resolve_secret_dungeon_hud_prompt(&sim, UiLocale::Zh)
            .expect("expected puzzle prompt when Revealed");
        assert!(rev_p.body.contains("[V]") && rev_p.body.contains(spec.puzzle_kind.label_zh()));

        // Solve puzzle -> Unsealed -> Enter -> Interior multi-level B1 status prompt!
        for step_i in 0..spec.puzzle_step_count {
            do_sd(
                &mut sim,
                SecretDungeonIntent::TriggerSecretPuzzleStep {
                    realm: realm as u8,
                    step_code: spec.puzzle_sequence[usize::from(step_i)],
                },
            );
        }
        let uns_p = resolve_secret_dungeon_hud_prompt(&sim, UiLocale::Zh)
            .expect("expected enter prompt when Unsealed");
        assert!(uns_p.body.contains(spec.name_zh));

        do_sd(&mut sim, SecretDungeonIntent::EnterSecretRealm(realm as u8));
        let in_p = resolve_secret_dungeon_hud_prompt(&sim, UiLocale::Zh)
            .expect("expected active interior status prompt inside secret realm");
        assert!(in_p.inside_realm);
        assert!(in_p.badge.contains("B1"));
        assert!(in_p.body.contains(spec.name_zh));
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
// wider than the map block. Reserve a shared column for both titles
// strictly clear of top-left (`<= 455 px` at `1280` virtual width => `35.55%`)
// and top-right minimap (`>= 1116 px` => `87.19%`).
pub(crate) const SHOWCASE_COLUMN_LEFT: f32 = 36.2;
pub(crate) const SHOWCASE_COLUMN_WIDTH: f32 = 37.6;

/// Deterministic top-bar bounding-box layout separating top-center boss cards
/// (`HudBossWrap` + `HudBossPantheonWrap`) cleanly from top-left location/clock
/// (`x = 30..455 px`, `y = 21..88 px`), top-center compass (`y = 8..42 px`),
/// top-center caption (`y = 18..46 px`), and top-right minimap (`x >= virtual_w - 164 px`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopBossHudLayout {
    pub left_px: f32,
    pub width_px: f32,
    pub boss_top_px: f32,
    pub pantheon_top_px: f32,
}

/// Top-left HUD heading (`hud/journey.rs`) right bound in virtual UI pixels (`30 + 43 + 12 + 370`).
pub(crate) const TOP_LEFT_HUD_MAX_RIGHT_PX: f32 = 455.0;
/// Top-left HUD heading (`hud/journey.rs`) bottom bound in virtual UI pixels (`21 + 67`).
pub(crate) const TOP_LEFT_HUD_BOTTOM_PX: f32 = 88.0;
/// Top-right minimap (`hud/map.rs`) reserved horizontal margin from right viewport edge (`20 + 144`).
pub(crate) const TOP_RIGHT_MINIMAP_RESERVED_PX: f32 = 164.0;
/// Height budget reserved for `HudBossWrap` (~78 px rendered height) + 10 px vertical gap
/// before `HudBossPantheonWrap` (`54 + 88 = 142 px >= 136 px`, zero vertical card fusion!).
pub(crate) const HUD_BOSS_WRAP_VERTICAL_SPAN_PX: f32 = 88.0;

/// Computes collision-free virtual-pixel placement for `HudBossWrap` and `HudBossPantheonWrap`
/// across all aspect ratios (`640x360`..`3840x2160`, including `1920x1080` @ `1280` virtual width).
#[must_use]
pub fn compute_top_boss_hud_layout(virtual_w: f32, show_caption: bool) -> TopBossHudLayout {
    let vw = if virtual_w.is_finite() && virtual_w > 320.0 {
        virtual_w
    } else {
        1280.0
    };
    let safe_left = TOP_LEFT_HUD_MAX_RIGHT_PX + 13.0; // 468.0 px (>= 13 px gap from top-left heading)
    let safe_right = (vw - TOP_RIGHT_MINIMAP_RESERVED_PX - 16.0).max(safe_left);
    let band_w = safe_right - safe_left;

    if band_w >= 320.0 {
        // Fits cleanly between top-left heading and top-right minimap on the top band!
        let width_px = band_w.min(420.0);
        let centered_left = (vw - width_px) * 0.5;
        let left_px = centered_left.clamp(safe_left, (safe_right - width_px).max(safe_left));
        let boss_top_px = if show_caption { 54.0 } else { 46.0 };
        TopBossHudLayout {
            left_px,
            width_px,
            boss_top_px,
            pantheon_top_px: boss_top_px + HUD_BOSS_WRAP_VERTICAL_SPAN_PX,
        }
    } else {
        // Compact/narrow viewport: drop below the top-left heading band (`y = 96 px > 88 px`)
        // so zero overlap occurs even on 640x360 or narrow 4:3 windows!
        let max_w = (vw - TOP_RIGHT_MINIMAP_RESERVED_PX - 36.0).max(260.0);
        let width_px = max_w.min(400.0);
        let left_px = ((vw - width_px) * 0.5).clamp(20.0, (vw - width_px - 20.0).max(20.0));
        let boss_top_px = TOP_LEFT_HUD_BOTTOM_PX + 8.0;
        TopBossHudLayout {
            left_px,
            width_px,
            boss_top_px,
            pantheon_top_px: boss_top_px + HUD_BOSS_WRAP_VERTICAL_SPAN_PX,
        }
    }
}

/// Wave-25 (`W25-2`): Enforces zero top-bar HUD overlap between top-left clock/heading,
/// top-center caption/compass, `HudBossWrap`, `HudBossPantheonWrap`, and top-right minimap
/// dynamically across all window aspect ratios and UI scales.
#[allow(clippy::type_complexity)]
fn sync_w25_top_bar_hud_clearance(
    primary_window: Option<Single<&Window, With<bevy::window::PrimaryWindow>>>,
    ui_scale: Option<Res<UiScale>>,
    caption_wrap_q: Query<
        &Visibility,
        (
            With<target::HudCaptionWrap>,
            Without<HudBossWrap>,
            Without<HudBossPantheonWrap>,
        ),
    >,
    mut boss_wrap_q: Query<&mut Node, (With<HudBossWrap>, Without<HudBossPantheonWrap>)>,
    mut pantheon_wrap_q: Query<&mut Node, (With<HudBossPantheonWrap>, Without<HudBossWrap>)>,
) {
    let scale = ui_scale
        .as_deref()
        .map(|s| s.0)
        .filter(|s| s.is_finite() && *s > 0.1)
        .unwrap_or(1.0);
    let virtual_w = primary_window
        .as_deref()
        .map(|w| w.width() / scale)
        .unwrap_or(1280.0);
    let caption_on = caption_wrap_q.iter().any(|v| *v != Visibility::Hidden);
    let layout = compute_top_boss_hud_layout(virtual_w, caption_on);

    if let Ok(mut node) = boss_wrap_q.single_mut() {
        let want_left = Val::Px(layout.left_px);
        let want_width = Val::Px(layout.width_px);
        let want_top = Val::Px(layout.boss_top_px);
        if node.left != want_left {
            node.left = want_left;
        }
        if node.margin != UiRect::ZERO {
            node.margin = UiRect::ZERO;
        }
        if node.width != want_width {
            node.width = want_width;
        }
        if node.top != want_top {
            node.top = want_top;
        }
    }
    if let Ok(mut node) = pantheon_wrap_q.single_mut() {
        let want_left = Val::Px(layout.left_px);
        let want_width = Val::Px(layout.width_px);
        let want_top = Val::Px(layout.pantheon_top_px);
        if node.left != want_left {
            node.left = want_left;
        }
        if node.margin != UiRect::ZERO {
            node.margin = UiRect::ZERO;
        }
        if node.width != want_width {
            node.width = want_width;
        }
        if node.top != want_top {
            node.top = want_top;
        }
    }
}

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
            spawn_w22_boss_pantheon_and_secret_hud(root, &palette, show_caption);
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
        update_w22_boss_pantheon_and_secret_hud,
        sync_w25_top_bar_hud_clearance,
        bearing::update,
        update_options_btn_label,
    )
        .chain()
}

// =============================================================================
// Wave-22 (`W22-6`): Boss 3-Phase Pips, `剑意` Meter, 9-Break Badge, `64剑万剑归宗`
// Phase Tag & Contextual Secret-Realm `[V]` Clue / Puzzle / Interior HUD
// =============================================================================

#[derive(Component)]
pub struct HudBossPantheonWrap;
#[derive(Component)]
pub struct HudBossPhasePipsText;
#[derive(Component)]
pub struct HudBossStyleTagText;
#[derive(Component)]
pub struct HudBossNineBreakBadge;
#[derive(Component)]
pub struct HudBossDomainPhaseTag;
#[derive(Component)]
pub struct HudBossSwordIntentFill;
#[derive(Component)]
pub struct HudBossSwordIntentPct;
#[derive(Component)]
pub struct HudSecretPromptWrap;
#[derive(Component)]
pub struct HudSecretPromptBadge;
#[derive(Component)]
pub struct HudSecretPromptText;

/// Pure deterministic HUD descriptor for any active Legend/Pantheon boss domain state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BossPantheonHudView {
    pub phase_pips: String,
    pub style_label: String,
    pub nine_break_badge: String,
    pub domain_phase_tag: String,
    pub sword_intent_pct: u8,
    pub time_freeze_active: bool,
    pub mandala_swords: u8,
}

/// Formats Boss 3-Phase Pips (`■■□`), `剑意` percentage, active `9-Break` (`破剑式`) badge,
/// and `64剑万剑归宗` / `凝时剑域` phase tag from `BossPhaseDomainState` + `BossStyleProfile`.
pub fn format_boss_pantheon_hud(
    domain: &BossPhaseDomainState,
    profile: &BossStyleProfile,
    locale: jianghu_core::UiLocale,
) -> BossPantheonHudView {
    let total = usize::from(domain.phase_pips_total.clamp(1, 5));
    let rem = usize::from(domain.phase_pips_remaining).min(total);
    let mut phase_pips = String::with_capacity(total * 4);
    for i in 0..total {
        if i > 0 {
            phase_pips.push(' ');
        }
        phase_pips.push(if i < rem { '■' } else { '□' });
    }

    let style_label = match locale {
        jianghu_core::UiLocale::Zh => profile.name_zh.to_owned(),
        jianghu_core::UiLocale::En => profile.name_en.to_owned(),
        jianghu_core::UiLocale::Bilingual => format!("{} · {}", profile.name_zh, profile.name_en),
    };

    let break_base = domain.nine_break_active_kind.label_zh();
    let nine_break_badge = if domain.cancel_chain_mult > 1 && domain.cancel_chain_window_ticks > 0 {
        format!("{break_base} ×{}", domain.cancel_chain_mult)
    } else if matches!(domain.nine_break_active_kind, NineBreakKind::ZongJue)
        && domain.sword_intent_bps >= 8_000
    {
        format!("{break_base} · 极境")
    } else {
        break_base.to_owned()
    };

    let time_freeze_active = domain.time_freeze_ticks > 0;
    let domain_phase_tag = if domain.mandala_stage != MandalaStage::Inactive {
        let base_stage = domain.mandala_stage.label_zh();
        if domain.mandala_stage.is_phase3_mandala() && domain.mandala_active_swords > 0 {
            if time_freeze_active {
                format!(
                    "{base_stage} · {}剑万剑归宗 · 凝时剑域",
                    domain.mandala_active_swords
                )
            } else {
                format!("{base_stage} · {}剑万剑归宗", domain.mandala_active_swords)
            }
        } else if domain.mandala_active_swords > 0 {
            format!("{base_stage} · {}剑", domain.mandala_active_swords)
        } else {
            base_stage.to_owned()
        }
    } else if time_freeze_active {
        if domain.dilation_bps <= 1_500 {
            "凝时剑域".to_owned()
        } else {
            "识破 · 凌波残影".to_owned()
        }
    } else {
        match locale {
            jianghu_core::UiLocale::Zh => profile.weapon_visual.label_zh().to_owned(),
            _ => format!(
                "{} · P{}/{}",
                profile.weapon_visual.label_zh(),
                total.saturating_sub(rem).saturating_add(1).min(total),
                total
            ),
        }
    };

    let sword_intent_pct = ((u32::from(domain.sword_intent_bps) + 50) / 100).min(100) as u8;

    BossPantheonHudView {
        phase_pips,
        style_label,
        nine_break_badge,
        domain_phase_tag,
        sword_intent_pct,
        time_freeze_active,
        mandala_swords: domain.mandala_active_swords,
    }
}

/// Pure contextual `[V]` clue, multi-step puzzle, or active subterranean secret-realm HUD status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretDungeonHudPrompt {
    pub badge: String,
    pub body: String,
    pub stage: DiscoveryStage,
    pub inside_realm: bool,
}

/// Resolves the active contextual Wave-22 secret-realm HUD status pill strictly from
/// `SimWorld::secret_dungeon_snapshots()`, active interior state & player proximity (zero spoilers
/// when `Hidden` or inspecting raw clues!).
pub fn resolve_secret_dungeon_hud_prompt(
    sim: &jianghu_sim::SimWorld,
    locale: jianghu_core::UiLocale,
) -> Option<SecretDungeonHudPrompt> {
    let snapshots = sim.secret_dungeon_snapshots();
    if let Some(active_realm) = sim.secret_dungeons.active_realm
        && let Some(layout) = sim.active_secret_realm_layout()
    {
        let spec = active_realm.spec();
        let snap = snapshots[active_realm.index()];
        let cur_room = layout
            .rooms
            .get(usize::from(sim.secret_dungeons.active_room_idx));
        let room_lbl = cur_room.map_or("秘境深处", |r| r.role.label_zh());
        let floor_tag = if spec.floor_count > 1 {
            format!(
                "{} · B{}",
                spec.archetype.label_zh(),
                sim.secret_dungeons.active_floor_level + 1
            )
        } else {
            spec.archetype.label_zh().to_owned()
        };
        let alc_done = snap.looted_alcoves_mask.count_ones() as usize;
        let alc_total = layout.alcoves.len();
        let lev_done = snap.shortcut_levers_mask.count_ones() as usize;
        let lev_total = layout.shortcut_levers.len();
        let body = if locale == jianghu_core::UiLocale::Zh {
            format!(
                "{} · {} · 秘匣 {}/{} · 捷径 {}/{} · [V] 交互/离境",
                snap.name_zh, room_lbl, alc_done, alc_total, lev_done, lev_total
            )
        } else {
            format!(
                "{} · {} · Alcoves {}/{} · Shortcuts {}/{} · [V]",
                snap.name_zh, room_lbl, alc_done, alc_total, lev_done, lev_total
            )
        };
        return Some(SecretDungeonHudPrompt {
            badge: floor_tag,
            body,
            stage: snap.stage,
            inside_realm: true,
        });
    }

    let px = i64::from(sim.player.x_mm);
    let pz = i64::from(sim.player.z_mm);
    const ENTRANCE_RADIUS2: i64 = 14_000 * 14_000;
    const CLUE_RADIUS2: i64 = 9_000 * 9_000;

    // 1. Check nearby subtle environmental clues (highest priority when uninspected!)
    let mut best_clue: Option<(i64, usize, u8)> = None;
    for (idx, snap) in snapshots.iter().enumerate() {
        if snap.region != sim.active_region || snap.stage >= DiscoveryStage::Revealed {
            continue;
        }
        let spec = snap.realm.spec();
        let mask = sim
            .secret_dungeons
            .progress(snap.realm)
            .clues_inspected_mask;
        for clue in &spec.clues {
            if (mask & (1u8 << clue.clue_idx.min(1))) != 0 {
                continue;
            }
            let dx = px - i64::from(clue.x_mm);
            let dz = pz - i64::from(clue.z_mm);
            let d2 = dx * dx + dz * dz;
            if d2 <= CLUE_RADIUS2 && best_clue.is_none_or(|(bd, _, _)| d2 < bd) {
                best_clue = Some((d2, idx, clue.clue_idx));
            }
        }
    }
    if let Some((_, idx, clue_idx)) = best_clue {
        let snap = snapshots[idx];
        let spec = snap.realm.spec();
        let clue = spec.clues[usize::from(clue_idx.min(1))];
        let badge = if locale == jianghu_core::UiLocale::Zh {
            format!("异象线索 {}/{}", snap.clues_found, snap.clues_total)
        } else {
            format!("Clue {}/{}", snap.clues_found, snap.clues_total)
        };
        let body = format!(
            "[V] 查探异象 · {}（{}）",
            clue.tell.label_zh(),
            clue.label_zh
        );
        return Some(SecretDungeonHudPrompt {
            badge,
            body,
            stage: snap.stage,
            inside_realm: false,
        });
    }

    // 2. Check nearby concealed secret entrance (`Hidden -> Clued -> Revealed -> Unsealed`)
    let mut best_ent: Option<(i64, usize)> = None;
    for (idx, snap) in snapshots.iter().enumerate() {
        if snap.region != sim.active_region {
            continue;
        }
        let dx = px - i64::from(snap.entrance_x_mm);
        let dz = pz - i64::from(snap.entrance_z_mm);
        let d2 = dx * dx + dz * dz;
        if d2 <= ENTRANCE_RADIUS2 && best_ent.is_none_or(|(bd, _)| d2 < bd) {
            best_ent = Some((d2, idx));
        }
    }
    let (_, idx) = best_ent?;
    let snap = snapshots[idx];
    let spec = snap.realm.spec();
    let (badge, body) = match snap.stage {
        DiscoveryStage::Hidden => (
            "异象微澜".to_owned(),
            format!(
                "{}（线索 {}/{}）",
                snap.entrance_kind.sealed_hint_zh(),
                snap.clues_found,
                snap.clues_total
            ),
        ),
        DiscoveryStage::Clued => (
            format!("初得端倪 {}/{}", snap.clues_found, snap.clues_total),
            format!("{} · 续查四周异象以显露机关", snap.entrance_kind.label_zh()),
        ),
        DiscoveryStage::Revealed => {
            let next_lbl = spec
                .expected_puzzle_step(snap.puzzle_steps_completed)
                .map_or("启封秘门", |code| snap.puzzle_kind.step_label_zh(code));
            (
                format!(
                    "机关 {}/{}",
                    snap.puzzle_steps_completed, snap.puzzle_steps_total
                ),
                format!("[V] {} · 下一步：{}", snap.puzzle_kind.label_zh(), next_lbl),
            )
        }
        DiscoveryStage::Unsealed => (
            snap.archetype.label_zh().to_owned(),
            format!("[V] 踏入秘境 · {}（{}）", snap.name_zh, snap.subtitle_zh),
        ),
    };
    Some(SecretDungeonHudPrompt {
        badge,
        body,
        stage: snap.stage,
        inside_realm: false,
    })
}

fn spawn_w22_boss_pantheon_and_secret_hud(
    root: &mut ChildSpawnerCommands,
    palette: &Palette,
    show_caption: bool,
) {
    let font = palette.title.clone();
    let ui_font = palette.ui.clone();
    let shadow = ink_shadow();
    let init_layout = compute_top_boss_hud_layout(1280.0, show_caption);

    // 1. Song-ink Boss Pantheon Domain Strip (3-Phase Pips, `剑意` bar, 9-Break badge, `64剑万剑归宗` tag)
    root.spawn((
        HudBossPantheonWrap,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(init_layout.pantheon_top_px),
            left: Val::Px(init_layout.left_px),
            margin: UiRect::ZERO,
            width: Val::Px(init_layout.width_px),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            border: UiRect::all(Val::Px(0.9)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.020, 0.028, 0.038, 0.80)),
        BorderColor::all(Color::srgba(0.86, 0.72, 0.42, 0.44)),
        Visibility::Hidden,
    ))
    .with_children(|strip| {
        // Row 1: Phase Pips (`■ ■ □`) + Martial Style + Active 9-Break Badge + Mandala/Domain Phase Tag
        strip
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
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
                        HudBossPhasePipsText,
                        Text::new("■ ■ ■"),
                        font_px(&ui_font, 10.5),
                        TextColor(Color::srgb(0.96, 0.74, 0.34)),
                        shadow,
                    ));
                    left.spawn((
                        HudBossStyleTagText,
                        Text::new(""),
                        font_px(&font, 10.6),
                        TextColor(CREAM),
                        shadow,
                    ));
                });
                row.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                border: UiRect::all(Val::Px(0.8)),
                                border_radius: BorderRadius::all(Val::Px(2.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.10, 0.24, 0.22, 0.88)),
                            BorderColor::all(Color::srgba(0.42, 0.86, 0.76, 0.68)),
                        ))
                        .with_children(|nb| {
                            nb.spawn((
                                HudBossNineBreakBadge,
                                Text::new("破剑式 · 断锋"),
                                font_px(&ui_font, 9.2),
                                TextColor(Color::srgb(0.76, 0.96, 0.90)),
                            ));
                        });
                    right.spawn((
                        HudBossDomainPhaseTag,
                        Text::new(""),
                        font_px(&ui_font, 9.6),
                        TextColor(Color::srgb(0.98, 0.84, 0.48)),
                        shadow,
                    ));
                });
            });

        // Row 2: `剑意` (Sword Intent) Meter Track + Fill + Percentage Readout
        strip
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|bar_row| {
                bar_row.spawn((
                    Text::new("剑意"),
                    font_px(&font, 9.8),
                    TextColor(Color::srgb(0.68, 0.92, 0.86)),
                    shadow,
                ));
                bar_row
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            height: Val::Px(5.0),
                            border: UiRect::all(Val::Px(0.7)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.08, 0.09, 0.90)),
                        BorderColor::all(Color::srgba(0.42, 0.82, 0.74, 0.42)),
                    ))
                    .with_children(|trk| {
                        trk.spawn((
                            HudBossSwordIntentFill,
                            Node {
                                width: Val::Percent(0.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.36, 0.88, 0.78)),
                        ));
                    });
                bar_row.spawn((
                    HudBossSwordIntentPct,
                    Text::new("0%"),
                    font_px(&ui_font, 9.4),
                    TextColor(Color::srgb(0.90, 0.94, 0.90)),
                    shadow,
                ));
            });
    });

    // 2. Contextual Secret-Clue / Multi-Step Puzzle / Active Subterranean Realm Prompt Pill
    root.spawn((
        HudSecretPromptWrap,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(74.0),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-220.0)),
            width: Val::Px(440.0),
            padding: UiRect::axes(Val::Px(11.0), Val::Px(5.0)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.028, 0.042, 0.044, 0.82)),
        BorderColor::all(Color::srgba(0.46, 0.78, 0.68, 0.56)),
        Visibility::Hidden,
    ))
    .with_children(|pill| {
        pill.spawn((
            Node {
                padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                border: UiRect::all(Val::Px(0.8)),
                border_radius: BorderRadius::all(Val::Px(2.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.14, 0.34, 0.30, 0.92)),
            BorderColor::all(Color::srgba(0.68, 0.88, 0.78, 0.64)),
        ))
        .with_children(|bdg| {
            bdg.spawn((
                HudSecretPromptBadge,
                Text::new(""),
                font_px(&ui_font, 9.2),
                TextColor(Color::srgb(0.92, 0.96, 0.88)),
            ));
        });
        pill.spawn((
            HudSecretPromptText,
            Text::new(""),
            font_px(&font, 11.0),
            TextColor(CREAM),
            shadow,
        ));
    });
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct BossHudCacheKey {
    style_id: u8,
    pips_total: u8,
    pips_remaining: u8,
    sword_intent_bps: u16,
    cancel_chain_mult: u8,
    cancel_window_active: bool,
    mandala_stage: u8,
    mandala_swords: u8,
    time_freeze_active: bool,
    nine_break_kind: u16,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct SecretHudCacheKey {
    inside_realm: bool,
    realm_id: u8,
    room_idx: u8,
    floor_level: u8,
    stage: u8,
    clues_mask: u8,
    puzzle_steps: u8,
    progress_bits: u8,
    bucket_x: i32,
    bucket_z: i32,
}

/// Compact stack-only key caching W22 Boss Pantheon & Secret Prompt HUD inputs so steady-state
/// frames perform ZERO heap allocations (`0` `String`s, `0` `Vec`s).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct W22HudFrameCache {
    initialized: bool,
    locale: jianghu_core::UiLocale,
    boss_key: Option<BossHudCacheKey>,
    secret_key: Option<SecretHudCacheKey>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_w22_boss_pantheon_and_secret_hud(
    sim_res: Res<SimRes>,
    locale: Res<ActiveUiLocale>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    mut cache: Local<W22HudFrameCache>,
    mut boss_wrap_q: Query<
        &mut Visibility,
        (With<HudBossPantheonWrap>, Without<HudSecretPromptWrap>),
    >,
    mut secret_wrap_q: Query<
        &mut Visibility,
        (With<HudSecretPromptWrap>, Without<HudBossPantheonWrap>),
    >,
    mut intent_fill_q: Query<(&mut Node, &mut BackgroundColor), With<HudBossSwordIntentFill>>,
    mut texts_q: Query<(
        &mut Text,
        &mut TextColor,
        Option<&HudBossPhasePipsText>,
        Option<&HudBossStyleTagText>,
        Option<&HudBossNineBreakBadge>,
        Option<&HudBossDomainPhaseTag>,
        Option<&HudBossSwordIntentPct>,
        Option<&HudSecretPromptBadge>,
        Option<&HudSecretPromptText>,
    )>,
) {
    let sim = &sim_res.0;
    let suppress_boss = drawer.open
        || world_map.open
        || sim.agents.tier0_count >= 500
        || sim.player.floor_level > 0;
    let boss_raw = if suppress_boss {
        None
    } else {
        sim.wuxia_gauntlet
            .active_domain_state()
            .zip(sim.wuxia_gauntlet.active_style_profile())
    };
    let boss_key = boss_raw.map(|(d, _)| BossHudCacheKey {
        style_id: d.style_id as u8,
        pips_total: d.phase_pips_total,
        pips_remaining: d.phase_pips_remaining,
        sword_intent_bps: d.sword_intent_bps,
        cancel_chain_mult: d.cancel_chain_mult,
        cancel_window_active: d.cancel_chain_window_ticks > 0,
        mandala_stage: d.mandala_stage as u8,
        mandala_swords: d.mandala_active_swords,
        time_freeze_active: d.time_freeze_ticks > 0,
        nine_break_kind: d.nine_break_active_kind as u16,
    });

    let suppress_secret = drawer.open || world_map.open;
    let secret_key = if suppress_secret {
        None
    } else if let Some(ar) = sim.secret_dungeons.active_realm {
        let p = sim.secret_dungeons.progress(ar);
        Some(SecretHudCacheKey {
            inside_realm: true,
            realm_id: ar as u8,
            room_idx: sim.secret_dungeons.active_room_idx,
            floor_level: sim.secret_dungeons.active_floor_level,
            stage: p.stage as u8,
            clues_mask: p.clues_inspected_mask,
            puzzle_steps: p.puzzle_steps_completed,
            progress_bits: p.shortcut_levers_mask ^ p.looted_alcoves_mask.rotate_left(4),
            bucket_x: 0,
            bucket_z: 0,
        })
    } else {
        // Quantize player position to 500 mm buckets + region/progress masks for zero-alloc dirty check
        let mut nearby_id = 255u8;
        let mut nearby_mask = 0u8;
        let mut nearby_step = 0u8;
        let mut nearby_stage = 0u8;
        let px = i64::from(sim.player.x_mm);
        let pz = i64::from(sim.player.z_mm);
        for spec in &jianghu_world::SECRET_REALM_SPECS {
            if spec.region != sim.active_region {
                continue;
            }
            let dx = px - i64::from(spec.entrance_x_mm);
            let dz = pz - i64::from(spec.entrance_z_mm);
            let near_ent = dx * dx + dz * dz <= 14_000 * 14_000;
            let near_clue = spec.clues.iter().any(|c| {
                let cdx = px - i64::from(c.x_mm);
                let cdz = pz - i64::from(c.z_mm);
                cdx * cdx + cdz * cdz <= 9_000 * 9_000
            });
            if near_ent || near_clue {
                let p = sim.secret_dungeons.progress(spec.id);
                nearby_id = spec.id as u8;
                nearby_stage = p.stage as u8;
                nearby_mask = p.clues_inspected_mask;
                nearby_step = p.puzzle_steps_completed;
                break;
            }
        }
        if nearby_id == 255 {
            None
        } else {
            Some(SecretHudCacheKey {
                inside_realm: false,
                realm_id: nearby_id,
                room_idx: 0,
                floor_level: 0,
                stage: nearby_stage,
                clues_mask: nearby_mask,
                puzzle_steps: nearby_step,
                progress_bits: sim.active_region as u8,
                bucket_x: sim.player.x_mm / 500,
                bucket_z: sim.player.z_mm / 500,
            })
        }
    };

    let next_cache = W22HudFrameCache {
        initialized: true,
        locale: locale.0,
        boss_key,
        secret_key,
    };
    if *cache == next_cache {
        return;
    }
    *cache = next_cache;

    let boss_view =
        boss_raw.map(|(domain, profile)| format_boss_pantheon_hud(&domain, profile, locale.0));

    if let Ok(mut bv) = boss_wrap_q.single_mut() {
        let want = if boss_view.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *bv != want {
            *bv = want;
        }
    }

    if let Some(ref view) = boss_view
        && let Ok((mut fill_node, mut fill_bg)) = intent_fill_q.single_mut()
    {
        fill_node.width = Val::Percent(f32::from(view.sword_intent_pct));
        fill_bg.0 = if view.sword_intent_pct >= 80 {
            Color::srgb(0.98, 0.80, 0.34)
        } else {
            Color::srgb(0.36, 0.88, 0.78)
        };
    }

    let secret_prompt = if secret_key.is_some() {
        resolve_secret_dungeon_hud_prompt(sim, locale.0)
    } else {
        None
    };
    if let Ok(mut sv) = secret_wrap_q.single_mut() {
        let want = if secret_prompt.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *sv != want {
            *sv = want;
        }
    }

    if boss_view.is_none() && secret_prompt.is_none() {
        return;
    }

    let mut pct_buf = [0u8; 4];
    for (mut txt, mut col, pips, style, nine_break, domain_tag, intent_pct, sec_badge, sec_text) in
        &mut texts_q
    {
        if let Some(ref view) = boss_view {
            if pips.is_some() {
                set_text_if_changed(&mut txt, &view.phase_pips);
                continue;
            }
            if style.is_some() {
                set_text_if_changed(&mut txt, &view.style_label);
                continue;
            }
            if nine_break.is_some() {
                set_text_if_changed(&mut txt, &view.nine_break_badge);
                continue;
            }
            if domain_tag.is_some() {
                set_text_if_changed(&mut txt, &view.domain_phase_tag);
                col.0 = if view.time_freeze_active {
                    Color::srgb(0.54, 0.96, 0.98)
                } else {
                    Color::srgb(0.98, 0.84, 0.48)
                };
                continue;
            }
            if intent_pct.is_some() {
                let pct_str = fmt_u8_pct(view.sword_intent_pct, &mut pct_buf);
                set_text_if_changed(&mut txt, pct_str);
                continue;
            }
        }
        if let Some(ref sp) = secret_prompt {
            if sec_badge.is_some() {
                set_text_if_changed(&mut txt, &sp.badge);
                continue;
            }
            if sec_text.is_some() {
                set_text_if_changed(&mut txt, &sp.body);
            }
        }
    }
}

/// Zero-allocation stack formatter for `0..=100` percentage labels (`"0%"`..`"100%"`).
#[inline]
fn fmt_u8_pct(val: u8, buf: &mut [u8; 4]) -> &str {
    let v = val.min(100);
    let len = if v >= 100 {
        buf[0] = b'1';
        buf[1] = b'0';
        buf[2] = b'0';
        buf[3] = b'%';
        4
    } else if v >= 10 {
        buf[0] = b'0' + (v / 10);
        buf[1] = b'0' + (v % 10);
        buf[2] = b'%';
        3
    } else {
        buf[0] = b'0' + v;
        buf[1] = b'%';
        2
    };
    std::str::from_utf8(&buf[..len]).unwrap_or("0%")
}
