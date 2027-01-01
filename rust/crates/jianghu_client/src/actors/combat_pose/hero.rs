//! One HM08 martial solve for the hero's current sample.
//!
//! A swivel is the previous *pose's* elbow choice. A query can visit the
//! shoulder before the pelvis, or bind only half a rig on the first draw.
//! Neither observation may feed another iteration of the IK solver.
use super::super::grip::{Guide, WorldBlade};
use super::*;
use jianghu_sim::SimWorld;

#[derive(Default)]
pub struct HeroPoseClock {
    stamp: Option<(u64, u64)>,
    weapon: Option<WeaponClass>,
    elapsed: f32,
    swivel: [f32; 2],
    current: Option<MartialSample>,
}

impl HeroPoseClock {
    /// Advance weapon easing even while sheathed. A same-tick load starts
    /// a new history. New joints on a held draw share the existing sample.
    pub(crate) fn begin(&mut self, sim: &SimWorld, weapon: WeaponClass, dt: f32) -> bool {
        let stamp = (sim.world_loads(), sim.tick);
        if dt == 0. && self.stamp == Some(stamp) {
            return true;
        }
        if self
            .stamp
            .is_some_and(|(loads, tick)| loads != stamp.0 || tick > stamp.1)
        {
            *self = Self::default();
        }
        self.stamp = Some(stamp);
        self.current = None;
        if self.weapon != Some(weapon) {
            self.weapon = Some(weapon);
            self.elapsed = 0.;
        } else {
            self.elapsed = (self.elapsed + dt).min(WEAPON_SWITCH_EASE_S);
        }
        false
    }

    /// Only called when martial overrides own the pose and a joint is bound.
    pub(crate) fn martial(
        &mut self,
        sim: &SimWorld,
        weapon: WeaponClass,
        duelist: Option<&DuelistCombatSnapshot>,
    ) -> &MartialSample {
        self.current.get_or_insert_with(|| {
            let request = Request::from_world(sim, weapon, duelist);
            let (pose, swivel) = request.solve(&APoseCalibration45::canonical(), self.swivel);
            self.swivel = swivel;
            let tremble = if sim.deck.charging {
                let t = sim.tick as f32 / 60.0;
                (t * 26.0).sin() * 0.03 * sim.deck.charge_ratio()
            } else {
                0.
            };
            MartialSample {
                pose,
                gain: 0.65 + 0.35 * weapon_switch_ease_cubic(self.elapsed),
                tremble,
            }
        })
    }
}

pub(crate) struct MartialSample {
    pose: Pose,
    gain: f32,
    tremble: f32,
}

impl MartialSample {
    pub(in crate::actors) fn guide(&self) -> Guide {
        self.pose.guide
    }

    pub(crate) fn delta(&self, bone: &str) -> (Vec3, Vec3) {
        let (position, angles) = self.pose.delta(bone);
        (
            position * self.gain,
            angles * self.gain + Vec3::new(0., 0., self.tremble),
        )
    }
}

#[derive(Clone, Copy)]
pub(super) struct Request<'a> {
    pub(super) weapon: WeaponClass,
    pub(super) pose_kind: CombatPoseKind,
    pub(super) technique: CompoundTechniqueKind,
    pub(super) phase_01: f32,
    pub(super) combo_alt: f32,
    pub(super) in_bind: bool,
    pub(super) parry_outcome: ParryOutcomeKind,
    pub(super) flat_slap_recoil: f32,
    pub(super) wall_clank_recoil: f32,
    pub(super) snapshot: Option<&'a DuelistCombatSnapshot>,
}

