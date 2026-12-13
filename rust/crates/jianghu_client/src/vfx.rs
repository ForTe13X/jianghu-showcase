//! Layered HDR emissive + sumi-ink wuxia martial VFX, dynamic impact flash lighting,
//! pre-allocated bouncing fracture debris pool, and persistent painted aftermath floor decals.

use crate::{
    actors::{HeroBladeHilt, HeroBladeTip, build_ring_mesh, m, sim_yaw_quat},
    textures::ProceduralTextures,
};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use jianghu_sim::{
    BossTelegraphShape, DecalKind, SimVfxEvent, SimVfxKind, SkillFieldKind, SubstancePoolKind,
};
use jianghu_world::PropMaterial;
use rustc_hash::FxHashMap;

#[derive(ShaderType, Clone, Debug)]
pub struct WuxiaVfxParams {
    pub core_hdr: Vec4,
    pub rim_color: Vec4,
    pub scroll_params: Vec4,
    pub shape_params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WuxiaVfxMaterial {
    #[uniform(0)]
    pub fx: WuxiaVfxParams,
}

impl Material for WuxiaVfxMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/wuxia_vfx.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

#[derive(Component)]
pub struct AnimatedWuxiaMat {
    pub handle: Handle<WuxiaVfxMaterial>,
    pub age: f32,
    pub lifetime: f32,
    pub base_cut: f32,
}

#[derive(Clone, Copy)]
pub enum VfxMotion {
    BladeSweep {
        spin_speed: f32,
        forward_speed: f32,
        yaw_rad: f32,
    },
    WhirlSpin {
        spin_speed: f32,
        start_s: f32,
        end_s: f32,
    },
    BurstExpand {
        start_s: f32,
        end_s: f32,
        rise_speed: f32,
    },
    ThunderColumn {
        base_r: f32,
    },
    FrostErupt {
        final_scale: f32,
    },
    PierceBeam,
    FadeGhost,
    /// M20 `丐帮 · 天下无狗` articulated 3D ground-breaching roaring spirit dragon segment!
    DragonSurge {
        center: Vec3,
        orbit_angle: f32,
        seg_idx: u8,
        radial_span: f32,
        arch_height: f32,
        base_scale: f32,
        start_delay: f32,
    },
    /// M21 `武当星宿 · 北斗神兽天象阵` towering translucent 3D celestial mythic guardian rising over the star chart!
    MythicAscend {
        base_pos: Vec3,
        yaw_rad: f32,
    },
    /// M21 `大理天龙 · 中冲剑` high-caliber horizontal Qi bazooka beam corridor expanding & dissipating!
    BazookaHold,
}

#[derive(Component)]
pub struct ActiveVfx {
    pub age: f32,
    pub lifetime: f32,
    pub motion: VfxMotion,
}

#[derive(Component)]
pub struct FlashPointLight {
    pub age: f32,
    pub lifetime: f32,
    pub peak_intensity: f32,
}

#[derive(Component)]
pub struct DebrisSlot {
    pub idx: usize,
}

#[derive(Component)]
pub struct BossTelegraphSlot {
    pub idx: usize,
    pub mat: Handle<WuxiaVfxMaterial>,
}

/// M21 `丐帮 · 飞龙在天` persistent orbiting 3D Chinese golden-crimson dragon illusion sentry segment!
#[derive(Component)]
pub struct FeilongOrbitSentry {
    pub dragon_idx: u8,
    pub seg_idx: u8,
    pub base_scale: f32,
}

const SWORD_TRAIL_SAMPLES: usize = 18;

#[derive(Component)]
pub struct HeroSwordTrailVisual;

#[derive(Resource)]
pub struct HeroSwordTrailState {
    pub mesh: Handle<Mesh>,
    pub mat: Handle<WuxiaVfxMaterial>,
    pub samples: Vec<(Vec3, Vec3, f32)>,
}

#[derive(Component)]
pub struct SkillFieldVisual {
    pub kind: SkillFieldKind,
    pub radius: f32,
    pub base_y: f32,
}

pub type SpawnedPoolEntry = (
    Entity,
    SubstancePoolKind,
    Handle<WuxiaVfxMaterial>,
    Option<Handle<WuxiaVfxMaterial>>,
);

#[derive(Resource)]
pub struct VfxAssets {
    pub crescent_ink: Handle<Mesh>,
    pub crescent_slim: Handle<Mesh>,
    pub crossed_card: Handle<Mesh>,
    pub jian_blade: Handle<Mesh>,
    pub open_beam_tube: Handle<Mesh>,
    pub ring_thin: Handle<Mesh>,
    pub ring_razor: Handle<Mesh>,
    pub ring_thick: Handle<Mesh>,
    pub cube: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub decal_quad: Handle<Mesh>,
    pub ink_mat: Handle<StandardMaterial>,
    pub ink_splash_mat: Handle<StandardMaterial>,
    pub scorch_blast_mat: Handle<StandardMaterial>,
    pub molten_crack_mat: Handle<StandardMaterial>,
    pub white_hot_mat: Handle<StandardMaterial>,
    pub bagua_jade_mat: Handle<StandardMaterial>,
    pub bagua_gold_mat: Handle<StandardMaterial>,
    pub bagua_fire_mat: Handle<StandardMaterial>,
    pub bagua_thunder_mat: Handle<StandardMaterial>,
    pub flame_plume_mat: Handle<StandardMaterial>,
    pub frost_shard_mat: Handle<StandardMaterial>,
    pub aura_flare_gold_mat: Handle<StandardMaterial>,
    pub debris_mats: [Handle<StandardMaterial>; 9],
    pub ember_mat: Handle<StandardMaterial>,
    pub decal_mats: FxHashMap<u8, Handle<StandardMaterial>>,
    pub spawned_decals: FxHashMap<u32, Entity>,
    pub spawned_fields: FxHashMap<u32, Entity>,
    /// M33 sculpted Blender 5.3 Mythic Azure Spirit Dragon (`盘云应龙`) + live volumetric substance pools.
    pub glb_spirit_dragon: Handle<WorldAsset>,
    pub spawned_pools: FxHashMap<u32, SpawnedPoolEntry>,
}

/// Custom smoothly tapered double-sided crescent blade ribbon with arc UVs centered facing `+X`.
fn build_crescent_ribbon(inner_r: f32, outer_r: f32, arc_rad: f32, segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 12);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = -arc_rad * 0.5 + t * arc_rad;
        let taper = (t * std::f32::consts::PI).sin().powf(0.55);
        let r_out = inner_r + (outer_r - inner_r) * (0.28 + 0.72 * taper);
        let r_in = inner_r + (outer_r - inner_r) * (1.0 - taper) * 0.42;
        let tilt_y = (t - 0.5) * 0.16;
        let (c, s) = (a.cos(), a.sin());
        positions.push([c * r_in, -tilt_y, s * r_in]);
        positions.push([c * r_out, tilt_y, s * r_out]);
        normals.push([0.0, 1.0, 0.0]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 0.0]);
        uvs.push([t, 1.0]);
    }
    for i in 0..segments as u32 {
        let b = i * 2;
        // Double-sided winding so unculled custom WESL shader ribbons remain crisp at every tilt
        indices.extend_from_slice(&[
            b,
            b + 3,
            b + 1,
            b,
            b + 2,
            b + 3,
            b,
            b + 1,
            b + 3,
            b,
            b + 3,
            b + 2,
        ]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Three intersecting vertical alpha-card fins (`0° / 60° / 120°`, anchored at `y = 0..1`) so
/// painted flame tongues and fractured crystal sprites read rich & volumetric from oblique angles.
fn build_crossed_card_mesh() -> Mesh {
    let mut positions = Vec::with_capacity(12);
    let mut normals = Vec::with_capacity(12);
    let mut uvs = Vec::with_capacity(12);
    let mut indices = Vec::with_capacity(36);
    for fin in 0..3 {
        let a = (fin as f32) * (std::f32::consts::PI / 3.0);
        let (c, s) = (a.cos() * 0.5, a.sin() * 0.5);
        let b = (fin * 4) as u32;
        positions.push([-c, 0.0, -s]);
        positions.push([c, 0.0, s]);
        positions.push([c, 1.0, s]);
        positions.push([-c, 1.0, -s]);
        for _ in 0..4 {
            normals.push([0.0, 1.0, 0.0]);
        }
        uvs.push([0.0, 1.0]);
        uvs.push([1.0, 1.0]);
        uvs.push([1.0, 0.0]);
        uvs.push([0.0, 0.0]);
        indices.extend_from_slice(&[
            b,
            b + 1,
            b + 2,
            b,
            b + 2,
            b + 3,
            b,
            b + 2,
            b + 1,
            b,
            b + 3,
            b + 2,
        ]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted 4-faceted ridged diamond Northern Song double-edged *jian* (`长剑`) blade pointing `-Y`.
fn build_jian_blade_mesh() -> Mesh {
    let verts: [[f32; 3]; 10] = [
        [0.145, 0.50, 0.0],
        [0.0, 0.50, 0.056],
        [-0.145, 0.50, 0.0],
        [0.0, 0.50, -0.056],
        [0.105, -0.26, 0.0],
        [0.0, -0.26, 0.044],
        [-0.105, -0.26, 0.0],
        [0.0, -0.26, -0.044],
        [0.0, -0.58, 0.0],
        [0.0, 0.52, 0.0],
    ];
    let idx: &[u32] = &[
        0, 5, 4, 0, 1, 5, 1, 6, 5, 1, 2, 6, 2, 7, 6, 2, 3, 7, 3, 4, 7, 3, 0, 4, 4, 5, 8, 5, 6, 8,
        6, 7, 8, 7, 4, 8, 0, 9, 1, 1, 9, 2, 2, 9, 3, 3, 9, 0,
    ];
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, verts.to_vec());
    mesh.insert_indices(Indices::U32(idx.to_vec()));
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

/// Double-sided open-ended unit cylinder (`y ∈ [0, 1]`, `uv.y = y`) for soft-faded vertical silk
/// aura pillars with zero flat top/bottom disk caps.
fn build_open_beam_tube(segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 12);
    for i in 0..=segments {
        let u = i as f32 / segments as f32;
        let a = u * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        positions.push([c, 0.0, s]);
        positions.push([c, 1.0, s]);
        normals.push([c, 0.0, s]);
        normals.push([c, 0.0, s]);
        uvs.push([u, 0.0]);
        uvs.push([u, 1.0]);
    }
    for i in 0..segments as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        indices.extend_from_slice(&[b, b + 3, b + 1, b, b + 2, b + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

pub fn init_vfx(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    wuxia_mats: &mut Assets<WuxiaVfxMaterial>,
    tex: &ProceduralTextures,
    debris_capacity: usize,
) {
    let cube = meshes.add(Cuboid::from_length(1.0));
    let cyl = meshes.add(Cylinder::new(1.0, 1.0));
    let cone = meshes.add(Cone::new(1.0, 1.0));
    let sphere = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let crescent_ink = meshes.add(build_crescent_ribbon(0.24, 1.15, 2.65, 28));
    let crescent_slim = meshes.add(build_crescent_ribbon(0.66, 1.05, 2.24, 28));
    let crossed_card = meshes.add(build_crossed_card_mesh());
    let jian_blade = meshes.add(build_jian_blade_mesh());
    let open_beam_tube = meshes.add(build_open_beam_tube(24));
    let ring_thin = meshes.add(build_ring_mesh(0.84, 1.0, 36));
    let ring_razor = meshes.add(build_ring_mesh(0.935, 1.0, 44));
    let ring_thick = meshes.add(build_ring_mesh(0.56, 1.0, 36));
    let decal_quad = meshes.add(Plane3d::default().mesh().size(2.0, 2.0).build());

    let ink_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.03, 0.035, 0.05, 0.72),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let ink_splash_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.decal_ink.clone()),
        base_color: Color::srgba(0.04, 0.05, 0.07, 0.86),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let scorch_blast_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.decal_scorch.clone()),
        base_color: Color::srgba(0.16, 0.09, 0.06, 0.82),
        emissive: LinearRgba::new(0.95, 0.26, 0.03, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let molten_crack_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.decal_molten_crack.clone()),
        base_color: Color::WHITE,
        emissive: LinearRgba::new(5.2, 1.35, 0.08, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        depth_bias: 3.0,
        ..default()
    });
    let white_hot_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::new(11.5, 11.0, 10.2, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let mk_sprite = |mats: &mut Assets<StandardMaterial>,
                     img: Handle<Image>,
                     base: Color,
                     emissive: LinearRgba,
                     add: bool,
                     bias: f32| {
        mats.add(StandardMaterial {
            base_color_texture: Some(img),
            base_color: base,
            emissive,
            alpha_mode: if add {
                AlphaMode::Add
            } else {
                AlphaMode::Blend
            },
            unlit: true,
            cull_mode: None,
            depth_bias: bias,
            ..default()
        })
    };
    let bagua_jade_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(0.22, 0.94, 0.74, 0.94),
        LinearRgba::new(0.28, 2.15, 1.62, 1.0),
        false,
        3.0,
    );
    let bagua_gold_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(0.98, 0.82, 0.36, 0.88),
        LinearRgba::new(2.20, 1.55, 0.32, 1.0),
        true,
        3.4,
    );
    let bagua_fire_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(1.0, 0.48, 0.14, 0.84),
        LinearRgba::new(2.75, 0.92, 0.12, 1.0),
        true,
        3.2,
    );
    let bagua_thunder_mat = mk_sprite(
        materials,
        tex.vfx_bagua_array.clone(),
        Color::srgba(0.68, 0.56, 1.0, 0.92),
        LinearRgba::new(1.75, 1.25, 4.10, 1.0),
        false,
        3.2,
    );
    let flame_plume_mat = mk_sprite(
        materials,
        tex.vfx_flame_plume.clone(),
        Color::srgba(1.0, 0.96, 0.88, 0.96),
        LinearRgba::new(2.65, 1.05, 0.16, 1.0),
        false,
        2.0,
    );
    let frost_shard_mat = mk_sprite(
        materials,
        tex.vfx_frost_shard.clone(),
        Color::srgba(0.64, 0.92, 1.0, 0.95),
        LinearRgba::new(0.32, 1.48, 2.62, 1.0),
        false,
        2.0,
    );
    let aura_flare_gold_mat = mk_sprite(
        materials,
        tex.vfx_aura_flare.clone(),
        Color::linear_rgba(3.4, 2.35, 0.45, 0.92),
        LinearRgba::BLACK,
        true,
        2.5,
    );

    let debris_rgbs: [[f32; 3]; 9] = [
        [0.64, 0.35, 0.18], // Ceramic
        [0.48, 0.22, 0.12], // LacquerWood
        [0.88, 0.84, 0.74], // PaperScreen
        [0.28, 0.64, 0.27], // Bamboo
        [0.24, 0.22, 0.20], // IronBrazier
        [0.92, 0.24, 0.15], // SilkLantern
        [0.60, 0.44, 0.25], // TimberCrate
        [0.68, 0.72, 0.78], // WeaponRack
        [0.58, 0.16, 0.12], // TimberDoor
    ];
    let debris_mats = std::array::from_fn(|i| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(debris_rgbs[i][0], debris_rgbs[i][1], debris_rgbs[i][2]),
            perceptual_roughness: 0.76,
            ..default()
        })
    });
    let ember_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(4.8, 2.25, 0.36, 1.0),
        unlit: true,
        ..default()
    });

    let mut decal_mats = FxHashMap::default();
    let pairs: &[(DecalKind, Handle<Image>, LinearRgba)] = &[
        (
            DecalKind::WineSpill,
            tex.decal_wine.clone(),
            LinearRgba::BLACK,
        ),
        (
            DecalKind::ScorchMark,
            tex.decal_molten_crack.clone(),
            LinearRgba::new(0.85, 0.22, 0.02, 1.0),
        ),
        (
            DecalKind::FrostCrust,
            tex.decal_frost.clone(),
            LinearRgba::new(0.18, 0.56, 0.78, 1.0),
        ),
        (
            DecalKind::InkSlash,
            tex.decal_ink.clone(),
            LinearRgba::BLACK,
        ),
        (
            DecalKind::ThunderSeal,
            tex.decal_thunder.clone(),
            LinearRgba::new(0.95, 0.75, 2.1, 1.0),
        ),
        (
            DecalKind::SnareWeb,
            tex.decal_snare.clone(),
            LinearRgba::new(0.28, 0.20, 0.06, 1.0),
        ),
        (
            DecalKind::WoodDust,
            tex.decal_dust.clone(),
            LinearRgba::BLACK,
        ),
    ];
    for (kind, img, em) in pairs {
        decal_mats.insert(
            *kind as u8,
            materials.add(StandardMaterial {
                base_color_texture: Some(img.clone()),
                emissive: *em,
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                depth_bias: 2.0,
                ..default()
            }),
        );
    }

    // Pre-allocate bounded debris shard entities (zero runtime spawn/despawn churn).
    for idx in 0..debris_capacity {
        commands.spawn((
            DebrisSlot { idx },
            Mesh3d(cube.clone()),
            MeshMaterial3d(debris_mats[0].clone()),
            Transform::default(),
            Visibility::Hidden,
        ));
    }

    // Pre-allocate dynamic UV-scrolling calligraphic hero *jian* wake ribbon mesh.
    let mut trail_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    trail_mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0f32, 0.0, 0.0]; SWORD_TRAIL_SAMPLES * 2],
    );
    trail_mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0f32, 1.0, 0.0]; SWORD_TRAIL_SAMPLES * 2],
    );
    trail_mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0f32, 0.0]; SWORD_TRAIL_SAMPLES * 2],
    );
    let mut trail_idx = Vec::with_capacity((SWORD_TRAIL_SAMPLES - 1) * 12);
    for i in 0..(SWORD_TRAIL_SAMPLES - 1) as u32 {
        let b = i * 2;
        trail_idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        trail_idx.extend_from_slice(&[b, b + 3, b + 1, b, b + 2, b + 3]);
    }
    trail_mesh.insert_indices(Indices::U32(trail_idx));
    let trail_mesh_h = meshes.add(trail_mesh);
    let trail_mat_h = wuxia_mats.add(WuxiaVfxMaterial {
        fx: WuxiaVfxParams {
            core_hdr: Vec4::new(0.45, 3.2, 2.45, 0.90),
            rim_color: Vec4::new(0.02, 0.05, 0.06, 0.14),
            scroll_params: Vec4::new(5.2, 0.8, 5.8, 0.0),
            shape_params: Vec4::new(0.14, 0.0, 0.12, 0.0),
        },
    });
    commands.spawn((
        HeroSwordTrailVisual,
        Mesh3d(trail_mesh_h.clone()),
        MeshMaterial3d(trail_mat_h.clone()),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Hidden,
    ));
    commands.insert_resource(HeroSwordTrailState {
        mesh: trail_mesh_h,
        mat: trail_mat_h,
        samples: Vec::with_capacity(SWORD_TRAIL_SAMPLES),
    });

    // Pre-allocate 8 zero-churn deterministic raid boss ground telegraph danger zones.
    for idx in 0..jianghu_sim::sim::MAX_BOSS_TELEGRAPHS {
        let tg_mat = wuxia_mats.add(WuxiaVfxMaterial {
            fx: WuxiaVfxParams {
                core_hdr: Vec4::new(3.0, 0.42, 0.14, 0.92),
                rim_color: Vec4::new(0.45, 0.04, 0.02, 0.14),
                scroll_params: Vec4::new(1.2, 1.6, 4.5, 0.0),
                shape_params: Vec4::new(0.0, 3.0, 0.06, 0.8),
            },
        });
        commands.spawn((
            BossTelegraphSlot {
                idx,
                mat: tg_mat.clone(),
            },
            Mesh3d(decal_quad.clone()),
            MeshMaterial3d(tg_mat),
            NotShadowCaster,
            Transform::default(),
            Visibility::Hidden,
        ));
    }

    // M21 `丐帮 · 飞龙在天` persistent twin orbiting 3D golden-crimson Chinese dragon illusion sentries (`2 × 16` segments)
    let fl_head_mat = hdr_mat(materials, [1.0, 0.78, 0.22], [4.2, 2.55, 0.42], 0.92, false);
    let fl_body_mat = hdr_mat(
        materials,
        [0.94, 0.34, 0.10],
        [3.4, 1.12, 0.18],
        0.86,
        false,
    );
    let fl_ink_mat = hdr_mat(
        materials,
        [0.18, 0.04, 0.02],
        [0.52, 0.12, 0.04],
        0.74,
        false,
    );
    let fl_gold_mat = hdr_mat(materials, [1.0, 0.90, 0.36], [4.8, 3.3, 0.65], 0.95, false);
    let fl_eye_mat = hdr_mat(materials, [0.45, 1.0, 0.92], [2.2, 6.8, 6.2], 1.0, true);
    for dragon_idx in 0u8..2 {
        for seg_idx in 0u8..16 {
            let frac = f32::from(seg_idx) / 15.0;
            let base_scale = if seg_idx == 0 {
                1.08
            } else {
                (0.52 - frac * 0.36).max(0.14)
            };
            let mut ec = commands.spawn((
                FeilongOrbitSentry {
                    dragon_idx,
                    seg_idx,
                    base_scale,
                },
                Transform::default(),
                Visibility::Hidden,
            ));
            if seg_idx == 0 {
                ec.with_children(|hd| {
                    hd.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(fl_ink_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.06, -0.36)
                            .with_scale(Vec3::new(0.46, 0.30, 1.06)),
                    ));
                    hd.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(fl_head_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.10, -0.38)
                            .with_scale(Vec3::new(0.38, 0.24, 1.02)),
                    ));
                    hd.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(fl_head_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.15, 0.08)
                            .with_scale(Vec3::new(0.36, 0.30, 0.44)),
                    ));
                    hd.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(fl_body_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, -0.18, -0.28)
                            .with_rotation(Quat::from_rotation_x(-0.42))
                            .with_scale(Vec3::new(0.30, 0.14, 0.80)),
                    ));
                    for side in [-1.0f32, 1.0] {
                        hd.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(fl_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(side * 0.22, 0.44, 0.46)
                                .with_rotation(Quat::from_euler(
                                    EulerRot::YXZ,
                                    side * 0.24,
                                    1.12,
                                    side * -0.24,
                                ))
                                .with_scale(Vec3::new(0.08, 1.24, 0.08)),
                        ));
                        hd.spawn((
                            Mesh3d(sphere.clone()),
                            MeshMaterial3d(fl_eye_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(side * 0.22, 0.19, -0.20)
                                .with_scale(Vec3::splat(0.09)),
                        ));
                        hd.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(fl_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(side * 0.42, -0.02, -0.66)
                                .with_rotation(Quat::from_euler(
                                    EulerRot::YXZ,
                                    side * -0.40,
                                    0.12,
                                    side * 0.16,
                                ))
                                .with_scale(Vec3::new(0.038, 0.038, 1.18)),
                        ));
                    }
                });
            } else {
                let bmat = if seg_idx % 2 == 0 {
                    fl_head_mat.clone()
                } else {
                    fl_body_mat.clone()
                };
                ec.with_children(|seg| {
                    seg.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(fl_ink_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, -0.06, 0.0)
                            .with_scale(Vec3::new(0.84, 0.74, 1.82)),
                    ));
                    seg.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(bmat),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(0.74, 0.66, 1.76)),
                    ));
                    seg.spawn((
                        Mesh3d(cone.clone()),
                        MeshMaterial3d(fl_gold_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.80, 0.10)
                            .with_rotation(Quat::from_rotation_x(0.48))
                            .with_scale(Vec3::new(0.14, 0.98, 0.48)),
                    ));
                    if seg_idx == 15 {
                        seg.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(fl_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.16, 1.32)
                                .with_rotation(Quat::from_rotation_x(1.42))
                                .with_scale(Vec3::new(0.58, 2.45, 0.34)),
                        ));
                    }
                });
            }
        }
    }

    commands.insert_resource(VfxAssets {
        crescent_ink,
        crescent_slim,
        crossed_card,
        jian_blade,
        open_beam_tube,
        ring_thin,
        ring_razor,
        ring_thick,
        cube,
        cyl,
        cone,
        sphere,
        decal_quad,
        ink_mat,
        ink_splash_mat,
        scorch_blast_mat,
        molten_crack_mat,
        white_hot_mat,
        bagua_jade_mat,
        bagua_gold_mat,
        bagua_fire_mat,
        bagua_thunder_mat,
        flame_plume_mat,
        frost_shard_mat,
        aura_flare_gold_mat,
        debris_mats,
        ember_mat,
        decal_mats,
        spawned_decals: FxHashMap::default(),
        spawned_fields: FxHashMap::default(),
        glb_spirit_dragon: tex.glb_spirit_dragon.clone(),
        spawned_pools: FxHashMap::default(),
    });
}

