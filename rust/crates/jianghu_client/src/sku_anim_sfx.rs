//! Wave-10 (`M118`) Per-SKU 72J/HM08 Interaction Animations & 16-Class Procedural Song Foley SFX.
//!
//! Strictly one-way read-only consumer over `SimWorld::sku_fx_ring.events_since(last_seq)`:
//!   1. `SkuAnimStateCache` + `sync_sku_anim_state` tracks bounded active per-SKU interaction
//!      envelopes for Protagonist, all 40 Qinghe residents, physical carriers, and outer citizens
//!      without mutating `SimWorld` / `StateHash` or introducing any Bevy ECS `B0001` conflict.
//!   2. 12-class HM08 + 72J upper-body kinematic & FACS evaluators (`SkuAnimClass`) with smooth
//!      C² ease-in/out envelopes and zero lower-body / foot-sliding perturbation.
//!   3. 16-class pure-Rust procedural Northern Song stereo foley synthesizers (`SkuSfxClass`)
//!      feeding BOTH live interactive (`LiveAudioBank` + `LiveSkuAudioCursor`, `<= 6` NPC voices/tick,
//!      Protagonist uncapped, `±9%` pitch jitter, distance attenuation) AND offscreen 48 kHz MP4
//!      exports (`ShowcaseAudioRecorder::record_sku_fx`).

use crate::audio_synth::{
    LIVE_SAMPLE_RATE, SAMPLE_RATE, decimate_2x_stereo, encode_wav_bytes_at_rate, fast_noise,
};
use bevy::prelude::*;
use jianghu_core::{
    Facs24Targets,
    sku_fx::{SkuAnimClass, SkuCgiPropClass, SkuSfxClass},
};
use jianghu_sim::{
    SimWorld,
    sku_fx::{SkuFxActorKind, SkuInteractionFxEvent},
};
use jianghu_world::WorldRegionId;
use std::f32::consts::{PI, TAU};

/// Maximum concurrent NPC SKU foley voices dispatched per 60 Hz tick (Protagonist is always uncapped).
pub const MAX_NPC_SKU_SFX_PER_TICK: usize = 6;
/// Maximum horizontal hearing range (meters) for NPC SKU interaction foley.
pub const SKU_SFX_MAX_HEAR_DIST_M: f32 = 34.0;
/// Bounded Qinghe resident slot capacity in `SkuAnimStateCache` (covers all 40 residents + headroom).
const MAX_QINGHE_RESIDENT_SLOTS: usize = 64;
/// Bounded carrier slot capacity in `SkuAnimStateCache`.
const MAX_CARRIER_SLOTS: usize = 16;
/// Bounded outer-citizen slot capacity in `SkuAnimStateCache`.
const MAX_OUTER_CITIZEN_SLOTS: usize = 512;

/// Active bounded transient per-SKU interaction envelope tracked per character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveSkuInteraction {
    pub seq: u64,
    pub start_tick: u64,
    pub duration_ticks: u16,
    pub anim: SkuAnimClass,
    pub cgi_prop: SkuCgiPropClass,
    pub intensity_bps: u16,
    pub ontology_sku_id: u8,
    pub region: WorldRegionId,
}

impl ActiveSkuInteraction {
    #[inline]
    pub fn from_event(ev: &SkuInteractionFxEvent) -> Self {
        Self {
            seq: ev.seq,
            start_tick: u64::from(ev.tick),
            duration_ticks: ev.profile.duration_ticks.clamp(24, 120),
            anim: ev.profile.anim,
            cgi_prop: ev.profile.cgi_prop,
            intensity_bps: ev.profile.intensity_bps,
            ontology_sku_id: ev.ontology_sku_id,
            region: ev.region,
        }
    }

    /// Normalized `[0.0, 1.0)` progress across the interaction duration, or `None` once expired.
    #[inline]
    #[must_use]
    pub fn progress(&self, sim_tick: u64) -> Option<f32> {
        let dur = u64::from(self.duration_ticks.max(1));
        if sim_tick < self.start_tick {
            return None;
        }
        let elapsed = sim_tick - self.start_tick;
        if elapsed >= dur {
            None
        } else {
            Some((elapsed as f32 / dur as f32).clamp(0.0, 0.999))
        }
    }

    /// Smooth C² ease-in / plateau / ease-out envelope in `[0.0, 1.0]` preventing any pose pop.
    #[inline]
    #[must_use]
    pub fn smooth_envelope(&self, sim_tick: u64) -> f32 {
        let Some(u) = self.progress(sim_tick) else {
            return 0.0;
        };
        let ease = |x: f32| {
            let c = x.clamp(0.0, 1.0);
            c * c * (3.0 - 2.0 * c)
        };
        let fade_in = ease(u / 0.18);
        let fade_out = ease((1.0 - u) / 0.18);
        let scale = (f32::from(self.intensity_bps) / 10_000.0).clamp(0.55, 1.0);
        (fade_in * fade_out * scale).clamp(0.0, 1.0)
    }
}

/// Read-only client cache over `SimWorld::sku_fx_ring` tracking active SKU interaction animation
/// envelopes across Protagonist, 40 Qinghe residents, carriers, and outer 18-city citizens.
#[derive(Resource, Clone, Debug)]
pub struct SkuAnimStateCache {
    pub last_seq: u64,
    last_sim_tick: u64,
    pub total_events_seen: u64,
    pub protagonist: Option<ActiveSkuInteraction>,
    pub qinghe_residents: [Option<ActiveSkuInteraction>; MAX_QINGHE_RESIDENT_SLOTS],
    pub carriers: [Option<ActiveSkuInteraction>; MAX_CARRIER_SLOTS],
    pub agent_by_idx: Vec<Option<ActiveSkuInteraction>>,
    pub outer_citizens: Vec<Option<ActiveSkuInteraction>>,
}

impl Default for SkuAnimStateCache {
    fn default() -> Self {
        Self {
            last_seq: 0,
            last_sim_tick: 0,
            total_events_seen: 0,
            protagonist: None,
            qinghe_residents: [None; MAX_QINGHE_RESIDENT_SLOTS],
            carriers: [None; MAX_CARRIER_SLOTS],
            agent_by_idx: Vec::new(),
            outer_citizens: Vec::new(),
        }
    }
}

impl SkuAnimStateCache {
    pub fn reset(&mut self) {
        self.last_seq = 0;
        self.last_sim_tick = 0;
        self.protagonist = None;
        self.qinghe_residents.fill(None);
        self.carriers.fill(None);
        self.agent_by_idx.fill(None);
        self.outer_citizens.fill(None);
    }

