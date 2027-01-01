//! Read-only footprint used by the fire mesh, cinders and surface decals.
//! Coordinates and radii are in metres. A field has no saved altitude. Pools do.
use super::field_floor;
use crate::actors::m;
use bevy::prelude::Vec3;
use jianghu_sim::{SimSkillField, SimSubstancePool, SimWorld};

#[derive(Clone, Copy)]
pub(crate) struct GroundArea {
    pub center: Vec3,
    pub radius: f32,
    pub age: u16,
    pub duration: u16,
}

impl GroundArea {
    fn live(center: Vec3, radius_mm: i32, age: u16, duration: u16) -> Option<Self> {
        (radius_mm > 0 && age < duration).then(|| Self {
            center,
            radius: m(radius_mm),
            age,
            duration,
        })
    }

    pub fn field(sim: &SimWorld, f: &SimSkillField) -> Option<Self> {
        Self::live(
            Vec3::new(m(f.x_mm), field_floor(sim, f.x_mm, f.z_mm), m(f.z_mm)),
            f.radius_mm,
            f.age_ticks,
            f.duration_ticks,
        )
    }

    pub fn pool(p: &SimSubstancePool) -> Option<Self> {
        Self::live(
            Vec3::new(m(p.x_mm), m(p.y_mm), m(p.z_mm)),
            p.radius_mm,
            p.age_ticks,
            p.duration_ticks,
        )
    }
}
