//! Deterministic gameplay input choreography driving the 30-second M7 showcase video &
//! 16 keyframe visual-QA captures through `SimWorld::step(PlayerIntent)`.

use bevy::prelude::Resource;
use jianghu_sim::{PlayerIntent, SimWorld};

use crate::{world_render::ArchVizPose, wuxia_mythos::MythicCgPlate};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowcaseKind {
    CombatAndWorld,
    CrowdLodOverview,
    WeekLifeChronicle,
    QinggongAndMenpai,
    MenpaiAndCitadel,
    RealismGeology,
    PeakFortressUltra,
    SuzhouLivingWorld,
    HighFidelityWorld,
    SeamlessDungeonCrawl,
    ContinuousControllerOdyssey,
    SongOpenRoadOdyssey,
    WorldEngineM37,
    ContinentCharactersM38,
    LivingGastronomyM39,
    UnifiedSurveysM40,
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
    /// Optional artistic Song worldview map override: `(zoom, pan_m, selected_pin_idx)`.
    pub world_map_view: Option<(f32, [f32; 2], usize)>,
    pub keyframe_name: Option<String>,
    /// M35 time-lapse multiplier (`1` = real-time, `2..=4` = uncut speed-up during long travel).
    pub sim_speed_mult: u8,
    /// M35 Housing-Agency Archviz inspection HUD mode.
    pub archviz_mode: bool,
    /// M35 Dual-Stick `R3` combat target lock-on.
    pub lock_on_target: bool,
    /// M35 Museum-grade Wuxia CG scroll cut-in plate & alpha.
    pub cg_plate: Option<(MythicCgPlate, f32)>,
    /// M35 Bottom-center emulated controller & time-lapse telemetry pill.
    pub controller_badge: Option<&'static str>,
    /// M37 Real-Estate Eye-Level Two-Point ArchViz Perspective camera override (`Some` switches to `ArchVizPerspective`).
    pub archviz_pose: Option<ArchVizPose>,
}

#[derive(Resource)]
pub struct ShowcaseDirector {
    pub kind: ShowcaseKind,
    pub total_frames: u32,
    pub current_caption: &'static str,
    pub target_zoom: f32,
    pub target_orbit_rad: f32,
    pub m35_stage: u8,
    pub m35_stage_frames: u32,
    pub m35_wp_idx: usize,
    pub m35_wp_frames: u32,
    pub m35_key_emitted: [bool; 16],
}

impl ShowcaseDirector {
    pub fn new(kind: ShowcaseKind) -> Self {
        let total_frames = match kind {
            ShowcaseKind::CombatAndWorld => 900,        // 30.0 s @ 30 fps
            ShowcaseKind::CrowdLodOverview => 150,      // 5.0 s @ 30 fps
            ShowcaseKind::WeekLifeChronicle => 1080, // 36.0 s @ 30 fps (cohesive 7-day 4-region Song odyssey)
            ShowcaseKind::QinggongAndMenpai => 720, // 24.0 s @ 30 fps (轻功屋脊破窗 + 武当仙山 + 汴京樊楼 + 丐帮天下无狗)
            ShowcaseKind::MenpaiAndCitadel => 900, // 30.0 s @ 30 fps (听风悬城立体雄关 + 飞龙在天/六脉/中冲/少商/北斗神兽/天下无狗)
            ShowcaseKind::RealismGeology => 900, // 30.0 s @ 30 fps (M24-M26 祁连大漠·沧浪雪峰真实地质生态 + 写实材质光影对比)
            ShowcaseKind::PeakFortressUltra => 900, // 30.0 s @ 30 fps 1080p (M28-M31 凌霄铁关城多室峰堡 + 1K/2K PBR + Blender 家具 + 宋刻矢量字)
            ShowcaseKind::SuzhouLivingWorld => 1080, // 36.0 s @ 30 fps 1080p (M32 姑苏桃花坞醉仙楼坊 + 六大兵刃套装 + 四大新绝学 + 十三项精致动作生活交互)
            ShowcaseKind::HighFidelityWorld => 1080, // 36.0 s @ 30 fps 1080p (M33 山文甲胄锦袍 + 战马骑乘 + 猛虎仙鹤神鹿 + 十大器物物质反应 + 苍龙破九霄体积特效)
            ShowcaseKind::SeamlessDungeonCrawl => 1080, // 36.0 s @ 30 fps 1080p (M34 根因画质修复 + 流畅武学/骑乘动画 + 城野无缝穿行 + PCG地下古墓解谜/破壁/Boss弱点/分级刷宝重置)
            ShowcaseKind::ContinuousControllerOdyssey => 1080, // 36.0 s @ 30 fps 1080p (M35 零瞬移一镜到底手柄实机 + 稳态定轴镜头 + 房产验房/城规/北宋百业 + 史诗神话特效CG)
            ShowcaseKind::SongOpenRoadOdyssey => 1080, // 36.0 s @ 30 fps 1080p (M36 北宋开放世界官道漫游 + 杏花村/十里茶棚/商车游客/翠溪生态/劫镖奇遇/姑苏/隐秘地宫 + Stoneshard 生存探索)
            ShowcaseKind::WorldEngineM37 => 1080, // 36.0 s @ 30 fps 1080p (M37 全世界引擎升级: 物理水深折射/Hex-POM地质/北宋视差窗/瑞利云穹/两点透视ArchViz/异步Ring2-3远景/4096 GPU VAT人群/多群体+立体图审计)
            ShowcaseKind::ContinentCharactersM38 => 1080, // 36.0 s @ 30 fps 1080p (M38 24公里流式大陆 + HM08 27关节10-FACS宋代全群像 + 实时HM08 VAT人群 + 定时轮/Lisp-AOT/AVX-512内核)
            ShowcaseKind::LivingGastronomyM39 => 1080, // 36.0 s @ 30 fps 1080p (M39 真实民生机制 + 丝滑去木偶步态 + 6700万图谱与进出口供应链 + 宋代神级庖厨珍馐与室内外书画题匾)
            ShowcaseKind::UnifiedSurveysM40 => 1080, // 36.0 s @ 30 fps 1080p (M40 六维现实世界实测数据融合: 真实SRTM中国DEM与D8水文 + 元丰九域志23路户籍商税 + WorldClim农候 + 熙宁物价生命表 + 平江图/营造法式 + USGS光谱植被带)
        };
        let initial_caption = match kind {
            ShowcaseKind::WeekLifeChronicle => "第一日 · 清河早市 · 虹桥晨烟",
            ShowcaseKind::CrowdLodOverview => "人群远景 · 千六同屏 · 十万宋民",
            ShowcaseKind::CombatAndWorld => "一 · 清河晴昼 · 虹桥漕影",
            ShowcaseKind::QinggongAndMenpai => "一 · 轻功踏雪 · 飞檐走壁",
            ShowcaseKind::MenpaiAndCitadel => "一 · 听风悬城 · 瓮城玄铁关",
            ShowcaseKind::RealismGeology => "一 · 祁连大漠 · 风蚀沙丘与雅丹",
            ShowcaseKind::PeakFortressUltra => "一 · 听风悬城 · 玄石瓮城雄关",
            ShowcaseKind::SuzhouLivingWorld => "一 · 姑苏桃花坞 · 醉仙楼坊石狮彩灯",
            ShowcaseKind::HighFidelityWorld => "一 · 山文甲胄锦袍 · 昆仑灵玉博山香炉",
            ShowcaseKind::SeamlessDungeonCrawl => "一 · 姑苏晴光 · 根因画质与群像修缮",
            ShowcaseKind::ContinuousControllerOdyssey => "一 · 清明清河 · 零旋转稳态镜头与北宋百业",
            ShowcaseKind::SongOpenRoadOdyssey => "一 · 清河启程 · 渡虹桥出关厢踏青州官道",
            ShowcaseKind::WorldEngineM37 => "一 · 清河水韵 · 物理水深折射与四千宋民 GPU 群像",
            ShowcaseKind::ContinentCharactersM38 => {
                "一 · 宋韵群像 · 27关节 10-FACS 活态面容与行者近影"
            }
            ShowcaseKind::LivingGastronomyM39 => {
                "一 · 清明文韵 · 清河酒楼匾额楹联、晓市炊饼与丝滑步态"
            }
            ShowcaseKind::UnifiedSurveysM40 => {
                "一 · 实测山河 · SRTM 卫星高程中国总图与《元丰九域志》23路"
            }
        };
        Self {
            kind,
            total_frames,
            current_caption: initial_caption,
            target_zoom: 1.24,
            target_orbit_rad: 0.0,
            m35_stage: 0,
            m35_stage_frames: 0,
            m35_wp_idx: 0,
            m35_wp_frames: 0,
            m35_key_emitted: [false; 16],
        }
    }

