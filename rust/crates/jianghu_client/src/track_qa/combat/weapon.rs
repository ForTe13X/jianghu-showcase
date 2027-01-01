//! Keep the integer pose and the observed scene separate. A loading
//! model can have the wrong class, a different length, or no tip yet.
use crate::actors::BladeObservation;
use jianghu_core::WeaponClass;
use jianghu_sim::sim::combat_physics::{
    DuelistCombatSnapshot, SimCombatPhysicsSnapshot, WeaponContact,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Frame {
    tick: u64,
    bind_events_total: u32,
    hero: Blade,
    drawn: Option<Drawn>,
    contacts: Vec<Contact>,
}

#[derive(Serialize)]
struct Blade {
    agent_idx: i32,
    class: WeaponClass,
    root_mm: [i32; 3],
    facing_yaw_mrad: i32,
    /// Published torso in world space, ordered x, y, z, w.
    torso_q30: [i32; 4],
    sword_hand_mm: [i32; 3],
    guard: u8,
    phase_bps: u16,
    hilt_mm: [i32; 3],
    tip_mm: [i32; 3],
    crossguard_mm: [[i32; 3]; 2],
}

#[derive(Serialize)]
struct Drawn {
    class: WeaponClass,
    /// Four columns of the main-hand socket's propagated matrix.
    grip_m: [f32; 12],
    #[serde(skip_serializing_if = "Option::is_none")]
    offhand_m: Option<[f32; 12]>,
    tip_m: [f32; 3],
    mounted: bool,
}

#[derive(Serialize)]
struct Contact {
    opponent: Blade,
    #[serde(skip_serializing_if = "Option::is_none")]
    drawn: Option<Drawn>,
    toi_q16: i32,
    point_mm: [i32; 3],
    normal_q16: [i32; 3],
    parry: u8,
}

impl From<&DuelistCombatSnapshot> for Blade {
    fn from(d: &DuelistCombatSnapshot) -> Self {
        Self {
            agent_idx: d.agent_idx,
            class: d.weapon,
            root_mm: d.pos_mm,
            facing_yaw_mrad: d.facing_yaw_mrad,
            torso_q30: d.torso_quat_q30,
            sword_hand_mm: d.sword_hand_pos_mm,
            guard: d.guard_stance as u8,
            phase_bps: d.attack_phase_bps,
            hilt_mm: d.blade_hilt_mm,
            tip_mm: d.blade_tip_mm,
            crossguard_mm: [d.crossguard_l_mm, d.crossguard_r_mm],
        }
    }
}

impl From<BladeObservation> for Drawn {
    fn from(d: BladeObservation) -> Self {
        Self {
            class: d.class,
            grip_m: d.grip.affine().to_cols_array(),
            offhand_m: d.mate.map(|t| t.affine().to_cols_array()),
            tip_m: d.tip.to_array(),
            mounted: d.mounted,
        }
    }
}

impl Frame {
    pub(super) fn read<'a>(
        snap: &SimCombatPhysicsSnapshot,
        impacts: impl Iterator<Item = WeaponContact<'a>>,
        drawn: Option<BladeObservation>,
        mut opponent: impl FnMut(i32) -> Option<BladeObservation>,
    ) -> Option<Self> {
        Some(Self {
            tick: snap.tick,
            bind_events_total: snap.bind_events_total,
            hero: snap.hero()?.into(),
            drawn: drawn.map(Into::into),
            contacts: impacts
                .map(|hit| Contact {
                    opponent: hit.opponent.into(),
                    drawn: opponent(hit.opponent.agent_idx).map(Into::into),
                    toi_q16: hit.toi_q16,
                    point_mm: hit.point_mm,
                    normal_q16: hit.normal_q16,
                    parry: hit.opponent.parry_outcome as u8,
                })
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;
    use serde_json::to_value;

    fn pose() -> SimCombatPhysicsSnapshot {
        let mut snap = SimCombatPhysicsSnapshot {
            enabled: true,
            active_duelist_count: 1,
            tick: 58,
            ..default()
        };
        snap.duelists[0] = DuelistCombatSnapshot {
            active: true,
            agent_idx: -1,
            weapon: WeaponClass::Qiang,
            blade_hilt_mm: [20, 900, 230],
            blade_tip_mm: [20, 900, 2280],
            ..default()
        };
        snap
    }

    #[test]
    fn hidden_weapon_and_absent_hero_are_distinct() {
        let mut snap = pose();
        let v = to_value(Frame::read(&snap, std::iter::empty(), None, |_| None).unwrap()).unwrap();
        assert!(v["drawn"].is_null());
        assert_eq!(v["hero"]["class"], "Qiang");
        assert_eq!(v["tick"], 58);
        assert_eq!(v["hero"]["tip_mm"][2], 2280);
        assert_eq!(v["hero"]["torso_q30"][3], 1_i32 << 30);
        assert_eq!(
            v["hero"]["sword_hand_mm"],
            to_value(snap.duelists[0].sword_hand_pos_mm).unwrap()
        );
        snap.enabled = false;
        assert!(Frame::read(&snap, std::iter::empty(), None, |_| None).is_none());
        let envelope = to_value(super::super::CombatSample::default()).unwrap();
        assert!(envelope.get("weapon").is_none());
    }

    #[test]
    fn the_measured_tip_survives_a_class_mismatch_and_contact() {
        let mut snap = pose();
        snap.bind_events_total = 12;
        snap.active_duelist_count = 2;
        snap.duelists[1] = DuelistCombatSnapshot {
            active: true,
            agent_idx: -2,
            weapon: WeaponClass::Jian,
            in_bind: true,
            ..default()
        };
        let hit = WeaponContact {
            opponent: &snap.duelists[1],
            toi_q16: 32768,
            point_mm: [20, 900, 1340],
            normal_q16: [65536, 0, 0],
        };
        let seen = BladeObservation {
            generation: Entity::PLACEHOLDER,
            class: WeaponClass::Dadao,
            grip: GlobalTransform::from_translation(Vec3::new(0., 2., 3.)),
            tip: Vec3::new(0.25, 2., 4.25),
            mounted: false,
            mate: None,
        };
        let v = to_value(
            Frame::read(&snap, std::iter::once(hit), Some(seen), |id| {
                assert_eq!(id, -2);
                None
            })
            .unwrap(),
        )
        .unwrap();
        assert!(v["contacts"][0].get("drawn").is_none());
        assert_eq!(v["hero"]["class"], "Qiang");
        assert_eq!(v["drawn"]["class"], "Dadao");
        assert_eq!(v["drawn"]["tip_m"][0], 0.25);
        assert_eq!(v["drawn"]["grip_m"][10], 2.);
        assert!(v["drawn"].get("offhand_m").is_none());
        assert_eq!(v["contacts"][0]["opponent"]["agent_idx"], -2);
        assert_eq!(v["contacts"][0]["toi_q16"], 32768);
        assert_eq!(v["bind_events_total"], 12);
    }
}
