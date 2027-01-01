//! Frame the party at the end of the simulated step, including the
//! arrival frame. A local view bearing stays continuous while poses move.
use super::{ArchVizPose, SimWorld, Vec3, m};
use crate::{companion_render::resolve_companion_member_y_m, framing::HeroView};
use jianghu_sim::{COMPANION_COUNT, CompanionId};

use super::super::{
    CinemaScopeState, Furnishing, ShowcaseDirector, ShowcaseStep, capture_schedule, review,
    stall_portrait,
};

impl ShowcaseDirector {
    /// Only the travel clock and the party choreography belong here. In
    /// particular, a change to the other tours must never start a duel,
    /// grant rage, board a festival boat or summon a spell on this road.
    pub(in crate::showcase) fn company_route(
        &mut self,
        f: u32,
        beat: usize,
        progress: f32,
        world: &SimWorld,
    ) -> ShowcaseStep {
        use jianghu_world::WorldRegionId::*;
        let mut step = review::review(f, capture_schedule::SQUAD, "");
        self.cinema_override = Some(CinemaScopeState {
            active: true,
            hud_clean: beat != 14,
            dof_focal_override: None,
            title_card: None,
        });
        self.anatomy_hud_override = None;
        step.day_number = match beat {
            0..=3 => 3,
            4..=5 => 10,
            6..=9 => 18,
            10..=12 => 25,
            _ => 31,
        };
        step.time_of_day = match f {
            0..=37 => 0.30,
            38..=267 => 0.28, // overridden at the individual demonstrations
            268..=279 => 0.36,
            280..=325 => 0.37,
            384..=441 | 616..=673 => 0.33,
            674..=731 => 0.34,
            732..=783 => 0.52,
            784..=839 => 0.41,
            840.. => 0.44,
            _ => 0.32,
        };
        step.intent.set_weather = Some(0);
        step.intent.travel_region = match f {
            // The four earlier moves and the Guangzhou arrival are
            // shared with the relic stops in the parent director.
            326 => Some(LuoyangLongmen),
            442 => Some(ChengduBrocade),
            500 => Some(DunhuangMogao),
            558 => Some(TaishanAscent),
            674 => Some(YanyunPass),
            732 => Some(LinanWestLake),
            _ => None,
        }
        .map(|region| region as u8);
        if f == 0 {
            step.teleport_mm = Some((-5_500, 6_200));
            step.teleport_floor = Some(0);
        }
        // Move off the exposed wayposts, then follow the market,
        // peony beds and pilgrims' terrace. No extra cuts or immunity.
        let stride = match f {
            269..=308 => (435, -750),
            327..=372 => (259, 966),
            373..=417 => (-925, 130),
            559..=600 => (120, 875),
            601..=635 => (900, 300),
            _ => (0, 0),
        };
        (step.intent.move_x, step.intent.move_z) = stride;
        (step.intent.aim_x, step.intent.aim_z) = stride;
        step.intent.jump_pressed = f == 578;
        step.archviz_pose = match beat {
            0 => stall_portrait(
                Furnishing::Feast,
                [-2.00 + 1.37 * progress, 2.68, 4.64],
                [0.42, 1.25],
                46.,
            ),
            15 => Some(ArchVizPose {
                eye_pos: [1_865.2 - 3.2 * progress, 6.4, 2_211.0 - 0.8 * progress],
                look_target: [1_851.5, 3.2, 2_196.0],
                fov_deg: 47.0,
            }),
            5..=14 => {
                // Request the lens in subject space. ShotAnchor fits
                // all four performers after the last tick at each cut.
                let root = HeroView::new(world, None).sole;
                Some(ArchVizPose {
                    eye_pos: (root + Vec3::new(0., 2.4, 5.)).to_array(),
                    look_target: (root + Vec3::Y).to_array(),
                    fov_deg: 48.,
                })
            }
            _ => None,
        };
        step
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Setting {
    Demonstration,
    March,
    Vault,
}

impl super::ShotAnchor {
    pub(in crate::showcase) fn direct_squad(
        beat: usize,
        progress: f32,
        step: &mut crate::showcase::ShowcaseStep,
    ) -> Self {
        use CompanionId::*;
        // Choose a bearing at the cut, then fit the actual performers
        // after the two simulation steps. Other tours retain their own
        // captions, stop coordinates and architecture cameras.
        let (partner, yaw, swing, rise) = match beat {
            1 => {
                step.teleport_mm = step.teleport_mm.map(|_| (-5_500, 7_400));
                step.intent.aim_x = -635;
                step.intent.aim_z = 772;
                (None, -1.55, 0.15, 0.26)
            }
            2 => {
                step.teleport_mm = step.teleport_mm.map(|_| (18_400, 23_400));
                // Look down over the lamp between the gate pillars so
                // Su's hands and strings stay in view during the turn.
                (Some(SuShusheng), -3.01, 0.14, 0.70)
            }
            3 => {
                step.teleport_mm = step.teleport_mm.map(|_| (-4_100, 16_200));
                (Some(LinWan), -1.18, 0.18, 0.33)
            }
            4 => {
                step.teleport_mm = None;
                (Some(ZhanButou), -0.22, 0.19, 0.20)
            }
            5..=14 => {
                // Track parallel to the colonnade along the quay.
                // Reverse across the group at the silk and desert stops.
                let (caption, bearing, arc, rise) = match beat {
                    5 => ("广州番坊 · 四人南下，转入市巷", 1.65, 0.08, 0.48),
                    6 => ("洛阳龙门 · 石窟前会合", 0.055, 0.10, 0.46),
                    7 => ("洛阳龙门 · 前后照应，沿路同行", 0.62, 0.13, 0.32),
                    8 => ("成都锦官 · 驿路相随", -0.98, 0.09, 0.48),
                    9 => ("河西敦煌 · 黄沙古道", -0.06, 0.13, 0.31),
                    10 => ("东岳泰山 · 纵身而起", 2.23, 0.11, 0.48),
                    11 => ("东岳泰山 · 过岭收队", 1.37, 0.13, 0.28),
                    12 => ("燕云雄关 · 边城重逢", -0.05, 0.13, 0.39),
                    13 => ("临安西湖 · 同游苏堤", 1.42, 0.13, 0.36),
                    _ => ("临安西湖 · 侠侣同行", -0.05, 0.13, 0.39),
                };
                step.caption = caption;
                step.controller_badge = None;
                (None, bearing - arc * 0.5, arc, rise)
            }
            _ => return Self::World,
        };
        if let Some(id) = partner {
            // Face the performer's actual station in the combo formation.
            let (x, z) = id.formation_offset_mm(jianghu_sim::SquadOrder::ComboStrike);
            step.intent.aim_x = (x / 2) as i16;
            step.intent.aim_z = (z / 2) as i16;
        }
        let (x, z) = (yaw + swing * progress).sin_cos();
        Self::Squad {
            partner,
            view: Vec3::new(x, rise, z),
            setting: match beat {
                1..=4 => Setting::Demonstration,
                10 => Setting::Vault,
                _ => Setting::March,
            },
        }
    }
}

// The two-tick camera samples the ordinary jump at 3.015 m. Reserve
// the full arc from the plaza floor, including the landing.
const VAULT_CLEARANCE: f32 = 3.06;

pub(super) fn frame(
    world: &SimWorld,
    partner: Option<CompanionId>,
    view: Vec3,
    setting: Setting,
    fov_deg: f32,
) -> ArchVizPose {
    let backward = view.normalize();
    let right = Vec3::new(view.z, 0., -view.x);
    let up = backward.cross(right);

    let mut hero = HeroView::new(world, None).sole;
    // Reserve the whole apex for this shot. Following the root as it
    // bobs would also move the three grounded performers in the picture.
    let (limit, lift) = match setting {
        Setting::Demonstration => (6., 0.),
        Setting::March => (12., 0.),
        Setting::Vault => {
            let floor = m(world
                .scene
                .ground_height_mm(world.player.x_mm, world.player.z_mm));
            let arc = (hero.y - floor).max(VAULT_CLEARANCE);
            hero.y = floor;
            (12., arc)
        }
    };
    let mut positions = [hero; COMPANION_COUNT + 1];
    let mut count = 1;
    for member in &world.companion_squad.members {
        if !member.recruited || partner.is_some_and(|id| id != member.id) {
            continue;
        }
        let pos = Vec3::new(
            m(member.x_mm),
            resolve_companion_member_y_m(world, member),
            m(member.z_mm),
        );
        // A companion who is still catching up or on another floor must
        // never pull the camera out of the scene.
        if member.region == world.active_region && pos.distance_squared(hero) <= limit * limit {
            positions[count] = pos;
            count += 1;
        }
    }
    let party = &positions[..count];
    let lo = party.iter().copied().fold(hero, Vec3::min);
    let hi = party.iter().copied().fold(hero + Vec3::Y * lift, Vec3::max);
    let look = (lo + hi) * 0.5 + Vec3::Y * 0.96;
    // Solve for the nearest eye distance that keeps both feet and heads
    // clear of the letterbox. Include shoulder width along both axes.
    let slope = (0.5 * fov_deg.to_radians()).tan();
    let mut distance = 3.15_f32;
    for (index, &base) in party.iter().enumerate() {
        let rise = if index == 0 { lift } else { 0. };
        for h in [-0.04, 1.94 + rise] {
            let offset = base + h * Vec3::Y - look;
            let horizontal = (offset.dot(right).abs() + 0.51) / (slope * (16. / 9.) * 0.86);
            let vertical = offset.dot(up).abs() / (slope * 0.727);
            distance = distance.max(offset.dot(backward) + horizontal.max(vertical) + 0.18);
        }
    }
    ArchVizPose {
        eye_pos: (look + backward * distance).to_array(),
        look_target: look.to_array(),
        fov_deg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::showcase::{ShowcaseDirector, ShowcaseKind};

    #[test]
    fn the_company_runs_its_own_cues_and_keeps_every_performer_in_frame() {
        use jianghu_sim::PlayerIntent;
        use jianghu_world::WorldRegionId::*;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = jianghu_core::ContentRegistry::load_from_repo(&root).unwrap();
        let mut world = SimWorld::new(42, 100_000, 96, &content);
        let mut apex = 0.0_f32;
        let mut film = ShowcaseDirector::new(ShowcaseKind::CompanionSquadM89);
        let mut orders = vec![];
        let mut regions = vec![];
        let mut cuts = vec![];
        for f in 0..film.total_frames {
            let step = film.evaluate(f, &world);
            let action = step.intent;
            assert!(!step.ensure_full_rage && !step.lock_on_target);
            assert_eq!(
                action,
                PlayerIntent {
                    move_x: action.move_x,
                    move_z: action.move_z,
                    aim_x: action.aim_x,
                    aim_z: action.aim_z,
                    travel_region: action.travel_region,
                    set_weather: Some(0),
                    companion_action: action.companion_action,
                    jump_pressed: f == 578,
                    ..PlayerIntent::default()
                },
                "foreign action at {f}"
            );
            if let Some(order) = action.companion_action {
                orders.push((f, order));
            }
            if let Some(region) = action.travel_region {
                regions.push((f, region));
            }
            if step.teleport_mm.is_some() {
                cuts.push(f);
            }
            world.set_solar_clock(step.day_number, step.time_of_day);
            step.apply_cut(film.kind, &mut world);
            let hp = world.player.hp;
            world.step(action);
            world.step(action.held_only());
            if (268..674).contains(&f) {
                assert!(world.player.hp >= hp, "ambushed on the road at {f}");
            }
            if (558..616).contains(&f) {
                let p = &world.player;
                apex = apex.max(m(
                    p.elevation_mm - world.scene.ground_height_mm(p.x_mm, p.z_mm)
                ));
            }
            if (38..856).contains(&f) {
                assert!(film.shot_anchor.tracks_hero());
                if f >= 268 {
                    assert!(matches!(
                        film.shot_anchor,
                        crate::showcase::shot::ShotAnchor::Squad {
                            partner: None,
                            setting: Setting::March | Setting::Vault,
                            ..
                        }
                    ));
                    assert_eq!(step.archviz_pose.unwrap().fov_deg, 48.);
                }
                let before = matches!(f, 38 | 94 | 152 | 210 | 558).then(|| world.state_hash());
                let pose = film.shot_anchor.resolve(step.archviz_pose.unwrap(), &world);
                if let Some(before) = before {
                    assert_eq!(world.state_hash(), before);
                }
                check_framing(f, pose, &world);
            } else {
                assert!(!film.shot_anchor.tracks_hero());
            }
        }
        assert!((3.0..=VAULT_CLEARANCE).contains(&apex));
        assert_eq!(
            orders,
            [
                (2, 30),
                (38, 11),
                (94, 12),
                (120, 21),
                (152, 12),
                (176, 20),
                (234, 22)
            ]
        );
        assert_eq!(
            regions,
            [
                (210, YanyunPass),
                (268, GuangzhouFanfang),
                (326, LuoyangLongmen),
                (442, ChengduBrocade),
                (500, DunhuangMogao),
                (558, TaishanAscent),
                (674, YanyunPass),
                (732, LinanWestLake)
            ]
            .map(|(f, r)| (f, r as u8))
        );
        assert_eq!(cuts, [0, 38, 94, 152]);
    }

    #[test]
    fn local_cuts_keep_the_order_and_the_cast_without_travel_or_new_recruits() {
        let world = || SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        let kind = ShowcaseKind::CompanionSquadM89;
        let mut director = ShowcaseDirector::new(kind);
        let mut sim = world();
        sim.companion_squad.members[2].recruited = false;
        let initial = sim.companion_squad.members[2].clone();
        for cut in [38, 94, 152] {
            let step = director.evaluate(cut, &sim);
            let order =
                jianghu_sim::SquadOrder::from_u8(step.intent.companion_action.unwrap() - 10);
            let prior = sim.companion_squad.order;
            assert!(step.apply_cut(kind, &mut sim));
            let sq = &sim.companion_squad;
            assert_eq!(sq.order, prior); // only step applies the order and its audio
            assert_eq!(sq.region_syncs_total, 0);
            assert_eq!(sq.recruited_count(), 2);
            for m in &sq.members[..2] {
                let (x, z) = m.id.formation_offset_mm(order);
                assert_eq!((m.x_mm, m.z_mm), (sim.player.x_mm + x, sim.player.z_mm + z));
                assert_eq!((m.vx_mm, m.vz_mm), (0, 0));
            }
            assert_eq!(sq.members[2].x_mm, initial.x_mm);
            assert_eq!(sq.members[2].z_mm, initial.z_mm);
            sim.step(step.intent);
            assert_eq!(sim.companion_squad.order, order);
        }

        let mut other = world();
        let mut inherited = ShowcaseDirector::new(ShowcaseKind::CulinaryMasteryM90);
        let original = other.companion_squad.members[0].x_mm;
        let step = director.evaluate(94, &other);
        step.apply_cut(inherited.kind, &mut other);
        assert_eq!(other.companion_squad.members[0].x_mm, original);
        inherited.evaluate(94, &other);
        assert!(!inherited.shot_anchor.tracks_hero());
    }

    fn check_framing(f: u32, pose: ArchVizPose, world: &SimWorld) {
        let lead = match f {
            94..=151 => Some(1),
            152..=209 => Some(0),
            210..=267 => Some(2),
            _ => None,
        };
        let eye = Vec3::from(pose.eye_pos);
        let forward = (Vec3::from(pose.look_target) - eye).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        let inside = |p: Vec3| {
            let v = p - eye;
            let half_height = v.dot(forward) * (0.5 * pose.fov_deg.to_radians()).tan();
            assert!(v.dot(up).abs() < half_height * 0.75, "frame {f}: {p:?}");
            assert!(v.dot(right).abs() < half_height * 1.60, "frame {f}: {p:?}");
        };
        // The close demonstrations reserve a wider separation. For
        // the four-person travel shots protect both passing shoulders
        // and at least 54 pixels between head centres at 1080p.
        let (space, angle) = if f < 268 {
            (1.20, 0.089)
        } else {
            (0.80, 0.045)
        };
        let mut subjects: Vec<(Vec3, f32)> = Vec::new();
        let mut who = |sole: Vec3| {
            inside(sole);
            inside(sole + Vec3::Y * 1.94);
            let head = sole + Vec3::Y * 1.60 - eye;
            let x = head.dot(right) / head.dot(forward);
            for &(other, screen_x) in &subjects {
                assert!(
                    sole.distance(other) > space,
                    "frame {f}: collapsed formation"
                );
                assert!((x - screen_x).abs() > angle, "frame {f}: overlapping heads");
            }
            subjects.push((sole, x));
        };
        who(HeroView::new(world, None).sole);
        for (i, mbr) in world.companion_squad.members.iter().enumerate() {
            if lead.is_none() || lead == Some(i) {
                who(Vec3::new(
                    m(mbr.x_mm),
                    resolve_companion_member_y_m(world, mbr),
                    m(mbr.z_mm),
                ));
            }
        }

        if (558..616).contains(&f) {
            let hero = HeroView::new(world, None).sole;
            let floor = m(world
                .scene
                .ground_height_mm(world.player.x_mm, world.player.z_mm));
            assert!((pose.look_target[1] - floor - 0.96 - VAULT_CLEARANCE * 0.5).abs() < 0.002);
            let foot = Vec3::new(hero.x, floor, hero.z);
            inside(foot);
            inside(foot + Vec3::Y * (VAULT_CLEARANCE + 1.94));
        }
    }
}
