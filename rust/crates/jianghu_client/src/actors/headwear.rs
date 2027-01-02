//! Finish shared HM08 surfaces after loading. Only pieces without
//! authored pigment need a bind-space correction. Entity transforms
//! alone leave the vertices of skinned parts behind.
use super::fitted::Model as Head;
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

fn identify(node: &str) -> Option<(Part, Head)> {
    let (head, name) = Head::part(node)?;
    let part = match name {
        "BodyMesh" => Part::Skin,
        "SongHairCap" | "HairCards" | "GroomHair" | "TempleLocks" | "HairStrands"
        | "GroomLocks" => Part::Hair,
        "MaidenBun" if matches!(head, Head::Lin | Head::CrimsonLady) => Part::Hair,
        "MaidenBackHair" => Part::Fall,
        // The coil and the scalp share one material. Classifying the
        // coil as bronze made the result depend on mesh arrival order.
        "Topknot"
            if matches!(
                head,
                Head::Xingzhe | Head::Jiansheng | Head::Dugu | Head::Xiongba
            ) =>
        {
            Part::Hair
        }
        "CrownBand"
            if matches!(
                head,
                Head::Xingzhe | Head::Dugu | Head::Xiongba | Head::CrimsonLady
            ) =>
        {
            Part::Knot
        }
        "RuanjiaoFutou" | "DongpoJin" | "FutouCrown" | "OutlawHeadwrap" | "BanditHeadwrap" => {
            Part::Hat
        }
        "FutouWings" => Part::Wing,
        "SongFacialHair"
            if matches!(
                head,
                Head::Zhang | Head::Hu | Head::Jiansheng | Head::Xiongba
            ) =>
        {
            Part::Beard
        }
        "FacialStubbleMesh" if matches!(head, Head::Hu | Head::Xiongba | Head::BanditRaider) => {
            Part::Beard
        }
        "Eyes" => Part::Eyes,
        "Trousers" if matches!(head, Head::Xingzhe | Head::Dugu) => Part::Pants,
        "SongXingteng_L" | "SongXingteng_R" if matches!(head, Head::Xingzhe | Head::Dugu) => {
            Part::Wrap
        }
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

// Bind-space extents at the back of these heads are 147 and 182 mm.
// Each stock cap ends at 118 mm. Move the nape below the join, away
// from the ears. Leave the tailored rigs alone.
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
    // A fitted piece carries authored vertex colour, even when the
    // mesh is as small as a hat wing. Keep its position, normal and
    // pigment intact. It still shares the material finishing pass.
    if mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR) {
        return true;
    }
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
    let has_orm = mat.metallic_roughness_texture.is_some();
    match part {
        Part::Eyes => {
            if has_orm {
                // Wave-23 Houdini 22 Copernicus eye/cornea PBR: keep full authored iris/sclera
                // albedo and ORM roughness (`1.0` multiplier) with a crisp corneal catchlight.
                mat.perceptual_roughness = 1.0;
                mat.reflectance = 0.56;
                mat.clearcoat = 0.42;
                mat.clearcoat_perceptual_roughness = 0.08;
            } else {
                // Tailored corneas carry their own roughness. A second
                // milky reflection over the entire iris erases the pupil.
                let wet = mat.perceptual_roughness < 0.16;
                mat.perceptual_roughness = if wet {
                    mat.perceptual_roughness.max(0.09)
                } else {
                    0.24
                };
                // The fitted iris carries one small warm ink highlight.
                // A second broad white sky reflection washed out the pupil.
                mat.reflectance = if wet { 0.25 } else { 0.48 };
                mat.clearcoat = if wet { 0.055 } else { 0.37 };
                mat.clearcoat_perceptual_roughness = if wet { 0.095 } else { 0.17 };
                mat.base_color = Color::linear_rgb(0.89, 0.83, 0.77);
            }
        }
        // Su's brows and Linwan's three hair meshes share materials.
        // Use the same finish in every order of arrival; preserve authored ORM when present!
        Part::Hair | Part::Brows | Part::Fall => {
            if has_orm {
                mat.perceptual_roughness = 1.0;
                mat.reflectance = 0.28;
            } else {
                mat.perceptual_roughness = 0.68;
                mat.reflectance = 0.24;
            }
        }
        Part::Beard => {
            if has_orm {
                mat.perceptual_roughness = 1.0;
                mat.reflectance = 0.30;
            } else {
                mat.perceptual_roughness = 0.59;
                mat.reflectance = 0.31;
            }
        }
        Part::Skin => {
            if has_orm {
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
        // Zhan's band and wings share one material, in either load order.
        Part::Hat | Part::Wing => {
            mat.perceptual_roughness = if has_orm { 1.0 } else { 0.86 };
            mat.reflectance = 0.25;
        }
        Part::Knot => mat.perceptual_roughness = if has_orm { 1.0 } else { 0.81 },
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
    fn fitted_meshes_keep_their_authored_vertices_even_at_the_legacy_count() {
        for (head, part, count) in [
            (Head::Xingzhe, Part::Pants, 4511),
            (Head::Xingzhe, Part::Wrap, 170),
            (Head::Zhan, Part::Hair, 6679),
            (Head::Zhan, Part::Hat, 2025),
            (Head::Zhan, Part::Wing, 918),
            (Head::Su, Part::Skin, 14517),
        ] {
            let mut mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default());
            let point = [0.25_f32, 0.22, -0.17];
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![point; count]);
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_COLOR,
                vec![[0.35_f32, 0.53, 0.67, 1.]; count],
            );
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(vec![[2, 0, 0, 0]; count]),
            );
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_JOINT_WEIGHT,
                vec![[1.0_f32, 0., 0., 0.]; count],
            );
            assert!(finish_mesh(&mut mesh, part, head));
            let Some(VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing cloth");
            };
            assert_eq!(p.len(), count);
            assert!(p.iter().all(|v| *v == point));
        }
    }

    #[test]
    fn qinghe_hair_and_coil_finish_the_same_in_either_arrival_order() {
        let get = |part| {
            identify(&format!("song_hero_xingzhe_27j_{part}"))
                .unwrap()
                .0
        };
        for pair in [["Topknot", "SongHairCap"], ["SongHairCap", "Topknot"]] {
            let mut m = StandardMaterial::default();
            for field in pair {
                let part = get(field);
                assert!(part == Part::Hair);
                finish_surface(&mut m, part);
                assert_eq!(m.perceptual_roughness, 0.68);
                assert_eq!(m.reflectance, 0.24);
            }
        }
        assert!(get("CrownBand") == Part::Knot);
    }

    #[test]
    fn linan_bun_and_loose_hair_keep_the_same_ink() {
        let mut material = StandardMaterial::default();
        for name in ["MaidenBun", "SongHairCap", "MaidenBackHair", "MaidenBun"] {
            let (part, head) = identify(&format!("song_heroine_linwan_27j_{name}")).unwrap();
            assert_eq!(head, Head::Lin);
            finish_surface(&mut material, part);
            assert_eq!(
                (material.perceptual_roughness, material.reflectance),
                (0.68, 0.24)
            );
        }
    }

    #[test]
    fn linan_su_keeps_the_same_ink_on_his_brows_and_hair() {
        let mut mat = StandardMaterial::default();
        for name in ["LashesAndBrowsMesh", "SongHairCap", "LashesAndBrowsMesh"] {
            let (part, head) = identify(&format!("song_scholar_su_27j_{name}")).unwrap();
            assert!(matches!(head, Head::Su));
            finish_surface(&mut mat, part);
            assert_eq!(mat.perceptual_roughness, 0.68);
            assert_eq!(mat.reflectance, 0.24);
        }
    }

    #[test]
    fn qinghe_cornea_keeps_fitted_reflection_and_other_heads_keep_original_finish() {
        for (input, expected) in [(0.093, 0.093), (0.61, 0.24)] {
            let mut surface = StandardMaterial {
                perceptual_roughness: input,
                ..default()
            };
            finish_surface(&mut surface, Part::Eyes);
            assert_eq!(surface.perceptual_roughness, expected);
            if input < 0.16 {
                assert!(surface.clearcoat <= 0.06 && surface.reflectance <= 0.3);
            }
        }
    }

    #[test]
    fn qinghe_headwear_covers_the_measured_scalp_and_skips_tailored_caps() {
        for (head, depth) in [(Head::Lin, 0.147), (Head::Zhan, 0.182)] {
            let fit = Fit::for_part(head, Part::Hair).unwrap();
            let top = head.height();
            let [_, _, back] = fit.vertex([0., top - 0.085, -0.118], top);
            let [_, _, front] = fit.vertex([0., top - 0.035, 0.060], top);
            assert!((-0.021..=-0.005).contains(&(back + depth)));
            assert!((0.034..0.050).contains(&front));
        }
        for head in [Head::Xingzhe, Head::Zhang, Head::Su] {
            assert!(Fit::for_part(head, Part::Hair).is_none());
            assert!(Fit::for_part(head, Part::Hat).is_none());
        }
        assert!(matches!(
            identify("song_constable_zhan_27j_FutouCrown"),
            Some((Part::Hat, Head::Zhan))
        ));
        let mut material = StandardMaterial::default();
        for name in ["FutouWings", "FutouCrown", "FutouWings"] {
            let (part, head) = identify(&format!("song_constable_zhan_27j_{name}")).unwrap();
            assert!(matches!(head, Head::Zhan));
            finish_surface(&mut material, part);
            assert_eq!(material.perceptual_roughness, 0.86);
            assert_eq!(material.reflectance, 0.25);
        }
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

    #[test]
    fn w23_headwear_preserves_houdini22_orm_hair_cornea_catchlight_and_boss_identities() {
        assert_eq!(
            identify("song_boss_jiansheng_27j_SongFacialHair"),
            Some((Part::Beard, Head::Jiansheng))
        );
        assert_eq!(
            identify("song_boss_dugu_27j_HairCards"),
            Some((Part::Hair, Head::Dugu))
        );
        assert_eq!(
            identify("song_boss_dugu_27j_CrownBand"),
            Some((Part::Knot, Head::Dugu))
        );
        assert_eq!(
            identify("song_boss_dugu_27j_Trousers"),
            Some((Part::Pants, Head::Dugu))
        );
        assert_eq!(
            identify("song_boss_dugu_27j_SongXingteng_L"),
            Some((Part::Wrap, Head::Dugu))
        );
        assert_eq!(
            identify("song_boss_dugu_27j_SongXingteng_R"),
            Some((Part::Wrap, Head::Dugu))
        );
        assert_eq!(
            identify("song_hero_xingzhe_27j_TempleLocks"),
            Some((Part::Hair, Head::Xingzhe))
        );

        let mut orm_hair = StandardMaterial {
            metallic_roughness_texture: Some(Handle::default()),
            perceptual_roughness: 0.68,
            ..default()
        };
        finish_surface(&mut orm_hair, Part::Hair);
        assert_eq!(orm_hair.perceptual_roughness, 1.0);
        assert_eq!(orm_hair.reflectance, 0.28);

        let original_eye_color = Color::WHITE;
        let mut orm_eyes = StandardMaterial {
            base_color: original_eye_color,
            metallic_roughness_texture: Some(Handle::default()),
            perceptual_roughness: 0.5,
            ..default()
        };
        finish_surface(&mut orm_eyes, Part::Eyes);
        assert_eq!(orm_eyes.perceptual_roughness, 1.0);
        assert_eq!(orm_eyes.base_color, original_eye_color);
        assert!(orm_eyes.clearcoat >= 0.40 && orm_eyes.clearcoat_perceptual_roughness <= 0.10);
    }

    #[test]
    fn w24_contract_b_headwear_identifies_xiongba_abbot_crimson_lady_and_bandit_raider() {
        assert_eq!(
            identify("song_boss_xiongba_27j_BodyMesh"),
            Some((Part::Skin, Head::Xiongba))
        );
        assert_eq!(
            identify("song_boss_xiongba_27j_SongFacialHair"),
            Some((Part::Beard, Head::Xiongba))
        );
        assert_eq!(
            identify("song_boss_xiongba_27j_Topknot"),
            Some((Part::Hair, Head::Xiongba))
        );
        assert_eq!(
            identify("song_boss_shaolin_abbot_27j_BodyMesh"),
            Some((Part::Skin, Head::ShaolinAbbot))
        );
        // Clean-shaven Shaolin Abbot has no beard classification.
        assert!(identify("song_boss_shaolin_abbot_27j_SongFacialHair").is_none());
        assert_eq!(
            identify("song_boss_crimson_lady_27j_MaidenBun"),
            Some((Part::Hair, Head::CrimsonLady))
        );
        assert_eq!(
            identify("song_boss_crimson_lady_27j_GroomLocks"),
            Some((Part::Hair, Head::CrimsonLady))
        );
        assert_eq!(
            identify("song_npc_bandit_raider_27j_OutlawHeadwrap"),
            Some((Part::Hat, Head::BanditRaider))
        );
        assert_eq!(
            identify("song_npc_bandit_raider_27j_FacialStubbleMesh"),
            Some((Part::Beard, Head::BanditRaider))
        );
        // All 4 Contract B Houdini 22 tailored rigs leave vertex positions untouched.
        for head in [
            Head::Xiongba,
            Head::ShaolinAbbot,
            Head::CrimsonLady,
            Head::BanditRaider,
        ] {
            assert!(Fit::for_part(head, Part::Hair).is_none());
            assert!(Fit::for_part(head, Part::Hat).is_none());
        }
    }
}
