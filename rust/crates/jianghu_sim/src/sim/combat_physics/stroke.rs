//! A free commit is an input edge, not a sample from a global oscillator.
//! Reconstruct just the live fighter's motion while classifying each tick into Wave-16 (`W16-1`)
//! weapon-family 4-phase `StrikePhase` windows (`Anticipation -> ActiveStrike -> FollowThrough -> CancelRecovery`).
//! Skill windows, attack tokens, damage, and counter authorization stay with their own reducers.
use super::*;
use crate::combat_style::{CombatBeatKind, StrikePhase, WeaponFamily, combat_style_spec};

const RELEASE: u8 = 14;
const RECOVERY: u8 = 10;
const CYCLE: u8 = RELEASE + RECOVERY;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Stroke {
    step: u8,
    peak: u16,
    guard: GuardStanceV2,
    technique: CompoundTechniqueKind,
    weapon: WeaponFamily,
    phase: StrikePhase,
}
impl Stroke {
    pub(super) fn hash(self, h: &mut StateHasher) {
        h.u8(self.step)
            .u32(u32::from(self.peak))
            .u8(self.guard as u8)
            .u8(self.technique as u8)
            .u8(self.weapon as u8)
            .u8(self.phase as u8);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Clock {
    /// An already authorized skill or windup takes precedence.
    Timed(u16),
    /// A live free strike can start or continue.
    Free,
    /// Can keep a guard but cannot enter or continue an ordinary cut.
    Cover,
    /// Stunned or otherwise unable to act.
    Stop,
}

pub(super) struct Sweep {
    pub guard: GuardStanceV2,
    pub technique: CompoundTechniqueKind,
    /// Published attack progress, zero on the way back.
    pub attack: u16,
    /// Travel along the pose curve, including recovery.
    pub travel: u16,
    /// Authoritative Wave-16 weapon-family 4-phase strike state for motion & blade ribbon gating.
    #[allow(dead_code)]
    pub phase: StrikePhase,
    #[allow(dead_code)]
    pub phase_progress_bps: u16,
}

fn cutting(stance: GuardStanceV2) -> bool {
    matches!(
        stance,
        GuardStanceV2::DiagonalSlash | GuardStanceV2::ZwerchhauCrossCut | GuardStanceV2::Thrust
    )
}

#[inline]
const fn beat_for_stance(stance: GuardStanceV2) -> CombatBeatKind {
    match stance {
        GuardStanceV2::Thrust => CombatBeatKind::Lunge,
        GuardStanceV2::ZwerchhauCrossCut => CombatBeatKind::Light2,
        _ => CombatBeatKind::Light1,
    }
}

/// Maps `step` (`1..=CYCLE`) onto the weapon family's proportional 4-phase `StrikePhase`
/// (`Anticipation -> ActiveStrike -> FollowThrough -> CancelRecovery`) inside the canonical
/// `RELEASE = 14 / RECOVERY = 10` AVBD cycle.
#[inline]
const fn weapon_phase_for_step(
    family: WeaponFamily,
    stance: GuardStanceV2,
    step: u8,
) -> (StrikePhase, u16) {
    if step == 0 || step > CYCLE {
        return (StrikePhase::None, 0);
    }
    let spec = combat_style_spec(family).strike(beat_for_stance(stance));
    let rel_tot = spec.release_ticks();
    let rec_tot = spec.recovery_ticks();
    let antic_raw = if rel_tot == 0 {
        5
    } else {
        (spec.anticipation_ticks as u32 * RELEASE as u32) / rel_tot as u32
    };
    let antic = if antic_raw < 3 {
        3
    } else if antic_raw > (RELEASE - 3) as u32 {
        RELEASE - 3
    } else {
        antic_raw as u8
    };
    let ft_raw = if rec_tot == 0 {
        5
    } else {
        (spec.follow_through_ticks as u32 * RECOVERY as u32) / rec_tot as u32
    };
    let ft = if ft_raw < 3 {
        3
    } else if ft_raw > (RECOVERY - 3) as u32 {
        RECOVERY - 3
    } else {
        ft_raw as u8
    };
    if step <= antic {
        let p = ((step as u32 * 10_000) / antic as u32) as u16;
        (
            StrikePhase::Anticipation,
            if p > 10_000 { 10_000 } else { p },
        )
    } else if step <= RELEASE {
        let span = (RELEASE - antic) as u32;
        let p = (((step - antic) as u32 * 10_000) / span) as u16;
        (
            StrikePhase::ActiveStrike,
            if p > 10_000 { 10_000 } else { p },
        )
    } else if step <= RELEASE + ft {
        let p = (((step - RELEASE) as u32 * 10_000) / ft as u32) as u16;
        (
            StrikePhase::FollowThrough,
            if p > 10_000 { 10_000 } else { p },
        )
    } else {
        let span = (RECOVERY - ft) as u32;
        let p = (((step - RELEASE - ft) as u32 * 10_000) / span) as u16;
        (
            StrikePhase::CancelRecovery,
            if p > 10_000 { 10_000 } else { p },
        )
    }
}

impl CombatPhysicsV2State {
    /// Returns the live 4-phase `StrikePhase` of an active Layer-A duelist slot (`0..MAX_ACTIVE_DUELISTS`).
    #[inline]
    pub(crate) fn active_stroke_phase(&self, slot: usize) -> StrikePhase {
        self.strokes
            .get(slot)
            .map_or(StrikePhase::None, |s| s.phase)
    }

    pub(super) fn swing(
        &self,
        next: &mut Stroke,
        cmd: ValidatedCombatCommand,
        agent_idx: i32,
        root: [i32; 3],
        guard: GuardStanceV2,
        clock: Clock,
    ) -> Sweep {
        let intent = cmd.intent();
        let technique = intent.compound_technique;
        let family = WeaponFamily::from_weapon_class(cmd.weapon());
        let spec = combat_style_spec(family).strike(beat_for_stance(guard));
        let plain = |phase_bps: u16| {
            let (st_phase, st_prog) = if phase_bps == 0 || !cutting(guard) {
                (StrikePhase::None, 0)
            } else {
                spec.phase_from_ratio_bps(phase_bps)
            };
            Sweep {
                guard,
                technique,
                attack: phase_bps,
                travel: phase_bps,
                phase: st_phase,
                phase_progress_bps: st_prog,
            }
        };
        *next = Stroke::default();
        if let Clock::Timed(phase_bps) = clock {
            // Preserve the exact authored clock. On recovery a fighter
            // holding the same guard need not teleport to the wind-up.
            if phase_bps != 0 && cutting(guard) && !cmd.feint_cancelled() {
                let (st_phase, _) = spec.phase_from_ratio_bps(phase_bps);
                *next = Stroke {
                    step: RELEASE,
                    peak: phase_bps,
                    guard,
                    technique,
                    weapon: family,
                    phase: st_phase,
                };
            }
            return plain(phase_bps);
        }
        if matches!(clock, Clock::Cover) {
            return Sweep {
                guard: if cutting(guard) {
                    GuardStanceV2::CenterGuard
                } else {
                    guard
                },
                technique: CompoundTechniqueKind::None,
                attack: 0,
                travel: 0,
                phase: StrikePhase::None,
                phase_progress_bps: 0,
            };
        }
        if matches!(clock, Clock::Stop) || cmd.feint_cancelled() {
            return plain(0);
        }
        let press = intent.commit_mask_u8 & CombatBodyIntent::COMMIT_BIT != 0;
        let identity = DuelistTargetPose {
            agent_idx,
            weapon: cmd.weapon(),
            root_pos_mm: root,
            ..Default::default()
        };
        let prior = &self.snapshot.duelists[..self.snapshot.active_duelist_count as usize];
        let old = prior
            .iter()
            .position(|d| identity.motion(d) == Motion::Continue)
            .map(|slot| self.strokes[slot])
            .unwrap_or_default();
        let compatible = guard == old.guard || (!press && guard == GuardStanceV2::CenterGuard);
        let mut stroke = if old.step > 0 && old.step < CYCLE && compatible {
            Stroke {
                step: old.step + 1,
                weapon: family,
                ..old
            }
        } else if press && cutting(guard) {
            Stroke {
                step: 1,
                peak: 10_000,
                guard,
                technique,
                weapon: family,
                phase: StrikePhase::Anticipation,
            }
        } else {
            return plain(0);
        };
        let (st_phase, st_prog) = weapon_phase_for_step(stroke.weapon, stroke.guard, stroke.step);
        stroke.phase = st_phase;
        if stroke.step < CYCLE {
            *next = stroke;
        }
        let active = stroke.step <= RELEASE;
        let travel = if active {
            u32::from(stroke.step) * 10_000 / u32::from(RELEASE)
        } else {
            u32::from(CYCLE - stroke.step) * u32::from(stroke.peak) / u32::from(RECOVERY)
        } as u16;
        Sweep {
            guard: stroke.guard,
            technique: stroke.technique,
            attack: if active { travel } else { 0 },
            travel,
            phase: st_phase,
            phase_progress_bps: st_prog,
        }
    }
}

impl Sweep {
    /// A tap continues to drive the free stroke after the button is
    /// released. A held button gives no new strike during recovery.
    pub(super) fn can_clank(&self, cmd: ValidatedCombatCommand, clock: Clock) -> bool {
        if cmd.feint_cancelled() || !cutting(self.guard) {
            return false;
        }
        match clock {
            Clock::Free => self.attack > 0,
            Clock::Timed(_) => cmd.intent().commit_mask_u8 & CombatBodyIntent::COMMIT_BIT != 0,
            Clock::Cover | Clock::Stop => false,
        }
    }
}
