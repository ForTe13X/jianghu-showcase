//! One placement for the visible bridge, its four lamps and their camera
//! clearance. These dimensions describe the baked Song bridge, not gameplay
//! colliders. Timber bridges use separate assets.
use crate::actors::m;
use bevy::prelude::*;
use jianghu_world::SettlementScene;
use jianghu_world::qinghe::layout::{ARCH, ARCH_FEET};

const LAMP_X: f32 = 2.56;
const LAMP_Z: f32 = 4.20;
pub(crate) const POST_TOP: f32 = 3.40;
pub(crate) const POST_RADIUS: f32 = 0.42;
pub(crate) const DECK_HALF_SPAN: f32 = 4.45;
pub(crate) const SOUTH_ARCH_XZ: (f32, f32) = (-4.2, 20.6);
const CANOPY_HALF_DEPTH: f32 = 1.35;
pub(crate) const LINTEL_BOTTOM: f32 = 2.55;

fn arches() -> [(f32, f32); 2] {
    [(m(ARCH.0), m(ARCH.1)), SOUTH_ARCH_XZ]
}

/// The entrances have open lanes under the lintel. A camera can pass
/// underneath, but must not cross the roof on an elevated tracking shot.
/// Both models are placed at Y=0. The deck curves above their bases.
/// The baked roof spans ±3.295 × ±1.045 m and the finial reaches 5.343 m.
pub(crate) fn canopies() -> impl Iterator<Item = (Vec3, Vec3)> {
    arches().into_iter().map(|(x, z)| {
        (
            Vec3::new(x - 3.45, LINTEL_BOTTOM, z - CANOPY_HALF_DEPTH),
            Vec3::new(x + 3.45, 5.50, z + CANOPY_HALF_DEPTH),
        )
    })
}

pub(crate) fn arch_feet() -> impl Iterator<Item = (Vec3, Vec3)> {
    arches().into_iter().flat_map(|(x, z)| {
        ARCH_FEET.map(|foot| {
            let center = Vec3::new(
                x + m(foot.centre.0 - ARCH.0),
                0.,
                z + m(foot.centre.1 - ARCH.1),
            );
            let half = Vec3::new(m(foot.half.0), 0., m(foot.half.1));
            (center - half, center + half + Vec3::Y * 2.83)
        })
    })
}

pub(crate) struct Span {
    pub origin: Vec3,
    pub half_width: f32,
}

pub(crate) fn spans(scene: &SettlementScene) -> impl Iterator<Item = Span> + '_ {
    scene
        .bridges
        .iter()
        .filter(|br| !br.is_timber)
        .map(|br| Span {
            origin: Vec3::new(m(br.min_x + br.max_x) * 0.5, 0., 15.7),
            half_width: m(br.max_x - br.min_x) * 0.5,
        })
}

impl Span {
    pub fn lamps(&self) -> [Vec3; 4] {
        [
            (-LAMP_X, -LAMP_Z),
            (LAMP_X, -LAMP_Z),
            (-LAMP_X, LAMP_Z),
            (LAMP_X, LAMP_Z),
        ]
        .map(|(x, z)| self.origin + Vec3::new(x, 2.82, z))
    }

    /// Reserve the post, the side of the camera frustum and a margin
    /// for the moving actor. The camera may also be above the lintel.
    pub fn side_shot_window(&self) -> (f32, f32) {
        let radius = LAMP_Z - POST_RADIUS - 0.78;
        (
            (self.origin.z - radius).max(m(ARCH.1) + CANOPY_HALF_DEPTH + 0.55),
            (self.origin.z + radius).min(SOUTH_ARCH_XZ.1 - CANOPY_HALF_DEPTH - 0.55),
        )
    }
}
