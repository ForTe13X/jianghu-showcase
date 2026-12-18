//! Shared HM08 surfaces. Xingzhe and Zhang ship with fitted headwear.
//! Su, Lin and Zhan need a small bind-space correction at load time.
//! Editing a skinned part's entity transform would leave its vertices behind.
use bevy::{
    mesh::{VertexAttributeValues, skinning::SkinnedMesh},
    prelude::*,
};
use std::collections::HashSet;
mod gaiters;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Part {
    Skin,
    Hair,
    Knot,
    Hat,
    Beard,
    Fall,
    Wing,
    Eyes,
    Pants,
    Wrap,
    Brows,
    Teeth,
}

#[derive(Clone, Copy, PartialEq)]
enum Head {
    Zhang,
    Xingzhe,
    Su,
    Lin,
    Zhan,
}
impl Head {
    fn height(self) -> f32 {
        match self {
            Self::Zhang => 1.715,
            Self::Xingzhe => 1.790,
            Self::Su => 1.760,
            Self::Lin => 1.625,
            Self::Zhan => 1.830,
        }
    }
}
fn identify(node: &str) -> Option<(Part, Head)> {
    let (person, name) = node.strip_prefix("song_")?.split_once("_27j_")?;
    let head = match person {
        "merchant_zhang" => Head::Zhang,
        "hero_xingzhe" => Head::Xingzhe,
        "scholar_su" => Head::Su,
        "heroine_linwan" => Head::Lin,
        "constable_zhan" => Head::Zhan,
        _ => return None,
    };
    let part = match name {
        "BodyMesh" => Part::Skin,
        "SongHairCap" => Part::Hair,
        "MaidenBackHair" => Part::Fall,
        "CrownBand" | "Topknot" if head == Head::Xingzhe => Part::Knot,
        "RuanjiaoFutou" | "DongpoJin" | "FutouCrown" => Part::Hat,
        "FutouWings" => Part::Wing,
        "SongFacialHair" if head == Head::Zhang => Part::Beard,
        "Eyes" => Part::Eyes,
        "Trousers" if head == Head::Xingzhe => Part::Pants,
        "SongXingteng_L" | "SongXingteng_R" if head == Head::Xingzhe => Part::Wrap,
        "LashesAndBrowsMesh" => Part::Brows,
        "LowerTeethMesh" | "UpperTeethMesh" => Part::Teeth,
        _ => return None,
    };
    Some((part, head))
}

