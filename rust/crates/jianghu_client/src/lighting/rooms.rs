//! The room solution belongs to the simulated location. Shot adjustments follow
//! the playing camera, which can cross a doorway before the actor does.
use crate::{CameraRig, ShowcaseDirector, ShowcaseKind, SimRes, SotaTavernLight, framing::ViewAir};
use bevy::prelude::*;
use jianghu_sim::WeatherRegime;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CombatLens {
    #[default]
    Off,
    Sun,
    Rain,
    Tavern,
}

impl CombatLens {
    fn resolve(tour: bool, air: ViewAir, weather: WeatherRegime) -> Self {
        if !tour {
            return Self::Off;
        }
        match air {
            ViewAir::Underground => Self::Off,
            ViewAir::Room => Self::Tavern,
            ViewAir::Outdoors => match weather {
                WeatherRegime::JiangnanRain | WeatherRegime::MonsoonSquall => Self::Rain,
                _ => Self::Sun,
            },
        }
    }

    pub(crate) fn lift_ev(self) -> f32 {
        match self {
            Self::Sun => 0.42,
            Self::Rain => 0.54,
            Self::Tavern => 0.68,
            Self::Off => 0.,
        }
    }
}

/// Select once, immediately after the camera resolves. The style owner applies
/// the lens to its freshly computed values. No separate pass edits camera settings.
pub(crate) fn select_combat_lens(
    director: Option<Res<ShowcaseDirector>>,
    sim: Res<SimRes>,
    mut rig: ResMut<CameraRig>,
    mut lights: Query<(&SotaTavernLight, &mut PointLight, &mut Visibility)>,
) {
    let tour = director.is_some_and(|d| d.kind == ShowcaseKind::SotaCombatVfx);
    let lens = CombatLens::resolve(tour, rig.air, sim.0.weather.regime);
    if rig.combat_lens != lens {
        rig.combat_lens = lens;
    }
    for (lamp, mut light, mut visibility) in &mut lights {
        (light.intensity, *visibility) = if lens == CombatLens::Tavern {
            (lamp.active_intensity, Visibility::Inherited)
        } else {
            (0., Visibility::Hidden)
        };
    }
}

#[cfg(test)]
mod tests;
