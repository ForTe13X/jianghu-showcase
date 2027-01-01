//! One material may be referenced by both the uniform and several skinned parts.
//! Style it once, preserving the dye and authored light independently of our last write.
use super::*;

type MaterialId = AssetId<StandardMaterial>;

#[derive(Clone, Copy, PartialEq)]
struct Channels {
    color: Color,
    light: LinearRgba,
}

impl Channels {
    fn read(mat: &StandardMaterial) -> Self {
        Self {
            color: mat.base_color,
            light: mat.emissive,
        }
    }

    fn write(self, mat: &mut StandardMaterial) {
        mat.base_color = self.color;
        mat.emissive = self.light;
    }
}

pub(super) struct Surface {
    source: Channels,
    applied: Channels,
}

impl Surface {
    // A seasonal change can replace only the dye. Treating the old style's
    // emissive as authored input would accumulate brightness on each switch.
    fn observe(&mut self, live: Channels) {
        if live.color != self.applied.color {
            self.source.color = live.color;
        }
        if live.light != self.applied.light {
            self.source.light = live.light;
        }
    }
}

pub(super) struct Finish {
    pub rim: Vec3,
    pub strength: f32,
    pub blend: f32,
    pub sash_chroma: f32,
}

impl ArtStyleMaterialBaselines {
    /// Changes to the set of hero IDs invalidate the general classification.
    /// A new dye on an existing material needs only this small per-hero pass.
    pub(super) fn apply_hero_surfaces(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        ids: impl Iterator<Item = MaterialId>,
        sash: Option<MaterialId>,
        finish: Finish,
    ) -> bool {
        let active = &mut self.hero_ids;
        active.clear();
        active.extend(ids);
        let mut changed = false;
        self.hero_surfaces.retain(|id, slot| {
            let Some(mat) = materials.get(*id) else {
                changed = true;
                return false;
            };
            if active.contains(id) {
                return true;
            }
            changed = true;
            let live = Channels::read(mat);
            slot.observe(live);
            if live != slot.source {
                slot.source.write(&mut materials.get_mut(*id).unwrap());
            }
            false
        });
        for &id in active.iter() {
            let Some(mat) = materials.get(id) else {
                continue;
            };
            let live = Channels::read(mat);
            let slot = self.hero_surfaces.entry(id).or_insert_with(|| {
                changed = true;
                let source = Channels {
                    color: self.crowd_std_bases.remove(&id).unwrap_or(live.color),
                    light: self
                        .lantern_emissive_bases
                        .remove(&id)
                        .unwrap_or(live.light),
                };
                Surface {
                    source,
                    applied: live,
                }
            });
            slot.observe(live);
            let mut base = slot.source;
            if Some(id) == sash {
                base.color = boost_srgb_chroma(base.color, finish.sash_chroma);
            }
            let (color, light) = apply_hero_focal_value_lift(
                base.color,
                base.light,
                mat.base_color_texture.is_some(),
                finish.rim,
                finish.strength,
                finish.blend,
            );
            slot.applied = Channels { color, light };
            if live != slot.applied {
                slot.applied.write(&mut materials.get_mut(id).unwrap());
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finish(blend: f32) -> Finish {
        Finish {
            rim: Vec3::new(1., 0.87, 0.69),
            strength: 0.46,
            blend,
            sash_chroma: 1.12,
        }
    }

    #[test]
    fn one_coat_shared_by_the_rig_and_palette_receives_one_lift_per_dye() {
        let mut cache = ArtStyleMaterialBaselines::default();
        let mut mats = Assets::<StandardMaterial>::default();
        let coat = mats.add(StandardMaterial {
            base_color: Color::srgb(0.25, 0.24, 0.23),
            emissive: LinearRgba::BLACK,
            ..default()
        });
        let id = coat.id();
        let inputs = [id, id, id];
        for s in [0.22, 0.35, 0.22] {
            let dye = Color::srgb(s, 0.33, 0.28);
            mats.get_mut(id).unwrap().base_color = dye;
            for w in [1., 0., 1., 1.] {
                let cfg = finish(w);
                let expected = apply_hero_focal_value_lift(
                    dye,
                    LinearRgba::BLACK,
                    false,
                    cfg.rim,
                    cfg.strength,
                    w,
                );
                cache.apply_hero_surfaces(&mut mats, inputs.into_iter(), None, cfg);
                let m = mats.get(id).unwrap();
                assert_eq!((m.base_color, m.emissive), expected);
                assert_eq!(cache.hero_surfaces.len(), 1);
            }
        }
    }

    #[test]
    fn textured_brocade_uses_physical_lighting_and_retains_authored_emission() {
        let mut cache = ArtStyleMaterialBaselines::default();
        let mut mats = Assets::<StandardMaterial>::default();
        let dye = Color::srgba(0.92, 0.94, 0.86, 0.75);
        let coat = mats.add(StandardMaterial {
            base_color: dye,
            base_color_texture: Some(Handle::default()),
            ..default()
        });
        for light in [LinearRgba::BLACK, LinearRgba::new(0.03, 0.01, 0.02, 0.9)] {
            mats.get_mut(coat.id()).unwrap().emissive = light;
            for w in [0., 0.4, 1., 0.] {
                cache.apply_hero_surfaces(
                    &mut mats,
                    [coat.id(), coat.id()].into_iter(),
                    None,
                    finish(w),
                );
                let m = mats.get(coat.id()).unwrap();
                assert_eq!(m.base_color, dye);
                assert_eq!(m.emissive, light);
                assert!(m.emissive_texture.is_none());
            }
        }
    }

    #[test]
    fn returning_a_borrowed_robe_keeps_changes_to_individual_channels() {
        let mut cache = ArtStyleMaterialBaselines::default();
        let mut mats = Assets::<StandardMaterial>::default();
        let dye = Color::srgb(0.32, 0.45, 0.19);
        let robe = mats.add(StandardMaterial {
            base_color: boost_srgb_chroma(dye, 0.74),
            ..default()
        });
        let id = robe.id();
        cache.crowd_std_bases.insert(id, dye);
        assert!(cache.apply_hero_surfaces(&mut mats, [id].into_iter(), None, finish(1.)));
        assert!(!cache.crowd_std_bases.contains_key(&id));
        let light = LinearRgba::new(0.04, 0.006, 0.02, 1.);
        mats.get_mut(id).unwrap().emissive = light;
        assert!(!cache.apply_hero_surfaces(&mut mats, [id].into_iter(), None, finish(0.6)));
        assert!(cache.apply_hero_surfaces(&mut mats, std::iter::empty(), None, finish(0.6)));
        let live = mats.get(id).unwrap();
        assert_eq!((live.base_color, live.emissive), (dye, light));
        assert!(!cache.apply_hero_surfaces(&mut mats, std::iter::empty(), None, finish(0.6)));
        assert!(cache.apply_hero_surfaces(&mut mats, [id].into_iter(), None, finish(1.)));
        mats.remove(id);
        assert!(cache.apply_hero_surfaces(&mut mats, [id].into_iter(), None, finish(1.)));
        assert!(cache.hero_surfaces.is_empty());
    }

    #[test]
    fn vertex_coloured_brows_keep_their_ink_in_both_styles() {
        use bevy::mesh::skinning::SkinnedMesh;

        let mut world = World::new();
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.init_resource::<ArtStyleMaterialBaselines>();
        let mut materials = Assets::<StandardMaterial>::default();
        let ink = Color::linear_rgb(0.07, 0.05, 0.04);
        let brows = materials.add(StandardMaterial {
            base_color: ink,
            ..default()
        });
        // The marker covers the entire hero hierarchy, including the
        // untextured skinning primitives of the fitted traveller.
        world.spawn((
            HeroRigMatBound,
            MeshMaterial3d(brows.clone()),
            SkinnedMesh {
                inverse_bindposes: default(),
                joints: Vec::new(),
            },
        ));
        world.insert_resource(materials);
        for style in [ArtStyleOption::SongPhotoreal, ArtStyleOption::GuomanHuijuan] {
            world.insert_resource(ActiveArtStyle::new(style));
            world.run_system_cached(apply_art_style_preset).unwrap();
            let m = world
                .resource::<Assets<StandardMaterial>>()
                .get(brows.id())
                .unwrap();
            assert_eq!((m.base_color, m.emissive), (ink, LinearRgba::BLACK));
        }
    }

    #[test]
    fn rebinding_one_rig_slot_releases_the_old_material_even_at_the_same_asset_count() {
        let mut world = World::new();
        world.insert_resource(GuomanArtStyleLibrary::default());
        world.insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
        world.insert_resource(TimeOfDay {
            phase: 0.12,
            target_phase: 0.12,
        });
        world.init_resource::<ArtStyleMaterialBaselines>();
        let mut mats = Assets::<StandardMaterial>::default();
        let base = Color::srgb(0.33, 0.32, 0.34);
        let mut coat = || {
            mats.add(StandardMaterial {
                base_color: base,
                ..default()
            })
        };
        let a = coat();
        let b = coat();
        let entity = world
            .spawn((HeroRigMatBound, MeshMaterial3d(a.clone())))
            .id();
        world.insert_resource(mats);
        world.run_system_cached(apply_art_style_preset).unwrap();
        let first = world
            .resource::<Assets<StandardMaterial>>()
            .get(a.id())
            .unwrap()
            .emissive;
        assert!(first.red > 0.1);
        world.entity_mut(entity).insert(MeshMaterial3d(b.clone()));
        world.run_system_cached(apply_art_style_preset).unwrap();
        let mats = world.resource::<Assets<StandardMaterial>>();
        let released = mats.get(a.id()).unwrap();
        assert_eq!(released.base_color, base);
        assert_eq!(released.emissive, LinearRgba::BLACK);
        assert_eq!(mats.get(b.id()).unwrap().emissive, first);
        world.entity_mut(entity).remove::<HeroRigMatBound>();
        world.run_system_cached(apply_art_style_preset).unwrap();
        assert!(
            world
                .resource::<ArtStyleMaterialBaselines>()
                .hero_surfaces
                .is_empty()
        );
        assert_eq!(
            world
                .resource::<Assets<StandardMaterial>>()
                .get(b.id())
                .unwrap()
                .emissive,
            LinearRgba::BLACK
        );
    }
}