fn soft(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Low-frequency tint in rest space, carried through all blend shapes.
// Dimensions use the centre between the eye joints as a reference. Keep
// the original skin albedo and the eyes' own texture.
fn pigment([x, y, z]: [f32; 3], height: f32) -> [f32; 4] {
    let below = (height - y) * 1000.;
    let a = x.abs() * 1000.;
    let depth = z * 1000.;
    let mut tint = Vec3::new(1.05, 0.90, 0.79);
    if below < 256. && a < 100. {
        let v = (height * 1000. * 0.066 - below).clamp(-180., 135.);
        let spot = |u: f32, w: f32, rx: f32, ry: f32| {
            let dx = (a - u) / rx;
            let dy = (v - w) / ry;
            soft(1. - dx * dx - dy * dy)
        };
        let face = soft((depth + 38.) / 40.);
        let cheek = spot(42., -34., 34., 33.);
        let high = spot(24., 39., 56., 51.);
        let nose = spot(0., -43., 22., 19.);
        let orbit = spot(31., -1., 29., 19.);
        let brow = spot(32., 17. + 0.12 * a, 30., 8.);
        let lip = spot(0., -79., 29., 8.5);
        let cleft = spot(0., -79., 24., 3.8);
        let jaw = spot(20., -101., 64., 47.);
        let shadow = spot(27., -14., 24., 10.);
        let mut warmer = tint + Vec3::new(0.13, 0.06, 0.02) * high;
        warmer += Vec3::new(0.12, -0.15, -0.11) * (cheek + 0.60 * nose);
        warmer *= 1. - 0.30 * orbit - 0.18 * shadow - 0.42 * brow - 0.16 * jaw;
        warmer = warmer.lerp(Vec3::new(0.92, 0.33, 0.32), lip) * (1. - 0.42 * cleft);
        tint = tint.lerp(warmer, face);
        // The cap ends above the nape. Retain a feathered hairline below
        // it without darkening the ears or the exposed forehead.
        let hair = soft((-depth - 69.) / 25.) * soft((181. - below) / 26.) * soft((85. - a) / 11.);
        tint = tint.lerp(Vec3::new(0.033, 0.031, 0.032), hair);
    }
    [tint.x, tint.y, tint.z, 1.]
}

// Bind-space extents at the back of the head on these three rigs are
// 147, 176 and 182 mm. Each stock cap ends at 118 mm. Move the nape
// below the join, away from the ears. Leave both tailored rigs alone.
struct Fit {
    stretch: Vec3,
    offset: Vec3,
    nape: f32,
}
impl Fit {
    fn for_part(head: Head, part: Part) -> Option<Self> {
        let (sx, sz, dy, dz, nape) = match (head, part) {
            (Head::Lin, Part::Hair) => (0.947, 1.104, 0.012, -0.031, 0.026),
            (Head::Lin, Part::Fall) => (1.043, 1.0, 0.009, -0.054, 0.),
            (Head::Su, Part::Hair) => (1.013, 1.25, 0.005, -0.037, 0.032),
            (Head::Su, Part::Hat) => (1.055, 1.24, 0.004, -0.052, 0.),
            (Head::Zhan, Part::Hair) => (1.018, 1.335, 0.006, -0.040, 0.034),
            (Head::Zhan, Part::Hat) => (1.027, 1.271, 0.005, -0.059, 0.),
            (Head::Zhan, Part::Wing) => (1., 1., 0.005, -0.039, 0.),
            _ => return None,
        };
        Some(Self {
            stretch: Vec3::new(sx, 1., sz),
            offset: Vec3::new(0., dy, dz),
            nape,
        })
    }

    fn vertex(&self, p: [f32; 3], height: f32) -> [f32; 3] {
        let [_, y, z] = p;
        let back = soft((-z - 0.056) / 0.04) * soft((height - y - 0.094) / 0.036);
        (Vec3::from_array(p) * self.stretch + self.offset - Vec3::Y * (back * self.nape)).to_array()
    }
}

fn finish_mesh(mesh: &mut Mesh, part: Part, head: Head) -> bool {
    let height = head.height();
    if part == Part::Pants {
        return gaiters::fit_trousers(mesh);
    }
    if part == Part::Wrap {
        return gaiters::wind(mesh);
    }
    if part == Part::Skin {
        let Ok(VertexAttributeValues::Float32x3(v)) = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return false;
        };
        if v.len() > 20_000 {
            return false;
        }
        if mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR) {
            // Tailored pigments already travel with the fitted asset.
            return matches!(head, Head::Xingzhe | Head::Zhang);
        }
        let colors = v.iter().map(|p| pigment(*p, height)).collect::<Vec<_>>();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    } else if let Some(fit) = Fit::for_part(head, part) {
        let Ok(VertexAttributeValues::Float32x3(v)) =
            mesh.try_attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            return false;
        };
        if v.len() > 4096 {
            return false;
        }
        for p in v {
            *p = fit.vertex(*p, height);
        }
        if let Ok(VertexAttributeValues::Float32x3(normals)) =
            mesh.try_attribute_mut(Mesh::ATTRIBUTE_NORMAL)
        {
            let scale = fit.stretch;
            for normal in normals {
                *normal = (Vec3::from_array(*normal) / scale)
                    .normalize_or(Vec3::Y)
                    .to_array();
            }
        }
    }
    true
}