impl<'a> Request<'a> {
    fn from_world(
        sim: &SimWorld,
        weapon: WeaponClass,
        snapshot: Option<&'a DuelistCombatSnapshot>,
    ) -> Self {
        let p = &sim.player;
        let strike = (p.action_ticks > 0 && p.action_total > 0)
            .then(|| (1.0 - f32::from(p.action_ticks) / f32::from(p.action_total)).clamp(0.0, 1.0));
        let mut request = Self {
            weapon,
            pose_kind: CombatPoseKind::VomTag,
            technique: CompoundTechniqueKind::None,
            phase_01: sim.deck.charge_ratio(),
            combo_alt: if sim.skill_casts_total.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            },
            in_bind: false,
            parry_outcome: ParryOutcomeKind::None,
            flat_slap_recoil: 0.,
            wall_clank_recoil: 0.,
            snapshot,
        };
        if let Some(hs) = snapshot {
            request.pose_kind = if strike.is_some() {
                CombatPoseKind::from_guard_v2(hs.guard_stance)
            } else if p.guard_ticks > 0 || hs.in_bind {
                CombatPoseKind::BindYield
            } else if sim.deck.charging {
                CombatPoseKind::VomTag
            } else {
                CombatPoseKind::from_guard_v2(hs.guard_stance)
            };
            request.phase_01 =
                strike.unwrap_or_else(|| (f32::from(hs.attack_phase_bps) / 10_000.).clamp(0., 1.));
            request.technique = hs.compound_technique;
            request.in_bind = hs.in_bind;
            request.parry_outcome = hs.parry_outcome;
            request.flat_slap_recoil = (f32::from(hs.flat_slap_recovery_ticks) / 8.0).clamp(0., 1.);
            request.wall_clank_recoil = (f32::from(hs.wall_clank_stun_ticks) / 8.0).clamp(0., 1.);
        } else if let Some(u) = strike {
            let st = &p.combat_style_state;
            if st.strike_phase.is_active() {
                let prog = (f32::from(st.strike_progress_bps) / 10_000.0).clamp(0.0, 1.0);
                request.phase_01 = match st.strike_phase {
                    jianghu_sim::combat_style::StrikePhase::Anticipation => prog * 0.28,
                    jianghu_sim::combat_style::StrikePhase::ActiveStrike => 0.28 + prog * 0.44,
                    jianghu_sim::combat_style::StrikePhase::FollowThrough => 0.72 + prog * 0.16,
                    jianghu_sim::combat_style::StrikePhase::CancelRecovery => 0.88 + prog * 0.12,
                    jianghu_sim::combat_style::StrikePhase::None => u,
                };
                request.pose_kind = match (weapon, st.strike_phase) {
                    (WeaponClass::Qiang, _) => CombatPoseKind::ThrustFull,
                    (WeaponClass::Dadao, jianghu_sim::combat_style::StrikePhase::Anticipation) => {
                        CombatPoseKind::VomTag
                    }
                    _ => CombatPoseKind::CutApex,
                };
            } else {
                let (coil, sweep) = strike_curve(u);
                request.phase_01 = (0.5 + 0.5 * sweep.clamp(-1., 1.)).clamp(0., 1.);
                request.pose_kind = match weapon {
                    WeaponClass::Qiang => CombatPoseKind::ThrustFull,
                    WeaponClass::Dadao if coil > 0.4 => CombatPoseKind::VomTag,
                    _ => CombatPoseKind::CutApex,
                };
            }
        } else if p.guard_ticks > 0 {
            request.pose_kind = CombatPoseKind::BindYield;
            request.phase_01 = 0.5;
            request.in_bind = true;
            request.parry_outcome = ParryOutcomeKind::ParryBind;
        }
        request
    }

    pub(super) fn solve(self, apose: &APoseCalibration45, previous: [f32; 2]) -> (Pose, [f32; 2]) {
        let telegraph = match self.snapshot {
            Some(s) => classify_telegraph_from_snapshot(s, self.phase_01),
            None => classify_telegraph_from_pose(
                self.pose_kind,
                self.phase_01,
                self.in_bind,
                self.flat_slap_recoil,
                self.wall_clank_recoil,
            ),
        };
        self.solve_with_intent(apose, previous, telegraph)
    }

    pub(super) fn solve_with_intent(
        self,
        apose: &APoseCalibration45,
        previous: [f32; 2],
        telegraph: MartialTelegraphIntent,
    ) -> (Pose, [f32; 2]) {
        let Self {
            weapon,
            pose_kind,
            technique,
            phase_01,
            combo_alt,
            in_bind,
            parry_outcome,
            flat_slap_recoil,
            wall_clank_recoil,
            snapshot,
        } = self;
        let sem = CombatPoseLib::get(pose_kind, apose);
        let tm = eval_telegraph_silhouette_mod(telegraph, phase_01);
        let line = snapshot.and_then(WorldBlade::in_facing);
        let (ov_hilt, ov_blade) = line.map_or((None, None), |v| {
            (Some(v.hilt), Some((v.tip - v.hilt).normalize()))
        });

        let crouch_eff = (sem.crouch_m + tm.crouch_delta_m).clamp(0.04, 0.20);
        let arms = solve_martial_arms_zeroclip_with_telegraph(
            pose_kind,
            weapon,
            technique,
            phase_01,
            in_bind,
            apose,
            0.265,
            0.272,
            0.92 - crouch_eff,
            previous,
            ov_hilt,
            ov_blade,
            Some(telegraph),
        );

        // Convert the solved guide directions to the rig’s local pose channels.
        let r_u = (arms.r_elbow - arms.r_shoulder).normalize_or(Vec3::NEG_Y);
        let r_f = (arms.r_wrist - arms.r_elbow).normalize_or(Vec3::Z);
        let l_u = (arms.l_elbow - arms.l_shoulder).normalize_or(Vec3::NEG_Y);
        let l_f = (arms.l_wrist - arms.l_elbow).normalize_or(Vec3::Z);

        let r_flex = r_u.dot(r_f).clamp(-1.0, 1.0).acos().clamp(0.14, 2.05);
        let l_flex = l_u.dot(l_f).clamp(-1.0, 1.0).acos().clamp(0.14, 2.05);

        let r_arm_pitch = (r_u.z.atan2(-r_u.y) + 0.35).clamp(-0.65, 2.85);
        let r_arm_abduct = ((-r_u.x).atan2((-r_u.y).hypot(r_u.z).max(1e-4))
            + arms.r_clavicle_lift_rad
            + tm.arm_abduct_bias)
            .clamp(-0.55, 1.35);
        let l_arm_pitch = (l_u.z.atan2(-l_u.y) + 0.35).clamp(-0.65, 2.55);
        let l_arm_abduct = (l_u.x.atan2((-l_u.y).hypot(l_u.z).max(1e-4))
            + arms.l_clavicle_lift_rad)
            .clamp(-0.55, 1.30);

        let recoil_pitch = -0.18 * flat_slap_recoil - 0.22 * wall_clank_recoil;
        let bind_brace = match parry_outcome {
            ParryOutcomeKind::ParryBind => 0.14,
            ParryOutcomeKind::ParrySlide => -0.10,
            ParryOutcomeKind::CleanDeflect => 0.18,
            ParryOutcomeKind::None => 0.0,
        };
        let sweep_yaw = match pose_kind {
            CombatPoseKind::CutApex => (-0.52 + 1.08 * phase_01) * combo_alt,
            _ => sem.torso_yaw,
        };
        let dir_sign = if combo_alt < 0.0 { -1.0 } else { 1.0 };
        let pelvis_yaw = sweep_yaw * 0.25 * tm.pelvis_yaw_scale + tm.pelvis_yaw_bias * dir_sign;
        let torso_yaw = sweep_yaw + tm.torso_yaw_bias * dir_sign;
        let torso_pitch = sem.torso_pitch + tm.torso_pitch_bias;
        let torso_roll = sem.torso_roll + tm.torso_roll_bias * dir_sign;
        let mut pose = Pose {
            guide: Guide {
                left: arms.l_wrist - arms.l_shoulder,
                right: arms.r_wrist - arms.r_shoulder,
                blade: arms.blade_dir_char,
            },
            offset: Vec3::new(
                sem.weight_lat_m,
                -crouch_eff,
                sem.weight_fwd_m + tm.weight_fwd_delta_m,
            ),
            pelvis: Vec3::new(
                (torso_pitch + recoil_pitch) * 0.22,
                pelvis_yaw,
                torso_roll * 0.25,
            ),
            spine: Vec3::new(
                torso_pitch * 0.65 + recoil_pitch + bind_brace * 0.4,
                torso_yaw * 0.68,
                torso_roll * 0.65,
            ),
            chest: Vec3::new(
                torso_pitch * 0.48 + bind_brace * 0.35,
                torso_yaw * 0.56,
                torso_roll * 0.45,
            ),
            neck: Vec3::new(-torso_pitch * 0.30, -torso_yaw * 0.35, 0.0),
            head: Vec3::new(-torso_pitch * 0.45, -torso_yaw * 0.55, 0.0),
            arm: [
                Vec3::new(l_arm_pitch, -torso_yaw * 0.36 * dir_sign, -l_arm_abduct),
                Vec3::new(
                    r_arm_pitch,
                    torso_yaw * 0.42 * dir_sign + bind_brace,
                    r_arm_abduct,
                ),
            ],
            forearm: [
                Vec3::new(l_flex * 0.68, 0., -0.24),
                Vec3::new(r_flex * 0.72, 0., 0.24),
            ],
            // W16-5 (`#905 B5`): Keep rear-foot thigh yaw/splay strictly inside physiological bounds
            // so grounded martial stances never twist the rear ankle 90° sideways.
            thigh: [
                Vec3::new(sem.thigh_pitch[0], 0.06, -0.16),
                Vec3::new(sem.thigh_pitch[1], -0.06, 0.16),
            ],
            shin: sem.knee_bend.map(|bend| Vec3::new(bend, 0., 0.)),
        };
        if let Some(snap) = snapshot.filter(|_| line.is_some()) {
            pose.turn_with_guard(snap);
        }
        (pose, arms.swivel_rad)
    }
}

