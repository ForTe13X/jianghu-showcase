//! A hand socket owns its replacement model and the grip it displaced.
//! Only the rendered main hand supplies a trail. Simulation owns reach.
use super::grip;
use bevy::{
    ecs::system::SystemParam, mesh::VertexAttributeValues, prelude::*,
    world_serialization::WorldInstance,
};
use jianghu_core::{HeroUniformId, WeaponClass};

#[cfg(test)]
mod tests;

#[derive(Component)]
pub(crate) struct HeroWeaponVisual {
    pub(super) class: WeaponClass,
    pub(super) offhand: bool,
    forged: Option<Handle<WorldAsset>>,
    original: Option<(Handle<WorldAsset>, Transform)>,
    hand: bool,
}

impl HeroWeaponVisual {
    pub(super) fn new(class: WeaponClass, offhand: bool) -> Self {
        Self {
            class,
            offhand,
            forged: None,
            original: None,
            hand: false,
        }
    }

    pub(super) fn on_hand(mut self, hand: bool) -> Self {
        self.hand = hand;
        self
    }

    pub(super) fn mounted_class(&self) -> Option<WeaponClass> {
        (self.hand && self.original.is_some() && !self.offhand).then_some(self.class)
    }
}

pub(super) fn load_forged(
    server: &AssetServer,
    class: WeaponClass,
    offhand: bool,
) -> Handle<WorldAsset> {
    let path = match class {
        WeaponClass::Jian => "models/rbd_vat/weapons/jian.glb",
        WeaponClass::Dadao => "models/rbd_vat/weapons/dadao.glb",
        WeaponClass::Qiang => "models/rbd_vat/weapons/qiang.glb",
        WeaponClass::Tiegon => "models/rbd_vat/weapons/tiegon.glb",
        WeaponClass::Tieshan => "models/rbd_vat/weapons/tieshan.glb",
        WeaponClass::Shuangbi if offhand => "models/rbd_vat/weapons/shuangbi_offhand.glb",
        WeaponClass::Shuangbi => "models/rbd_vat/weapons/shuangbi.glb",
    };
    server.load(GltfAssetLabel::Scene(0).from_asset(path))
}

/// Bevy despawns the previous world instance on a change to WorldAssetRoot.
/// Keep serving the original while loading and never rewrite an unchanged root.
pub(super) fn switch_models(
    sim: Res<crate::SimRes>,
    server: Option<Res<AssetServer>>,
    worlds: Option<Res<Assets<WorldAsset>>>,
    instances: Option<Res<WorldInstanceSpawner>>,
    mut sockets: Query<(
        &mut HeroWeaponVisual,
        &mut WorldAssetRoot,
        &mut Transform,
        Option<&WorldInstance>,
    )>,
) {
    let requested =
        sim.0.combat_physics_v2_enabled || sim.0.hero_build.uniform == HeroUniformId::SixDoorsFeiyu;
    for (mut weapon, mut root, mut pose, instance) in &mut sockets {
        if requested
            && weapon.forged.is_none()
            && let Some(server) = server.as_deref()
        {
            weapon.forged = Some(load_forged(server, weapon.class, weapon.offhand));
        }
        let Some(model) = weapon.forged.as_ref() else {
            continue;
        };
        if weapon.original.is_some() && root.0 != *model {
            // Another outfit replaced the socket. Its grip supersedes the old one.
            weapon.original = None;
            continue;
        }
        // A despawn request cannot cancel Bevy's queued spawn. The old
        // instance would attach later beside the replacement.
        if let Some(instance) = instance
            && !instances
                .as_deref()
                .is_some_and(|s| s.instance_is_ready(**instance))
        {
            continue;
        }
        if requested
            && worlds.as_deref().is_some_and(|w| w.contains(model))
            && server
                .as_deref()
                .is_some_and(|s| s.is_loaded_with_dependencies(model.id()))
        {
            if root.0 != *model {
                let original = std::mem::replace(&mut root.0, model.clone());
                weapon.original = Some((original, *pose));
                if weapon.hand {
                    *pose = grip::socket(weapon.class, weapon.offhand);
                } else {
                    pose.scale = Vec3::ONE;
                }
            }
        } else if let Some((original, mount)) = weapon.original.as_ref() {
            root.0 = original.clone();
            if weapon.hand {
                *pose = *mount;
            } else {
                pose.scale = mount.scale;
            }
            weapon.original = None;
        }
    }
}

type Hand<'w> = (
    Entity,
    &'w HeroWeaponVisual,
    &'w Visibility,
    &'w GlobalTransform,
);

type Rival<'w> = (
    Entity,
    &'w super::opponents::Mounted,
    &'w InheritedVisibility,
    &'w GlobalTransform,
);

/// A glTF scene has one top-level entity. Use its generation as the cache
/// key, so reloading a scene also invalidates its tip and ribbon history.
#[derive(SystemParam)]
pub(crate) struct DrawnBlade<'w, 's> {
    hands: Query<'w, 's, Hand<'static>>,
    rivals: Query<'w, 's, Rival<'static>>,
    children: Query<'w, 's, &'static Children>,
    parts: Query<
        'w,
        's,
        (
            &'static Transform,
            &'static ChildOf,
            Option<&'static Mesh3d>,
        ),
    >,
    tip: Local<'s, Option<(Entity, Vec3)>>,
}