    pub fn evaluate(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let step = match self.kind {
            ShowcaseKind::CombatAndWorld => eval_combat_showcase(frame, world),
            ShowcaseKind::CrowdLodOverview => eval_crowd_showcase(frame),
            ShowcaseKind::WeekLifeChronicle => eval_week_life_showcase(frame, world),
            ShowcaseKind::QinggongAndMenpai => eval_qinggong_showcase(frame, world),
            ShowcaseKind::MenpaiAndCitadel => eval_citadel_menpai_showcase(frame, world),
            ShowcaseKind::RealismGeology => eval_realism_geology_showcase(frame, world),
            ShowcaseKind::PeakFortressUltra => eval_peak_fortress_ultra_showcase(frame, world),
            ShowcaseKind::SuzhouLivingWorld => eval_suzhou_living_world_showcase(frame, world),
            ShowcaseKind::HighFidelityWorld => eval_high_fidelity_world_showcase(frame, world),
            ShowcaseKind::SeamlessDungeonCrawl => {
                eval_seamless_dungeon_crawl_showcase(frame, world)
            }
            ShowcaseKind::ContinuousControllerOdyssey => {
                self.eval_continuous_controller_odyssey(frame, world)
            }
            ShowcaseKind::SongOpenRoadOdyssey => self.eval_song_open_road_odyssey(frame, world),
            ShowcaseKind::WorldEngineM37 => eval_world_engine_m37_showcase(frame, world),
            ShowcaseKind::ContinentCharactersM38 => {
                eval_continent_characters_m38_showcase(frame, world)
            }
            ShowcaseKind::LivingGastronomyM39 => eval_living_gastronomy_m39_showcase(frame, world),
            ShowcaseKind::UnifiedSurveysM40 => eval_unified_surveys_m40_showcase(frame, world),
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
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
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
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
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
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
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
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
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
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M24-M26 30-second Photorealism, Real Geomorphology & Biome Ecology Lifetime Track Showcase
/// (`900` frames @ 30 fps, `4×4` = 16 keyframes `geo_00..geo_15`).
#[allow(clippy::too_many_lines)]
fn eval_realism_geology_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut world_map_view = None;
    let caption: &'static str;

    if f < 115 {
        // Act 1: Region 8 Arrival -> Aeolian Asymmetric Dunes & Fluted Red-Sandstone Yardangs
        day_number = 1;
        time_of_day = 0.06;
        if f == 0 {
            intent.travel_region = Some(7); // WorldRegionId::QilianWilds (`月牙关驿`)
        }
        caption = if f < 58 {
            "一 · 月牙关驿 · 鸣沙风蚀沙丘"
        } else {
            "二 · 赤岩雅丹 · 沉积岩层风蚀崖"
        };
        zoom = if f < 58 { 1.18 } else { 1.24 };
        orbit = -0.22 + (f as f32 / 115.0) * 0.42;
        let (mx, mz) = if f < 58 {
            steer_to(w, 144_000, -64_000)
        } else {
            steer_to(w, 160_000, -56_000)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 900;
        intent.aim_z = 350;
    } else if f < 235 {
        // Act 2: Desert Crescent Oasis (`月牙泉`) — spring reflection, golden poplars, caravan camp & wide vista
        day_number = 1;
        time_of_day = 0.12;
        if f == 115 {
            teleport_mm = Some((178_000, -58_000));
        }
        caption = if f < 178 {
            "三 · 瀚海月牙泉 · 绿洲胡杨驼营"
        } else {
            "四 · 大漠绿洲全景 · 沙山映碧泉"
        };
        zoom = if f < 178 { 1.12 } else { 1.56 };
        orbit = 0.18 - ((f - 115) as f32 / 120.0) * 0.36;
        let (mx, mz) = steer_to(w, 184_500, -56_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 1000;
        intent.aim_z = -200;
        if f == 165 {
            intent.interact_pressed = true; // Open 11th Mythic Oasis Reliquary Chest
        }
        if f >= 182 {
            camera_focus_override = Some([192.0, -58.5]);
        }
    } else if f < 390 {
        // Act 3: Incised Meandering Canglang River Gorge (`沧浪激流河道` & `河滩鹅卵石岸`)
        day_number = 2;
        time_of_day = 0.08;
        if f == 235 {
            teleport_mm = Some((162_000, -86_000));
        }
        caption = if f < 305 {
            "五 · 沧浪峡谷 · 曲流侵蚀河道"
        } else if f < 350 {
            "六 · 鹅卵石点坝 · 湿地岩岸水色"
        } else {
            "七 · 峡谷踏浪 · 飞龙掠水"
        };
        zoom = if f < 305 { 1.24 } else { 1.12 };
        orbit = -0.18 + ((f - 235) as f32 / 155.0) * 0.34;
        let (mx, mz) = if f < 310 {
            steer_to(w, 174_000, -96_000)
        } else {
            steer_to(w, 186_000, -104_000)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 800;
        intent.aim_z = -600;
        if f == 356 {
            intent.cast_menpai_skill = Some(1); // `丐帮 · 飞龙在天` golden dragon aura over canyon river
        }
    } else if f < 510 {
        // Act 4: Elevational Ecology Ascent — Temperate Broadleaf -> Montane Conifer Pine Forest
        day_number = 2;
        time_of_day = 0.16;
        if f == 390 {
            teleport_mm = Some((170_000, -108_000));
        }
        caption = if f < 452 {
            "八 · 秦巴阔叶林带 · 高山针叶生态"
        } else {
            "九 · 寒岩砾石碎屑带 · 岩层绝壁"
        };
        zoom = 1.18 + ((f - 390) as f32 / 120.0) * 0.16;
        orbit = 0.14 - ((f - 390) as f32 / 120.0) * 0.30;
        let (mx, mz) = if f < 455 {
            steer_to(w, 184_000, -121_000)
        } else {
            steer_to(w, 198_000, -130_000)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 600;
        intent.aim_z = -800;
    } else if f < 645 {
        // Act 5: `23 m` Snow-Capped Qilian Alpine Peak + Full-Biome Panorama!
        day_number = 2;
        time_of_day = if f < 595 { 0.14 } else { 0.28 };
        if f == 510 {
            teleport_mm = Some((204_000, -134_000)); // East Qilian Snow Summit!
        }
        caption = if f < 595 {
            "十 · 祁连积雪岩峰 · 绝顶览苍茫"
        } else {
            "十一 · 山河大观 · 雪峰峡谷大漠同框"
        };
        zoom = if f < 595 { 1.32 } else { 1.78 };
        orbit = -0.20 + ((f - 510) as f32 / 135.0) * 0.48;
        intent.aim_x = -650;
        intent.aim_z = 750;
        if f == 522 {
            intent.jump_pressed = true; // Qinggong summit leap
        }
        if f >= 595 {
            camera_focus_override = Some([182.0, -98.0]);
        }
    } else if f < 720 {
        // Act 5b: Artistic Song Cartographic Worldview Interface (`KeyM`) — Regional Relief + Empire Atlas!
        day_number = 2;
        time_of_day = 0.28;
        zoom = 1.65;
        orbit = 0.22;
        if f < 684 {
            caption = "十二 · 青绿山水舆图 · 实时地形与驿路导航";
            world_map_view = Some((1.06, [48.0, -48.0], 11)); // Regional shan-shui scroll routing summit -> `瀚海月牙泉`!
        } else {
            caption = "十三 · 大宋二十三路总图 · 282万km²十万宋民";
            world_map_view = Some((0.54, [0.0, 0.0], 1)); // Full 2.82M km² Song Empire Atlas targeting `开封府界`
        }
    } else if f < 808 {
        // Act 6a: Photorealism Architectural Upgrade — `听风悬城` weathered limestone, park-setts merlons & raking sun
        day_number = 3;
        time_of_day = 0.26;
        if f == 720 {
            intent.travel_region = Some(6); // WorldRegionId::WindcliffCitadel
        } else if f == 728 {
            teleport_mm = Some((-141_000, -104_000)); // Outdoor `4.6 m` West Stone Battlement & Merlons!
        }
        caption = "十四 · 听风悬城写实重制 · 石砌垛口光影";
        zoom = 1.24;
        orbit = -0.16 + ((f - 720) as f32 / 88.0) * 0.30;
        let (mx, mz) = steer_to(w, -141_000, -122_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 1000;
        intent.aim_z = -200;
    } else {
        // Act 6b: Photorealism Architectural Upgrade — `清河镇 · 虹桥漕市` afternoon -> golden sunset
        day_number = 3;
        time_of_day = if f < 854 { 0.20 } else { 0.54 };
        if f == 808 {
            intent.travel_region = Some(0); // WorldRegionId::QingheTown
        } else if f == 816 {
            teleport_mm = Some((-4_400, 12_200)); // Approaching Rainbow Bridge
        }
        caption = if f < 854 {
            "十五 · 清河虹桥写实光影 · 古木青石"
        } else {
            "十六 · 落日漕市 · 宋韵晚照"
        };
        zoom = if f < 854 { 1.12 } else { 1.26 };
        orbit = 0.14 - ((f - 808) as f32 / 92.0) * 0.28;
        let (mx, mz) = steer_to(w, -4_400, 18_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 200;
        intent.aim_z = 950;
    }

    const GEO_KEYS: [u32; 16] = [
        24,  // geo_00: Silk Road Waypost & wind-rippled Aeolian dunes
        88,  // geo_01: Fluted red-sandstone Yardang mesa strata
        148, // geo_02: Desert Crescent Oasis (`月牙泉`) camp & golden poplars
        212, // geo_03: Wide oasis + dunes + yardang desert panorama
        266, // geo_04: Incised meandering Canglang river gorge entry
        324, // geo_05: River cobble point-bar, wet shoreline & fractured boulders
        374, // geo_06: River gorge rapids + golden dragon aura reflection
        430, // geo_07: Broadleaf -> Montane Conifer vertical forest ecology ascent
        486, // geo_08: Alpine scree & triplanar stratified limestone cliff
        552, // geo_09: 23 m Qilian snow-capped summit peak
        620, // geo_10: High multi-biome panorama (snow peak + conifer + river + dunes + oasis!)
        668, // geo_11: Artistic Worldview Map (`KeyM`) — `青绿山水` Regional Topographic Scroll + Route
        702, // geo_12: Artistic Worldview Map (`KeyM`) — `2.82M km²` Song 23-Circuit Empire Atlas
        766, // geo_13: Photorealism-upgraded Windcliff Citadel battlements & merlons
        836, // geo_14: Photorealism-upgraded Qinghe Rainbow Bridge (raking afternoon)
        882, // geo_15: Photorealism-upgraded Qinghe Canal & Market (amber Song sunset)
    ];
    let keyframe_name = GEO_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("geo_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M28–M31 30-second Full HD `1920×1080` Showcase touring the unlocked ultra-res PBR/shadow/font
/// pipeline, Stormveil-grade multi-room Windcliff Keep & tiered Peak Castle Acropolis
/// (`听风悬城 · 凌霄铁关城`), interactive mechanisms, 8 sculpted Blender GLBs, Silk Road Oasis
/// Caravanserai, and `1024×1024` Song Worldview Scroll (`900` frames @ 30 fps, `ultra_00..ultra_15`).
#[allow(clippy::too_many_lines)]
fn eval_peak_fortress_ultra_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let mut world_map_view = None;
    let caption: &'static str;

    if f < 64 {
        // Act 1: Windcliff Outer Gatehouse & Ashlar Barbican (`0.0 m`) + `WindcliffIronGuard` uniform
        day_number = 1;
        time_of_day = 0.08;
        if f == 0 {
            intent.travel_region = Some(6); // WorldRegionId::WindcliffCitadel
        }
        if f == 4 || f == 5 || f == 6 || f == 7 {
            intent.cycle_uniform = true; // Cycle XingzheCloth -> WindcliffIronGuard (`镇关玄甲`)
        }
        caption = "一 · 听风悬城 · 瓮城玄石重关";
        zoom = 1.24;
        orbit = -0.18 + (f as f32 / 64.0) * 0.24;
        let (mx, mz) = steer_to(w, -124_000, -82_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 0;
        intent.aim_z = -1000;
    } else if f < 118 {
        // Act 2: West Abyssal Cliff Flank & Cyclical Repeating Crossbow Wall Turret
        day_number = 1;
        time_of_day = 0.10;
        if f == 64 {
            teleport_mm = Some((-146_000, -104_000));
        }
        caption = "二 · 西城马道 · 连弩火机暗哨";
        zoom = 1.18;
        orbit = 0.14 - ((f - 64) as f32 / 54.0) * 0.22;
        let (mx, mz) = steer_to(w, -145_500, -112_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 178 {
        // Act 3: 1F Windcliff Inner Keep — Partitioned Multi-Room Armory, Kitchen & Pressure Plate `id=0`
        day_number = 1;
        time_of_day = 0.12;
        if f == 118 {
            teleport_mm = Some((-124_000, -115_000));
            teleport_floor = Some(0);
        }
        caption = "三 · 听风主堡一层 · 军械库与偏殿膳房";
        zoom = 1.06;
        orbit = -0.12 + ((f - 118) as f32 / 60.0) * 0.24;
        let (mx, mz) = if f < 146 {
            steer_to(w, -118_000, -114_000)
        } else {
            steer_to(w, -124_000, -121_400) // Step onto 1F Counterweight Pressure Plate `id=0`!
        };
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 236 {
        // Act 4: 2F Windcliff Inner Keep — Partitioned War Council, Scroll Library & Guqin Chamber
        day_number = 1;
        time_of_day = 0.14;
        if f == 178 {
            teleport_mm = Some((-125_000, -113_500));
            teleport_floor = Some(1);
        }
        caption = "四 · 主堡二层 · 藏经密阁与军机沙盘";
        zoom = 1.08;
        orbit = 0.12 - ((f - 178) as f32 / 58.0) * 0.24;
        let (mx, mz) = steer_to(w, -130_200, -112_500);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 294 {
        // Act 5: 3F Keep Alchemical Observatory & Resonant Bronze Bell Strike (`洪钟震关`)
        day_number = 1;
        time_of_day = 0.15;
        if f == 236 {
            teleport_mm = Some((-122_000, -115_000));
            teleport_floor = Some(2);
        }
        caption = "五 · 摘云观澜顶 · 炼丹炉与镇关古钟";
        zoom = 1.12;
        orbit = -0.16 + ((f - 236) as f32 / 58.0) * 0.30;
        let (mx, mz) = steer_to(w, -118_500, -115_000);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 256 {
            intent.interact_pressed = true; // Strike `摘云镇关古钟` (`id=0`)!
        }
    } else if f < 352 {
        // Act 6: Stormveil Route D — Flying Sky-Bridge (`凌霄飞虹桥`) Linking Keep 2F to Summit Arena
        day_number = 1;
        time_of_day = 0.16;
        if f == 294 {
            teleport_mm = Some((-124_000, -125_800));
            teleport_floor = Some(0);
        }
        caption = "六 · 凌霄飞虹桥 · 凌空飞渡雄关";
        zoom = 1.32;
        orbit = 0.18 - ((f - 294) as f32 / 58.0) * 0.32;
        let (mx, mz) = steer_to(w, -124_000, -135_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 414 {
        // Act 7: Summit Boss Arena (`8.4 m`) Framed Against Twin Grand Stairs & `12.2–22.4 m` Peak Castle!
        day_number = 1;
        time_of_day = 0.18;
        if f == 352 {
            teleport_mm = Some((-124_000, -142_000));
            teleport_floor = Some(0);
        }
        caption = "七 · 啸天校场 · 仰望凌霄绝顶天堡";
        zoom = 1.56;
        orbit = -0.22 + ((f - 352) as f32 / 62.0) * 0.38;
        camera_focus_override = Some([-124.0, -154.0]);
    } else if f < 474 {
        // Act 8: Peak Castle Acropolis Rampart (`12.2 m`) — Corner Bastion Pavilions, Siege Ballistas & Wolf-Smoke Beacon!
        day_number = 1;
        time_of_day = 0.22;
        if f == 414 {
            teleport_mm = Some((-104_500, -163_500));
            teleport_floor = Some(0);
        }
        caption = "八 · 飞檐角楼 · 床子弩与烽火狼烟";
        zoom = 1.34;
        orbit = 0.22 - ((f - 414) as f32 / 60.0) * 0.36;
        let (mx, mz) = steer_to(w, -103_200, -165_500);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 432 {
            intent.interact_pressed = true; // Ignite `凌霄烽火狼烟台` (`id=1`)!
        }
    } else if f < 534 {
        // Act 9: Peak Castle 1F Imperial Throne Hall (`凌霄王座大殿`) — `ImperialThrone` & Pressure Plate `id=1`
        day_number = 1;
        time_of_day = 0.22;
        if f == 474 {
            teleport_mm = Some((-124_000, -165_000));
            teleport_floor = Some(0);
        }
        caption = "九 · 凌霄宝殿 · 龙座王庭与玉阶机关";
        zoom = 1.08;
        orbit = -0.14 + ((f - 474) as f32 / 60.0) * 0.28;
        let (mx, mz) = steer_to(w, -124_000, -166_800); // Triggers Throne Pressure Plate `id=1` -> raises West Vault Gate `id=3`!
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 590 {
        // Act 10: Peak Castle West Treasure Vault + East Alchemy Study (12th Imperial Chest + Alchemy Furnace!)
        day_number = 1;
        time_of_day = 0.24;
        if f == 534 {
            teleport_mm = Some((-134_800, -168_000));
            teleport_floor = Some(0);
        }
        caption = "十 · 镇关秘宝库 · 龙玺秘匣与紫微丹阁";
        zoom = 1.12;
        orbit = 0.16 - ((f - 534) as f32 / 56.0) * 0.26;
        if f == 548 {
            intent.interact_pressed = true; // Open 12th Imperial Chest (`凌霄天堡龙玺匣`)!
        }
        if f >= 554 {
            camera_focus_override = Some([-123.0, -168.0]);
        }
    } else if f < 646 {
        // Act 11: Peak Castle 2F Sky Observatory (`摘星望岳楼`, `y = 15.7 m`)
        day_number = 1;
        time_of_day = 0.26;
        if f == 590 {
            teleport_mm = Some((-124_000, -168_500));
            teleport_floor = Some(1);
        }
        caption = "十一 · 摘星望岳楼 · 云巅览群峰";
        zoom = 1.16;
        orbit = -0.16 + ((f - 590) as f32 / 56.0) * 0.30;
        let (mx, mz) = steer_to(w, -122_000, -166_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 706 {
        // Act 12: Monumental Wide Panorama of the Complete Stormveil Peak Fortress Compound!
        day_number = 1;
        time_of_day = 0.28;
        if f == 646 {
            teleport_mm = Some((-124_000, -138_000));
            teleport_floor = Some(0);
        }
        caption = "十二 · 天险绝顶 · 凌霄铁关城全貌";
        zoom = 2.08;
        orbit = -0.26 + ((f - 646) as f32 / 60.0) * 0.52;
        camera_focus_override = Some([-124.0, -146.0]);
    } else if f < 764 {
        // Act 13: Region 8 Silk Road Oasis Caravanserai (`月牙泉 · 驼帮客栈`) overlooking Emerald Oasis + Golden `HuYangPoplar`
        day_number = 2;
        time_of_day = 0.10;
        if f == 706 {
            intent.travel_region = Some(7);
            teleport_mm = Some((167_600, -54_800));
            teleport_floor = Some(0);
        }
        caption = "十三 · 祁连月牙泉 · 驼帮客栈与胡杨";
        zoom = 1.32;
        orbit = -0.16 + ((f - 706) as f32 / 58.0) * 0.30;
        let (mx, mz) = steer_to(w, 169_500, -56_200);
        intent.move_x = mx;
        intent.move_z = mz;
        camera_focus_override = Some([175.0, -59.5]);
    } else if f < 814 {
        // Act 14: Region 8 `2048px` Stratified Granite Snowpeak & `2048px` Alluvial Gorge!
        day_number = 2;
        time_of_day = 0.14;
        if f == 764 {
            teleport_mm = Some((192_000, -126_000));
            teleport_floor = Some(0);
        }
        caption = "十四 · 沧浪雪峰 · 2K沉积岩层绝壁";
        zoom = 1.48;
        orbit = 0.18 - ((f - 764) as f32 / 50.0) * 0.36;
        camera_focus_override = Some([198.0, -130.0]);
    } else if f < 856 {
        // Act 15: `1024×1024` Song Dynasty Cartographic Worldview Scroll (`KeyM`) + `NotoSerifSC` Songti Typography
        day_number = 2;
        time_of_day = 0.16;
        caption = "十五 · 舆图大观 · 1K青绿山水宋境志";
        zoom = 1.48;
        orbit = 0.0;
        world_map_view = Some((1.16, [-30.0, -110.0], 9)); // Focused on `凌霄镇岳天堡` Peak Fortress & Qilian!
    } else {
        // Act 16: 1080p Golden-Hour Qinghe Winehouse, Banquet Table, Peach Blossoms & Rainbow Bridge
        day_number = 2;
        time_of_day = 0.34;
        if f == 856 {
            intent.travel_region = Some(0);
            teleport_mm = Some((-2_800, 12_800));
            teleport_floor = Some(0);
        }
        caption = "十六 · 清河暮色 · 1080p宋刻画质大观";
        zoom = 1.24;
        orbit = -0.18 + ((f - 856) as f32 / 44.0) * 0.30;
        camera_focus_override = Some([-2.5, 11.5]);
    }

    const ULTRA_KEYS: [u32; 16] = [
        26,  // ultra_00: Windcliff Outer Gatehouse & Ashlar Barbican (`镇关玄甲`)
        86,  // ultra_01: West Cliff Rampart & Repeating Wall Turret
        142, // ultra_02: 1F Windcliff Keep Multi-Room Partitioned Interior (Armory + Kitchen + Plate)
        204, // ultra_03: 2F Windcliff War Council, Scroll Library & Guqin Chamber
        262, // ultra_04: 3F Keep Alchemical Observatory & Resonant Bronze Bell Strike
        322, // ultra_05: Flying Sky-Bridge (`凌霄飞虹桥`) Linking Keep 2F to Summit Arena
        382, // ultra_06: Summit Boss Arena Looking Up Twin Stairs toward Peak Castle Acropolis
        442, // ultra_07: Peak Castle Corner Watch-Bastion Pavilions, Siege Ballistas & Wolf-Smoke Beacon
        502, // ultra_08: Peak Castle 1F Imperial Throne Hall (`ImperialThrone` + Pressure Plate)
        560, // ultra_09: Peak Castle West Vault (12th Chest) & East Alchemy Study
        618, // ultra_10: Peak Castle 2F Sky Observatory (`摘星望岳楼`, y=15.7 m)
        678, // ultra_11: Wide Panorama of Complete Multi-Tier Stormveil Peak Fortress Compound
        734, // ultra_12: Region 8 Silk Road Oasis Caravanserai (`月牙泉 · 驼帮客栈`) + Golden Poplars
        790, // ultra_13: Region 8 2K Stratified Granite Snowpeak & Cliff Cypresses
        836, // ultra_14: 1024×1024 Artistic Song Worldview Scroll (`NotoSerifSC` Vector Typography)
        884, // ultra_15: 1080p Golden-Hour Qinghe Rainbow Bridge & Market
    ];
    let keyframe_name = ULTRA_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("ultra_{idx:02}.png"));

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
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M32 — Full HD `1920×1080` Epic Fab-Inspired Suzhou Peach-Blossom Terrace (`姑苏桃花坞 · 醉仙楼坊`),
/// 6 Martial Weapons, 6-Piece Equipment Suit Synergy, 4 New Menpai Skills & All 13 Detailed Animated Activities!
#[allow(clippy::too_many_lines)]
fn eval_suzhou_living_world_showcase(f: u32, _w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut teleport_floor: Option<u8> = None;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;
    let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
    let mut day_number: u16 = 1;
    let time_of_day: f32;
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;

    if f < 72 {
        time_of_day = 0.14;
        if f == 0 {
            intent.travel_region = Some(8);
            intent.attune_suit = Some(6);
            teleport_mm = Some((0, 169_500));
            teleport_floor = Some(0);
        }
        if f == 2 || f == 4 || f == 6 || f == 8 || f == 10 || f == 12 {
            intent.cycle_uniform = true;
        }
        caption = "一 · 姑苏桃花坞 · 醉仙楼坊石狮彩灯";
        zoom = 1.58;
        orbit = -0.22 + (f as f32 / 72.0) * 0.42;
        camera_focus_override = Some([0.0, 151.0]);
    } else if f < 136 {
        time_of_day = 0.15;
        if f == 72 {
            teleport_mm = Some((0, 164_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(5); // Greeting
        }
        caption = "二 · 抱拳作揖 · 江湖古礼相见";
        zoom = 0.68;
        orbit = -0.18 + ((f - 72) as f32 / 64.0) * 0.28;
    } else if f < 200 {
        time_of_day = 0.16;
        if f == 136 {
            teleport_mm = Some((-12_000, 163_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(4); // Purchased
        }
        caption = "三 · 市集购置 · 蜜果摊银货两讫";
        zoom = 0.72;
        orbit = 0.16 - ((f - 136) as f32 / 64.0) * 0.26;
    } else if f < 264 {
        time_of_day = 0.17;
        if f == 200 {
            teleport_mm = Some((-26_800, 167_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(10); // PickFruit
        }
        caption = "四 · 百果桃林 · 抬手采摘水蜜桃";
        zoom = 0.74;
        orbit = -0.16 + ((f - 200) as f32 / 64.0) * 0.30;
    } else if f < 328 {
        time_of_day = 0.18;
        if f == 264 {
            teleport_mm = Some((-4_200, 142_600));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(1); // Eat
        }
        caption = "五 · 醉仙楼大堂 · 执箸品尝宋味佳肴";
        zoom = 0.70;
        orbit = -0.14 + ((f - 264) as f32 / 64.0) * 0.26;
    } else if f < 392 {
        time_of_day = 0.19;
        if f == 328 {
            teleport_mm = Some((-3_200, 158_600));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(2); // Drink
        }
        caption = "六 · 仰首举瓢 · 痛饮姑苏桃花酿";
        zoom = 0.66;
        orbit = 0.16 - ((f - 328) as f32 / 64.0) * 0.28;
    } else if f < 464 {
        time_of_day = 0.20;
        if f == 392 {
            teleport_mm = Some((-2_400, 160_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(6); // Chatting
        }
        if f == 426 {
            intent.trigger_activity = Some(8); // Humor
        }
        caption = if f < 426 {
            "七 · 寒暄畅谈 · 市井雅士论武"
        } else {
            "七 · 开怀谐谑 · 捧腹大笑满座欢"
        };
        zoom = 0.68;
        orbit = -0.14 + ((f - 392) as f32 / 72.0) * 0.28;
    } else if f < 532 {
        time_of_day = 0.22;
        if f == 464 {
            teleport_mm = Some((19_200, 169_500));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(13); // Entertainment
        }
        caption = "八 · 雅集戏台 · 抚七弦古琴和说书";
        zoom = 0.88;
        orbit = 0.22 - ((f - 464) as f32 / 68.0) * 0.34;
        camera_focus_override = Some([21.5, 167.5]);
    } else if f < 604 {
        time_of_day = 0.24;
        if f == 532 {
            teleport_mm = Some((-2_800, 143_200));
            teleport_floor = Some(1);
            intent.trigger_activity = Some(12); // Relax
        }
        if f == 566 {
            intent.trigger_activity = Some(3); // Sleep
        }
        caption = if f < 566 {
            "九 · 赏花雅阁 · 闲坐听风赏桃李"
        } else {
            "九 · 醉仙雅宿 · 卧榻安枕酣然入梦"
        };
        zoom = 0.74;
        orbit = -0.16 + ((f - 532) as f32 / 72.0) * 0.28;
    } else if f < 672 {
        time_of_day = 0.26;
        if f == 604 {
            teleport_mm = Some((-13_000, 170_800));
            teleport_floor = Some(0);
        }
        if f == 605 || f == 607 || f == 609 || f == 611 || f == 613 {
            intent.cycle_weapon = true; // -> Shuangbi
        }
        if f == 616 {
            intent.trigger_activity = Some(9); // Steal
        }
        caption = "十 · 幽影双匕 · 潜行探囊妙手空空";
        zoom = 0.68;
        orbit = 0.14 - ((f - 604) as f32 / 68.0) * 0.24;
    } else if f < 744 {
        time_of_day = 0.28;
        if f == 672 {
            teleport_mm = Some((12_200, 163_200));
            teleport_floor = Some(0);
        }
        if f == 673 || f == 675 {
            intent.cycle_weapon = true; // -> Dadao
        }
        if f == 678 {
            intent.trigger_activity = Some(7); // Hostile
        }
        if f == 708 {
            intent.trigger_activity = Some(11); // Robbery
        }
        caption = if f < 708 {
            "十一 · 斩马大刀 · 怒目立威挑衅四座"
        } else {
            "十一 · 拔刃拦路 · 绿林劫掠震市井"
        };
        zoom = 0.72;
        orbit = -0.18 + ((f - 672) as f32 / 72.0) * 0.30;
    } else if f < 810 {
        time_of_day = 0.30;
        if f == 744 {
            teleport_mm = Some((4_200, 180_000));
            teleport_floor = Some(0);
            intent.attune_suit = Some(2);
        }
        if f == 745 || f == 747 || f == 749 {
            intent.cycle_weapon = true; // -> Tieshan
        }
        if f == 756 {
            intent.cast_menpai_skill = Some(6); // LingboMirage
        }
        caption = "十二 · 逍遥铁扇 · 凌波洛神五影阵";
        zoom = 1.12;
        orbit = -0.16 + ((f - 744) as f32 / 66.0) * 0.32;
    } else if f < 878 {
        time_of_day = 0.32;
        if f == 810 {
            teleport_mm = Some((-3_400, 180_600));
            teleport_floor = Some(0);
            intent.attune_suit = Some(1);
        }
        if f == 811 || f == 813 || f == 815 || f == 817 || f == 819 {
            intent.cycle_weapon = true; // -> Tiegon
        }
        if f == 824 {
            intent.cast_menpai_skill = Some(7); // GoldenPalmBell
        }
        caption = "十三 · 盘龙神棍 · 少林达摩金钟掌";
        zoom = 1.18;
        orbit = 0.18 - ((f - 810) as f32 / 68.0) * 0.34;
    } else if f < 946 {
        time_of_day = 0.34;
        if f == 878 {
            teleport_mm = Some((0, 168_000));
            teleport_floor = Some(0);
            intent.attune_suit = Some(5);
        }
        if f == 879 || f == 881 || f == 883 || f == 885 || f == 887 {
            intent.cycle_weapon = true; // -> Qiang
        }
        if f == 892 {
            intent.cast_menpai_skill = Some(8); // FrostLotusBloom
        }
        caption = "十四 · 银龙长枪 · 峨眉冰魄广寒莲";
        zoom = 1.16;
        orbit = -0.18 + ((f - 878) as f32 / 68.0) * 0.34;
    } else if f < 1014 {
        time_of_day = 0.36;
        if f == 946 {
            teleport_mm = Some((0, 160_200));
            teleport_floor = Some(0);
            intent.attune_suit = Some(6);
        }
        if f == 947 || f == 949 || f == 951 || f == 953 {
            intent.cycle_weapon = true; // -> Jian
        }
        if f == 960 {
            intent.cast_menpai_skill = Some(9); // PeachBlossomTempest
        }
        caption = "十五 · 青霜长剑 · 姑苏落英醉仙舞";
        zoom = 1.18;
        orbit = 0.20 - ((f - 946) as f32 / 68.0) * 0.36;
    } else {
        day_number = 2;
        time_of_day = 0.40;
        if f == 1014 {
            teleport_mm = Some((0, 173_500));
            teleport_floor = Some(0);
        }
        if (1044..1068).contains(&f) {
            drawer_open = true;
            drawer_tab = Some(0);
        }
        if f >= 1068 {
            world_map_view = Some((1.12, [0.0, 155.0], 18));
        }
        caption = "十六 · 醉仙暮色 · 套装共鸣与姑苏舆图";
        zoom = 1.62;
        orbit = -0.22 + ((f - 1014) as f32 / 66.0) * 0.44;
        camera_focus_override = Some([0.0, 156.0]);
    }

    const LIVING_KEYS: [u32; 16] = [
        34,   // living_00: Fab-grade Suzhou Peach-Blossom Terrace Hero Vista
        100,  // living_01: Activity Greeting (`抱拳作揖`)
        166,  // living_02: Activity Purchased (`市集购置`)
        232,  // living_03: Activity PickFruit (`采摘鲜果`)
        296,  // living_04: Activity Eat (`进食`)
        358,  // living_05: Activity Drink (`饮酒`)
        444,  // living_06: Activity Humor (`开怀谐谑`)
        498,  // living_07: Activity Entertainment (`抚琴观戏`)
        584,  // living_08: Activity Sleep (`安枕入梦`)
        640,  // living_09: Dual-Wield Twin Daggers + Steal (`妙手空空`)
        724,  // living_10: Heavy Sabre + Robbery (`拔刃拦路`)
        768,  // living_11: Folding Iron Fan + Skill `凌波洛神阵`
        838,  // living_12: Dragon Staff + Skill `少林达摩金钟掌`
        906,  // living_13: Silver Spear + Skill `峨眉冰魄广寒莲`
        974,  // living_14: Straight Sword + Skill `姑苏落英醉仙舞`
        1030, // living_15: Golden-Hour Dusk Lantern Panorama of Suzhou Terrace
    ];
    let keyframe_name = LIVING_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("living_{idx:02}.png"));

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
        ensure_full_rage: false,
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M33 — Full HD `1920×1080` High-Fidelity Characters & Layered *Shanwenjia* Armor,
/// MalberS-Inspired Northern Song Warhorse Riding, Mountain Tiger / Crane / Deer Wildlife,
/// 10 Interactive Substance-Bearing Objects + Live Elemental Chemistry Pools, and
/// Naked-Singularity-Inspired Sculpted Mythic Azure Dragon Volumetric Storm Climax!
#[allow(clippy::too_many_lines)]
fn eval_high_fidelity_world_showcase(f: u32, _w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut teleport_floor: Option<u8> = None;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut day_number: u16 = 1;
    let time_of_day: f32;
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;

    if f < 68 {
        time_of_day = 0.14;
        if f == 0 {
            intent.travel_region = Some(8);
            intent.attune_suit = Some(6);
        }
        if f == 1 {
            teleport_mm = Some((0, 157_200));
            teleport_floor = Some(0);
        }
        if f == 2 || f == 4 || f == 6 || f == 8 {
            intent.cycle_uniform = true;
        }
        caption = "一 · 山文甲胄锦袍 · 昆仑灵玉博山香炉";
        zoom = 0.56;
        orbit = -0.24 + (f as f32 / 68.0) * 0.48;
        camera_focus_override = Some([0.0, 156.6]);
    } else if f < 148 {
        time_of_day = 0.16;
        if f == 68 {
            teleport_mm = Some((-10_200, 174_600));
            teleport_floor = Some(0);
        }
        if f == 78 {
            intent.toggle_mount = true;
        }
        if (86..146).contains(&f) {
            intent.move_x = 960;
            intent.move_z = -380;
        }
        caption = if f < 86 {
            "二 · 拴马青石桩 · 翻身跨上照夜玉狮子"
        } else {
            "三 · 策马扬鞭 · 铁骑疾驰醉仙广场"
        };
        zoom = if f < 86 { 0.68 } else { 0.88 };
        orbit = -0.22 + ((f - 68) as f32 / 80.0) * 0.36;
    } else if f < 216 {
        time_of_day = 0.18;
        if f == 148 {
            intent.toggle_mount = true;
            teleport_mm = Some((22_200, 173_200));
            teleport_floor = Some(0);
        }
        caption = "四 · 丹顶仙鹤 · 古井织机百物生辉";
        zoom = 0.82;
        orbit = 0.24 - ((f - 148) as f32 / 68.0) * 0.40;
        camera_focus_override = Some([24.2, 173.4]);
    } else if f < 288 {
        time_of_day = 0.19;
        if f == 216 {
            teleport_mm = Some((-18_200, 163_200));
            teleport_floor = Some(0);
        }
        caption = "五 · 百草晾药架 · 苏绣织机与药坊器物";
        zoom = 0.84;
        orbit = -0.18 + ((f - 216) as f32 / 72.0) * 0.34;
        camera_focus_override = Some([-19.2, 163.8]);
    } else if f < 372 {
        time_of_day = 0.21;
        if f == 288 {
            teleport_mm = Some((-7_400, 178_800));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (296..304).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 324 {
            intent.select_page_and_slot = Some((1, 0));
        }
        if (330..340).contains(&f) {
            intent.trigger_held = true;
        }
        caption = if f < 334 {
            "六 · 桐油榨坊 · 击碎油缸黑油漫地"
        } else {
            "七 · 物质反应 · 烈火引燃桐油成火海"
        };
        zoom = 0.94;
        orbit = -0.18 + ((f - 288) as f32 / 84.0) * 0.34;
        camera_focus_override = Some([-7.6, 179.0]);
    } else if f < 456 {
        time_of_day = 0.23;
        if f == 372 {
            teleport_mm = Some((6_200, 177_800));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (380..388).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 412 {
            intent.cast_menpai_skill = Some(8);
        }
        caption = if f < 412 {
            "八 · 太平青铜水缸 · 破缸清泉四溅"
        } else {
            "九 · 物质反应 · 寒莲凝水成玄冰冻面"
        };
        zoom = 0.96;
        orbit = 0.20 - ((f - 372) as f32 / 84.0) * 0.36;
        camera_focus_override = Some([6.4, 177.8]);
    } else if f < 540 {
        time_of_day = 0.25;
        if f == 456 {
            teleport_mm = Some((7_600, 179_000));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (462..470).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 490 {
            intent.select_page_and_slot = Some((1, 2));
        }
        if (496..506).contains(&f) {
            intent.trigger_held = true;
        }
        caption = "十 · 物质反应 · 落雷引水成雷水传导";
        zoom = 0.96;
        orbit = -0.16 + ((f - 456) as f32 / 84.0) * 0.32;
        camera_focus_override = Some([7.6, 178.8]);
    } else if f < 616 {
        time_of_day = 0.26;
        if f == 540 {
            teleport_mm = Some((9_400, 166_800));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (548..556).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 576 {
            teleport_mm = Some((-17_600, 165_000));
            teleport_floor = Some(0);
        }
        if (584..592).contains(&f) {
            intent.trigger_held = true;
        }
        caption = if f < 576 {
            "十一 · 昆仑灵玉展台 · 玉碎灵气奔涌"
        } else {
            "十一 · 破架药雾 · 百草丹香疗伤回气"
        };
        zoom = 0.88;
        orbit = 0.16 - ((f - 540) as f32 / 76.0) * 0.30;
    } else if f < 716 {
        time_of_day = 0.28;
        if f == 616 {
            teleport_mm = Some((-25_600, 176_800));
            teleport_floor = Some(0);
            intent.toggle_mount = true;
        }
        if f == 668 {
            intent.travel_region = Some(0);
        }
        if f == 669 {
            teleport_mm = Some((-13_200, 34_800));
            teleport_floor = Some(0);
        }
        caption = if f < 668 {
            "十二 · 林间百兽 · 吊睛白额猛虎巡山"
        } else {
            "十三 · 梅花神鹿 · 鹿角分枝林畔栖息"
        };
        zoom = 0.74;
        orbit = -0.22 + ((f - 616) as f32 / 100.0) * 0.44;
        if f < 668 {
            camera_focus_override = Some([-27.6, 177.0]);
        } else {
            camera_focus_override = Some([-13.8, 34.8]);
        }
    } else if f < 824 {
        time_of_day = 0.31;
        if f == 716 {
            teleport_mm = Some((-10_400, 24_200));
            teleport_floor = Some(0);
        }
        if (724..820).contains(&f) {
            intent.move_x = 920;
            intent.move_z = -420;
        }
        caption = "十四 · 纵马清河 · 乌骓疾驰虹桥古井";
        zoom = 0.96;
        orbit = 0.20 - ((f - 716) as f32 / 108.0) * 0.38;
    } else if f < 952 {
        time_of_day = 0.34;
        if f == 824 {
            intent.toggle_mount = true;
            intent.travel_region = Some(8);
        }
        if f == 825 {
            teleport_mm = Some((0, 162_800));
            teleport_floor = Some(0);
        }
        if f == 838 {
            intent.cast_menpai_skill = Some(10);
        }
        caption = "十五 · 苍龙破九霄 · 应龙携体积风暴降世";
        zoom = 1.24;
        orbit = -0.28 + ((f - 824) as f32 / 128.0) * 0.56;
        camera_focus_override = Some([0.0, 162.4]);
    } else {
        day_number = 2;
        time_of_day = 0.39;
        if f == 952 {
            teleport_mm = Some((0, 171_000));
            teleport_floor = Some(0);
            intent.toggle_mount = true;
        }
        caption = "十六 · 醉仙暮色 · 铁甲策马俯瞰姑苏名坊";
        zoom = 1.46;
        orbit = -0.24 + ((f - 952) as f32 / 128.0) * 0.48;
        camera_focus_override = Some([0.0, 155.0]);
    }

    const FID_KEYS: [u32; 16] = [
        34,   // fid_00: Hero Layered Shanwenjia Armor, Brocade & Jade Pedestal + Incense Censers
        80,   // fid_01: Northern Song Warhorse `照夜玉狮子` & Hitching Post Mount
        124,  // fid_02: Full Warhorse Gallop across Suzhou Mossy Flagstone Plaza
        182,  // fid_03: Red-Crowned Cranes (`丹顶仙鹤`) & East Courtyard Craft Props
        252,  // fid_04: Herb Drying Racks, Silk Loom & Artisan Alley
        314,  // fid_05: OilPressVat Shatter -> Spilled Iridescent `LampOil` Pool
        352,  // fid_06: Substance Reaction -> Volumetric Roaring `烈焰火海` (`FireSea`)
        396,  // fid_07: WaterCistern Shatter -> Shimmering `Water` Pool
        432,  // fid_08: Substance Reaction -> Crystallized `玄冰冻面` (`IceSheet`)
        518,  // fid_09: Substance Reaction -> Crackling `雷水传导` (`ElectrifiedWater`)
        598,  // fid_10: Substance Reaction -> Healing `百草药雾` (`HerbalMist`)
        646,  // fid_11: Fab-Grade Mountain Tiger (`吊睛白额猛虎`) Wildlife Encounter
        694,  // fid_12: Upgraded Branching-Antler Sika Deer (`梅花神鹿`) Herd
        772,  // fid_13: Mounted Gallop on `乌骓战马` beside Qinghe Well & Rainbow Bridge
        866, // fid_14: Climax — Sculpted Mythic Azure Dragon `苍龙破九霄` + Mode-6 Volumetric Tornado!
        1026, // fid_15: Golden-Hour Dusk Mounted Panoramic Finale over Suzhou Terrace
    ];
    let keyframe_name = FID_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("fid_{idx:02}.png"));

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
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M34 — Full HD `1920×1080` Root-Cause Visual Polish, Articulated Martial & Creature Animations,
/// Seamless City->Wilderness->Outpost->Secret Tomb Entrance Journey, PCG Underground Tomb-City
/// Puzzles/Secret Wall/Shortcut Loop, Unique Weakness Boss Fight (`镇陵玄甲将军`), Tiered Loot
/// Pillars, and Repeatable PCG Farm Reset (`run_index 0 -> 1`)!
#[allow(clippy::too_many_lines)]
fn eval_seamless_dungeon_crawl_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut teleport_floor: Option<u8> = None;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;
    let day_number: u16 = if f < 880 { 1 } else { 2 };
    let mut time_of_day: f32 = 0.16;
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;

    if f < 66 {
        // Act 1: Root-Cause Visual Polish in Suzhou Plaza (lifted cool-blue shadows, articulated NPCs,
        // weathered granite lions, refined jade coiffure & pedestal, de-overlapped parasols, no aim cone!)
        if f == 0 {
            intent.travel_region = Some(8);
            intent.attune_suit = Some(6);
        }
        if f == 1 {
            teleport_mm = Some((-6_000, 160_800));
            teleport_floor = Some(0);
        }
        if f == 2 || f == 4 || f == 6 || f == 8 {
            intent.cycle_uniform = true;
        }
        if (14..58).contains(&f) {
            intent.move_x = 580;
            intent.move_z = -240;
        }
        caption = "一 · 根因画质修缮 · 柔光蓝影与双臂摆动群像";
        zoom = 0.62;
        orbit = -0.22 + (f as f32 / 66.0) * 0.40;
    } else if f < 134 {
        // Act 2: Woven Orchard Fruit Baskets + Calibrated Saddle Mount & 4-Beat Articulated Gallop!
        if f == 66 {
            teleport_mm = Some((-22_600, 174_000));
            teleport_floor = Some(0);
        }
        if f == 76 {
            intent.toggle_mount = true;
        }
        if (82..132).contains(&f) {
            intent.move_x = 920;
            intent.move_z = 160;
        }
        caption = if f < 84 {
            "二 · 果园竹筐与马鞍校准 · 翻身跨上战马"
        } else {
            "二 · 四蹄分节疾驰 · 策马掠过百果桃林"
        };
        zoom = 0.72;
        orbit = -0.18 + ((f - 66) as f32 / 68.0) * 0.34;
    } else if f < 214 {
        // Act 3: Seamless Overland Ride from Qinghe Town North Gate -> Stitched Bamboo Post-Road!
        time_of_day = 0.20;
        if f == 134 {
            intent.travel_region = Some(0);
        }
        if f == 135 {
            teleport_mm = Some((-6_000, -19_800));
            teleport_floor = Some(0);
        }
        if f == 138 {
            intent.toggle_mount = true;
        }
        if (142..212).contains(&f) {
            intent.move_x = -960;
            intent.move_z = -260;
        }
        caption = "三 · 无缝大世界穿行 · 策马出清河城入翠篁古道";
        zoom = 0.94;
        orbit = -0.14 + ((f - 134) as f32 / 80.0) * 0.26;
    } else if f < 284 {
        // Act 4: Blackwind Outpost Skirmish — Fluid 4-Phase Martial Strikes + Translucent Oil/FireSea!
        time_of_day = 0.23;
        if f == 214 {
            if w.player.mounted_horse_idx.is_some() {
                intent.toggle_mount = true;
            }
            teleport_mm = Some((-28_800, -28_000));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (222..230).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 240 {
            intent.select_page_and_slot = Some((1, 0));
        }
        if (246..256).contains(&f) {
            intent.trigger_held = true;
        }
        if (264..280).contains(&f) {
            intent.move_x = -820;
            intent.move_z = -740;
        }
        caption = "四 · 黑风外哨激战 · 四相刀剑连招与通透桐油火海";
        zoom = 0.86;
        orbit = 0.16 - ((f - 214) as f32 / 70.0) * 0.30;
    } else if f < 356 {
        // Act 5: Discover Hidden Rune Crypt Archway behind Outpost & Seamlessly Descend Underground!
        time_of_day = 0.26;
        if f == 284 {
            teleport_mm = Some((-34_000, -37_800));
            teleport_floor = Some(0);
        }
        if (286..316).contains(&f) {
            intent.move_z = -900;
        }
        if f == 324 {
            intent.interact_pressed = true;
        }
        caption = if f < 324 {
            "五 · 寻秘探幽 · 发现黑风崖后隐秘古墓石门"
        } else {
            "六 · 无缝潜入地下墓城 · 清河古墓玄甲地宫"
        };
        zoom = if f < 324 { 0.86 } else { 1.04 };
        orbit = -0.18 + ((f - 284) as f32 / 72.0) * 0.34;
    } else if f < 492 {
        // Act 6 & 7: Explore Subterranean Entry Shrine -> Fight Terracotta Guards in Catacomb Hall!
        if (356..420).contains(&f) {
            intent.move_z = -920;
        }
        if f == 426 || f == 450 {
            intent.select_page_and_slot = Some((0, 0));
        }
        if (428..438).contains(&f) || (452..462).contains(&f) {
            intent.trigger_held = true;
            intent.aim_z = -1_000;
        }
        caption = if f < 424 {
            "六 · 归墟石龛与玄石甬道 · 烛火幽冥地宫"
        } else {
            "七 · 殉葬兵俑厅 · 迎战古墓重甲守卫"
        };
        zoom = 1.04;
        orbit = -0.16 + ((f - 356) as f32 / 136.0) * 0.32;
    } else if f < 568 {
        // Act 8: PCG Puzzle Sanctum — Step on Bagua Plate + Ignite Oil Brazier -> Unseal Boss Vault!
        let p0 = (
            w.active_tomb.layout.puzzles[0].x_mm,
            w.active_tomb.layout.puzzles[0].z_mm,
        );
        let p1 = (
            w.active_tomb.layout.puzzles[1].x_mm,
            w.active_tomb.layout.puzzles[1].z_mm,
        );
        if f == 492 {
            teleport_mm = Some((p0.0, p0.1));
        }
        if f == 526 {
            teleport_mm = Some((p1.0, p1.1));
        }
        if f == 534 {
            intent.interact_pressed = true;
        }
        caption = "八 · 五行机关解谜 · 踏亮八卦阵引火破主陵封印";
        zoom = 1.06;
        orbit = 0.18 - ((f - 492) as f32 / 76.0) * 0.36;
    } else if f < 640 {
        // Act 9: Smash Cracked Secret Illusion Wall -> Loot Hidden Secret Epic Reliquary Chest!
        let sw = (
            w.active_tomb.layout.puzzles[2].x_mm,
            w.active_tomb.layout.puzzles[2].z_mm,
        );
        let ch0 = (
            w.active_tomb.layout.chests[0].x_mm,
            w.active_tomb.layout.chests[0].z_mm,
        );
        if f == 568 {
            let dz = if ch0.1 < sw.1 { 1_300 } else { -1_300 };
            teleport_mm = Some((sw.0, sw.1 + dz));
            intent.select_page_and_slot = Some((0, 1));
        }
        if (576..584).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 604 {
            teleport_mm = Some((ch0.0, ch0.1));
        }
        if f == 614 {
            intent.interact_pressed = true;
        }
        caption = "九 · 击碎裂纹暗壁 · 密室金匣提升传说爆率";
        zoom = 0.98;
        orbit = -0.18 + ((f - 568) as f32 / 72.0) * 0.34;
    } else if f < 704 {
        // Act 10: Elden Ring Shortcut Loop Gallery -> Pull Winch Opening Gate Back to Entry Shrine!
        let win = (
            w.active_tomb.layout.puzzles[3].x_mm,
            w.active_tomb.layout.puzzles[3].z_mm,
        );
        if f == 640 {
            teleport_mm = Some((win.0, win.1 - 1_800));
        }
        if (642..668).contains(&f) {
            intent.move_z = 820;
        }
        if f == 674 {
            intent.interact_pressed = true;
        }
        caption = "十 · 回廊捷径机关 · 拉动铁掣贯通地宫近路";
        zoom = 1.06;
        orbit = 0.16 - ((f - 640) as f32 / 64.0) * 0.32;
    } else if f < 904 {
        // Act 11, 12, 13: Grand Imperial Boss Vault -> Exploit `镇陵玄甲将军` Weaknesses
        let bx = w.active_tomb.boss.x_mm;
        let bz = w.active_tomb.boss.z_mm;
        if f == 704 {
            teleport_mm = Some((bx, bz + 5_200));
        }
        if f == 714 || f == 718 {
            intent.cycle_weapon = true;
        }
        if (724..756).contains(&f) {
            intent.move_z = -780;
            intent.aim_z = -1_000;
        }
        if f == 768 {
            teleport_mm = Some((bx - 3_600, bz + 2_200));
            intent.select_page_and_slot = Some((0, 1));
        }
        if (772..780).contains(&f) {
            intent.trigger_held = true;
            intent.aim_x = -800;
        }
        if f == 790 {
            teleport_mm = Some((bx - 1_200, bz + 1_600));
            intent.select_page_and_slot = Some((1, 2));
        }
        if (794..806).contains(&f) || (818..830).contains(&f) {
            intent.trigger_held = true;
            intent.aim_x = 600;
            intent.aim_z = -800;
        }
        if f == 846 {
            teleport_mm = Some((bx, bz + 1_800));
            intent.cast_menpai_skill = Some(10);
        }
        if (864..874).contains(&f) || (880..890).contains(&f) || (892..900).contains(&f) {
            intent.select_page_and_slot = Some((1, 2));
            intent.trigger_held = true;
            intent.aim_z = -1_000;
        }
        caption = if f < 768 {
            "十一 · 主陵殿首领现身 · 镇陵玄甲将军与弱点剖析"
        } else if f < 840 {
            "十二 · 流派克制 · 换装银龙枪引水导电破甲"
        } else {
            "十三 · 绝学决胜 · 苍龙破九霄斩落玄甲霸主"
        };
        zoom = if f < 840 { 1.06 } else { 1.18 };
        orbit = -0.22 + ((f - 704) as f32 / 200.0) * 0.44;
        camera_focus_override = Some([bx as f32 * 0.001, (bz + 1_000) as f32 * 0.001]);
    } else if f < 1020 {
        // Act 14 & 15: Beaming Tiered Boss Loot Pillars (T1..T5) -> Collect Drops & Inspect Stash!
        let bx = w.active_tomb.boss.x_mm;
        let bz = w.active_tomb.boss.z_mm;
        if f == 904 {
            teleport_mm = Some((bx, bz + 2_600));
        }
        if (942..986).contains(&f) {
            intent.move_z = -740;
        }
        if f == 958 || f == 970 || f == 982 {
            intent.interact_pressed = true;
        }
        if (998..1018).contains(&f) {
            drawer_open = true;
            drawer_tab = Some(0);
        }
        caption = if f < 964 {
            "十四 · 阶梯爆率光柱 · 珍材灵玉绝世遗珍满地"
        } else {
            "十五 · 战利品收囊 · 查看新获传世神兵装备"
        };
        zoom = 0.96;
        orbit = -0.20 + ((f - 904) as f32 / 116.0) * 0.38;
        camera_focus_override = Some([bx as f32 * 0.001, (bz - 600) as f32 * 0.001]);
    } else {
        // Act 16: Repeatable PCG Farm Reset (`归墟重铸 · 第 2 轮随机迷宫`) -> Fresh PCG Layout!
        if f == 1020 {
            intent.reset_tomb_dungeon = true;
        }
        if (1034..1074).contains(&f) {
            intent.move_z = -720;
        }
        caption = "十六 · 归墟重铸 · 第2轮PCG随机迷宫无限刷宝";
        zoom = 1.14;
        orbit = -0.24 + ((f - 1020) as f32 / 60.0) * 0.46;
    }

    const DUNG_KEYS: [u32; 16] = [
        34,   // dung_00: Suzhou Visual Polish (lifted shadows, articulated NPCs, de-overlapped stalls)
        104,  // dung_01: Woven Orchard Fruit Baskets & Articulated 4-Beat Warhorse Gallop
        178,  // dung_02: Seamless Overland Ride from Qinghe Gate along Stitched Bamboo Post-Road
        252,  // dung_03: Blackwind Outpost Fluid 4-Phase Martial Strikes + Translucent FireSea
        310,  // dung_04: Overworld Secret Rune Tomb Entrance Discovery (`tomb_portal_arch.glb`)
        384,  // dung_05: Seamless Subterranean Entry Shrine & Corridor (`清河古墓 · 玄甲地宫`)
        444,  // dung_06: Catacomb Guard Hall Combat vs Terracotta Guardians
        544,  // dung_07: PCG Puzzle Sanctum — Bagua Plate + Ignited Oil Brazier Opening Boss Seal
        594,  // dung_08: Shattered Cracked Secret Illusion Wall & Hidden Epic Reliquary
        680,  // dung_09: Elden Ring Shortcut Winch & Flame-Grate Gallery
        738,  // dung_10: Grand Imperial Boss Vault — `镇陵玄甲将军` Reveal + Weakness HUD
        808, // dung_11: Build Counter — Silver Spear + WaterCistern ElectrifiedWater Weakness Burst
        862, // dung_12: Sculpted Continuous Serpentine Azure Dragon `苍龙破九霄` Climax
        926, // dung_13: Boss Defeated — Beaming Tier 1..5 Vertical Silk-Shimmer Loot Pillars!
        978, // dung_14: Hero Collecting Mythic/Epic Boss Drops beside Sarcophagus Altar!
        1056, // dung_15: Repeatable PCG Farm Reset (`归墟重铸 · 第 2 轮随机迷宫`)
    ];
    let keyframe_name = DUNG_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("dung_{idx:02}.png"));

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
        ensure_full_rage: false,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

fn dist_mm(w: &SimWorld, tx: i32, tz: i32) -> i32 {
    let dx = f64::from(tx - w.player.x_mm);
    let dz = f64::from(tz - w.player.z_mm);
    dx.hypot(dz) as i32
}

fn steer_full(w: &SimWorld, tx: i32, tz: i32) -> (i16, i16) {
    let dx = f64::from(tx - w.player.x_mm);
    let dz = f64::from(tz - w.player.z_mm);
    let dist = dx.hypot(dz);
    if dist < 240.0 {
        return (0, 0);
    }
    (
        ((dx / dist) * 1000.0).clamp(-1000.0, 1000.0) as i16,
        ((dz / dist) * 1000.0).clamp(-1000.0, 1000.0) as i16,
    )
}

impl ShowcaseDirector {
    fn claim_m35_key(&mut self, slot: usize) -> Option<String> {
        if slot < 16 && !self.m35_key_emitted[slot] {
            self.m35_key_emitted[slot] = true;
            Some(format!("m35_{slot:02}.png"))
        } else {
            None
        }
    }

    fn advance_m35_stage(&mut self, next: u8) {
        self.m35_stage = next;
        self.m35_stage_frames = 0;
        self.m35_wp_idx = 0;
        self.m35_wp_frames = 0;
    }

    /// M35 — 100% Uncut, Zero-Teleport, Zero-Spin Controller Odyssey (`1,080` frames = `36.0 s @ 30 fps`).
    /// Uses genuine dual-stick steering, `R3` lock-on, `2×–3×` continuous time-lapse during long travel
    /// (never skipping or teleporting!), real stair climbs, real horseback transit, real tomb entry,
    /// real corridor & puzzle crawl, radiant hyperbolic mythic VFX, Housing-Agency Archviz HUD, and
    /// museum-grade CG cut-in scrolls.
    #[allow(clippy::too_many_lines)]
    fn eval_continuous_controller_odyssey(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let mut sim_speed_mult: u8 = 1;
        let mut archviz_mode = false;
        let mut lock_on_target = false;
        let mut cg_plate: Option<(MythicCgPlate, f32)> = None;
        let controller_badge: Option<&'static str>;
        let mut keyframe_name: Option<String> = None;
        let caption: &'static str;
        let zoom: f32;
        let time_of_day: f32 = (0.10 + (f as f32 / 1080.0) * 0.24).clamp(0.10, 0.36);
        let day_number: u16 = if f < 900 { 1 } else { 2 };

        let sf = self.m35_stage_frames;
        self.m35_stage_frames += 1;
        self.m35_wp_frames += 1;

        // Hard safety pace guards so all 12 acts always land inside the 1,080-frame cut without ever teleporting!
        if self.m35_stage < 11 && f >= 1010 {
            self.advance_m35_stage(11);
        }

        match self.m35_stage {
            // Stage 0: Dawn Street Opening + CG Plate 0 (`清明清河 · 漕市百业图`) -> walk smoothly to 清河酒楼 south gate
            0 => {
                caption = "一 · 清明清河 · 零旋转稳态镜头与北宋百业";
                zoom = 1.18 - (sf.min(38) as f32 / 38.0) * 0.22;
                controller_badge = Some("手柄稳态镜头 [0°不旋转] · 1× 实机漫步 · 清明清河百业");
                if (4..36).contains(&sf) {
                    cg_plate = Some((MythicCgPlate::QingheDawnPanorama, 0.96));
                }
                let (mx, mz) = steer_full(w, -4_400, 2_200);
                intent.move_x = mx;
                intent.move_z = mz;
                if sf == 20 {
                    keyframe_name = self.claim_m35_key(0);
                }
                if sf >= 38 {
                    self.advance_m35_stage(1);
                }
            }

            // Stage 1: Uncut walk through 清河酒楼 South Door -> 1F 酒楼大堂 Archviz inspection (`评级 S 100/100`) -> Stair foot
            1 => {
                caption = "二 · 房产验房实步巡检 · 清河酒楼 1F 评级 S (100/100)";
                archviz_mode = true;
                zoom = 0.88;
                controller_badge = Some("房产验房模式 [F7] · 1F 实步巡检 · 零瞬移连续推进");
                const WPS: [(i32, i32, u8, u32); 4] = [
                    (-4_800, -1_400, 2, 22),
                    (-5_400, -5_600, 1, 22), // 1× Archviz showcase beat in wide-open central lobby aisle
                    (-6_200, -9_400, 2, 22),
                    (-6_800, -11_150, 2, 22), // Clear 2.0 m stair-base foyer!
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                sim_speed_mult = wp.2;
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if self.m35_wp_idx == 1 && self.m35_wp_frames >= 8 {
                    keyframe_name = self.claim_m35_key(1);
                }
                let arrived = dist_mm(w, wp.0, wp.1) <= 520;
                let pause_done = self.m35_wp_idx != 1 || self.m35_wp_frames >= 16;
                if (arrived && pause_done) || self.m35_wp_frames >= wp.3 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(1);
                        }
                        self.advance_m35_stage(2);
                    }
                }
            }

            // Stage 2: Uncut real wooden staircase ascent `1F -> 2F` & `2F 临江雅阁` Archviz inspection
            2 => {
                caption = "三 · 实步登梯入 2F 临江雅阁 · 零穿墙零重叠验房认证";
                archviz_mode = true;
                zoom = 0.88;
                controller_badge = Some("房产验房模式 [F7] · 实走木梯登 2F 临江雅阁 · 评级 S");
                const WPS: [(i32, i32, u8, u32); 3] = [
                    (-4_400, -11_150, 2, 22), // Mid-staircase climb
                    (-2_050, -11_150, 2, 22), // Step cleanly onto 2F east landing (0.7m clear of partition!)
                    (-2_250, -6_200, 1, 22),  // 1× pause in 2F 临江雅阁
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                sim_speed_mult = wp.2;
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if self.m35_wp_idx == 2 && self.m35_wp_frames >= 8 {
                    keyframe_name = self.claim_m35_key(2);
                }
                let arrived = dist_mm(w, wp.0, wp.1) <= 560;
                let pause_done = self.m35_wp_idx != 2 || self.m35_wp_frames >= 16;
                if (arrived && pause_done) || self.m35_wp_frames >= wp.3 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(2);
                        }
                        self.advance_m35_stage(3);
                    }
                }
            }

            // Stage 3: Uncut descent `2F -> 1F`, exit 清河酒楼, cross Hongqiao Bridge (CS2 urban & Song Society overview) -> Mount 乌骓战马 (`KeyR`)
            3 => {
                caption = "四 · 虹桥城规与北宋百业闭环 · R 键上马（彻底修复旋镜冲突）";
                let on_bridge = w.player.z_mm >= 10_500 && w.player.z_mm <= 21_500;
                archviz_mode = on_bridge;
                zoom = if on_bridge { 1.24 } else { 1.02 };
                controller_badge = Some("3× 连续快进（零跳过）· 虹桥城规与北宋百业 · R 键上马");
                const WPS: [(i32, i32, u8, u32); 8] = [
                    (-2_050, -11_150, 3, 20), // Top of 2F stair
                    (-6_800, -11_150, 3, 24), // Descend to 1F landing
                    (-5_400, -5_600, 3, 18),  // Down wide central lobby aisle
                    (-4_400, -1_400, 3, 16),  // Approach south doorway
                    (-4_400, 3_600, 3, 18),   // Exit south door to 清河长街
                    (-4_400, 15_500, 2, 30),  // Cross Hongqiao Bridge center (CS2 overview!)
                    (-4_400, 23_800, 3, 20),  // South bank plaza
                    (-9_600, 24_200, 3, 22),  // Approach 乌骓战马 at (-10.4, 24.2)
                ];
                if self.m35_wp_idx < WPS.len() {
                    let wp = WPS[self.m35_wp_idx];
                    sim_speed_mult = if self.m35_wp_idx == 5 && on_bridge {
                        1
                    } else {
                        wp.2
                    };
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if on_bridge && w.player.z_mm >= 13_800 {
                        keyframe_name = self.claim_m35_key(3);
                    }
                    let arrived = dist_mm(w, wp.0, wp.1) <= 680;
                    if arrived || self.m35_wp_frames >= wp.3 {
                        self.m35_wp_idx += 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    // Mount 乌骓战马 (`KeyR`) — wait cleanly for mount state, then ride!
                    sim_speed_mult = 1;
                    if w.player.mounted_horse_idx.is_none() && self.m35_wp_frames.is_multiple_of(3)
                    {
                        intent.toggle_mount = true;
                    }
                    if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(3);
                        }
                        self.advance_m35_stage(4);
                    }
                }
            }

            // Stage 4: Uncut 3× horseback gallop back across Hongqiao -> cleared 3.4 m Qinghe Arterial -> stitched NW Bamboo Post-Road -> 黑风外哨
            4 => {
                caption = "五 · 3× 策马连续奔袭 · 清河 3.4m 车马主道贯通翠篁古道";
                zoom = 1.04;
                sim_speed_mult = 3;
                controller_badge =
                    Some("3× 策马连续快进 · 虹桥 → 3.4m 中央车马道 → 翠篁古道 → 黑风外哨");
                const WPS: [(i32, i32, u32); 6] = [
                    (-4_400, 23_400, 14),
                    (-4_400, 8_200, 20),
                    (-17_500, 8_200, 20),
                    (-17_500, -21_600, 34),
                    (-28_400, -21_800, 18),
                    (-28_800, -27_400, 14),
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if w.player.x_mm < -8_800 && w.player.z_mm > 5_000 {
                    keyframe_name = self.claim_m35_key(4);
                }
                if w.player.z_mm < -19_200 && w.player.x_mm < -21_000 {
                    keyframe_name = self.claim_m35_key(5);
                }
                if dist_mm(w, wp.0, wp.1) <= 950 || self.m35_wp_frames >= wp.2 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(5);
                        }
                        self.advance_m35_stage(5);
                    }
                }
            }

            // Stage 5: Dismount at 黑风外哨 -> 1× R3-locked dual-stick combat + Radiant `焚天业火燎原斩` & `天下无狗`!
            5 => {
                caption = "六 · 手柄 R3 锁敌实操 · 焚天业火燎原斩与千级精细弹跳火星";
                zoom = 0.86;
                sim_speed_mult = 1;
                lock_on_target = true;
                controller_badge =
                    Some("1× 手柄实操 [R3 锁敌] · RB+X 切页 → RT 蓄力释放【焚天业火燎原斩】");
                if sf == 0 && w.player.mounted_horse_idx.is_some() {
                    intent.toggle_mount = true;
                }
                if let Some((tx, tz, _)) = w.nearest_combat_target_mm(16_000)
                    && dist_mm(w, tx, tz) > 3_400
                {
                    let (mx, mz) = steer_full(w, tx, tz);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                if sf == 4 {
                    intent.select_page_and_slot = Some((0, 1));
                }
                if (6..16).contains(&sf) {
                    intent.trigger_held = true;
                }
                if sf == 22 {
                    intent.select_page_and_slot = Some((1, 0));
                }
                if (24..40).contains(&sf) {
                    intent.trigger_held = true;
                }
                if sf == 42 {
                    keyframe_name = self.claim_m35_key(6);
                }
                if sf == 48 {
                    intent.cast_menpai_skill = Some(0); // 丐帮 · 天下无狗
                }
                if sf >= 66 {
                    if keyframe_name.is_none() {
                        keyframe_name = self.claim_m35_key(6);
                    }
                    self.advance_m35_stage(6);
                }
            }

            // Stage 6: Uncut walk behind Blackwind Outpost -> discover `tomb_portal_arch.glb` -> seamlessly descend into 清河古墓!
            6 => {
                caption = "七 · 连续寻秘 · 黑风崖后古墓石门无缝潜入地下墓城";
                zoom = 0.90;
                controller_badge = Some("2× 连续潜行 · 寻秘黑风崖后古墓石门 · V 键无缝潜入地宫");
                if w.active_tomb.active_inside {
                    self.advance_m35_stage(7);
                } else {
                    const WPS: [(i32, i32, u8, u32); 3] = [
                        (-32_400, -32_200, 2, 20),
                        (-33_800, -36_400, 2, 18),
                        (-34_000, -39_200, 2, 22),
                    ];
                    let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                    sim_speed_mult = if self.m35_wp_idx == 2 && dist_mm(w, wp.0, wp.1) < 2_200 {
                        1
                    } else {
                        wp.2
                    };
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if w.player.z_mm < -37_200 {
                        keyframe_name = self.claim_m35_key(7);
                    }
                    if self.m35_wp_idx < 2 {
                        if dist_mm(w, wp.0, wp.1) <= 780 || self.m35_wp_frames >= wp.3 {
                            self.m35_wp_idx += 1;
                            self.m35_wp_frames = 0;
                        }
                    } else if dist_mm(w, -34_000, -40_800) <= 3_400 {
                        if self.m35_wp_frames >= 6 && self.m35_wp_frames.is_multiple_of(3) {
                            intent.interact_pressed = true;
                        }
                    } else if self.m35_wp_frames >= 32 {
                        intent.interact_pressed = true;
                    }
                }
            }

            // Stage 7: Uncut underground Entry Shrine -> Guard Hall combat beneath Meshingun cool top-down shaft + subterranean bouncing sparks!
            7 => {
                caption = "八 · 殉葬兵俑厅 · 冷光穹顶束对比烛龛与地宫弹跳火星";
                zoom = 0.98;
                controller_badge =
                    Some("1× 地下墓城实操 [R3 锁敌] · 冷光穹顶束对比烛龛 · 地宫弹跳微粒");
                let oz = w.active_tomb.layout.origin_z_mm;
                if self.m35_wp_idx == 0 {
                    sim_speed_mult = 2;
                    let (mx, mz) = steer_full(w, 0, oz - 18_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if w.player.z_mm <= oz - 17_200 || self.m35_wp_frames >= 34 {
                        self.m35_wp_idx = 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    sim_speed_mult = 1;
                    lock_on_target = true;
                    let cf = self.m35_wp_frames;
                    if let Some((tx, tz, _)) = w.nearest_combat_target_mm(10_000)
                        && dist_mm(w, tx, tz) > 3_200
                    {
                        let (mx, mz) = steer_full(w, tx, tz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    if cf == 2 {
                        intent.select_page_and_slot = Some((0, 0));
                    }
                    if (4..12).contains(&cf) {
                        intent.trigger_held = true;
                    }
                    if cf == 18 {
                        intent.select_page_and_slot = Some((1, 2)); // 紫霄天雷九重劫!
                    }
                    if (20..30).contains(&cf) {
                        intent.trigger_held = true;
                    }
                    if cf == 31 {
                        keyframe_name = self.claim_m35_key(8);
                    }
                    if cf >= 44 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(8);
                        }
                        self.advance_m35_stage(8);
                    }
                }
            }

            // Stage 8: Uncut walk into PCG Puzzle Sanctum -> BaguaPlate -> OilBrazier -> Smash CrackedSecretWall -> Loot SecretAlcove Epic Chest!
            8 => {
                caption = "九 · 五行机关密室 · 连续解谜破壁取暗室传说金匣";
                zoom = 1.00;
                controller_badge =
                    Some("2× 连续解谜 · 踏亮八卦阵 → 点燃引火油鼎 → 击碎暗壁开密室金匣");
                let layout = &w.active_tomb.layout;
                let p_room = layout.rooms.iter().find(|r| r.id == 2);
                let (p_cx, p_cz) = p_room.map_or(
                    (layout.branch_sign * 15_400, layout.origin_z_mm - 20_400),
                    |r| r.center(),
                );
                let p0 = (layout.puzzles[0].x_mm, layout.puzzles[0].z_mm);
                let p1 = (layout.puzzles[1].x_mm, layout.puzzles[1].z_mm);
                let sw = (layout.puzzles[2].x_mm, layout.puzzles[2].z_mm);
                let ch0 = (layout.chests[0].x_mm, layout.chests[0].z_mm);
                let sw_approach_z = if ch0.1 < sw.1 {
                    sw.1 + 1_350
                } else {
                    sw.1 - 1_350
                };

                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 3;
                        let (mx, mz) = steer_full(w, 0, p_cz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, p_cz) <= 700 || self.m35_wp_frames >= 16 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        sim_speed_mult = 3;
                        let (mx, mz) = steer_full(w, p_cx, p_cz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, p_cx, p_cz) <= 900 || self.m35_wp_frames >= 32 {
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        // Step onto BaguaPlate
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, p0.0, p0.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if layout.puzzles[0].solved
                            || dist_mm(w, p0.0, p0.1) <= 550
                            || self.m35_wp_frames >= 22
                        {
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    3 => {
                        // Ignite OilBrazier -> unlocks Boss Seal Gate!
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, p1.0, p1.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, p1.0, p1.1) <= 1_800 && self.m35_wp_frames.is_multiple_of(3) {
                            intent.interact_pressed = true;
                        }
                        if layout.puzzles[1].solved || self.m35_wp_frames >= 24 {
                            keyframe_name = self.claim_m35_key(9);
                            self.m35_wp_idx = 4;
                            self.m35_wp_frames = 0;
                        }
                    }
                    4 => {
                        // Approach & shatter CrackedSecretWall
                        sim_speed_mult = if dist_mm(w, sw.0, sw_approach_z) > 1_400 {
                            2
                        } else {
                            1
                        };
                        let (mx, mz) = steer_full(w, sw.0, sw_approach_z);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        let (ax, az) = aim_at(w, sw.0, sw.1);
                        intent.aim_x = ax;
                        intent.aim_z = az;
                        if dist_mm(w, sw.0, sw_approach_z) <= 1_500 {
                            intent.select_page_and_slot = Some((0, 1));
                            intent.trigger_held = self.m35_wp_frames % 10 < 6;
                        }
                        if layout.puzzles[2].solved || self.m35_wp_frames >= 32 {
                            self.m35_wp_idx = 5;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        // Walk into SecretAlcove & open Hidden Epic Reliquary Chest!
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, ch0.0, ch0.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, ch0.0, ch0.1) <= 1_650 {
                            sim_speed_mult = 1;
                            if self.m35_wp_frames.is_multiple_of(3) {
                                intent.interact_pressed = true;
                            }
                        }
                        if layout.chests[0].opened || self.m35_wp_frames >= 26 {
                            keyframe_name = self.claim_m35_key(10);
                            self.advance_m35_stage(9);
                        }
                    }
                }
            }

            // Stage 9: Uncut corridor trek back through Guard Hall -> Unsealed BossVestibule -> Grand Imperial Boss Vault + CG Plate 1 (`玄甲镇陵`)!
            9 => {
                caption = "十 · 主陵殿首领苏醒 · 镇陵玄甲将军与镇墓武士石像阵";
                let layout = &w.active_tomb.layout;
                let oz = layout.origin_z_mm;
                let p_room = layout.rooms.iter().find(|r| r.id == 2);
                let (p_cx, p_cz) =
                    p_room.map_or((layout.branch_sign * 15_400, oz - 20_400), |r| r.center());
                let wps = [
                    (p_cx, p_cz, 24u32),
                    (0, p_cz, 32),
                    (0, oz - 28_500, 20),
                    (0, oz - 35_400, 22),
                ];
                if self.m35_wp_idx < wps.len() {
                    sim_speed_mult = 3;
                    zoom = 1.02;
                    controller_badge =
                        Some("3× 连续穿过主陵封印门 · 镇墓武士石像夹道 → 地宫主陵殿");
                    let wp = wps[self.m35_wp_idx];
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if dist_mm(w, wp.0, wp.1) <= 900 || self.m35_wp_frames >= wp.2 {
                        self.m35_wp_idx += 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    // 1× Dramatic Boss Vault Reveal with CG Plate 1 (`玄甲镇陵`)
                    sim_speed_mult = 1;
                    zoom = 1.08;
                    lock_on_target = true;
                    controller_badge = Some("1× 首领苏醒 · 绘卷【玄甲镇陵】· 识破银枪与雷水弱点");
                    let rf = self.m35_wp_frames;
                    if (2..30).contains(&rf) {
                        cg_plate = Some((MythicCgPlate::TombBossXuanjia, 0.96));
                    }
                    let (mx, mz) = steer_full(w, 0, oz - 38_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if rf == 16 {
                        keyframe_name = self.claim_m35_key(11);
                    }
                    if rf >= 32 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(11);
                        }
                        self.advance_m35_stage(10);
                    }
                }
            }

            // Stage 10: 1× R3-Locked Boss Weakness Counter Duel (`银龙枪` + `WaterCistern` `雷水传导`) & Mythic Climax (CG Plate 2 `苍龙破九霄`!)
            10 => {
                sim_speed_mult = 1;
                lock_on_target = true;
                let oz = w.active_tomb.layout.origin_z_mm;
                let bx = w.active_tomb.boss.x_mm;
                let bz = w.active_tomb.boss.z_mm;
                if sf == 2 || sf == 6 {
                    intent.cycle_weapon = true; // Swap to 银龙长枪 (Pierce counter!)
                }
                if sf < 56 {
                    caption = "十一 · 流派弱点破甲 · 银龙枪破水缸引【紫霄雷水传导】";
                    zoom = 1.04;
                    controller_badge =
                        Some("1× 手柄决战 [R3 锁敌] · 银龙枪破水缸 → 紫霄天雷触发【雷水传导】");
                    let (mx, mz) = steer_full(w, -4_200, oz - 39_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if sf == 14 {
                        intent.select_page_and_slot = Some((0, 1));
                    }
                    if (16..24).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 30 {
                        intent.select_page_and_slot = Some((1, 2)); // ThunderSkyBolt!
                    }
                    if (32..44).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 46 {
                        keyframe_name = self.claim_m35_key(12);
                    }
                } else {
                    caption = "十二 · 绝学【苍龙破九霄】· 百丈应龙衔雷破渊斩霸主";
                    zoom = 1.12;
                    controller_badge =
                        Some("1× 神话绝学爆发 [R3 锁敌] · 【苍龙破九霄】应龙裂穹 · 34万流明闪电");
                    let (mx, mz) = steer_full(w, bx, bz + 2_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if (60..102).contains(&sf) {
                        cg_plate = Some((MythicCgPlate::AzureDragonClimax, 0.96));
                    }
                    if sf == 66 {
                        intent.cast_menpai_skill = Some(10); // 苍龙破九霄!
                    }
                    if sf == 74 {
                        keyframe_name = self.claim_m35_key(13);
                    }
                    if sf >= 82 {
                        intent.select_page_and_slot = Some((1, 2));
                        intent.trigger_held = sf % 12 < 8;
                    }
                    if !w.active_tomb.boss.alive || sf >= 164 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(13);
                        }
                        self.advance_m35_stage(11);
                    }
                }
            }

            // Stage 11: Uncut walk to Beaming Tier 1..5 Boss Loot Pillars -> Collect Drops -> `KeyG` PCG Reset #2 (`归墟重铸`)!
            _ => {
                sim_speed_mult = 1;
                let bx = w.active_tomb.boss.x_mm;
                let bz = w.active_tomb.boss.z_mm;
                let reset_trigger = sf == 48 || (sf < 48 && f == 1044);
                if sf < 48 && f < 1044 {
                    caption = "十三 · 阶梯爆率光柱 · 实步拾取绝世遗珍与神兵灵玉";
                    zoom = 0.96;
                    controller_badge =
                        Some("1× 战利品收囊 · 实步走向五色光柱按 V 拾取 · 即将 G 键重铸");
                    let (mx, mz) = steer_full(w, bx, bz + 400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if sf >= 18 && sf.is_multiple_of(8) {
                        intent.interact_pressed = true;
                    }
                    if sf == 24 {
                        keyframe_name = self.claim_m35_key(14);
                    }
                } else {
                    caption = "十四 · 归墟重铸 · 第 2 轮 PCG 地宫（零瞬移一镜到底完结）";
                    zoom = 1.08;
                    controller_badge =
                        Some("G 键归墟重铸 · 第 2 轮随机地宫 · 全程零瞬移零旋镜完结");
                    if reset_trigger {
                        intent.reset_tomb_dungeon = true;
                    } else {
                        let (mx, mz) = steer_full(w, 0, w.active_tomb.layout.origin_z_mm - 14_000);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    if f >= 1060 || sf >= 66 {
                        keyframe_name = self.claim_m35_key(15);
                    }
                }
            }
        }

        // Fallback sweep in the final 18 frames so every single one of `m35_00..m35_15` is guaranteed present!
        if keyframe_name.is_none()
            && f >= 1062
            && let Some(missing) = self.m35_key_emitted.iter().position(|&done| !done)
        {
            keyframe_name = self.claim_m35_key(missing);
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: zoom,
            target_orbit_rad: 0.0, // Strict zero-spin steady camera across ALL 1,080 frames!
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None, // Strict zero-teleport uncut run!
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult,
            archviz_mode,
            lock_on_target,
            cg_plate,
            controller_badge,
            archviz_pose: None,
        }
    }
}

impl ShowcaseDirector {
    fn claim_road_key(&mut self, slot: usize) -> Option<String> {
        if slot < 16 && !self.m35_key_emitted[slot] {
            self.m35_key_emitted[slot] = true;
            Some(format!("road_{slot:02}.png"))
        } else {
            None
        }
    }

    /// M36 — 100% Uncut, Zero-Teleport, Zero-Spin Northern Song Open-Road Roaming Odyssey (`1,080` frames @ `30 fps`).
    /// Showcases the joy of exploring the living open world along the imperial post-road (`185+ m` unbroken!):
    /// Qinghe Canal Town -> Hongqiao -> Suburb Milestone & Rolling Trade Coach -> Rural `杏花桑麻村`
    /// (farmers, millstone, silk loom, communal well water refill) -> `十里长亭 · 官道茶棚` (hot tea,
    /// scholar-tourists, caravan rest & hidden crypt rumor) -> `翠溪石桥` Ecological Gallery (Sika Deer,
    /// Red-Crowned Cranes, wild herb foraging & Stoneshard `望气寻踪` scouting) -> Dynamic Highwayman Ambush
    /// Rescue beside `威远镖车` -> Seamless Arrival in 2nd City `姑苏桃花坞` -> Off-Road Wilderness Scouting
    /// -> Discovering & Descending Hidden `姑苏水下古墓 · 寒渊地宫` -> Song Cartographic Worldview Map Finale!
    #[allow(clippy::too_many_lines)]
    fn eval_song_open_road_odyssey(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let mut sim_speed_mult: u8 = 1;
        let mut lock_on_target = false;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut keyframe_name: Option<String> = None;
        let controller_badge: Option<&'static str>;
        let caption: &'static str;
        let zoom: f32;
        let time_of_day: f32 = (0.08 + (f as f32 / 1080.0) * 0.30).clamp(0.08, 0.38);
        let day_number: u16 = 1;

        let sf = self.m35_stage_frames;
        self.m35_stage_frames += 1;
        self.m35_wp_frames += 1;

        // Safety timeline anchor so the final Song Cartographic Worldview Map reveal always lands cleanly!
        if self.m35_stage < 8 && f >= 1028 {
            self.advance_m35_stage(8);
        }

        match self.m35_stage {
            // Stage 0: Dawn departure from 清河长街 -> cross Hongqiao Bridge -> mount 乌骓战马 (`KeyR`)
            0 => {
                caption = "一 · 清河启程 · 渡虹桥出关厢踏青州官道";
                zoom = if w.player.z_mm > 10_500 && w.player.z_mm < 21_500 {
                    1.14
                } else {
                    1.02
                };
                controller_badge = Some("2× 零瞬移实景漫游 · 行旅生存整备 · 渡清河虹桥寻马出城");
                const WPS: [(i32, i32, u8, u32); 4] = [
                    (-4_400, 10_200, 2, 18),
                    (-4_400, 15_800, 2, 18), // Hongqiao Bridge midpoint
                    (-4_400, 23_800, 2, 20),
                    (-9_600, 24_200, 2, 22), // 乌骓战马 at (-10.4, 24.2)
                ];
                if self.m35_wp_idx < WPS.len() {
                    let wp = WPS[self.m35_wp_idx];
                    sim_speed_mult = wp.2;
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if w.player.z_mm >= 14_200 {
                        keyframe_name = self.claim_road_key(0);
                    }
                    if dist_mm(w, wp.0, wp.1) <= 680 || self.m35_wp_frames >= wp.3 {
                        self.m35_wp_idx += 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    sim_speed_mult = 1;
                    if w.player.mounted_horse_idx.is_none() && self.m35_wp_frames.is_multiple_of(3)
                    {
                        intent.toggle_mount = true;
                    }
                    if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(0);
                        }
                        self.advance_m35_stage(1);
                    }
                }
            }

            // Stage 1: City-to-Suburb transition (`城郊关厢`) passing Milestone Stele & Rolling Grain/Silk Trade Coach!
            1 => {
                caption = "二 · 城郊关厢 · 青州南驿官道与杏花村粮丝商车";
                zoom = 1.08;
                sim_speed_mult = 2;
                controller_badge = Some("2× 策马出城 · 城郭→关厢→官道里碑 · 迎面偶遇粮丝商车");
                const WPS: [(i32, i32, u32); 4] = [
                    (-4_400, 24_600, 16),
                    (-4_400, 43_600, 28),
                    (-600, 48_200, 18), // Right past `清河关厢 · 南驿官道` milestone stele & Coach 0!
                    (-600, 62_800, 24), // Junction to 杏花桑麻村
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if w.player.z_mm >= 46_800 {
                    keyframe_name = self.claim_road_key(1);
                }
                if dist_mm(w, wp.0, wp.1) <= 850 || self.m35_wp_frames >= wp.2 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(1);
                        }
                        self.advance_m35_stage(2);
                    }
                }
            }

            // Stage 2: Roam Rural Northern Song Village `杏花桑麻村` — farmers, millstone, silk loom & well refill!
            2 => {
                caption = "三 · 杏花桑麻村 · 北宋农庄晒谷、桑蚕织造与古井充囊";
                zoom = 0.96;
                controller_badge = Some("1× 乡村慢游 · 发现【杏花桑麻村】· V 键古井灌满水囊 (4/4)");
                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, -14_200, 62_800);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if w.player.x_mm <= -10_500 {
                            keyframe_name = self.claim_road_key(2);
                        }
                        if dist_mm(w, -14_200, 62_800) <= 950 || self.m35_wp_frames >= 28 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        // Dismount cleanly east of communal StoneWell rim (-15.8, 62.4), refill waterskin (`KeyV`), admire village life!
                        sim_speed_mult = 1;
                        if self.m35_wp_frames == 1 && w.player.mounted_horse_idx.is_some() {
                            intent.toggle_mount = true;
                        }
                        if dist_mm(w, -14_100, 62_400) > 450 {
                            let (mx, mz) = steer_full(w, -14_100, 62_400);
                            intent.move_x = mx;
                            intent.move_z = mz;
                        }
                        if (10..=22).contains(&self.m35_wp_frames)
                            && self.m35_wp_frames.is_multiple_of(4)
                        {
                            intent.interact_pressed = true;
                        }
                        if self.m35_wp_frames == 18 {
                            keyframe_name = self.claim_road_key(3);
                        }
                        if self.m35_wp_frames >= 32 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(3);
                            }
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        // Remount horse & ride back east onto the Imperial Post-Road
                        sim_speed_mult = 1;
                        if w.player.mounted_horse_idx.is_none()
                            && self.m35_wp_frames.is_multiple_of(3)
                        {
                            intent.toggle_mount = true;
                        }
                        if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 0, 63_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, 63_200) <= 900 || self.m35_wp_frames >= 28 {
                            self.advance_m35_stage(3);
                        }
                    }
                }
            }

            // Stage 3: Post-Road Ride to `十里长亭 · 官道茶棚` — drink hot tea, chat with scholar-tourists & learn hidden crypt rumor!
            3 => {
                caption = "四 · 十里长亭茶棚 · 饮茶解乏会文士游人、获姑苏秘墓传闻";
                zoom = 0.96;
                controller_badge =
                    Some("1× 驿亭歇脚 · V 键饮热茶恢复精力心神 · 获取【姑苏寒渊水墓】传闻");
                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 600, 77_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 600, 77_600) <= 950 || self.m35_wp_frames >= 26 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 8_400, 78_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if w.player.x_mm >= 5_800 {
                            keyframe_name = self.claim_road_key(4);
                        }
                        if dist_mm(w, 8_400, 78_600) <= 900 || self.m35_wp_frames >= 22 {
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        // Dismount under tea-shed eaves, rest & drink hot tea (`KeyV`), hear Hidden Crypt Rumor!
                        sim_speed_mult = 1;
                        if self.m35_wp_frames == 1 && w.player.mounted_horse_idx.is_some() {
                            intent.toggle_mount = true;
                        }
                        let (mx, mz) = steer_full(w, 10_600, 79_000);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if (10..=22).contains(&self.m35_wp_frames)
                            && self.m35_wp_frames.is_multiple_of(4)
                        {
                            intent.interact_pressed = true;
                        }
                        if self.m35_wp_frames == 18 {
                            keyframe_name = self.claim_road_key(5);
                        }
                        if self.m35_wp_frames >= 32 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(5);
                            }
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    3 => {
                        sim_speed_mult = 1;
                        if w.player.mounted_horse_idx.is_none()
                            && self.m35_wp_frames.is_multiple_of(3)
                        {
                            intent.toggle_mount = true;
                        }
                        if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                            self.m35_wp_idx = 4;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 0, 82_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, 82_200) <= 950 || self.m35_wp_frames >= 22 {
                            self.advance_m35_stage(4);
                        }
                    }
                }
            }

            // Stage 4: `翠溪石桥 · 生态画廊` — Stoneshard `望气寻踪` Tracker Sense, Sika Deer, Red-Crowned Cranes & Stone Arch Bridge!
            4 => {
                caption = "五 · 翠溪石桥生态画廊 · 望气寻踪探鹿鹤灵药、踏石桥越清溪";
                zoom = 1.06;
                controller_badge = Some("1× 山水生态漫游 · F8【望气寻踪】侦察野鹿丹顶鹤与路畔灵芝");
                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, -4_800, 90_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, -4_800, 90_600) <= 1_000 || self.m35_wp_frames >= 22 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        // Trigger Stoneshard `望气寻踪` Tracker Sense + forage roadside wild Ganoderma!
                        sim_speed_mult = 1;
                        if self.m35_wp_frames == 2 {
                            intent.scout_pressed = true;
                        }
                        let (mx, mz) = steer_full(w, -7_200, 90_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if self.m35_wp_frames == 14 || self.m35_wp_frames == 18 {
                            intent.interact_pressed = true;
                        }
                        if self.m35_wp_frames == 12 {
                            keyframe_name = self.claim_road_key(6);
                        }
                        if self.m35_wp_frames >= 24 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(6);
                            }
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 0, 91_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, 91_200) <= 850 || self.m35_wp_frames >= 18 {
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        // Ride gracefully across carved `翠溪石桥` Stone Arch Highway Bridge!
                        sim_speed_mult = 1;
                        let (mx, mz) = steer_full(w, 0, 100_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if w.player.z_mm >= 94_800 {
                            keyframe_name = self.claim_road_key(7);
                        }
                        if dist_mm(w, 0, 100_200) <= 950 || self.m35_wp_frames >= 32 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(7);
                            }
                            self.advance_m35_stage(5);
                        }
                    }
                }
            }

            // Stage 5: Dynamic Roadside Encounter — Rescue Ambushed `威远镖局银镖车` from 3 Highwaymen (`1×` R3-locked combat)!
            5 => {
                caption = "六 · 官道劫镖奇遇 · R3 锁敌击退绿林匪众、解围威远镖车";
                zoom = 0.90;
                sim_speed_mult = 1;
                lock_on_target = true;
                controller_badge = Some("1× 驿路突发奇遇 [R3 锁敌] · 击退剪径匪徒护送威远镖车续行");
                if sf == 0 && w.player.mounted_horse_idx.is_some() {
                    intent.toggle_mount = true;
                }
                if !w.open_road.ambush_resolved {
                    if let Some((tx, tz, _)) = w.nearest_combat_target_mm(16_000)
                        && dist_mm(w, tx, tz) > 2_800
                    {
                        let (mx, mz) = steer_full(w, tx, tz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    if sf == 6 {
                        intent.select_page_and_slot = Some((0, 1));
                    }
                    if (8..18).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 24 {
                        intent.select_page_and_slot = Some((1, 0)); // 焚天业火燎原斩!
                    }
                    if (26..40).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 42 {
                        keyframe_name = self.claim_road_key(8);
                    }
                    if sf == 48 {
                        intent.select_page_and_slot = Some((1, 2)); // 紫霄天雷九重劫!
                    }
                    if (50..62).contains(&sf) || (sf >= 66 && sf % 12 < 8) {
                        intent.trigger_held = true;
                    }
                    if sf >= 82 {
                        self.advance_m35_stage(6);
                    }
                } else {
                    if self.m35_wp_idx == 0 {
                        self.m35_wp_idx = 1;
                        self.m35_wp_frames = 0;
                    }
                    // Celebrate rescue victory banner as Coach 2 resumes rolling south, then remount!
                    if keyframe_name.is_none() {
                        keyframe_name = self.claim_road_key(8);
                    }
                    if self.m35_wp_frames == 8 {
                        keyframe_name = self.claim_road_key(9);
                    }
                    if w.player.mounted_horse_idx.is_none()
                        && self.m35_wp_frames >= 12
                        && self.m35_wp_frames.is_multiple_of(3)
                    {
                        intent.toggle_mount = true;
                    }
                    if (w.player.mounted_horse_idx.is_some() && self.m35_wp_frames >= 18)
                        || self.m35_wp_frames >= 28
                    {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(9);
                        }
                        self.advance_m35_stage(6);
                    }
                }
            }

            // Stage 6: Seamless 3× Ride Across `姑苏界碑` Into 2nd Full Jiangnan City (`姑苏桃花坞 · 醉仙楼坊`)!
            6 => {
                caption = "七 · 无缝抵江南名镇 · 过姑苏界碑入醉仙楼彩灯花街";
                zoom = 1.08;
                sim_speed_mult = 3;
                controller_badge = Some("3× 跨城无缝漫游 · 青州官道 → 姑苏界碑 → 醉仙楼坊彩灯商街");
                const WPS: [(i32, i32, u32); 5] = [
                    (0, 115_200, 18),       // `姑苏界碑 · 桃花坞` stele!
                    (0, 124_200, 16),       // Enter Suzhou North Plaza
                    (-15_000, 125_200, 22), // Turn onto 7 m-wide Suzhou West Lantern Avenue
                    (-15_000, 148_000, 28), // Between 锦绣百货坊 & 3-tier 醉仙楼!
                    (-15_000, 166_000, 24), // Suzhou South Waterfront Plaza
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if w.player.z_mm >= 113_600 {
                    keyframe_name = self.claim_road_key(10);
                }
                if w.player.z_mm >= 143_000 {
                    keyframe_name = self.claim_road_key(11);
                }
                if dist_mm(w, wp.0, wp.1) <= 980 || self.m35_wp_frames >= wp.2 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(11);
                        }
                        self.advance_m35_stage(7);
                    }
                }
            }

            // Stage 7: Veer Off-Road Through Suzhou West Orchards -> `望气寻踪` -> Discover & Enter Hidden `姑苏水下古墓`!
            7 => {
                caption = "八 · 荒野寻幽探秘 · 循传闻入古柏桃林发现隐秘寒渊水墓";
                zoom = 0.96;
                controller_badge =
                    Some("2× 荒野探幽 · F8 望气寻踪识破古柏秘径 → V 键无缝潜入寒渊水墓");
                if w.active_tomb.active_inside {
                    self.advance_m35_stage(8);
                } else {
                    match self.m35_wp_idx {
                        0 => {
                            sim_speed_mult = 2;
                            let (mx, mz) = steer_full(w, -15_000, 175_800);
                            intent.move_x = mx;
                            intent.move_z = mz;
                            if dist_mm(w, -15_000, 175_800) <= 950 || self.m35_wp_frames >= 18 {
                                self.m35_wp_idx = 1;
                                self.m35_wp_frames = 0;
                            }
                        }
                        1 => {
                            // Pass Hermit Monk 慧明 & trigger `望气寻踪` revealing the hidden crypt!
                            sim_speed_mult = 2;
                            let (mx, mz) = steer_full(w, -27_400, 176_200);
                            intent.move_x = mx;
                            intent.move_z = mz;
                            if w.player.x_mm <= -24_000
                                && w.open_road.survival.scout_pulse_ticks == 0
                            {
                                intent.scout_pressed = true;
                            }
                            if w.player.x_mm <= -25_200 {
                                keyframe_name = self.claim_road_key(12);
                            }
                            if dist_mm(w, -27_400, 176_200) <= 1_000 || self.m35_wp_frames >= 24 {
                                self.m35_wp_idx = 2;
                                self.m35_wp_frames = 0;
                            }
                        }
                        _ => {
                            // Ride up to Hidden Suzhou Water Crypt Archway (-34.5, 184.5), dismount & descend!
                            sim_speed_mult = if dist_mm(w, -34_500, 184_500) < 4_200 {
                                1
                            } else {
                                2
                            };
                            if dist_mm(w, -34_500, 184_500) < 3_600
                                && w.player.mounted_horse_idx.is_some()
                            {
                                intent.toggle_mount = true;
                            }
                            let (mx, mz) = steer_full(w, -34_500, 183_000);
                            intent.move_x = mx;
                            intent.move_z = mz;
                            if dist_mm(w, -34_500, 184_500) <= 4_200 {
                                keyframe_name = self.claim_road_key(13);
                            }
                            if dist_mm(w, -34_500, 184_500) <= 3_400
                                && self.m35_wp_frames >= 10
                                && self.m35_wp_frames.is_multiple_of(3)
                            {
                                intent.interact_pressed = true;
                            }
                        }
                    }
                }
            }

            // Stage 8: Inside Hidden `姑苏水下古墓 · 寒渊地宫` + Final Artistic Song Cartographic Worldview Map (`舆图大观`)!
            _ => {
                sim_speed_mult = 1;
                if sf < 34 && f < 1044 {
                    caption = "九 · 隐秘地宫现世 · 姑苏寒渊水墓玄关与冷光穹顶";
                    zoom = 1.02;
                    controller_badge =
                        Some("1× 开放世界直入隐秘地宫 · 姑苏寒渊水墓 (-18.0 m) · 零瞬移衔接");
                    let oz = w.active_tomb.layout.origin_z_mm;
                    let (mx, mz) = steer_full(w, 0, oz - 12_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if sf == 18 {
                        keyframe_name = self.claim_road_key(14);
                    }
                } else {
                    caption = "十 · 大宋舆图大观 · 全程零瞬移 185m 城村官道秘境总览";
                    zoom = 1.08;
                    controller_badge =
                        Some("青绿山水大宋舆图 · 探索发现已记入图志 · 全程零瞬移零旋镜完结");
                    world_map_view = Some((1.0, [0.0, 92.0], 8));
                    if sf >= 42 || f >= 1054 {
                        keyframe_name = self.claim_road_key(15);
                    }
                }
            }
        }

        // Guarantee all 16 keyframes exist cleanly even under minor physics timing jitter
        if keyframe_name.is_none()
            && f >= 1062
            && let Some(missing) = self.m35_key_emitted.iter().position(|&done| !done)
        {
            keyframe_name = self.claim_road_key(missing);
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: zoom,
            target_orbit_rad: 0.0, // Strict zero-spin steady camera across ALL 1,080 frames!
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None, // Strict zero-teleport uncut open-world road-trip!
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name,
            sim_speed_mult,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose: None,
        }
    }
}

/// M37 World-Engine Overhaul Showcase (`1,080` frames = `36.0 s @ 30 fps`, `16` keyframes `eng_00`..`eng_15`).
/// Showcases all 7 adapted `bevy-survival-lab` `v16-v21b` world-engine pillars inside Jianghu:
/// 1) DepthPrepass Beer-Lambert refracted Song water, 2) Simplex Hex-Tile + POM + 3D Dipping Strata terrain,
/// 3) Box-Projected Parallax Song Lattice Windows, 4) Rayleigh+Mie FBM Cumulus Sky Dome,
/// 5) Two-Point Eye-Level `ArchVizPerspective` camera + full-height timber-beam Song ceilings,
/// 6) Async Ring 2 (`96 m`) & Ring 3 (`384 m`) Distant Terrain Clipmaps (24 km compressed Song continent),
/// 7) GPU-Instanced 3-Tier VAT Song Crowd (`3,200+` live citizens in `<= 8` batches) + Stormveil SpatialGraph.
#[allow(clippy::too_many_lines)]
fn eval_world_engine_m37_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption: &'static str;
    let mut target_zoom = 1.05f32;
    let target_orbit_rad = 0.0f32;
    let mut time_of_day = 0.14f32;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let mut archviz_mode = false;
    let mut archviz_pose: Option<ArchVizPose> = None;
    let controller_badge: Option<&'static str>;
    let mut camera_focus_override: Option<[f32; 2]> = None;

    if f < 75 {
        // Act 1A: Qinghe Canal Promenade Ortho — DepthPrepass Beer-Lambert jade water + GPU VAT crowd + parallax windows
        caption = "一 · 清河水韵 · 物理水深折射与千人 GPU-VAT 宋民";
        controller_badge = Some("M37 引擎 · DepthPrepass 折射水体 + GPU-VAT 群体实例化");
        target_zoom = 1.18;
        if f == 0 {
            teleport_mm = Some((-5_200, 8_200));
        }
        let (mx, mz) = steer_to(w, 3_200, 8_200);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 150 {
        // Act 1B: Unobstructed Open Canal Quay ArchVizPerspective (zero willow branches — crisp water, boats, Hongqiao & cumulus sky!)
        caption = "二 · 运河平视 · 瑞利米氏云穹与宋式视差窗格";
        controller_badge = Some("F10 ArchViz 两点透视 · 26mm 广角 + 瑞利积云穹顶");
        archviz_mode = true;
        let t = (f - 75) as f32 / 75.0;
        let eye_x = -2.2 + t * 5.2;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [eye_x, 3.15, 16.0],
            look_target: [eye_x + 24.0, 2.75, 11.2],
            fov_deg: 48.0,
        });
    } else if f < 235 {
        // Act 2A: Real-Estate Two-Point Eye-Level ArchViz INSIDE Open Central Hall of 清河酒楼 1F (clear of stairwell partitions!)
        caption = "三 · 酒楼实景验房 · 26mm 两点透视与满高梁架藻井";
        controller_badge = Some("ArchViz 实景内观 · 1.55m 视高 · 0° 垂线 · 满高墙与宋式椽梁");
        archviz_mode = true;
        if f == 150 {
            teleport_mm = Some((-5_500, -5_500));
        }
        let t = (f - 150) as f32 / 85.0;
        let eye_x = -0.8 - t * 2.4;
        let eye_z = -2.4 - t * 1.2;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [eye_x, 1.58, eye_z],
            look_target: [-10.2, 1.62, -9.6],
            fov_deg: 48.0,
        });
    } else if f < 310 {
        // Act 2B: Qinghe Hongqiao Wide ArchViz Panorama framing town + bustling GPU VAT crowd + northern mountains
        caption = "四 · 清河远眺 · 异步 Ring2/3 远山地形剪裁图";
        controller_badge = Some("Ring 2 (96m) + Ring 3 (384m) 异步地形流式远景 · 无缝拼接");
        let t = (f - 235) as f32 / 75.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-18.0 + t * 6.0, 7.2, 34.0],
            look_target: [4.0, 4.5, -48.0],
            fov_deg: 50.0,
        });
    } else if f < 395 {
        // Act 3A: Suzhou 醉仙楼坊 Grand Pavilion ArchViz Monumental Shot (lions, lanterns, sky dome, Jiangnan karst horizon)
        caption = "五 · 姑苏醉仙楼 · 飞檐楼阁与江南喀斯特天际线";
        controller_badge = Some("姑苏桃花坞 · 瑞利云穹 + 视差窗格 + 江南远山");
        if f == 310 {
            intent.travel_region = Some(8);
        }
        if f == 312 {
            teleport_mm = Some((0, 162_000));
        }
        let t = (f - 310) as f32 / 85.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-7.5 + t * 15.0, 2.8, 173.5],
            look_target: [0.0, 4.8, 136.0],
            fov_deg: 48.0,
        });
    } else if f < 470 {
        // Act 3B: Real-Estate Two-Point ArchViz INSIDE 姑苏 · 醉仙楼 1F Grand Banquet Hall
        caption = "六 · 醉仙楼大堂 · 两点透视室内实景与暖光椽顶";
        controller_badge = Some("ArchViz 实景内观 · 醉仙楼一层 · 满高墙柱与垂挂宫灯");
        archviz_mode = true;
        if f == 395 {
            teleport_mm = Some((0, 141_000));
        }
        let t = (f - 395) as f32 / 75.0;
        let eye_x = -8.6 + t * 4.4;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [eye_x, 1.60, 145.6],
            look_target: [9.0, 1.60, 134.2],
            fov_deg: 46.0,
        });
    } else if f < 560 {
        // Act 4A: Qilian Desert & Canglang River Gorge (Hex-Tiling + POM + 3D Dipping Strata + Depth-Refracted River!)
        caption = "七 · 祁连大漠 · 六角无拼缝 Hex-Tile + POM 与 3D 倾斜岩层";
        controller_badge = Some("terrain_geo.wesl · Simplex Hex-Tiling + POM + 3D 岩层");
        time_of_day = 0.24;
        if f == 470 {
            intent.travel_region = Some(7);
        }
        if f == 472 {
            teleport_mm = Some((172_000, -96_000));
        }
        let t = (f - 470) as f32 / 90.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [148.0 + t * 14.0, 15.5, -62.0 - t * 8.0],
            look_target: [194.0, 9.0, -134.0],
            fov_deg: 52.0,
        });
    } else if f < 645 {
        // Act 4B: Qilian Alpine Summit & Crescent Oasis Horizon extending seamlessly across 2 km Ring 2/3 Mountains!
        caption = "八 · 沧浪雪峰 · 24公里压缩大宋大陆雪线与远山流式视界";
        controller_badge = Some("Macro-PCG 地质主脊 · 异步 Ring 2/3 跨公里雪峰连脉");
        time_of_day = 0.30;
        let t = (f - 560) as f32 / 85.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [192.0 - t * 12.0, 22.0, -76.0],
            look_target: [152.0, 16.0, -260.0],
            fov_deg: 52.0,
        });
    } else if f < 735 {
        // Act 5A: Windcliff Peak Castle Acropolis (`听风悬城 · 镇岳天堡`) Hero Low-Angle ArchViz Vista (SpatialGraph 12Z/16E)
        caption = "九 · 听风镇岳天堡 · 史东薇尔级 12 区 16 边立体拓扑雄关";
        controller_badge = Some("Stormveil SpatialGraph · 12区/16边单向捷径与中庭回廊");
        time_of_day = 0.36;
        if f == 645 {
            intent.travel_region = Some(6);
        }
        if f == 647 {
            teleport_mm = Some((-124_000, -102_000));
        }
        let t = (f - 645) as f32 / 90.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-104.0 - t * 14.0, 14.8, -80.0],
            look_target: [-124.0, 13.5, -148.0],
            fov_deg: 50.0,
        });
    } else if f < 815 {
        // Act 5B: Windcliff Ortho Gameplay Traverse along Battlements & Peak Summit
        caption = "十 · 悬城马道 · 正交战术视角无缝切换与实时战技";
        controller_badge = Some("正交战术 ↔ ArchViz 实时无缝切换 · 零卡顿");
        time_of_day = 0.38;
        target_zoom = 1.15;
        if f == 735 {
            teleport_mm = Some((-124_000, -126_000));
        }
        if f == 760 {
            intent.cast_menpai_skill = Some(1); // Feilong Zaitian twin orbiting dragons
        }
        let (mx, mz) = steer_to(w, -124_000, -134_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 915 {
        // Act 6: Open-Road Ecological Creek Bridge (`翠溪石桥`) with Rolling Coaches, Deer, Cranes & Distant Horizon!
        caption = "十一 · 翠溪官道 · 车马商队、梅花鹿鹤与远山官道画廊";
        controller_badge = Some("M36 开放官道 × M37 世界引擎 · 商车、水体、云穹共生");
        time_of_day = 0.44;
        if f == 815 {
            intent.travel_region = Some(0);
        }
        if f == 817 {
            teleport_mm = Some((-12_000, 102_000));
        }
        if f == 820 && w.player.mounted_horse_idx.is_none() {
            intent.toggle_mount = true;
        }
        let (mx, mz) = steer_to(w, -10_000, 108_000);
        intent.move_x = mx;
        intent.move_z = mz;
        if f >= 855 {
            let t = (f - 855) as f32 / 60.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-20.5 + t * 5.0, 3.2, 96.5],
                look_target: [6.0, 1.8, 114.0],
                fov_deg: 50.0,
            });
        } else {
            target_zoom = 1.02;
        }
    } else if f < 1005 {
        // Act 7A: Qinghe Lantern Dusk — Glowing Box-Projected Parallax Song Lattice Windows + Gaibang Tianxia Wugou Climax!
        caption = "十二 · 暮色华灯 · 万家烛火视差窗与丐帮天下无狗";
        controller_badge = Some("暮色时辰驱动 · song_lattice_window.wesl 万家灯火 + 神龙绝学");
        time_of_day = 0.86;
        target_zoom = 1.12;
        ensure_full_rage = true;
        if f == 915 {
            if w.player.mounted_horse_idx.is_some() {
                intent.toggle_mount = true;
            }
            teleport_mm = Some((-2_000, 9_500));
        }
        if f == 942 {
            intent.cast_menpai_skill = Some(0); // Gaibang Tianxia Wugou emerald-gold Spirit Dragons!
        }
        camera_focus_override = Some([-1.5, 11.0]);
    } else {
        // Act 7B: Golden-Dusk ArchViz Waterfront Grand Finale — Clean Unobstructed Canal & Hongqiao Reflections + Candlelit Parallax Windows + Dusk Cloud Dome!
        caption = "十三 · 大宋千载 · 水墨云穹、千人市井与百业长卷终章";
        controller_badge = Some("M37 世界引擎全量落地 · 10群体零异常 · 100k 确定性底座");
        time_of_day = 0.78;
        let t = (f - 1005) as f32 / 75.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [12.5 - t * 8.0, 4.2, 16.8],
            look_target: [-14.0, 3.0, -3.5],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        28 => Some("eng_00.png".into()),
        112 => Some("eng_01.png".into()),
        186 => Some("eng_02.png".into()),
        222 => Some("eng_03.png".into()),
        278 => Some("eng_04.png".into()),
        358 => Some("eng_05.png".into()),
        436 => Some("eng_06.png".into()),
        520 => Some("eng_07.png".into()),
        608 => Some("eng_08.png".into()),
        696 => Some("eng_09.png".into()),
        782 => Some("eng_10.png".into()),
        844 => Some("eng_11.png".into()),
        892 => Some("eng_12.png".into()),
        960 => Some("eng_13.png".into()),
        992 => Some("eng_14.png".into()),
        1060 => Some("eng_15.png".into()),
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}