    /// Strictly read-only sync from `SimWorld::sku_fx_ring.events_since(self.last_seq)`.
    pub fn update_from_sim(&mut self, sim: &SimWorld) {
        let latest = sim.sku_fx_ring.latest_seq();
        if sim.tick < self.last_sim_tick || latest < self.last_seq {
            self.reset();
        }
        for ev in sim.sku_fx_ring.events_since(self.last_seq) {
            let active = ActiveSkuInteraction::from_event(ev);
            match ev.actor_kind {
                SkuFxActorKind::Protagonist => {
                    self.protagonist = Some(active);
                }
                SkuFxActorKind::QingheResident(rid) => {
                    let slot = usize::from(rid);
                    if slot < self.qinghe_residents.len() {
                        self.qinghe_residents[slot] = Some(active);
                    }
                }
                SkuFxActorKind::Carrier(cid) => {
                    let slot = usize::from(cid);
                    if slot < self.carriers.len() {
                        self.carriers[slot] = Some(active);
                    }
                }
                SkuFxActorKind::OuterCitizen(oid) => {
                    let slot = usize::from(oid);
                    if slot < MAX_OUTER_CITIZEN_SLOTS {
                        if self.outer_citizens.len() <= slot {
                            self.outer_citizens.resize(slot + 1, None);
                        }
                        self.outer_citizens[slot] = Some(active);
                    }
                }
            }
            if let Some(aidx) = ev.actor_agent_idx
                && aidx < sim.agents.tier0_count.max(512)
            {
                if self.agent_by_idx.len() <= aidx {
                    self.agent_by_idx.resize(aidx + 1, None);
                }
                self.agent_by_idx[aidx] = Some(active);
            }
            self.last_seq = self.last_seq.max(ev.seq);
            self.total_events_seen = self.total_events_seen.saturating_add(1);
        }
        self.last_seq = self.last_seq.max(latest);
        self.last_sim_tick = sim.tick;

        // Expire finished envelopes cleanly so idle props and standard locomotion resume promptly.
        let now = sim.tick;
        if self.protagonist.is_some_and(|a| a.progress(now).is_none()) {
            self.protagonist = None;
        }
        for slot in &mut self.qinghe_residents {
            if slot.is_some_and(|a| a.progress(now).is_none()) {
                *slot = None;
            }
        }
        for slot in &mut self.carriers {
            if slot.is_some_and(|a| a.progress(now).is_none()) {
                *slot = None;
            }
        }
        for slot in &mut self.agent_by_idx {
            if slot.is_some_and(|a| a.progress(now).is_none()) {
                *slot = None;
            }
        }
        for slot in &mut self.outer_citizens {
            if slot.is_some_and(|a| a.progress(now).is_none()) {
                *slot = None;
            }
        }
    }

    #[inline]
    #[must_use]
    pub fn active_for_protagonist(
        &self,
        sim_tick: u64,
    ) -> Option<(&ActiveSkuInteraction, f32, f32)> {
        let a = self.protagonist.as_ref()?;
        let p = a.progress(sim_tick)?;
        let e = a.smooth_envelope(sim_tick);
        (e > 0.002).then_some((a, p, e))
    }

    #[inline]
    #[must_use]
    pub fn active_for_agent(
        &self,
        agent_idx: usize,
        sim_tick: u64,
    ) -> Option<(&ActiveSkuInteraction, f32, f32)> {
        let a = self.agent_by_idx.get(agent_idx)?.as_ref()?;
        let p = a.progress(sim_tick)?;
        let e = a.smooth_envelope(sim_tick);
        (e > 0.002).then_some((a, p, e))
    }

    #[inline]
    #[must_use]
    pub fn active_for_outer_citizen(
        &self,
        citizen_idx: usize,
        sim_tick: u64,
    ) -> Option<(&ActiveSkuInteraction, f32, f32)> {
        let a = self.outer_citizens.get(citizen_idx)?.as_ref()?;
        let p = a.progress(sim_tick)?;
        let e = a.smooth_envelope(sim_tick);
        (e > 0.002).then_some((a, p, e))
    }

    #[inline]
    #[must_use]
    pub fn has_active_cgi_prop_for_protagonist(&self, sim_tick: u64) -> bool {
        self.active_for_protagonist(sim_tick).is_some()
    }

    #[inline]
    #[must_use]
    pub fn has_active_cgi_prop_for_agent(&self, agent_idx: usize, sim_tick: u64) -> bool {
        self.active_for_agent(agent_idx, sim_tick).is_some()
    }
}

/// ECS system polling `SimWorld::sku_fx_ring` strictly read-only before character anim/prop systems.
pub fn sync_sku_anim_state(sim_res: Res<crate::SimRes>, mut cache: ResMut<SkuAnimStateCache>) {
    cache.update_from_sim(&sim_res.0);
}

/// Pure upper-body 72-joint Song kinematic pose overlay for an active `SkuAnimClass`.
/// Never perturbs pelvis translation or leg joints -> zero foot sliding guaranteed!
#[derive(Clone, Copy, Debug)]
pub struct SkuUpperBodyPose72J {
    pub spine_x: f32,
    pub spine_y: f32,
    pub head_pitch: f32,
    pub head_yaw: f32,
    /// `(yaw_y, pitch_x, roll_z)` in radians for `UpperArmL` (`EulerRot::YXZ`).
    pub arm_l_yxz: Vec3,
    /// `(yaw_y, pitch_x, roll_z)` in radians for `UpperArmR` (`EulerRot::YXZ`).
    pub arm_r_yxz: Vec3,
    pub fore_l_x: f32,
    pub fore_r_x: f32,
    /// `(yaw_y, pitch_x, roll_z)` in radians for `HandL` / `HandR`.
    pub hand_l_yxz: Vec3,
    pub hand_r_yxz: Vec3,
}

