//! Keep foreground willow sprays from covering the moving player in the
//! street view. A shared material, one projected capsule and no per-tree
//! visibility edits. Branches, trunks and shadow casters stay intact.
use crate::{CameraMode, PlayCamera, actors::PlayerRoot};
use bevy::{
    mesh::VertexAttributeValues,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

pub(crate) type Leaves = ExtendedMaterial<StandardMaterial, Cutaway>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub(crate) struct Cutaway {
    #[uniform(100)]
    window: WindowBand,
}

impl MaterialExtension for Cutaway {
    fn fragment_shader() -> ShaderRef {
        "shaders/willow.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        Self::fragment_shader()
    }
}

#[derive(ShaderType, Clone, Debug, Default, PartialEq)]
struct WindowBand {
    // w = inner radius, fringe width and minimum depth in front.
    heel: Vec4,
    eye: Vec4,
    toward_eye: Vec4,
}

#[derive(Resource)]
pub(crate) struct Canopies {
    pub(crate) material: Handle<Leaves>,
    radius: f32,
    bounds: Vec<Vec4>,
}

const CENTRE: f32 = 3.0;
const CORE: f32 = 0.58;
const FRINGE: f32 = 0.62;

impl Canopies {
    pub(crate) fn new(material: Handle<Leaves>, mesh: &Mesh) -> Self {
        // A sphere about the trunk axis works for every generated yaw.
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            unreachable!("willow leaf mesh must supply positions")
        };
        let radius = p
            .iter()
            .map(|p| Vec3::from_array(*p).distance_squared(Vec3::Y * CENTRE))
            .fold(0., f32::max)
            .sqrt();
        Self {
            material,
            radius,
            bounds: Vec::new(),
        }
    }

    pub(crate) fn include(&mut self, origin: Vec3, scale: f32) {
        self.bounds
            .push((origin + Vec3::Y * (CENTRE * scale)).extend(self.radius * scale));
    }

    fn window(&self, mode: CameraMode, heel: Vec3, camera: &Transform) -> WindowBand {
        if mode.is_archviz() {
            return default();
        }
        // Cheap broad phase on the small, fixed bank of willows. Leave
        // the bind group alone anywhere else in the world, even in motion.
        let axis = *camera.back();
        let chest = heel + Vec3::Y;
        let in_view = self.bounds.iter().any(|b| {
            let d = b.truncate() - chest;
            let reach = b.w + 1. + CORE + FRINGE;
            let t = d.dot(axis).max(0.);
            (d - axis * t).length_squared() <= reach * reach
        });
        if !in_view {
            return default();
        }
        WindowBand {
            heel: heel.extend(CORE),
            eye: camera.translation.extend(FRINGE),
            toward_eye: axis.extend(0.22),
        }
    }
}

pub(crate) fn follow(
    bank: Res<Canopies>,
    mode: Res<CameraMode>,
    mut materials: ResMut<Assets<Leaves>>,
    camera: Query<&Transform, PlayCamera>,
    hero: Query<&Transform, With<PlayerRoot>>,
) {
    let next = match (camera.single(), hero.single()) {
        (Ok(cam), Ok(root)) => bank.window(*mode, root.translation, cam),
        _ => default(),
    };
    if materials
        .get(&bank.material)
        .is_some_and(|m| m.extension.window != next)
        && let Some(mut m) = materials.get_mut(&bank.material)
    {
        m.extension.window = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_world::TreeKind;
    #[test]
    fn qinghe_foreground_window_tracks_feet_and_leaves_other_views_intact() {
        let (_, sprays) = crate::foliage_arch::build_botanical_tree_meshes(TreeKind::Willow);
        let mut bank = Canopies::new(default(), &sprays);
        bank.include(Vec3::new(18.4, 0., 10.95), 1.18);
        let foot = Vec3::new(18.352, 0., 7.31);
        let iso = CameraMode::IsometricOrtho;
        for angle in [0., 0.4, 0.8] {
            let origin = foot + Quat::from_rotation_y(-angle) * crate::CAMERA_OFFSET;
            let camera = Transform::from_translation(origin).looking_at(foot, Vec3::Y);
            let w = bank.window(iso, foot, &camera);
            assert_eq!(w.heel, foot.extend(CORE));
            assert!(w.toward_eye.truncate().dot((origin - foot).normalize()) > 0.999);
            assert_eq!(
                bank.window(iso.toggle(), foot, &camera),
                WindowBand::default()
            );
            assert_eq!(
                bank.window(iso, foot + Vec3::Y * 11., &camera),
                WindowBand::default()
            );
            assert_eq!(
                bank.window(iso, foot + Vec3::X * 17., &camera),
                WindowBand::default()
            );
        }
    }
}
