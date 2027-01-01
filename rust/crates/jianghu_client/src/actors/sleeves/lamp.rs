//! Follow the fitted hand only after sleeve clearance and the reach blend.
//! The silk shade hangs from the cap pin, even on a sloping deck or on
//! the first frame a lamp comes into view.
use super::{Sleeves, grip};
use bevy::{prelude::*, transform::helper::TransformHelper};

#[derive(Component, Default)]
pub(crate) struct HandLamp {
    pub swing: f32,
    pub hinge: Option<Entity>,
}

pub(crate) fn carry(
    mut lamps: Query<(Entity, &mut HandLamp, &Visibility, &ChildOf)>,
    rigs: Query<&Sleeves>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut transforms: ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    for (root, mut lamp, visible, parent) in &mut lamps {
        if *visible == Visibility::Hidden {
            continue;
        }
        let wrist = parent.parent();
        let Some(rig) = rigs.iter().find(|rig| rig.chain[10] == wrist) else {
            continue;
        };
        let helper = transforms.p0();
        let (Ok(hand), Ok(chest)) = (
            helper.compute_global_transform(wrist),
            helper.compute_global_transform(rig.chain[1]),
        ) else {
            continue;
        };
        let hand = hand.to_scale_rotation_translation().1;
        let chest = chest.to_scale_rotation_translation().1;
        let Some((mount, joint)) = grip::lantern(hand, chest, lamp.swing) else {
            continue;
        };
        if lamp.hinge.is_none_or(|id| !names.contains(id)) {
            lamp.hinge = children.iter_descendants(root).find(|&e| {
                names
                    .get(e)
                    .is_ok_and(|name| name.as_str() == "SongLotusHinge")
            });
        }
        let mut locals = transforms.p1();
        if let Ok(mut handle) = locals.get_mut(root) {
            *handle = mount;
        }
        if let Some(id) = lamp.hinge
            && let Ok(mut hinge) = locals.get_mut(id)
        {
            hinge.rotation = joint;
        }
    }
}