fn hdr_mat(
    materials: &mut Assets<StandardMaterial>,
    c: [f32; 3],
    h: [f32; 3],
    alpha: f32,
    additive: bool,
) -> Handle<StandardMaterial> {
    const EV_BOOST: f32 = 1.05;
    materials.add(StandardMaterial {
        base_color: Color::srgba(c[0], c[1], c[2], alpha),
        emissive: LinearRgba::new(h[0] * EV_BOOST, h[1] * EV_BOOST, h[2] * EV_BOOST, 1.0),
        alpha_mode: if additive {
            AlphaMode::Add
        } else {
            AlphaMode::Blend
        },
        unlit: true,
        cull_mode: None,
        ..default()
    })
}

#[allow(clippy::too_many_arguments)]
fn wuxia_brush_mat(
    wuxia_mats: &mut Assets<WuxiaVfxMaterial>,
    hdr_rgb: [f32; 3],
    alpha: f32,
    rim_rgb: [f32; 3],
    ink_width: f32,
    scroll: [f32; 3],
    radial: bool,
    base_cut: f32,
) -> Handle<WuxiaVfxMaterial> {
    const EV_BOOST: f32 = 0.92;
    wuxia_mats.add(WuxiaVfxMaterial {
        fx: WuxiaVfxParams {
            core_hdr: Vec4::new(
                hdr_rgb[0] * EV_BOOST,
                hdr_rgb[1] * EV_BOOST,
                hdr_rgb[2] * EV_BOOST,
                alpha,
            ),
            rim_color: Vec4::new(rim_rgb[0], rim_rgb[1], rim_rgb[2], ink_width),
            scroll_params: Vec4::new(scroll[0], scroll[1], scroll[2], 0.0),
            shape_params: Vec4::new(base_cut, if radial { 1.0 } else { 0.0 }, 0.08, 0.0),
        },
    })
}

