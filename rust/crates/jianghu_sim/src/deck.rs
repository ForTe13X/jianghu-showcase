//! Soul Sacrifice (PSV)-inspired Offering Deck: 3 Pages × 3 Active Slots = 9 wuxia skills
//! hydrated directly from `godot/labs/combat_lab/data/skills/*.json`.

use jianghu_core::{ContentRegistry, Element};

pub const PAGE_COUNT: usize = 3;
pub const OFFERINGS_PER_PAGE: usize = 3;
pub const DECK_SIZE: usize = PAGE_COUNT * OFFERINGS_PER_PAGE;

pub const PAGE_TITLES: [(&str, &str); PAGE_COUNT] = [
    ("I · 锋刃破阵", "BLADE"),
    ("II · 五行内劲", "ELEMENT"),
    ("III · 擒拿破招", "CONTROL"),
];

pub const SLOT_BUTTONS: [&str; OFFERINGS_PER_PAGE] = ["X/1", "Y/2", "B/3"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryKind {
    BladeArc,
    Whirlwind,
    KnifeFan,
    FireMeteor,
    FrostFan,
    ThunderPillar,
    MeridianDash,
    SnareNet,
    QiEmpower,
}

#[derive(Clone, Debug)]
pub struct OfferingSkill {
    pub id: &'static str,
    pub display_name: String,
    pub subtitle_en: &'static str,
    pub element: Element,
    pub delivery: DeliveryKind,
    pub base_power: i32,
    pub qi_cost: i32,
    pub cooldown_ticks: u16,
    pub range_mm: i32,
    pub arc_half_u16: u16,
    pub windup_ticks: u8,
    pub active_ticks: u8,
    pub recovery_ticks: u8,
    /// Ticks elapsed from release when MFF-style delay-cancel (`dc`) opens with bonus rage.
    pub cancel_tick: u8,
    pub color_rgb: [f32; 3],
    pub hdr_rgb: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct OfferingDeck {
    pub skills: Vec<OfferingSkill>,
    pub active_page: usize,
    pub active_slot: usize,
    pub cooldowns: [u16; DECK_SIZE],
    pub charging: bool,
    pub charge_ticks: u16,
    pub empowered: bool,
    pub page_flip_flash: u8,
    pub slot_select_flash: u8,
}

impl OfferingDeck {
    pub const CHARGE_STAGE1_TICKS: u16 = 16; // ~0.27 s -> Tempered (蓄势)
    pub const CHARGE_STAGE2_TICKS: u16 = 38; // ~0.63 s -> Ink Overcharge (墨鸣)
    pub const CHARGE_MAX_TICKS: u16 = 54;

    pub fn from_content(content: &ContentRegistry) -> Self {
        #[allow(clippy::type_complexity)]
        let specs: &[(
            &'static str,
            &'static str,
            &'static str,
            Element,
            DeliveryKind,
            i32,
            i32,
            u16,
            i32,
            u16,
            u8,
            u8,
            u8,
            [f32; 3],
            [f32; 3],
        )] = &[
            // Page I · 锋刃破阵
            (
                "skill.blade.pofeng_dao",
                "破风刀",
                "Wind Cleave",
                Element::Wind,
                DeliveryKind::BladeArc,
                62,
                6,
                22,
                5_200,
                11_800,
                4,
                7,
                11,
                [0.14, 0.84, 0.70],
                [0.52, 3.40, 2.55],
            ),
            (
                "skill.fist.hengsao_qianjun",
                "横扫千军",
                "360 Sweep",
                Element::Steel,
                DeliveryKind::Whirlwind,
                58,
                12,
                40,
                4_600,
                32_767,
                5,
                10,
                13,
                [0.10, 0.76, 0.56],
                [0.34, 2.85, 1.90],
            ),
            (
                "skill.hidden_weapon.liuye_feidao",
                "柳叶飞刀",
                "Blade Fan",
                Element::Steel,
                DeliveryKind::KnifeFan,
                36,
                4,
                16,
                12_500,
                4_200,
                3,
                5,
                9,
                [0.74, 0.88, 0.98],
                [4.6, 5.6, 7.2],
            ),
            // Page II · 五行内劲
            (
                "skill.fist.liehuo_quan",
                "烈火拳",
                "Blaze Lotus",
                Element::Fire,
                DeliveryKind::FireMeteor,
                78,
                14,
                42,
                4_500,
                32_767,
                6,
                11,
                14,
                [1.00, 0.42, 0.16],
                [9.0, 3.6, 0.9],
            ),
            (
                "skill.palm.hanshuang_zhang",
                "寒霜掌",
                "Frost Fan",
                Element::Frost,
                DeliveryKind::FrostFan,
                54,
                10,
                36,
                6_200,
                8_600,
                5,
                9,
                12,
                [0.34, 0.82, 1.00],
                [2.1, 6.0, 8.6],
            ),
            (
                "skill.fist.leishen_yin",
                "雷神印",
                "Thunder Seal",
                Element::Thunder,
                DeliveryKind::ThunderPillar,
                70,
                16,
                48,
                4_600,
                32_767,
                7,
                12,
                14,
                [0.68, 0.56, 1.00],
                [5.8, 4.6, 10.5],
            ),
            // Page III · 擒拿破招
            (
                "skill.dianxue.pozhao",
                "洞门指",
                "Pierce Dash",
                Element::Meridian,
                DeliveryKind::MeridianDash,
                68,
                10,
                32,
                6_800,
                5_200,
                3,
                9,
                10,
                [0.38, 0.66, 1.00],
                [3.2, 5.4, 9.2],
            ),
            (
                "skill.net.pao_wang",
                "抛网",
                "Snare Net",
                Element::Iron,
                DeliveryKind::SnareNet,
                30,
                8,
                34,
                10_500,
                3_600,
                4,
                6,
                10,
                [0.88, 0.68, 0.30],
                [4.6, 3.4, 1.2],
            ),
            (
                "skill.qigong.xuli_jue",
                "蓄力诀",
                "Qi Surge",
                Element::Qi,
                DeliveryKind::QiEmpower,
                22,
                0,
                52,
                4_600,
                32_767,
                4,
                9,
                9,
                [1.00, 0.84, 0.28],
                [7.4, 5.6, 1.5],
            ),
        ];

        let skills = specs
            .iter()
            .map(|spec| {
                let json_def = content.skills.get(spec.0);
                let display_name = json_def
                    .map(|d| d.display_name.clone())
                    .unwrap_or_else(|| spec.1.to_owned());
                let base_power = json_def
                    .filter(|d| d.power > 0)
                    .map(|d| ((d.power * 72) / 100).max(24))
                    .unwrap_or(spec.5);
                OfferingSkill {
                    id: spec.0,
                    display_name,
                    subtitle_en: spec.2,
                    element: spec.3,
                    delivery: spec.4,
                    base_power,
                    qi_cost: spec.6,
                    cooldown_ticks: spec.7,
                    range_mm: spec.8,
                    arc_half_u16: spec.9,
                    windup_ticks: spec.10,
                    active_ticks: spec.11,
                    recovery_ticks: spec.12,
                    cancel_tick: spec.10.saturating_add(spec.11 / 2).max(4),
                    color_rgb: spec.13,
                    hdr_rgb: spec.14,
                }
            })
            .collect();

        Self {
            skills,
            active_page: 0,
            active_slot: 0,
            cooldowns: [0; DECK_SIZE],
            charging: false,
            charge_ticks: 0,
            empowered: false,
            page_flip_flash: 0,
            slot_select_flash: 0,
        }
    }

    #[inline]
    pub const fn active_index(&self) -> usize {
        self.active_page * OFFERINGS_PER_PAGE + self.active_slot
    }

    #[inline]
    pub fn active_skill(&self) -> &OfferingSkill {
        &self.skills[self.active_index()]
    }

    #[inline]
    pub const fn charge_stage(&self) -> u8 {
        if !self.charging {
            0
        } else if self.charge_ticks >= Self::CHARGE_STAGE2_TICKS {
            2
        } else if self.charge_ticks >= Self::CHARGE_STAGE1_TICKS {
            1
        } else {
            0
        }
    }

    #[inline]
    pub fn charge_ratio(&self) -> f32 {
        (f32::from(self.charge_ticks) / f32::from(Self::CHARGE_STAGE2_TICKS)).clamp(0.0, 1.0)
    }

    pub fn flip_page(&mut self, delta: i8) {
        if delta == 0 {
            return;
        }
        let next = (self.active_page as isize + isize::from(delta)).rem_euclid(PAGE_COUNT as isize);
        self.active_page = next as usize;
        self.page_flip_flash = 16;
    }

    pub fn select_slot(&mut self, slot: u8) {
        let s = (slot as usize).min(OFFERINGS_PER_PAGE - 1);
        if self.active_slot != s {
            self.active_slot = s;
            self.slot_select_flash = 12;
        }
    }

    pub fn select_page_and_slot(&mut self, page: u8, slot: u8) {
        let p = (page as usize).min(PAGE_COUNT - 1);
        let s = (slot as usize).min(OFFERINGS_PER_PAGE - 1);
        if self.active_page != p {
            self.active_page = p;
            self.page_flip_flash = 16;
        }
        if self.active_slot != s {
            self.active_slot = s;
            self.slot_select_flash = 12;
        }
    }

    pub fn tick_cooldowns(&mut self) {
        for cd in &mut self.cooldowns {
            *cd = cd.saturating_sub(1);
        }
        self.page_flip_flash = self.page_flip_flash.saturating_sub(1);
        self.slot_select_flash = self.slot_select_flash.saturating_sub(1);
    }
}
