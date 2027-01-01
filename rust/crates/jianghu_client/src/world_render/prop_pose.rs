//! Keep the visible footprint registered with the placed object. A linked
//! impact rocks loose furniture about a floor contact and never writes back.
use super::{PropIntactRoot, PropKind, m};
use bevy::prelude::*;
use jianghu_sim::SimWorld;
use jianghu_world::PropDef;

pub(super) fn intact(sim: &SimWorld, tag: &PropIntactRoot, prop: &PropDef) -> Transform {
    let mut pose = Transform::from_xyz(m(prop.x_mm), m(prop.y_mm), m(prop.z_mm))
        .with_rotation(tag.rest_rotation);
    if prop.hit_flash == 0 {
        return pose;
    }
    if !sim.combat_physics_v2_enabled {
        let jitter = ((sim.tick as i32 % 2) * 2 - 1) as f32 * 0.09;
        pose.translation.x += jitter;
        pose.translation.z -= jitter * 0.6;
        return pose;
    }
    if !matches!(
        prop.kind,
        PropKind::WineJar
            | PropKind::WineVat
            | PropKind::TeaTable
            | PropKind::BanquetTable
            | PropKind::WoodBench
            | PropKind::TimberCrate
            | PropKind::InkScreen
            | PropKind::PowderKeg
    ) {
        return pose;
    }
    if let Some(body) = sim
        .destructibles_snapshot()
        .props
        .iter()
        .find(|p| p.scene_prop_idx == tag.prop_idx as i32 && !p.broken)
    {
        let size = Vec2::new(m(prop.width_mm), m(prop.depth_mm));
        let impact = body.impact_dir_q16;
        let direction = Vec3::new(impact[0] as f32, 0., impact[2] as f32);
        let velocity = body.vel_mm_s;
        let speed = Vec2::new(m(velocity[0]), m(velocity[2])).length();
        rock(&mut pose, size, prop.hit_flash, direction, speed);
    }
    pose
}

fn rock(pose: &mut Transform, size: Vec2, flash: u8, direction: Vec3, speed: f32) {
    if !(1..8).contains(&flash) || size.min_element() <= 0. {
        return;
    }
    let Some(forward) = direction.try_normalize() else {
        return;
    };
    // Rise quickly, then recover with a flat tangent on the last tick.
    let remaining = f32::from(flash) / 8.;
    let envelope = 6.75 * (1. - remaining) * remaining * remaining;
    let angle = (0.016 + 0.008 * speed).min(0.052) * envelope;
    let tilt = Quat::from_axis_angle(Vec3::Y.cross(forward), angle);
    let local = (pose.rotation.inverse() * forward).abs();
    // Support distance along the hit direction. The leading corner stays
    // planted for oblique blows, including on a rectangular, yawed table.
    let edge = forward * (0.5 * (size.x * local.x + size.y * local.z));
    pose.translation += edge - tilt * edge;
    pose.rotation = tilt * pose.rotation;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_render::yaw_to_quat;

    #[test]
    fn a_turn_and_an_oblique_strike_keep_a_corner_on_the_floor() {
        for yaw in [0, 4096, 16384, 37001, 65535] {
            for strike in [0, 5601, 16384, 32768, 56300] {
                let dir = yaw_to_quat(strike) * Vec3::X;
                let bind = Transform::from_xyz(-5., 3.5, 9.).with_rotation(yaw_to_quat(yaw));
                for tick in 0..=8 {
                    let mut pose = bind;
                    rock(&mut pose, Vec2::new(1.84, 0.96), tick, dir, 16.);
                    if tick == 0 || tick == 8 {
                        assert_eq!(pose, bind);
                        continue;
                    }
                    assert!(pose.translation.y > bind.translation.y);
                    let mut low = f32::INFINITY;
                    for x in [-0.92, 0.92] {
                        for z in [-0.48, 0.48] {
                            let point = pose.transform_point(Vec3::new(x, 0., z));
                            low = low.min(point.y);
                        }
                    }
                    assert!((low - bind.translation.y).abs() < 1e-5);
                    assert!((pose.translation - bind.translation).length() < 0.055);
                    assert!((pose.rotation * Vec3::Y).dot(dir) > 0.);
                }
            }
        }
    }

    #[test]
    fn only_a_linked_loose_prop_moves_and_the_same_tick_repeats() {
        let mut w = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
        let p = &mut w.scene.props[0];
        p.kind = PropKind::TeaTable;
        p.hp = 48;
        p.max_hp = 48;
        p.width_mm = 1200;
        p.depth_mm = 600;
        p.x_mm = w.player.x_mm + 800;
        p.z_mm = w.player.z_mm;
        p.y_mm = 50;
        p.is_destroyed = false;
        let tag = PropIntactRoot {
            prop_idx: 0,
            rest_rotation: yaw_to_quat(p.yaw_u16),
        };
        w.set_combat_physics_v2_enabled(true);
        let rest = intact(&w, &tag, &w.scene.props[0]);
        assert!(!w.damage_prop(0, 3, 0, false));
        w.step(jianghu_sim::PlayerIntent::default());
        w.scene.props[0].hit_flash = 5;
        let before = w.state_hash();
        let pose = intact(&w, &tag, &w.scene.props[0]);
        assert_ne!(pose, rest);
        assert_eq!(pose, intact(&w, &tag, &w.scene.props[0]));
        assert_eq!(before, w.state_hash());
        w.scene.props[0].kind = PropKind::DoorLeaf;
        assert_eq!(rest, intact(&w, &tag, &w.scene.props[0]));
        w.scene.props[0].kind = PropKind::TeaTable;
        w.scene.props[0].hit_flash = 0;
        assert_eq!(rest, intact(&w, &tag, &w.scene.props[0]));
    }
}