/// Evaluates the upper-body 72J kinematic target for all 12 `SkuAnimClass`es at normalized
/// progress `prog in [0.0, 1.0]`. Strictly bounded, finite, and pairwise-distinct across all 12!
#[must_use]
pub fn eval_sku_72j_upper_body_pose(anim: SkuAnimClass, prog: f32) -> SkuUpperBodyPose72J {
    let u = if prog.is_finite() {
        prog.clamp(0.0, 1.0)
    } else {
        0.5
    };
    let arch = (u * PI).sin();
    let wave1 = (u * TAU).sin();
    let wave2 = (u * TAU * 2.0).sin();
    let wave3 = (u * TAU * 3.0).sin();

    match anim {
        SkuAnimClass::SipTeaWine => {
            // Left hand cradles saucer/cup steady; right hand lifts celadon bowl to lips & tilts head back!
            let sip = (u * PI).sin().max(0.0).powf(0.75);
            SkuUpperBodyPose72J {
                spine_x: -0.08 * sip,
                spine_y: 0.04,
                head_pitch: -0.26 * sip,
                head_yaw: -0.06,
                arm_l_yxz: Vec3::new(0.42, -0.58, -0.18),
                arm_r_yxz: Vec3::new(-0.34, -1.16 - 0.18 * sip, 0.22),
                fore_l_x: -1.18,
                fore_r_x: -1.56 - 0.14 * sip,
                hand_l_yxz: Vec3::new(0.10, 0.0, 0.12),
                hand_r_yxz: Vec3::new(-0.18, -0.28 * sip, 0.24),
            }
        }
        SkuAnimClass::EatBowlChopsticks => {
            // Left hand cradles steaming bowl below chin; right hand lifts chopsticks rhythmically twice!
            let bite = (u * TAU * 2.0 - PI * 0.5).sin() * 0.5 + 0.5;
            SkuUpperBodyPose72J {
                spine_x: 0.14 + 0.05 * bite,
                spine_y: -0.04,
                head_pitch: 0.22 - 0.08 * bite,
                head_yaw: -0.04,
                arm_l_yxz: Vec3::new(0.48, -0.78, -0.20),
                arm_r_yxz: Vec3::new(-0.26 - 0.12 * bite, -0.66 - 0.34 * bite, 0.22),
                fore_l_x: -1.42,
                fore_r_x: -1.04 - 0.46 * bite,
                hand_l_yxz: Vec3::new(0.16, 0.08, 0.0),
                hand_r_yxz: Vec3::new(-0.10, -0.24 * bite, 0.14),
            }
        }
        SkuAnimClass::BitePastrySnack => {
            // Right hand brings crisp lotus pastry/bun to mouth while left arm relaxes neatly at waist!
            let nibble = (u * PI).sin();
            let chew = (u * TAU * 4.0).sin() * nibble;
            SkuUpperBodyPose72J {
                spine_x: 0.04,
                spine_y: 0.08,
                head_pitch: 0.06 + 0.08 * chew,
                head_yaw: 0.14,
                arm_l_yxz: Vec3::new(0.12, -0.18, -0.32),
                arm_r_yxz: Vec3::new(-0.46, -0.96 - 0.14 * nibble, 0.28),
                fore_l_x: -0.44,
                fore_r_x: -1.48 - 0.12 * nibble,
                hand_l_yxz: Vec3::ZERO,
                hand_r_yxz: Vec3::new(-0.22, 0.16 * chew, -0.14),
            }
        }
        SkuAnimClass::OfferIncenseBow => {
            // Symmetrical reverent two-handed incense lift to brow + deep Song ritual bow (`拈香稽首`)!
            let bow = (u * PI).sin();
            SkuUpperBodyPose72J {
                spine_x: 0.44 * bow + 0.08,
                spine_y: 0.0,
                head_pitch: 0.36 * bow + 0.06,
                head_yaw: 0.0,
                arm_l_yxz: Vec3::new(0.62, -1.08, -0.14),
                arm_r_yxz: Vec3::new(-0.62, -1.08, 0.14),
                fore_l_x: -1.52,
                fore_r_x: -1.52,
                hand_l_yxz: Vec3::new(0.32, 0.0, 0.0),
                hand_r_yxz: Vec3::new(-0.32, 0.0, 0.0),
            }
        }
        SkuAnimClass::PourScoopBath => {
            // High right-hand cedar ladle scooping & pouring warm herbal bath water over left shoulder!
            let pour = (u * PI).sin();
            SkuUpperBodyPose72J {
                spine_x: -0.06 + 0.10 * (1.0 - pour),
                spine_y: -0.22 * pour,
                head_pitch: -0.16 * pour,
                head_yaw: 0.26 * pour,
                arm_l_yxz: Vec3::new(0.30, -0.42, -0.26),
                arm_r_yxz: Vec3::new(-0.22, -1.52 - 0.16 * pour, 0.46),
                fore_l_x: -0.92,
                fore_r_x: -1.16 - 0.24 * pour,
                hand_l_yxz: Vec3::ZERO,
                hand_r_yxz: Vec3::new(0.0, 0.0, -0.58 * pour),
            }
        }
        SkuAnimClass::WashSanitize => {
            // Forward lean over basin/rosewater flask with brisk counter-phase two-hand wash & rinse!
            let scrub = wave3;
            SkuUpperBodyPose72J {
                spine_x: 0.30,
                spine_y: 0.06 * wave1,
                head_pitch: 0.34,
                head_yaw: 0.05 * wave1,
                arm_l_yxz: Vec3::new(0.32 + 0.12 * scrub, -0.82, -0.18),
                arm_r_yxz: Vec3::new(-0.32 + 0.12 * scrub, -0.82, 0.18),
                fore_l_x: -1.18 + 0.22 * scrub,
                fore_r_x: -1.18 - 0.22 * scrub,
                hand_l_yxz: Vec3::new(0.0, 0.18 * scrub, 0.28 * scrub),
                hand_r_yxz: Vec3::new(0.0, -0.18 * scrub, -0.28 * scrub),
            }
        }
        SkuAnimClass::DrapeEquipGarment => {
            // Sweeping arms wide-out & across collar/shoulders to drape silk brocade cloak or gauze!
            let sweep = arch;
            SkuUpperBodyPose72J {
                spine_x: -0.12 * sweep,
                spine_y: 0.12 * wave1,
                head_pitch: -0.10 * sweep,
                head_yaw: 0.18 * wave1,
                arm_l_yxz: Vec3::new(-0.48 * sweep, -0.88 - 0.26 * sweep, -0.78 * sweep - 0.14),
                arm_r_yxz: Vec3::new(0.48 * sweep, -0.88 - 0.26 * sweep, 0.78 * sweep + 0.14),
                fore_l_x: -0.72 - 0.42 * (1.0 - sweep),
                fore_r_x: -0.72 - 0.42 * (1.0 - sweep),
                hand_l_yxz: Vec3::new(-0.20 * sweep, 0.0, -0.24),
                hand_r_yxz: Vec3::new(0.20 * sweep, 0.0, 0.24),
            }
        }
        SkuAnimClass::CraftHammerLoom => {
            // Braced left tong/warp hand + energetic right overhead-to-anvil hammer / shuttle strikes!
            let strike = (u * TAU * 2.0).sin();
            SkuUpperBodyPose72J {
                spine_x: 0.18 - 0.14 * strike,
                spine_y: -0.24 + 0.18 * strike,
                head_pitch: 0.22,
                head_yaw: -0.18,
                arm_l_yxz: Vec3::new(0.24, -0.64, -0.22),
                arm_r_yxz: Vec3::new(-0.18, -1.28 - 0.42 * strike, 0.34),
                fore_l_x: -1.06,
                fore_r_x: -0.88 - 0.48 * strike.max(0.0),
                hand_l_yxz: Vec3::ZERO,
                hand_r_yxz: Vec3::new(0.0, 0.38 * strike, 0.0),
            }
        }
        SkuAnimClass::GrindBrewApothecary => {
            // Left hand pins granite mortar steady; right forearm circles in steady apothecary pestle grind!
            let gx = wave2;
            let gz = (u * TAU * 2.0).cos();
            SkuUpperBodyPose72J {
                spine_x: 0.22,
                spine_y: 0.08 * gx,
                head_pitch: 0.32,
                head_yaw: -0.10 + 0.08 * gz,
                arm_l_yxz: Vec3::new(0.36, -0.68, -0.22),
                arm_r_yxz: Vec3::new(-0.24 + 0.22 * gx, -0.78 + 0.18 * gz, 0.26),
                fore_l_x: -1.24,
                fore_r_x: -0.86 - 0.18 * gz,
                hand_l_yxz: Vec3::new(0.18, 0.0, 0.0),
                hand_r_yxz: Vec3::new(0.24 * gx, 0.24 * gz, 0.0),
            }
        }
        SkuAnimClass::BrushCalligraphyScroll => {
            // Poised *xuanwan* (`展卷挥毫`) scroll-pinning left hand + flowing right ink-brush calligraphy!
            let stroke = wave2;
            let lift = (u * TAU).cos() * 0.5 + 0.5;
            SkuUpperBodyPose72J {
                spine_x: 0.16,
                spine_y: -0.10 + 0.08 * stroke,
                head_pitch: 0.26,
                head_yaw: -0.18 + 0.12 * stroke,
                arm_l_yxz: Vec3::new(0.28, -0.58, -0.24),
                arm_r_yxz: Vec3::new(-0.42 + 0.26 * stroke, -0.84 + 0.10 * lift, 0.20),
                fore_l_x: -0.62,
                fore_r_x: -0.68 + 0.16 * lift,
                hand_l_yxz: Vec3::ZERO,
                hand_r_yxz: Vec3::new(0.32 * stroke, -0.22 * lift, 0.0),
            }
        }
        SkuAnimClass::StrumPlayInstrument => {
            // High left-hand fretboard grip + curved right-hand silk-string guqin/pipa plucking!
            let pluck = wave3;
            SkuUpperBodyPose72J {
                spine_x: -0.04,
                spine_y: 0.16 * wave1,
                head_pitch: 0.10,
                head_yaw: -0.32 + 0.10 * wave1,
                arm_l_yxz: Vec3::new(0.62, -1.12, -0.16),
                arm_r_yxz: Vec3::new(-0.48, -0.50, 0.20),
                fore_l_x: -1.54,
                fore_r_x: -1.14 - 0.18 * pluck,
                hand_l_yxz: Vec3::new(0.0, 0.0, -0.24),
                hand_r_yxz: Vec3::new(0.0, 0.34 * pluck, 0.14),
            }
        }
        SkuAnimClass::CoinParcelTrade => {
            // Courteous forward two-hand offer of copper coin pouch / jiaozi note / parcel (`交子易货`)!
            let offer = arch;
            SkuUpperBodyPose72J {
                spine_x: 0.20 * offer,
                spine_y: 0.06 * wave1,
                head_pitch: 0.14 * offer,
                head_yaw: 0.10 * offer,
                arm_l_yxz: Vec3::new(0.16, -0.82 * offer - 0.20, -0.16),
                arm_r_yxz: Vec3::new(-0.12, -1.04 * offer - 0.22, 0.14),
                fore_l_x: -0.52 - 0.26 * (1.0 - offer),
                fore_r_x: -0.34 - 0.28 * (1.0 - offer),
                hand_l_yxz: Vec3::new(0.12 * offer, -0.14 * offer, 0.0),
                hand_r_yxz: Vec3::new(-0.12 * offer, -0.18 * offer, 0.0),
            }
        }
    }
}