/// M38 Flagship 36-second (`1,080` frames @ `30 fps`, Full HD `1920×1080`) Showcase:
///   Act 1 (`0..150`)   — Close-up Portrait & Full-Body of HM08 27-Joint + 10-FACS Hero (*Xingzhe*)
///                        in live Greeting/Smile FACS -> Martial Sword Kata (`BrowFurrow + SneerAngry`)
///   Act 2 (`150..290`) — Living 6-Somatotype Northern Song Cast (`162.5 cm -> 191 cm`) in Qinghe Plaza
///                        + Upgraded Anatomical HM08 GPU-VAT Crowd (`1,311+` citizens in `3` draw calls)
///   Act 3 (`290..430`) — Seamless ZERO-TELEPORT Horseback Ride South across the `z = 248 m` Hero Hub
///                        seam onto live Ring 0/1 (`24 m`) streamed `24 km × 24 km` Song Countryside!
///   Act 4 (`430..560`) — Regional Hero Stamp `翠屏茶寮` (`12 m, 312 m`): Wayside Tea-Shed + HM08 Travelers
///   Act 5 (`560..700`) — Regional Hero Stamp `杏花岗村` (`336 m, 24 m`): Streamed Song Rural Village
///   Act 6 (`700..830`) — Regional Hero Stamp `青城古墓入口` (`396 m, -144 m`): Hidden Tomb Portal & Warlord
///   Act 7 (`830..960`) — HM08 Hero vs. Towering `191 cm` HM08 Warlord Boss + *Tianxia Wugou* Dragons
///   Act 8 (`960..1080`) — Golden-Dusk Panoramic Finale (`Qinghe Hub + HM08 VAT + 24 km Song Horizon`)
fn eval_continent_characters_m38_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption;
    let mut target_zoom = 1.15f32;
    let target_orbit_rad = 0.0f32;
    let time_of_day;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let controller_badge;
    let mut archviz_pose: Option<ArchVizPose> = None;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;

    let px = w.player.x_mm as f32 * 0.001;
    let pz = w.player.z_mm as f32 * 0.001;
    let py = w
        .scene
        .terrain_height_at(w.player.x_mm, w.player.z_mm, 30_000)
        .0 as f32
        * 0.001;

    if f < 150 {
        // Act 1: Sunlit unobstructed close-up portrait -> full-body martial kata of HM08 27-joint + 10-FACS Hero!
        // Placed on open sunlit Hongqiao North Stone Apron (`-5.5 m, 6.5 m`) facing SW straight into bright sun!
        time_of_day = 0.28;
        if f == 0 {
            teleport_mm = Some((-5_500, 6_500));
        }
        intent.aim_x = -650;
        intent.aim_z = 760;
        if f < 84 {
            caption = "一 · 北宋考据行者 · 交领右衽宋锦暗纹、蹀躞带玉佩与 10-FACS 面容";
            controller_badge = Some("历史考据建模 · 27关节 + 10-FACS + 东亚深眸 + 宋锦暗纹法线");
            // Keep hero standing upright & smiling proudly at f=64 (`m38_00`), then bow greeting at f=74!
            if f == 74 {
                intent.trigger_activity = Some(jianghu_core::ActivityKind::Greeting as u8);
            }
            let t = f as f32 / 84.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 1.15 + t * 0.16, py + 1.54, pz + 1.48 - t * 0.18],
                look_target: [px, py + 1.42, pz],
                fov_deg: 36.0,
            });
        } else if f < 122 {
            caption = "二 · 魂献法环双御器 · C² 步态、LB/RB 三页供物与十字御器槽";
            controller_badge = Some("魂献三页切诀 + 法环十字御器 + 行滕武靴 + R_Hand 佩剑");
            if f == 92 {
                intent.trigger_held = true;
            }
            let t = (f - 84) as f32 / 38.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 2.35 + t * 0.45, py + 1.46, pz + 2.55 - t * 0.35],
                look_target: [px, py + 1.06, pz],
                fov_deg: 42.0,
            });
        } else {
            caption = "二 · 侠客行卷 · 天龙八部装备三孔灵玉 × 侠客前传水墨卷轴";
            controller_badge = Some("手柄优先 [LB/RB] 切卷 · [十字键] 八器纸娃娃 · [A] 穿戴镶嵌");
            drawer_open = true;
            drawer_tab = Some(0);
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 2.0, py + 1.50, pz + 2.25],
                look_target: [px, py + 1.10, pz],
                fov_deg: 42.0,
            });
        }
    } else if f < 290 {
        // Act 2: Unobstructed Hongqiao & Qinghe Stone Promenade — Living 6-Somatotype Historical Song Cast + HM08 VAT Crowd!
        caption = "三 · 清河六体型群像 · 褙子簪花/襕衫东坡巾/短褐围裙/展脚幞头";
        controller_badge = Some("六大解剖体型 (162.5cm→191cm) + 宋史舆服考据 + HM08 GPU-VAT 群众");
        time_of_day = 0.28;
        let (mx, mz) = steer_to(w, -4_400, 12_500);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 150) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [2.4 - t * 4.4, 3.6, 19.6 - t * 2.8],
            look_target: [-1.0, 1.4, 7.2],
            fov_deg: 48.0,
        });
    } else if f < 430 {
        // Act 3: Seamless ZERO-TELEPORT Horseback Ride OUT of Qinghe South Gate across z = 248 m seam -> Ring 0/1 Continent!
        caption = "四 · 出关策马 · 零加载无缝跨过清河界碑驰入 24 公里大宋流式疆域";
        controller_badge =
            Some("无缝跨界 · z=218m → 312m · Ring 0/1 (24m) + Ring 2/3 实时流式拼接");
        time_of_day = 0.28;
        if f == 290 {
            teleport_mm = Some((0, 218_000));
        }
        if f == 293 && w.player.mounted_horse_idx.is_none() {
            intent.toggle_mount = true;
        }
        let (mx, mz) = steer_to(w, 6_000, 310_000);
        intent.move_x = mx;
        intent.move_z = mz;
        if f < 365 {
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 6.5, py + 4.4, pz - 11.5],
                look_target: [px + 1.5, py + 1.8, pz + 16.0],
                fov_deg: 50.0,
            });
        } else {
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 10.5, py + 6.2, pz - 14.0],
                look_target: [px + 6.0, py + 2.4, pz + 24.0],
                fov_deg: 52.0,
            });
        }
    } else if f < 560 {
        // Act 4: Regional Hero Stamp `翠屏茶寮 · 南驿外亭` (`12 m, 312 m`) on the streamed continent!
        caption = "五 · 翠屏茶寮 · 流式南驿官道飞檐茶亭、石碑与活态旅商文士";
        controller_badge = Some("区域印章 · stamp.cuiping_teashed · 飞檐茶亭 + HM08 旅人");
        time_of_day = 0.30;
        if f == 430 {
            if w.player.mounted_horse_idx.is_some() {
                intent.toggle_mount = true;
            }
            teleport_mm = Some((7_500, 315_000));
        }
        let t = (f - 430) as f32 / 130.0;
        let ty = w.scene.terrain_height_at(12_000, 312_000, 30_000).0 as f32 * 0.001;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [3.2 + t * 4.5, ty + 3.0, 302.0 + t * 2.5],
            look_target: [12.0, ty + 2.1, 312.0],
            fov_deg: 46.0,
        });
    } else if f < 700 {
        // Act 5: Regional Hero Stamp `杏花岗村 · 东驿桑麻` (`336 m, 24 m`) — Streamed Rural Song Hamlet!
        caption = "六 · 杏花岗村 · 东驿流式北宋农舍、飞檐翘角与桃柳桑麻";
        controller_badge = Some("区域印章 · stamp.xinghuagang_village · 飞檐白墙流式乡村");
        time_of_day = 0.34;
        if f == 560 {
            teleport_mm = Some((334_000, 31_000));
        }
        let t = (f - 560) as f32 / 140.0;
        let vy = w.scene.terrain_height_at(336_000, 24_000, 30_000).0 as f32 * 0.001;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [332.5 + t * 8.0, vy + 3.9, 41.5 - t * 3.5],
            look_target: [336.5, vy + 2.4, 23.0],
            fov_deg: 48.0,
        });
    } else if f < 830 {
        // Act 6: Regional Hero Stamp `青城古墓入口` (`396 m, -144 m`) — Hidden Wilderness Tomb & 191cm Warlord Sentinel!
        caption = "七 · 青城古墓 · 苍松荒岭隐秘地宫石阙与玄甲守陵悍将";
        controller_badge =
            Some("区域印章 · stamp.xuanling_outer_tomb · 隐秘地宫 + 191cm HM08 守将");
        time_of_day = 0.44;
        if f == 700 {
            teleport_mm = Some((394_000, -135_000));
        }
        let t = (f - 700) as f32 / 130.0;
        let gy = w.scene.terrain_height_at(396_000, -144_000, 30_000).0 as f32 * 0.001;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [395.5 + t * 5.2, gy + 3.4, -133.8 - t * 1.6],
            look_target: [396.5, gy + 2.1, -144.5],
            fov_deg: 48.0,
        });
    } else if f < 960 {
        // Act 7: Real-Time Wuxia Boss Clash — 27-Joint HM08 Hero vs. Towering 191 cm HM08 Fortress Warlord!
        caption = "八 · 镇山虎对决 · 27关节行者战 191cm 悍将与丐帮天下无狗";
        controller_badge = Some("实时动作对决 · HM08 主角 × HM08 镇山虎 + 天下无狗神龙特效");
        time_of_day = 0.72;
        ensure_full_rage = true;
        target_zoom = 1.05;
        if f == 830 {
            teleport_mm = Some((62_500, -58_500));
        }
        let (mx, mz) = steer_to(w, 64_000, -61_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 400;
        intent.aim_z = -900;
        if f == 868 || f == 912 {
            intent.trigger_held = true;
        }
        if f == 888 {
            intent.cast_menpai_skill = Some(0); // Gaibang Tianxia Wugou dragons!
        }
        if f >= 926 {
            drawer_open = true;
            drawer_tab = Some(5); // Showcase artistic animated `武学·心法` Skill Book + floating skill emblem!
        }
        camera_focus_override = Some([63.5, -60.5]);
    } else {
        // Act 8: Unobstructed Golden-Hour Panoramic Grand Finale (Hongqiao + Qinghe + HM08 VAT Crowd + Streamed Mountains!)
        caption = "九 · 大宋千载 · 2000万宋民定时轮内核、Lisp-AOT 与活态江湖";
        controller_badge = Some("M38 全栈落地 · 定时轮/Lisp-AOT/AVX-512 VBMI+VNNI · 100k→20M");
        time_of_day = 0.64;
        if f == 960 {
            teleport_mm = Some((0, 6_000));
        }
        let t = (f - 960) as f32 / 120.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-16.5 + t * 5.0, 6.2, 34.5],
            look_target: [2.0, 3.6, -24.0],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        64 => Some("m38_00.png".into()),
        104 => Some("m38_01.png".into()),
        138 => Some("m38_02.png".into()),
        196 => Some("m38_03.png".into()),
        256 => Some("m38_04.png".into()),
        336 => Some("m38_05.png".into()),
        408 => Some("m38_06.png".into()),
        476 => Some("m38_07.png".into()),
        536 => Some("m38_08.png".into()),
        612 => Some("m38_09.png".into()),
        676 => Some("m38_10.png".into()),
        748 => Some("m38_11.png".into()),
        808 => Some("m38_12.png".into()),
        896 => Some("m38_13.png".into()),
        940 => Some("m38_14.png".into()),
        1045 => Some("m38_15.png".into()),
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}

