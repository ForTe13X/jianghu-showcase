//! Reversible material selection for the fitted player. The imported mesh
//! and the scene's shared materials always remain available for undressing.
use super::{ActorMaterials, dead_blend::HeroLocoSotaRuntime, skin};
use crate::{
    SimRes,
    chargen_v2::SeasonalAttireMode,
    song_cloth::{CharacterClothPanel, CharacterGarmentCloth},
};
use bevy::{
    mesh::{VertexAttributeValues, skinning::SkinnedMesh},
    prelude::*,
};
use jianghu_core::HeroUniformId;
use jianghu_world::WorldRegionId;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Outfit {
    pub uniform: HeroUniformId,
    pub season: SeasonalAttireMode,
    pub region: WorldRegionId,
}

impl Outfit {
    fn uses_dye(self) -> bool {
        self.uniform != HeroUniformId::XingzheCloth || self.season != SeasonalAttireMode::Standard
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece {
    Coat,
    Facing,
    Mantle,
    Lining,
    Boots,
}

impl Piece {
    fn named(name: &str) -> Option<Self> {
        match name.rsplit_once("_27j_")?.1 {
            "OuterGarment" => Some(Self::Coat),
            "SongJiaolingLapel" | "Cuff_L" | "Cuff_R" => Some(Self::Facing),
            "SongRiverMantle" => Some(Self::Mantle),
            "Trousers" | "SongXingteng_L" | "SongXingteng_R" | "InnerShirt" | "SongInnerCollar" => {
                Some(Self::Lining)
            }
            "BootUpper_L" | "BootUpper_R" | "BootSole_L" | "BootSole_R" | "BootWelt_L"
            | "BootWelt_R" => Some(Self::Boots),
            _ => None,
        }
    }

    fn dye(self, actor: &ActorMaterials) -> Option<(Outfit, &Handle<StandardMaterial>)> {
        let outfit = actor.outfit?;
        if !outfit.uses_dye() {
            return match self {
                Self::Coat => Some((outfit, actor.lake_robe.as_ref()?)),
                _ => None,
            };
        }
        if outfit.uniform == HeroUniformId::SixDoorsFeiyu
            && outfit.season == SeasonalAttireMode::Standard
            && let Some(feiyu) = actor.feiyu.as_ref()
        {
            let fabric = match self {
                Self::Coat => &feiyu.robe,
                Self::Facing => &feiyu.lapel,
                Self::Mantle => &actor.hero_cloak_mat,
                Self::Lining => &feiyu.trousers,
                Self::Boots => &feiyu.boots,
            };
            return Some((outfit, fabric));
        }
        let material = match self {
            Self::Coat => &actor.hero_coat_mat,
            Self::Facing => &actor.hero_sash_mat,
            Self::Mantle => &actor.hero_cloak_mat,
            Self::Lining | Self::Boots => return None,
        };
        Some((outfit, material))
    }
}

// Only the imported primitive holds the copy. Despawning a rig releases
// both handles. Repeated uniform changes need no new asset allocations.
struct Tints {
    original: Handle<Mesh>,
    neutral: Handle<Mesh>,
}

/// The fitted coat encodes folds and trim in COLOR_0 as well as the
/// original dye. Use its linear lightness as a neutral mask. Give the
/// new brocade and the old folds equal weight, so a dark hem can't
/// black out the fabric. A uniform opaque tint needs no mask at all.
fn for_dye(base: &Mesh) -> Mesh {
    let mut mesh = base.clone();
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    else {
        return mesh;
    };
    let light = |&[r, g, b, _]: &[f32; 4]| 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let peak = colours.iter().map(light).fold(0.0, f32::max);
    let mut flat = true;
    for c in colours {
        let value = if peak > 0.0 {
            0.5 + 0.5 * (light(c) / peak).clamp(0., 1.)
        } else {
            1.
        };
        *c = [value, value, value, c[3]];
        flat &= *c == [1.; 4];
    }
    if flat {
        mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR);
    }
    mesh
}

struct Dye {
    source: Handle<StandardMaterial>,
    selected: AssetId<StandardMaterial>,
    outfit: Outfit,
}

#[derive(Component)]
pub(super) struct Fitted {
    piece: Piece,
    // The equipment model shares the dye. Only the world rig owns the
    // moving mantle, live skirt controls and combat telemetry.
    world: bool,
    mesh: Option<Tints>,
    dye: Option<Dye>,
    previous_visibility: Option<Visibility>,
}

type NewPrimitives<'w, 's> = Query<
    'w,
    's,
    Entity,
    (
        With<SkinnedMesh>,
        With<Mesh3d>,
        Without<Fitted>,
        Or<(Added<SkinnedMesh>, Added<Mesh3d>, Added<ChildOf>)>,
    ),
>;

/// Imported nodes arrive asynchronously. Identify the few affected
/// primitives when they appear instead of walking the skeleton every tick.
pub(super) fn fit(
    mut commands: Commands,
    added: NewPrimitives,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    models: Query<super::ActorRole>,
) {
    for entity in &added {
        let mut piece = None;
        for parent in parents.iter_ancestors(entity) {
            if let Ok(role) = models.get(parent)
                && (role.player || role.preview)
            {
                let world = role.player;
                if let Some(piece) = piece {
                    if world && piece == Piece::Coat {
                        commands.entity(entity).insert(super::yoke::FittedCoat);
                    }
                    commands.entity(entity).insert(Fitted {
                        piece,
                        world,
                        mesh: None,
                        dye: None,
                        previous_visibility: None,
                    });
                }
                break;
            }
            if piece.is_none() {
                piece = names
                    .get(parent)
                    .ok()
                    .and_then(|name| Piece::named(name.as_str()));
            }
        }
    }
}

impl Fitted {
    fn mantle(&mut self, dynamic: bool, visibility: &mut Mut<Visibility>) {
        if dynamic {
            self.previous_visibility.get_or_insert(**visibility);
            visibility.set_if_neq(Visibility::Hidden);
        } else if let Some(original) = self.previous_visibility.take() {
            visibility.set_if_neq(original);
        }
    }