/// Evaluates the HM08 Protagonist upper-body bone Euler delta `(pitch_x, yaw_y, roll_z)` for
/// all 12 `SkuAnimClass`es. Strictly returns `None` for `pelvis`, `thigh_*`, and `shin_*` so
/// ground locomotion & 31-region `footing` remain 100% intact with zero foot sliding!
#[must_use]
pub fn eval_sku_hm08_bone_euler(anim: SkuAnimClass, bone: &str, prog: f32) -> Option<Vec3> {
    let p = eval_sku_72j_upper_body_pose(anim, prog);
    match bone {
        "spine" => Some(Vec3::new(p.spine_x * 0.65, p.spine_y * 0.60, 0.0)),
        "chest" => Some(Vec3::new(p.spine_x * 0.45, p.spine_y * 0.45, 0.0)),
        "neck" => Some(Vec3::new(p.head_pitch * 0.35, p.head_yaw * 0.35, 0.0)),
        "head" => Some(Vec3::new(p.head_pitch * 0.72, p.head_yaw * 0.72, 0.0)),
        // HM08 upper arms use positive X = forward elevation (inverse sign of 72J `-X = forward`).
        // Wave-17 (`W17-3`): Clamp HM08 upper-arm elevation (`<= 0.96 rad`) & lateral abduction
        // (`<= ±0.45 rad`) so EVERY SKU interaction stays dignified at waist-to-brow height
        // instead of flinging arms awkwardly overhead!
        "upper_arm_l" => Some(Vec3::new(
            (-p.arm_l_yxz.y).clamp(-0.25, 0.96),
            p.arm_l_yxz.x.clamp(-0.55, 0.55),
            p.arm_l_yxz.z.clamp(-0.45, 0.45),
        )),
        "forearm_l" => Some(Vec3::new(
            (-p.fore_l_x * 0.78).clamp(-0.20, 1.25),
            p.hand_l_yxz.x.clamp(-0.45, 0.45),
            p.hand_l_yxz.z.clamp(-0.45, 0.45),
        )),
        "upper_arm_r" => Some(Vec3::new(
            (-p.arm_r_yxz.y).clamp(-0.25, 0.96),
            p.arm_r_yxz.x.clamp(-0.55, 0.55),
            p.arm_r_yxz.z.clamp(-0.45, 0.45),
        )),
        "forearm_r" => Some(Vec3::new(
            (-p.fore_r_x * 0.78).clamp(-0.20, 1.25),
            p.hand_r_yxz.x.clamp(-0.45, 0.45),
            p.hand_r_yxz.z.clamp(-0.45, 0.45),
        )),
        _ => None,
    }
}

/// Evaluates an expressive 10-channel HM08 FACS target array (`Blink`, `Smile`, `TalkOpen`,
/// `BrowRaise`, `BrowFurrow`, `MouthPucker`, `FrownSad`, `SneerAngry`, `SmirkAsym`, `WideAwe`)
/// for any active `SkuAnimClass` scaled cleanly by envelope `env in [0.0, 1.0]`.
#[must_use]
pub fn eval_sku_facs10_overlay(anim: SkuAnimClass, prog: f32, env: f32) -> [f32; 10] {
    let u = prog.clamp(0.0, 1.0);
    let e = env.clamp(0.0, 1.0);
    let mut w = [0.0f32; 10];
    match anim {
        SkuAnimClass::SipTeaWine => {
            let sip = (u * PI).sin();
            w[5] = 0.58 * sip * e; // MouthPucker sipping
            w[1] = 0.34 * (1.0 - sip * 0.5) * e; // Appreciative Smile
            w[0] = 0.25 * sip * e; // Relaxed eyelids
        }
        SkuAnimClass::EatBowlChopsticks | SkuAnimClass::BitePastrySnack => {
            let chew = ((u * TAU * 3.0).sin() * 0.5 + 0.5) * e;
            w[2] = 0.38 * chew; // TalkOpen / jaw chew
            w[1] = 0.48 * e; // Warm culinary enjoyment smile
            w[3] = 0.14 * e; // Subtle pleased brow raise
        }
        SkuAnimClass::OfferIncenseBow => {
            let bow = (u * PI).sin();
            w[0] = 0.85 * bow * e; // Serene reverent eyes closed
            w[1] = 0.18 * e;
        }
        SkuAnimClass::PourScoopBath | SkuAnimClass::WashSanitize => {
            w[0] = 0.35 * e;
            w[1] = 0.52 * e; // Refreshed warm bath / wash relief
            w[3] = 0.18 * e;
        }
        SkuAnimClass::DrapeEquipGarment => {
            w[1] = 0.62 * e; // Pleased admiring new silk/brocade
            w[3] = 0.24 * e;
            w[8] = 0.18 * e;
        }
        SkuAnimClass::CraftHammerLoom | SkuAnimClass::GrindBrewApothecary => {
            w[4] = 0.62 * e; // Concentrated artisan BrowFurrow
            w[5] = 0.20 * e; // Determined lips
        }
        SkuAnimClass::BrushCalligraphyScroll => {
            w[4] = 0.38 * e; // Poetic scholarly concentration
            w[8] = 0.22 * e; // Subtle literary satisfaction
        }
        SkuAnimClass::StrumPlayInstrument => {
            w[1] = 0.54 * e; // Lyrical joy
            w[3] = 0.26 * e;
            w[9] = 0.16 * e;
        }
        SkuAnimClass::CoinParcelTrade => {
            let talk = ((u * TAU * 2.5).sin().abs()) * e;
            w[1] = 0.66 * e; // Courteous merchant/buyer smile
            w[2] = 0.26 * talk; // Polite trade greeting
            w[3] = 0.22 * e;
        }
    }
    w
}

/// Blends the active `SkuAnimClass` facial expression smoothly into 24-channel `Facs24Targets`
/// (`0..=10_000` bps) on 72J Song citizens (Qinghe residents, carriers, outer citizens).
pub fn apply_sku_facs24_overlay(facs: &mut Facs24Targets, anim: SkuAnimClass, prog: f32, env: f32) {
    let f10 = eval_sku_facs10_overlay(anim, prog, env);
    let to_bps = |v: f32| (v.clamp(0.0, 1.0) * 10_000.0).round() as u16;
    let blend_ch = |dst: &mut u16, add_v: f32| {
        let target = to_bps(add_v);
        *dst = (*dst).max(target).min(10_000);
    };
    // 0,1: EyeBlinkLeft/Right | 8,9,10: BrowUp | 11,12: BrowDown | 16: JawOpen | 17,18: Smile | 21: Pucker
    blend_ch(&mut facs.weights_bps[0], f10[0]);
    blend_ch(&mut facs.weights_bps[1], f10[0]);
    blend_ch(&mut facs.weights_bps[8], f10[3]);
    blend_ch(&mut facs.weights_bps[9], f10[3] * 0.8);
    blend_ch(&mut facs.weights_bps[10], f10[3] * 0.8);
    blend_ch(&mut facs.weights_bps[11], f10[4]);
    blend_ch(&mut facs.weights_bps[12], f10[4]);
    blend_ch(&mut facs.weights_bps[16], f10[2]);
    blend_ch(&mut facs.weights_bps[17], f10[1]);
    blend_ch(&mut facs.weights_bps[18], f10[1]);
    blend_ch(&mut facs.weights_bps[21], f10[5]);
}

