//! Deterministic gameplay input choreography driving the 30-second M7 showcase video &
//! 16 keyframe visual-QA captures through `SimWorld::step(PlayerIntent)`.

use bevy::prelude::Resource;
use jianghu_sim::{PlayerIntent, SimWorld};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowcaseKind {
    CombatAndWorld,
    CrowdLodOverview,
    WeekLifeChronicle,
    QinggongAndMenpai,
    MenpaiAndCitadel,
}

#[derive(Clone, Debug)]
pub struct ShowcaseStep {
    pub intent: PlayerIntent,
    pub caption: &'static str,
    pub target_zoom: f32,
    pub target_orbit_rad: f32,
    pub time_of_day: f32,
    pub day_number: u16,
    pub camera_focus_override: Option<[f32; 2]>,
    pub teleport_mm: Option<(i32, i32)>,
    pub teleport_floor: Option<u8>,
    pub drawer_open: bool,
    pub drawer_tab: Option<u8>,
    pub ensure_full_rage: bool,
    pub keyframe_name: Option<String>,
}

#[derive(Resource)]
pub struct ShowcaseDirector {
    pub kind: ShowcaseKind,
    pub total_frames: u32,
    pub current_caption: &'static str,
    pub target_zoom: f32,
    pub target_orbit_rad: f32,
}

impl ShowcaseDirector {
    pub fn new(kind: ShowcaseKind) -> Self {
        let total_frames = match kind {
            ShowcaseKind::CombatAndWorld => 900,     // 30.0 s @ 30 fps
            ShowcaseKind::CrowdLodOverview => 150,   // 5.0 s @ 30 fps
            ShowcaseKind::WeekLifeChronicle => 1080, // 36.0 s @ 30 fps (cohesive 7-day 4-region Song odyssey)
            ShowcaseKind::QinggongAndMenpai => 720, // 24.0 s @ 30 fps (轻功屋脊破窗 + 武当仙山 + 汴京樊楼 + 丐帮天下无狗)
            ShowcaseKind::MenpaiAndCitadel => 900, // 30.0 s @ 30 fps (听风悬城立体雄关 + 飞龙在天/六脉/中冲/少商/北斗神兽/天下无狗)
        };
        let initial_caption = match kind {
            ShowcaseKind::WeekLifeChronicle => "第一日 · 清河早市 · 虹桥晨烟",
            ShowcaseKind::CrowdLodOverview => "人群远景 · 千六同屏 · 十万宋民",
            ShowcaseKind::CombatAndWorld => "一 · 清河晴昼 · 虹桥漕影",
            ShowcaseKind::QinggongAndMenpai => "一 · 轻功踏雪 · 飞檐走壁",
            ShowcaseKind::MenpaiAndCitadel => "一 · 听风悬城 · 瓮城玄铁关",
        };
        Self {
            kind,
            total_frames,
            current_caption: initial_caption,
            target_zoom: 1.24,
            target_orbit_rad: 0.0,
        }
    }

    pub fn evaluate(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let step = match self.kind {
            ShowcaseKind::CombatAndWorld => eval_combat_showcase(frame, world),
            ShowcaseKind::CrowdLodOverview => eval_crowd_showcase(frame),
            ShowcaseKind::WeekLifeChronicle => eval_week_life_showcase(frame, world),
            ShowcaseKind::QinggongAndMenpai => eval_qinggong_showcase(frame, world),
            ShowcaseKind::MenpaiAndCitadel => eval_citadel_menpai_showcase(frame, world),
        };
        self.current_caption = step.caption;
        self.target_zoom = step.target_zoom;
        self.target_orbit_rad = step.target_orbit_rad;
        step
    }
}

fn steer_to(world: &SimWorld, tx: i32, tz: i32) -> (i16, i16) {
    let dx = tx - world.player.x_mm;
    let dz = tz - world.player.z_mm;
    let dist = ((f64::from(dx) * f64::from(dx) + f64::from(dz) * f64::from(dz)).sqrt()).max(1.0);
    if dist < 280.0 {
        return (0, 0);
    }
    let scale = (dist / 900.0).min(1.0) * 1000.0;
    (
        ((f64::from(dx) / dist) * scale) as i16,
        ((f64::from(dz) / dist) * scale) as i16,
    )
}

fn aim_at(world: &SimWorld, tx: i32, tz: i32) -> (i16, i16) {
    let dx = tx - world.player.x_mm;
    let dz = tz - world.player.z_mm;
    let dist = ((f64::from(dx) * f64::from(dx) + f64::from(dz) * f64::from(dz)).sqrt()).max(1.0);
    (
        ((f64::from(dx) / dist) * 1000.0) as i16,
        ((f64::from(dz) / dist) * 1000.0) as i16,
    )
}