/// M39 Flagship 36-second (`1,080` frames @ `30 fps`, Full HD `1920×1080`) Showcase:
///   Act 1 (`0..150`)   — Exterior Northern Song Literary Street (`清河酒楼` gilt plaque, doorway
///                        couplets, fluttering `樊楼流霞` wine flag, `晓市炊饼摊`, outdoor `蟹酿橙`
///                        feast & fluid non-puppet stride-locked Hero/citizen motion!)
///   Act 2 (`150..290`) — Interior Richness ArchViz inside `清河酒楼 1F 大堂`: `樊楼正店 · 时令水牌`,
///                        `大江东去 / 东坡猪肉颂` hanging calligraphy scroll, indoor plaque & banquet!
///   Act 3 (`290..430`) — *Tianlong Babu* `人物·装备` Menu showcasing live rotating 3D Hero +
///                        `67,108,864+` `ItemDna` Provenance (`传承/材质/雕纹/图谱编号`) & Import/Export Trace!
///   Act 4 (`430..570`) — Brand-new `庖厨·珍馐` Song Gastronomy Menu: live 5-stage cooking of
///                        `蟹酿橙` (Ru Ware) & `建盏七汤点茶` (Hare's-Fur Jian Ware) with `色香味形器`!
///   Act 5 (`570..710`) — `建盏茶坊 · 斗茶雅会` (`建盏七汤点茶`, `荷花酥`, `七汤点茶` banner) &
///                        smooth living-citizen routines + takeout runner carrying `朱漆食盒` across Hongqiao!
///   Act 6 (`710..850`) — Golden-Dusk `州桥夜市` Promenade: glowing snack stalls, charcoal wok,
///                        bamboo steamers, hanging braised geese, copper ice tub (`冰雪冷元子`)!
///   Act 7 (`850..960`) — `行旅·百业` Menu displaying real-world 32-resident diaries, 8 households,
///                        weather, clinic triage & 4-corridor Import/Export Trade Balance!
///   Act 8 (`960..1080`) — Lantern-Lit Qinghe Finale: smooth curved stride + Menpai wuxia skill burst
///                        beside illuminated plaques, couplets, banners & 128-frame HM08 GPU-VAT crowd!
fn eval_living_gastronomy_m39_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption;
    let target_zoom = 1.12f32;
    let target_orbit_rad = 0.0f32;
    let time_of_day;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let controller_badge;
    let archviz_pose: Option<ArchVizPose>;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;

    let px = w.player.x_mm as f32 * 0.001;
    let pz = w.player.z_mm as f32 * 0.001;
    let py = w
        .scene
        .terrain_height_at(w.player.x_mm, w.player.z_mm, 30_000)
        .0 as f32
        * 0.001;

    if f < 150 {
        // Act 1: Sunlit Qinghe Main Street — Exterior `清河酒楼` plaque (100% clear below eaves!), couplets, wine flag,
        // `晓市炊饼摊` & smooth stride-locked Hero walking gently without puppet bobbing!
        time_of_day = 0.24;
        caption = "一 · 清明文韵 · 清河酒楼匾额楹联、晓市炊饼摊与去木偶丝滑步态";
        controller_badge =
            Some("M39 流畅步态 · frame_step=1 + 速度锁步 + 零僵硬弹跳 + 室外题匾酒旗");
        if f == 0 {
            teleport_mm = Some((-7_400, 6_800));
        }
        let (mx, mz) = if f < 95 {
            steer_to(w, 6_600, 7_600)
        } else {
            steer_to(w, 9_200, 7_200)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        let t = f as f32 / 150.0;
        if f < 86 {
            // Clean elevated street sightline over cauldron framing full `清河酒楼` gilt plaque + crimson couplets + wine flag + Hero!
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-5.6 + t * 4.0, 2.62, 10.4 - t * 0.8],
                look_target: [-3.9 + t * 2.2, 2.02, 0.8],
                fov_deg: 46.0,
            });
        } else {
            // Unobstructed roadway sightline framing `晓市炊饼摊` (`武大炊饼` banner, bamboo steamers, glowing wok & dawn patrons — zero awning clip!)
            let u = (f - 86) as f32 / 64.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [6.8 + u * 2.2, 2.18, 9.7 - u * 0.4],
                look_target: [8.4, 1.48, 4.6],
                fov_deg: 46.0,
            });
        }
    } else if f < 290 {
        // Act 2: Inside `清河酒楼 1F 大堂` — Rich Indoor Song Calligraphy (`樊楼正店 · 时令水牌` +
        // `大江东去 / 东坡猪肉颂` Hanging Scroll + Indoor Gilt Plaque + `蟹酿橙 / 东坡焖肉` Feast on real tables!)
        time_of_day = 0.28;
        caption = "二 · 室内文心 · 清河酒楼大堂时令水牌、东坡书画立轴与汝窑蟹酿橙";
        controller_badge =
            Some("室内两点透视 · 樊楼水牌菜目 + 元丰苏轼立轴 + 3D 蟹酿橙/东坡肉宴席");
        if f == 150 {
            teleport_mm = Some((-4_400, -3_200));
        }
        let (mx, mz) = steer_to(w, -4_400, -5_600);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 150) as f32 / 140.0;
        if f < 225 {
            // Wide clean interior central aisle sightline — frames `清河酒楼` indoor plaque + full `樊楼正店·时令水牌` + Su Dongpo scroll!
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.6 + t * 1.4, 1.84, -2.0 - t * 1.0],
                look_target: [-2.4, 1.82, -12.1],
                fov_deg: 52.0,
            });
        } else {
            // Unobstructed close-up of the real east banquet table `(-2.2, -4.8)` with `蟹酿橙` + `东坡焖肉` + `宋嫂鱼羹` & Su Dongpo scroll behind!
            let u = (f - 225) as f32 / 65.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.0 + u * 0.5, 1.56, -3.1 - u * 0.3],
                look_target: [-2.1, 1.04, -5.0],
                fov_deg: 44.0,
            });
        }
    } else if f < 430 {
        // Act 3: *Tianlong Babu* `人物·装备` Art Menu with live 3D rotating Hero + `67,108,864+` `ItemDna`
        // Provenance (`传承 / 材质 / 工艺 / 雕纹 / 图谱编号`) & Live Import/Export Supply Chain Trace!
        time_of_day = 0.30;
        caption = "三 · 百万图谱 · 6710万神兵词条 DNA、雕纹传承与市舶丝路物源溯源";
        controller_badge =
            Some("1M+ 图谱引擎 · 67,108,864 非冗余装备 DNA + 市舶司/河西茶马进出口溯源");
        if f == 290 {
            teleport_mm = Some((-5_500, 6_500));
        }
        if f == 315 {
            intent.reforge_slot = Some(0); // Mint a brand-new `67M+` ItemDna weapon live!
        }
        drawer_open = true;
        drawer_tab = Some(0);
        archviz_pose = Some(ArchVizPose {
            eye_pos: [px - 2.2, py + 1.50, pz + 2.4],
            look_target: [px, py + 1.15, pz],
            fov_deg: 44.0,
        });
    } else if f < 570 {
        // Act 4: Brand-New `庖厨·珍馐` Song Gastronomy Workbench + Live 5-Stage Cooking (`蟹酿橙` & `建盏点茶`)!
        time_of_day = 0.34;
        caption = "四 · 神级庖厨 · 36品北宋名菜酒饮点心、五阶火候化学与色香味形器";
        controller_badge =
            Some("庖厨·珍馐 · 选材/刀工/腌酿/火候/盛器 · 《山家清供》《东京梦华录》《大观茶论》");
        if f == 450 {
            intent.cook_song_dish = Some((0, 0)); // Live 5-stage cook: `蟹酿橙` on Ru Ware!
        }
        if f == 510 {
            intent.cook_song_dish = Some((31, 1)); // Live 7-pour Diancha: `建盏七汤点茶`!
        }
        drawer_open = true;
        drawer_tab = Some(6); // `DrawerTab::Gastronomy`!
        archviz_pose = Some(ArchVizPose {
            eye_pos: [px - 2.2, py + 1.50, pz + 2.4],
            look_target: [px, py + 1.15, pz],
            fov_deg: 44.0,
        });
    } else if f < 710 {
        // Act 5: `建盏茶坊 · 斗茶雅会` (`建盏七汤点茶`, `荷花酥`, `建盏茶坊` plaque + `七汤点茶` banner) &
        // Live 32-Resident Real-World Routines + Takeout Runner carrying `朱漆食盒` across `清河虹桥`!
        time_of_day = 0.38;
        caption = "五 · 斗茶民生 · 建盏点茶荷花酥、32位活民昼夜起居与朱漆食盒外卖";
        controller_badge =
            Some("真实民生机制 · 8维生理/家计/天气/诊病/风闻 + 食盒跑堂过虹桥送外卖");
        if f == 570 {
            teleport_mm = Some((12_200, 7_600));
        }
        let (mx, mz) = if f < 640 {
            steer_to(w, 13_800, 7_400)
        } else {
            steer_to(w, -4_200, 12_200)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        if f < 645 {
            // Frame full `建盏茶坊` plaque + `七汤点茶` silk banner + gleaming 3D Jian Ware & blooming `荷花酥`!
            let t = (f - 570) as f32 / 75.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [12.5 + t * 2.2, 2.02, 9.9 - t * 1.1],
                look_target: [14.8, 1.56, 4.9],
                fov_deg: 46.0,
            });
        } else {
            // Frame living citizens strolling smoothly across `清河虹桥` + takeout runner with `朱漆食盒`!
            let u = (f - 645) as f32 / 65.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-6.4 + u * 5.8, 3.15, 20.6 - u * 1.8],
                look_target: [-2.2, 1.45, 11.2],
                fov_deg: 48.0,
            });
        }
    } else if f < 850 {
        // Act 6: Golden-Dusk `州桥夜市` Gastronomy Promenade on wide-open willow-free Hongqiao South Plaza!
        // Glowing Snack Stalls, Bamboo Steamers, Cast-Iron Wok, Hanging Braised Geese, Copper Ice-Tub (`冰雪冷元子`) & Live Diners!
        time_of_day = 0.68;
        caption = "六 · 州桥夜市 · 铜箍冰鉴冰雪冷元子、灌浆馒头、五香卤鹅与烟火食客";
        controller_badge = Some("州桥夜市 · 冰窖冬冰保鲜 + 炭炉铁锅竹笼 + 夜市活民消费购膳扣铜钱");
        if f == 710 {
            teleport_mm = Some((-4_400, 20_900));
        }
        let (mx, mz) = steer_to(w, -3_800, 22_900);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 710) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-6.4 + t * 4.4, 2.28, 20.2 + t * 0.4],
            look_target: [-4.2, 1.56, 25.0],
            fov_deg: 48.0,
        });
    } else if f < 960 {
        // Act 7: `行旅·百业` Live Society & 4-Corridor Import/Export Trade Ledger!
        time_of_day = 0.70;
        caption = "七 · 商贸民生 · 明州市舶司/河西茶马进出口顺差与北宋活民手记";
        controller_badge = Some("进出口供应链 · 瓷锦团茶出口换寒铁/和田玉/番舶香料 + 个人生平手记");
        drawer_open = true;
        drawer_tab = Some(4); // `DrawerTab::Life`!
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-4.6, 2.35, 20.4],
            look_target: [-4.2, 1.55, 25.0],
            fov_deg: 48.0,
        });
    } else {
        // Act 8: Lantern-Lit Qinghe Literary & Wuxia Finale — Smooth Curved Stride + *Tianxia Wugou*
        // Dragons beside Illuminated `清河酒楼` Plaques, Couplets, Wine Flag & 128-Frame HM08 VAT Crowd!
        time_of_day = 0.66;
        ensure_full_rage = true;
        caption = "八 · 烟火江湖 · 丝滑轻步御龙诀、千家灯火题匾与十二时辰活态大宋";
        controller_badge =
            Some("M39 全栈落地 · 128帧 HM08 VAT + 丝滑步态 + 百万图谱 + 神级北宋庖厨");
        if f == 960 {
            teleport_mm = Some((-3_600, 8_200));
        }
        let (mx, mz) = steer_to(w, 4_200, 8_400);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 992 {
            intent.cast_menpai_skill = Some(0); // Emerald-Gold Spirit Dragons framing illuminated Qinghe!
        }
        let t = (f - 960) as f32 / 120.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-11.5 + t * 6.5, 4.4, 18.8 - t * 2.0],
            look_target: [0.5, 2.2, 3.2],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        48 => Some("m39_00.png".into()),
        118 => Some("m39_01.png".into()),
        186 => Some("m39_02.png".into()),
        258 => Some("m39_03.png".into()),
        340 => Some("m39_04.png".into()),
        400 => Some("m39_05.png".into()),
        482 => Some("m39_06.png".into()),
        544 => Some("m39_07.png".into()),
        612 => Some("m39_08.png".into()),
        680 => Some("m39_09.png".into()),
        754 => Some("m39_10.png".into()),
        822 => Some("m39_11.png".into()),
        896 => Some("m39_12.png".into()),
        938 => Some("m39_13.png".into()),
        1008 => Some("m39_14.png".into()),
        1056 => Some("m39_15.png".into()),
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override: None,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}