pub fn drain_and_spawn_vfx(
    mut commands: Commands,
    mut sim_res: ResMut<crate::SimRes>,
    mut particles: ResMut<crate::particles::ParticlePool>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    assets: Res<VfxAssets>,
) {
    let sim = &mut sim_res.0;
    let events: Vec<SimVfxEvent> = sim.vfx_queue.drain(..).collect();
    for ev in events {
        let pos = Vec3::new(m(ev.x_mm), m(ev.y_mm), m(ev.z_mm));
        let rot = sim_yaw_quat(ev.yaw_u16);
        let yaw_rad = -(f32::from(ev.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
        let r = m(ev.radius_mm).max(0.6);
        particles.burst_for_vfx(ev.kind, pos, yaw_rad, r, ev.charge_stage);
        // M35 Hyperbolic Mythological Radiance Flash: illuminate nearby carved stone, armor & water!
        if let Some(myth) = crate::wuxia_mythos::manifestation_for_vfx(ev.kind) {
            let max_c = myth.core_hdr[0]
                .max(myth.core_hdr[1])
                .max(myth.core_hdr[2])
                .max(1.0);
            let light_rgb = Color::srgb(
                (myth.core_hdr[0] / max_c).clamp(0.15, 1.0),
                (myth.core_hdr[1] / max_c).clamp(0.15, 1.0),
                (myth.core_hdr[2] / max_c).clamp(0.15, 1.0),
            );
            commands.spawn((
                PointLight {
                    color: light_rgb,
                    intensity: myth.flash_lumens,
                    range: myth.flash_range_m,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(pos + Vec3::Y * 1.45),
                FlashPointLight {
                    age: 0.0,
                    lifetime: 0.42,
                    peak_intensity: myth.flash_lumens,
                },
            ));
        }
        let stage_boost =
            1.15 + f32::from(ev.charge_stage) * 0.34 + if ev.empowered { 0.48 } else { 0.0 };
        let h = [
            ev.hdr_rgb[0] * stage_boost,
            ev.hdr_rgb[1] * stage_boost,
            ev.hdr_rgb[2] * stage_boost,
        ];
        let core_mat = hdr_mat(&mut materials, ev.color_rgb, h, 0.94, true);

        match ev.kind {
            SimVfxKind::BladeArcWave => {
                // 5-layer chromatic calligraphic cleave: dark sumi rim + saturated teal-jade body + razor glint
                let brush_mat = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [h[0] * 0.62, h[1] * 0.68, h[2] * 0.66],
                    0.96,
                    [0.010, 0.018, 0.022],
                    0.24,
                    [3.8, 1.1, 6.4],
                    false,
                    0.16,
                );
                let edge_glint = hdr_mat(
                    &mut materials,
                    [0.72, 1.0, 0.90],
                    [0.75, 2.85, 2.25],
                    0.82,
                    true,
                );
                let deep_jade = hdr_mat(
                    &mut materials,
                    [0.06, 0.48, 0.40],
                    [0.08, 0.92, 0.72],
                    0.80,
                    false,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(r)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.34,
                            motion: VfxMotion::BladeSweep {
                                spin_speed: 3.4,
                                forward_speed: 6.8,
                                yaw_rad,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.crescent_ink.clone()),
                            MeshMaterial3d(assets.ink_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-0.08, -0.04, 0.0).with_scale(Vec3::splat(1.09)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_ink.clone()),
                            MeshMaterial3d(brush_mat.clone()),
                            AnimatedWuxiaMat {
                                handle: brush_mat,
                                age: 0.0,
                                lifetime: 0.34,
                                base_cut: 0.16,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(-0.02, 0.0, 0.0).with_scale(Vec3::splat(1.04)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(edge_glint),
                            NotShadowCaster,
                            Transform::from_xyz(0.05, 0.06, 0.0).with_scale(Vec3::splat(0.99)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(deep_jade),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.16, 0.0)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.24, 0.22, -0.16))
                                .with_scale(Vec3::splat(0.84)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos,
                    ev.color_rgb,
                    115_000.0 * stage_boost,
                    10.5,
                    0.22,
                );
            }
            SimVfxKind::WhirlwindVortex => {
                // Strict 5-layer MFF chromatic AgX stack — preserves crisp negative space and rich
                // emerald-jade pigment (zero full-disc additive overlay or flat neutral-white fill).
                let emerald_brush = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [0.14, 1.55, 0.96],
                    0.94,
                    [0.008, 0.020, 0.018],
                    0.28,
                    [4.8, -1.3, 6.2],
                    false,
                    0.22,
                );
                let deep_pine_arc = hdr_mat(
                    &mut materials,
                    [0.04, 0.34, 0.25],
                    [0.05, 0.68, 0.44],
                    0.88,
                    false,
                );
                let gold_razor = hdr_mat(
                    &mut materials,
                    [0.98, 0.80, 0.34],
                    [2.65, 1.82, 0.36],
                    0.82,
                    true,
                );
                let leaf_mote = hdr_mat(
                    &mut materials,
                    [0.18, 0.86, 0.56],
                    [0.32, 1.95, 1.12],
                    0.92,
                    false,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.46)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.44,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 14.5,
                                start_s: r * 0.50,
                                end_s: r * 1.15,
                            },
                        },
                    ))
                    .with_children(|p| {
                        // Layer 1: faint crisp dark sumi-ink ground footprint
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.ink_splash_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.18, 0.0).with_scale(Vec3::splat(0.92)),
                        ));
                        // Layer 2: dark sumi-ink outer dry-brush trailing arcs (high contrast outline)
                        for k in 0..2 {
                            p.spawn((
                                Mesh3d(assets.crescent_slim.clone()),
                                MeshMaterial3d(assets.ink_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, -0.02 + k as f32 * 0.16, 0.0)
                                    .with_rotation(
                                        Quat::from_rotation_y(
                                            k as f32 * std::f32::consts::PI + 0.24,
                                        ) * Quat::from_rotation_x(0.10),
                                    )
                                    .with_scale(Vec3::splat(1.08)),
                            ));
                        }
                        // Layer 3: two slender separated saturated emerald-jade crescent blades (`Blend`)
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(emerald_brush.clone()),
                            AnimatedWuxiaMat {
                                handle: emerald_brush.clone(),
                                age: 0.0,
                                lifetime: 0.44,
                                base_cut: 0.22,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.06, 0.0)
                                .with_rotation(Quat::from_rotation_x(0.11))
                                .with_scale(Vec3::splat(1.03)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(emerald_brush),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.24, 0.0)
                                .with_rotation(
                                    Quat::from_rotation_y(std::f32::consts::PI)
                                        * Quat::from_rotation_x(-0.12),
                                )
                                .with_scale(Vec3::splat(0.92)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(deep_pine_arc),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.14, 0.0)
                                .with_rotation(Quat::from_rotation_y(1.45))
                                .with_scale(Vec3::splat(0.76)),
                        ));
                        // Layer 4: single razor-thin antique-gold highlight rim (no wide white bloom)
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold_razor.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.19, 0.0).with_scale(Vec3::splat(1.01)),
                        ));
                        // Layer 5: orbiting chromatic jade needle flecks & swirling bamboo motes
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            let rad = if k % 2 == 0 { 1.07 } else { 0.80 };
                            let yy = 0.04 + (k % 4) as f32 * 0.10;
                            let mat = if k % 3 == 0 {
                                gold_razor.clone()
                            } else {
                                leaf_mote.clone()
                            };
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(mat),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * rad, yy, a.sin() * rad)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a + 0.25)
                                            * Quat::from_rotation_z(0.18),
                                    )
                                    .with_scale(Vec3::new(0.045, 0.018, 0.22)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos,
                    [0.16, 0.84, 0.58],
                    110_000.0 * stage_boost,
                    11.0,
                    0.24,
                );
            }
            SimVfxKind::FireMeteorLotus => {
                // Organic painted curl-warped roaring flame plume eruption over obsidian magma fissure + Bagua fire ring
                let gold_mat = hdr_mat(
                    &mut materials,
                    [1.0, 0.76, 0.24],
                    [3.8, 1.9, 0.30],
                    0.86,
                    true,
                );
                let dark_ember_ring = hdr_mat(
                    &mut materials,
                    [0.98, 0.34, 0.06],
                    [3.4, 0.86, 0.10],
                    0.84,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.42)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.52,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.50,
                                end_s: r * 1.18,
                                rise_speed: 0.28,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.scorch_blast_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.02, 0.0).with_scale(Vec3::splat(0.98)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.molten_crack_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(1.52)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_fire_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.07, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(dark_ember_ring),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.11, 0.0).with_scale(Vec3::splat(1.08)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold_mat),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.15, 0.0).with_scale(Vec3::splat(0.64)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.flame_plume_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.02, 0.0)
                                .with_scale(Vec3::new(0.88, 1.48, 0.88)),
                        ));
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            let outer = k % 2 == 0;
                            let dist = if outer { 0.54 } else { 0.28 };
                            let w_sp = if outer { 0.64 } else { 0.52 };
                            let h_sp = if outer { 1.22 } else { 0.98 };
                            p.spawn((
                                Mesh3d(assets.crossed_card.clone()),
                                MeshMaterial3d(assets.flame_plume_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * dist, 0.02, a.sin() * dist)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a + k as f32 * 0.45)
                                            * Quat::from_rotation_z(if outer {
                                                -0.44
                                            } else {
                                                -0.22
                                            }),
                                    )
                                    .with_scale(Vec3::new(w_sp, h_sp, w_sp)),
                            ));
                        }
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::splat(0.76)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.6,
                    [1.0, 0.46, 0.14],
                    340_000.0 * stage_boost,
                    15.5,
                    0.38,
                );
            }
            SimVfxKind::FrostSpikeFan => {
                // Chromatic cobalt-cerulean frost spears over dry-brush sumi-frost sweep (zero white wash)
                let ice_bright = hdr_mat(
                    &mut materials,
                    [0.36, 0.82, 0.98],
                    [0.72, 2.35, 3.65],
                    0.90,
                    false,
                );
                let ice_deep = hdr_mat(
                    &mut materials,
                    [0.10, 0.42, 0.72],
                    [0.18, 0.96, 1.95],
                    0.92,
                    false,
                );
                let frost_brush = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [0.32, 1.48, 2.65],
                    0.88,
                    [0.015, 0.04, 0.10],
                    0.26,
                    [3.2, -1.6, 6.8],
                    false,
                    0.20,
                );
                let frost_rim = hdr_mat(
                    &mut materials,
                    [0.54, 0.90, 1.0],
                    [0.95, 2.40, 3.60],
                    0.62,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.2)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.52,
                            motion: VfxMotion::FrostErupt {
                                final_scale: 1.0 + f32::from(ev.charge_stage) * 0.14,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.crescent_ink.clone()),
                            MeshMaterial3d(frost_brush.clone()),
                            AnimatedWuxiaMat {
                                handle: frost_brush,
                                age: 0.0,
                                lifetime: 0.52,
                                base_cut: 0.20,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.3, 0.10, 0.0).with_scale(Vec3::splat(r * 1.04)),
                        ));
                        p.spawn((
                            Mesh3d(assets.crescent_slim.clone()),
                            MeshMaterial3d(frost_rim),
                            NotShadowCaster,
                            Transform::from_xyz(0.32, 0.16, 0.0).with_scale(Vec3::splat(r * 0.96)),
                        ));
                        // 13 jagged faceted glacial spears radiating across the 92° cone (+X forward)
                        for row in 0..3 {
                            let dist = r * (0.30 + row as f32 * 0.28);
                            let count = 3 + row * 2;
                            for k in 0..count {
                                let frac = if count == 1 {
                                    0.0
                                } else {
                                    k as f32 / (count - 1) as f32 - 0.5
                                };
                                let a = frac * 1.48;
                                let h_spike =
                                    1.25 + row as f32 * 0.68 + if k % 2 == 0 { 0.35 } else { 0.0 };
                                let w_spike = 0.78 + row as f32 * 0.26;
                                p.spawn((
                                    Mesh3d(assets.crossed_card.clone()),
                                    MeshMaterial3d(assets.frost_shard_mat.clone()),
                                    NotShadowCaster,
                                    Transform::from_xyz(a.cos() * dist, 0.0, a.sin() * dist)
                                        .with_rotation(
                                            Quat::from_rotation_y(-a + k as f32 * 0.5)
                                                * Quat::from_rotation_z(-0.30),
                                        )
                                        .with_scale(Vec3::new(w_spike, h_spike * 1.24, w_spike)),
                                ));
                                let _ = (&ice_bright, &ice_deep);
                            }
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::new(yaw_rad.cos() * 2.4, 1.2, -yaw_rad.sin() * 2.4),
                    [0.24, 0.72, 0.98],
                    135_000.0 * stage_boost,
                    12.5,
                    0.30,
                );
            }
            SimVfxKind::ThunderSkyBolt => {
                let thunder_ring = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [4.2, 3.1, 9.8],
                    0.94,
                    [0.05, 0.02, 0.12],
                    0.18,
                    [4.8, -3.4, 7.6],
                    true,
                    0.18,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.48,
                            motion: VfxMotion::ThunderColumn { base_r: r },
                        },
                    ))
                    .with_children(|p| {
                        // 512×512 Daoist `八卦雷阵` calligraphy ground rune + branching dielectric lightning forks
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_thunder_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::splat(r * 1.14)),
                        ));
                        for &(orig, knee, tip) in &[
                            (
                                Vec3::new(0.42, 2.7, -0.28),
                                Vec3::new(1.38, 1.85, -0.52),
                                Vec3::new(2.25, 0.58, -1.28),
                            ),
                            (
                                Vec3::new(-0.38, 5.4, 0.34),
                                Vec3::new(-1.26, 4.15, 1.18),
                                Vec3::new(-2.58, 2.38, 1.48),
                            ),
                            (
                                Vec3::new(0.48, 8.2, -0.24),
                                Vec3::new(1.62, 6.85, 0.36),
                                Vec3::new(2.74, 4.95, 1.42),
                            ),
                            (
                                Vec3::new(-0.28, 11.1, 0.28),
                                Vec3::new(-1.42, 9.65, -0.46),
                                Vec3::new(-2.38, 7.82, -1.62),
                            ),
                        ] {
                            for (a, b, w) in [(orig, knee, 0.068f32), (knee, tip, 0.036)] {
                                let d = b - a;
                                let l = d.length();
                                p.spawn((
                                    Mesh3d(assets.cyl.clone()),
                                    MeshMaterial3d(assets.white_hot_mat.clone()),
                                    NotShadowCaster,
                                    Transform::from_translation(a.midpoint(b))
                                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, d / l))
                                        .with_scale(Vec3::new(w, l, w)),
                                ));
                            }
                        }
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.22, 0.0).with_scale(Vec3::splat(r * 0.85)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(thunder_ring.clone()),
                            AnimatedWuxiaMat {
                                handle: thunder_ring,
                                age: 0.0,
                                lifetime: 0.48,
                                base_cut: 0.18,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(r * 1.34)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::splat(r * 0.96)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_xyz(0.0, 0.18, 0.0).with_scale(Vec3::splat(r * 0.56)),
                        ));
                        // Continuous vertex-linked jagged heavenly lightning bolt descending from sky
                        let pts = [
                            Vec3::new(0.00, 0.0, 0.00),
                            Vec3::new(0.42, 2.7, -0.28),
                            Vec3::new(-0.38, 5.4, 0.34),
                            Vec3::new(0.48, 8.2, -0.24),
                            Vec3::new(-0.28, 11.1, 0.28),
                            Vec3::new(0.24, 14.2, -0.18),
                            Vec3::new(0.00, 17.5, 0.00),
                        ];
                        for pair in pts.windows(2) {
                            let (a, b) = (pair[0], pair[1]);
                            let delta = b - a;
                            let len = delta.length();
                            let q = Quat::from_rotation_arc(Vec3::Y, delta / len);
                            let mid = a.midpoint(b);
                            p.spawn((
                                Mesh3d(assets.cyl.clone()),
                                MeshMaterial3d(assets.white_hot_mat.clone()),
                                NotShadowCaster,
                                Transform::from_translation(mid)
                                    .with_rotation(q)
                                    .with_scale(Vec3::new(0.22, len * 1.05, 0.22)),
                            ));
                            p.spawn((
                                Mesh3d(assets.cyl.clone()),
                                MeshMaterial3d(core_mat.clone()),
                                NotShadowCaster,
                                Transform::from_translation(mid)
                                    .with_rotation(q)
                                    .with_scale(Vec3::new(0.58, len * 1.04, 0.58)),
                            ));
                        }
                        // 6 jagged diagonal lightning branch forks whipping off the central bolt
                        for k in 0..6 {
                            let a = (k as f32 / 6.0) * std::f32::consts::TAU + 0.35;
                            let y = 1.6 + (k as f32) * 1.35;
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(assets.white_hot_mat.clone()),
                                Transform::from_xyz(a.cos() * 1.05, y, a.sin() * 1.05)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.58),
                                    )
                                    .with_scale(Vec3::new(0.16, 3.3, 0.16)),
                            ));
                        }
                        // Ascending shock collar halfway up column
                        p.spawn((
                            Mesh3d(assets.ring_thick.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(0.0, 1.85, 0.0).with_scale(Vec3::splat(r * 0.68)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 3.0,
                    [0.72, 0.64, 1.0],
                    560_000.0 * stage_boost,
                    20.0,
                    0.38,
                );
            }
            SimVfxKind::MeridianPierceCone => {
                commands
                    .spawn((
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.40,
                            motion: VfxMotion::PierceBeam,
                        },
                    ))
                    .with_children(|p| {
                        // Razor glowing lance needle oriented forward along +X
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(0.44, r * 1.65, 0.44)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(-0.35, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(0.86, r * 1.9, 0.86)),
                        ));
                        // 3 vertical sonic pressure rings piercing along axis
                        for k in 0..3 {
                            let x = -1.6 + k as f32 * 1.45;
                            let rr = 0.75 + k as f32 * 0.48;
                            p.spawn((
                                Mesh3d(assets.ring_thin.clone()),
                                MeshMaterial3d(if k == 1 {
                                    assets.ink_mat.clone()
                                } else {
                                    core_mat.clone()
                                }),
                                Transform::from_xyz(x, 0.0, 0.0)
                                    .with_rotation(Quat::from_rotation_z(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(rr)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos,
                    ev.color_rgb,
                    260_000.0 * stage_boost,
                    13.0,
                    0.28,
                );
            }
            SimVfxKind::SnareNetBurst => {
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.35)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.46,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.55,
                                end_s: r * 1.02,
                                rise_speed: -0.25,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        for k in -2..=2 {
                            let off = k as f32 * 0.34;
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(core_mat.clone()),
                                Transform::from_xyz(0.0, 0.04, off)
                                    .with_scale(Vec3::new(1.88, 0.05, 0.06)),
                            ));
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(core_mat.clone()),
                                Transform::from_xyz(off, 0.04, 0.0)
                                    .with_scale(Vec3::new(0.06, 0.05, 1.88)),
                            ));
                        }
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            p.spawn((
                                Mesh3d(assets.sphere.clone()),
                                MeshMaterial3d(assets.white_hot_mat.clone()),
                                Transform::from_xyz(a.cos() * 0.98, 0.08, a.sin() * 0.98)
                                    .with_scale(Vec3::splat(0.11)),
                            ));
                        }
                    });
            }
            SimVfxKind::QiEmpowerDome => {
                let qi_ring = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [7.2, 5.6, 1.8],
                    0.92,
                    [0.06, 0.04, 0.01],
                    0.16,
                    [2.4, -2.0, 5.6],
                    true,
                    0.16,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.35)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.56,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 6.2,
                                start_s: r * 0.42,
                                end_s: r * 1.06,
                            },
                        },
                    ))
                    .with_children(|p| {
                        let dome_mat = hdr_mat(
                            &mut materials,
                            ev.color_rgb,
                            [h[0] * 0.55, h[1] * 0.55, h[2] * 0.55],
                            0.34,
                            true,
                        );
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(qi_ring.clone()),
                            AnimatedWuxiaMat {
                                handle: qi_ring,
                                age: 0.0,
                                lifetime: 0.56,
                                base_cut: 0.16,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::splat(1.38)),
                        ));
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(dome_mat),
                            Transform::from_xyz(0.0, 0.32, 0.0)
                                .with_scale(Vec3::new(0.76, 0.58, 0.76)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thick.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.04)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_xyz(0.0, 0.44, 0.0).with_scale(Vec3::splat(0.84)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(0.0, 0.82, 0.0).with_scale(Vec3::splat(0.58)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.4,
                    ev.color_rgb,
                    340_000.0,
                    15.0,
                    0.42,
                );
            }
            SimVfxKind::DashAfterimage => {
                let ghost = hdr_mat(
                    &mut materials,
                    ev.color_rgb,
                    [h[0] * 0.8, h[1] * 0.8, h[2] * 0.8],
                    0.58,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.38,
                            motion: VfxMotion::FadeGhost,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(ghost.clone()),
                            Transform::from_xyz(0.0, 0.72, 0.0)
                                .with_scale(Vec3::new(0.38, 0.92, 0.42)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(ghost.clone()),
                            Transform::from_xyz(0.0, 1.18, 0.0)
                                .with_scale(Vec3::new(0.34, 0.54, 0.48)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(ghost),
                            Transform::from_xyz(0.0, 1.78, 0.0)
                                .with_scale(Vec3::new(0.60, 0.32, 0.60)),
                        ));
                    });
            }
            SimVfxKind::ChargeStageGlint | SimVfxKind::DeflectRing => {
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.35)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.32,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.4,
                                end_s: r * 1.15,
                                rise_speed: 0.3,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thick.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::from_xyz(0.0, -0.05, 0.0).with_scale(Vec3::splat(0.88)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_scale(Vec3::new(2.2, 0.08, 0.08)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_scale(Vec3::new(0.08, 0.08, 2.2)),
                        ));
                    });
                spawn_flash(&mut commands, pos, ev.color_rgb, 190_000.0, 10.0, 0.22);
            }
            SimVfxKind::HitSpark => {
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.35)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.24,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.32,
                                end_s: r * 0.92,
                                rise_speed: 0.7,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(core_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(assets.white_hot_mat.clone()),
                            Transform::from_rotation(Quat::from_rotation_y(0.6))
                                .with_scale(Vec3::new(1.6, 0.10, 0.10)),
                        ));
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(core_mat),
                            Transform::from_rotation(Quat::from_rotation_y(-0.8))
                                .with_scale(Vec3::new(1.5, 0.10, 0.10)),
                        ));
                    });
            }
            SimVfxKind::PropShatterPuff => {
                let soft_puff = hdr_mat(
                    &mut materials,
                    ev.color_rgb,
                    if ev.empowered {
                        [4.5, 2.0, 0.5]
                    } else {
                        [0.22, 0.18, 0.14]
                    },
                    if ev.empowered { 0.65 } else { 0.34 },
                    ev.empowered,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(0.30)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.22,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.25,
                                end_s: r * 0.78,
                                rise_speed: 0.85,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.ink_splash_mat.clone()),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::splat(0.42)),
                        ));
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(soft_puff),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::new(0.45, 0.32, 0.45)),
                        ));
                    });
            }
            SimVfxKind::SwordRainUltimate => {
                // Page I `绝学` · 万剑归宗 dry-brush emerald sumi-ink & antique-gold sword-array shockwave
                let ult_brush = wuxia_brush_mat(
                    &mut wuxia_mats,
                    [0.14, 1.52, 1.06],
                    0.92,
                    [0.008, 0.018, 0.018],
                    0.30,
                    [4.4, -1.2, 6.6],
                    false,
                    0.24,
                );
                let jade_ring = hdr_mat(
                    &mut materials,
                    [0.12, 0.78, 0.62],
                    [0.24, 1.90, 1.45],
                    0.82,
                    false,
                );
                let gold_rim = hdr_mat(
                    &mut materials,
                    [0.98, 0.80, 0.34],
                    [2.80, 1.96, 0.38],
                    0.86,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.45)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.72,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 5.4,
                                start_s: r * 0.58,
                                end_s: r * 1.15,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_jade_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(0.76)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold_rim.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.02)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(jade_ring),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::splat(0.66)),
                        ));
                        for k in 0..2 {
                            let a = k as f32 * std::f32::consts::PI;
                            p.spawn((
                                Mesh3d(assets.crescent_slim.clone()),
                                MeshMaterial3d(ult_brush.clone()),
                                AnimatedWuxiaMat {
                                    handle: ult_brush.clone(),
                                    age: 0.0,
                                    lifetime: 0.72,
                                    base_cut: 0.24,
                                },
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.16 + k as f32 * 0.18, 0.0)
                                    .with_rotation(Quat::from_rotation_y(a)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 2.4,
                    [0.18, 0.86, 0.68],
                    165_000.0,
                    16.0,
                    0.48,
                );
            }
            SimVfxKind::MagmaCalderaUltimate => {
                // Page II `绝学` · 九阳焚天阵 expanding obsidian-lava fissure burst
                let crimson = hdr_mat(
                    &mut materials,
                    [0.92, 0.18, 0.04],
                    [3.6, 0.58, 0.06],
                    0.92,
                    false,
                );
                let gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.72, 0.20],
                    [4.2, 2.0, 0.28],
                    0.86,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.42)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.74,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.52,
                                end_s: r * 1.24,
                                rise_speed: 0.28,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.molten_crack_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(1.38)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(gold),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        for k in 0..8 {
                            let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                            p.spawn((
                                Mesh3d(assets.cone.clone()),
                                MeshMaterial3d(crimson.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * 0.72, 0.48, a.sin() * 0.72)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.52),
                                    )
                                    .with_scale(Vec3::new(0.14, 1.35, 0.10)),
                            ));
                        }
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 2.2,
                    [1.0, 0.42, 0.12],
                    360_000.0,
                    19.0,
                    0.58,
                );
            }
            SimVfxKind::StormJudgementUltimate => {
                // Page III `绝学` · 九霄引雷劫 overhead violet judgement shockwave
                let violet = hdr_mat(
                    &mut materials,
                    [0.54, 0.40, 1.0],
                    [2.4, 1.5, 5.2],
                    0.90,
                    false,
                );
                let rim = hdr_mat(
                    &mut materials,
                    [0.78, 0.88, 1.0],
                    [2.2, 2.8, 5.6],
                    0.82,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(r * 0.48)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.70,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 8.4,
                                start_s: r * 0.56,
                                end_s: r * 1.18,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(rim),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(violet),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::splat(0.62)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 2.8,
                    [0.62, 0.54, 1.0],
                    320_000.0,
                    18.0,
                    0.52,
                );
            }
            SimVfxKind::MeltReactionBurst => {
                // Distinct dual-tone thermal detonation (vermilion ember petals + sharp ice-azure ring)
                let fire_mat = hdr_mat(
                    &mut materials,
                    [0.98, 0.36, 0.10],
                    [3.9, 1.25, 0.16],
                    0.92,
                    false,
                );
                let frost_mat = hdr_mat(
                    &mut materials,
                    [0.32, 0.86, 1.0],
                    [0.9, 2.9, 4.1],
                    0.88,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.4)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.50,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.36,
                                end_s: r * 1.08,
                                rise_speed: 0.65,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(frost_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(1.06)),
                        ));
                        p.spawn((
                            Mesh3d(assets.ring_thin.clone()),
                            MeshMaterial3d(fire_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.18, 0.0).with_scale(Vec3::splat(0.74)),
                        ));
                        for k in 0..6 {
                            let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                            let mat = if k % 2 == 0 {
                                fire_mat.clone()
                            } else {
                                frost_mat.clone()
                            };
                            p.spawn((
                                Mesh3d(assets.cone.clone()),
                                MeshMaterial3d(mat),
                                NotShadowCaster,
                                Transform::from_xyz(a.cos() * 0.45, 0.32, a.sin() * 0.45)
                                    .with_rotation(
                                        Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.72),
                                    )
                                    .with_scale(Vec3::new(0.11, 0.78, 0.08)),
                            ));
                        }
                    });
                spawn_flash(&mut commands, pos, [1.0, 0.54, 0.22], 220_000.0, 12.0, 0.32);
            }
            SimVfxKind::SuperconductChain => {
                let arc_mat = hdr_mat(
                    &mut materials,
                    [0.58, 0.78, 1.0],
                    [2.0, 3.0, 5.8],
                    0.90,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.5)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.42,
                            motion: VfxMotion::BurstExpand {
                                start_s: r * 0.40,
                                end_s: r * 1.05,
                                rise_speed: 0.35,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(arc_mat.clone()),
                            NotShadowCaster,
                        ));
                        for k in 0..4 {
                            let a = (k as f32 / 4.0) * std::f32::consts::PI;
                            p.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(arc_mat.clone()),
                                NotShadowCaster,
                                Transform::from_rotation(Quat::from_rotation_y(a))
                                    .with_scale(Vec3::new(1.85, 0.04, 0.04)),
                            ));
                        }
                    });
            }
            SimVfxKind::CancelFlash => {
                // Sleek jade-gold delay-cancel (`dc`) snap ring around the hero
                let dc_mat = hdr_mat(
                    &mut materials,
                    [0.24, 0.94, 0.78],
                    [0.68, 3.1, 2.45],
                    0.88,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_scale(Vec3::splat(0.45)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.26,
                            motion: VfxMotion::BurstExpand {
                                start_s: 0.55,
                                end_s: r,
                                rise_speed: 0.25,
                            },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.ring_razor.clone()),
                            MeshMaterial3d(dc_mat),
                            NotShadowCaster,
                        ));
                    });
            }
            SimVfxKind::ChestLootBurst => {
                // Soft vertical Fresnel + silk-shimmer WESL triumph pillar (zero blunt top cutoff)
                // layered with glowing gilded flare & ground `八卦` rune seal on chest open.
                let outer_silk = wuxia_mats.add(WuxiaVfxMaterial {
                    fx: WuxiaVfxParams {
                        core_hdr: Vec4::new(h[0] * 0.72, h[1] * 0.72, h[2] * 0.72, 0.76),
                        rim_color: Vec4::new(
                            ev.color_rgb[0] * 1.15,
                            ev.color_rgb[1] * 0.68,
                            ev.color_rgb[2] * 0.22,
                            0.12,
                        ),
                        scroll_params: Vec4::new(1.4, 2.8, 5.2, 0.0),
                        shape_params: Vec4::new(0.0, 2.0, 0.15, 0.0),
                    },
                });
                let inner_core = wuxia_mats.add(WuxiaVfxMaterial {
                    fx: WuxiaVfxParams {
                        core_hdr: Vec4::new(h[0] * 1.12, h[1] * 1.05, h[2] * 0.92, 0.94),
                        rim_color: Vec4::new(h[0] * 0.65, h[1] * 0.50, h[2] * 0.20, 0.08),
                        scroll_params: Vec4::new(-2.0, 4.1, 7.4, 0.6),
                        shape_params: Vec4::new(0.0, 2.0, 0.12, 0.0),
                    },
                });
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.96,
                            motion: VfxMotion::ThunderColumn { base_r: r },
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(outer_silk.clone()),
                            AnimatedWuxiaMat {
                                handle: outer_silk,
                                age: 0.0,
                                lifetime: 0.96,
                                base_cut: 0.0,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0)
                                .with_scale(Vec3::new(0.86, 6.8, 0.86)),
                        ));
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(inner_core.clone()),
                            AnimatedWuxiaMat {
                                handle: inner_core,
                                age: 0.0,
                                lifetime: 0.96,
                                base_cut: 0.0,
                            },
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0)
                                .with_scale(Vec3::new(0.34, 8.6, 0.34)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.aura_flare_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.38, 0.0).with_scale(Vec3::splat(2.7)),
                        ));
                        p.spawn((
                            Mesh3d(assets.decal_quad.clone()),
                            MeshMaterial3d(assets.bagua_gold_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(2.3)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.8,
                    ev.color_rgb,
                    290_000.0,
                    16.0,
                    0.62,
                );
            }
            SimVfxKind::QinggongLeapRing => {
                // Crisp trait-tinted silk-wind cloud-step ring + rising inner qi ring beneath hero's boots
                let ring_outer = hdr_mat(&mut materials, ev.color_rgb, h, 0.90, true);
                let ring_inner = hdr_mat(
                    &mut materials,
                    [0.98, 0.99, 1.0],
                    [h[0] * 1.15, h[1] * 1.15, h[2] * 1.15],
                    0.82,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(ring_outer),
                    NotShadowCaster,
                    Transform::from_translation(pos + Vec3::Y * 0.08).with_scale(Vec3::splat(0.38)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.44,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.40,
                            end_s: r * 1.35,
                            rise_speed: 0.55,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_thin.clone()),
                    MeshMaterial3d(ring_inner),
                    NotShadowCaster,
                    Transform::from_translation(pos + Vec3::Y * 0.22).with_scale(Vec3::splat(0.28)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.36,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.28,
                            end_s: r * 0.92,
                            rise_speed: 1.85,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 0.6,
                    ev.color_rgb,
                    64_000.0,
                    7.5,
                    0.26,
                );
            }
            SimVfxKind::GaibangDragonAoE => {
                // ASTONISHING `丐帮绝学 · 天下无狗` (TLBB Homage):
                // Tectonic emerald-gold Bagua earth-rupture + 14 obsidian-jade ground spikes +
                // THREE colossal articulated 3D coiling Spirit Dragons bursting & roaring up through the ground!
                let ground_center = Vec3::new(pos.x, (pos.y - 0.55).max(0.06), pos.z);
                let jade_ring = hdr_mat(
                    &mut materials,
                    [0.16, 0.98, 0.66],
                    [0.36, 3.85, 2.35],
                    0.94,
                    true,
                );
                let gold_ring = hdr_mat(
                    &mut materials,
                    [1.0, 0.84, 0.28],
                    [3.95, 2.75, 0.46],
                    0.92,
                    true,
                );
                let dragon_head_mat = hdr_mat(
                    &mut materials,
                    [0.16, 0.98, 0.68],
                    [0.44, 3.85, 2.35],
                    0.90,
                    false,
                );
                let dragon_body_mat = hdr_mat(
                    &mut materials,
                    [0.08, 0.78, 0.54],
                    [0.20, 2.55, 1.58],
                    0.84,
                    false,
                );
                let dragon_ink_mat = hdr_mat(
                    &mut materials,
                    [0.02, 0.14, 0.13],
                    [0.03, 0.36, 0.28],
                    0.72,
                    false,
                );
                let dragon_gold_mat = hdr_mat(
                    &mut materials,
                    [1.0, 0.86, 0.30],
                    [3.95, 2.65, 0.42],
                    0.94,
                    false,
                );
                let dragon_eye_mat = hdr_mat(
                    &mut materials,
                    [1.0, 0.24, 0.10],
                    [7.2, 1.35, 0.20],
                    1.0,
                    true,
                );
                let earth_spike_mat = hdr_mat(
                    &mut materials,
                    [0.06, 0.22, 0.18],
                    [0.14, 1.18, 0.76],
                    0.94,
                    false,
                );
                // 1. Massive expanding ground-shatter shockwave rings & counter-rotating emerald/gold Bagua seals
                commands.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(assets.bagua_jade_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.05)
                        .with_scale(Vec3::splat(r * 0.52)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.65,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 2.2,
                            start_s: r * 0.55,
                            end_s: r * 1.18,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(assets.bagua_gold_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(r * 0.38)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.55,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: -3.1,
                            start_s: r * 0.38,
                            end_s: r * 0.88,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(jade_ring.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.14)
                        .with_scale(Vec3::splat(1.0)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.78,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.1,
                            end_s: r * 1.32,
                            rise_speed: 0.35,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(gold_ring.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.30)
                        .with_scale(Vec3::splat(0.9)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.92,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.9,
                            end_s: r * 1.48,
                            rise_speed: 1.45,
                        },
                    },
                ));
                // 2. 14 Jagged obsidian-jade tectonic earth shards erupting radially from the torn ground
                for k in 0..14 {
                    let a = (k as f32 / 14.0) * std::f32::consts::TAU + yaw_rad;
                    let dist = r * if k % 2 == 0 { 0.82 } else { 0.46 };
                    let h_spike = if k % 2 == 0 { 2.35 } else { 1.68 };
                    commands.spawn((
                        Mesh3d(assets.cone.clone()),
                        MeshMaterial3d(if k % 3 == 0 {
                            dragon_gold_mat.clone()
                        } else {
                            earth_spike_mat.clone()
                        }),
                        NotShadowCaster,
                        Transform::from_translation(
                            ground_center
                                + Vec3::new(a.cos() * dist, h_spike * 0.38, a.sin() * dist),
                        )
                        .with_rotation(Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.28))
                        .with_scale(Vec3::new(0.42, h_spike, 0.42)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.25,
                            motion: VfxMotion::FrostErupt {
                                final_scale: 0.52 + (k % 3) as f32 * 0.14,
                            },
                        },
                    ));
                }
                // 3. THREE sweeping, sleek, gracefully long 26-segment 3D Emerald-Gold Imperial Spirit Dragons
                //    evenly spaced 120° apart so all 3 dragons frame the entire `7 m` Bagua ring in unison!
                let dragon_specs: &[(f32, f32, f32, f32)] = &[
                    (0.35, (r * 0.92).max(5.9), 4.10, 0.00),
                    (
                        0.35 + std::f32::consts::TAU / 3.0,
                        (r * 0.92).max(5.9),
                        4.55,
                        0.02,
                    ),
                    (
                        0.35 + std::f32::consts::TAU * 2.0 / 3.0,
                        (r * 0.92).max(5.9),
                        3.85,
                        0.04,
                    ),
                ];
                for &(ang_off, radial_span, arch_height, start_delay) in dragon_specs {
                    let orbit_angle = yaw_rad + ang_off;
                    for seg_idx in 0u8..26 {
                        let frac = f32::from(seg_idx) / 25.0;
                        let base_scale = if seg_idx == 0 {
                            1.62
                        } else {
                            (0.72 - frac * 0.56).max(0.16)
                        };
                        let init_p = dragon_surge_pos(
                            ground_center,
                            orbit_angle,
                            radial_span,
                            arch_height,
                            0.01,
                        );
                        let motion = VfxMotion::DragonSurge {
                            center: ground_center,
                            orbit_angle,
                            seg_idx,
                            radial_span,
                            arch_height,
                            base_scale,
                            start_delay,
                        };
                        if seg_idx == 0 {
                            commands
                                .spawn((
                                    Transform::from_translation(init_p)
                                        .with_scale(Vec3::splat(base_scale)),
                                    Visibility::Visible,
                                    ActiveVfx {
                                        age: 0.0,
                                        lifetime: 1.95,
                                        motion,
                                    },
                                ))
                                .with_children(|hd| {
                                    hd.spawn((
                                        Mesh3d(assets.cube.clone()),
                                        MeshMaterial3d(dragon_ink_mat.clone()),
                                        NotShadowCaster,
                                        Transform::from_xyz(0.0, 0.08, -0.38)
                                            .with_scale(Vec3::new(0.50, 0.34, 1.16)),
                                    ));
                                    hd.spawn((
                                        Mesh3d(assets.cube.clone()),
                                        MeshMaterial3d(dragon_head_mat.clone()),
                                        NotShadowCaster,
                                        Transform::from_xyz(0.0, 0.12, -0.40)
                                            .with_scale(Vec3::new(0.42, 0.26, 1.12)),
                                    ));
                                    hd.spawn((
                                        Mesh3d(assets.sphere.clone()),
                                        MeshMaterial3d(dragon_head_mat.clone()),
                                        NotShadowCaster,
                                        Transform::from_xyz(0.0, 0.18, 0.10)
                                            .with_scale(Vec3::new(0.40, 0.34, 0.48)),
                                    ));
                                    hd.spawn((
                                        Mesh3d(assets.cube.clone()),
                                        MeshMaterial3d(dragon_body_mat.clone()),
                                        NotShadowCaster,
                                        Transform::from_xyz(0.0, -0.22, -0.32)
                                            .with_rotation(Quat::from_rotation_x(-0.46))
                                            .with_scale(Vec3::new(0.34, 0.15, 0.90)),
                                    ));
                                    hd.spawn((
                                        Mesh3d(assets.sphere.clone()),
                                        MeshMaterial3d(assets.white_hot_mat.clone()),
                                        NotShadowCaster,
                                        Transform::from_xyz(0.0, -0.04, -0.56)
                                            .with_scale(Vec3::splat(0.16)),
                                    ));
                                    for side in [-1.0f32, 1.0] {
                                        hd.spawn((
                                            Mesh3d(assets.cone.clone()),
                                            MeshMaterial3d(dragon_gold_mat.clone()),
                                            NotShadowCaster,
                                            Transform::from_xyz(side * 0.24, 0.48, 0.52)
                                                .with_rotation(Quat::from_euler(
                                                    EulerRot::YXZ,
                                                    side * 0.26,
                                                    1.16,
                                                    side * -0.26,
                                                ))
                                                .with_scale(Vec3::new(0.085, 1.42, 0.085)),
                                        ));
                                        hd.spawn((
                                            Mesh3d(assets.sphere.clone()),
                                            MeshMaterial3d(dragon_eye_mat.clone()),
                                            NotShadowCaster,
                                            Transform::from_xyz(side * 0.24, 0.22, -0.22)
                                                .with_scale(Vec3::splat(0.10)),
                                        ));
                                        hd.spawn((
                                            Mesh3d(assets.cube.clone()),
                                            MeshMaterial3d(dragon_gold_mat.clone()),
                                            NotShadowCaster,
                                            Transform::from_xyz(side * 0.46, -0.02, -0.74)
                                                .with_rotation(Quat::from_euler(
                                                    EulerRot::YXZ,
                                                    side * -0.44,
                                                    0.14,
                                                    side * 0.18,
                                                ))
                                                .with_scale(Vec3::new(0.042, 0.042, 1.38)),
                                        ));
                                    }
                                    for m_idx in 0..3 {
                                        let ang = (m_idx as f32 - 1.0) * 0.46;
                                        hd.spawn((
                                            Mesh3d(assets.cone.clone()),
                                            MeshMaterial3d(dragon_gold_mat.clone()),
                                            NotShadowCaster,
                                            Transform::from_xyz(ang * 0.40, 0.34, 0.52)
                                                .with_rotation(Quat::from_euler(
                                                    EulerRot::YXZ,
                                                    ang,
                                                    1.26,
                                                    0.0,
                                                ))
                                                .with_scale(Vec3::new(0.11, 0.84, 0.11)),
                                        ));
                                    }
                                });
                        } else {
                            let body_mat = if seg_idx % 2 == 0 {
                                dragon_head_mat.clone()
                            } else {
                                dragon_body_mat.clone()
                            };
                            commands
                                .spawn((
                                    Transform::from_translation(init_p)
                                        .with_scale(Vec3::splat(base_scale)),
                                    Visibility::Visible,
                                    ActiveVfx {
                                        age: 0.0,
                                        lifetime: 1.95,
                                        motion,
                                    },
                                ))
                                .with_children(|seg| {
                                    seg.spawn((
                                        Mesh3d(assets.sphere.clone()),
                                        MeshMaterial3d(dragon_ink_mat.clone()),
                                        NotShadowCaster,
                                        Transform::from_xyz(0.0, -0.08, 0.0)
                                            .with_scale(Vec3::new(0.86, 0.78, 1.92)),
                                    ));
                                    seg.spawn((
                                        Mesh3d(assets.sphere.clone()),
                                        MeshMaterial3d(body_mat),
                                        NotShadowCaster,
                                        Transform::from_scale(Vec3::new(0.76, 0.70, 1.85)),
                                    ));
                                    seg.spawn((
                                        Mesh3d(assets.cone.clone()),
                                        MeshMaterial3d(dragon_gold_mat.clone()),
                                        NotShadowCaster,
                                        Transform::from_xyz(0.0, 0.88, 0.12)
                                            .with_rotation(Quat::from_rotation_x(0.52))
                                            .with_scale(Vec3::new(0.16, 1.12, 0.54)),
                                    ));
                                    if seg_idx == 5 || seg_idx == 15 {
                                        for side in [-1.0f32, 1.0] {
                                            seg.spawn((
                                                Mesh3d(assets.cone.clone()),
                                                MeshMaterial3d(dragon_gold_mat.clone()),
                                                NotShadowCaster,
                                                Transform::from_xyz(side * 0.92, -0.44, -0.15)
                                                    .with_rotation(Quat::from_rotation_z(
                                                        side * -0.95,
                                                    ))
                                                    .with_scale(Vec3::new(0.18, 1.05, 0.18)),
                                            ));
                                        }
                                    }
                                    if seg_idx == 25 {
                                        seg.spawn((
                                            Mesh3d(assets.cone.clone()),
                                            MeshMaterial3d(dragon_gold_mat.clone()),
                                            NotShadowCaster,
                                            Transform::from_xyz(0.0, 0.18, 1.45)
                                                .with_rotation(Quat::from_rotation_x(1.42))
                                                .with_scale(Vec3::new(0.68, 2.85, 0.40)),
                                        ));
                                    }
                                });
                        }
                    }
                }
                spawn_flash(
                    &mut commands,
                    ground_center + Vec3::Y * 3.0,
                    [0.24, 1.0, 0.68],
                    850_000.0,
                    26.0,
                    1.45,
                );
            }
            SimVfxKind::FeilongOrbitBurst => {
                // `丐帮 · 飞龙在天` blazing golden-vermilion dragon-aura activation burst!
                let gold_ring = hdr_mat(
                    &mut materials,
                    [1.0, 0.80, 0.24],
                    [4.2, 2.6, 0.45],
                    0.92,
                    true,
                );
                let crim_ring = hdr_mat(
                    &mut materials,
                    [1.0, 0.36, 0.12],
                    [3.8, 1.15, 0.20],
                    0.88,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(gold_ring),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.8)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.62,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.85,
                            end_s: r * 1.18,
                            rise_speed: 0.9,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(crim_ring),
                    NotShadowCaster,
                    Transform::from_translation(pos + Vec3::Y * 0.45).with_scale(Vec3::splat(0.6)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.72,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.70,
                            end_s: r * 1.32,
                            rise_speed: 1.6,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(assets.bagua_gold_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(Vec3::new(pos.x, (pos.y - 0.80).max(0.08), pos.z))
                        .with_scale(Vec3::splat(r * 0.52)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.95,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 3.6,
                            start_s: r * 0.58,
                            end_s: r * 1.04,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    pos + Vec3::Y * 1.2,
                    [1.0, 0.72, 0.20],
                    420_000.0,
                    18.0,
                    0.65,
                );
            }
            SimVfxKind::LiumaiWaveCast => {
                // Crisp high-tempo cyan finger-Qi muzzle flash ring
                let muzzle_mat = hdr_mat(
                    &mut materials,
                    [0.24, 0.90, 1.0],
                    [1.4, 4.8, 6.2],
                    0.88,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(muzzle_mat),
                    NotShadowCaster,
                    Transform::from_translation(pos)
                        .with_rotation(rot * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.28)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.22,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.26,
                            end_s: 1.22,
                            rise_speed: 0.0,
                        },
                    },
                ));
            }
            SimVfxKind::ZhongchongBazooka => {
                // COLOSSAL `大理天龙 · 中冲剑 · 破军重炮`: 16 m piercing Qi bazooka railgun corridor!
                let beam_len = r.clamp(12.0, 17.0);
                let core_white = hdr_mat(
                    &mut materials,
                    [1.0, 0.95, 0.82],
                    [7.2, 5.4, 2.2],
                    0.96,
                    true,
                );
                let outer_crim = hdr_mat(
                    &mut materials,
                    [1.0, 0.34, 0.10],
                    [5.8, 1.75, 0.28],
                    0.88,
                    true,
                );
                let shock_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.84, 0.28],
                    [5.2, 3.6, 0.65],
                    0.92,
                    true,
                );
                commands
                    .spawn((
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.86,
                            motion: VfxMotion::BazookaHold,
                        },
                    ))
                    .with_children(|b| {
                        // Inner white-hot railgun beam core (`+X` forward via -PI/2 Z rotation of Y-up tube)
                        b.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(core_white.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.4, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(0.42, beam_len, 0.42)),
                        ));
                        // Blazing crimson-vermilion outer bazooka cannon energy sheath
                        b.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(outer_crim.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.3, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(1.12, beam_len + 0.4, 1.12)),
                        ));
                        // Blazing muzzle flare core sphere right in front of caster
                        b.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(core_white),
                            NotShadowCaster,
                            Transform::from_xyz(0.75, 0.0, 0.0).with_scale(Vec3::splat(0.95)),
                        ));
                        // 6 crisp hollow high-caliber recoil shockwave rings floating clear above floor!
                        for k in 0..6 {
                            let dx = 1.6 + k as f32 * 2.50;
                            let ring_r = 0.72 + (k as f32) * 0.08;
                            b.spawn((
                                Mesh3d(assets.ring_razor.clone()),
                                MeshMaterial3d(if k % 2 == 0 {
                                    shock_gold.clone()
                                } else {
                                    outer_crim.clone()
                                }),
                                NotShadowCaster,
                                Transform::from_xyz(dx, 0.0, 0.0)
                                    .with_rotation(Quat::from_rotation_z(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(ring_r)),
                            ));
                        }
                    });
                let mid_beam = pos + Vec3::new(yaw_rad.cos() * 6.5, 0.6, -yaw_rad.sin() * 6.5);
                spawn_flash(
                    &mut commands,
                    mid_beam,
                    [1.0, 0.48, 0.16],
                    760_000.0,
                    24.0,
                    0.72,
                );
            }
            SimVfxKind::ShaoshangControlPulse => {
                // SLEEK, LOW-PROFILE `大理天龙 · 少商剑 · 绝脉寒波`:
                // Razor-clean ground-hugging indigo-cyan tactical control pulse (zero vertical clutter!)
                let ground_p = Vec3::new(pos.x, pos.y + 0.04, pos.z);
                let pulse_outer = hdr_mat(
                    &mut materials,
                    [0.32, 0.72, 1.0],
                    [1.1, 3.2, 5.8],
                    0.86,
                    true,
                );
                let pulse_inner = hdr_mat(
                    &mut materials,
                    [0.64, 0.88, 1.0],
                    [1.8, 3.8, 5.2],
                    0.74,
                    true,
                );
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(pulse_outer),
                    NotShadowCaster,
                    Transform::from_translation(ground_p).with_scale(Vec3::splat(0.5)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.56,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.65,
                            end_s: r * 1.08,
                            rise_speed: 0.08,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_thin.clone()),
                    MeshMaterial3d(pulse_inner),
                    NotShadowCaster,
                    Transform::from_translation(ground_p + Vec3::Y * 0.04)
                        .with_scale(Vec3::splat(0.4)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.48,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.45,
                            end_s: r * 0.72,
                            rise_speed: 0.04,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    ground_p + Vec3::Y * 0.7,
                    [0.34, 0.72, 1.0],
                    160_000.0,
                    12.0,
                    0.42,
                );
            }
            SimVfxKind::StarChartMythicArray => {
                // ASTONISHING `武当星宿 · 北斗神兽天象阵`:
                // 1) Rotating Big Dipper (`北斗七星`) Astrology Constellation Floor Chart
                // 2) Towering 3D Translucent Celestial Mythic Spirit Guardian (`白虎 / 麒麟` Illusion)
                // 3) Sky-Falling Celestial Starlight Swords!
                let ground_center = Vec3::new(pos.x, pos.y.max(0.08), pos.z);
                let star_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.88, 0.42],
                    [5.2, 3.8, 0.95],
                    0.96,
                    true,
                );
                let star_azure = hdr_mat(
                    &mut materials,
                    [0.38, 0.72, 1.0],
                    [1.6, 3.4, 6.2],
                    0.90,
                    true,
                );
                let mythic_body = hdr_mat(
                    &mut materials,
                    [0.42, 0.78, 1.0],
                    [1.35, 3.15, 5.45],
                    0.74,
                    false,
                );
                let mythic_mane = hdr_mat(
                    &mut materials,
                    [0.82, 0.92, 1.0],
                    [2.6, 3.8, 6.4],
                    0.82,
                    true,
                );
                let mythic_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.86, 0.34],
                    [4.6, 3.2, 0.65],
                    0.92,
                    false,
                );
                // 1. Expanding astral zodiac halo rings around Big Dipper chart
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(star_azure.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground_center + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(1.2)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.92,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.2,
                            end_s: r * 1.12,
                            rise_speed: 0.25,
                        },
                    },
                ));
                // 2. Towering 3D Translucent Celestial Mythic Spirit Guardian (`白虎 / 麒麟`) rising in heroic SE 3/4 view!
                let heroic_yaw = -0.68f32;
                let heroic_rot = Quat::from_rotation_y(heroic_yaw);
                let mythic_core = hdr_mat(
                    &mut materials,
                    [0.06, 0.18, 0.42],
                    [0.14, 0.46, 1.25],
                    0.82,
                    false,
                );
                commands
                    .spawn((
                        Transform::from_translation(ground_center + Vec3::Y * 1.4)
                            .with_rotation(heroic_rot)
                            .with_scale(Vec3::splat(0.5)),
                        Visibility::Visible,
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 2.35,
                            motion: VfxMotion::MythicAscend {
                                base_pos: ground_center,
                                yaw_rad: heroic_yaw,
                            },
                        },
                    ))
                    .with_children(|m_ent| {
                        // Deep indigo inner spine core for razor-clear silhouette contrast against bright sky/floor
                        m_ent.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(mythic_core),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, -0.05, 0.0)
                                .with_scale(Vec3::new(1.38, 1.02, 0.88)),
                        ));
                        // Broad muscular celestial torso & arched luminous spine
                        m_ent.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(mythic_body.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 0.0, 0.0)
                                .with_scale(Vec3::new(1.55, 1.18, 1.02)),
                        ));
                        m_ent.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(mythic_body.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-1.15, -0.18, 0.0)
                                .with_scale(Vec3::new(1.20, 0.92, 0.86)),
                        ));
                        // Majestic rising neck & roaring celestial White-Tiger / Qilin head facing `+X`
                        m_ent.spawn((
                            Mesh3d(assets.cyl.clone()),
                            MeshMaterial3d(mythic_body.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(1.15, 0.72, 0.0)
                                .with_rotation(Quat::from_rotation_z(-0.55))
                                .with_scale(Vec3::new(0.52, 1.38, 0.52)),
                        ));
                        m_ent.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(mythic_body.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(1.78, 1.32, 0.0)
                                .with_scale(Vec3::new(0.92, 0.72, 0.72)),
                        ));
                        // Snout & open roaring jaw
                        m_ent.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(mythic_body.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(2.38, 1.30, 0.0)
                                .with_scale(Vec3::new(0.68, 0.34, 0.48)),
                        ));
                        m_ent.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(mythic_mane.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(2.30, 1.02, 0.0)
                                .with_rotation(Quat::from_rotation_z(-0.34))
                                .with_scale(Vec3::new(0.56, 0.16, 0.38)),
                        ));
                        // Radiant golden brow crown (`王` celestial crest) + twin curved Qilin antlers + blazing eyes!
                        m_ent.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(mythic_gold.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(1.96, 1.84, 0.0)
                                .with_rotation(Quat::from_rotation_z(-0.22))
                                .with_scale(Vec3::new(0.24, 0.64, 0.24)),
                        ));
                        for side in [-1.0f32, 1.0] {
                            m_ent.spawn((
                                Mesh3d(assets.cone.clone()),
                                MeshMaterial3d(mythic_gold.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(1.42, 1.98, side * 0.34)
                                    .with_rotation(Quat::from_euler(
                                        EulerRot::YXZ,
                                        side * 0.20,
                                        side * 0.28,
                                        0.72,
                                    ))
                                    .with_scale(Vec3::new(0.11, 1.42, 0.11)),
                            ));
                            // Blazing golden-white eyes
                            m_ent.spawn((
                                Mesh3d(assets.sphere.clone()),
                                MeshMaterial3d(star_gold.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(2.12, 1.44, side * 0.30)
                                    .with_scale(Vec3::splat(0.13)),
                            ));
                            // Sweeping celestial spirit wing-blades flaring heroically behind shoulders!
                            for feather in 0..4 {
                                let ff = feather as f32;
                                m_ent.spawn((
                                    Mesh3d(assets.cone.clone()),
                                    MeshMaterial3d(if feather % 2 == 0 {
                                        mythic_mane.clone()
                                    } else {
                                        star_azure.clone()
                                    }),
                                    NotShadowCaster,
                                    Transform::from_xyz(
                                        0.25 - ff * 0.42,
                                        0.75 + ff * 0.26,
                                        side * (0.95 + ff * 0.46),
                                    )
                                    .with_rotation(Quat::from_euler(
                                        EulerRot::YXZ,
                                        side * -0.45,
                                        side * (0.78 + ff * 0.12),
                                        0.68,
                                    ))
                                    .with_scale(Vec3::new(
                                        0.22,
                                        2.35 - ff * 0.25,
                                        0.12,
                                    )),
                                ));
                            }
                            // Raised celestial forepaws lunging forward
                            m_ent.spawn((
                                Mesh3d(assets.cyl.clone()),
                                MeshMaterial3d(mythic_body.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(1.15, -0.58, side * 0.72)
                                    .with_rotation(Quat::from_rotation_z(0.62))
                                    .with_scale(Vec3::new(0.32, 1.45, 0.32)),
                            ));
                            m_ent.spawn((
                                Mesh3d(assets.sphere.clone()),
                                MeshMaterial3d(mythic_gold.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(1.62, -1.04, side * 0.78)
                                    .with_scale(Vec3::splat(0.30)),
                            ));
                        }
                        // Flowing radiant celestial mane spikes + arching star-spirit tail
                        for k in 0..5 {
                            let kf = k as f32;
                            m_ent.spawn((
                                Mesh3d(assets.cone.clone()),
                                MeshMaterial3d(mythic_mane.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(1.05 - kf * 0.44, 1.38 - kf * 0.18, 0.0)
                                    .with_rotation(Quat::from_rotation_z(0.88))
                                    .with_scale(Vec3::new(0.20, 1.25, 0.34)),
                            ));
                        }
                        m_ent.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(mythic_mane),
                            NotShadowCaster,
                            Transform::from_xyz(-2.25, 0.35, 0.0)
                                .with_rotation(Quat::from_rotation_z(1.08))
                                .with_scale(Vec3::new(0.28, 2.55, 0.28)),
                        ));
                    });
                spawn_flash(
                    &mut commands,
                    ground_center + Vec3::Y * 4.0,
                    [0.54, 0.76, 1.0],
                    860_000.0,
                    28.0,
                    1.65,
                );
            }
            SimVfxKind::LingboMirageRing => {
                // `逍遥派 · 凌波洛神阵`: 5 luminous jade-ink mirage clones + twin sweeping lotus waves
                let jade_core = hdr_mat(
                    &mut materials,
                    [0.28, 0.94, 0.86],
                    [1.4, 5.2, 4.6],
                    0.84,
                    true,
                );
                let jade_rim = hdr_mat(
                    &mut materials,
                    [0.68, 1.0, 0.94],
                    [2.2, 5.8, 5.4],
                    0.92,
                    true,
                );
                let ground = Vec3::new(
                    pos.x,
                    if sim.active_tomb.active_inside {
                        m(jianghu_world::TOMB_FLOOR_Y_MM) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(jade_rim.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(1.0)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.85,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.0,
                            end_s: r * 1.12,
                            rise_speed: 0.2,
                        },
                    },
                ));
                for k in 0..5 {
                    let ang = k as f32 * (std::f32::consts::TAU / 5.0);
                    let mp =
                        ground + Vec3::new(ang.cos() * (r * 0.62), 0.95, ang.sin() * (r * 0.62));
                    commands.spawn((
                        Mesh3d(assets.cyl.clone()),
                        MeshMaterial3d(jade_core.clone()),
                        NotShadowCaster,
                        Transform::from_translation(mp)
                            .with_rotation(Quat::from_rotation_y(-ang))
                            .with_scale(Vec3::new(0.42, 1.85, 0.28)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.15,
                            motion: VfxMotion::FadeGhost,
                        },
                    ));
                    commands.spawn((
                        Mesh3d(assets.sphere.clone()),
                        MeshMaterial3d(jade_rim.clone()),
                        NotShadowCaster,
                        Transform::from_translation(mp + Vec3::Y * 1.05)
                            .with_scale(Vec3::splat(0.24)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.15,
                            motion: VfxMotion::FadeGhost,
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 2.2,
                    [0.24, 0.94, 0.86],
                    520_000.0,
                    20.0,
                    0.85,
                );
            }
            SimVfxKind::GoldenPalmBellDome => {
                // `少林寺 · 达摩金钟掌`: intricate hollow golden cast-bell rib lattice + rising shock rings + 5 Buddha palm pillars
                let bell_bronze = hdr_mat(
                    &mut materials,
                    [0.98, 0.74, 0.18],
                    [4.2, 2.8, 0.45],
                    0.88,
                    false,
                );
                let bell_rim = hdr_mat(
                    &mut materials,
                    [1.0, 0.90, 0.44],
                    [6.8, 4.8, 1.15],
                    0.94,
                    true,
                );
                let ground = Vec3::new(
                    pos.x,
                    if sim.active_tomb.active_inside {
                        m(jianghu_world::TOMB_FLOOR_Y_MM) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                // Engraved golden lotus-seal floor ring + crown halo ring (hollow — never washes out terrain!)
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(bell_bronze.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.12)
                        .with_scale(Vec3::splat(r * 0.88)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.35,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 1.4,
                            start_s: r * 0.72,
                            end_s: r * 0.98,
                        },
                    },
                ));
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(bell_rim.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 4.45)
                        .with_scale(Vec3::splat(r * 0.36)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.30,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: -2.6,
                            start_s: r * 0.28,
                            end_s: r * 0.44,
                        },
                    },
                ));
                // 8 arched bronze-gold temple-bell ribs forming a filigree hollow pagoda-bell cage
                for rib_i in 0..8 {
                    let ang = rib_i as f32 * (std::f32::consts::TAU / 8.0);
                    let rp =
                        ground + Vec3::new(ang.cos() * (r * 0.62), 2.25, ang.sin() * (r * 0.62));
                    let tilt = Quat::from_rotation_y(-ang + std::f32::consts::FRAC_PI_2)
                        * Quat::from_rotation_x(-0.26);
                    commands.spawn((
                        Mesh3d(assets.cyl.clone()),
                        MeshMaterial3d(bell_bronze.clone()),
                        NotShadowCaster,
                        Transform::from_translation(rp)
                            .with_rotation(tilt)
                            .with_scale(Vec3::new(0.16, 4.65, 0.16)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.25,
                            motion: VfxMotion::ThunderColumn { base_r: 0.18 },
                        },
                    ));
                }
                // 4 concentric resonant temple-bell shock rings rising skyward
                for ring_i in 0..4 {
                    commands.spawn((
                        Mesh3d(assets.ring_thick.clone()),
                        MeshMaterial3d(bell_rim.clone()),
                        NotShadowCaster,
                        Transform::from_translation(
                            ground + Vec3::Y * (0.14 + ring_i as f32 * 0.85),
                        )
                        .with_scale(Vec3::splat(1.4)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.95 + ring_i as f32 * 0.16,
                            motion: VfxMotion::BurstExpand {
                                start_s: 1.2 + ring_i as f32 * 0.35,
                                end_s: r * (1.06 + ring_i as f32 * 0.10),
                                rise_speed: 1.35,
                            },
                        },
                    ));
                }
                // 5 descending golden Buddha palm-finger light pillars
                for f_i in 0..5 {
                    let ang = f_i as f32 * (std::f32::consts::TAU / 5.0);
                    let fp =
                        ground + Vec3::new(ang.cos() * (r * 0.44), 3.4, ang.sin() * (r * 0.44));
                    commands.spawn((
                        Mesh3d(assets.cyl.clone()),
                        MeshMaterial3d(bell_rim.clone()),
                        NotShadowCaster,
                        Transform::from_translation(fp).with_scale(Vec3::new(0.32, 6.8, 0.32)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 0.90,
                            motion: VfxMotion::ThunderColumn { base_r: 0.34 },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 3.8,
                    [1.0, 0.84, 0.30],
                    780_000.0,
                    26.0,
                    1.25,
                );
            }
            SimVfxKind::FrostLotusEruption => {
                // `峨眉派 · 冰魄广寒莲`: sculpted 2-tier 12-petal crystalline frost lotus blooming upward
                let ice_petal = hdr_mat(
                    &mut materials,
                    [0.52, 0.90, 1.0],
                    [1.8, 4.6, 6.8],
                    0.84,
                    false,
                );
                let ice_core = hdr_mat(
                    &mut materials,
                    [0.88, 0.98, 1.0],
                    [3.6, 6.2, 8.2],
                    0.95,
                    true,
                );
                let ground = Vec3::new(
                    pos.x,
                    if sim.active_tomb.active_inside {
                        m(jianghu_world::TOMB_FLOOR_Y_MM) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thick.clone()),
                    MeshMaterial3d(ice_core.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.08)
                        .with_scale(Vec3::splat(1.0)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.05,
                        motion: VfxMotion::BurstExpand {
                            start_s: 1.0,
                            end_s: r * 1.10,
                            rise_speed: 0.35,
                        },
                    },
                ));
                for k in 0..12 {
                    let ang = k as f32 * (std::f32::consts::TAU / 12.0);
                    let outer = k % 2 == 0;
                    let dist = if outer { r * 0.56 } else { r * 0.30 };
                    let tilt = if outer { 0.68 } else { 0.36 };
                    let p_pos = ground + Vec3::new(ang.cos() * dist, 1.35, ang.sin() * dist);
                    commands.spawn((
                        Mesh3d(assets.cone.clone()),
                        MeshMaterial3d(if outer {
                            ice_petal.clone()
                        } else {
                            ice_core.clone()
                        }),
                        NotShadowCaster,
                        Transform::from_translation(p_pos)
                            .with_rotation(
                                Quat::from_rotation_y(-ang + std::f32::consts::FRAC_PI_2)
                                    * Quat::from_rotation_x(tilt),
                            )
                            .with_scale(Vec3::new(0.58, if outer { 3.2 } else { 2.5 }, 0.24)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.45,
                            motion: VfxMotion::FrostErupt { final_scale: 1.0 },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 2.8,
                    [0.56, 0.92, 1.0],
                    780_000.0,
                    24.0,
                    1.25,
                );
            }
            SimVfxKind::PeachBlossomDance => {
                // `姑苏醉仙 · 落英醉仙舞`: swirling crimson-pink peach blossom tempest + dual sword ribbons
                let petal_pink = hdr_mat(
                    &mut materials,
                    [1.0, 0.54, 0.72],
                    [5.8, 2.2, 3.8],
                    0.90,
                    true,
                );
                let blossom_gold = hdr_mat(
                    &mut materials,
                    [1.0, 0.84, 0.52],
                    [6.2, 4.4, 1.8],
                    0.92,
                    true,
                );
                let ground = Vec3::new(pos.x, pos.y.max(0.10), pos.z);
                for tier in 0..3 {
                    commands.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(if tier == 1 {
                            blossom_gold.clone()
                        } else {
                            petal_pink.clone()
                        }),
                        NotShadowCaster,
                        Transform::from_translation(ground + Vec3::Y * (0.45 + tier as f32 * 1.15))
                            .with_rotation(Quat::from_euler(
                                EulerRot::XYZ,
                                0.14 * (tier as f32 - 1.0),
                                0.0,
                                0.10,
                            ))
                            .with_scale(Vec3::splat(r * (0.62 + tier as f32 * 0.20))),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.25,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: 6.2 - tier as f32 * 1.1,
                                start_s: r * 0.42,
                                end_s: r * (0.95 + tier as f32 * 0.14),
                            },
                        },
                    ));
                }
                for k in 0..16 {
                    let ang = k as f32 * (std::f32::consts::TAU / 16.0);
                    let pr = r * (0.28 + (k % 4) as f32 * 0.20);
                    let py = 0.75 + (k % 5) as f32 * 0.65;
                    commands.spawn((
                        Mesh3d(assets.crescent_ink.clone()),
                        MeshMaterial3d(petal_pink.clone()),
                        NotShadowCaster,
                        Transform::from_translation(
                            ground + Vec3::new(ang.cos() * pr, py, ang.sin() * pr),
                        )
                        .with_rotation(Quat::from_euler(EulerRot::YXZ, -ang, 0.45, 0.35))
                        .with_scale(Vec3::splat(0.95)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.10,
                            motion: VfxMotion::BladeSweep {
                                spin_speed: 4.8,
                                forward_speed: 1.2,
                                yaw_rad: ang,
                            },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 2.4,
                    [1.0, 0.56, 0.74],
                    760_000.0,
                    24.0,
                    1.15,
                );
            }
            SimVfxKind::ActivityEmoteBurst => {
                // Crisp lightweight luminous ring / aroma halo marking all 13 living-world activities
                let act_mat = hdr_mat(&mut materials, ev.color_rgb, ev.hdr_rgb, 0.86, true);
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(act_mat),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.45)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.78,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.45,
                            end_s: r.min(2.1),
                            rise_speed: 1.15,
                        },
                    },
                ));
            }
            SimVfxKind::AzureDragonTornado => {
                // M33 `武当神兽 · 苍龙破九霄`: sculpted Blender 5.3 Mythic Azure-Gold Winged Dragon (`盘云应龙`)
                // ascending inside a custom WESL Mode-6 domain-warped volumetric swirling storm tornado!
                let ground = Vec3::new(
                    pos.x,
                    if sim.active_tomb.active_inside {
                        m(jianghu_world::TOMB_FLOOR_Y_MM) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                commands.spawn((
                    WorldAssetRoot(assets.glb_spirit_dragon.clone()),
                    Transform::from_translation(ground + Vec3::Y * 0.35)
                        .with_rotation(Quat::from_rotation_y(yaw_rad - 0.65))
                        .with_scale(Vec3::splat(1.38)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 2.35,
                        motion: VfxMotion::MythicAscend {
                            base_pos: ground + Vec3::Y * 0.25,
                            yaw_rad: yaw_rad - 0.65,
                        },
                    },
                ));
                // Inner & outer Mode-6 volumetric swirling cyan-gold tornado sheaths
                for (rad_m, h_m, core, rim, scroll_x) in [
                    (
                        r * 0.44,
                        7.4,
                        Vec4::new(0.42, 2.85, 3.65, 0.78),
                        Vec4::new(0.06, 0.26, 0.42, 0.20),
                        4.2,
                    ),
                    (
                        r * 0.74,
                        5.8,
                        Vec4::new(2.85, 2.25, 0.52, 0.56),
                        Vec4::new(0.14, 0.52, 0.64, 0.24),
                        -3.4,
                    ),
                ] {
                    let vmat = wuxia_mats.add(WuxiaVfxMaterial {
                        fx: WuxiaVfxParams {
                            core_hdr: core,
                            rim_color: rim,
                            scroll_params: Vec4::new(scroll_x, 2.8, 4.6, 0.0),
                            shape_params: Vec4::new(0.28, 6.0, 0.22, 0.0),
                        },
                    });
                    commands.spawn((
                        Mesh3d(assets.open_beam_tube.clone()),
                        MeshMaterial3d(vmat.clone()),
                        NotShadowCaster,
                        Transform::from_translation(ground + Vec3::Y * 0.10)
                            .with_scale(Vec3::new(rad_m, h_m, rad_m)),
                        AnimatedWuxiaMat {
                            handle: vmat,
                            age: 0.0,
                            lifetime: 2.10,
                            base_cut: 0.24,
                        },
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 2.10,
                            motion: VfxMotion::WhirlSpin {
                                spin_speed: scroll_x * 0.45,
                                start_s: 0.85,
                                end_s: 1.12,
                            },
                        },
                    ));
                }
                let az_ring = hdr_mat(
                    &mut materials,
                    [0.34, 0.92, 1.0],
                    [2.4, 5.8, 7.4],
                    0.94,
                    true,
                );
                for ri in 0..3 {
                    commands.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(az_ring.clone()),
                        NotShadowCaster,
                        Transform::from_translation(ground + Vec3::Y * (0.14 + ri as f32 * 0.95))
                            .with_scale(Vec3::splat(1.2)),
                        ActiveVfx {
                            age: 0.0,
                            lifetime: 1.25 + ri as f32 * 0.22,
                            motion: VfxMotion::BurstExpand {
                                start_s: 1.4,
                                end_s: r * (1.05 + ri as f32 * 0.14),
                                rise_speed: 1.85,
                            },
                        },
                    ));
                }
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 4.4,
                    [0.36, 0.92, 1.0],
                    1_050_000.0,
                    32.0,
                    1.65,
                );
            }
            SimVfxKind::SubstanceReactionBurst => {
                // Mode-6 volumetric fire/frost/lightning/jade plume + shockwave ring
                let ground = Vec3::new(
                    pos.x,
                    if sim.active_tomb.active_inside {
                        m(jianghu_world::TOMB_FLOOR_Y_MM) + 0.08
                    } else {
                        pos.y.max(0.08)
                    },
                    pos.z,
                );
                let vmat = wuxia_mats.add(WuxiaVfxMaterial {
                    fx: WuxiaVfxParams {
                        core_hdr: Vec4::new(h[0] * 0.58, h[1] * 0.58, h[2] * 0.58, 0.86),
                        rim_color: Vec4::new(
                            ev.color_rgb[0] * 0.24,
                            ev.color_rgb[1] * 0.24,
                            ev.color_rgb[2] * 0.24,
                            0.22,
                        ),
                        scroll_params: Vec4::new(3.2, 3.6, 5.2, 0.0),
                        shape_params: Vec4::new(0.24, 6.0, 0.22, 0.0),
                    },
                });
                commands.spawn((
                    Mesh3d(assets.open_beam_tube.clone()),
                    MeshMaterial3d(vmat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.08).with_scale(Vec3::new(
                        r * 0.42,
                        3.8,
                        r * 0.42,
                    )),
                    AnimatedWuxiaMat {
                        handle: vmat,
                        age: 0.0,
                        lifetime: 1.15,
                        base_cut: 0.22,
                    },
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 1.15,
                        motion: VfxMotion::WhirlSpin {
                            spin_speed: 2.2,
                            start_s: 0.65,
                            end_s: 1.18,
                        },
                    },
                ));
                let rmat = hdr_mat(&mut materials, ev.color_rgb, h, 0.92, true);
                commands.spawn((
                    Mesh3d(assets.ring_razor.clone()),
                    MeshMaterial3d(rmat),
                    NotShadowCaster,
                    Transform::from_translation(ground + Vec3::Y * 0.14)
                        .with_scale(Vec3::splat(0.7)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.92,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.8,
                            end_s: r * 1.12,
                            rise_speed: 0.95,
                        },
                    },
                ));
                spawn_flash(
                    &mut commands,
                    ground + Vec3::Y * 1.8,
                    ev.color_rgb,
                    680_000.0,
                    22.0,
                    0.95,
                );
            }
            SimVfxKind::HoofDustPuff => {
                let dmat = hdr_mat(
                    &mut materials,
                    [0.72, 0.64, 0.52],
                    [0.52, 0.46, 0.36],
                    0.42,
                    false,
                );
                commands.spawn((
                    Mesh3d(assets.ring_thin.clone()),
                    MeshMaterial3d(dmat),
                    NotShadowCaster,
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.32)),
                    ActiveVfx {
                        age: 0.0,
                        lifetime: 0.45,
                        motion: VfxMotion::BurstExpand {
                            start_s: 0.32,
                            end_s: 1.05,
                            rise_speed: 0.35,
                        },
                    },
                ));
            }
        }
    }
}

