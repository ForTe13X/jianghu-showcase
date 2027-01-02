//! Bind actor-local finishes to the fitted traveller, Zhang and Gu.
//! Other instances of the same GLB keep the shared source material.
use crate::{guoman_style::ActiveArtStyle, wave1_render::LakeResident};
use bevy::{
    mesh::skinning::SkinnedMesh,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub(crate) type Skin = ExtendedMaterial<StandardMaterial, Tissue>;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(crate) struct Tissue {
    // Skin uses RGB probe weights and the step in mm. Hair uses X for
    // the spread across the comb and leaves the other probes inactive.
    #[uniform(100)]
    profile: Vec4,
    // Same binding, independently reversible as the art preset changes.
    #[uniform(100)]
    wash: f32,
    #[uniform(100)]
    layer: u32,
}

impl MaterialExtension for Tissue {
    fn fragment_shader() -> ShaderRef {
        "shaders/skin.wesl".into()
    }
}

fn wash_weight(style: Option<&ActiveArtStyle>) -> f32 {
    style
        .map(|s| s.guoman_blend)
        .filter(|v| v.is_finite())
        .unwrap_or(0.)
        .clamp(0., 1.)
}

fn optical(mut base: StandardMaterial, wash: f32) -> Skin {
    // Select the PBR transmission path. Actual transport is per vertex.
    base.diffuse_transmission = 0.1;
    base.thickness = 0.028;
    // Preserve Houdini 22 Copernicus ORM pore/lip roughness without Bevy 0.5x double-crush.
    if base.metallic_roughness_texture.is_some() {
        base.perceptual_roughness = base.perceptual_roughness.max(0.95);
    }
    Skin {
        base,
        extension: Tissue {
            profile: Vec4::new(0.48, 0.25, 0.13, 3.65),
            wash,
            layer: Layer::Skin as u32,
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum Layer {
    Skin = 0,
    Cloth = 1,
    Mantle = 2,
    Hair = 3,
    RidingCoat = 4,
}

impl Layer {
    // These are the glTF nodes actually drawn on a fitted actor. The
    // fallback sash stays under the uniform system's own control.
    fn for_node(node: &str) -> Option<Self> {
        if node == "song_hero_xingzhe_27j_OuterGarment" {
            return Some(Self::RidingCoat);
        }
        match node.rsplit_once("_27j_")?.1 {
            "BodyMesh" => Some(Self::Skin),
            "OuterGarment" | "InnerShirt" | "SongJiaolingLapel" | "SongInnerCollar"
            | "SongBeiziLapels" => Some(Self::Cloth),
            "SongRiverMantle" | "DaoistMantle" | "BossMantle" => Some(Self::Mantle),
            "SongHairCap" | "Topknot" | "MaidenBun" | "MaidenBackHair" | "HairCards"
            | "GroomHair" | "TempleLocks" | "HairStrands" => Some(Self::Hair),
            _ => None,
        }
    }

    fn bind(self, mut base: StandardMaterial, wash: f32) -> Skin {
        if self == Self::Skin {
            return optical(base, wash);
        }
        // The cut is a single sheet below the belt. A grazing ray through
        // the vent can see only the back of the far panel. Keep the turned
        // face on this instance through a change of outfit or a late mip.
        if self == Self::RidingCoat {
            base.double_sided = true;
            base.cull_mode = None;
        }
        // Houdini 22 Copernicus ORM maps carry full calibrated roughness/metallic channels
        // (including metallic gold-thread embroidery on silk/mantles); keep multiplier near 1.0
        // without double-crushing roughness or wiping metallic!
        if base.metallic_roughness_texture.is_some() {
            base.perceptual_roughness = base.perceptual_roughness.max(0.92);
        }
        let profile = if self == Self::Hair {
            // Enable Bevy's anisotropic BRDF on this instance alone. Groom hair cards using
            // `AlphaMode::Mask` also stay double-sided so wispy temple locks read cleanly from all angles.
            base.anisotropy_strength = base.anisotropy_strength.max(0.64);
            if matches!(base.alpha_mode, AlphaMode::Mask(_)) {
                base.double_sided = true;
                base.cull_mode = None;
            }
            Vec4::X * base.anisotropy_strength
        } else {
            Vec4::ZERO
        };
        Skin {
            base,
            extension: Tissue {
                profile,
                wash,
                layer: self as u32,
            },
        }
    }
}

#[derive(Component)]
pub(crate) struct Source(Handle<StandardMaterial>, Layer);

impl Source {
    pub(crate) fn is_skin(&self) -> bool {
        self.1 == Layer::Skin
    }

    pub(crate) fn id(&self) -> AssetId<StandardMaterial> {
        self.0.id()
    }

    pub(super) fn fabric(&self) -> Option<&Handle<StandardMaterial>> {
        matches!(self.1, Layer::Cloth | Layer::RidingCoat | Layer::Mantle).then_some(&self.0)
    }

    /// The instance retains the same layer, wash, skeleton and material
    /// handle. A dye change can reuse a handle whose base changed this tick.
    pub(super) fn select_fabric(&mut self, fabric: Handle<StandardMaterial>) {
        debug_assert!(self.fabric().is_some());
        self.0 = fabric;
    }
}

fn portrait(performer: bool, featured: bool, resident: Option<&LakeResident>) -> bool {
    performer || featured || resident.is_some_and(|r| r.0 == LakeResident::BOATMAN)
}

type Loaded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Mesh3d,
        &'static MeshMaterial3d<StandardMaterial>,
        &'static ChildOf,
    ),
    (With<SkinnedMesh>, Added<Mesh3d>),
>;

#[allow(clippy::too_many_arguments)]
pub(crate) fn attach(
    mut commands: Commands,
    loaded: Loaded,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    cast: Query<super::ActorRole>,
    meshes: Res<Assets<Mesh>>,
    surfaces: (Res<Assets<StandardMaterial>>, ResMut<Assets<Skin>>),
    style: Option<Res<ActiveArtStyle>>,
) {
    let (materials, mut skins) = surfaces;
    for (entity, mesh, surface, parent) in &loaded {
        let Ok(name) = names.get(parent.parent()) else {
            continue;
        };
        let Some(layer) = Layer::for_node(name.as_str()) else {
            continue;
        };
        if (layer == Layer::Skin
            && !meshes
                .get(mesh.id())
                .is_some_and(|m| m.contains_attribute(Mesh::ATTRIBUTE_UV_1)))
            || !parents.iter_ancestors(entity).any(|e| {
                cast.get(e).is_ok_and(|role| {
                    portrait(
                        role.performer,
                        role.companion || role.preview,
                        role.resident,
                    )
                })
            })
        {
            continue;
        }
        if let Some(base) = materials.get(surface.id()) {
            let allow_masked_hair =
                layer == Layer::Hair && matches!(base.alpha_mode, AlphaMode::Mask(_));
            if layer != Layer::Skin && base.alpha_mode != AlphaMode::Opaque && !allow_masked_hair {
                continue;
            }
            let handle = skins.add(layer.bind(base.clone(), wash_weight(style.as_deref())));
            commands
                .entity(entity)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((MeshMaterial3d(handle), Source(surface.0.clone(), layer)));
            if layer == Layer::Skin {
                eprintln!("[hm08] skin transport on {}", name.as_str());
            } else {
                eprintln!("[hm08] fitted {layer:?} on {}", name.as_str());
            }
        }
    }
}

// The filter can finish after the actor has been attached. Follow only
// the original handles so the filtered image also reaches this binding.
pub(crate) fn refresh(
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    active: Query<(Ref<Source>, &MeshMaterial3d<Skin>)>,
    materials: Res<Assets<StandardMaterial>>,
    mut skins: ResMut<Assets<Skin>>,
    style: Option<Res<ActiveArtStyle>>,
) {
    // A transition can start before the source texture arrives. Update
    // only live instances and keep the material handle throughout. An
    // idle render must not queue a fresh material upload every frame.
    let wash = wash_weight(style.as_deref());
    for (source, handle) in &active {
        if source.is_changed()
            && let Some(base) = materials.get(source.id())
            && let Some(mut target) = skins.get_mut(handle.id())
        {
            *target = source.1.bind(base.clone(), wash);
        } else if skins
            .get(handle.id())
            .is_some_and(|s| s.extension.wash != wash)
            && let Some(mut target) = skins.get_mut(handle.id())
        {
            target.extension.wash = wash;
        }
    }
    for event in events.read() {
        let (AssetEvent::Modified { id } | AssetEvent::LoadedWithDependencies { id }) = event
        else {
            continue;
        };
        for (original, handle) in &active {
            if !original.is_changed()
                && original.0.id() == *id
                && let Some(base) = materials.get(*id)
                && let Some(mut target) = skins.get_mut(handle.id())
            {
                *target = original.1.bind(base.clone(), wash);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qinghe_weave_survives_a_return_without_borrowing_skin_transport() {
        let map = |name: &str| Layer::for_node(&format!("song_hero_xingzhe_27j_{name}"));
        assert_eq!(map("BodyMesh"), Some(Layer::Skin));
        assert_eq!(map("OuterGarment"), Some(Layer::RidingCoat));
        assert_eq!(map("InnerShirt"), Some(Layer::Cloth));
        assert_eq!(
            Layer::for_node("song_merchant_zhang_27j_OuterGarment"),
            Some(Layer::Cloth)
        );
        assert_eq!(map("SongRiverMantle"), Some(Layer::Mantle));
        assert_eq!(map("SongHairCap"), Some(Layer::Hair));
        assert_eq!(map("Topknot"), Some(Layer::Hair));
        assert_eq!(map("Eye.L"), None);
        assert_eq!(map("SongDiexieBelt"), None);
        assert_eq!(map("Topknot.001"), None);
        assert_eq!(Layer::for_node("other_OuterGarment"), None);

        let mut app = App::new();
        let mut bases = Assets::<StandardMaterial>::default();
        let mut skins = Assets::<Skin>::default();
        let base = StandardMaterial {
            base_color: Color::srgb(0.17, 0.23, 0.45),
            perceptual_roughness: 0.57,
            ..default()
        };
        let src = bases.add(base.clone());
        let other = bases.add(base.clone());
        let layers = [Layer::Cloth, Layer::Hair, Layer::Mantle, Layer::RidingCoat];
        let handles = layers.map(|l| skins.add(l.bind(base.clone(), 0.)));
        for (layer, h) in layers.into_iter().zip(&handles) {
            let s = Source(src.clone(), layer);
            assert!(!s.is_skin());
            app.world_mut().spawn((s, MeshMaterial3d(h.clone())));
        }
        app.insert_resource(skins)
            .insert_resource(bases)
            .insert_resource(ActiveArtStyle::default())
            .add_message::<AssetEvent<StandardMaterial>>()
            .add_systems(Update, refresh);
        for wash in [0.31, 1., 0.74, 0.] {
            app.world_mut()
                .resource_mut::<ActiveArtStyle>()
                .guoman_blend = wash;
            let rough = 0.5 + 0.2 * wash;
            app.world_mut()
                .resource_mut::<Assets<StandardMaterial>>()
                .get_mut(src.id())
                .unwrap()
                .perceptual_roughness = rough;
            app.world_mut()
                .write_message(AssetEvent::<StandardMaterial>::Modified { id: src.id() });
            app.update();
            let instances = app.world().resource::<Assets<Skin>>();
            assert_eq!(instances.len(), layers.len());
            let standard = app.world().resource::<Assets<StandardMaterial>>();
            assert_eq!(standard.get(other.id()).unwrap().perceptual_roughness, 0.57);
            for (layer, h) in layers.into_iter().zip(&handles) {
                let cloth = instances.get(h.id()).unwrap();
                assert_eq!(cloth.base.base_color, base.base_color);
                assert_eq!(cloth.base.perceptual_roughness, rough);
                assert_eq!(cloth.base.diffuse_transmission, 0.);
                assert_eq!(cloth.base.double_sided, layer == Layer::RidingCoat);
                assert_eq!(cloth.base.cull_mode.is_none(), layer == Layer::RidingCoat);
                assert_eq!(cloth.extension.layer, layer as u32);
                let strength = if layer == Layer::Hair { 0.64 } else { 0. };
                assert_eq!(cloth.base.anisotropy_strength, strength);
                assert_eq!(cloth.extension.profile, Vec4::X * strength);
                assert_eq!(standard.get(src.id()).unwrap().anisotropy_strength, 0.);
                assert_eq!(cloth.extension.wash, wash);
            }
        }
    }

    #[test]
    fn qinghe_style_change_reuses_skin_through_a_late_texture_and_return() {
        let mut app = App::new();
        let mut bases = Assets::<StandardMaterial>::default();
        let mut skins = Assets::<Skin>::default();
        let source = bases.add(StandardMaterial::default());
        let instance = skins.add(optical(bases.get(source.id()).unwrap().clone(), 0.));
        let other = skins.add(optical(bases.get(source.id()).unwrap().clone(), 0.));
        app.insert_resource(bases)
            .insert_resource(skins)
            .add_message::<AssetEvent<StandardMaterial>>()
            .add_systems(Update, refresh);
        app.world_mut().spawn((
            Source(source.clone(), Layer::Skin),
            MeshMaterial3d(instance.clone()),
        ));
        let sample = |app: &App| {
            let skins = app.world().resource::<Assets<Skin>>();
            assert_eq!(skins.get(other.id()).unwrap().extension.wash, 0.);
            let skin = skins.get(instance.id()).unwrap();
            assert_eq!(skin.extension.profile.w, 3.65);
            assert_eq!(skin.base.diffuse_transmission, 0.1);
            (skin.extension.wash, skin.base.metallic)
        };
        app.update();
        assert_eq!(sample(&app), (0., 0.));
        app.insert_resource(ActiveArtStyle::default());
        for (amount, expected) in [(0.31, 0.31), (1., 1.), (1.1, 1.), (0.54, 0.54)] {
            app.world_mut()
                .resource_mut::<ActiveArtStyle>()
                .guoman_blend = amount;
            app.update();
            assert_eq!(sample(&app), (expected, 0.));
        }
        let id = source.id();
        app.world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .get_mut(id)
            .unwrap()
            .metallic = 0.125;
        app.world_mut()
            .write_message(AssetEvent::<StandardMaterial>::Modified { id });
        app.update();
        assert_eq!(sample(&app), (0.54, 0.125));
        for amount in [0., f32::NAN, -1.] {
            app.world_mut()
                .resource_mut::<ActiveArtStyle>()
                .guoman_blend = amount;
            app.update();
            assert_eq!(sample(&app), (0., 0.125));
        }
        app.world_mut().remove_resource::<ActiveArtStyle>();
        app.update();
        assert_eq!(sample(&app), (0., 0.125));
    }

    #[test]
    fn linan_gu_and_the_silk_merchant_share_a_rig_but_keep_separate_skin_bindings() {
        use crate::wave1_render::lake_role;
        assert_eq!(lake_role(27), lake_role(29));
        for id in 24..=29 {
            assert_eq!(
                portrait(false, false, Some(&LakeResident::new(id, None))),
                id == 27
            );
        }
        assert!(portrait(true, false, None));
        assert!(portrait(false, true, None));
        assert!(!portrait(false, false, None));
        for (part, layer) in [
            ("MaidenBun", Layer::Hair),
            ("MaidenBackHair", Layer::Hair),
            ("SongBeiziLapels", Layer::Cloth),
        ] {
            assert_eq!(
                Layer::for_node(&format!("song_heroine_linwan_27j_{part}")),
                Some(layer)
            );
        }
    }

    #[test]
    fn qinghe_tissue_uses_the_source_maps_without_changing_a_crowd_instance() {
        let mut images = Assets::<Image>::default();
        let mat = StandardMaterial {
            base_color_texture: Some(images.add(Image::default())),
            normal_map_texture: Some(images.add(Image::default())),
            metallic_roughness_texture: Some(images.add(Image::default())),
            ..default()
        };
        let skin = optical(mat.clone(), 0.);
        assert_eq!(skin.base.base_color_texture, mat.base_color_texture);
        assert_eq!(skin.base.normal_map_texture, mat.normal_map_texture);
        assert_eq!(
            skin.base.metallic_roughness_texture,
            mat.metallic_roughness_texture
        );
        assert_eq!(mat.diffuse_transmission, 0.);
        assert!(skin.base.diffuse_transmission > 0.);
        let weights = skin.extension.profile.truncate();
        assert!(
            1. >= weights.x && weights.x > weights.y && weights.y > weights.z && weights.z > 0.
        );
    }

    #[test]
    fn w23_houdini22_groom_hair_cards_gold_orm_silk_and_boss_layers_preserve_pbr_channels() {
        assert_eq!(
            Layer::for_node("song_boss_jiansheng_27j_BodyMesh"),
            Some(Layer::Skin)
        );
        assert_eq!(
            Layer::for_node("song_boss_jiansheng_27j_DaoistMantle"),
            Some(Layer::Mantle)
        );
        assert_eq!(
            Layer::for_node("song_boss_dugu_27j_HairCards"),
            Some(Layer::Hair)
        );
        assert_eq!(
            Layer::for_node("song_hero_xingzhe_27j_TempleLocks"),
            Some(Layer::Hair)
        );

        let mut images = Assets::<Image>::default();
        let orm = images.add(Image::default());

        // Groom layered hair cards (`AlphaMode::Mask`) preserve mask, become double-sided,
        // keep full ORM roughness multiplier, and enable anisotropic comb sheen.
        let hair_card = Layer::Hair.bind(
            StandardMaterial {
                alpha_mode: AlphaMode::Mask(0.45),
                metallic_roughness_texture: Some(orm.clone()),
                perceptual_roughness: 1.0,
                ..default()
            },
            0.0,
        );
        assert_eq!(hair_card.base.alpha_mode, AlphaMode::Mask(0.45));
        assert!(hair_card.base.double_sided && hair_card.base.cull_mode.is_none());
        assert_eq!(hair_card.base.anisotropy_strength, 0.64);
        assert_eq!(hair_card.base.perceptual_roughness, 1.0);

        // Metallic gold-thread embroidered silk (`metallic = 1.0`, ORM blue mask) preserves metallic & ORM!
        let brocade = Layer::RidingCoat.bind(
            StandardMaterial {
                metallic: 1.0,
                perceptual_roughness: 1.0,
                metallic_roughness_texture: Some(orm),
                ..default()
            },
            0.0,
        );
        assert_eq!(brocade.base.metallic, 1.0);
        assert_eq!(brocade.base.perceptual_roughness, 1.0);
        assert!(brocade.base.metallic_roughness_texture.is_some());
    }
}
