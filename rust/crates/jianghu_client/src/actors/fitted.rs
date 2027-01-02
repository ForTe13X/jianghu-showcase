//! The six fitted Song rigs share a skeleton layout. A mesh name
//! identifies its bind frame and the extra channels after expressions.
use bevy::prelude::*;
use std::ops::Range;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Model {
    #[default]
    Zhang,
    Xingzhe,
    Su,
    Zhan,
    Lin,
    Hu,
    /// Wave-23 (`M131`) Contract B: bespoke elder white-haired Daoist grandmaster boss GLB.
    Jiansheng,
    /// Wave-23 (`M131`) Contract B: bespoke weathered dark-ink lone swordsman boss GLB.
    Dugu,
    /// Wave-24 (`M132`) Contract B: bespoke Xiongba boss GLB (bit-exact `Hu` skeleton/bind/morphs).
    Xiongba,
    /// Wave-24 (`M132`) Contract B: bespoke Shaolin Abbot boss GLB (bit-exact `Su` skeleton/bind/morphs).
    ShaolinAbbot,
    /// Wave-24 (`M132`) Contract B: bespoke Crimson Lady boss GLB (bit-exact `Lin` skeleton/bind/morphs).
    CrimsonLady,
    /// Wave-24 (`M132`) Contract B: bespoke Bandit Raider NPC GLB (bit-exact `Zhan` skeleton/bind/morphs).
    BanditRaider,
}

impl Model {
    pub(super) fn part(node: &str) -> Option<(Self, &str)> {
        let (actor, part) = node.strip_prefix("song_")?.split_once("_27j_")?;
        let model = match actor {
            "merchant_zhang" => Self::Zhang,
            "hero_xingzhe" => Self::Xingzhe,
            "scholar_su" => Self::Su,
            "constable_zhan" => Self::Zhan,
            "heroine_linwan" => Self::Lin,
            "warlord_hu" => Self::Hu,
            "boss_jiansheng" => Self::Jiansheng,
            "boss_dugu" => Self::Dugu,
            "boss_xiongba" => Self::Xiongba,
            "boss_shaolin_abbot" => Self::ShaolinAbbot,
            "boss_crimson_lady" => Self::CrimsonLady,
            "npc_bandit_raider" => Self::BanditRaider,
            _ => return None,
        };
        Some((model, part))
    }

    pub(super) fn body(node: &str) -> Option<Self> {
        let (model, "BodyMesh") = Self::part(node)? else {
            return None;
        };
        Some(model)
    }

    pub(super) fn height(self) -> f32 {
        match self {
            Self::Zhang => 1.715,
            Self::Xingzhe | Self::Dugu => 1.790,
            Self::Su | Self::Jiansheng | Self::ShaolinAbbot => 1.760,
            Self::Zhan | Self::BanditRaider => 1.830,
            Self::Lin | Self::CrimsonLady => 1.625,
            Self::Hu | Self::Xiongba => 1.910,
        }
    }

    /// Local metres before actor scaling. Linwan and CrimsonLady share a deeper pelvic
    /// tilt than the other rigs. All frames match the canonical 27J GLB bind layout
    /// (`Jiansheng`/`ShaolinAbbot` == `Su`, `Dugu` == `Xingzhe`, `Xiongba` == `Hu`,
    /// `CrimsonLady` == `Lin`, `BanditRaider` == `Zhan`).
    pub(super) fn pelvis(self) -> Transform {
        let (y, z, pitch) = match self {
            Self::Zhang => (0.9150, -0.1087, -0.34706),
            Self::Xingzhe | Self::Dugu => (0.9440, -0.1175, -0.34563),
            Self::Su | Self::Jiansheng | Self::ShaolinAbbot => (0.9341, -0.1130, -0.3464),
            Self::Zhan | Self::BanditRaider => (0.9681, -0.1185, -0.3460),
            Self::Lin | Self::CrimsonLady => (0.840_114, -0.080_002, -0.567_371),
            Self::Hu | Self::Xiongba => (1.018_042, -0.124_654, -0.347_252),
        };
        Transform::from_xyz(0., y, z).with_rotation(Quat::from_rotation_x(pitch))
    }

    /// Flex the first knuckle about wrist Z from its own bind frame.
    pub(super) fn turn(self, left: bool, flex: f32) -> Quat {
        let side = if left { -1. } else { 1. };
        let [x, y, z, w] = match self {
            Self::Zhang => [-0.123_204, 0.176_767, 0.177_658, 0.960_214],
            Self::Xingzhe | Self::Dugu => [-0.121_958, 0.172_545, 0.173_243, 0.961_947],
            Self::Su | Self::Jiansheng | Self::ShaolinAbbot => {
                [-0.122_615, 0.174_765, 0.175_561, 0.961_042]
            }
            Self::Zhan | Self::BanditRaider => [-0.122_226, 0.173_447, 0.174_184, 0.961_580],
            Self::Lin | Self::CrimsonLady => [-0.129_879, 0.145_700, 0.171_739, 0.965_613],
            Self::Hu | Self::Xiongba => [-0.122_861, 0.176_044, 0.176_867, 0.960_537],
        };
        let rest = Quat::from_xyzw(x, y * side, z * side, w).normalize();
        Quat::from_rotation_z(side * flex) * rest
    }