/// Evaluates the 3D ground-breaching helical surge path of a `丐帮 · 天下无狗` spirit dragon.
#[inline]
fn dragon_surge_pos(
    center: Vec3,
    orbit_angle: f32,
    radial_span: f32,
    arch_height: f32,
    phase: f32,
) -> Vec3 {
    let p = phase.clamp(0.0, 1.0);
    let r =
        1.45 + (radial_span - 1.45) * p.powf(0.66) + (p * std::f32::consts::TAU * 1.5).sin() * 0.65;
    let swirl = orbit_angle + p * 3.85;
    let breach = if p < 0.08 {
        -0.95 + (p / 0.08) * 2.15
    } else {
        let arch = (p * std::f32::consts::PI).sin().powf(0.55);
        let serpentine = (p * std::f32::consts::TAU * 2.0).sin() * 0.85;
        (0.55 + arch_height * arch + serpentine).max(0.32)
    };
    center + Vec3::new(swirl.cos() * r, breach, swirl.sin() * r)
}

fn spawn_flash(
    commands: &mut Commands,
    pos: Vec3,
    rgb: [f32; 3],
    peak: f32,
    range: f32,
    lifetime: f32,
) {
    let scaled_peak = peak * 4.0;
    commands.spawn((
        PointLight {
            color: Color::srgb(rgb[0], rgb[1], rgb[2]),
            intensity: scaled_peak,
            range,
            ..default()
        },
        Transform::from_translation(pos),
        FlashPointLight {
            age: 0.0,
            lifetime,
            peak_intensity: scaled_peak,
        },
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn tick_vfx_and_pools(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    mut assets: ResMut<VfxAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    dt_step: Res<crate::FrameSimDelta>,
    mut vfx_q: Query<(Entity, &mut ActiveVfx, &mut Transform)>,
    mut field_q: Query<
        (&SkillFieldVisual, &mut Transform),
        (Without<ActiveVfx>, Without<DebrisSlot>),
    >,
    mut wuxia_q: Query<&mut AnimatedWuxiaMat>,
    mut flash_q: Query<(Entity, &mut FlashPointLight, &mut PointLight)>,
    mut debris_q: Query<
        (
            &DebrisSlot,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (Without<ActiveVfx>, Without<SkillFieldVisual>),
    >,
) {
    let sim = &sim_res.0;
    let dt = dt_step.seconds;
    if dt > 0.0 {
        for mut am in &mut wuxia_q {
            am.age += dt;
            let u = (am.age / am.lifetime).clamp(0.0, 1.0);
            if let Some(mut mat) = wuxia_mats.get_mut(&am.handle) {
                mat.fx.scroll_params.w = am.age;
                mat.fx.shape_params.x = am.base_cut + u * u * (0.90 - am.base_cut);
            }
        }
        for (ent, mut vfx, mut tf) in &mut vfx_q {
            vfx.age += dt;
            if vfx.age >= vfx.lifetime {
                commands.entity(ent).try_despawn();
                continue;
            }
            let u = (vfx.age / vfx.lifetime).clamp(0.0, 1.0);
            let ease_out = 1.0 - (1.0 - u).powi(3);
            match vfx.motion {
                VfxMotion::BladeSweep {
                    spin_speed,
                    forward_speed,
                    yaw_rad,
                } => {
                    tf.rotation *= Quat::from_rotation_y(spin_speed * dt);
                    tf.translation.x += yaw_rad.cos() * forward_speed * dt * (1.0 - u * 0.55);
                    tf.translation.z -= yaw_rad.sin() * forward_speed * dt * (1.0 - u * 0.55);
                    let fade_s = 1.0 + ease_out * 0.28;
                    let flat = (1.0 - u * 0.65).max(0.15);
                    tf.scale = Vec3::new(
                        tf.scale.x.max(1.0) * (1.0 + dt * 0.45),
                        flat * fade_s,
                        tf.scale.z.max(1.0) * (1.0 + dt * 0.45),
                    );
                }
                VfxMotion::WhirlSpin {
                    spin_speed,
                    start_s,
                    end_s,
                } => {
                    tf.rotation *= Quat::from_rotation_y(spin_speed * dt);
                    let s = start_s + (end_s - start_s) * ease_out;
                    let h = (1.0 - u * 0.65).max(0.2);
                    tf.scale = Vec3::new(s, s * h, s);
                }
                VfxMotion::BurstExpand {
                    start_s,
                    end_s,
                    rise_speed,
                } => {
                    let s = start_s + (end_s - start_s) * ease_out;
                    let shrink = if u > 0.68 {
                        1.0 - (u - 0.68) / 0.32
                    } else {
                        1.0
                    };
                    tf.scale = Vec3::splat(s * shrink.max(0.06));
                    tf.translation.y += rise_speed * dt;
                }
                VfxMotion::ThunderColumn { base_r } => {
                    let thin = (1.0 - u * 0.86).max(0.08);
                    let flicker = if ((vfx.age * 60.0) as i32) % 2 == 0 {
                        1.15
                    } else {
                        0.85
                    };
                    tf.scale = Vec3::new(thin * flicker, 1.0, thin * flicker);
                    tf.rotation = Quat::from_rotation_y(vfx.age * 9.5 + base_r);
                }
                VfxMotion::FrostErupt { final_scale } => {
                    let pop = (u / 0.22).min(1.0);
                    let melt = if u > 0.72 {
                        1.0 - (u - 0.72) / 0.28
                    } else {
                        1.0
                    };
                    tf.scale =
                        Vec3::new(final_scale, final_scale * pop * melt.max(0.05), final_scale);
                }
                VfxMotion::PierceBeam => {
                    let thin = (1.0 - u * 0.82).max(0.08);
                    tf.scale = Vec3::new(1.0 + ease_out * 0.38, thin, thin);
                }
                VfxMotion::FadeGhost => {
                    let s = (1.0 - u * 0.72).max(0.12);
                    tf.scale = Vec3::new(s, 1.0 + u * 0.14, s);
                }
                VfxMotion::DragonSurge {
                    center,
                    orbit_angle,
                    seg_idx,
                    radial_span,
                    arch_height,
                    base_scale,
                    start_delay,
                } => {
                    let lag = start_delay + f32::from(seg_idx) * 0.025;
                    let phase = (vfx.age - lag) / (vfx.lifetime * 0.74);
                    if phase <= 0.0 || phase >= 1.02 {
                        tf.scale = Vec3::splat(0.001);
                    } else {
                        let p_now =
                            dragon_surge_pos(center, orbit_angle, radial_span, arch_height, phase);
                        let p_next = dragon_surge_pos(
                            center,
                            orbit_angle,
                            radial_span,
                            arch_height,
                            (phase + 0.024).min(1.0),
                        );
                        let fade_in = (phase / 0.06).min(1.0);
                        let fade_out = if phase > 0.82 {
                            (1.0 - (phase - 0.82) / 0.20).max(0.02)
                        } else {
                            1.0
                        };
                        let pulse = 1.0 + (phase * 18.0 - f32::from(seg_idx) * 0.42).sin() * 0.07;
                        tf.translation = p_now;
                        if p_now.distance_squared(p_next) > 1e-5 {
                            tf.look_at(p_next, Vec3::Y);
                        }
                        tf.scale = Vec3::splat(base_scale * fade_in * fade_out * pulse);
                    }
                }
                VfxMotion::MythicAscend { base_pos, yaw_rad } => {
                    let rise = (u / 0.24).min(1.0);
                    let smooth_rise = 1.0 - (1.0 - rise) * (1.0 - rise);
                    let fade_out = if u > 0.76 {
                        (1.0 - (u - 0.76) / 0.24).max(0.02)
                    } else {
                        1.0
                    };
                    let bob = (u * 10.5).sin() * 0.24;
                    tf.translation = base_pos + Vec3::Y * (1.65 + smooth_rise * 2.55 + bob);
                    tf.rotation = Quat::from_rotation_y(yaw_rad + (u * 2.2).sin() * 0.14);
                    tf.scale = Vec3::splat((0.68 + smooth_rise * 0.62) * fade_out);
                }
                VfxMotion::BazookaHold => {
                    let punch = (u / 0.12).min(1.0);
                    let decay = if u > 0.58 {
                        (1.0 - (u - 0.58) / 0.42).max(0.02)
                    } else {
                        1.0
                    };
                    let radial = (0.72 + punch * 0.48) * decay;
                    tf.scale = Vec3::new(0.42 + punch * 0.58, radial, radial);
                }
            }
        }
        for (ent, mut fl, mut light) in &mut flash_q {
            fl.age += dt;
            if fl.age >= fl.lifetime {
                commands.entity(ent).try_despawn();
            } else {
                let u = 1.0 - (fl.age / fl.lifetime);
                light.intensity = fl.peak_intensity * u * u;
            }
        }
    }

    // Sync bounded debris pool
    for (slot, mut tf, mut vis, mut mat_h) in &mut debris_q {
        let Some(d) = sim.debris.get(slot.idx) else {
            continue;
        };
        if !d.active {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let s = f32::from(d.scale_mm) * 0.001;
        tf.translation = Vec3::new(m(d.x_mm), m(d.y_mm), m(d.z_mm));
        tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            f32::from(d.yaw_u16) * 0.0001,
            f32::from(d.pitch_u16) * 0.0001,
            0.0,
        );
        tf.scale = if d.is_ember {
            Vec3::splat(s * 0.9)
        } else if d.material == PropMaterial::Bamboo || d.material == PropMaterial::LacquerWood {
            Vec3::new(s * 1.9, s * 0.36, s * 0.48)
        } else {
            Vec3::new(s, s * 0.45, s * 0.88)
        };
        let desired = if d.is_ember {
            &assets.ember_mat
        } else {
            &assets.debris_mats[(d.material as usize).min(8)]
        };
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }

    // Sync persistent aftermath floor decals
    let live_ids: Vec<u32> = sim.decals.iter().map(|d| d.id).collect();
    assets.spawned_decals.retain(|id, ent| {
        if live_ids.contains(id) {
            true
        } else {
            commands.entity(*ent).try_despawn();
            false
        }
    });
    for (order, dec) in sim.decals.iter().enumerate() {
        if assets.spawned_decals.contains_key(&dec.id) {
            continue;
        }
        let Some(mat) = assets.decal_mats.get(&(dec.kind as u8)) else {
            continue;
        };
        let r = m(dec.radius_mm);
        let y = m(dec.y_mm) + (order as f32 % 16.0) * 0.0012;
        let ent = commands
            .spawn((
                Mesh3d(assets.decal_quad.clone()),
                MeshMaterial3d(mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(m(dec.x_mm), y, m(dec.z_mm))
                    .with_rotation(sim_yaw_quat(dec.yaw_u16))
                    .with_scale(Vec3::new(r, 1.0, r)),
            ))
            .id();
        assets.spawned_decals.insert(dec.id, ent);
    }

    // Sync independent lingering `SimSkillField` formations (`dc` fields + `绝学` domains)
    let live_fields: Vec<u32> = sim.skill_fields.iter().map(|f| f.id).collect();
    assets.spawned_fields.retain(|id, ent| {
        if live_fields.contains(id) {
            true
        } else {
            commands.entity(*ent).try_despawn();
            false
        }
    });
    let t_sec = sim.tick as f32 / 60.0;
    for f in &sim.skill_fields {
        if let Some(&ent) = assets.spawned_fields.get(&f.id) {
            if let Ok((vis, mut tf)) = field_q.get_mut(ent) {
                let life =
                    (f32::from(f.age_ticks) / f32::from(f.duration_ticks.max(1))).clamp(0.0, 1.0);
                let fade = if life > 0.80 {
                    (1.0 - (life - 0.80) / 0.20).max(0.08)
                } else {
                    (life / 0.08).min(1.0)
                };
                let spin = match vis.kind {
                    SkillFieldKind::SwordRainUlt => 1.85,
                    SkillFieldKind::MagmaDomainUlt => -0.95,
                    SkillFieldKind::StormJudgementUlt => 2.40,
                    SkillFieldKind::FrostStorm => 1.55,
                    SkillFieldKind::FlameCaldera => -0.80,
                    SkillFieldKind::ThunderArray => 1.90,
                    SkillFieldKind::DragonGroundRoar => 1.45,
                    SkillFieldKind::StarChartDomain => 0.42,
                    SkillFieldKind::FrostLotusField => 0.85,
                    SkillFieldKind::PeachBlossomCyclone => 2.65,
                    SkillFieldKind::AzureDragonVortex => 3.10,
                };
                let bob = match vis.kind {
                    SkillFieldKind::SwordRainUlt | SkillFieldKind::StarChartDomain => {
                        ((t_sec * 9.0).sin().abs()) * -0.45
                    }
                    _ => 0.0,
                };
                tf.translation.y = vis.base_y + bob.max(-0.02);
                tf.rotation = Quat::from_rotation_y(t_sec * spin);
                // Keep uniform scale on the field root so tilted vertical spirit blades never shear!
                let _ = vis.radius;
                tf.scale = Vec3::splat(fade);
            }
            continue;
        }
        let r = m(f.radius_mm).max(1.2);
        let field_base_y = if sim.active_tomb.active_inside {
            m(jianghu_world::TOMB_FLOOR_Y_MM) + 0.09
        } else {
            m(sim
                .scene
                .terrain_height_at(f.x_mm, f.z_mm, sim.player.elevation_mm + 1_500)
                .0)
                + 0.09
        };
        let root_ent = commands
            .spawn((
                SkillFieldVisual {
                    kind: f.kind,
                    radius: r,
                    base_y: field_base_y,
                },
                Transform::from_xyz(m(f.x_mm), field_base_y, m(f.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| match f.kind {
                SkillFieldKind::FlameCaldera => {
                    let rim = hdr_mat(
                        &mut materials,
                        [0.98, 0.40, 0.10],
                        [3.0, 0.98, 0.14],
                        0.78,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..6 {
                        let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                        let rad = r * if k % 2 == 0 { 0.78 } else { 0.42 };
                        let sc = if k % 2 == 0 { 1.18 } else { 0.92 };
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.flame_plume_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.02, a.sin() * rad)
                                .with_rotation(Quat::from_rotation_y(a + 0.5))
                                .with_scale(Vec3::new(sc * 0.88, sc * 1.15, sc * 0.88)),
                        ));
                    }
                }
                SkillFieldKind::FrostStorm => {
                    let rim = hdr_mat(
                        &mut materials,
                        [0.28, 0.78, 0.98],
                        [0.65, 2.05, 3.15],
                        0.78,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..6 {
                        let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                        let rad = r * 0.74;
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.frost_shard_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.02, a.sin() * rad)
                                .with_rotation(
                                    Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.18),
                                )
                                .with_scale(Vec3::new(0.76, 1.38, 0.76)),
                        ));
                    }
                }
                SkillFieldKind::ThunderArray => {
                    let rim = hdr_mat(
                        &mut materials,
                        [0.64, 0.48, 1.0],
                        [2.1, 1.4, 4.2],
                        0.82,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..4 {
                        let a = (k as f32 / 4.0) * std::f32::consts::TAU;
                        let rad = r * 0.78;
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(rim.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 1.25, a.sin() * rad)
                                .with_scale(Vec3::new(0.09, 2.45, 0.09)),
                        ));
                    }
                }
                SkillFieldKind::SwordRainUlt => {
                    // Monumental `万剑归宗` vertical razor-sharp celadon-steel & gilded spirit sword rain
                    let rim_gold = hdr_mat(
                        &mut materials,
                        [0.96, 0.80, 0.36],
                        [2.75, 1.94, 0.40],
                        0.88,
                        true,
                    );
                    let rim_jade = hdr_mat(
                        &mut materials,
                        [0.12, 0.76, 0.60],
                        [0.24, 1.95, 1.48],
                        0.86,
                        false,
                    );
                    let blade_steel = hdr_mat(
                        &mut materials,
                        [0.80, 0.96, 0.92],
                        [0.75, 2.15, 1.85],
                        0.96,
                        false,
                    );
                    let blade_ink = hdr_mat(
                        &mut materials,
                        [0.04, 0.24, 0.22],
                        [0.04, 0.55, 0.46],
                        0.90,
                        false,
                    );
                    let guard_gold = hdr_mat(
                        &mut materials,
                        [0.96, 0.78, 0.30],
                        [2.1, 1.48, 0.30],
                        0.98,
                        false,
                    );
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_jade_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(
                            r * 1.06,
                            1.0,
                            r * 1.06,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_gold_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.04, 0.0)
                            .with_rotation(Quat::from_rotation_y(0.39))
                            .with_scale(Vec3::new(r * 0.70, 1.0, r * 0.70)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim_gold.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim_jade),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(
                            r * 0.64,
                            1.0,
                            r * 0.64,
                        )),
                    ));
                    // 18 sculpted 4-faceted ridged diamond `jian` celestial spirit blades plunging straight down
                    for k in 0..18 {
                        let ring_idx = k % 3;
                        let rad = r * match ring_idx {
                            0 => 0.84,
                            1 => 0.52,
                            _ => 0.24,
                        };
                        let a = (k as f32 / 18.0) * std::f32::consts::TAU + ring_idx as f32 * 0.42;
                        let height_y = 2.05 + ((k * 37) % 10) as f32 * 0.38;
                        let blade_len = if ring_idx == 2 { 3.55 } else { 2.70 };
                        let sx = a.cos() * rad;
                        let sz = a.sin() * rad;
                        p.spawn((
                            Transform::from_xyz(sx, height_y, sz)
                                .with_rotation(Quat::from_rotation_y(-a)),
                            Visibility::Visible,
                        ))
                        .with_children(|sw| {
                            sw.spawn((
                                Mesh3d(assets.jian_blade.clone()),
                                MeshMaterial3d(blade_ink.clone()),
                                NotShadowCaster,
                                Transform::from_scale(Vec3::new(1.55, blade_len * 1.03, 1.25)),
                            ));
                            sw.spawn((
                                Mesh3d(assets.jian_blade.clone()),
                                MeshMaterial3d(blade_steel.clone()),
                                NotShadowCaster,
                                Transform::from_scale(Vec3::new(1.05, blade_len, 1.48)),
                            ));
                            sw.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(guard_gold.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, blade_len * 0.50, 0.0)
                                    .with_scale(Vec3::new(0.58, 0.11, 0.13)),
                            ));
                            sw.spawn((
                                Mesh3d(assets.cyl.clone()),
                                MeshMaterial3d(blade_ink.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, blade_len * 0.50 + 0.34, 0.0)
                                    .with_scale(Vec3::new(0.052, 0.56, 0.052)),
                            ));
                        });
                    }
                    // Towering central sculpted sovereign imperial-gold *jian* greatsword
                    p.spawn((Transform::from_xyz(0.0, 3.85, 0.0), Visibility::Visible))
                        .with_children(|king| {
                            king.spawn((
                                Mesh3d(assets.jian_blade.clone()),
                                MeshMaterial3d(blade_ink),
                                NotShadowCaster,
                                Transform::from_scale(Vec3::new(3.2, 5.7, 2.2)),
                            ));
                            king.spawn((
                                Mesh3d(assets.jian_blade.clone()),
                                MeshMaterial3d(guard_gold.clone()),
                                NotShadowCaster,
                                Transform::from_scale(Vec3::new(2.15, 5.55, 2.75)),
                            ));
                            king.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(guard_gold),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 2.75, 0.0)
                                    .with_scale(Vec3::new(1.42, 0.22, 0.24)),
                            ));
                        });
                }
                SkillFieldKind::MagmaDomainUlt => {
                    let rim_gold = hdr_mat(
                        &mut materials,
                        [1.0, 0.74, 0.22],
                        [3.4, 1.75, 0.24],
                        0.88,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(rim_gold),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.molten_crack_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(
                            r * 1.06,
                            1.0,
                            r * 1.06,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_fire_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.045, 0.0).with_scale(Vec3::new(
                            r * 0.94,
                            1.0,
                            r * 0.94,
                        )),
                    ));
                    for k in 0..10 {
                        let a = (k as f32 / 10.0) * std::f32::consts::TAU;
                        let rad = r * if k % 2 == 0 { 0.80 } else { 0.44 };
                        let h = if k % 2 == 0 { 2.85 } else { 2.15 };
                        p.spawn((
                            Mesh3d(assets.crossed_card.clone()),
                            MeshMaterial3d(assets.flame_plume_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.02, a.sin() * rad)
                                .with_rotation(Quat::from_rotation_y(a))
                                .with_scale(Vec3::new(h * 0.68, h, h * 0.68)),
                        ));
                    }
                }
                SkillFieldKind::StormJudgementUlt => {
                    let violet = hdr_mat(
                        &mut materials,
                        [0.58, 0.42, 1.0],
                        [2.4, 1.5, 5.0],
                        0.86,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(violet.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..6 {
                        let a = (k as f32 / 6.0) * std::f32::consts::TAU;
                        let rad = r * 0.72;
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(violet.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.05, a.sin() * rad)
                                .with_scale(Vec3::new(0.24, 6.8, 0.24)),
                        ));
                    }
                }
                SkillFieldKind::DragonGroundRoar => {
                    // Lingering `丐帮 · 天下无狗` fractured emerald-gold Bagua dragon aura vortex
                    let jade_rim = hdr_mat(
                        &mut materials,
                        [0.18, 0.96, 0.66],
                        [0.42, 3.25, 2.05],
                        0.90,
                        true,
                    );
                    let gold_rim = hdr_mat(
                        &mut materials,
                        [1.0, 0.84, 0.30],
                        [3.20, 2.25, 0.42],
                        0.88,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_jade_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(
                            r * 1.04,
                            1.0,
                            r * 1.04,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_gold_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.045, 0.0)
                            .with_rotation(Quat::from_rotation_y(0.52))
                            .with_scale(Vec3::new(r * 0.72, 1.0, r * 0.72)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(jade_rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(gold_rim.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::new(
                            r * 0.62,
                            1.0,
                            r * 0.62,
                        )),
                    ));
                    for k in 0..8 {
                        let a = (k as f32 / 8.0) * std::f32::consts::TAU;
                        let rad = r * 0.80;
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(if k % 2 == 0 {
                                jade_rim.clone()
                            } else {
                                gold_rim.clone()
                            }),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * rad, 0.05, a.sin() * rad)
                                .with_scale(Vec3::new(0.18, 3.2, 0.18)),
                        ));
                    }
                }
                SkillFieldKind::StarChartDomain => {
                    // M21 `武当星宿 · 北斗神兽天象阵`: Authentic 7-star Big Dipper (`北斗七星`) Astrology
                    // Constellation Chart + Radiant Star Beams + 14 Falling Starlight Celestial Swords!
                    let star_gold = hdr_mat(
                        &mut materials,
                        [1.0, 0.88, 0.36],
                        [4.8, 3.4, 0.72],
                        0.96,
                        true,
                    );
                    let star_azure = hdr_mat(
                        &mut materials,
                        [0.36, 0.72, 1.0],
                        [1.4, 3.2, 5.8],
                        0.88,
                        true,
                    );
                    let star_blade = hdr_mat(
                        &mut materials,
                        [0.72, 0.90, 1.0],
                        [1.6, 3.4, 5.6],
                        0.95,
                        false,
                    );
                    // Outer zodiac rings + subtle Bagua star compass
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_gold_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(
                            r * 0.96,
                            1.0,
                            r * 0.96,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(star_azure.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(star_gold.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::new(
                            r * 0.72,
                            1.0,
                            r * 0.72,
                        )),
                    ));
                    // 7 luminous Big Dipper (`北斗七星`) stars + connecting golden starlight beams!
                    let dipper: [(f32, f32); 7] = [
                        (-0.68, -0.22), // 天枢 Dubhe
                        (-0.46, 0.24),  // 天璇 Merak
                        (-0.08, 0.22),  // 天玑 Phecda
                        (-0.14, -0.14), // 天权 Megrez
                        (0.22, -0.22),  // 玉衡 Alioth
                        (0.50, -0.10),  // 开阳 Mizar
                        (0.74, 0.18),   // 摇光 Alkaid
                    ];
                    let pts: Vec<Vec3> = dipper
                        .iter()
                        .map(|&(ux, uz)| Vec3::new(ux * r, 0.14, uz * r))
                        .collect();
                    for &sp in &pts {
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(star_gold.clone()),
                            NotShadowCaster,
                            Transform::from_translation(sp).with_scale(Vec3::splat(0.32)),
                        ));
                        p.spawn((
                            Mesh3d(assets.open_beam_tube.clone()),
                            MeshMaterial3d(star_azure.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(sp.x, 0.06, sp.z)
                                .with_scale(Vec3::new(0.14, 4.4, 0.14)),
                        ));
                    }
                    // Connect sequential Big Dipper stars (plus bowl closing edge 0..3)
                    let edges: [(usize, usize); 7] =
                        [(0, 1), (1, 2), (2, 3), (3, 0), (3, 4), (4, 5), (5, 6)];
                    for &(ia, ib) in &edges {
                        let a = pts[ia];
                        let b = pts[ib];
                        let d = b - a;
                        let len = d.length().max(0.01);
                        p.spawn((
                            Mesh3d(assets.cyl.clone()),
                            MeshMaterial3d(star_gold.clone()),
                            NotShadowCaster,
                            Transform::from_translation(a.midpoint(b))
                                .with_rotation(Quat::from_rotation_arc(Vec3::Y, d / len))
                                .with_scale(Vec3::new(0.075, len, 0.075)),
                        ));
                    }
                    // 14 Sky-Falling Starlight Celestial `jian` Swords plunging down across the chart!
                    for k in 0..14 {
                        let a = (k as f32 / 14.0) * std::f32::consts::TAU + 0.25;
                        let rad = r * if k % 2 == 0 { 0.82 } else { 0.44 };
                        let hy = 2.4 + ((k * 31) % 7) as f32 * 0.55;
                        p.spawn((
                            Transform::from_xyz(a.cos() * rad, hy, a.sin() * rad)
                                .with_rotation(Quat::from_rotation_y(-a)),
                            Visibility::Visible,
                        ))
                        .with_children(|sw| {
                            sw.spawn((
                                Mesh3d(assets.jian_blade.clone()),
                                MeshMaterial3d(star_blade.clone()),
                                NotShadowCaster,
                                Transform::from_scale(Vec3::new(1.18, 3.15, 1.42)),
                            ));
                            sw.spawn((
                                Mesh3d(assets.cube.clone()),
                                MeshMaterial3d(star_gold.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 1.56, 0.0)
                                    .with_scale(Vec3::new(0.62, 0.11, 0.14)),
                            ));
                        });
                    }
                }
                SkillFieldKind::FrostLotusField => {
                    let ice_rim = hdr_mat(
                        &mut materials,
                        [0.56, 0.92, 1.0],
                        [2.2, 4.8, 7.2],
                        0.88,
                        true,
                    );
                    let ice_petal = hdr_mat(
                        &mut materials,
                        [0.64, 0.94, 1.0],
                        [1.6, 3.8, 6.0],
                        0.78,
                        false,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(ice_rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    for k in 0..8 {
                        let a = k as f32 * (std::f32::consts::TAU / 8.0);
                        p.spawn((
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(ice_petal.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(a.cos() * (r * 0.64), 0.72, a.sin() * (r * 0.64))
                                .with_rotation(
                                    Quat::from_rotation_y(-a + std::f32::consts::FRAC_PI_2)
                                        * Quat::from_rotation_x(0.55),
                                )
                                .with_scale(Vec3::new(0.42, 1.85, 0.22)),
                        ));
                    }
                }
                SkillFieldKind::PeachBlossomCyclone => {
                    let pink_rim = hdr_mat(
                        &mut materials,
                        [1.0, 0.56, 0.72],
                        [5.4, 2.2, 3.8],
                        0.88,
                        true,
                    );
                    let gold_rim = hdr_mat(
                        &mut materials,
                        [1.0, 0.86, 0.48],
                        [5.2, 3.8, 1.6],
                        0.86,
                        true,
                    );
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(pink_rim.clone()),
                        NotShadowCaster,
                        Transform::from_scale(Vec3::new(r, 1.0, r)),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(gold_rim),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(
                            r * 0.68,
                            1.0,
                            r * 0.68,
                        )),
                    ));
                }
                SkillFieldKind::AzureDragonVortex => {
                    // M34 root-cause fix: replace flat arcade horizontal rings with a grounded Bagua
                    // sigil + translucent helical ascending qi vortex funnel + subtle rim aura!
                    let az_rim = hdr_mat(
                        &mut materials,
                        [0.24, 0.82, 0.90],
                        [0.95, 2.45, 2.85],
                        0.62,
                        true,
                    );
                    let swirl_mat = wuxia_mats.add(WuxiaVfxMaterial {
                        fx: WuxiaVfxParams {
                            core_hdr: Vec4::new(0.28, 1.65, 2.15, 0.54),
                            rim_color: Vec4::new(0.06, 0.22, 0.28, 0.22),
                            scroll_params: Vec4::new(3.8, 2.6, 4.8, t_sec),
                            shape_params: Vec4::new(0.30, 6.0, 0.24, 0.0),
                        },
                    });
                    p.spawn((
                        Mesh3d(assets.decal_quad.clone()),
                        MeshMaterial3d(assets.bagua_jade_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(
                            r * 0.96,
                            1.0,
                            r * 0.96,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.ring_razor.clone()),
                        MeshMaterial3d(az_rim),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(
                            r * 0.92,
                            1.0,
                            r * 0.92,
                        )),
                    ));
                    p.spawn((
                        Mesh3d(assets.open_beam_tube.clone()),
                        MeshMaterial3d(swirl_mat),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(
                            r * 0.42,
                            4.6,
                            r * 0.42,
                        )),
                    ));
                }
            })
            .id();
        assets.spawned_fields.insert(f.id, root_ent);
    }
}

