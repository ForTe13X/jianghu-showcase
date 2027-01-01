//! Rank world lights for the current camera after the scene has settled.
//! A temporary budget cut must never turn into a new request for light.
pub(crate) mod rooms;

use crate::{
    SimRes, active_indoor_camera_bounds_m, actors::HeroRimLight, actors::m,
    is_viewer_or_camera_indoors, world_render::LanternPointLight,
};
use bevy::{camera::visibility::RenderLayers, prelude::*};
use rustc_hash::FxHashMap;

/// Wave-11 (`RC-2.2`): Maximum active scene `PointLight`s kept lit near the active camera/hero.
pub const MAX_ACTIVE_POINT_LIGHTS: usize = 20;
const POINT_LIGHT_CULL_MAX_DIST_M: f32 = 58.0;

/// Compact `32 B` `AdaptiveLightTree` (`NEE-AT`) leaf descriptor (`LWR-04`) ranking world
/// `PointLight`s by perceptual irradiance, range attenuation, view-frustum alignment, and
/// enclosed-interior visibility inside the strict `MAX_ACTIVE_POINT_LIGHTS = 20` ceiling.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AdaptiveLightNode32 {
    pub pos_m: [f32; 3],
    pub intensity_lm: f32,
    pub range_m: f32,
    pub importance_score: f32,
    pub entity_bits: u64,
}

const _: () = assert!(std::mem::size_of::<AdaptiveLightNode32>() == 32);

