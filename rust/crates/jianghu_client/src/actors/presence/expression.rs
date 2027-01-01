//! HM08 expressions. Blink, cheek and brow actions are independent of
//! speech. The imported Smile and Sneer both open the jaw, even with
//! TalkOpen set to zero.
use super::{Presence, blink};
use crate::{SimRes, confectionery::performance::Performer, sku_anim_sfx::SkuAnimStateCache};
use bevy::prelude::*;
use jianghu_core::ActivityKind;
use jianghu_sim::SimWorld;

type Weights = [f32; 10];

// The lower lip travels 32.8 mm on TalkOpen and another 12.9 on Sneer.
// Exhale once through contact and relax before returning to guard.
fn strike(phase: f32) -> Weights {
    let pulse = (1. - (phase - 0.48).abs() * 3.6).clamp(0., 1.);
    let air = pulse * pulse * (3. - 2. * pulse);
    let mut w = [0.; 10];
    w[2] = 0.115 * air;
    w[4] = 0.31 + 0.19 * air;
    w[7] = 0.10 * air;
    w
}

fn traveller(sim: &SimWorld) -> Weights {
    let p = &sim.player;
    let t = sim.tick as f32 / 60.;
    let mut w = [0.; 10];
    if p.action_ticks > 0 || p.ultimate_iframe_ticks > 0 {
        let phase = if p.action_ticks > 0 {
            1. - f32::from(p.action_ticks) / f32::from(p.action_total.max(1))
        } else {
            1.
        };
        w = strike(phase);
    } else if matches!(
        p.active_activity,
        ActivityKind::Greeting
            | ActivityKind::Chatting
            | ActivityKind::Humor
            | ActivityKind::Purchased
    ) {
        let reply = matches!(
            p.active_activity,
            ActivityKind::Chatting | ActivityKind::Humor
        );
        w[1] = if reply { 0.35 } else { 0.15 };
        w[8] = 0.24;
        w[3] = 0.14;
        if reply {
            w[2] = 0.23 * (t * 8.4).sin().max(0.);
        }
    } else if p.hp * 100 < p.max_hp.max(1) * 35 {
        w[6] = 0.21;
        w[4] = 0.29;
    } else if p.guard_ticks > 0 || p.dash_ticks > 0 || sim.deck.charging {
        w[4] = 0.25;
        w[8] = 0.047;
    } else {
        w[4] = 0.074;
        w[8] = 0.071 + 0.022 * (t * 0.7).sin();
    }
    w[0] = blink(sim.tick, 0);
    w
}

/// The bow clip keys all five sets of face weights to zero. Resolve the
/// travelling character's expression after that clip has been evaluated,
/// including any counter gesture that owns the extra hand shape.
#[allow(clippy::type_complexity)]
pub(crate) fn hero(
    sim: Res<SimRes>,
    sku: Option<Res<SkuAnimStateCache>>,
    mut players: Query<
        (Entity, &mut Presence, Option<&mut Performer>),
        With<super::super::PlayerSkinnedRig>,
    >,
    kids: Query<&Children>,
    names: Query<&Name>,
    mut shapes: Query<&mut MorphWeights>,
) {
    let Ok((root, mut face, actor)) = players.single_mut() else {
        return;
    };
    let sim = &sim.0;
    let mut w = traveller(sim);
    let mut grip = 0.;
    if sim.counter.phase != jianghu_sim::sim::confection::Sale::Ready
        && let Some(mut performer) = actor
    {
        (w, grip) = performer.face(sim);
    } else if sim.player.action_ticks == 0
        && sim.player.ultimate_iframe_ticks == 0
        && let Some((act, progress, strength)) = sku
            .as_deref()
            .and_then(|s| s.active_for_protagonist(sim.tick))
    {
        let over = crate::sku_anim_sfx::eval_sku_facs10_overlay(act.anim, progress, strength);
        for (value, layer) in w.iter_mut().zip(over) {
            *value = value.max(layer).clamp(0., 1.);
        }
    }
    face.bind(root, &kids, &names, &shapes);
    face.expression(w, &mut shapes, &names, false, grip);
}

#[derive(Clone, Copy)]
pub(in crate::actors) enum Demeanour {
    Fallen,
    Attacking(f32),
    Working { alarmed: bool },
    Speaking,
    Rest,
}

pub(in crate::actors) fn resident(
    tick: u64,
    rig: &super::super::Hm08NpcRig,
    state: Demeanour,
) -> Weights {
    use Demeanour::*;
    let mut w = [0.; 10];
    match state {
        Fallen => {
            w[0] = 1.;
            return w;
        }
        Attacking(phase) => w = strike(phase),
        Working { alarmed: true } => {
            w[4] = 0.48;
            w[2] = 0.16;
        }
        Working { alarmed: false } => {
            w[1] = 0.075;
            w[3] = 0.04;
        }
        Rest | Speaking => {
            let time = tick as f32 / 60. + rig.seed_phase;
            // Carry warmth on the closed corner. A shopkeeper need not
            // mouth an endless line while waiting or walking.
            match rig.mood {
                1 => {
                    w[1] = 0.09;
                    w[3] = 0.08;
                    w[8] = 0.25;
                }
                2 => {
                    w[4] = 0.19;
                    w[8] = 0.07;
                }
                3 => {
                    w[4] = 0.34;
                    w[8] = 0.026;
                }
                4 => {
                    w[6] = 0.14;
                    w[4] = 0.07;
                }
                _ => {
                    w[8] = 0.12 + 0.04 * (time * 0.83).sin();
                    w[3] = 0.05;
                }
            }
            if matches!(state, Speaking) {
                let phrase = (time * 2.4).sin().max(0.);
                w[2] = 0.21 * (time * 8.1).sin().abs() * phrase;
                w[3] += 0.1 * phrase;
            }
        }
    }
    w[0] = blink(tick, rig.sim_idx as u64 % 419);
    w
}

#[cfg(test)]
mod tests {
    use super::super::super::Hm08NpcRig;
    use super::*;

    // Measured vertical separation of 550 and 557 on the fitted traveller,
    // in millimetres. Only the actions used for a strike or guard enter.
    fn opening(w: Weights) -> f32 {
        0.37 + 5.83 * w[1] + 32.83 * w[2] - 0.19 * w[4] - 0.73 * w[6] + 12.89 * w[7]
    }

    #[test]
    fn one_exhale_per_cut_and_a_closed_guard() {
        let values = (0..=100)
            .map(|i| opening(strike(i as f32 / 100.)))
            .collect::<Vec<_>>();
        assert!(values[0] < 0.5 && values[100] < 0.5);
        assert!((4.5..5.8).contains(&values[48]));
        assert!(values[..=48].windows(2).all(|w| w[0] <= w[1]));
        assert!(values[48..].windows(2).all(|w| w[0] >= w[1]));
    }

    #[test]
    fn dialogue_is_separate_from_a_residents_mood() {
        for mood in 0..=4 {
            let rig = Hm08NpcRig {
                sim_idx: 17,
                archetype: 1,
                mood,
                active_clip: 0,
                clip_time: 0.,
                seed_phase: 1.,
            };
            let mut speak = 0;
            for tick in 0..240 {
                let waiting = resident(tick, &rig, Demeanour::Rest);
                assert_eq!(waiting[2], 0.);
                assert!((0.1..1.).contains(&opening(waiting)));
                let reply = resident(tick, &rig, Demeanour::Speaking);
                speak += usize::from(reply[2] > 0.05);
                assert_eq!(waiting[0], reply[0]);
            }
            assert!((20..120).contains(&speak));
        }
    }
}