/// Synchronizes pre-allocated ground WESL warning zones with `SimWorld::boss_telegraphs`.
pub fn sync_boss_telegraphs(
    sim_res: Res<crate::SimRes>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    mut slot_q: Query<(&BossTelegraphSlot, &mut Transform, &mut Visibility)>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    for (slot, mut tf, mut vis) in &mut slot_q {
        let Some(tg) = sim.boss_telegraphs.get(slot.idx) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let r = m(tg.radius_mm).max(0.8);
        let prog = (f32::from(tg.age_ticks) / f32::from(tg.windup_ticks.max(1))).clamp(0.0, 1.0);
        let ground_y = if sim.active_tomb.active_inside {
            m(jianghu_world::TOMB_FLOOR_Y_MM)
        } else {
            m(sim.scene.terrain_height_at(tg.x_mm, tg.z_mm, 50_000).0)
        };
        *vis = Visibility::Visible;
        tf.translation = Vec3::new(m(tg.x_mm), ground_y + 0.11, m(tg.z_mm));
        tf.rotation = sim_yaw_quat(tg.yaw_u16);
        tf.scale = Vec3::new(r, 1.0, r);
        if let Some(mut mat) = wuxia_mats.get_mut(&slot.mat) {
            let (mode, half_arc_rad) = match tg.shape {
                BossTelegraphShape::Circle => (3.0f32, std::f32::consts::PI),
                BossTelegraphShape::Cone { half_arc_u16 } => (
                    4.0,
                    (f32::from(half_arc_u16) / 65_536.0) * std::f32::consts::TAU,
                ),
            };
            let (core, rim) = if tg.caster_idx == jianghu_sim::MOUNTAIN_BOSS_CASTER_BASE + 1
                || tg.caster_idx == jianghu_sim::MOUNTAIN_BOSS_CASTER_BASE + 2
            {
                // M57/M59 Emei Golden-Summit & Shaolin Vajra Buddhist Solar Lotus Telegraphs!
                if tg.caster_idx == jianghu_sim::MOUNTAIN_BOSS_CASTER_BASE + 2 {
                    (
                        Vec4::new(3.90, 1.65, 0.18, 0.96),
                        Vec4::new(0.62, 0.22, 0.03, 0.18),
                    )
                } else if tg.enraged {
                    (
                        Vec4::new(3.85, 2.25, 0.32, 0.96),
                        Vec4::new(0.56, 0.28, 0.04, 0.18),
                    )
                } else {
                    (
                        Vec4::new(3.25, 2.10, 0.42, 0.92),
                        Vec4::new(0.42, 0.24, 0.05, 0.16),
                    )
                }
            } else if tg.is_palace {
                if tg.enraged {
                    (
                        Vec4::new(2.75, 0.36, 1.55, 0.94),
                        Vec4::new(0.28, 0.04, 0.22, 0.14),
                    )
                } else {
                    (
                        Vec4::new(0.26, 2.35, 1.92, 0.92),
                        Vec4::new(0.03, 0.24, 0.22, 0.14),
                    )
                }
            } else if tg.enraged {
                (
                    Vec4::new(3.65, 0.22, 0.08, 0.97),
                    Vec4::new(0.58, 0.02, 0.01, 0.14),
                )
            } else {
                (
                    Vec4::new(3.35, 0.14, 0.09, 0.95),
                    Vec4::new(0.54, 0.02, 0.02, 0.14),
                )
            };
            mat.fx.core_hdr = core;
            mat.fx.rim_color = rim;
            mat.fx.scroll_params.w = t;
            mat.fx.shape_params = Vec4::new(prog, mode, 0.05, half_arc_rad);
        }
    }
}