#[allow(clippy::too_many_lines)]
fn eval_combat_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let mut orbit = 0.0;
    let mut time_of_day = 0.0;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut drawer_open = false;
    let mut drawer_tab = None;
    let mut ensure_full_rage = false;
    let caption: &'static str;

    if f < 46 {
        caption = "一 · 清河晴昼 · 虹桥漕影";
        zoom = 1.28 - (f as f32 / 46.0) * 0.28;
        let (mx, mz) = steer_to(w, -1_600, 6_200);
        let (ax, az) = aim_at(w, 2_200, 5_600);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
    } else if f < 86 {
        caption = "二 · 破风刀 · 墨烟飞星";
        zoom = 0.88 - ((f - 46) as f32 / 40.0) * 0.06;
        let (mx, mz) = steer_to(w, -150, 5_850);
        let (ax, az) = aim_at(w, 2_400, 5_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((0, 0));
        intent.trigger_held = (50..74).contains(&f);
    } else if f < 146 {
        caption = "三 · 横扫千军 · 碧涡流萤";
        zoom = 0.88;
        let (mx, mz) = steer_to(w, 3_350, 5_850);
        let (ax, az) = aim_at(w, 4_600, 5_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_slot = Some(1);
        intent.trigger_held = (100..114).contains(&f);
    } else if f < 236 {
        caption = if f < 214 {
            "四 · 烈火拳 · 卷焰焚阵"
        } else {
            "五 · 断招寒霜 · 冰晶霜岚"
        };
        zoom = 0.88;
        let (mx, mz) = steer_to(w, -4_600, 6_100);
        let (ax, az) = aim_at(w, -8_800, 5_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f < 212 {
            intent.select_page_and_slot = Some((1, 0));
            intent.trigger_held = (186..206).contains(&f);
        } else {
            intent.select_page_and_slot = Some((1, 1));
            intent.trigger_held = (212..217).contains(&f);
        }
    } else if f < 296 {
        caption = "六 · 易装明火 · 竹海碎霜";
        zoom = 0.92;
        if f == 238 {
            intent.cycle_uniform = true;
        }
        let (mx, mz) = steer_to(w, -15_400, -3_200);
        let (ax, az) = aim_at(w, -19_800, -6_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 1));
        intent.dash_pressed = f == 240 || f == 256;
        intent.trigger_held = (264..280).contains(&f);
    } else if f < 366 {
        caption = "七 · 无缝剖切 · 听竹暗匣";
        zoom = 0.90;
        let target = if f < 332 {
            (-4_400, 2_200)
        } else {
            (-4_400, -2_800)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 2_400, -7_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((0, 0));
        intent.dash_pressed = f == 302 || f == 318 || f == 334;
    } else if f < 424 {
        caption = "八 · 堂内破器 · 尘雾四散";
        zoom = 0.84;
        let (mx, mz) = steer_to(w, -5_600, -5_400);
        let (ax, az) = aim_at(w, -7_800, -6_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f < 390 {
            intent.select_page_and_slot = Some((0, 0));
            intent.trigger_held = (368..380).contains(&f);
        } else {
            intent.select_page_and_slot = Some((0, 1));
            intent.trigger_held = (392..403).contains(&f);
        }
    } else if f < 524 {
        caption = "九 · 绝学 · 八卦万剑归宗";
        zoom = 0.98;
        if f == 462 {
            ensure_full_rage = true;
        }
        let target = if f < 454 {
            (-4_400, -1_000)
        } else {
            (-3_200, 5_400)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 2_200, 5_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((0, 0));
        intent.dash_pressed = f == 428 || f == 448;
        intent.trigger_ultimate = f == 490;
    } else if f < 580 {
        caption = "十 · 飞鱼官服 · 天雷枝裂";
        zoom = 0.96;
        if f == 526 {
            intent.cycle_uniform = true;
            intent.cycle_meridian = true;
        }
        let (ax, az) = aim_at(w, 5_600, 4_600);
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 2));
        intent.trigger_held = (536..554).contains(&f);
    } else if f < 626 {
        // Raid 1: Northeast Walled Stone Fortress (`伏牛山寨 · 黑风堡`)
        caption = "十一 · 孤堡秘境 · 伏牛黑风堡";
        if f == 580 {
            teleport_mm = Some((64_000, -56_200));
        }
        let (mx, mz) = steer_to(w, 64_000, -59_600);
        let (ax, az) = aim_at(w, 64_000, -63_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 0));
        intent.trigger_held = (596..613).contains(&f);
        zoom = 1.44;
        camera_focus_override = Some([64.0, -59.5]);
        time_of_day = 0.22;
    } else if f < 678 {
        // Raid 1b (M11): Walkable Cutaway Fortress Armory & War-Room (`黑风堡 · 军械议事厅`)
        // Cross east breach -> roof & south/east facades peel away -> blast `火药桶` powder keg
        // chain across `军械库 · 火药棚` against GPU-skinned `黑风铁匠 · 爆炎校尉`!
        caption = "十二 · 军械火棚 · 连爆校尉";
        if f == 626 {
            teleport_mm = Some((78_600, -59_500));
        }
        let (mx, mz) = steer_to(w, 82_200, -59_500);
        let (ax, az) = aim_at(w, 86_600, -59_600);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 0));
        intent.trigger_held = (636..647).contains(&f);
        zoom = 1.44;
        orbit = 0.04;
        camera_focus_override = Some([90.4, -59.5]);
        time_of_day = 0.34;
    } else if f < 748 {
        // Raid 2b (M10+M11): Seamless cutaway subterranean tomb wing (`昭陵地宫 · 秘藏偏殿`)
        // Walk west through carved stone archway -> ignite `玄宫火阵` ritual braziers with fire
        // strikes while clashing against GPU-skinned `石甲傀`, framed by 8 terracotta stone warriors.
        caption = "十三 · 玄宫火阵 · 燃灯破甲";
        if f == 678 {
            teleport_mm = Some((-78_600, -59_500));
        }
        if f < 712 {
            let (mx, mz) = steer_to(w, -84_600, -61_000);
            let (ax, az) = aim_at(w, -84_000, -63_600);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            intent.select_page_and_slot = Some((1, 0));
            intent.trigger_held = (690..702).contains(&f);
        } else {
            let (mx, mz) = steer_to(w, -86_000, -57_600);
            let (ax, az) = aim_at(w, -88_000, -59_500);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            intent.select_page_and_slot = Some((0, 1));
            intent.trigger_held = (714..725).contains(&f);
        }
        zoom = 1.44;
        orbit = 0.04;
        camera_focus_override = Some([-90.6, -59.5]);
        time_of_day = 0.62;
    } else if f < 792 {
        // Interactive `KeyC` Workbench — `战利藏器` (Tab 1): multi-stat inline compare + 3-slot save header
        caption = "十四 · 战利对比 · 多档归鞘";
        if f == 748 {
            intent.fuse_jades = true;
        }
        drawer_open = true;
        drawer_tab = Some(1);
        zoom = 1.44;
        camera_focus_override = Some([-90.6, -59.5]);
        time_of_day = 0.62;
    } else if f < 840 {
        caption = "十五 · 暮晖金影 · 栖霞荷池";
        if f == 792 {
            teleport_mm = Some((19_500, 29_800));
            intent.cycle_uniform = true;
        }
        let t = (f - 792) as f32 / 48.0;
        time_of_day = 0.40 + t * 0.28;
        let (mx, mz) = steer_to(w, 19_500, 32_600);
        intent.move_x = mx;
        intent.move_z = mz;
        zoom = 1.32;
        orbit = 0.08 + t * 0.12;
        camera_focus_override = Some([19.2, 32.8]);
    } else {
        caption = "十六 · 华灯夜市 · 虹桥泛舟";
        if f == 840 {
            teleport_mm = Some((-4_400, 17_800));
        }
        let t = (f - 840) as f32 / 59.0;
        time_of_day = 0.80 + t * 0.14;
        let (mx, mz) = steer_to(w, -4_400, 14_200);
        intent.move_x = mx;
        intent.move_z = mz;
        zoom = 1.18 + t * 0.72;
        orbit = 0.08 + t * 0.20;
        camera_focus_override = Some([-1.5 + t * 3.5, 13.5 - t * 2.5]);
    }

    const KEY_FRAMES: [u32; 16] = [
        10,  // key_00: Daylight establishing with minimalist Song-ink HUD & blossoms
        77,  // key_01: 破风刀 cleave + stretched slash sparks & ink smoke puffs
        117, // key_02: 横扫千军 emerald vortex + orbiting sparks, petals & ink smoke
        209, // key_03: 烈火拳 organic curl-warped roaring flame plumes + Bagua fire seal + ember storm
        220, // key_04: Delay-cancel 寒霜掌 fractured glacier crystal crests + creeping mist over caldera
        283, // key_05: 明火法袍 uniform + bamboo sea frost fracture
        358, // key_06: Cutaway 酒楼大堂 + glowing cobalt 听竹暗匣 chest
        406, // key_07: Indoor emerald-jade whirlwind + exploding dust smoke plumes
        503, // key_08: 绝学 · 万剑归宗 dual 512×512 Bagua runes + 18 sculpted diamond jian blades + sky streaks
        557, // key_09: 飞鱼官服 + 雷神印 Bagua thunder rune + branched dielectric forks
        595, // key_10: Raid 1 — 伏牛山寨 · 黑风堡 GPU-skinned boss `镇山虎` cone + vault seal + `火药桶` + east armory roof
        654, // key_11: Raid 1b (M11) — Cutaway `黑风堡 · 军械议事厅` chain-detonating powder keg inferno vs `爆炎校尉` + 6★ spire
        724, // key_12: Raid 2b (M11) — Cutaway `昭陵地宫 · 秘藏偏殿` `玄宫火阵` lit ritual brazier seals + `石甲傀` + HUD status chip
        772, // key_13: KeyC Workbench — `战利藏器` multi-stat inline compare + `档一/F5/F9` multi-slot save header
        814, // key_14: Golden sunset 栖霞园林 lotus pond & octagonal gazebo
        874, // key_15: Lantern-lit Song dusk panorama over arched Hongqiao bridge & cruising barge
    ];
    let keyframe_name = KEY_FRAMES
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("key_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number: 1,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        keyframe_name,
    }
}