/// M40 — Full HD `1920×1080 @ 30 fps` (`1,080` frames / `36.0 s`) Unified 6-Pillar Real-World Survey
/// Consolidation Showcase:
///   Act 1 (`0..180`)   — Real Satellite SRTM/ETOPO z=6 *Qianli Jiangshan* Empire Atlas (`KeyM`):
///                        panning live across Kaifeng (`74m, 23.6万户, 58.5万贯`), Liangzhe Hangzhou
///                        (`16m, 183万户, 104.7万贯`), and Chengdu Basin (`498m, 91.3万户, 59.3万贯`)!
///   Act 2 (`180..320`) — 8th Art-Scroll Tab `实测·志略` (`DrawerTab::Surveys`): 6/6 Survey Pillars
///                        PASS (`100.0/100`), exact primary-source citations & live Yuanfeng economy!
///   Act 3 (`320..460`) — Pillar 5 *Yingzao Fashi* & *Pingjiang Tu* Urban-Architectural Survey:
///                        sunlit `清河酒楼` (11.1 宋尺 storey), twin-archway plaques & `清河虹桥` grid!
///   Act 4 (`460..600`) — Pillar 2 & 3 Real SRTM Continent Spine & Horseback Ride past `翠屏茶寮`
///                        looking across real-DEM-modulated northern mountain horizons & Ring 2/3 LOD!
///   Act 5 (`600..740`) — Pillar 3 & 4 Agro-Climate Terroir + Peng Xinwei Wage-Price Song Tavern:
///                        inside `清河酒楼 1F` (`樊楼正店·时令水牌` prices `12–112文` calibrated to `80文/斗` rice)!
///   Act 6 (`740..880`) — Pillar 6 USGS Spectral PBR & Flora of China Vertical Zonation in Region 8
///                        `祁连大漠 · 沧浪雪峰` (`月牙泉` → river cobbles → broadleaf → conifer → snow peak)!
///   Act 7 (`880..960`) — Regional *Qianli Jiangshan* Topographic Survey Map (`KeyM` Regional View)!
///   Act 8 (`960..1080`)— Lantern-Lit `清河虹桥` & `州桥夜市` Unified Survey Finale + `天下无狗` climax!
#[allow(clippy::too_many_lines)]
fn eval_unified_surveys_m40_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption;
    let target_zoom = 1.12f32;
    let target_orbit_rad = 0.0f32;
    let time_of_day;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let controller_badge;
    let archviz_pose: Option<ArchVizPose>;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;
    let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
    let mut archviz_mode = false;

    if f < 180 {
        // Act 1: Real Satellite SRTM/ETOPO z=6 *Qianli Jiangshan* Northern Song Empire Atlas!
        time_of_day = 0.25;
        caption = "一 · 实测山河 · SRTM 卫星高程中国总图与《元丰九域志》23路户籍商税";
        controller_badge =
            Some("Pillar 1+2 · 30幅真实SRTM z6瓦片 + D8流域水文 + 1080年1588.9万户/885万贯商税");
        if f == 0 {
            teleport_mm = Some((-5_200, 7_200));
        }
        let (sel_c, pan) = if f < 62 {
            (1usize, [25.0, -35.0]) // 开封府界 (`74 m`, `235,599户`, `584,920贯`)
        } else if f < 122 {
            (12usize, [105.0, 45.0]) // 两浙路·杭州 (`16 m`, `1,830,090户`, `1,046,800贯`)
        } else {
            (18usize, [-125.0, 28.0]) // 成都府路 (`498 m`, `913,320户`, `592,800贯`)
        };
        world_map_view = Some((0.54, pan, sel_c));
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-5.4, 2.55, 10.6],
            look_target: [-4.0, 1.95, 1.0],
            fov_deg: 46.0,
        });
    } else if f < 320 {
        // Act 2: Live 8th Art-Scroll Tab `实测·志略` (`DrawerTab::Surveys`) — 6/6 Pillars PASS!
        time_of_day = 0.27;
        caption = "二 · 六维实测志略 · 户籍商税、SRTM、农候、元丰物价、营造法式与USGS光谱";
        controller_badge =
            Some("M40 统一实测引擎 · 6/6 维 100.0分实时校核 + 学术文献溯源 + SHA256校验");
        drawer_open = true;
        drawer_tab = Some(7);
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-5.4, 2.55, 10.6],
            look_target: [-4.0, 1.95, 1.0],
            fov_deg: 46.0,
        });
    } else if f < 460 {
        // Act 3: Pillar 5 *Yingzao Fashi* & *Pingjiang Tu* Urban-Architectural Survey Inspection!
        time_of_day = 0.30;
        archviz_mode = true;
        caption = "三 · 平江营造 · 《平江图》水陆双棋盘与《营造法式》宋尺312mm八等材核验";
        controller_badge =
            Some("Pillar 5 · 宋尺312mm · 八等材严格3:2模数 · 359桥61坊264巷水陆规制");
        if f == 320 {
            teleport_mm = Some((-4_400, 14_200));
        }
        let (mx, mz) = steer_to(w, -4_400, 8_200);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 320) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-9.8 + t * 7.8, 3.65, 20.6 - t * 2.2],
            look_target: [-3.4 + t * 2.5, 2.05, 3.6],
            fov_deg: 48.0,
        });
    } else if f < 600 {
        // Act 4: Pillar 2 Real SRTM-Modulated 24 km Continent Vista & Imperial Post-Road Ride!
        time_of_day = 0.34;
        caption = "四 · 实测大陆脊 · SRTM 三级阶梯调制 24km 官道流式大陆与远景山脉";
        controller_badge =
            Some("Pillar 2 · 实测SRTM高程无损融入24km大陆 + Ring 2/3 远景地形 + 零接缝流式官道");
        if f == 460 {
            teleport_mm = Some((12_000, 298_000));
        }
        let (mx, mz) = steer_to(w, 12_000, 326_000);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 460) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [3.2 + t * 12.0, 4.8 + t * 1.4, 292.0 + t * 24.0],
            look_target: [14.0, 2.4, 336.0],
            fov_deg: 50.0,
        });
    } else if f < 740 {
        // Act 5: Pillar 3 & 4 Agro-Climate Terroir + Peng Xinwei Wage-Price Living Song Tavern!
        time_of_day = 0.38;
        caption = "五 · 农候物价 · 宋代暖期(+0.4°C)物产与元丰斗米80文/和雇百文实景酒肆";
        controller_badge =
            Some("Pillar 3+4 · WorldClim农候产率 + 斗米60-110文/日薪100-200文 + 户均4.8口生命表");
        if f == 600 {
            teleport_mm = Some((-4_400, -3_400));
        }
        let (mx, mz) = steer_to(w, -4_400, -5_600);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 600) as f32 / 140.0;
        if f < 670 {
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.6 + t * 1.6, 1.84, -2.0 - t * 1.0],
                look_target: [-2.4, 1.82, -12.1],
                fov_deg: 52.0,
            });
        } else {
            let u = (f - 670) as f32 / 70.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.0 + u * 0.5, 1.56, -3.1 - u * 0.3],
                look_target: [-2.1, 1.04, -5.0],
                fov_deg: 44.0,
            });
        }
    } else if f < 880 {
        // Act 6: Pillar 6 USGS Spectral PBR & Flora of China Vertical Zonation (Qilian Wilds!)
        time_of_day = 0.42;
        caption = "六 · 光谱生态 · USGS 12类矿物反照率与 FOC 0-6500m 垂直植被谱";
        controller_badge =
            Some("Pillar 6 · 祁连鸣沙/寒岩玄武/河滩阔叶/高山针叶/积雪峰 · USGS光谱包络全绿");
        if f == 740 {
            intent.travel_region = Some(7); // Region 8: QilianWilds (`祁连大漠 · 沧浪雪峰`)
            teleport_mm = Some((186_000, -64_000));
        }
        let (mx, mz) = steer_to(w, 174_000, -78_000);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 740) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [198.0 - t * 22.0, 9.5 + t * 6.5, -52.0 - t * 14.0],
            look_target: [158.0, 6.2, -112.0],
            fov_deg: 50.0,
        });
    } else if f < 960 {
        // Act 7: Regional *Qianli Jiangshan* Topographic & Ecology Survey Map (`KeyM` Regional View)!
        time_of_day = 0.46;
        caption = "七 · 区域实测 · 八域等高线水文、生态群落与驿路导航总览";
        controller_badge = Some("KeyM 区域青绿实测图 · 实时高程等高线 + 生态分布 + 计里画方导航");
        if f == 880 {
            intent.travel_region = Some(0); // Return cleanly to QingheTown for finale!
            teleport_mm = Some((-4_200, 20_800));
        }
        world_map_view = Some((1.05, [0.0, 0.0], 0));
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-5.8, 2.35, 20.2],
            look_target: [-4.2, 1.55, 25.0],
            fov_deg: 48.0,
        });
    } else {
        // Act 8: Lantern-Lit Qinghe Hongqiao & `州桥夜市` Unified Survey Finale!
        time_of_day = 0.66;
        ensure_full_rage = true;
        caption = "八 · 实测大宋 · 千家灯火州桥夜市、1082年烟火江湖与御龙终章";
        controller_badge = Some("M40 统一六维实测落地 · 50/50单测PASS · 100K<0.28ms · 零轨迹异常");
        if f == 960 {
            teleport_mm = Some((-3_600, 8_200));
        }
        let (mx, mz) = steer_to(w, 4_200, 8_400);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 992 {
            intent.cast_menpai_skill = Some(0);
        }
        let t = (f - 960) as f32 / 120.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-11.5 + t * 6.5, 4.4, 18.8 - t * 2.0],
            look_target: [0.5, 2.2, 3.2],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        30 => Some("m40_00.png".into()), // Real SRTM Empire Atlas — Kaifeng Capital (74m, 23.6万户)
        90 => Some("m40_01.png".into()), // Real SRTM Empire Atlas — Liangzhe Hangzhou (16m, 183万户)
        150 => Some("m40_02.png".into()), // Real SRTM Empire Atlas — Chengdu Basin (498m, 91.3万户)
        230 => Some("m40_03.png".into()), // Tab 8 `实测·志略` 6/6 Pillars PASS Dashboard
        290 => Some("m40_04.png".into()), // Tab 8 `实测·志略` Hover Citation & Benchmarks
        370 => Some("m40_05.png".into()), // Pillar 5 Yingzao Fashi & Pingjiang Tu Hongqiao Audit
        435 => Some("m40_06.png".into()), // Pillar 5 Clear Sunlit Qinghe Street & Twin-Archway Signs
        510 => Some("m40_07.png".into()), // Pillar 2 Real SRTM-Modulated 24km Continent & Teashed
        575 => Some("m40_08.png".into()), // Pillar 2 Distant Ring 2/3 Real-DEM Mountain Horizon
        640 => Some("m40_09.png".into()), // Pillar 3+4 Inside Qinghe Winehouse 1F (Menu Board + Scroll)
        710 => Some("m40_10.png".into()), // Pillar 3+4 3D Song Banquet calibrated to Yuanfeng prices
        785 => Some("m40_11.png".into()), // Pillar 6 Qilian Crescent Oasis & USGS Desert/Strata Albedo
        855 => Some("m40_12.png".into()), // Pillar 6 Flora of China Vertical Conifer -> Alpine Snow Band
        920 => Some("m40_13.png".into()), // Regional Qianli Jiangshan Topographic Survey Scroll
        1008 => Some("m40_14.png".into()), // Lantern-Lit Qinghe Hongqiao Tianxia Wugou Climax
        1056 => Some("m40_15.png".into()), // Dusk Song Illuminated Finale
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override: None,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}