/// Continuously sweeps a silky UV-scrolling calligraphic ink-and-element wake ribbon behind the
/// hero's bone-socketed `forearm_r` Qi *jian* during attacks, dashes, and `绝学` ultimates.
#[allow(clippy::too_many_arguments)]
pub fn sync_hero_sword_trail(
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    mut trail: ResMut<HeroSwordTrailState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    hilt_q: Query<&GlobalTransform, (With<HeroBladeHilt>, Without<HeroBladeTip>)>,
    tip_q: Query<&GlobalTransform, (With<HeroBladeTip>, Without<HeroBladeHilt>)>,
    mut vis_q: Query<&mut Visibility, With<HeroSwordTrailVisual>>,
) {
    let Ok(mut vis) = vis_q.single_mut() else {
        return;
    };
    let (Ok(hilt_gt), Ok(tip_gt)) = (hilt_q.single(), tip_q.single()) else {
        *vis = Visibility::Hidden;
        return;
    };
    let sim = &sim_res.0;
    let p = &sim.player;
    let dt = dt_step.seconds;
    let hilt = hilt_gt.translation();
    let tip = tip_gt.translation();
    if hilt.length_squared() < 0.01 && tip.length_squared() < 0.01 {
        *vis = Visibility::Hidden;
        return;
    }
    let active_swing = p.action_ticks > 0 || p.dash_ticks > 0 || p.ultimate_iframe_ticks > 0;

    if dt > 0.0 {
        for s in &mut trail.samples {
            s.2 += dt;
        }
        trail.samples.retain(|s| s.2 < 0.28);
        if let Some(last) = trail.samples.last()
            && last.1.distance_squared(tip) > 25.0
        {
            trail.samples.clear();
        }
        if active_swing {
            let push_new = trail
                .samples
                .last()
                .is_none_or(|last| last.1.distance_squared(tip) > 0.012);
            if push_new {
                if trail.samples.len() >= SWORD_TRAIL_SAMPLES {
                    trail.samples.remove(0);
                }
                trail.samples.push((hilt, tip, 0.0));
            }
        }
    }

    if trail.samples.len() < 2 {
        *vis = Visibility::Hidden;
        return;
    }
    *vis = Visibility::Visible;
    let n = trail.samples.len();
    if let Some(mut mesh) = meshes.get_mut(&trail.mesh) {
        let mut pos_buf = Vec::with_capacity(SWORD_TRAIL_SAMPLES * 2);
        let mut uv_buf = Vec::with_capacity(SWORD_TRAIL_SAMPLES * 2);
        for i in 0..SWORD_TRAIL_SAMPLES {
            let src = i.min(n - 1);
            let (h_p, t_p, age) = trail.samples[src];
            let u = i as f32 / (n.saturating_sub(1).max(1)) as f32;
            let taper = (1.0 - age / 0.28).clamp(0.0, 1.0);
            let mid = h_p.lerp(t_p, 0.52);
            let h_out = mid.lerp(h_p, 0.35 + 0.65 * taper);
            let t_out = mid.lerp(t_p, 0.45 + 0.55 * taper);
            pos_buf.push(h_out.to_array());
            pos_buf.push(t_out.to_array());
            uv_buf.push([u.clamp(0.0, 1.0), 0.0]);
            uv_buf.push([u.clamp(0.0, 1.0), 1.0]);
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos_buf);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv_buf);
    }
    if let Some(mut mat) = wuxia_mats.get_mut(&trail.mat) {
        let h = sim.deck.active_skill().hdr_rgb;
        mat.fx.core_hdr = Vec4::new(h[0] * 0.92, h[1] * 0.92, h[2] * 0.92, 0.88);
        mat.fx.scroll_params.w = sim.tick as f32 / 60.0;
    }
}