    /// Isolate the vertex tint on a private copy. Keep the exact original
    /// for the default outfit and all actors sharing this model.
    fn tint(&mut self, dressed: bool, mesh: &mut Mut<Mesh3d>, assets: &mut Assets<Mesh>) -> bool {
        if self
            .mesh
            .as_ref()
            .is_some_and(|pair| mesh.0 != pair.original && mesh.0 != pair.neutral)
        {
            self.mesh = None;
        }
        if dressed && self.mesh.is_none() {
            let Some(base) = assets.get(mesh.id()) else {
                return false;
            };
            let neutral = if base.contains_attribute(Mesh::ATTRIBUTE_COLOR) {
                assets.add(for_dye(base))
            } else {
                mesh.0.clone()
            };
            self.mesh = Some(Tints {
                original: mesh.0.clone(),
                neutral,
            });
        }
        if let Some(pair) = &self.mesh {
            let desired = if dressed {
                &pair.neutral
            } else {
                &pair.original
            };
            if mesh.0 != *desired {
                mesh.0 = desired.clone()
            }
        }
        true
    }

    fn select(
        &mut self,
        wardrobe: Option<(Outfit, &Handle<StandardMaterial>)>,
        current: &Handle<StandardMaterial>,
    ) -> Option<Handle<StandardMaterial>> {
        let Some((outfit, desired)) = wardrobe else {
            // Respect another owner replacing a component during a rig reload.
            return self
                .dye
                .take()
                .filter(|old| old.selected == current.id())
                .map(|old| old.source);
        };
        if let Some(active) = &self.dye
            && current.id() == active.selected
            && active.selected == desired.id()
            && active.outfit == outfit
        {
            return None;
        }
        let source = self
            .dye
            .take()
            .filter(|old| old.selected == current.id())
            .map_or_else(|| current.clone(), |old| old.source);
        self.dye = Some(Dye {
            source,
            selected: desired.id(),
            outfit,
        });
        Some(desired.clone())
    }
}

type Garments<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Fitted,
        &'static mut Mesh3d,
        &'static mut Visibility,
        Option<&'static mut skin::Source>,
        Option<&'static mut MeshMaterial3d<StandardMaterial>>,
    ),
    Without<CharacterGarmentCloth>,
