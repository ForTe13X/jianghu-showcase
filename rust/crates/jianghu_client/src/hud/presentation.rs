//! A single frame decision after input and the fixed steps. Screen
//! furniture never decides for itself if a conversation has started.
use super::{ActiveUiLocale, QuickBar};
use crate::{
    CameraRig, SimRes, anatomy_hud::SongAnatomyHudState, character_ui::CharacterDrawerState,
    world_map::WorldMapState, world_render::CinemaScopeState,
};
use bevy::{prelude::*, window::PrimaryWindow};
use jianghu_sim::{SimWorld, sim::confection::Sale};

#[derive(Component, Clone, Copy, Debug)]
pub(crate) enum Panel {
    Street,
    Compass,
    ViewButton,
    Centre,
    Journal,
    Shortcuts,
    Vitals,
    QuickTools,
    Deck,
    Conversation,
}

#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Presentation {
    pub hidden: bool,
    pub serving: bool,
    pub cinema: bool,
    pub guide: bool,
    pub tools: bool,
    pub deck: bool,
    pub pad: bool,
    pub locked: bool,
    pub english: bool,
    pub ferry: bool,
    pub compact: bool,
    pub narrow_news: bool,
}

impl Presentation {
    pub fn street(&self) -> bool {
        !self.hidden && !self.serving
    }
    /// A floating label has no depth test. Keep it off cinematic
    /// portraits, even if the guide or skill deck is being inspected.
    pub fn nameplates(&self, perspective: bool) -> bool {
        self.street() && (!self.cinema || !perspective && (self.guide || self.deck))
    }
    pub fn compass(&self) -> bool {
        self.street() && (!self.cinema || self.guide)
    }
    pub fn show(&self, panel: Panel) -> bool {
        if self.hidden {
            return false;
        }
        if self.serving {
            return matches!(panel, Panel::Conversation);
        }
        match panel {
            Panel::Street => self.street(),
            Panel::Conversation => false,
            Panel::Compass => self.compass(),
            Panel::ViewButton => self.compass() && !self.pad && (!self.deck || self.guide),
            Panel::Centre => self.street(),
            Panel::Journal => self.guide,
            Panel::Shortcuts => self.street() && !self.deck && !self.guide && !self.ferry,
            Panel::Deck => self.deck,
            Panel::Vitals => self.street() && (!self.ferry || self.guide || self.deck),
            Panel::QuickTools => self.tools,
        }
    }

    pub fn key(self) -> &'static str {
        if self.pad { "SELECT" } else { "V" }
    }
}

#[derive(Default)]
pub(crate) struct Attention {
    last_skill: Option<(usize, usize)>,
    until: u64,
}

impl Attention {
    fn alert(&mut self, w: &SimWorld, bar: &QuickBar, locked: bool) -> bool {
        let skill = (w.deck.active_page, w.deck.active_slot);
        let switched = self
            .last_skill
            .replace(skill)
            .is_some_and(|old| old != skill);
        let h = &w.player;
        let triggered = switched
            || locked
            || bar.shoulder_mod != 0
            || bar.pouch_held
            || w.deck.charging
            || w.deck.empowered
            || h.guard_ticks > 0
            || h.hit_flash > 0
            || h.combo_hits > 0
            || h.in_dc_window()
            || h.dc_flash_ticks > 0
            || h.action_ticks > 0
            || h.ultimate_iframe_ticks > 0
            || w.nearest_awake_boss(18_500).is_some();
        if triggered {
            self.until = w.tick.saturating_add(150);
        }
        w.tick < self.until
    }
}

fn centre_width(design_width: f32, deck: bool) -> f32 {
    // The 337-unit deck extends 363 units from the right edge. Keep
    // text on both sides of the centre line clear of its key columns.
    let inset = if deck { 384. } else { 307. };
    (design_width - 2. * inset).clamp(300., 592.)
}