/// Poses without a live duelist use a windup, snap, impact hold and recovery.
fn strike_curve(u: f32) -> (f32, f32) {
    let smooth = |x: f32| {
        let c = x.clamp(0., 1.);
        c * c * (3. - 2. * c)
    };
    if u < 0.22 {
        let w = smooth(u / 0.22);
        (w, -w)
    } else if u < 0.48 {
        let s = smooth((u - 0.22) / 0.26);
        (1. - s, -1. + 2.25 * s)
    } else if u < 0.62 {
        (0., 1.25)
    } else {
        (0., 1.25 * (1. - smooth((u - 0.62) / 0.38)))
    }
}

/// HM08 local Euler offsets. Paired fields are ordered left, right.
pub(super) struct Pose {
    guide: Guide,
    offset: Vec3,
    pelvis: Vec3,
    spine: Vec3,
    chest: Vec3,
    neck: Vec3,
    head: Vec3,
    arm: [Vec3; 2],
    forearm: [Vec3; 2],
    thigh: [Vec3; 2],
    shin: [Vec3; 2],
}

impl Pose {
    /// The live guard already includes the swing and recoil. Share the
    /// remaining local twist between joints once. Preserve the hip lead,
    /// crouch and shoulder lean of the selected technique.
    fn turn_with_guard(&mut self, snap: &DuelistCombatSnapshot) {
        let q = Quat::from_array(snap.torso_quat_q30.map(|v| v as f32 / (1u32 << 30) as f32));
        if q.length_squared() < 0.5 {
            return;
        }
        let forward = q.normalize() * Vec3::Z;
        let heading = snap.facing_yaw_mrad as f32 * 0.001;
        let turn = super::super::wrap_angle_diff(forward.x.atan2(forward.z), heading);
        let twist = turn.clamp(-0.42, 0.42);
        self.pelvis.y = self.pelvis.y.clamp(-0.16, 0.16);
        let upper = twist - self.pelvis.y;
        self.spine.y = upper * 0.55;
        self.chest.y = upper * 0.45;
        self.neck.y = -twist * 0.35;
        self.head.y = -twist * 0.55;
    }

    pub(super) fn delta(&self, bone: &str) -> (Vec3, Vec3) {
        let angles = match bone {
            "pelvis" => return (self.offset, self.pelvis),
            "spine" => self.spine,
            "chest" => self.chest,
            "neck" => self.neck,
            "head" => self.head,
            "upper_arm_l" => self.arm[0],
            "upper_arm_r" => self.arm[1],
            "forearm_l" => self.forearm[0],
            "forearm_r" => self.forearm[1],
            "thigh_l" => self.thigh[0],
            "thigh_r" => self.thigh[1],
            "shin_l" => self.shin[0],
            "shin_r" => self.shin[1],
            _ => Vec3::ZERO,
        };
        (Vec3::ZERO, angles)
    }
}
