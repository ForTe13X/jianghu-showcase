//! Sample opaque scenery on the camera-to-actor segments. A point in
//! the frustum can still be behind a post. A clear sample only means no
//! CPU-side triangle hit on that ray, never that the pixels are visible.
use crate::textures::SongWeatheredFacadeMaterial;
use bevy::{
    camera::primitives::Aabb,
    ecs::system::SystemParam,
    math::Affine3A,
    mesh::{Indices, PrimitiveTopology, skinning::SkinnedMesh},
    picking::mesh_picking::ray_cast::{Backfaces, ray_aabb_intersection_3d, ray_mesh_intersection},
    prelude::*,
    shape::Aabb3d,
};
use serde::Serialize;

type Solid<'w> = (
    &'w Mesh3d,
    AnyOf<(
        &'w MeshMaterial3d<StandardMaterial>,
        &'w MeshMaterial3d<SongWeatheredFacadeMaterial>,
    )>,
    &'w GlobalTransform,
    &'w InheritedVisibility,
    &'w Aabb,
    Option<&'w Name>,
);

#[derive(SystemParam)]
pub(crate) struct Scenery<'w, 's> {
    meshes: Res<'w, Assets<Mesh>>,
    solids: Query<'w, 's, Solid<'static>, Without<SkinnedMesh>>,
    surfaces: Res<'w, Assets<StandardMaterial>>,
    facades: Option<Res<'w, Assets<SongWeatheredFacadeMaterial>>>,
    capture: Option<Res<'w, crate::OffscreenCapture>>,
}

// Use the same primitive intersection as Bevy picking after excluding
// animated actors. Never treat GPU-only index data as a triangle soup.
fn distance(mesh: &Mesh, transform: &Affine3A, ray: Ray3d) -> Option<f32> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return None;
    }
    let p = mesh
        .try_attribute(Mesh::ATTRIBUTE_POSITION)
        .ok()?
        .as_float3()?;
    let hit = match mesh.try_indices_option().ok()? {
        Some(Indices::U16(i)) => {
            ray_mesh_intersection(ray, transform, p, None, Some(i), None, Backfaces::Cull)
        }
        Some(Indices::U32(i)) => {
            ray_mesh_intersection(ray, transform, p, None, Some(i), None, Backfaces::Cull)
        }
        None => ray_mesh_intersection::<u32>(ray, transform, p, None, None, None, Backfaces::Cull),
    };
    hit.map(|h| h.distance)
}

#[derive(Serialize)]
pub(super) struct Hit {
    mesh: String,
    distance_m: f32,
}

#[derive(Serialize)]
pub(super) struct Sample {
    head: Option<Hit>,
    chest: Option<Hit>,
}

