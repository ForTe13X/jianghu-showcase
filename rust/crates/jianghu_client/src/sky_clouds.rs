//! M37 Physical Rayleigh+Mie Sky Dome & Drifting Multi-Octave FBM Cumulus Hemisphere
//!
//! Adapted directly from `bevy-survival-lab/crates/bevy_client/src/clouds.rs` (`v18b`), tuned for
//! Northern Song *青绿山水* golden-hour / dusk atmospheric palettes and driven deterministically by
//! `SimRes` (`sim.tick`) + `TimeOfDay` + `CameraMode`.
//!
//! Renders an inward-facing smooth UV sphere (`radius = 9.0 km`) centered on the active `Camera3d`
//! every frame so it surrounds the viewer seamlessly in `CameraMode::ArchVizPerspective` (covering the
//! full `6.14 km` Ring-3 geology horizon and `6.4 km` skyline monuments without premature dome clipping),
//! while staying cleanly hidden in `CameraMode::IsometricOrtho` and subterranean PCG tombs.

use std::f32::consts::{PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    camera::Exposure,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    SimRes,
    world_render::{CameraMode, TimeOfDay},
};

/// Sky & cumulus hemisphere radius (`9.0 km`), safely enclosing the `6.14 km` Ring-3 terrain clipmap
/// and `6.4 km` Wave-6 Northern Song skyline monuments (`R14–R31`).
pub const SKY_CLOUD_DOME_RADIUS_M: f32 = 9_000.0;

#[derive(Component)]
pub struct SkyCloudDome;

#[derive(Resource, Default)]
pub struct SkyCloudDomeState {
    entity: Option<Entity>,
    material: Option<Handle<StandardMaterial>>,
}

#[inline]
fn hash2(ix: i32, iy: i32) -> f32 {
    let mut n = (ix.wrapping_mul(374_761_393)).wrapping_add(iy.wrapping_mul(668_265_263)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0x00ff_ffff) as f32 / 16_777_216.0
}