>;

type FlowingCloth<'w, 's> = Query<
    'w,
    's,
    (&'static CharacterGarmentCloth, &'static Visibility),
    (With<Mesh3d>, With<MeshMaterial3d<StandardMaterial>>),
>;

pub(super) fn dress(
    actors: Option<Res<ActorMaterials>>,
    mut assets: ResMut<Assets<Mesh>>,
    cloth: FlowingCloth,
    mut garments: Garments,
) {
    let flowing = cloth
        .iter()
        .any(|(actor, vis)| actor.actor_idx == -1 && *vis != Visibility::Hidden);
    for (mut item, mut mesh, mut visibility, cloth, standard) in &mut garments {
        if item.world && item.piece == Piece::Mantle {
            item.mantle(flowing, &mut visibility);
        }
        // The traveller's design uses the original skirt shading. An
        // older rig without the second UV set retains its own cloth.
        let wardrobe = actors
            .as_deref()
            .and_then(|actor| item.piece.dye(actor))
            .filter(|(outfit, _)| {
                outfit.uses_dye()
                    || assets
                        .get(mesh.id())
                        .is_some_and(|m| m.contains_attribute(Mesh::ATTRIBUTE_UV_1))
            });
        // Wait for both parts of a late GLB binding before changing either.
        if cloth
            .as_ref()
            .map_or(standard.is_none(), |surface| surface.fabric().is_none())
        {
            continue;
        }
        let neutral = wardrobe.is_some_and(|(outfit, _)| outfit.uses_dye());
        if !item.tint(neutral, &mut mesh, &mut assets) {
            continue;
        }
        if let Some(mut fabric) = cloth {
            if let Some(source) = fabric.fabric()
                && let Some(desired) = item.select(wardrobe, source)
            {
                fabric.select_fabric(desired);
            }
        } else if let Some(mut surface) = standard
            && let Some(desired) = item.select(wardrobe, &surface.0)
            && surface.0 != desired
        {
            surface.0 = desired;
        }
    }
}

// One unwrapped drawing on UV1. The normal and occlusion maps keep
// their grain, tangent basis and repeats on UV0.
fn brocade(
    server: Option<&AssetServer>,
    silk: Option<&crate::textures::ProceduralTextures>,
    design: &'static str,
) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: server.map(|s| {
            crate::textures::load_ktx2(
                s,
                design.into(),
                true,
                bevy::image::ImageAddressMode::ClampToEdge,
            )
        }),
        base_color_channel: bevy::mesh::UvChannel::Uv1,
        normal_map_texture: silk.map(|p| p.char_song_brocade.normal.clone()),
        occlusion_texture: silk.map(|p| p.char_song_brocade.arm.clone()),
        ..default()
    }
}

pub(super) fn lake_robe(
    server: &AssetServer,
    silk: Option<&crate::textures::ProceduralTextures>,
) -> StandardMaterial {
    StandardMaterial {
        // Wave-17 (`W17-3`): Refined Northern Song woven silk-linen robe sheen (authentic grazing
        // luster along pleats without plastic shine).
        perceptual_roughness: 0.68,
        reflectance: 0.24,
        ..brocade(Some(server), silk, "textures/xingzhe/lake.ktx2")
    }
}

pub(super) fn court_robe(
    server: Option<&AssetServer>,
    silk: Option<&crate::textures::ProceduralTextures>,
) -> StandardMaterial {
    StandardMaterial {
        base_color: if server.is_some() {
            Color::WHITE
        } else {
            Color::srgb(0.73, 0.145, 0.108)
        },
        // Wave-17 (`W17-3`): Rich Six Doors Imperial Crimson Song Silk-Brocade satin luster (`0.52`)
        // contrasting sharply against matte obsidian trousers (`0.86`) & gilt embroidery (`0.44`).
        perceptual_roughness: 0.52,
        reflectance: 0.34,
        ..brocade(server, silk, "textures/feiyu/coat.ktx2")
    }
}