/// Computes stereo pan `[-0.92, +0.92]` and distance/floor-attenuated gain for a `SkuInteractionFxEvent`
/// relative to the active listener (Protagonist). Returns `None` if out-of-region or out of earshot.
#[must_use]
pub fn compute_sku_sfx_spatial(
    ev: &SkuInteractionFxEvent,
    listener_region: WorldRegionId,
    listener_x_mm: i32,
    listener_z_mm: i32,
    listener_floor: u8,
) -> Option<(f32, f32)> {
    if ev.region != listener_region {
        return None;
    }
    let intensity = (f32::from(ev.profile.intensity_bps) / 10_000.0).clamp(0.35, 1.0);
    if ev.actor_kind.is_protagonist() {
        return Some((0.0, (0.64 * intensity).clamp(0.24, 0.78)));
    }
    let dx_m = (ev.x_mm - listener_x_mm) as f32 * 0.001;
    let dz_m = (ev.z_mm - listener_z_mm) as f32 * 0.001;
    let dist_m = dx_m.hypot(dz_m);
    if !dist_m.is_finite() || dist_m > SKU_SFX_MAX_HEAR_DIST_M {
        return None;
    }
    let rolloff = (1.0 - (dist_m / SKU_SFX_MAX_HEAR_DIST_M).powi(2)).max(0.0);
    let atten = rolloff / (1.0 + (dist_m / 7.5).powf(1.35));
    let floor_mul = if ev.floor_level == listener_floor {
        1.0
    } else {
        0.65
    };
    let gain = 0.46 * intensity * atten * floor_mul;
    if gain < 0.04 {
        return None;
    }
    let pan = (dx_m / 12.0).clamp(-0.92, 0.92);
    Some((pan, gain.clamp(0.04, 0.62)))
}

/// Read-only live cursor over `SimWorld::sku_fx_ring` enforcing `<= 6` NPC SKU foley voices per tick
/// while leaving Protagonist SKU foley completely uncapped.
#[derive(Resource, Clone, Debug, Default)]
pub struct LiveSkuAudioCursor {
    pub last_seq: u64,
    last_sim_tick: u64,
    pub total_dispatched: u64,
}

impl LiveSkuAudioCursor {
    /// Collects newly emitted audible `(sfx, tick, pan, gain)` cues strictly read-only from
    /// `sim.sku_fx_ring`, always keeping ALL Protagonist cues and capping NPC cues to
    /// `MAX_NPC_SKU_SFX_PER_TICK` (`<= 6` loudest/closest per tick).
    pub fn collect_new_capped(&mut self, sim: &SimWorld) -> Vec<(SkuSfxClass, u64, f32, f32)> {
        let latest = sim.sku_fx_ring.latest_seq();
        if sim.tick < self.last_sim_tick || latest < self.last_seq {
            self.last_seq = 0;
            self.last_sim_tick = 0;
        }
        let mut hero_cues: Vec<(SkuSfxClass, u64, f32, f32)> = Vec::new();
        let mut npc_cues: Vec<(u32, SkuSfxClass, u64, f32, f32)> = Vec::new();

        for ev in sim.sku_fx_ring.events_since(self.last_seq) {
            self.last_seq = self.last_seq.max(ev.seq);
            let Some((pan, gain)) = compute_sku_sfx_spatial(
                ev,
                sim.active_region,
                sim.player.x_mm,
                sim.player.z_mm,
                sim.player.floor_level,
            ) else {
                continue;
            };
            if ev.actor_kind.is_protagonist() {
                hero_cues.push((ev.profile.sfx, u64::from(ev.tick), pan, gain));
            } else {
                npc_cues.push((ev.tick, ev.profile.sfx, u64::from(ev.tick), pan, gain));
            }
        }
        self.last_seq = self.last_seq.max(latest);
        self.last_sim_tick = sim.tick;

        // Sort NPC cues by (tick asc, gain desc) and cap strictly <= MAX_NPC_SKU_SFX_PER_TICK per tick!
        npc_cues.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| b.4.total_cmp(&a.4))
                .then_with(|| (a.1 as u8).cmp(&(b.1 as u8)))
        });
        let mut out = hero_cues;
        let mut cur_tick = u32::MAX;
        let mut count_in_tick = 0usize;
        for (ev_tick, sfx, tick_u64, pan, gain) in npc_cues {
            if ev_tick != cur_tick {
                cur_tick = ev_tick;
                count_in_tick = 0;
            }
            if count_in_tick < MAX_NPC_SKU_SFX_PER_TICK {
                out.push((sfx, tick_u64, pan, gain));
                count_in_tick += 1;
            }
        }
        self.total_dispatched = self.total_dispatched.saturating_add(out.len() as u64);
        out
    }
}

/// Canonical authored duration (seconds) for each of the 16 Northern Song `SkuSfxClass` foley clips.
#[inline]
#[must_use]
pub const fn sku_sfx_duration_secs(sfx: SkuSfxClass) -> f32 {
    match sfx {
        SkuSfxClass::CeramicClinkPour => 0.46,
        SkuSfxClass::HotSizzleSlurp => 0.48,
        SkuSfxClass::CrispPastryCrunch => 0.30,
        SkuSfxClass::SilkClothRustle => 0.42,
        SkuSfxClass::BronzeChimeBell => 0.68,
        SkuSfxClass::IncenseSparkCrackle => 0.44,
        SkuSfxClass::WarmWaterSplash => 0.50,
        SkuSfxClass::BambooPaperRustle => 0.34,
        SkuSfxClass::IronForgeRing => 0.64,
        SkuSfxClass::LoomShuttleClack => 0.38,
        SkuSfxClass::StoneMillGrind => 0.56,
        SkuSfxClass::CopperCoinCascade => 0.44,
        SkuSfxClass::InkBrushScrollUnroll => 0.46,
        SkuSfxClass::PipaGuqinPluck => 0.68,
        SkuSfxClass::WoodenClapperOpera => 0.32,
        SkuSfxClass::CrateTimberThud => 0.34,
    }
}