    /// The five common meshes have ten expression tracks. Su, Zhang, Jiansheng, and
    /// ShaolinAbbot carry 6 expression surfaces, and Hu/Xiongba carry 7.
    pub(super) fn surfaces(self) -> usize {
        match self {
            Self::Zhang | Self::Su | Self::Jiansheng | Self::ShaolinAbbot => 6,
            Self::Hu | Self::Xiongba => 7,
            _ => 5,
        }
    }

    /// Eight signed coordinates follow any original hand channels.
    /// Count alone cannot distinguish an accessory from a face mesh.
    pub(super) fn profile(self, part: &str) -> Option<Range<usize>> {
        use Model::*;
        Some(match (self, part) {
            (Zhang | Xingzhe | Dugu, _) => return None,
            (_, "BodyMesh") => 12..20,
            (_, "LashesAndBrowsMesh")
            | (Su | Hu | Jiansheng | ShaolinAbbot | Xiongba, "SongFacialHair")
            | (Hu | Xiongba, "FacialStubbleMesh") => 10..18,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w23_fitted_models_cover_six_song_cast_plus_jiansheng_and_dugu_bosses() {
        for (actor, expected) in [
            ("merchant_zhang", Model::Zhang),
            ("hero_xingzhe", Model::Xingzhe),
            ("scholar_su", Model::Su),
            ("constable_zhan", Model::Zhan),
            ("heroine_linwan", Model::Lin),
            ("warlord_hu", Model::Hu),
            ("boss_jiansheng", Model::Jiansheng),
            ("boss_dugu", Model::Dugu),
        ] {
            let body = format!("song_{actor}_27j_BodyMesh");
            assert_eq!(Model::body(&body), Some(expected));
            assert_eq!(
                Model::part(&format!("song_{actor}_27j_OuterGarment")),
                Some((expected, "OuterGarment"))
            );
            assert!(expected.turn(true, 0.2).is_normalized());
        }
        // Exact W23-3 GLB bind-frame & morph parity: Jiansheng == Su, Dugu == Xingzhe!
        assert_eq!(Model::Jiansheng.height(), Model::Su.height());
        assert_eq!(Model::Jiansheng.pelvis(), Model::Su.pelvis());
        assert_eq!(
            Model::Jiansheng.turn(true, 0.25),
            Model::Su.turn(true, 0.25)
        );
        assert_eq!(Model::Jiansheng.surfaces(), Model::Su.surfaces());
        assert_eq!(Model::Jiansheng.profile("BodyMesh"), Some(12..20));
        assert_eq!(Model::Jiansheng.profile("LashesAndBrowsMesh"), Some(10..18));
        assert_eq!(Model::Jiansheng.profile("SongFacialHair"), Some(10..18));

        assert_eq!(Model::Dugu.height(), Model::Xingzhe.height());
        assert_eq!(Model::Dugu.pelvis(), Model::Xingzhe.pelvis());
        assert_eq!(
            Model::Dugu.turn(false, 0.25),
            Model::Xingzhe.turn(false, 0.25)
        );
        assert_eq!(Model::Dugu.surfaces(), Model::Xingzhe.surfaces());
        assert!(Model::Dugu.profile("BodyMesh").is_none());
    }

    #[test]
    fn w24_contract_b_boss_and_bandit_models_match_parent_skeletons_bit_for_bit() {
        let pairs = [
            ("boss_xiongba", Model::Xiongba, Model::Hu),
            ("boss_shaolin_abbot", Model::ShaolinAbbot, Model::Su),
            ("boss_crimson_lady", Model::CrimsonLady, Model::Lin),
            ("npc_bandit_raider", Model::BanditRaider, Model::Zhan),
        ];
        for (actor, model, parent) in pairs {
            assert_eq!(
                Model::body(&format!("song_{actor}_27j_BodyMesh")),
                Some(model)
            );
            assert_eq!(
                Model::part(&format!("song_{actor}_27j_OuterGarment")),
                Some((model, "OuterGarment"))
            );
            assert_eq!(model.height().to_bits(), parent.height().to_bits());
            assert_eq!(model.pelvis(), parent.pelvis());
            assert_eq!(model.turn(true, 0.35), parent.turn(true, 0.35));
            assert_eq!(model.turn(false, 0.35), parent.turn(false, 0.35));
            assert_eq!(model.surfaces(), parent.surfaces());
            for part in [
                "BodyMesh",
                "LashesAndBrowsMesh",
                "SongFacialHair",
                "FacialStubbleMesh",
                "OuterGarment",
            ] {
                assert_eq!(
                    model.profile(part),
                    parent.profile(part),
                    "profile mismatch for {actor} part {part}"
                );
            }
        }
    }
}