impl Scenery<'_, '_> {
    // Sparse observations between cuts, plus each named exposure. Use
    // inherited visibility so fast probes can also sample sleeping cameras.
    pub(super) fn sample(
        &self,
        frame: u32,
        hero: bool,
        eye: Vec3,
        head: Vec3,
        chest: Vec3,
    ) -> Option<Sample> {
        let key = self
            .capture
            .as_ref()
            .is_some_and(|c| c.pending_keyframe.is_some());
        if !(key || hero && frame.is_multiple_of(6)) {
            return None;
        }
        let (face, to_face) = Dir3::new_and_length(head - eye).ok()?;
        let (body, to_body) = Dir3::new_and_length(chest - eye).ok()?;
        let rays = [Ray3d::new(eye, face), Ray3d::new(eye, body)];
        // Leave room for the actor's own equipment near each joint.
        let mut limit = [to_face - 0.32, to_body - 0.32];
        let mut nearest = [None, None];
        for (asset, (plain, facade), global, visible, bounds, name) in &self.solids {
            if !visible.get() {
                continue;
            }
            // The general picker constructs boxes for *all* meshes
            // before its filter runs. Match camera culling for signed
            // extents. If bounds are unavailable use the triangles.
            let half = bounds.half_extents.abs();
            let aabb = (bounds.center.is_finite() && half.is_finite())
                .then(|| Aabb3d::new(bounds.center, half));
            let transform = global.affine();
            if !transform.is_finite() || transform.matrix3.determinant() == 0. {
                continue;
            }
            for (index, ray) in rays.iter().copied().enumerate() {
                if let Some(b) = &aabb
                    && ray_aabb_intersection_3d(ray, b, &transform)
                        .is_none_or(|d| d >= limit[index])
                {
                    continue;
                }
                // Resolve material handles only for boxes on the ray.
                let opaque = |m: &StandardMaterial| m.alpha_mode == AlphaMode::Opaque;
                let solid = plain
                    .and_then(|s| self.surfaces.get(&s.0))
                    .is_some_and(opaque)
                    || facade
                        .and_then(|s| self.facades.as_ref()?.get(&s.0))
                        .is_some_and(|m| opaque(&m.base));
                if solid
                    && let Some(mesh) = self.meshes.get(&asset.0)
                    && let Some(d) = distance(mesh, &transform, ray)
                    && d < limit[index]
                {
                    limit[index] = d;
                    nearest[index] = Some((asset, name));
                }
            }
        }
        let [head, chest] = std::array::from_fn(|i| {
            let (asset, name) = nearest[i]?;
            let mesh = asset
                .0
                .path()
                .and_then(|p| p.path().file_name())
                .and_then(|s| s.to_str())
                .or_else(|| name.map(Name::as_str))
                .unwrap_or("procedural")
                .to_owned();
            Some(Hit {
                mesh,
                distance_m: limit[i],
            })
        });
        Some(Sample { head, chest })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn guangzhou_waypost_tiles_cover_both_sightlines() {
        use crate::textures::{SongWeatheredFacadeExt, SongWeatheredFacadeParams};

        // M89 frame 302, with the old 2.55 m tiled slab in the lane.
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut tiles = Assets::<SongWeatheredFacadeMaterial>::default();
        let tile = tiles.add(SongWeatheredFacadeMaterial {
            base: default(),
            extension: SongWeatheredFacadeExt {
                facade_cfg: SongWeatheredFacadeParams {
                    weather_params: Vec4::ZERO,
                    aging_params: Vec4::ZERO,
                    gi_bounce_params: Vec4::ZERO,
                },
            },
        });
        let half = Vec3::new(1.275, 0.14, 0.925);
        world.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(2. * half))),
            MeshMaterial3d(tile.clone()),
            Aabb::from_min_max(-half, half),
            GlobalTransform::from_translation(Vec3::new(1600., 2.88, 4598.)),
            InheritedVisibility::VISIBLE,
        ));
        world.insert_resource(meshes);
        world.insert_resource(Assets::<StandardMaterial>::default());
        world.insert_resource(tiles);
        let shooting = |scene: Scenery| {
            let eye = Vec3::new(1600.88, 3.33, 4600.30);
            let sole = Vec3::new(1601.794, 0.80, 4594.763);
            let seen = scene
                .sample(300, true, eye, sole + Vec3::Y * 1.60, sole + Vec3::Y * 1.1)
                .unwrap();
            [seen.head.is_some(), seen.chest.is_some()]
        };
        assert_eq!(world.run_system_once(shooting).unwrap(), [true, true]);
        world
            .resource_mut::<Assets<SongWeatheredFacadeMaterial>>()
            .get_mut(&tile)
            .unwrap()
            .base
            .alpha_mode = AlphaMode::Blend;
        assert_eq!(world.run_system_once(shooting).unwrap(), [false, false]);
    }

    #[test]
    fn roof_blocks_the_face_but_the_glass_and_far_wall_do_not() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut surfaces = Assets::<StandardMaterial>::default();
        let slab = meshes.add(Cuboid::new(1., 0.4, 0.2));
        for (name, y, z, alpha_mode, visible) in [
            ("glass", 1.6, 1., AlphaMode::Blend, true),
            ("cutaway", 1.6, 1.5, AlphaMode::Opaque, false),
            ("roof", 1.6, 2., AlphaMode::Opaque, true),
            ("wall", 1., 5., AlphaMode::Opaque, true),
            ("pin", 1., 3.9, AlphaMode::Opaque, true),
        ] {
            let mut bounds =
                Aabb::from_min_max(Vec3::new(-0.5, -0.2, -0.1), Vec3::new(0.5, 0.2, 0.1));
            if name == "roof" {
                bounds.half_extents.y *= -1.;
            }
            if name == "pin" {
                bounds.half_extents.x = f32::NAN;
            }
            world.spawn((
                Name::new(name),
                Mesh3d(slab.clone()),
                MeshMaterial3d(surfaces.add(StandardMaterial {
                    alpha_mode,
                    ..default()
                })),
                bounds,
                GlobalTransform::from_translation(Vec3::new(0., y, z)),
                if visible {
                    InheritedVisibility::VISIBLE
                } else {
                    InheritedVisibility::HIDDEN
                },
            ));
        }
        world.insert_resource(meshes);
        world.insert_resource(surfaces);
        world
            .run_system_once(|scene: Scenery| {
                let eye = Vec3::new(0., 1.6, 0.);
                let head = Vec3::new(0., 1.6, 4.);
                let chest = Vec3::new(0., 1., 4.);
                assert!(scene.sample(5, true, eye, head, chest).is_none());
                assert!(scene.sample(6, false, eye, head, chest).is_none());
                let seen = scene.sample(6, true, eye, head, chest).unwrap();
                let face = seen.head.unwrap();
                assert_eq!(face.mesh, "roof");
                assert!((face.distance_m - 1.9).abs() < 1e-4);
                assert!(seen.chest.is_none());
            })
            .unwrap();
    }
}