fn eval_crowd_showcase(f: u32) -> ShowcaseStep {
    let t = (f as f32 / 149.0).clamp(0.0, 1.0);
    let zoom = 1.05 + t * 3.25;
    let orbit = t * 0.55;
    let caption = "人群远景 · 千六同屏 · 十万宋民";
    const KEYS: [u32; 4] = [10, 55, 105, 145];
    let keyframe_name = KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("crowd_{idx:02}.png"));
    ShowcaseStep {
        intent: PlayerIntent::default(),
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day: 0.0,
        day_number: 1,
        camera_focus_override: None,
        teleport_mm: None,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        keyframe_name,
    }
}

/// M12 7-Day Northern Song Character Life, Travel, Roaming & Micro-Zoned Architecture Chronicle
/// (`720` frames = `24.0 s @ 30 fps`, 12 keyframes `life_00.png`..`life_11.png`).
#[allow(clippy::too_many_lines)]
fn eval_week_life_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let mut orbit = 0.0;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let mut drawer_open = false;
    let mut drawer_tab = None;
    let ensure_full_rage = false;
    let caption: &'static str;

    if f < 55 {
        // Day 1 Dawn: Market street stroll past Hongqiao canal, barges with wakes & Song stalls
        caption = "第一日 · 清河早市 · 虹桥晨烟";
        day_number = 1;
        time_of_day = 0.04 + (f as f32 / 55.0) * 0.04;
        zoom = 1.24 - (f as f32 / 55.0) * 0.22;
        let (mx, mz) = steer_to(w, -4_400, 2_200);
        let (ax, az) = aim_at(w, -4_400, -2_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
    } else if f < 118 {
        // Day 1 Morning: Climb real timber stairs inside 2-storey `清河酒楼` (1F -> 2F `临江雅阁`)
        // & inspect Clue 0 (`泛黄漕运账簿` -> `清河漕运奇案 1/3`)!
        caption = "第一日 · 酒楼登阁 · 勘察账簿";
        day_number = 1;
        time_of_day = 0.09;
        zoom = 0.94;
        if f == 55 {
            teleport_mm = Some((-6_000, -11_150));
            teleport_floor = Some(0);
        } else if f == 86 {
            teleport_mm = Some((-6_400, -8_600));
            teleport_floor = Some(1);
        }
        let target = if f < 86 {
            (-1_800, -11_150) // climb timber stairs (+X) onto 2F
        } else {
            (-7_000, -8_800) // walk cleanly to Clue 0 lectern
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, -7_200, -8_800);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 95; // Inspect Clue 0 (`清河漕运奇案 1/3`)!
        camera_focus_override = Some([-4.0, -6.4]);
    } else if f < 160 {
        // Day 1 Dusk Lodging: Walk into `二楼 · 客栈卧房` beside carved canopy `InnBed`s -> lodge overnight (`安枕养神`)!
        caption = "第一日 · 二楼客舍 · 安枕养神";
        day_number = 1;
        time_of_day = 0.12;
        zoom = 0.92;
        if f == 124 {
            teleport_mm = Some((1_200, -7_600));
            teleport_floor = Some(1);
        }
        let (mx, mz) = steer_to(w, 1_400, -8_400);
        let (ax, az) = aim_at(w, 1_400, -9_800);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 155; // Lodge overnight at 2F InnBed -> +1 night, rest buff!
        camera_focus_override = Some([1.2, -7.2]);
    } else if f < 248 {
        // Day 2 Morning (Region 2): Post-station travel to `西山药谷` -> forage `野山参`/`紫云灵芝`
        // & inspect ancient temple Clue 3 (`幽篁断碑残铭` -> `昭陵秘钥考据 1/3`)!
        caption = "第二日 · 西山药谷 · 采药寻铭";
        day_number = 2;
        time_of_day = 0.14;
        zoom = 1.16;
        orbit = -0.10;
        if f == 160 {
            intent.travel_region = Some(1); // WorldRegionId::HerbValley (`西山采药驿`)
        } else if f == 220 {
            teleport_mm = Some((-29_400, -14_200));
            teleport_floor = Some(0);
        }
        let target = if f < 200 {
            (-29_200, -8_600) // Forage `野山参`
        } else if f < 220 {
            (-27_800, -8_800) // Forage `紫云灵芝`
        } else {
            (-29_500, -15_500) // Inspect Clue 3 (`幽篁断碑残铭`) beside shrine brazier
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, target.0, target.1 - 600);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 194 || f == 213 || f == 238;
        camera_focus_override = if f < 220 {
            Some([-28.6, -8.4])
        } else {
            Some([-29.5, -16.8])
        };
    } else if f < 320 {
        // Day 2 Afternoon: *Never Too Small* 3-zone cutaway `回春堂药坊` — regional arbitrage herb sale + brew `灵芝回春散`!
        caption = "第二日 · 回春药坊 · 售药炼丹";
        day_number = 2;
        time_of_day = 0.18;
        zoom = 0.88;
        orbit = -0.44;
        if f == 248 {
            teleport_mm = Some((28_500, -1_400));
            teleport_floor = Some(0);
        }
        let (mx, mz) = steer_to(w, 27_200, -5_600);
        let (ax, az) = aim_at(w, 27_500, -9_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f == 290 {
            intent.sell_material = Some(2); // Sell freshly gathered PurpleReishi at Qinghe premium!
        }
        if f == 298 {
            intent.cook_recipe = Some(2); // Brew `灵芝回春散` -> +meal buff & golden steam!
        }
        camera_focus_override = Some([28.5, -6.8]);
    } else if f < 460 {
        // Day 3 Noon (Region 3): Post-station ferry to `南岸渔港 · 碧波苇荡` -> gather `汴河青鲤` on pier,
        // inspect wharf Clue 1 (`沉船焦木货单` -> `清河漕运奇案 2/3`), & cook `清蒸汴河鲤`!
        caption = "第三日 · 碧波渔港 · 捕鲤勘证";
        day_number = 3;
        let t = (f - 320) as f32 / 140.0;
        time_of_day = 0.24 + t * 0.10;
        zoom = 1.22;
        orbit = 0.02 + t * 0.06;
        if f == 320 {
            intent.travel_region = Some(2); // WorldRegionId::SouthFishery (`碧波渔港渡口`)
        } else if f == 356 {
            teleport_mm = Some((50_400, 18_800));
            teleport_floor = Some(0);
        }
        let target = if f < 382 {
            (50_200, 18_400) // Gather `汴河青鲤` on timber jetty
        } else {
            (52_000, 21_200) // Inspect Clue 1 (`沉船焦木货单`) on flagstone quay
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, target.0, target.1 - 500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 370 || f == 428; // Gather carp -> inspect wharf clue!
        if f == 444 {
            intent.cook_recipe = Some(0); // Cook `清蒸汴河鲤`!
        }
        camera_focus_override = Some([54.8, 21.6]);
    } else if f < 515 {
        // Day 4 Morning: *Never Too Small* 3-zone cutaway `六扇门巡亭` (switch uniform to `明火法袍`)
        caption = "第四日 · 六扇巡亭 · 审讯暗库";
        day_number = 4;
        time_of_day = 0.28;
        zoom = 0.86;
        orbit = -0.22;
        if f == 460 {
            teleport_mm = Some((15_000, -1_400));
            teleport_floor = Some(0);
            intent.cycle_uniform = true; // 行者布衣 -> 明火法袍
        }
        let target = if f < 484 {
            (13_300, -4_800)
        } else {
            (13_200, -7_500)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 12_900, -9_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        camera_focus_override = Some([15.0, -6.5]);
    } else if f < 590 {
        // Day 4 Afternoon: 2-zone cutaway `玄铁打铁铺` (chimney smoke!) — Ore-Enhanced `4★–6★` Forging & `X 熔炼`
        caption = "第四日 · 玄铁打铁铺 · 精矿锻兵";
        day_number = 4;
        time_of_day = 0.34;
        zoom = 0.86;
        if f == 515 {
            teleport_mm = Some((38_100, -1_200));
            teleport_floor = Some(0);
        }
        let target = if f < 550 {
            (37_600, -6_000)
        } else {
            (40_100, -6_000)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 36_400, -8_800);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f == 554 {
            intent.ore_forge_slot = Some(0); // M15 Ore-Enhanced 4★–6★ Master Forging!
        }
        if f == 566 {
            intent.salvage_stash_idx = Some(0); // Smelt spare stash gear!
        }
        camera_focus_override = Some([38.1, -6.6]);
    } else if f < 710 {
        // Day 5 Sunset: 3-Storey *Heyuan* Scholar Compound `栖霞书院 · 藏经合院` (1F -> 2F -> 3F `栖霞观星台`)
        // Inspect Clue 2 (`旧志河道暗图`) -> `【悬案告破 · 清河漕运奇案】` (3/3 + 1200文 + 传世玉玺)!
        caption = "第五日 · 栖霞合院 · 登阁破案";
        day_number = 5;
        let t = (f - 590) as f32 / 120.0;
        time_of_day = 0.42 + t * 0.14;
        zoom = 1.22;
        orbit = 0.04 + t * 0.08;
        if f == 590 {
            teleport_mm = Some((22_200, 56_100));
            teleport_floor = Some(0);
            intent.cycle_uniform = true; // 明火法袍 -> 飞鱼官服
        } else if f == 622 {
            teleport_mm = Some((17_200, 56_300));
            teleport_floor = Some(1);
        } else if f == 656 {
            teleport_mm = Some((14_200, 58_600));
            teleport_floor = Some(2);
        }
        let target = if f < 622 {
            (26_200, 56_100) // climb Stair 1 (1F -> 2F)
        } else if f < 656 {
            (13_000, 56_300) // climb Stair 2 (2F -> 3F)
        } else if f < 686 {
            (15_800, 59_800) // inspect Clue 2 (`旧志河道暗图`) -> solves Case 0 (3/3)!
        } else {
            (18_400, 59_800) // overlook sunset lotus garden from 3F tea terrace
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 19_500, 52_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 678; // 【悬案告破 · 清河漕运奇案】!
        camera_focus_override = Some([19.5, 58.6]);
    } else if f < 792 {
        // Day 6 Dusk (Region 4 Megaproject): `黑风暗窟 · 连环迷宫` — zigzag powder-keg trap blast,
        // then pull BOTH mechanical bronze levers (`北廊青龙掣` + `南轩白虎掣`) to retract iron portcullis!
        caption = "第六日 · 五折迷宫 · 破掣开闸";
        day_number = 6;
        time_of_day = 0.56;
        zoom = 1.54;
        orbit = 0.04;
        if f == 710 {
            teleport_mm = Some((-44_600, -31_000));
            teleport_floor = Some(0);
            intent.cycle_uniform = true; // 飞鱼官服 -> 栖霞青衫
        } else if f == 768 {
            teleport_mm = Some((-59_200, -35_800));
        } else if f == 780 {
            teleport_mm = Some((-58_400, -22_000));
        }
        let target = if f < 728 {
            (-47_200, -35_200)
        } else if f < 768 {
            (-51_200, -35_500)
        } else if f < 780 {
            (-59_400, -35_800)
        } else {
            (-58_500, -22_000)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, -52_400, -37_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 0));
        intent.trigger_held = (740..754).contains(&f);
        intent.interact_pressed = f == 774 || f == 786; // Pull both levers (`机关 2/2`) -> unlock iron portcullis!
        camera_focus_override = Some([-56.0, -30.0]);
    } else if f < 860 {
        // Day 6 Vault Duel: Cross unlocked iron portcullis into `绝壁密室 · 暗窟金库` vs `黑风密探·鬼影校尉`
        caption = "第六日 · 暗窟金库 · 雷破鬼影";
        day_number = 6;
        time_of_day = 0.62;
        zoom = 1.54;
        orbit = 0.04;
        if f == 792 {
            teleport_mm = Some((-62_200, -30_000));
        }
        let (mx, mz) = steer_to(w, -63_400, -30_000);
        let (ax, az) = aim_at(w, -65_000, -30_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f < 808 {
            intent.select_page_and_slot = Some((0, 1));
            intent.trigger_held = (796..806).contains(&f);
        } else {
            intent.select_page_and_slot = Some((1, 2)); // 雷神印 sky lightning strike!
            intent.trigger_held = (810..822).contains(&f);
        }
        camera_focus_override = Some([-56.0, -30.0]);
    } else if f < 910 {
        // Day 6 Triumph: Claim 9th `6★ 传世` chest `绝壁密藏金匣` inside unlocked inner vault!
        caption = "第六日 · 密室夺珍 · 绝壁金匣";
        day_number = 6;
        time_of_day = 0.66;
        zoom = 1.24;
        orbit = 0.04;
        let (mx, mz) = steer_to(w, -65_000, -30_000);
        let (ax, az) = aim_at(w, -66_200, -30_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 890;
        camera_focus_override = Some([-60.5, -30.0]);
    } else if f < 1005 {
        // Day 7 Evening: Return to lantern-lit Hongqiao -> open 5-Tab `KeyC` Workbench (`行旅市井`)
        // displaying the unbroken 7-day ledger: solved case 3/3, trade profit, cooked dishes & lodging!
        caption = "第七日 · 行旅市井 · 满载归鞘";
        day_number = 7;
        time_of_day = 0.84;
        zoom = 1.20;
        if f == 910 {
            teleport_mm = Some((-4_400, 21_400));
            teleport_floor = Some(0);
        }
        let (mx, mz) = steer_to(w, -4_400, 20_600);
        intent.move_x = mx;
        intent.move_z = mz;
        drawer_open = f >= 934;
        drawer_tab = Some(4); // 5th tab: `行旅市井`
        camera_focus_override = Some([-2.0, 14.5]);
    } else {
        // Day 7 Night Finale: Sweeping lantern-lit Song night-market panorama over Hongqiao canal
        caption = "第七日 · 华灯夜市 · 烟火清河";
        day_number = 7;
        let t = (f - 1005) as f32 / 74.0;
        time_of_day = 0.86 + t * 0.11;
        let (mx, mz) = steer_to(w, -4_400, 21_200);
        intent.move_x = mx;
        intent.move_z = mz;
        zoom = 1.18 + t * 0.72;
        orbit = 0.08 + t * 0.22;
        camera_focus_override = Some([-1.5 + t * 3.8, 13.5 - t * 2.6]);
    }

    const LIFE_KEYS: [u32; 16] = [
        20,   // life_00: Day 1 — Dawning Qinghe market & Hongqiao canal barges
        97,   // life_01: Day 1 — 2F `清河酒楼 · 临江雅阁` inspecting Clue 0 (`清河漕运奇案 1/3`)
        152,  // life_02: Day 1 — 2F `客栈卧房` beside canopy `InnBed` (`安枕养神` prompt)
        197,  // life_03: Day 2 — Region 2 `西山药谷` foraging `野山参` herb terrace
        240,  // life_04: Day 2 — `西山药谷 · 幽篁古刹` inspecting Clue 3 (`昭陵秘钥考据 1/3`)
        304, // life_05: Day 2 — 3-zone cutaway `回春堂药坊` regional herb sale + brewing `灵芝回春散`
        373, // life_06: Day 3 — Region 3 `南岸渔港 · 碧波苇荡` gathering `汴河青鲤` + barge wakes
        432, // life_07: Day 3 — `南岸渔港` wharf Clue 1 (`清河漕运奇案 2/3`) + cooking `清蒸汴河鲤`
        496, // life_08: Day 4 — 3-zone cutaway `六扇门巡亭` duty hall & weapons archive
        572, // life_09: Day 4 — 2-zone cutaway `玄铁打铁铺` chimney smoke + Ore-Enhanced 4★–6★ forge
        681, // life_10: Day 5 — 3-storey `栖霞书院 · 观星台` Clue 2 -> `【悬案告破 · 清河漕运奇案】`!
        758, // life_11: Day 6 — `黑风暗窟 · 连环迷宫` locked iron portcullis + crimson levers + keg blast
        825, // life_12: Day 6 — Unlocked portcullis (`闸门已启` jade orbs) vault lightning duel vs `鬼影校尉`
        894, // life_13: Day 6 — Claiming 9th `6★ 传世` chest `绝壁密藏金匣` golden burst
        972, // life_14: Day 7 — 5-Tab `KeyC` Workbench (`行旅市井`) full unbroken 7-day ledger
        1056, // life_15: Day 7 — Lantern-lit Hongqiao night-market & illuminated Song dusk panorama
    ];
    let keyframe_name = LIFE_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("life_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        keyframe_name,
    }
}

/// M20 24-second (720-frame @ 30 fps) showcase:
/// 1. `轻功 · 踏雪无痕` rooftop leaping & ridge sprinting over `清河酒楼`
/// 2. Mid-air `轻功破窗` shattering glowing 2F carved lattice windows into interior cutaways
/// 3. Region 5 `武当山 · 紫霄仙观` multi-tier mountain sect ascent with `栖霞青衫 · 梯云纵`, waterfalls & `10.8 m` summit
/// 4. Region 6 `汴京御街 · 樊楼坊市` imperial metropolis sky-bridge parkour & 3F high-rise window breach
/// 5. Iconic `丐帮绝学 · 天下无狗` 3D ground-roaring Spirit Dragons AoE in sunset Bianjing & lantern-lit dusk Qinghe!
#[allow(clippy::too_many_lines)]
fn eval_qinggong_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let mut day_number = 1u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let ensure_full_rage = false;

    if f < 108 {
        // Beat 1: `清河镇 · 踏雪无痕` multi-jump onto `清河酒楼` sweeping barrel-tile rooftop & ridge sprint!
        // Approach west eaves (`x = -11.4 m`, clear of 2F breach window at `x = -4.4 m`), rise above `6.6 m`, then sprint east along ridge!
        caption = "一 · 轻功踏雪 · 飞檐走壁";
        time_of_day = 0.06;
        zoom = 1.24;
        orbit = -0.08 + (f as f32 / 108.0) * 0.14;
        if f == 0 {
            teleport_mm = Some((-11_400, 2_800));
            teleport_floor = Some(0);
        }
        let target = if f < 46 {
            (-11_400, -5_600)
        } else {
            (2_400, -5_600)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = mx;
        intent.aim_z = mz;
        intent.jump_pressed = matches!(f, 4 | 14 | 25);
    } else if f < 198 {
        // Beat 2: Mid-air `轻功破窗` smashing straight through `清河酒楼` 2F glowing carved lattice window (`id=0`, `-4.4, 0.5, y=3.5 m`)!
        caption = "二 · 轻功破窗 · 飞入二楼雅阁";
        time_of_day = 0.12;
        zoom = 1.06;
        orbit = 0.06;
        if f == 108 {
            teleport_mm = Some((-4_400, 3_300));
            teleport_floor = Some(0);
        }
        let target = if f < 156 {
            (-4_400, -3_200)
        } else {
            (-7_600, -5_200)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        intent.jump_pressed = f == 116;
    } else if f < 390 {
        // Beat 3: Region 5 `武当山 · 紫霄仙观` mountain sect climb (`栖霞青衫 · 梯云纵` 3-step cloud ladder!)
        day_number = 2;
        time_of_day = 0.10;
        if f == 198 {
            intent.cycle_uniform = true; // 0 -> 1 (`明火法袍`)
            intent.travel_region = Some(4); // Region 5: `武当山`
        } else if f == 200 {
            intent.cycle_uniform = true; // 1 -> 2 (`栖霞青衫` -> `梯云纵` 3-step cloud ladder!)
        }
        if f < 268 {
            caption = "三 · 武当山门 · 梯云纵凌崖飞瀑";
            zoom = 1.38;
            orbit = -0.10;
            if f == 202 {
                teleport_mm = Some((-104_000, 121_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -106_000, 102_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 218 | 228 | 238);
            camera_focus_override = Some([-105.5, 104.0]);
        } else if f < 332 {
            caption = "四 · 武当紫霄 · 太极演武云台";
            zoom = 1.32;
            orbit = 0.04;
            if f == 268 {
                teleport_mm = Some((-114_000, 96_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -115_000, 82_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 276 | 286);
        } else {
            caption = "五 · 武当金顶 · 紫霄真武大殿";
            zoom = 1.24;
            orbit = 0.10;
            if f == 332 {
                teleport_mm = Some((-116_000, 74_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -116_000, 62_200);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
        }
    } else if f < 570 {
        // Beat 4: Region 6 `汴京御街 · 樊楼坊市` Imperial Metropolis (`飞鱼官服 · 飞鱼掠影` + 3F high-rise breach!)
        day_number = 3;
        time_of_day = 0.24;
        if f == 390 {
            intent.travel_region = Some(5); // Region 6: `汴京御街`
            intent.cycle_uniform = true; // 2 -> 3 (`飞鱼官服` -> `飞鱼掠影` +44% rooftop sprint!)
        }
        if f < 458 {
            caption = "六 · 汴京御街 · 飞桥天街大都";
            zoom = 1.44;
            orbit = -0.10;
            if f == 394 {
                teleport_mm = Some((111_000, 114_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, 111_000, 93_500);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 418 | 428);
        } else if f < 504 {
            caption = "七 · 飞鱼掠影 · 汴京高楼跃檐";
            zoom = 1.38;
            orbit = 0.08;
            if f == 458 {
                teleport_mm = Some((115_500, 93_500));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, 126_000, 81_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 464 | 474);
        } else {
            // High-rise 3F Window Breach straight into `汴京 · 樊楼 · 三层 · 摘星御宴台` (East window `id=3` @ `100_800, 81_000, y=6_950`)!
            caption = "八 · 樊楼三层 · 凌空破窗入阁";
            zoom = 1.12;
            orbit = 0.06;
            if f == 504 {
                teleport_mm = Some((103_400, 91_800));
                teleport_floor = Some(0);
            }
            let target = if f < 524 {
                (102_800, 81_000)
            } else {
                (94_500, 81_000)
            };
            let (mx, mz) = steer_to(w, target.0, target.1);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = -1000;
            intent.aim_z = 0;
            intent.jump_pressed = matches!(f, 524 | 532);
        }
    } else if f < 648 {
        // Beat 5a: ASTONISHING `丐帮绝学 · 天下无狗` in Golden-Sunset `汴京御街` Imperial Plaza!!
        caption = "九 · 丐帮绝学 · 天下无狗 · 苍龙破地";
        day_number = 3;
        time_of_day = 0.44;
        zoom = 1.32;
        orbit = -0.10 + ((f - 570) as f32 / 78.0) * 0.24;
        if f == 570 {
            teleport_mm = Some((111_000, 99_500));
            teleport_floor = Some(0);
        }
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 576 {
            intent.cast_menpai_skill = Some(0); // Unleash `丐帮 · 天下无狗`!
        }
        camera_focus_override = Some([111.0, 99.5]);
    } else {
        // Beat 5b: Dramatic Song Lantern-Dusk `丐帮 · 天下无狗` Finale at `清河 · 虹桥长街`!!
        caption = "十 · 华灯暮色 · 苍龙啸地 · 天下无狗";
        day_number = 3;
        time_of_day = 0.88;
        zoom = 1.28;
        orbit = 0.06 + ((f - 648) as f32 / 72.0) * 0.20;
        if f == 648 {
            teleport_mm = Some((-4_400, 7_600));
            teleport_floor = Some(0);
        }
        let (mx, mz) = steer_to(w, -4_400, 7_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 670 {
            intent.cast_menpai_skill = Some(0); // Cooldown ready (188 ticks > 150) -> Second Dragon AoE in lantern dusk!
        }
        camera_focus_override = Some([-4.4, 7.2]);
    }

    const QG_KEYS: [u32; 12] = [
        28,  // qg_00: Mid-air `轻功 · 踏雪无痕` cloud-leap soaring above `清河酒楼` eaves
        78,  // qg_01: Sprinting across `清河酒楼` barrel-tile rooftop ridge (`飞檐屋脊`)
        127, // qg_02: Instant of `轻功破窗` shattering 2F glowing lattice window with flying splinters
        172, // qg_03: Cutaway inside `清河酒楼 · 二楼 · 临江雅阁` after breaching window
        244, // qg_04: `武当山` cliff climb with `栖霞青衫 · 梯云纵`, stone stairways & gleaming waterfall
        310, // qg_05: `武当 · 紫霄演武台` (`7.4 m` Taiji cliff terrace + Taoist sword disciples)
        374, // qg_06: `金顶 · 紫霄大殿` (`10.8 m` mountain sect summit sanctuary interior!)
        432, // qg_07: `汴京御街` grand imperial avenue & `御街飞桥檐廊` sky-bridge leap
        482, // qg_08: `飞鱼掠影` high-altitude parkour atop `金明绸缎阁` metropolitan skyline roof
        554, // qg_09: High-rise 3F window breach inside `汴京 · 樊楼 · 三层 · 摘星御宴台` cutaway!
        594, // qg_10: Sunset `丐帮 · 天下无狗` in `汴京御街` — 5 colossal 3D dragons roaring through ground!
        688, // qg_11: Lantern-dusk `丐帮 · 天下无狗` finale at `清河虹桥` — blazing emerald-gold 3D dragons!
    ];
    let keyframe_name = QG_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("qg_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage,
        keyframe_name,
    }
}

/// M21–M23 dedicated 30-second (`900` frames @ 30 fps, `4×4` 16 keyframes `mc_00..mc_15`)
/// showcase highlighting:
/// - **Stormveil-Inspired Vertical Interconnected Northern Song Citadel (`听风悬城 · 绝壁雄关`)**:
///   sealed barbican main gate -> Route B west cliff flank (`2.4 m`) -> crenellated `4.6 m` curtain-wall
///   battlements -> overhead `瓮城飞桥箭道` sky-rampart overlooking barbican kill-box -> pulling one-way
///   shortcut winch lever (`瓮城绞盘掣`) -> `轻功破窗` into elevated 3-storey cutaway inner keep (`听风主堡`) ->
///   `8.4 m` Citadel Summit Boss Arena (`听风绝顶 · 啸天校场`) vs `镇关铁帅 · 独孤啸天`!
/// - **All 6 Classic Retro Wuxia MMORPG + Action-Shooter Menpai Skills**:
///   `丐帮 · 飞龙在天` (twin orbiting 3D dragon sentries), `大理天龙 · 六脉神剑` (continuous move-and-fire
///   meridian wave shooter), `中冲剑` (16 m piercing Qi bazooka cannon), `少商剑` (sleek low-profile control
///   pulse), `武当星宿 · 北斗神兽天象阵` (Big Dipper astrology chart + 3D translucent mythic guardian + sky
///   swords), & `丐帮 · 天下无狗` twilight summit finale!
#[allow(clippy::too_many_lines)]
fn eval_citadel_menpai_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let caption: &'static str;

    if f < 110 {
        // Act 1: Stormveil Arrival at `听风关驿` -> Sealed Gatehouse -> Route B West Cliff Flank
        day_number = 1;
        time_of_day = 0.14;
        if f == 0 {
            intent.travel_region = Some(6); // Region 7: `听风悬城`
            intent.cycle_uniform = true; // Switch to `栖霞青衫` (`梯云纵` 3 mid-air leaps)
        }
        if f < 56 {
            caption = "一 · 听风悬城 · 瓮城玄铁正门";
            zoom = 1.48 - (f as f32 / 56.0) * 0.18;
            orbit = -0.10 + (f as f32 / 56.0) * 0.14;
            let (mx, mz) = steer_to(w, -124_000, -83_600);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = -1000;
            camera_focus_override = Some([-124.0, -90.0]);
        } else {
            caption = "二 · 绕道西崖 · 绝壁暗道潜行";
            zoom = 1.24;
            orbit = 0.08;
            if f == 56 {
                teleport_mm = Some((-146_000, -73_600));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -146_000, -85_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
        }
    } else if f < 244 {
        // Act 2: `4.6 m` Crenellated Curtain-Wall Battlements -> Overhead Sky-Rampart Bridge -> One-Way Shortcut Winch!
        day_number = 1;
        time_of_day = 0.19;
        if f < 166 {
            caption = "三 · 西城马道 · 悬崖雉堞巡城";
            zoom = 1.22;
            orbit = 0.04;
            let (mx, mz) = steer_to(w, -146_000, -96_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
        } else if f < 204 {
            caption = "四 · 瓮城飞桥 · 俯瞰铁关火药阵";
            zoom = 1.36;
            orbit = -0.06;
            if f == 166 {
                teleport_mm = Some((-137_000, -88_700));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -124_200, -88_700);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 1000;
            intent.aim_z = 0;
            camera_focus_override = Some([-125.0, -90.0]);
        } else {
            caption = "五 · 雄关捷径 · 扳动瓮城绞盘掣";
            zoom = 1.34;
            orbit = 0.06;
            let (mx, mz) = steer_to(w, -124_000, -88_700);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = 1000;
            intent.interact_pressed = f == 206 || f == 210;
            camera_focus_override = Some([-124.0, -87.8]);
        }
    } else if f < 362 {
        // Act 3: `丐帮绝学 · 飞龙在天` Twin Orbiting 3D Dragon Illusion Sentries across Sky-Rampart & East Battlement!
        day_number = 1;
        time_of_day = 0.25;
        if f < 304 {
            caption = "六 · 丐帮绝学 · 飞龙在天 · 双龙护体";
            zoom = 1.18;
            orbit = -0.08 + ((f - 244) as f32 / 60.0) * 0.22;
            if f == 244 {
                intent.cast_menpai_skill = Some(1); // `飞龙在天` (360 ticks = 180 frames -> fades cleanly by f=424!)
            }
            let (mx, mz) = steer_to(w, -104_000, -88_700);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 1000;
            intent.aim_z = 0;
        } else {
            caption = "七 · 东城箭楼 · 双龙盘旋噬敌";
            zoom = 1.16;
            orbit = 0.12;
            if f == 304 {
                teleport_mm = Some((-102_000, -93_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -102_000, -104_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = -1000;
        }
    } else if f < 462 {
        // Act 4: `轻功破窗` Leap from East Battlement (`4.6 m`) straight into `听风主堡` 2F (`8.05 m`) & 3F (`11.55 m`)!
        day_number = 1;
        time_of_day = 0.32;
        if f < 412 {
            caption = "八 · 梯云纵 · 凌空破窗入主堡二层";
            zoom = 1.14;
            orbit = 0.08;
            if f == 362 {
                teleport_mm = Some((-106_000, -114_000));
                teleport_floor = Some(0);
            }
            let target = if f < 378 {
                (-109_200, -114_000)
            } else {
                (-118_500, -114_000)
            };
            let (mx, mz) = steer_to(w, target.0, target.1);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = -1000;
            intent.aim_z = 0;
            intent.jump_pressed = matches!(f, 378 | 386);
        } else {
            caption = "九 · 听风主堡 · 虎符军机阁剖切";
            zoom = 1.06;
            orbit = -0.06;
            if f == 416 {
                teleport_mm = Some((-122_000, -114_000));
                teleport_floor = Some(1);
            }
            let (mx, mz) = steer_to(w, -124_500, -116_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = -1000;
            intent.aim_z = 0;
        }
    } else if f < 596 {
        // Act 5: Switch to `大理天龙` -> Move-and-Fire `六脉神剑 · 游龙剑气` Wave Shooter in Open Unobstructed Barbican!
        day_number = 1;
        time_of_day = 0.44;
        if f == 462 {
            intent.cycle_menpai = true; // 丐帮 -> 大理天龙 (single-shot fixed!)
            teleport_mm = Some((-131_000, -93_800)); // Strictly north of `4.6 m` sky-bridge -> 100% unobstructed view!
            teleport_floor = Some(0);
        }
        if f < 530 {
            caption = "十 · 大理天龙 · 六脉神剑 · 移步连发";
            zoom = 1.18;
            orbit = -0.08;
            if f == 468 {
                intent.cast_menpai_skill = Some(2); // `六脉神剑` continuous move-and-fire shooter!
            }
            // Strafe smoothly east-west across sunlit open barbican courtyard while shooting crescent waves!
            let target = if f < 500 {
                (-117_000, -94_200)
            } else {
                (-130_500, -95_500)
            };
            let (mx, mz) = steer_to(w, target.0, target.1);
            let (ax, az) = aim_at(w, -124_000, -98_200);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            camera_focus_override = Some([-124.0, -95.8]);
        } else {
            caption = "十一 · 游龙剑气 · 破瓮连爆清敌";
            zoom = 1.22;
            orbit = 0.08;
            let (mx, mz) = steer_to(w, -120_500, -93_800);
            let (ax, az) = aim_at(w, -124_000, -98_500);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            camera_focus_override = Some([-124.0, -95.8]);
        }
    } else if f < 694 {
        // Act 6: Summit Arena (`8.4 m` `听风绝顶 · 啸天校场`) — `中冲剑` 16m Qi Bazooka + `少商剑` Low-Profile Control Pulse!
        day_number = 1;
        time_of_day = 0.58;
        if f == 596 {
            teleport_mm = Some((-124_000, -131_500));
            teleport_floor = Some(0);
        }
        if f < 656 {
            caption = "十二 · 中冲剑 · 破军重炮贯绝顶";
            zoom = 1.32;
            orbit = -0.10;
            intent.aim_x = 0;
            intent.aim_z = -1000;
            if f == 610 {
                intent.cast_menpai_skill = Some(3); // `中冲剑` 16 m Bazooka Beam!
            }
            camera_focus_override = Some([-124.0, -138.0]);
        } else {
            caption = "十三 · 少商剑 · 绝脉寒波轻控破防";
            zoom = 1.24;
            orbit = 0.06;
            let (mx, mz) = steer_to(w, -124_000, -135_200);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = -1000;
            if f == 666 {
                intent.cast_menpai_skill = Some(4); // `少商剑` sleek low-profile control pulse!
            }
            camera_focus_override = Some([-124.0, -137.5]);
        }
    } else if f < 808 {
        // Act 7: `武当星宿 · 北斗神兽天象阵` — Big Dipper Constellation Chart + 3D Translucent Mythic Guardian + Sky Swords!
        day_number = 1;
        time_of_day = 0.78;
        if f == 694 {
            intent.cycle_menpai = true; // 大理天龙 -> 武当派
        }
        caption = if f < 764 {
            "十四 · 北斗神兽天象阵 · 星图天兽降世"
        } else {
            "十五 · 听风绝顶 · 星剑如雨锁铁帅"
        };
        zoom = if f < 764 { 1.38 } else { 1.54 };
        orbit = -0.12 + ((f - 694) as f32 / 114.0) * 0.28;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 708 {
            intent.cast_menpai_skill = Some(5); // `北斗神兽天象阵`!
        }
        camera_focus_override = Some([-124.0, -138.5]);
    } else {
        // Act 8: Twilight Lantern-Dusk `听风绝顶` Finale — `丐帮 · 天下无狗` Ground-Roaring Dragons vs `独孤啸天`!
        day_number = 1;
        time_of_day = 0.88;
        if f == 808 || f == 810 {
            intent.cycle_menpai = true; // 武当派 -> 逍遥派 -> 丐帮
        }
        caption = "十六 · 暮色绝壁 · 苍龙啸天定雄关";
        zoom = 1.36;
        orbit = 0.14 - ((f - 808) as f32 / 92.0) * 0.24;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 816 {
            intent.cast_menpai_skill = Some(0); // `丐帮 · 天下无狗`!
        }
        camera_focus_override = Some([-124.0, -138.5]);
    }

    const MC_KEYS: [u32; 16] = [
        34,  // mc_00: Stormveil Citadel arrival — sealed `玄铁城门` portcullis & barbican kill-box
        92,  // mc_01: Route B western cliff flank (`2.4 m` `西崖暗道` stone stairway)
        146, // mc_02: Crenellated `4.6 m` `西城马道` fortress battlements high above the cliff
        190, // mc_03: Overhead `瓮城飞桥箭道` sky-rampart looking down into barbican kill-box & powder kegs
        224, // mc_04: Pulling one-way shortcut winch lever (`瓮城绞盘掣`) — iron portcullis rising below!
        268, // mc_05: `丐帮 · 飞龙在天` — twin 3D golden-crimson Chinese dragon illusions orbiting hero on sky-rampart!
        336, // mc_06: Twin orbiting dragons auto-searing East Battlement garrison beside Keep
        392, // mc_07: Mid-air `轻功破窗` smashing `听风主堡` 2F East window (`8.05 m`)!
        442, // mc_08: Cutaway interior of elevated 3-storey `听风主堡 · 二层 · 虎符军机阁`
        494, // mc_09: `大理天龙 · 六脉神剑` move-and-fire meridian crescent wave shooter in barbican
        552, // mc_10: Continuous `六脉神剑` barrage + powder keg explosion clearing barbican
        620, // mc_11: `大理天龙 · 中冲剑` colossal 16 m Qi bazooka railgun corridor across `8.4 m` Summit Arena!
        674, // mc_12: `大理天龙 · 少商剑` sleek low-profile indigo-cyan control pulse on Summit Arena
        736, // mc_13: `武当星宿 · 北斗神兽天象阵` — Big Dipper chart + towering 3D Mythic Guardian + falling sky swords!
        780, // mc_14: Wide twilight vista of `听风绝顶` Summit Boss Arena, 3-storey Keep & 10th `6★` Imperial Chest
        838, // mc_15: Twilight finale `丐帮 · 天下无狗` 3 colossal emerald-gold Spirit Dragons roaring across Summit!
    ];
    let keyframe_name = MC_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("mc_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        keyframe_name,
    }
}
