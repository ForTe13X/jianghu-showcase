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
            Self::Xingzhe => 1.790,
            Self::Su => 1.760,
            Self::Zhan => 1.830,
            Self::Lin => 1.625,
            Self::Hu => 1.910,
        }
    }

    /// Local metres before actor scaling. Linwan has a deeper pelvic
    /// tilt than the other rigs. All six frames are checked against GLB.
    pub(super) fn pelvis(self) -> Transform {
        let (y, z, pitch) = match self {
            Self::Zhang => (0.9150, -0.1087, -0.34706),
            Self::Xingzhe => (0.9440, -0.1175, -0.34563),
            Self::Su => (0.9341, -0.1130, -0.3464),
            Self::Zhan => (0.9681, -0.1185, -0.3460),
            Self::Lin => (0.840_114, -0.080_002, -0.567_371),
            Self::Hu => (1.018_042, -0.124_654, -0.347_252),
        };
        Transform::from_xyz(0., y, z).with_rotation(Quat::from_rotation_x(pitch))
    }

    /// Flex the first knuckle about wrist Z from its own bind frame.
    pub(super) fn turn(self, left: bool, flex: f32) -> Quat {
        let side = if left { -1. } else { 1. };
        let [x, y, z, w] = match self {
            Self::Zhang => [-0.123_204, 0.176_767, 0.177_658, 0.960_214],
            Self::Xingzhe => [-0.121_958, 0.172_545, 0.173_243, 0.961_947],
            Self::Su => [-0.122_615, 0.174_765, 0.175_561, 0.961_042],
            Self::Zhan => [-0.122_226, 0.173_447, 0.174_184, 0.961_580],
            Self::Lin => [-0.129_879, 0.145_700, 0.171_739, 0.965_613],
            Self::Hu => [-0.122_861, 0.176_044, 0.176_867, 0.960_537],
        };
        let rest = Quat::from_xyzw(x, y * side, z * side, w).normalize();
        Quat::from_rotation_z(side * flex) * rest
    }

    /// The five common meshes have ten expression tracks. Su and Zhang have
    /// a beard, and Hu's beard and cheek whiskers arrive separately.
    pub(super) fn surfaces(self) -> usize {
        match self {
            Self::Zhang | Self::Su => 6,
            Self::Hu => 7,
            _ => 5,
        }
    }

    /// Eight signed coordinates follow any original hand channels.
    /// Count alone cannot distinguish an accessory from a face mesh.
    pub(super) fn profile(self, part: &str) -> Option<Range<usize>> {
        use Model::*;
        Some(match (self, part) {
            (Zhang | Xingzhe, _) => return None,
            (_, "BodyMesh") => 12..20,
            (_, "LashesAndBrowsMesh") | (Su | Hu, "SongFacialHair") | (Hu, "FacialStubbleMesh") => {
                10..18
            }
            _ => return None,
        })
    }
}