/// M21 `丐帮 · 飞龙在天`: smoothly revolves twin 16-segment 3D golden-crimson Chinese dragon
/// illusion sentries around the hero whenever `sim.player.feilong_sentry_ticks > 0`!
pub fn sync_feilong_orbit_sentries(
    sim_res: Res<crate::SimRes>,
    mut q: Query<(&FeilongOrbitSentry, &mut Transform, &mut Visibility)>,
) {
    let sim = &sim_res.0;
    let rem = sim.player.feilong_sentry_ticks;
    if rem == 0 {
        for (_, _, mut vis) in &mut q {
            *vis = Visibility::Hidden;
        }
        return;
    }
    let t = sim.tick as f32 / 60.0;
    let fade = if rem < 36 {
        (f32::from(rem) / 36.0).clamp(0.05, 1.0)
    } else {
        1.0
    };
    let center = Vec3::new(
        m(sim.player.x_mm),
        m(sim.player.elevation_mm) + 1.48,
        m(sim.player.z_mm),
    );
    let orbit_r = 2.95f32;
    let omega = 3.25f32;
    for (seg, mut tf, mut vis) in &mut q {
        *vis = Visibility::Visible;
        let phase_off = f32::from(seg.dragon_idx) * std::f32::consts::PI;
        let lag = f32::from(seg.seg_idx) * 0.19;
        let a = t * omega + phase_off - lag;
        let a_next = a + 0.16;
        let y_wave = (t * 6.2 + phase_off - f32::from(seg.seg_idx) * 0.42).sin() * 0.56;
        let y_next = (t * 6.2 + phase_off - (f32::from(seg.seg_idx) - 0.8) * 0.42).sin() * 0.56;
        let r_mod = orbit_r + (t * 4.4 - f32::from(seg.seg_idx) * 0.30).cos() * 0.24;
        let p_now = center + Vec3::new(a.cos() * r_mod, y_wave, a.sin() * r_mod);
        let p_next = center + Vec3::new(a_next.cos() * r_mod, y_next, a_next.sin() * r_mod);
        tf.translation = p_now;
        if p_now.distance_squared(p_next) > 1e-5 {
            tf.look_at(p_next, Vec3::Y);
        }
        tf.scale = Vec3::splat(seg.base_scale * fade);
    }
}