pub(super) fn stitches(
    server: Option<&AssetServer>,
    silk: Option<&crate::textures::ProceduralTextures>,
) -> StandardMaterial {
    StandardMaterial {
        metallic: 0.22,
        perceptual_roughness: 0.44,
        reflectance: 0.46,
        depth_bias: 2.,
        alpha_mode: AlphaMode::Blend,
        ..brocade(server, silk, "textures/feiyu/river.ktx2")
    }
}

#[derive(Component)]
pub(super) struct Applique(pub(super) Entity);

type Mantles<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static CharacterGarmentCloth,
        &'static Mesh3d,
        Option<&'static Applique>,
    ),
>;

pub(super) fn embroider(
    mut commands: Commands,
    actors: Option<Res<ActorMaterials>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    garments: Mantles,
    mut trim: Query<(&mut Mesh3d, &mut Visibility), Without<CharacterGarmentCloth>>,
) {
    let Some((actors, mut materials)) = actors.zip(materials) else {
        return;
    };
    let Some(uniform) = actors.feiyu.as_ref() else {
        return;
    };
    let worn = actors
        .outfit
        .is_some_and(|w| w.uniform == HeroUniformId::SixDoorsFeiyu);
    for (parent, cloth, surface, fitting) in &garments {
        if cloth.actor_idx != -1 {
            continue;
        }
        if let Some(Applique(id)) = fitting
            && let Ok((mut mesh, mut visible)) = trim.get_mut(*id)
        {
            visible.set_if_neq(if worn {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if mesh.id() != surface.id() {
                *mesh = surface.clone();
            }
        } else if worn {
            let id = commands
                .spawn((
                    ChildOf(parent),
                    surface.clone(),
                    MeshMaterial3d(uniform.thread.clone()),
                    bevy::light::NotShadowCaster,
                    Transform::IDENTITY,
                    Visibility::Inherited,
                ))
                .id();
            commands.entity(parent).insert(Applique(id));
        }
        if worn {
            let k = cloth.wet_params.wet_albedo_mul();
            let dye = Color::linear_rgba(0.83 * k, 0.79 * k, 0.72 * k, 0.86);
            if materials
                .get(uniform.thread.id())
                .is_some_and(|m| m.base_color != dye)
                && let Some(mut material) = materials.get_mut(uniform.thread.id())
            {
                material.base_color = dye;
            }
        }
    }
}

/// Wave-15 (`W15-3`, `#833` ZOOM B): Damps and gravity-weights a back mantle/cape cloth panel
/// so it hangs & trails naturally behind the shoulders at speed (`14°` idle -> `32°` sprint max
/// trail angle from vertical) instead of hinging horizontally like an ironing board!
pub(crate) fn clamp_mantle_drape_panel(panel: &mut CharacterClothPanel, speed_mps: f32) {
    if panel.nx == 0 || panel.ny < 2 || panel.positions.len() < panel.nx * panel.ny {
        return;
    }
    let speed_t = (speed_mps / 6.0).clamp(0.0, 1.0);
    // Max trailing inclination from vertical: 14° gentle hang at rest -> 32° athletic silk trail at sprint.
    let max_trail_rad = (14.0_f32 + 18.0_f32 * speed_t).to_radians();
    let min_cos = max_trail_rad.cos();
    let max_sin = max_trail_rad.sin();

    for ix in 0..panel.nx {
        let anchor = panel.positions[panel.idx(ix, 0)];
        for iy in 1..panel.ny {
            let idx = panel.idx(ix, iy);
            let arc_len = (iy as f32 * panel.rest_dy).max(0.04);
            let mut p = panel.positions[idx];
            let rel = p - anchor;

            // 1. Enforce gravity-dominant downward drop (no ironing-board horizontal hinge!).
            let max_y = anchor.y - arc_len * min_cos;
            if p.y > max_y {
                p.y = max_y;
            }
            // 2. Cap horizontal trail radius to the gravity drape cone while preserving natural wave.
            let horiz = Vec2::new(rel.x, rel.z);
            let max_h = arc_len * max_sin + 0.035;
            let h_len = horiz.length();
            if h_len > max_h && h_len > 1e-5 {
                let scale = max_h / h_len;
                p.x = anchor.x + horiz.x * scale;
                p.z = anchor.z + horiz.y * scale;
            }

            if p != panel.positions[idx] {
                panel.positions[idx] = p;
                // Damp Verlet velocity smoothly so the next substep retains weighted silk inertia.
                panel.prev_positions[idx] = panel.prev_positions[idx].lerp(p, 0.58);
            }
        }
    }
}

/// Wave-15 (`W15-3`, `#833` ZOOM C): Computes responsive split-robe hem morph weights
/// `[advance_l, advance_r]` from `loco_sota`'s adaptive thigh-to-skirt flare + per-leg forward
/// stride reach so thighs and knees never rip through the blue robe skirt during strides or turns.
#[must_use]
pub(crate) fn compute_adaptive_skirt_morph_weights(
    skirt_flare_front_rad: f32,
    skirt_flare_back_rad: f32,
    leg_forward_z: [f32; 2],
) -> [f32; 2] {
    let front_floor = (skirt_flare_front_rad / 0.44).clamp(0.0, 1.0).powf(0.82) * 0.72;
    let back_assist = (skirt_flare_back_rad / 0.52).clamp(0.0, 1.0) * 0.24;
    let floor = (front_floor.max(back_assist)).clamp(0.0, 0.85);
    leg_forward_z.map(|z| {
        let direct = ((z - 0.015) / 0.34).clamp(0.0, 1.0).powf(0.75);
        direct.max(floor).clamp(0.0, 1.0)
    })
}

/// Wave-15 (`W15-3`): Post-cloth-step drape damper for Hero's Six Doors mantle + adaptive
/// thigh-to-skirt hem opening driven by `HeroLocoSotaRuntime`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn damp_mantle_drape_and_flare_skirt(
    sim: Option<Res<SimRes>>,
    loco_rt: Option<Res<HeroLocoSotaRuntime>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mantles: Query<(&mut CharacterGarmentCloth, &Mesh3d)>,
    mut skirt_morphs: Query<(&Fitted, &mut MorphWeights), Without<CharacterGarmentCloth>>,
) {
    let speed_mps = sim.as_deref().map_or(0.0, |s| {
        let p = &s.0.player;
        ((f64::from(p.vel_x_mm).powi(2) + f64::from(p.vel_z_mm).powi(2)).sqrt() * 0.001) as f32
    });

    // 1. Gravity-weight Hero's dynamic back mantle panels (`actor_idx == -1`) and sync render mesh
    //    before `wardrobe::embroider` shares the mesh onto Six Doors `Applique`.
    if let Some(ref mut mesh_assets) = meshes {
        for (mut cloth, mesh3d) in &mut mantles {
            if cloth.actor_idx != -1 {
                continue;
            }
            for panel in &mut cloth.panels {
                clamp_mantle_drape_panel(panel, speed_mps);
            }
            if let Some(mut target_mesh) = mesh_assets.get_mut(&mesh3d.0) {
                *target_mesh = cloth.build_render_mesh();
            }
        }
    }

    // 2. Apply `loco_sota`'s adaptive thigh-to-skirt flare onto Hero's split robe (`OuterGarment`
    //    + `Trousers`) morph targets so advancing thighs/knees stay cleanly clear of the hem.
    let Some(rt) = loco_rt.as_deref() else {
        return;
    };
    if !rt.active_loco_sota {
        return;
    }
    let flare = compute_adaptive_skirt_morph_weights(
        rt.latest_skirt_flare_front_rad,
        rt.latest_skirt_flare_back_rad,
        rt.latest_leg_forward_z,
    );
    for (fitted, mut morph) in &mut skirt_morphs {
        if !fitted.world || !matches!(fitted.piece, Piece::Coat | Piece::Lining) {
            continue;
        }
        let weights = morph.weights_mut();
        if weights.len() == 2 {
            weights[0] = weights[0].max(flare[0]).clamp(0.0, 1.0);
            weights[1] = weights[1].max(flare[1]).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w15_six_doors_mantle_drape_prevents_horizontal_ironing_board_at_sprint() {
        use crate::song_cloth::{CharacterClothPanel, GarmentLayer};

        let mut panel = CharacterClothPanel::new_tapered(
            GarmentLayer::MantleSash,
            7,
            10,
            0.40,
            0.52,
            0.70,
            0.045,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::new(0.0, 1.42, -0.196),
            Vec3::NEG_Z,
        );
        // Simulate violent sprint gust hinging the cape horizontally like an ironing board (`~85°`)!
        for ix in 0..panel.nx {
            let p0 = panel.positions[panel.idx(ix, 0)];
            for iy in 1..panel.ny {
                let idx = panel.idx(ix, iy);
                let arc = iy as f32 * panel.rest_dy;
                panel.positions[idx] = p0 + Vec3::new(0.0, -0.02 * arc, -0.99 * arc);
            }
        }
        clamp_mantle_drape_panel(&mut panel, 6.0);
        for ix in 0..panel.nx {
            let p0 = panel.positions[panel.idx(ix, 0)];
            let hem = panel.positions[panel.idx(ix, panel.ny - 1)];
            let rel = hem - p0;
            let trail_deg = rel.xz().length().atan2((-rel.y).max(1e-4)).to_degrees();
            assert!(
                rel.y < -0.50 && trail_deg <= 36.0,
                "Six Doors mantle must hang naturally under gravity at 6 m/s sprint (dy={:.3}, trail={trail_deg:.1} deg)",
                rel.y
            );
        }
    }

    #[test]
    fn w15_adaptive_skirt_flare_opens_robe_hem_clear_of_advancing_thigh() {
        let idle = compute_adaptive_skirt_morph_weights(0.0, 0.0, [0.0, 0.0]);
        let stride = compute_adaptive_skirt_morph_weights(0.42, 0.28, [0.24, -0.10]);
        assert!(idle[0] < 0.01 && idle[1] < 0.01);
        assert!(
            stride[0] >= 0.70 && stride[1] >= 0.55,
            "adaptive skirt flare must open split robe hem cleanly on full stride (got {stride:?})"
        );
    }

    #[test]
    fn dye_preserves_the_hem_mask_coverage_and_skin_weights_without_the_blue_cast() {
        let mut mesh = Mesh::from(Cuboid::default());
        let count = mesh.count_vertices();
        let mut colours = vec![[0.25_f32, 0.5, 1., 1.]; count];
        colours[0] = [0., 0., 0., 0.25];
        colours[1] = [0.125, 0.25, 0.5, 1.];
        let weights = vec![[0.9_f32, 0.1, 0., 0.]; count];
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights.clone());
        let copy = for_dye(&mesh);
        let values = |mesh: &Mesh, id| match mesh.attribute(id).unwrap() {
            VertexAttributeValues::Float32x4(values) => values.clone(),
            _ => panic!("expected four channels"),
        };
        let mask = values(&copy, Mesh::ATTRIBUTE_COLOR);
        assert_eq!(mask[0], [0.5, 0.5, 0.5, 0.25]);
        assert_eq!(mask[1], [0.75, 0.75, 0.75, 1.]);
        assert_eq!(mask[2], [1.; 4]);
        assert_eq!(values(&mesh, Mesh::ATTRIBUTE_COLOR), colours);
        assert_eq!(values(&copy, Mesh::ATTRIBUTE_JOINT_WEIGHT), weights);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0., 0., 0., 1.]; count]);
        assert!(!for_dye(&mesh).contains_attribute(Mesh::ATTRIBUTE_COLOR));
    }
}