fn value_noise_periodic(x: f32, y: f32, period_x: i32) -> f32 {
    let fx = x.floor();
    let fy = y.floor();
    let tx = x - fx;
    let ty = y - fy;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let ix0 = (fx as i32).rem_euclid(period_x);
    let ix1 = (ix0 + 1).rem_euclid(period_x);
    let iy0 = fy as i32;
    let iy1 = iy0 + 1;
    let a = hash2(ix0, iy0);
    let b = hash2(ix1, iy0);
    let c = hash2(ix0, iy1);
    let d = hash2(ix1, iy1);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

fn fbm_sky(u: f32, v: f32) -> f32 {
    let mut sum = 0.0_f32;
    let mut amp = 0.52_f32;
    let mut freq = 6;
    for oct in 0..5 {
        let px = freq;
        let x = u * px as f32 + oct as f32 * 1.73;
        let y = v * (px as f32 * 0.56) + oct as f32 * 3.19;
        sum += value_noise_periodic(x, y, px) * amp;
        amp *= 0.50;
        freq *= 2;
    }
    sum
}

/// Generates a seamless `512×256` equirectangular Rayleigh+Mie sky gradient with soft multi-octave
/// sunlit cumulus cloud banks fading naturally into horizon haze.
fn build_sky_dome_image() -> Image {
    const W: usize = 512;
    const H: usize = 256;
    let mut rgba = vec![255u8; W * H * 4];
    for py in 0..H {
        let v = (py as f32 + 0.5) / H as f32;
        let elev = ((0.5 - v) * 2.0).clamp(-1.0, 1.0); // +1 zenith, 0 horizon, -1 nadir
        let above = elev.max(0.0);

        let zenith = [0.11_f32, 0.34, 0.76];
        let mid_sky = [0.36_f32, 0.62, 0.88];
        let horizon = [0.78_f32, 0.85, 0.91];
        let nadir = [0.60_f32, 0.68, 0.74];

        let sky_rgb = if elev >= 0.0 {
            let t_low = (above / 0.28).clamp(0.0, 1.0);
            let t_high = ((above - 0.22) / 0.78).clamp(0.0, 1.0);
            let low = [
                horizon[0] + (mid_sky[0] - horizon[0]) * t_low.powf(0.68),
                horizon[1] + (mid_sky[1] - horizon[1]) * t_low.powf(0.68),
                horizon[2] + (mid_sky[2] - horizon[2]) * t_low.powf(0.68),
            ];
            [
                low[0] + (zenith[0] - low[0]) * t_high.powf(0.85),
                low[1] + (zenith[1] - low[1]) * t_high.powf(0.85),
                low[2] + (zenith[2] - low[2]) * t_high.powf(0.85),
            ]
        } else {
            let t = (-elev).clamp(0.0, 1.0);
            [
                horizon[0] + (nadir[0] - horizon[0]) * t,
                horizon[1] + (nadir[1] - horizon[1]) * t,
                horizon[2] + (nadir[2] - horizon[2]) * t,
            ]
        };

        // Sculpted layered Song cumulus cloud belt across 2°..78° above the horizon.
        let cloud_band = ((above - 0.02) / 0.10).clamp(0.0, 1.0)
            * (1.0 - ((above - 0.78) / 0.22).clamp(0.0, 1.0));

        for px in 0..W {
            let u = px as f32 / W as f32;
            let n_base = fbm_sky(u, v * 1.85);
            let n_detail = fbm_sky(u * 2.0 + 0.17, v * 3.40 + 0.41);
            let density = ((n_base * 0.74 + n_detail * 0.26 - 0.41) / 0.25).clamp(0.0, 1.0);
            let wisp = density * density * (3.0 - 2.0 * density) * cloud_band * 0.94;
            // Dramatic sunlit cream-white cumulus crowns vs cool slate-silver cloud bases
            let lit = ((n_detail - 0.36) * 2.2 + (above * 0.35)).clamp(0.0, 1.0);
            let cloud_rgb = [0.66 + 0.34 * lit, 0.71 + 0.28 * lit, 0.78 + 0.20 * lit];

            let r = (sky_rgb[0] + (cloud_rgb[0] - sky_rgb[0]) * wisp).clamp(0.0, 1.0);
            let g = (sky_rgb[1] + (cloud_rgb[1] - sky_rgb[1]) * wisp).clamp(0.0, 1.0);
            let b = (sky_rgb[2] + (cloud_rgb[2] - sky_rgb[2]) * wisp).clamp(0.0, 1.0);

            let idx = (py * W + px) * 4;
            rgba[idx] = (r * 255.0).round() as u8;
            rgba[idx + 1] = (g * 255.0).round() as u8;
            rgba[idx + 2] = (b * 255.0).round() as u8;
            rgba[idx + 3] = 255;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn build_sky_dome_mesh(radius: f32) -> Mesh {
    const SEG_U: usize = 48;
    const SEG_V: usize = 24;
    let mut positions = Vec::with_capacity((SEG_U + 1) * (SEG_V + 1));
    let mut normals = Vec::with_capacity((SEG_U + 1) * (SEG_V + 1));
    let mut uvs = Vec::with_capacity((SEG_U + 1) * (SEG_V + 1));
    let mut indices = Vec::with_capacity(SEG_U * SEG_V * 6);

    for iv in 0..=SEG_V {
        let v = iv as f32 / SEG_V as f32;
        let theta = v * PI;
        let sin_t = theta.sin();
        let cos_t = theta.cos();
        for iu in 0..=SEG_U {
            let u = iu as f32 / SEG_U as f32;
            let phi = u * TAU;
            let dir = Vec3::new(sin_t * phi.cos(), cos_t, sin_t * phi.sin());
            positions.push((dir * radius).to_array());
            normals.push((-dir).to_array());
            uvs.push([u, v]);
        }
    }

    let stride = (SEG_U + 1) as u32;
    for iv in 0..SEG_V as u32 {
        for iu in 0..SEG_U as u32 {
            let a = iv * stride + iu;
            let b = a + 1;
            let c = (iv + 1) * stride + iu;
            let d = c + 1;
            indices.extend([a, b, d, a, d, c]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_sky_cloud_dome(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    tod: Res<TimeOfDay>,
    cam_mode: Res<CameraMode>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: ResMut<SkyCloudDomeState>,
    cam_q: Query<(&Transform, Option<&Exposure>), (With<Camera3d>, With<IsDefaultUiCamera>)>,
    mut dome_q: Query<(&mut Transform, &mut Visibility), (With<SkyCloudDome>, Without<Camera3d>)>,
) {
    let sim = &sim_res.0;
    let p = tod.phase.clamp(0.0, 1.0);
    let sunset = (p * 1.85).min(1.0) * (1.0 - ((p - 0.55).max(0.0) * 1.9).min(1.0));
    let dusk_sq = (p * p).clamp(0.0, 1.0);

    let (cam_pos, ev100) = cam_q.single().map_or((Vec3::ZERO, 11.8), |(tf, exp)| {
        (tf.translation, exp.map_or(11.8, |e| e.ev100))
    });
    // Physical exposure scaling so the unlit sky dome stays luminous under AgX EV100 (~9.5..12.5).
    let sky_gain = (2.0_f32.powf((ev100 - 10.6).clamp(-2.0, 3.8))).clamp(0.65, 8.0);
    let r = (1.0 - dusk_sq * 0.80 + sunset * 0.28).clamp(0.06, 1.25);
    let g = (1.0 - dusk_sq * 0.78 + sunset * 0.08).clamp(0.08, 1.12);
    let b = (1.0 - dusk_sq * 0.64 - sunset * 0.14).clamp(0.12, 1.12);
    let sky_tint = Color::linear_rgb(r * sky_gain, g * sky_gain, b * sky_gain);

    let show_sky = *cam_mode == CameraMode::ArchVizPerspective
        && !crate::tomb_render::is_subterranean_active(sim);
    let desired_vis = if show_sky {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let drift = ((sim.tick as f32 / 60.0) * 0.0014) % TAU;
    let desired_tf =
        Transform::from_translation(cam_pos).with_rotation(Quat::from_rotation_y(drift));

    if let (Some(ent), Some(mat_h)) = (state.entity, state.material.as_ref()) {
        if let Some(mut mat) = materials.get_mut(mat_h) {
            mat.base_color = sky_tint;
        }
        if let Ok((mut tf, mut vis)) = dome_q.get_mut(ent) {
            *tf = desired_tf;
            *vis = desired_vis;
            return;
        }
    }

    let mesh = meshes.add(build_sky_dome_mesh(SKY_CLOUD_DOME_RADIUS_M));
    let tex = images.add(build_sky_dome_image());
    let mat = materials.add(StandardMaterial {
        base_color: sky_tint,
        base_color_texture: Some(tex),
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    });
    let ent = commands
        .spawn((
            SkyCloudDome,
            Mesh3d(mesh),
            MeshMaterial3d(mat.clone()),
            desired_tf,
            desired_vis,
            NotShadowCaster,
            NotShadowReceiver,
        ))
        .id();
    state.entity = Some(ent);
    state.material = Some(mat);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn b5_sky_cloud_dome_radius_covers_9km_horizon() {
        const {
            assert!(SKY_CLOUD_DOME_RADIUS_M >= 9_000.0);
        }
        let mesh = build_sky_dome_mesh(SKY_CLOUD_DOME_RADIUS_M);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("sky dome missing ATTRIBUTE_POSITION");
        };
        assert!(!positions.is_empty());
        assert!(mesh.indices().is_some_and(|i| i.len() >= 1_000));
        for p in positions {
            let r = Vec3::from_array(*p).length();
            assert!(
                (r - SKY_CLOUD_DOME_RADIUS_M).abs() < 0.5,
                "sky dome vertex radius must equal {SKY_CLOUD_DOME_RADIUS_M}m (got {r}m)"
            );
        }
    }
}