impl AdaptiveLightNode32 {
    #[allow(clippy::too_many_arguments)]
    #[inline]
    #[must_use]
    pub fn evaluate(
        pos: Vec3,
        intensity_lm: f32,
        range_m: f32,
        entity_bits: u64,
        focus: Vec3,
        cam_fwd: Vec3,
        viewer_indoors: bool,
        indoor_bounds: Option<(Vec3, Vec3)>,
    ) -> Self {
        let delta = pos - focus;
        let dist_sq = delta.length_squared();
        let dist = dist_sq.sqrt();
        let safe_range = range_m.max(1.0);
        // Smooth physical irradiance E = I / (4*pi*d^2) attenuated cleanly toward range limit.
        let r_frac = (dist / safe_range).min(1.0);
        let falloff = (1.0 - r_frac * r_frac).max(0.0);
        let range_weight = falloff * falloff;
        let irradiance = intensity_lm / (4.0 * std::f32::consts::PI * dist_sq.max(0.75));

        // Frustum-forward visibility weighting (`1.35x` in front of viewer, `0.72x` behind).
        let view_cos = if dist > 1e-3 && cam_fwd.length_squared() > 1e-4 {
            (delta / dist).dot(cam_fwd.normalize())
        } else {
            1.0
        };
        let frustum_mul = if view_cos >= 0.0 {
            1.0 + 0.35 * view_cos
        } else {
            0.72 + 0.28 * (1.0 + view_cos).max(0.0)
        };

        // Interior visibility affinity: enclosed room lanterns & indoor combat flashes dominate
        // outdoor distant lamps when viewer is indoors (`LWR-04`).
        let interior_mul = if viewer_indoors {
            let in_room = indoor_bounds.is_some_and(|(mn, mx)| {
                pos.x >= mn.x - 1.5
                    && pos.x <= mx.x + 1.5
                    && pos.z >= mn.z - 1.5
                    && pos.z <= mx.z + 1.5
            }) || dist <= 12.0;
            if in_room { 4.0 } else { 0.22 }
        } else {
            1.0
        };

        // Preserve nearby high-energy spell/combat impact flashes (`>= 18_000 lm` within `24 m`).
        let combat_flash_mul = if intensity_lm >= 18_000.0 && dist <= 24.0 {
            1.55
        } else {
            1.0
        };

        let score = irradiance
            * (0.15 + 0.85 * range_weight)
            * frustum_mul
            * interior_mul
            * combat_flash_mul;
        Self {
            pos_m: pos.to_array(),
            intensity_lm,
            range_m: safe_range,
            importance_score: if score.is_finite() { score } else { 0.0 },
            entity_bits,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Request {
    lumens: f32,
    visibility: Visibility,
}

impl Request {
    const MASK: Self = Self {
        lumens: 0.,
        visibility: Visibility::Hidden,
    };
}

#[derive(Clone, Copy)]
struct Lamp {
    entity: Entity,
    actual: Request,
    requested: Request,
}

struct Candidate {
    lamp: Lamp,
    rim: bool,
    distance: f32,
    node: AdaptiveLightNode32,
}

impl Candidate {
    fn priority(a: &Self, b: &Self) -> std::cmp::Ordering {
        b.rim
            .cmp(&a.rim)
            .then_with(|| b.node.importance_score.total_cmp(&a.node.importance_score))
            .then_with(|| a.distance.total_cmp(&b.distance))
            .then_with(|| a.node.entity_bits.cmp(&b.node.entity_bits))
    }
}

#[derive(Default)]
pub(super) struct LightBudget {
    // Save only fields suppressed by this pass. The owner may update
    // brightness and visibility independently between two camera frames.
    masked: FxHashMap<Entity, Request>,
    candidates: Vec<Candidate>,
    writes: Vec<(Entity, Request)>,
}

impl LightBudget {
    fn resolve(&mut self, lamp: Lamp, suppress: bool) {
        let out = if suppress {
            self.masked.insert(lamp.entity, lamp.requested);
            Request::MASK
        } else {
            self.masked.remove(&lamp.entity);
            lamp.requested
        };
        if lamp.actual != out {
            self.writes.push((lamp.entity, out));
        }
    }
}

type Lamps<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static GlobalTransform,
        Ref<'static, PointLight>,
        Ref<'static, Visibility>,
        Has<HeroRimLight>,
        Option<&'static RenderLayers>,
        Option<&'static LanternPointLight>,
        Option<&'static ChildOf>,
    ),
    Without<Camera3d>,
>;

type Parents<'w, 's> = Query<'w, 's, (&'static Visibility, Option<&'static ChildOf>)>;

/// InheritedVisibility still describes the preceding frame here. Follow the
/// same rules as Bevy, including a visible child overriding a hidden parent.
fn exposed(mut visibility: Visibility, parent: Option<&ChildOf>, parents: &Parents) -> bool {
    let mut parent = parent.map(ChildOf::parent);
    while visibility == Visibility::Inherited {
        let Some((next, ancestor)) = parent.and_then(|p| parents.get(p).ok()) else {
            return true;
        };
        visibility = *next;
        parent = ancestor.map(ChildOf::parent);
    }
    visibility == Visibility::Visible
}

/// Read the scene once, rank only eligible emitters, then publish changes.
/// This keeps the selection independent of query order during a room cut.
#[allow(clippy::type_complexity)]
pub(super) fn cull_distant_point_lights(
    sim_res: Res<SimRes>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, With<IsDefaultUiCamera>)>,
    mut lights: ParamSet<((Lamps, Parents), Query<(&mut PointLight, &mut Visibility)>)>,
    mut budget: Local<LightBudget>,
) {
    let sim = &sim_res.0;
    let (focus, forward) = cameras.iter().next().map_or_else(
        || {
            (
                Vec3::new(
                    m(sim.player.x_mm),
                    m(sim.player.elevation_mm) + 1.4,
                    m(sim.player.z_mm),
                ),
                Vec3::NEG_Z,
            )
        },
        |t| (t.translation(), t.forward().as_vec3()),
    );
    let indoors = is_viewer_or_camera_indoors(sim, focus);
    let bounds = if indoors {
        active_indoor_camera_bounds_m(
            &sim.scene,
            sim.player.x_mm,
            sim.player.z_mm,
            sim.player.elevation_mm,
            sim.player.active_building,
        )
    } else {
        None
    };
    let (lamps, parents) = lights.p0();
    let world = RenderLayers::layer(0);
    budget.masked.retain(|&e, _| lamps.contains(e));
    for (entity, xf, light, vis, rim, layers, lantern, parent) in &lamps {
        let actual = Request {
            lumens: light.intensity,
            visibility: *vis,
        };
        let mut requested = actual;
        if let Some(saved) = budget.masked.get(&entity) {
            if !light.is_changed() {
                requested.lumens = saved.lumens;
            }
            if !vis.is_changed() {
                requested.visibility = saved.visibility;
            }
        }
        if layers.is_some_and(|l| !l.intersects(&world)) {
            // A previously suppressed light may have moved to the preview layer.
            budget.resolve(
                Lamp {
                    entity,
                    actual,
                    requested,
                },
                false,
            );
            continue;
        }
        // A lamp can break while its intensity is already zero. In that case
        // the prop owner needs no write and change detection alone is insufficient.
        if lantern
            .and_then(|l| sim.scene.props.get(l.prop_idx))
            .is_some_and(|p| p.is_destroyed)
        {
            requested.lumens = 0.;
        }
        let lamp = Lamp {
            entity,
            actual,
            requested,
        };
        if requested.lumens <= 0. {
            budget.resolve(lamp, false);
            continue;
        }
        let pos = xf.translation();
        let distance = pos.distance_squared(focus);
        if (!rim && distance > POINT_LIGHT_CULL_MAX_DIST_M.powi(2))
            || !exposed(requested.visibility, parent, &parents)
        {
            budget.resolve(lamp, true);
            continue;
        }
        budget.candidates.push(Candidate {
            lamp,
            rim,
            distance,
            node: AdaptiveLightNode32::evaluate(
                pos,
                requested.lumens,
                light.range,
                entity.to_bits(),
                focus,
                forward,
                indoors,
                bounds,
            ),
        });
    }
    // The first twenty need no internal order. A total tie-break still fixes
    // membership even when lights have identical positions and intensity.
    if budget.candidates.len() > MAX_ACTIVE_POINT_LIGHTS {
        budget
            .candidates
            .select_nth_unstable_by(MAX_ACTIVE_POINT_LIGHTS, Candidate::priority);
    }
    for i in 0..budget.candidates.len() {
        let lamp = budget.candidates[i].lamp;
        budget.resolve(lamp, i >= MAX_ACTIVE_POINT_LIGHTS);
    }
    budget.candidates.clear();
    let mut outputs = lights.p1();
    for (entity, out) in budget.writes.drain(..) {
        if let Ok((mut light, mut vis)) = outputs.get_mut(entity) {
            if light.intensity != out.lumens {
                light.intensity = out.lumens;
            }
            vis.set_if_neq(out.visibility);
        }
    }
}
