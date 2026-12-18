//! Short observations of failed visual corrections. A residual is an
//! overlap on the procedural probes. It cannot certify the final skin.
use super::{ResolvedEntityKind, ResolvedEntityTarget};
use bevy::prelude::*;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Contact {
    // Dense solver IDs depend on the residents of a streamed scene.
    // Keep the original population index and its namespace instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    agent: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    citizen: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rig: Option<usize>,
    origin_mm: [i32; 3],
    proposed_mm: Option<[i32; 3]>,
    residual_mm: f32,
    rejected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    player_mm: Option<i32>,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub(crate) struct Contacts {
    #[serde(skip_serializing_if = "Option::is_none")]
    deepest: Option<Contact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    refused: Option<Contact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    nearest: Option<Contact>,
    troubled_roots: u32,
}

impl Contacts {
    pub(crate) fn empty(&self) -> bool {
        self.troubled_roots == 0
    }

    /// Keep a constant-size record even in a crowded district. Count
    /// each root once, including a rejected proposal with no residual.
    pub(super) fn note(
        &mut self,
        target: &ResolvedEntityTarget,
        origin: Vec3,
        proposed: Vec3,
        residual: f32,
        rejected: bool,
        player: Option<Vec3>,
    ) {
        if !rejected && residual <= 0. {
            return;
        }
        let i = target.index;
        let (agent, citizen, rig) = match target.kind {
            ResolvedEntityKind::NpcRoot { .. } => (Some(i), None, None),
            ResolvedEntityKind::RegionalCitizen => (None, Some(i), None),
            ResolvedEntityKind::StandaloneHm08 => (None, None, Some(i)),
        };
        let millimetres = |v: Vec3| (v * 1000.).round().as_ivec3().to_array();
        let sample = Contact {
            agent,
            citizen,
            rig,
            origin_mm: millimetres(origin),
            proposed_mm: proposed.is_finite().then(|| millimetres(proposed - origin)),
            residual_mm: residual,
            rejected,
            player_mm: player.map(|p| (p.distance(origin) * 1000.).round() as i32),
        };
        self.troubled_roots += 1;
        if residual > 0. && self.deepest.is_none_or(|x| x.residual_mm < residual) {
            self.deepest = Some(sample);
        }
        if rejected && self.refused.is_none_or(|x| x.player_mm > sample.player_mm) {
            self.refused = Some(sample);
        }
        if sample.player_mm.is_some() && self.nearest.is_none_or(|x| x.player_mm > sample.player_mm)
        {
            self.nearest = Some(sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_nearest_rejected_and_deepest_contacts_need_not_be_the_same_actor() {
        let mut s = Contacts::default();
        let sample = |index, kind| ResolvedEntityTarget {
            entity: Entity::PLACEHOLDER,
            base_y: 0.,
            index,
            kind,
        };
        let distant = sample(27, ResolvedEntityKind::RegionalCitizen);
        let close = sample(12, ResolvedEntityKind::NpcRoot { child_hm08: None });
        let other = sample(12, ResolvedEntityKind::StandaloneHm08);
        let eye = Some(Vec3::ZERO);
        s.note(&distant, Vec3::X, Vec3::X, 0., false, eye);
        assert!(s.empty());
        s.note(&distant, Vec3::X * 42., Vec3::X * 42.12, 376., false, eye);
        s.note(&close, Vec3::new(1.2, 0., 0.), Vec3::X, 4.5, false, eye);
        s.note(&other, Vec3::X * 2., Vec3::X * 2.28, 0., true, eye);
        s.note(&distant, Vec3::X * 42., Vec3::NAN, 0., true, eye);
        assert_eq!(s.troubled_roots, 4);
        let chosen = s.deepest.unwrap();
        assert_eq!(chosen.citizen, Some(27));
        assert_eq!(chosen.proposed_mm, Some([120, 0, 0]));
        assert_eq!(s.nearest.unwrap().agent, Some(12));
        let bad = s.refused.unwrap();
        assert_eq!(bad.rig, Some(12));
        assert!(bad.rejected);
        assert_eq!(bad.player_mm, Some(2000));
    }
}