/// Pure-Rust 48 kHz stereo procedural Northern Song foley mixer covering ALL 16/16 `SkuSfxClass`es.
/// Guaranteed distinct acoustic signatures, strictly finite output, and peak-bounded soft limiting.
pub fn mix_sku_sfx_event(
    buf_l: &mut [f32],
    buf_r: &mut [f32],
    start: usize,
    sfx: SkuSfxClass,
    gl: f32,
    gr: f32,
    seed: &mut u64,
) {
    let sr = SAMPLE_RATE as f32;
    let dur = sku_sfx_duration_secs(sfx);
    let len = ((dur * sr) as usize).max(64);
    let end = (start + len).min(buf_l.len()).min(buf_r.len());
    if start >= end {
        return;
    }
    let mut lp1 = 0.0f32;
    let mut lp2 = 0.0f32;
    let mut hp_prev = 0.0f32;

    for i in start..end {
        let local = i - start;
        let t = local as f32 / sr;
        let n = fast_noise(seed);
        let sample = match sfx {
            SkuSfxClass::CeramicClinkPour => {
                // High-Q Ru/Jingdezhen celadon porcelain rim ping + rising tea pour liquid trickle
                let clink_env = (-t * 24.0).exp();
                let clink = ((t * 2_840.0 * TAU).sin() * 0.55
                    + (t * 4_310.0 * TAU).sin() * 0.30
                    + (t * 6_120.0 * TAU).sin() * 0.15)
                    * clink_env
                    * 0.52;
                let pour_t = (t - 0.05).max(0.0);
                let pour_env = if t >= 0.05 {
                    ((pour_t / 0.06).min(1.0) * (-pour_t * 4.5).exp()).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                lp1 += (n - lp1) * 0.18;
                let hp = n - lp1;
                let bubble_f = 520.0 + 380.0 * (pour_t / dur);
                let bubble = (t * bubble_f * TAU).sin() * ((t * 28.0 * TAU).sin().max(0.0)) * 0.24;
                clink + (hp * 0.28 + bubble) * pour_env
            }
            SkuSfxClass::HotSizzleSlurp => {
                // Crisp wok/broth high-frequency sizzle + warm rising broth slurp formant
                let sizzle_env = ((t / 0.025).min(1.0) * (-t * 4.2).exp()).clamp(0.0, 1.0);
                let hp = n - hp_prev;
                hp_prev = n * 0.82 + hp_prev * 0.18;
                let slurp_t = (t - 0.10).max(0.0);
                let slurp_env = if (0.10..0.38).contains(&t) {
                    ((slurp_t / 0.28) * PI).sin()
                } else {
                    0.0
                };
                let slurp_f = 380.0 + 340.0 * (slurp_t / 0.28).min(1.0);
                let slurp = (t * slurp_f * TAU).sin() * 0.22 * slurp_env;
                hp * 0.38 * sizzle_env + slurp
            }
            SkuSfxClass::CrispPastryCrunch => {
                // Four staggered crisp flaky Song pastry fracture micro-bursts
                let mut acc = 0.0f32;
                for &(onset, f_res, amp) in &[
                    (0.000f32, 1_950.0f32, 0.55f32),
                    (0.036, 2_780.0, 0.45),
                    (0.078, 3_420.0, 0.38),
                    (0.132, 2_240.0, 0.30),
                ] {
                    if t >= onset {
                        let dt = t - onset;
                        let env = (-dt * 72.0).exp();
                        acc += (n * 0.72 + (dt * f_res * TAU).sin() * 0.28) * env * amp;
                    }
                }
                acc
            }
            SkuSfxClass::SilkClothRustle => {
                // Silky band-passed sheen swish with dual graceful sleeve-drape swells
                lp1 += (n - lp1) * 0.34;
                lp2 += (lp1 - lp2) * 0.08;
                let band = lp1 - lp2;
                let swell1 = (t / 0.24 * PI).sin().max(0.0);
                let swell2 = ((t - 0.14).max(0.0) / 0.26 * PI).sin().max(0.0) * 0.72;
                band * 0.95 * (swell1 + swell2).min(1.0)
            }
            SkuSfxClass::BronzeChimeBell => {
                // Cast Song bronze bell/chime inharmonic partials with warm temple shimmer
                let env_lo = ((t / 0.004).min(1.0)) * (-t * 4.6).exp();
                let env_hi = (-t * 14.0).exp();
                let f0 = 640.0f32;
                ((t * f0 * TAU).sin() * 0.46 + (t * f0 * 2.01 * TAU).sin() * 0.28) * env_lo
                    + ((t * f0 * 2.98 * TAU).sin() * 0.18 + (t * f0 * 4.16 * TAU).sin() * 0.12)
                        * env_hi
            }
            SkuSfxClass::IncenseSparkCrackle => {
                // Whisper-warm sandalwood ember glow + crisp sparse spark micro-ticks
                let base_env = (t / dur * PI).sin();
                lp1 += (n - lp1) * 0.22;
                let ember = (n - lp1) * 0.14 * base_env;
                let mut spark = 0.0f32;
                for &(onset, f_sp) in &[
                    (0.04f32, 5_400.0f32),
                    (0.11, 6_800.0),
                    (0.19, 4_900.0),
                    (0.29, 7_200.0),
                    (0.36, 5_900.0),
                ] {
                    if t >= onset {
                        let dt = t - onset;
                        spark +=
                            (n * 0.6 + (dt * f_sp * TAU).sin() * 0.4) * (-dt * 140.0).exp() * 0.44;
                    }
                }
                ember + spark
            }
            SkuSfxClass::WarmWaterSplash => {
                // Wooden ladle water plunge + aerated bathhouse droplet cascade
                let plunge_f = 245.0 - 115.0 * (t / 0.16).min(1.0);
                let plunge = (t * plunge_f * TAU).sin() * (-t * 16.0).exp() * 0.46;
                lp1 += (n - lp1) * 0.16;
                let splash_env = ((t / 0.03).min(1.0) * (-t * 5.2).exp()).clamp(0.0, 1.0);
                let drop = if t >= 0.18 {
                    let dt = t - 0.18;
                    (dt * (720.0 + dt * 1_400.0) * TAU).sin() * (-dt * 34.0).exp() * 0.26
                } else {
                    0.0
                };
                plunge + lp1 * 0.68 * splash_env + drop
            }
            SkuSfxClass::BambooPaperRustle => {
                // Dry crisp mulberry/bamboo-pulp sheet crinkle (sharper high-mid than silk)
                let hp = n - hp_prev;
                hp_prev = n * 0.65 + hp_prev * 0.35;
                let mod_env = ((t * 19.0 * TAU).sin().abs() * 0.65 + 0.35)
                    * ((t / 0.02).min(1.0))
                    * (-t * 6.5).exp();
                hp * 0.54 * mod_env
            }
            SkuSfxClass::IronForgeRing => {
                // Bright tempered-steel Song anvil strike + metallic ring decay
                let hit = n * (-t * 160.0).exp() * 0.42;
                let ring = ((t * 1_480.0 * TAU).sin() * 0.42
                    + (t * 2_790.0 * TAU).sin() * 0.30
                    + (t * 4_490.0 * TAU).sin() * 0.18
                    + (t * 6_820.0 * TAU).sin() * 0.10)
                    * (-t * 6.2).exp()
                    * 0.62;
                hit + ring
            }
            SkuSfxClass::LoomShuttleClack => {
                // Authentic double hardwood silk-loom shuttle throw (`t=0.00`) + reed beat-up (`t=0.14`)
                let mut acc = 0.0f32;
                for &(onset, f1, f2, amp) in &[
                    (0.00f32, 540.0f32, 1_180.0f32, 0.62f32),
                    (0.14, 460.0, 1_040.0, 0.56),
                ] {
                    if t >= onset {
                        let dt = t - onset;
                        let clack = ((dt * f1 * TAU).sin() * 0.55
                            + (dt * f2 * TAU).sin() * 0.30
                            + n * 0.25)
                            * (-dt * 42.0).exp();
                        acc += clack * amp;
                    }
                }
                acc
            }
            SkuSfxClass::StoneMillGrind => {
                // Deep granite millstone / ceramic apothecary mortar resonant scrape
                lp1 += (n - lp1) * 0.09;
                let env = (t / dur * PI).sin();
                let grit = 0.65 + 0.35 * (t * 11.5 * TAU).sin();
                let body = ((t * 138.0 * TAU).sin() * 0.35 + (t * 262.0 * TAU).sin() * 0.22) * grit;
                (lp1 * 0.85 + body) * env * 0.58
            }
            SkuSfxClass::CopperCoinCascade => {
                // Five tumbling Northern Song bronze-cash coin clinks
                let mut acc = 0.0f32;
                for &(onset, f1, f2, amp) in &[
                    (0.000f32, 3_820.0f32, 5_640.0f32, 0.44f32),
                    (0.048, 4_290.0, 6_380.0, 0.40),
                    (0.102, 3_610.0, 5_290.0, 0.36),
                    (0.165, 4_740.0, 7_110.0, 0.32),
                    (0.235, 4_060.0, 6_020.0, 0.28),
                ] {
                    if t >= onset {
                        let dt = t - onset;
                        let env = (-dt * 26.0).exp();
                        acc += ((dt * f1 * TAU).sin() * 0.58 + (dt * f2 * TAU).sin() * 0.42)
                            * env
                            * amp;
                    }
                }
                acc
            }
            SkuSfxClass::InkBrushScrollUnroll => {
                // Soft silk-scroll rod unfurl followed by velvety wolf-hair brush glide on Xuan paper
                lp1 += (n - lp1) * 0.24;
                lp2 += (lp1 - lp2) * 0.06;
                let band = lp1 - lp2;
                let unroll = if t < 0.16 {
                    (t / 0.16 * PI).sin() * 0.72
                } else {
                    0.0
                };
                let brush = if t >= 0.14 {
                    let dt = t - 0.14;
                    (dt / 0.30 * PI).sin().max(0.0) * 0.62
                } else {
                    0.0
                };
                let rod_tap = (t * 420.0 * TAU).sin() * (-t * 48.0).exp() * 0.24;
                band * (unroll + brush) + rod_tap
            }
            SkuSfxClass::PipaGuqinPluck => {
                // Pentatonic silk-string D4 (293.66 Hz) + A4 (440 Hz) grace harmonic pluck
                let p1 = ((t * 293.66 * TAU).sin() * 0.48
                    + (t * 587.33 * TAU).sin() * 0.28
                    + (t * 881.0 * TAU).sin() * 0.14
                    + (t * 1_174.66 * TAU).sin() * 0.08)
                    * (-t * 5.4).exp()
                    * 0.54;
                let pick = n * (-t * 180.0).exp() * 0.22;
                let p2 = if t >= 0.12 {
                    let dt = t - 0.12;
                    ((dt * 440.0 * TAU).sin() * 0.52 + (dt * 880.0 * TAU).sin() * 0.28)
                        * (-dt * 6.2).exp()
                        * 0.38
                } else {
                    0.0
                };
                p1 + p2 + pick
            }
            SkuSfxClass::WoodenClapperOpera => {
                // Crisp Song rosewood *paiban* clapper strike + brief sharp follow-tap
                let mut acc = 0.0f32;
                for &(onset, amp) in &[(0.00f32, 0.68f32), (0.095, 0.44)] {
                    if t >= onset {
                        let dt = t - onset;
                        let body = ((dt * 940.0 * TAU).sin() * 0.50
                            + (dt * 1_890.0 * TAU).sin() * 0.34
                            + (dt * 2_950.0 * TAU).sin() * 0.16)
                            * (-dt * 54.0).exp();
                        acc += (body + n * 0.20 * (-dt * 120.0).exp()) * amp;
                    }
                }
                acc
            }
            SkuSfxClass::CrateTimberThud => {
                // Heavy hollow cedar shipping crate drop + timber panel resonance
                let f_drop = 94.0 - 40.0 * (t / 0.14).min(1.0);
                let thump = (t * f_drop * TAU).sin() * (-t * 15.0).exp() * 0.64;
                let knock = (t * 318.0 * TAU).sin() * (-t * 36.0).exp() * 0.28;
                lp1 += (n - lp1) * 0.14;
                thump + knock + lp1 * (-t * 28.0).exp() * 0.26
            }
        };
        let limited = if sample.is_finite() {
            (sample * 0.85).tanh()
        } else {
            0.0
        };
        buf_l[i] += limited * gl;
        buf_r[i] += limited * gr;
    }
}

/// Synthesizes a 24 kHz stereo live interactive WAV clip for a `SkuSfxClass` (2x anti-aliased
/// decimation from the 48 kHz studio synth, zero NaN/clipping).
#[must_use]
pub fn synthesize_live_sku_sfx_wav(sfx: SkuSfxClass, seed: &mut u64) -> Vec<u8> {
    let dur = sku_sfx_duration_secs(sfx);
    let n = ((dur * SAMPLE_RATE as f32) as usize).max(64);
    let mut l = vec![0.0f32; n];
    let mut r = vec![0.0f32; n];
    mix_sku_sfx_event(&mut l, &mut r, 0, sfx, 0.80, 0.80, seed);
    let (dl, dr) = decimate_2x_stereo(&l, &r);
    encode_wav_bytes_at_rate(&dl, &dr, LIVE_SAMPLE_RATE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{ContentRegistry, sku_fx::sku_fx_profile};
    use jianghu_sim::character_kernel::CivicActionKind;

    #[test]
    fn w10_all_12_sku_anim_classes_distinct_bounded_and_zero_foot_slide() {
        let mut features: Vec<[f32; 12]> = Vec::with_capacity(SkuAnimClass::COUNT);
        for &anim in &SkuAnimClass::ALL {
            // 1. 72J upper-body pose must stay strictly finite & bounded across the full cycle
            for step in 0..=8 {
                let u = step as f32 / 8.0;
                let p = eval_sku_72j_upper_body_pose(anim, u);
                assert!(p.spine_x.is_finite() && p.spine_x.abs() <= 0.75);
                assert!(p.spine_y.is_finite() && p.spine_y.abs() <= 0.60);
                assert!(p.head_pitch.is_finite() && p.head_pitch.abs() <= 0.65);
                assert!(p.head_yaw.is_finite() && p.head_yaw.abs() <= 0.65);
                assert!(p.arm_l_yxz.is_finite() && p.arm_r_yxz.is_finite());
                assert!(p.fore_l_x.is_finite() && p.fore_r_x.is_finite());
                assert!(p.hand_l_yxz.is_finite() && p.hand_r_yxz.is_finite());
            }

            // 2. HM08 bone evaluator must NEVER touch pelvis/legs (zero foot sliding!) and MUST drive arms
            for lower in ["pelvis", "thigh_l", "thigh_r", "shin_l", "shin_r"] {
                assert!(
                    eval_sku_hm08_bone_euler(anim, lower, 0.5).is_none(),
                    "{anim:?} must not perturb lower-body joint `{lower}`"
                );
            }
            for upper in [
                "spine",
                "chest",
                "head",
                "upper_arm_l",
                "upper_arm_r",
                "forearm_r",
            ] {
                let e = eval_sku_hm08_bone_euler(anim, upper, 0.45)
                    .unwrap_or_else(|| panic!("{anim:?} missing HM08 upper-body bone `{upper}`"));
                assert!(e.is_finite());
            }

            // 3. FACS10 & FACS24 overlays must stay strictly bounded
            let f10 = eval_sku_facs10_overlay(anim, 0.45, 0.9);
            assert!(
                f10.iter()
                    .all(|&v| v.is_finite() && (0.0..=1.0).contains(&v))
            );
            assert!(
                f10.iter().any(|&v| v > 0.15),
                "{anim:?} must produce visible FACS expression"
            );
            let mut f24 = Facs24Targets::default();
            apply_sku_facs24_overlay(&mut f24, anim, 0.45, 0.9);
            assert!(f24.weights_bps.iter().all(|&b| b <= 10_000));
            assert!(f24.weights_bps.iter().any(|&b| b >= 1_500));

            let p = eval_sku_72j_upper_body_pose(anim, 0.42);
            features.push([
                p.spine_x,
                p.spine_y,
                p.head_pitch,
                p.head_yaw,
                p.arm_l_yxz.x,
                p.arm_l_yxz.y,
                p.arm_l_yxz.z,
                p.arm_r_yxz.x,
                p.arm_r_yxz.y,
                p.arm_r_yxz.z,
                p.fore_l_x,
                p.fore_r_x,
            ]);
        }

        // 4. All 66 unordered pairs of the 12 SkuAnimClass poses must be clearly distinct!
        for i in 0..features.len() {
            for j in (i + 1)..features.len() {
                let dist = features[i]
                    .iter()
                    .zip(&features[j])
                    .map(|(a, b)| (a - b) * (a - b))
                    .sum::<f32>()
                    .sqrt();
                assert!(
                    dist >= 0.25,
                    "SkuAnimClass {:?} and {:?} are too similar (dist={dist:.3})",
                    SkuAnimClass::ALL[i],
                    SkuAnimClass::ALL[j]
                );
            }
        }
    }

    #[test]
    fn w10_all_16_sku_sfx_waveforms_nonzero_finite_peak_bounded_and_distinct() {
        let mut spectral_sigs: Vec<(f32, f32)> = Vec::with_capacity(SkuSfxClass::COUNT);
        let mut seed = 0x0101_8504_E474_8118_u64;
        for &sfx in &SkuSfxClass::ALL {
            let dur = sku_sfx_duration_secs(sfx);
            let n = ((dur * SAMPLE_RATE as f32) as usize).max(64);
            let mut l = vec![0.0f32; n];
            let mut r = vec![0.0f32; n];
            mix_sku_sfx_event(&mut l, &mut r, 0, sfx, 0.85, 0.85, &mut seed);

            let mut peak = 0.0f32;
            let mut energy = 0.0f32;
            let mut zcr = 0usize;
            for k in 0..n {
                assert!(
                    l[k].is_finite() && r[k].is_finite(),
                    "{sfx:?} emitted NaN/Inf"
                );
                peak = peak.max(l[k].abs()).max(r[k].abs());
                energy += l[k] * l[k];
                if k > 0 && ((l[k] >= 0.0) != (l[k - 1] >= 0.0)) {
                    zcr += 1;
                }
            }
            let rms = (energy / n as f32).sqrt();
            assert!(rms > 0.015, "{sfx:?} waveform too quiet (rms={rms:.5})");
            assert!(peak <= 0.98, "{sfx:?} waveform clipped (peak={peak:.4})");
            spectral_sigs.push((rms, zcr as f32 / dur));

            // Also verify 24 kHz live WAV encoding produces valid RIFF header
            let wav = synthesize_live_sku_sfx_wav(sfx, &mut seed);
            assert!(wav.starts_with(b"RIFF") && wav.len() > 256);
            assert_eq!(
                u32::from_le_bytes(wav[24..28].try_into().unwrap()),
                LIVE_SAMPLE_RATE
            );
        }
        // Confirm real spectral diversity across low-frequency (thud/grind) and high-frequency (coins/porcelain) classes
        let min_zcr = spectral_sigs.iter().map(|s| s.1).fold(f32::MAX, f32::min);
        let max_zcr = spectral_sigs.iter().map(|s| s.1).fold(0.0f32, f32::max);
        assert!(
            max_zcr > min_zcr * 4.0,
            "16 SkuSfxClass waveforms must span broad acoustic spectrum (min_zcr={min_zcr:.0}, max_zcr={max_zcr:.0})"
        );
    }

    #[test]
    fn w10_sku_anim_cache_and_live_cursor_are_readonly_and_enforce_npc_voice_cap() {
        let mut sim = SimWorld::new(42, 128, 16, &ContentRegistry::default());
        sim.tick = 100;
        let px = sim.player.x_mm;
        let pz = sim.player.z_mm;
        let region = sim.active_region;
        let floor = sim.player.floor_level;

        // Emit 2 Protagonist events + 12 nearby NPC events + 1 far NPC event (> 34m) on tick 100
        for hero_sku in [0u8, 10u8] {
            sim.sku_fx_ring.push(SkuInteractionFxEvent {
                seq: 0,
                tick: 100,
                actor_kind: SkuFxActorKind::Protagonist,
                actor_agent_idx: None,
                region,
                x_mm: px,
                y_mm: 0,
                z_mm: pz,
                yaw_u16: 0,
                floor_level: floor,
                action: CivicActionKind::EatMeal,
                ontology_sku_id: hero_sku,
                commodity: None,
                dish_id: None,
                profile: sku_fx_profile(hero_sku),
            });
        }
        for i in 0..12u8 {
            sim.sku_fx_ring.push(SkuInteractionFxEvent {
                seq: 0,
                tick: 100,
                actor_kind: SkuFxActorKind::QingheResident(i),
                actor_agent_idx: Some(usize::from(i)),
                region,
                x_mm: px + i32::from(i) * 1_500,
                y_mm: 0,
                z_mm: pz,
                yaw_u16: 0,
                floor_level: floor,
                action: CivicActionKind::BuyHouseholdSku,
                ontology_sku_id: (i * 3) % 66,
                commodity: None,
                dish_id: None,
                profile: sku_fx_profile((i * 3) % 66),
            });
        }
        // Distant NPC 50m away must be culled by distance attenuation
        sim.sku_fx_ring.push(SkuInteractionFxEvent {
            seq: 0,
            tick: 100,
            actor_kind: SkuFxActorKind::QingheResident(20),
            actor_agent_idx: Some(20),
            region,
            x_mm: px + 50_000,
            y_mm: 0,
            z_mm: pz,
            yaw_u16: 0,
            floor_level: floor,
            action: CivicActionKind::BuyHouseholdSku,
            ontology_sku_id: 22,
            commodity: None,
            dish_id: None,
            profile: sku_fx_profile(22),
        });

        let hash_before = sim.state_hash();
        let mut cache = SkuAnimStateCache::default();
        cache.update_from_sim(&sim);
        let mut cursor = LiveSkuAudioCursor::default();
        let cues = cursor.collect_new_capped(&sim);

        // Strictly read-only: StateHash must remain bit-identical!
        assert_eq!(sim.state_hash(), hash_before);
        // Voice cap: 2 uncapped Protagonist + <= 6 NPC cues = 8 total!
        assert_eq!(cues.len(), 2 + MAX_NPC_SKU_SFX_PER_TICK);
        // Active animation cache tracks Protagonist + resident agents cleanly
        assert!(cache.has_active_cgi_prop_for_protagonist(105));
        assert!(cache.has_active_cgi_prop_for_agent(0, 105));
        // Second call with no new events yields 0 duplicates
        assert!(cursor.collect_new_capped(&sim).is_empty());
        // Expires cleanly after duration passes
        sim.tick = 300;
        cache.update_from_sim(&sim);
        assert!(!cache.has_active_cgi_prop_for_protagonist(300));
        assert!(!cache.has_active_cgi_prop_for_agent(0, 300));
    }

    #[test]
    fn w17_sku_hm08_upper_arms_stay_dignified_below_overhead_across_all_12_classes() {
        for &anim in &SkuAnimClass::ALL {
            for step in 0..=10 {
                let u = step as f32 / 10.0;
                for bone in ["upper_arm_l", "upper_arm_r"] {
                    let e = eval_sku_hm08_bone_euler(anim, bone, u).expect("upper arm euler");
                    assert!(
                        e.x <= 0.961 && e.z.abs() <= 0.451,
                        "{anim:?} {bone} at u={u:.1} exceeded dignified waist-to-brow reach: {e:?}"
                    );
                }
            }
        }
    }
}