pub(crate) fn design_scale(width: f32, height: f32) -> f32 {
    // Keep the opposing corners apart. A compact layout drops the
    // secondary line if the resulting design width is still narrow.
    (height / 760.)
        .max(1.)
        .min(width / 1160.)
        .min(height / 650.)
        .clamp(0.60, 2.5)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn decide(
    sim: Res<SimRes>,
    bar: Res<QuickBar>,
    rig: Res<CameraRig>,
    locale: Res<ActiveUiLocale>,
    cinema: Res<CinemaScopeState>,
    drawer: Res<CharacterDrawerState>,
    map: Res<WorldMapState>,
    anatomy: Res<SongAnatomyHudState>,
    story: Option<Res<crate::guoman_story_ui::StoryOverlayState>>,
    mut attention: Local<Attention>,
    mut state: ResMut<Presentation>,
    mut scale: ResMut<UiScale>,
    window: Query<&Window, With<PrimaryWindow>>,
    cfg: Res<crate::LaunchConfig>,
    mut panels: Query<(&Panel, &mut Node)>,
) {
    let (width, height) = window
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((cfg.width as f32, cfg.height as f32));
    let factor = design_scale(width, height);
    if scale.0 != factor {
        scale.0 = factor;
    }
    let w = &sim.0;
    let hidden = drawer.open
        || map.open
        || cinema.hud_clean
        || anatomy.open
        || story.as_deref().is_some_and(|s| s.open);
    let serving = w.counter.phase != Sale::Ready;
    let street = !hidden && !serving;
    let ferry = w.festivals.west_pier.engaged();
    let active = attention.alert(w, &bar, rig.lock_on_active);
    let guide = street && bar.guide;
    let tools =
        street && !ferry && bar.pad && (bar.pouch_held || guide || bar.show_tools_until > w.tick);
    let deck = guide || (street && !ferry && (active || tools));
    let next = Presentation {
        hidden,
        serving,
        guide,
        ferry,
        tools,
        deck,
        cinema: cinema.active,
        pad: bar.pad,
        locked: rig.lock_on_active,
        english: locale.0 == jianghu_core::UiLocale::En,
        compact: width / factor < 1100. || height / factor < 610.,
        narrow_news: guide && centre_width(width / factor, deck) < 460.,
    };
    state.set_if_neq(next);
    for (&role, mut node) in &mut panels {
        let display = if next.show(role) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display
        }
        if matches!(role, Panel::Centre) {
            let size = centre_width(width / factor, next.deck);
            let offset = UiRect::left(px(-0.5 * size));
            if node.width != px(size) || node.margin != offset {
                node.width = px(size);
                node.margin = offset;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_talk_and_clean_view_win_over_all_held_controls() {
        let mut ui = Presentation {
            guide: true,
            tools: true,
            deck: true,
            serving: true,
            ..default()
        };
        for panel in [
            Panel::Street,
            Panel::Compass,
            Panel::ViewButton,
            Panel::Centre,
            Panel::Journal,
            Panel::Shortcuts,
            Panel::Vitals,
            Panel::Deck,
            Panel::QuickTools,
        ] {
            assert!(!ui.show(panel), "{panel:?}");
        }
        assert!(ui.show(Panel::Conversation));
        ui.hidden = true;
        assert!(!ui.show(Panel::Conversation));
        ui.serving = false;
        assert!(!ui.show(Panel::Deck));
        ui.hidden = false;
        assert!(ui.show(Panel::Journal));
        assert!(!ui.show(Panel::Shortcuts));
    }

    #[test]
    fn hud_cinema_guide_leaves_the_foreground_face_clear() {
        let mut ui = Presentation {
            cinema: true,
            guide: true,
            deck: true,
            ..default()
        };
        assert!(ui.show(Panel::Journal));
        assert!(ui.nameplates(false));
        assert!(!ui.nameplates(true));
        ui.cinema = false;
        assert!(ui.nameplates(true));
        ui.serving = true;
        assert!(!ui.nameplates(false));
        assert!(!ui.nameplates(true));
    }

    #[test]
    fn hud_corners_leave_a_clear_middle_column() {
        for (w, h) in [
            (960., 540.),
            (1280., 720.),
            (1024., 768.),
            (1600., 900.),
            (1920., 1080.),
            (2560., 1080.),
            (3840., 2160.),
        ] {
            let scale = design_scale(w, h);
            let virtual_width = w / scale;
            for (deck, reserved) in [(false, 300.), (true, 375.)] {
                let text = centre_width(virtual_width, deck);
                assert!((virtual_width - text) * 0.5 > reserved);
                assert!(text > 380.);
            }
            assert!(h / scale > 600.);
        }
    }
}
