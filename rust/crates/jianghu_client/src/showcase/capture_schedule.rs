//! A scripted tour with fixed camera cues needs no rehearsal simulation.
//! The director and the fast probe read the same indices, including bursts.
use super::ShowcaseKind;

pub(super) struct CaptureSchedule {
    stem: &'static str,
    first_number: usize,
    keys: &'static [u32],
    bursts: &'static [u32],
    // Named inserts preserve the numbers of published review frames.
    inserts: &'static [(u32, &'static str)],
}

const fn review(keys: &'static [u32]) -> CaptureSchedule {
    CaptureSchedule {
        stem: "view",
        first_number: 0,
        keys,
        bursts: &[],
        inserts: &[],
    }
}
const VIEWS: [u32; 20] = [
    21, 81, 124, 161, 181, 205, 239, 254, 284, 318, 337, 354, 370, 379, 391, 408, 428, 470, 541,
    622,
];
const fn second_exposures() -> [u32; VIEWS.len()] {
    let mut ticks = VIEWS;
    let mut i = 0;
    while i < ticks.len() {
        ticks[i] = ticks[i] * 2 + 1;
        i += 1;
    }
    ticks
}

pub(super) const COUNTER: CaptureSchedule = review(&VIEWS);
const STUDY: CaptureSchedule = review(&second_exposures());
const REVISIT: [u32; 20] = [
    STUDY.keys[0],
    STUDY.keys[1],
    STUDY.keys[2],
    323,
    385,
    477,
    555,
    624,
    676,
    777,
    816,
    849,
    872,
    884,
    898,
    909,
    931,
    1032,
    1095,
    1245,
];
pub(super) const RETURN: CaptureSchedule = review(&REVISIT);
pub(super) const PASSAGE: CaptureSchedule = review(&[
    32, 77, 174, 248, 282, 325, 394, 449, 527, 626, 687, 894, 1005, 1062, 1121, 1247,
]);
pub(super) const RESIDENT: CaptureSchedule =
    review(&[20, 55, 93, 130, 170, 207, 239, 267, 295, 364, 398, 438]);

pub(super) const TOUR: CaptureSchedule = CaptureSchedule {
    stem: "tour",
    first_number: 1,
    keys: &[
        45, 150, 265, 350, 475, 520, 670, 760, 895, 985, 1085, 1160, 1260, 1375, 1470, 1565, 1705,
        1770,
    ],
    bursts: &[],
    inserts: &[],
};

pub(super) const ODYSSEY: CaptureSchedule = CaptureSchedule {
    stem: "odyssey",
    first_number: 1,
    keys: &[
        65, 110, 160, 215, 290, 355, 445, 540, 660, 795, 930, 1065, 1200, 1335, 1455, 1560, 1675,
        1775,
    ],
    bursts: &[],
    inserts: &[],
};

pub(super) const COMBAT: CaptureSchedule = CaptureSchedule {
    stem: "sota_vfx",
    first_number: 0,
    keys: &[
        14, 84, 156, 218, 284, 352, 406, 468, 534, 596, 672, 742, 816, 892, 962, 1048, 1128, 1270,
        1350, 1422, 1504, 1574, 1676, 1764,
    ],
    bursts: &[34, 1654],
    inserts: &[],
};

pub(super) const BATTLE: CaptureSchedule = CaptureSchedule {
    stem: "battle",
    first_number: 1,
    keys: &[
        16, 92, 140, 208, 340, 405, 470, 535, 630, 705, 780, 854, 935, 954, 1292, 1364, 1584, 1780,
    ],
    bursts: &[10, 1766],
    inserts: &[],
};

pub(super) const CAST: CaptureSchedule = CaptureSchedule {
    stem: "m38",
    first_number: 0,
    keys: &[
        64, 104, 138, 196, 256, 336, 408, 476, 536, 612, 676, 748, 808, 896, 940, 1045,
    ],
    bursts: &[],
    inserts: &[(217, "m38_03b.png")],
};

pub(super) const SQUAD: CaptureSchedule = CaptureSchedule {
    stem: "m89",
    first_number: 0,
    keys: &[
        22, 71, 128, 186, 244, 302, 360, 418, 476, 534, 592, 650, 708, 766, 829, 882,
    ],
    bursts: &[],
    inserts: &[],
};