/// M33 — Synchronizes interactive physical `SubstancePool`s with custom WESL Mode-5 volumetric
/// liquid/oil/ice/fire/lightning surfaces and Mode-6 rising flame/mist/steam plumes.
pub fn sync_substance_pools(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    mut assets: ResMut<VfxAssets>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let active_ids: Vec<(u32, SubstancePoolKind)> =
        sim.substance_pools.iter().map(|p| (p.id, p.kind)).collect();
    // Despawn expired or state-transformed pools (e.g. LampOil -> FireSea, Water -> IceSheet)
    assets.spawned_pools.retain(|&id, (ent, kind, _, _)| {
        let keep = active_ids.iter().any(|&(aid, ak)| aid == id && ak == *kind);
        if !keep {
            commands.entity(*ent).despawn();
        }
        keep
    });

    for pool in &sim.substance_pools {
        let life =
            (f32::from(pool.age_ticks) / f32::from(pool.duration_ticks.max(1))).clamp(0.0, 1.0);
        let fade_cut = if life > 0.80 {
            ((life - 0.80) / 0.20).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if let Some((_, _, surf_h, plume_h)) = assets.spawned_pools.get(&pool.id) {
            if let Some(mut mat) = wuxia_mats.get_mut(surf_h) {
                mat.fx.scroll_params.w = t;
                mat.fx.shape_params.x = fade_cut;
            }
            if let Some(ph) = plume_h
                && let Some(mut mat) = wuxia_mats.get_mut(ph)
            {
                mat.fx.scroll_params.w = t;
                mat.fx.shape_params.x = (0.28 + fade_cut * 0.60).clamp(0.0, 0.94);
            }
            continue;
        }
        let (core, rim, scroll, plume_opt) = match pool.kind {
            SubstancePoolKind::Water => (
                Vec4::new(0.18, 0.56, 0.72, 0.58),
                Vec4::new(0.04, 0.14, 0.24, 0.14),
                Vec4::new(0.55, 0.48, 5.4, t),
                None,
            ),
            SubstancePoolKind::Alcohol => (
                Vec4::new(0.46, 0.28, 0.10, 0.54),
                Vec4::new(0.16, 0.08, 0.03, 0.14),
                Vec4::new(0.40, 0.35, 4.6, t),
                None,
            ),
            SubstancePoolKind::LampOil => (
                // Physically dark viscous tung-oil sheen with subtle bronze iridescence (zero opaque white!)
                Vec4::new(0.12, 0.08, 0.04, 0.74),
                Vec4::new(0.03, 0.02, 0.015, 0.18),
                Vec4::new(0.22, 0.18, 4.2, t),
                None,
            ),
            SubstancePoolKind::IceSheet => (
                // Translucent frosted ice glaze revealing paved stone beneath + icy crystalline rim
                Vec4::new(0.52, 1.12, 1.55, 0.62),
                Vec4::new(0.16, 0.36, 0.54, 0.16),
                Vec4::new(0.14, 0.12, 7.2, t),
                Some((
                    Vec4::new(0.42, 0.95, 1.42, 0.32),
                    Vec4::new(0.12, 0.32, 0.50, 0.20),
                    1.35,
                )),
            ),
            SubstancePoolKind::FireSea => (
                // Dark charred scorch bed with glowing ember veins + lively curling flame tongues
                Vec4::new(2.15, 0.62, 0.10, 0.72),
                Vec4::new(0.12, 0.04, 0.02, 0.20),
                Vec4::new(1.65, 1.30, 5.8, t),
                Some((
                    Vec4::new(2.65, 0.88, 0.12, 0.72),
                    Vec4::new(0.42, 0.08, 0.02, 0.24),
                    2.65,
                )),
            ),
            SubstancePoolKind::ElectrifiedWater => (
                Vec4::new(0.52, 0.98, 2.35, 0.68),
                Vec4::new(0.08, 0.16, 0.42, 0.18),
                Vec4::new(2.6, -2.1, 6.8, t),
                Some((
                    Vec4::new(0.75, 1.25, 2.85, 0.52),
                    Vec4::new(0.16, 0.26, 0.68, 0.22),
                    2.25,
                )),
            ),
            SubstancePoolKind::HerbalMist => (
                Vec4::new(0.22, 0.86, 0.44, 0.50),
                Vec4::new(0.06, 0.26, 0.14, 0.16),
                Vec4::new(0.52, 0.42, 4.2, t),
                Some((
                    Vec4::new(0.26, 0.96, 0.50, 0.42),
                    Vec4::new(0.08, 0.28, 0.16, 0.20),
                    2.10,
                )),
            ),
            SubstancePoolKind::CharcoalEmbers => (
                Vec4::new(1.65, 0.44, 0.08, 0.68),
                Vec4::new(0.09, 0.04, 0.03, 0.18),
                Vec4::new(0.75, 0.62, 6.2, t),
                None,
            ),
            SubstancePoolKind::SteamCloud => (
                Vec4::new(0.74, 0.80, 0.86, 0.42),
                Vec4::new(0.32, 0.38, 0.44, 0.18),
                Vec4::new(0.85, 1.05, 3.8, t),
                Some((
                    Vec4::new(0.72, 0.78, 0.86, 0.38),
                    Vec4::new(0.34, 0.40, 0.48, 0.22),
                    2.60,
                )),
            ),
        };
        let surf_mat = wuxia_mats.add(WuxiaVfxMaterial {
            fx: WuxiaVfxParams {
                core_hdr: core,
                rim_color: rim,
                scroll_params: scroll,
                shape_params: Vec4::new(0.0, 5.0, 0.12, 0.0),
            },
        });
        let plume_mat_h = plume_opt.map(|(pc, pr, _)| {
            wuxia_mats.add(WuxiaVfxMaterial {
                fx: WuxiaVfxParams {
                    core_hdr: pc,
                    rim_color: pr,
                    scroll_params: Vec4::new(2.2, 2.4, 4.4, t),
                    shape_params: Vec4::new(0.28, 6.0, 0.22, 0.0),
                },
            })
        });
        let r = m(pool.radius_mm).max(1.2);
        let py = if pool.y_mm < -2_000 {
            m(pool.y_mm) + 0.08
        } else {
            m(pool.y_mm.max(24)) + 0.06
        };
        let root_ent = commands
            .spawn((
                Transform::from_xyz(m(pool.x_mm), py, m(pool.z_mm)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(assets.decal_quad.clone()),
                    MeshMaterial3d(surf_mat.clone()),
                    NotShadowCaster,
                    Transform::from_scale(Vec3::new(r * 2.1, 1.0, r * 2.1)),
                ));
                if let (Some((_, _, ph)), Some(pm)) = (plume_opt, plume_mat_h.clone()) {
                    p.spawn((
                        Mesh3d(assets.open_beam_tube.clone()),
                        MeshMaterial3d(pm),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(
                            r * 0.72,
                            ph,
                            r * 0.72,
                        )),
                    ));
                }
            })
            .id();
        assets
            .spawned_pools
            .insert(pool.id, (root_ent, pool.kind, surf_mat, plume_mat_h));
    }
}