pub(crate) struct BladeObservation {
    pub generation: Entity,
    pub class: WeaponClass,
    pub grip: GlobalTransform,
    pub tip: Vec3,
    /// Only a visible, mounted pair contributes a second measured socket.
    pub mate: Option<GlobalTransform>,
    /// The forged mesh replaced the original at its hand socket.
    pub mounted: bool,
}

impl DrawnBlade<'_, '_> {
    pub(crate) fn endpoints(&mut self, meshes: &Assets<Mesh>) -> Option<(Entity, Vec3, Vec3)> {
        self.observed(meshes)
            .map(|d| (d.generation, d.grip.translation(), d.tip))
    }

    fn mate(&self, class: WeaponClass) -> Option<GlobalTransform> {
        if !class.dual_wield() {
            return None;
        }
        let mut others = self
            .hands
            .iter()
            .filter(|(_, w, vis, _)| w.class == class && w.offhand && **vis == Visibility::Visible);
        let (root, weapon, _, grip) = others.next()?;
        if others.next().is_some()
            || !weapon.hand
            || weapon.original.is_none()
            || self.children.get(root).ok()?.len() != 1
            || !grip.affine().is_finite()
        {
            return None;
        }
        Some(*grip)
    }

    pub(crate) fn observed(&mut self, meshes: &Assets<Mesh>) -> Option<BladeObservation> {
        let mut drawn = self
            .hands
            .iter()
            .filter(|(_, weapon, vis, ..)| !weapon.offhand && **vis == Visibility::Visible);
        let (root, weapon, _, grip) = drawn.next()?;
        if drawn.next().is_some() {
            return None;
        }
        let &[id] = &self.children.get(root).ok()?[..] else {
            return None;
        };
        let tip = match *self.tip {
            Some((cached, point)) if cached == id => point,
            _ => {
                let point = self.measure(root, meshes)?;
                *self.tip = Some((id, point));
                point
            }
        };
        let hilt = grip.translation();
        let tip = grip.transform_point(tip);
        let mounted = weapon.mounted_class().is_some();
        (hilt.is_finite() && tip.is_finite() && hilt.distance_squared(tip) > 1e-8).then_some(
            BladeObservation {
                generation: id,
                class: weapon.class,
                grip: *grip,
                tip,
                mounted,
                mate: if mounted {
                    self.mate(weapon.class)
                } else {
                    None
                },
            },
        )
    }

    /// Read the actual opposing scene for a crossing. Stale or duplicate
    /// instances never supply a tip. A pair must share owner and class.
    pub(crate) fn opponent(&self, meshes: &Assets<Mesh>, agent: i32) -> Option<BladeObservation> {
        let unique = |left| {
            let mut instances = self.rivals.iter().filter(|(_, item, vis, _)| {
                item.agent == agent && item.offhand == left && vis.get()
            });
            let (root, item, _, grip) = instances.next()?;
            let &[id] = &self.children.get(root).ok()?[..] else {
                return None;
            };
            (instances.next().is_none() && grip.affine().is_finite())
                .then_some((root, id, item.class, *grip))
        };
        let (root, generation, class, grip) = unique(false)?;
        let tip = grip.transform_point(self.measure(root, meshes)?);
        let mate = if class.dual_wield() {
            unique(true)
                .filter(|(_, _, second, _)| *second == class)
                .map(|(_, _, _, t)| t)
        } else {
            None
        };
        (tip.is_finite() && tip.distance_squared(grip.translation()) > 1e-8).then_some(
            BladeObservation {
                generation,
                class,
                grip,
                tip,
                mounted: true,
                mate,
            },
        )
    }

    /// The glTF grip is at the origin and the blade points along local +Y.
    /// Keep node rotations and offsets, including the curve of the dao.
    /// Working in grip space avoids cancellation far from the world origin.
    fn measure(&self, root: Entity, meshes: &Assets<Mesh>) -> Option<Vec3> {
        let mut top = f32::NEG_INFINITY;
        let mut low = Vec3::ZERO;
        let mut high = Vec3::ZERO;
        for entity in self.children.iter_descendants(root) {
            let Ok((local, parent, Some(mesh))) = self.parts.get(entity) else {
                continue;
            };
            let mut to_grip = local.compute_affine();
            let mut ancestor = parent.parent();
            while ancestor != root {
                let (node, parent, _) = self.parts.get(ancestor).ok()?;
                to_grip = node.compute_affine() * to_grip;
                ancestor = parent.parent();
            }
            let VertexAttributeValues::Float32x3(positions) = meshes
                .get(mesh.id())?
                .try_attribute(Mesh::ATTRIBUTE_POSITION)
                .ok()?
            else {
                return None;
            };
            for vertex in positions {
                let p = to_grip.transform_point(Vec3::from_array(*vertex));
                if !p.is_finite() {
                    return None;
                }
                // Centre the top 0.1 mm band so duplicated vertices and mesh
                // iteration order cannot bias the tip towards one side.
                let band = (p.y * 10_000.0).round();
                if band > top {
                    top = band;
                    low = p;
                    high = p;
                } else if band == top {
                    low = low.min(p);
                    high = high.max(p);
                }
            }
        }
        (top > 0.).then(|| Vec3::new((low.x + high.x) * 0.5, high.y, (low.z + high.z) * 0.5))
    }
}