impl CaptureSchedule {
    pub fn keyframe(&self, frame: u32) -> Option<String> {
        if let Some(&(_, key)) = self.inserts.iter().find(|&&(f, _)| f == frame) {
            return Some(key.into());
        }
        let number = self.keys.binary_search(&frame).ok()? + self.first_number;
        Some(format!("{}_{number:02}.png", self.stem))
    }

    pub fn burst(&self, frame: u32) -> Option<String> {
        let number = self
            .bursts
            .iter()
            .position(|&start| (start..start + 3).contains(&frame))?;
        Some(format!("qa/burst_{number:02}/frame_{frame:04}.png"))
    }
}

/// None means the keyframes can depend on actual play, e.g. settling
/// at a destination in Living Day. Keep its rehearsal intact.
pub(crate) fn fixed_probe_frames(kind: ShowcaseKind) -> Option<Vec<u32>> {
    let plan = match kind {
        ShowcaseKind::LongExplorationOdyssey => TOUR,
        ShowcaseKind::HorizonOdyssey => ODYSSEY,
        ShowcaseKind::SotaCombatVfx => COMBAT,
        ShowcaseKind::BattleStyleStress => BATTLE,
        ShowcaseKind::ContinentCharactersM38 => CAST,
        ShowcaseKind::CompanionSquadM89 => SQUAD,
        ShowcaseKind::WestLakePassage => PASSAGE,
        ShowcaseKind::WestLakeResident => RESIDENT,
        ShowcaseKind::QinghePlay | ShowcaseKind::QingheReview => COUNTER,
        ShowcaseKind::QingheStudy => STUDY,
        ShowcaseKind::QingheReturn => RETURN,
        _ => return None,
    };
    let mut frames = plan.keys.to_vec();
    frames.extend(plan.inserts.iter().map(|&(f, _)| f));
    for &start in plan.bursts {
        frames.extend(start..start + 3);
    }
    frames.sort_unstable();
    frames.dedup();
    Some(frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::showcase::ShowcaseDirector;

    #[test]
    fn fixed_probe_plans_cover_exactly_the_live_directors_named_outputs() {
        let mut world =
            jianghu_sim::SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        for (kind, schedule) in [
            (ShowcaseKind::LongExplorationOdyssey, TOUR),
            (ShowcaseKind::HorizonOdyssey, ODYSSEY),
            (ShowcaseKind::SotaCombatVfx, COMBAT),
            (ShowcaseKind::ContinentCharactersM38, CAST),
            (ShowcaseKind::CompanionSquadM89, SQUAD),
            (ShowcaseKind::WestLakePassage, PASSAGE),
            (ShowcaseKind::WestLakeResident, RESIDENT),
            (ShowcaseKind::QinghePlay, COUNTER),
            (ShowcaseKind::QingheReview, COUNTER),
            (ShowcaseKind::QingheStudy, STUDY),
            (ShowcaseKind::QingheReturn, RETURN),
        ] {
            if kind == ShowcaseKind::WestLakePassage {
                crate::showcase::review::arrive_west_lake(&mut world);
            }
            if kind == ShowcaseKind::WestLakeResident {
                crate::showcase::review::arrive_for_resident(&mut world);
            }
            let mut director = ShowcaseDirector::new(kind);
            let mut actual = Vec::new();
            let mut count = 0;
            for frame in 0..director.total_frames {
                let step = director.evaluate(frame, &world);
                if let Some(&(_, key)) = schedule.inserts.iter().find(|&&(f, _)| f == frame) {
                    assert_eq!(step.keyframe_name.as_deref(), Some(key));
                } else if let Some(name) = &step.keyframe_name {
                    let number = count + schedule.first_number;
                    assert_eq!(name, &format!("{}_{number:02}.png", schedule.stem));
                    count += 1;
                }
                if step.keyframe_name.is_some() || director.pending_burst_relpath.is_some() {
                    actual.push(frame);
                }
            }
            assert_eq!(count, schedule.keys.len());
            assert_eq!(fixed_probe_frames(kind).unwrap(), actual);
        }
        assert_eq!(fixed_probe_frames(ShowcaseKind::LivingDayEcosystem), None);
        assert_eq!(fixed_probe_frames(ShowcaseKind::LocomotionStress), None);
    }
}