fn finish_surface(mat: &mut StandardMaterial, part: Part) {
    match part {
        Part::Eyes => {
            // Tailored corneas carry their own roughness. A second
            // milky reflection over the entire iris erases the pupil.
            let wet = mat.perceptual_roughness < 0.16;
            mat.perceptual_roughness = if wet {
                mat.perceptual_roughness.max(0.09)
            } else {
                0.24
            };
            mat.reflectance = if wet { 0.40 } else { 0.48 };
            mat.clearcoat = if wet { 0.16 } else { 0.37 };
            mat.clearcoat_perceptual_roughness = if wet { 0.095 } else { 0.17 };
            mat.base_color = Color::linear_rgb(0.89, 0.83, 0.77);
        }
        Part::Hair | Part::Fall | Part::Brows | Part::Beard => {
            mat.perceptual_roughness = 0.59;
            mat.reflectance = 0.31;
        }
        Part::Skin => {
            if mat.metallic_roughness_texture.is_some() {
                // G carries the full fitted value, including lips and nose.
                mat.perceptual_roughness = 1.;
                mat.reflectance = 0.43;
            } else {
                mat.perceptual_roughness = 0.58;
                mat.reflectance = 0.37;
            }
        }
        Part::Teeth => {
            // The original white bars have a near-mirror clearcoat.
            // Enamel sits in the shade of the lips, even on a smile.
            mat.clearcoat = 0.;
            mat.base_color = Color::linear_rgb(0.32, 0.276, 0.229);
            mat.perceptual_roughness = 0.42;
            mat.reflectance = 0.28;
        }
        Part::Hat | Part::Wing | Part::Knot => mat.perceptual_roughness = 0.81,
        Part::Pants | Part::Wrap => {}
    }
}

type NewSkin<'w, 's> = Query<
    'w,
    's,
    (
        &'static Mesh3d,
        &'static MeshMaterial3d<StandardMaterial>,
        &'static ChildOf,
    ),
    (Added<Mesh3d>, With<SkinnedMesh>),
>;

pub(crate) fn fit_headwear(
    parts: NewSkin,
    names: Query<&Name>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut seen: Local<HashSet<AssetId<Mesh>>>,
    mut removed: MessageReader<AssetEvent<Mesh>>,
) {
    for event in removed.read() {
        if let AssetEvent::Removed { id } = event {
            seen.remove(id);
        }
    }
    for (mesh, material, parent) in &parts {
        if seen.contains(&mesh.id()) {
            continue;
        }
        let Ok(n) = names.get(parent.parent()) else {
            continue;
        };
        let Some((part, head)) = identify(n.as_str()) else {
            continue;
        };
        if let Some(mut m) = meshes.get_mut(mesh.id())
            && finish_mesh(&mut m, part, head)
        {
            seen.insert(mesh.id());
            if let Some(mut mat) = materials.get_mut(material.id()) {
                finish_surface(&mut mat, part);
            }
            if part == Part::Skin {
                eprintln!("[hm08] applied rest-space skin pigment to {}", n.as_str());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qinghe_cornea_keeps_fitted_reflection_and_other_heads_keep_original_finish() {
        for (input, expected) in [(0.093, 0.093), (0.61, 0.24)] {
            let mut surface = StandardMaterial {
                perceptual_roughness: input,
                ..default()
            };
            finish_surface(&mut surface, Part::Eyes);
            assert_eq!(surface.perceptual_roughness, expected);
        }
    }

    #[test]
    fn qinghe_headwear_covers_the_measured_scalp_and_skips_tailored_caps() {
        for (head, depth) in [(Head::Lin, 0.147), (Head::Su, 0.176), (Head::Zhan, 0.182)] {
            let fit = Fit::for_part(head, Part::Hair).unwrap();
            let top = head.height();
            let [_, _, back] = fit.vertex([0., top - 0.085, -0.118], top);
            let [_, _, front] = fit.vertex([0., top - 0.035, 0.060], top);
            assert!((-0.021..=-0.005).contains(&(back + depth)));
            assert!((0.034..0.050).contains(&front));
        }
        for head in [Head::Xingzhe, Head::Zhang] {
            assert!(Fit::for_part(head, Part::Hair).is_none());
        }
        assert!(matches!(
            identify("song_constable_zhan_27j_FutouCrown"),
            Some((Part::Hat, Head::Zhan))
        ));
        assert!(identify("song_constable_zhan_27j_Trousers").is_none());
        assert!(matches!(
            identify("song_heroine_linwan_27j_MaidenBackHair"),
            Some((Part::Fall, Head::Lin))
        ));
        assert!(identify("other_song_merchant_zhang_27j_BodyMesh").is_none());
        assert!(identify("song_scholar_su_27j_SongFacialHair").is_none());
        let cheek = pigment([0.042, 1.566, 0.022], 1.715);
        let lip = pigment([0., 1.521, 0.044], 1.715);
        let ear = pigment([0.087, 1.596, -0.091], 1.715);
        let scalp = pigment([0., 1.6, -0.172], 1.715);
        assert!(lip[1] < cheek[1] && scalp[0] < ear[0] * 0.1);
    }
}
