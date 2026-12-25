//! M45 Deterministic Autonomous Living Engine — Northern Song Wuxia Adaptation of
//! `<bevy-survival-lab>` (`v27d / v28` Reports 39–41: 13-Thinker Desiring-Function,
//! Drive-Dominant Psychic Fusion, Allostatic `Conatus`, Live Commonsense Grounding &
//! Zero-Heap POD Coupled Multi-Agent Cohort).
//!
//! Hard invariants obeyed strictly:
//! - **Pure fixed-point integer basis points (`bps`, `0..=10_000`)** inside simulation kernels
//!   (no floating-point transcendental calls in sim state transitions).
//! - **Deterministic RNG** via `RngService` / splitmix64 seeded strictly from `RngStreamId::AgentVariation`.
//! - **Zero per-agent heap allocations** in `CompactSongResident` (`Copy`, `<= 256 B` POD) so the
//!   architecture scales smoothly from Qinghe's 32 live town citizens to `100,000–20,000,000` Song residents.

use jianghu_core::{RngService, RngStreamId, StateHash, StateHasher};

pub const SONG_ASSEMBLAGE_COUNT: usize = 7;
pub const MEMORY_CONE_CAP: usize = 8;

/// Seven structurally distinct Northern Song Wuxia life assemblages (`Agent × Object × Space × Peer`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SongAssemblageKind {
    /// `百工造物` — Creative matter-shaping labor: wok, silk loom, kiln, forge (*Hegel + Freud*).
    MatterShapingCraft = 0,
    /// `静心养生` — Restorative *Care of the Self*: Jianzhan tea, hot bath, garden walk (*Foucault + Spinoza*).
    CareOfTheSelfRest = 1,
    /// `逐名竞贵` — Chasing hollow official/patron status trophy (*Lacan Big Other*).
    PrestigeTrophyChase = 2,
    /// `逆境淬剑` — Strenuous martial/culinary self-overcoming trial after defeat (*Nietzsche Amor Fati*).
    AmorFatiSelfOvercoming = 3,
    /// `嫉妒暗算` — Envious guild gossip, price undercut or clique intrigue (*Nietzsche Ressentiment*).
    RessentimentIntrigue = 4,
    /// `雅韵游赏` — Tasteful *Guofeng* couture stroll, lantern vista, *guzheng* music & playful Camp (*Sontag + Leibniz*).
    GuofengAestheticImmersion = 5,
    /// `知音共饮` — Warm mutual-recognition banquet & rice-wine fellowship (*Hegel Anerkennung*).
    MutualRecognitionFeast = 6,
}

impl SongAssemblageKind {
    pub const ALL: [Self; SONG_ASSEMBLAGE_COUNT] = [
        Self::MatterShapingCraft,
        Self::CareOfTheSelfRest,
        Self::PrestigeTrophyChase,
        Self::AmorFatiSelfOvercoming,
        Self::RessentimentIntrigue,
        Self::GuofengAestheticImmersion,
        Self::MutualRecognitionFeast,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::MatterShapingCraft,
            1 => Self::CareOfTheSelfRest,
            2 => Self::PrestigeTrophyChase,
            3 => Self::AmorFatiSelfOvercoming,
            4 => Self::RessentimentIntrigue,
            5 => Self::GuofengAestheticImmersion,
            _ => Self::MutualRecognitionFeast,
        }
    }

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::MatterShapingCraft => "百工造物",
            Self::CareOfTheSelfRest => "静心养生",
            Self::PrestigeTrophyChase => "逐名竞贵",
            Self::AmorFatiSelfOvercoming => "逆境淬剑",
            Self::RessentimentIntrigue => "嫉妒暗算",
            Self::GuofengAestheticImmersion => "雅韵游赏",
            Self::MutualRecognitionFeast => "知音共饮",
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Self::MatterShapingCraft => "Artisan Craft",
            Self::CareOfTheSelfRest => "Care of Self",
            Self::PrestigeTrophyChase => "Status Trophy",
            Self::AmorFatiSelfOvercoming => "Amor Fati Trial",
            Self::RessentimentIntrigue => "Guild Intrigue",
            Self::GuofengAestheticImmersion => "Guofeng Aesthetics",
            Self::MutualRecognitionFeast => "Kindred Feast",
        }
    }
}

/// Dominant philosophical / psychic driver winning a decision cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PsychicDriverKind {
    LeibnizLockeSontag = 0,
    LacanZizekObjetA = 1,
    BergsonMemoryCone = 2,
    FreudSublimation = 3,
    FoucaultCareOfSelf = 4,
    SpinozaHegelConatus = 5,
    NietzscheExistential = 6,
}

impl PsychicDriverKind {
    pub const COUNT: usize = 7;

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::LeibnizLockeSontag => "微感雅韵",
            Self::LacanZizekObjetA => "欲望移置",
            Self::BergsonMemoryCone => "绵延记忆",
            Self::FreudSublimation => "潜能升华",
            Self::FoucaultCareOfSelf => "关怀自身",
            Self::SpinozaHegelConatus => "自存互认",
            Self::NietzscheExistential => "命运抉择",
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Self::LeibnizLockeSontag => "Sensory",
            Self::LacanZizekObjetA => "Objet-a",
            Self::BergsonMemoryCone => "MemoryCone",
            Self::FreudSublimation => "Sublimation",
            Self::FoucaultCareOfSelf => "Self-Care",
            Self::SpinozaHegelConatus => "Conatus",
            Self::NietzscheExistential => "Amor Fati",
        }
    }
}

/// Static Northern Song assemblage profile expressed in integer basis points (`0..=10_000`) and copper `wen`.
#[derive(Clone, Copy, Debug)]
pub struct SongAssemblageSpec {
    pub kind: SongAssemblageKind,
    pub sensory_bps: u16,
    pub camp_elegance_bps: u16,
    pub matter_shaping_bps: u16,
    pub big_other_prestige_bps: u16,
    /// Signed active joyful `Conatus` delta (`-10_000..=+10_000`).
    pub spinoza_joy_bps: i16,
    /// Base cost in Northern Song copper `wen` (`文`, Yuanfeng calibrated).
    pub base_cost_wen: i32,
    pub requires_healthy: bool,
    pub outdoor_exposed: bool,
    pub liquor_units: u8,
}

pub const SONG_ASSEMBLAGE_SPECS: [SongAssemblageSpec; SONG_ASSEMBLAGE_COUNT] = [
    SongAssemblageSpec {
        kind: SongAssemblageKind::MatterShapingCraft,
        sensory_bps: 7_000,
        camp_elegance_bps: 1_600,
        matter_shaping_bps: 9_500,
        big_other_prestige_bps: 2_500,
        spinoza_joy_bps: 8_200,
        base_cost_wen: 36,
        requires_healthy: false,
        outdoor_exposed: false,
        liquor_units: 0,
    },
    SongAssemblageSpec {
        kind: SongAssemblageKind::CareOfTheSelfRest,
        sensory_bps: 7_200,
        camp_elegance_bps: 1_200,
        matter_shaping_bps: 1_500,
        big_other_prestige_bps: 1_000,
        spinoza_joy_bps: 6_600,
        base_cost_wen: 45,
        requires_healthy: false,
        outdoor_exposed: false,
        liquor_units: 0,
    },
    SongAssemblageSpec {
        kind: SongAssemblageKind::PrestigeTrophyChase,
        sensory_bps: 3_400,
        camp_elegance_bps: 2_000,
        matter_shaping_bps: 1_000,
        big_other_prestige_bps: 9_500,
        spinoza_joy_bps: -600,
        base_cost_wen: 220,
        requires_healthy: true,
        outdoor_exposed: false,
        liquor_units: 2,
    },
    SongAssemblageSpec {
        kind: SongAssemblageKind::AmorFatiSelfOvercoming,
        sensory_bps: 5_500,
        camp_elegance_bps: 2_000,
        matter_shaping_bps: 8_600,
        big_other_prestige_bps: 1_200,
        spinoza_joy_bps: 7_800,
        base_cost_wen: 18,
        requires_healthy: true,
        outdoor_exposed: true,
        liquor_units: 0,
    },
    SongAssemblageSpec {
        kind: SongAssemblageKind::RessentimentIntrigue,
        sensory_bps: 1_000,
        camp_elegance_bps: 1_000,
        matter_shaping_bps: 500,
        big_other_prestige_bps: 4_600,
        spinoza_joy_bps: -4_600,
        base_cost_wen: 42,
        requires_healthy: false,
        outdoor_exposed: false,
        liquor_units: 1,
    },
    SongAssemblageSpec {
        kind: SongAssemblageKind::GuofengAestheticImmersion,
        sensory_bps: 9_400,
        camp_elegance_bps: 9_600,
        matter_shaping_bps: 4_600,
        big_other_prestige_bps: 3_200,
        spinoza_joy_bps: 7_200,
        base_cost_wen: 98,
        requires_healthy: true,
        outdoor_exposed: true,
        liquor_units: 1,
    },
    SongAssemblageSpec {
        kind: SongAssemblageKind::MutualRecognitionFeast,
        sensory_bps: 7_800,
        camp_elegance_bps: 2_400,
        matter_shaping_bps: 3_800,
        big_other_prestige_bps: 2_200,
        spinoza_joy_bps: 8_600,
        base_cost_wen: 84,
        requires_healthy: false,
        outdoor_exposed: false,
        liquor_units: 1,
    },
];

/// Compact 8-byte bounded Bergsonian `MemoryCone` slice (zero heap allocation).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryConeSlot {
    pub day: u16,
    pub cue_idx: u8,
    pub affect_kind: u8,
    pub salience_u8: u8,
    pub _pad: [u8; 3],
}

/// Live physical, economic, temporal, and garment context for strict Song commonsense grounding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongWorldContext {
    /// Regional grain/food price index in bps (`10_000 = 1.00×`, `14_500 = 1.45×` canal shock).
    pub food_price_index_bps: u16,
    /// Ambient temperature in tenths of °C (`185 = 18.5°C`, `-20 = -2.0°C` winter frost).
    pub temp_c_tenths: i16,
    /// Shichen index (`0..12`, where `0 = 子时` midnight, `6 = 午时` noon, `10 = 戌时` night market).
    pub shichen: u8,
    pub venue_open: bool,
    pub has_winter_cloak: bool,
}

impl Default for SongWorldContext {
    fn default() -> Self {
        Self {
            food_price_index_bps: 10_000,
            temp_c_tenths: 195,
            shichen: 9, // 酉时 golden dusk market
            venue_open: true,
            has_winter_cloak: true,
        }
    }
}

/// Decision outcome returned by the fixed-point 6-stage `evaluate_song_desiring_grounded` kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongDesiringDecision {
    pub chosen: SongAssemblageKind,
    pub driver: PsychicDriverKind,
    pub winning_score_bps: i32,
    pub vetoed_count: u8,
    pub conjunctive_joy_bps: i16,
    pub commonsense_valid: bool,
}

/// Zero-heap, `Copy` fixed-size POD resident state (`<= 224 B` -> `< 4.2 GiB` at `20,000,000` residents!)
/// unifying calibrated Song physiology, Yuanfeng household cashflow, tasteful *Guofeng* couture dignity,
/// bounded 8-slot Bergsonian `MemoryCone`, and the 13-thinker Drive-Dominant Desiring-Function!
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactSongResident {
    pub id: u32,
    pub copper_wen: i32,
    pub daily_wage_wen: i32,
    pub weekly_rent_wen: i32,
    // Calibrated OCEAN + demographics (integer bps 0..=10_000)
    pub openness_bps: u16,
    pub conscientious_bps: u16,
    pub extraversion_bps: u16,
    pub agreeableness_bps: u16,
    pub neuroticism_bps: u16,
    // Physiology & circadian state (tenths of hour & bps)
    pub sleep_need_h10: u16,
    pub sleep_debt_h10: u16,
    pub immune_bps: u16,
    pub burnout_bps: u16,
    pub mood_bps: i16,
    pub skill_mastery_bps: u16,
    // 13-thinker psychic parameters (bps)
    pub id_frustration_bps: u16,
    pub sublimation_bps: u16,
    pub big_other_bps: u16,
    pub objet_a_restless_bps: u16,
    pub conatus_bps: u16,
    pub equilibrium_conatus_bps: u16,
    pub recognition_hunger_bps: u16,
    pub amor_fati_bps: u16,
    pub ressentiment_bps: u16,
    pub defeat_shock_bps: u16,
    pub panoptic_fatigue_bps: u16,
    pub care_of_self_bps: u16,
    pub petites_acc_bps: u16,
    pub differance_drive_bps: u16,
    pub sensory_erotics_bps: u16,
    pub guofeng_camp_bps: u16,
    /// Tasteful *Guofeng* garment/couture dignity (`0..=10_000`, boosts MutualRecognition & Sontag joy)
    /// balanced against `gaudy_excess_bps` (penalizes hollow tasteless ostentation).
    pub couture_dignity_bps: u16,
    pub gaudy_excess_bps: u16,
    // Closed-loop temporal memory & trace arrays (fixed-size, zero heap)
    pub derrida_trace_bps: [u16; SONG_ASSEMBLAGE_COUNT],
    pub locke_assoc_bps: [i16; SONG_ASSEMBLAGE_COUNT],
    pub mem_cone: [MemoryConeSlot; MEMORY_CONE_CAP],
    // Compact flags & emergent telemetry counters
    pub income_quintile: u8,
    pub sick_days: u8,
    pub objet_a_attained_mask: u8,
    pub last_kind: u8,
    pub prev_kind: u8,
    pub mem_count: u8,
    pub had_crisis: bool,
    pub _pad: u8,
    pub amor_fati_days: u16,
    pub ressentiment_days: u16,
    pub guofeng_days: u16,
    pub care_days: u16,
    pub ping_pong_events: u16,
    pub veto_redirects: u16,
    pub rng_state: u64,
}

#[inline(always)]
fn splitmix64_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline(always)]
fn rand_bps(state: &mut u64) -> u16 {
    (splitmix64_next(state) % 10_001) as u16
}

/// Approximate standard normal in integer tenths (`-30..=+30`, mean 0, std ~10) via 6-draw CLT.
#[inline(always)]
fn rand_gauss_x10(state: &mut u64) -> i32 {
    let mut sum = 0i32;
    for _ in 0..6 {
        sum += (splitmix64_next(state) % 101) as i32 - 50;
    }
    // 6 uniforms on [-50, 50] have variance 6 * 10000 / 12 = 5000 -> std ~70.7; divide by 7 -> std ~10
    (sum / 7).clamp(-30, 30)
}

impl CompactSongResident {
    /// Synthesizes a correlated, Yuanfeng-calibrated Song resident using an integer-Cholesky
    /// approximation of OCEAN traits (`r(C,N) < 0`, `r(E,O) > 0`, `r(A,C) > 0`) and Song wages.
    pub fn from_seed(id: u32, seed: u64) -> Self {
        let mut st = seed ^ (u64::from(id).wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let z_o = rand_gauss_x10(&mut st);
        let z_c = rand_gauss_x10(&mut st);
        let z_e = rand_gauss_x10(&mut st);
        let z_a = rand_gauss_x10(&mut st);
        let z_n = rand_gauss_x10(&mut st);

        // Correlated integer OCEAN in bps (`[1000..=9200]`)
        let o = (5_200 + z_o * 165).clamp(1_000, 9_400) as u16;
        let c = (5_400 + z_c * 160 + z_o * 20).clamp(1_000, 9_400) as u16;
        let e = (5_000 + z_e * 155 + z_o * 55).clamp(1_000, 9_400) as u16;
        let a = (5_500 + z_a * 150 + z_c * 52).clamp(1_000, 9_400) as u16;
        let n = (4_400 + z_n * 155 - z_c * 65 - z_a * 30).clamp(800, 9_400) as u16;

        let inc_q = (splitmix64_next(&mut st) % 5) as u8;
        // Peng Xinwei Yuanfeng daily wages: 75文 (poor laborer) -> 245文 (master artisan/merchant)
        let daily_wage_wen = 78 + i32::from(inc_q) * 38 + i32::from(c / 280);
        let weekly_rent_wen = (daily_wage_wen * 2).max(140);
        let copper_wen = weekly_rent_wen * (2 + i32::from(inc_q)) + i32::from(c / 20);

        let eq_conatus = (5_600 + i32::from(c) * 20 / 100 + i32::from(o) * 14 / 100
            - i32::from(n) * 32 / 100)
            .clamp(2_200, 8_600) as u16;

        let mut mem_cone = [MemoryConeSlot::default(); MEMORY_CONE_CAP];
        mem_cone[0] = MemoryConeSlot {
            day: 0,
            cue_idx: (id % SONG_ASSEMBLAGE_COUNT as u32) as u8,
            affect_kind: 0,
            salience_u8: 140,
            _pad: [0; 3],
        };

        Self {
            id,
            copper_wen,
            daily_wage_wen,
            weekly_rent_wen,
            openness_bps: o,
            conscientious_bps: c,
            extraversion_bps: e,
            agreeableness_bps: a,
            neuroticism_bps: n,
            sleep_need_h10: (72 + (rand_gauss_x10(&mut st) / 5)).clamp(62, 86) as u16,
            sleep_debt_h10: (10 + i32::from(n) / 700) as u16,
            immune_bps: 8_600,
            burnout_bps: (1_500 + i32::from(n) * 22 / 100).clamp(500, 8_500) as u16,
            mood_bps: (3_000 - i32::from(n) * 25 / 100) as i16,
            skill_mastery_bps: (3_600 + i32::from(inc_q) * 650 + i32::from(c) / 10).min(9_500)
                as u16,
            id_frustration_bps: (2_000 + i32::from(n) * 26 / 100).clamp(600, 9_400) as u16,
            sublimation_bps: (2_500 + i32::from(c) * 45 / 100 + i32::from(o) * 30 / 100)
                .clamp(1_500, 9_500) as u16,
            big_other_bps: (2_000
                + i32::from(e) * 42 / 100
                + i32::from(n) * 28 / 100
                + i32::from(inc_q) * 220)
                .clamp(1_000, 9_500) as u16,
            objet_a_restless_bps: (3_500 + i32::from(o) * 45 / 100 + i32::from(n) * 15 / 100)
                .clamp(2_000, 9_500) as u16,
            conatus_bps: (5_000 + i32::from(c) * 25 / 100 + i32::from(o) * 15 / 100
                - i32::from(n) * 20 / 100)
                .clamp(2_500, 9_200) as u16,
            equilibrium_conatus_bps: eq_conatus,
            recognition_hunger_bps: (2_800 + i32::from(e) * 35 / 100 + i32::from(a) * 25 / 100)
                .clamp(1_500, 9_200) as u16,
            amor_fati_bps: (2_200 + i32::from(o) * 44 / 100 + i32::from(c) * 34 / 100
                - i32::from(n) * 34 / 100)
                .clamp(900, 9_600) as u16,
            ressentiment_bps: (1_200 + i32::from(n) * 58 / 100 + i32::from(10_000 - a) * 25 / 100
                - i32::from(o) * 22 / 100)
                .clamp(600, 9_600) as u16,
            defeat_shock_bps: 0,
            panoptic_fatigue_bps: (1_800 + if inc_q <= 2 { 1_600 } else { 400 }) as u16,
            care_of_self_bps: (2_600 + i32::from(10_000 - e) * 44 / 100 + i32::from(a) * 24 / 100)
                .clamp(1_500, 9_500) as u16,
            petites_acc_bps: 2_000,
            differance_drive_bps: (3_500 + i32::from(o) * 50 / 100).clamp(2_000, 9_500) as u16,
            sensory_erotics_bps: (2_200 + i32::from(o) * 58 / 100 + i32::from(a) * 15 / 100)
                .clamp(1_500, 9_500) as u16,
            guofeng_camp_bps: (1_200 + i32::from(o) * 66 / 100 + i32::from(e) * 18 / 100)
                .clamp(800, 9_600) as u16,
            couture_dignity_bps: (4_200 + i32::from(inc_q) * 750 + i32::from(o) / 6).min(9_500)
                as u16,
            gaudy_excess_bps: 600,
            derrida_trace_bps: [0; SONG_ASSEMBLAGE_COUNT],
            locke_assoc_bps: [0; SONG_ASSEMBLAGE_COUNT],
            mem_cone,
            income_quintile: inc_q,
            sick_days: 0,
            objet_a_attained_mask: 0,
            last_kind: 0,
            prev_kind: 0,
            mem_count: 1,
            had_crisis: false,
            _pad: 0,
            amor_fati_days: 0,
            ressentiment_days: 0,
            guofeng_days: 0,
            care_days: 0,
            ping_pong_events: 0,
            veto_redirects: 0,
            rng_state: st,
        }
    }

    /// Leibnizian micro-perception intake + Lockean empirical association update.
    pub fn absorb_micro_perception(&mut self, cue_idx: u8, intensity_bps: u16, valence_bps: i16) {
        self.petites_acc_bps = self
            .petites_acc_bps
            .saturating_add(intensity_bps)
            .min(20_000);
        let k = (cue_idx as usize).min(SONG_ASSEMBLAGE_COUNT - 1);
        let cur = i32::from(self.locke_assoc_bps[k]);
        let next = (cur * 60 + i32::from(valence_bps) * 40) / 100;
        self.locke_assoc_bps[k] = next.clamp(-10_000, 10_000) as i16;
    }

    /// Push a bounded, deduplicated Bergsonian memory slice into the 8-slot `MemoryCone`.
    pub fn push_memory_dedup(&mut self, day: u16, cue_idx: u8, affect_kind: u8, salience_u8: u8) {
        let n = usize::from(self.mem_count).min(MEMORY_CONE_CAP);
        for i in 0..n {
            if self.mem_cone[i].cue_idx == cue_idx && self.mem_cone[i].affect_kind == affect_kind {
                if salience_u8 >= self.mem_cone[i].salience_u8 {
                    self.mem_cone[i] = MemoryConeSlot {
                        day,
                        cue_idx,
                        affect_kind,
                        salience_u8,
                        _pad: [0; 3],
                    };
                }
                return;
            }
        }
        if n < MEMORY_CONE_CAP {
            self.mem_cone[n] = MemoryConeSlot {
                day,
                cue_idx,
                affect_kind,
                salience_u8,
                _pad: [0; 3],
            };
            self.mem_count = (n + 1) as u8;
        } else {
            let mut min_i = 0usize;
            let mut min_s = self.mem_cone[0].salience_u8;
            for i in 1..MEMORY_CONE_CAP {
                if self.mem_cone[i].salience_u8 < min_s {
                    min_s = self.mem_cone[i].salience_u8;
                    min_i = i;
                }
            }
            if salience_u8 > min_s {
                self.mem_cone[min_i] = MemoryConeSlot {
                    day,
                    cue_idx,
                    affect_kind,
                    salience_u8,
                    _pad: [0; 3],
                };
            }
        }
    }

    #[inline]
    pub fn memory_resonance_bps(&self, cue_idx: u8) -> i32 {
        let n = usize::from(self.mem_count).min(MEMORY_CONE_CAP);
        let mut best = 0i32;
        for i in 0..n {
            if self.mem_cone[i].cue_idx == cue_idx {
                let r = (i32::from(self.mem_cone[i].salience_u8) * 5_200) / 255;
                if r > best {
                    best = r;
                }
            }
        }
        best
    }
}

/// M46 Pre-hoisted per-day world context eliminating `7 × N` repeated divisions per day while
/// remaining 100% bit-exact identical to `SongWorldContext`.
#[derive(Clone, Copy, Debug)]
pub struct PreparedSongDayContext {
    pub raw: SongWorldContext,
    pub adj_cost_wen: [i32; SONG_ASSEMBLAGE_COUNT],
    pub frost_uncloaked: bool,
}

impl PreparedSongDayContext {
    #[inline]
    pub fn prepare(ctx: SongWorldContext) -> Self {
        let mut adj_cost_wen = [0i32; SONG_ASSEMBLAGE_COUNT];
        let mut k = 0usize;
        while k < SONG_ASSEMBLAGE_COUNT {
            adj_cost_wen[k] = (SONG_ASSEMBLAGE_SPECS[k].base_cost_wen
                * i32::from(ctx.food_price_index_bps))
                / 10_000;
            k += 1;
        }
        Self {
            raw: ctx,
            adj_cost_wen,
            frost_uncloaked: ctx.temp_c_tenths < 0 && !ctx.has_winter_cloak,
        }
    }
}

/// Evaluates all 7 Northern Song assemblages using fixed-point **Drive-Dominant Psychic Fusion**
/// (`0.82 * max_drive + 0.38 * residual_mean`) gated by live economic/physiological/weather
/// commonsense feasibility filters (`0` ungrounded decisions!).
impl CompactSongResident {
    #[inline]
    pub fn evaluate_desiring_grounded(&self, ctx: &SongWorldContext) -> SongDesiringDecision {
        let pctx = PreparedSongDayContext::prepare(*ctx);
        self.evaluate_desiring_prepared(&pctx)
    }

    /// M46 Hot-path evaluator accepting pre-hoisted `PreparedSongDayContext` (bit-exact with
    /// `evaluate_desiring_grounded`).
    #[inline]
    pub fn evaluate_desiring_prepared(
        &self,
        pctx: &PreparedSongDayContext,
    ) -> SongDesiringDecision {
        let ctx = &pctx.raw;
        let apperceived = self.petites_acc_bps >= 7_500;
        let leibniz_mult = if apperceived { 13_500i32 } else { 8_500i32 };

        let mut best_idx = 1usize; // Safe fallback: CareOfTheSelfRest
        let mut best_score = i32::MIN;
        let mut best_driver = PsychicDriverKind::FoucaultCareOfSelf;
        let mut best_valid = false;
        let mut vetoed_count = 0u8;

        for (k, spec) in SONG_ASSEMBLAGE_SPECS.iter().enumerate() {
            // 1. Leibniz + Locke + Sontag (with tasteful Guofeng couture dignity bonus vs gaudy penalty!)
            let locke_val = i32::from(self.locke_assoc_bps[k]);
            let dignity_lift = if spec.kind == SongAssemblageKind::GuofengAestheticImmersion {
                (i32::from(self.couture_dignity_bps) * 18 - i32::from(self.gaudy_excess_bps) * 28)
                    / 100
            } else {
                0
            };
            let raw_sensory = (3_600 * i32::from(spec.sensory_bps) / 10_000
                * i32::from(self.sensory_erotics_bps)
                / 10_000)
                + (4_400 * i32::from(spec.camp_elegance_bps) / 10_000
                    * i32::from(self.guofeng_camp_bps)
                    / 10_000);
            let sensory_sontag =
                (raw_sensory * leibniz_mult) / 10_000 + (locke_val * 28) / 100 + dignity_lift;

            // 2. Lacan & Žižek: `Objet petit a` post-attainment horizon shift + Big Other gaze
            let attained = (self.objet_a_attained_mask & (1u8 << k)) != 0;
            let lacan_score = if attained {
                -(6_500 * i32::from(self.objet_a_restless_bps)) / 10_000
            } else {
                let gaze_factor = 12_500 - (3_000 * i32::from(self.conatus_bps)) / 10_000;
                let base_prestige = (i32::from(spec.big_other_prestige_bps)
                    * i32::from(self.big_other_bps)
                    / 10_000)
                    * gaze_factor
                    / 10_000;
                let horizon = if spec.matter_shaping_bps > 6_000 {
                    (3_200 * i32::from(self.objet_a_restless_bps)) / 10_000
                } else {
                    0
                };
                // Gaudy excess alienates authentic prestige into hollow exhaustion
                let gaudy_drag = if spec.kind == SongAssemblageKind::PrestigeTrophyChase {
                    -(i32::from(self.gaudy_excess_bps) * 22) / 100
                } else {
                    0
                };
                base_prestige + horizon + gaudy_drag
            };

            // 3. Bergson: deduplicated 8-slot MemoryCone resonance
            let bergson_mem = self.memory_resonance_bps(k as u8);

            // 4. Derrida: exponential trace contrast drift preventing monotonous loops
            let derrida_drift = -(i32::from(self.derrida_trace_bps[k]) * 4_200 / 10_000
                * i32::from(self.differance_drive_bps)
                / 10_000);

            // 5. Freud: Sublimation redirecting unmet frustration into high craft or Guofeng art
            let freud_sublimation = match spec.kind {
                SongAssemblageKind::MatterShapingCraft
                | SongAssemblageKind::GuofengAestheticImmersion => {
                    (i32::from(self.id_frustration_bps) * i32::from(self.sublimation_bps) / 10_000)
                        * 13_500
                        / 10_000
                }
                _ => 0,
            };

            // 6. Foucault: Panoptic discipline fatigue -> restorative Care of the Self
            let foucault_care = if spec.kind == SongAssemblageKind::CareOfTheSelfRest {
                (i32::from(self.panoptic_fatigue_bps)
                    * (5_800 + (i32::from(self.care_of_self_bps) * 58) / 100))
                    / 10_000
            } else if spec.kind == SongAssemblageKind::PrestigeTrophyChase {
                -(i32::from(self.panoptic_fatigue_bps) * 30) / 100
            } else {
                0
            };

            // 7. Spinoza & Hegel: Active joyful Conatus + Matter-Shaping Mastery + Mutual Recognition
            let clarity = if spec.spinoza_joy_bps < 0 {
                (i32::from(self.conatus_bps) * 42) / 100
            } else {
                2_000 + (i32::from(self.conatus_bps) * 24) / 100
            };
            let feast_rec = if spec.kind == SongAssemblageKind::MutualRecognitionFeast {
                (i32::from(self.recognition_hunger_bps) * 42) / 100
                    + (i32::from(self.couture_dignity_bps) * 10) / 100
            } else {
                0
            };
            let spinoza_hegel = (i32::from(spec.spinoza_joy_bps) * clarity) / 10_000
                + (i32::from(spec.matter_shaping_bps) * i32::from(self.recognition_hunger_bps)
                    / 10_000)
                    * 28
                    / 100
                + feast_rec;

            // 8. Nietzsche: Existential bifurcation under defeat shock (`Amor Fati` vs `Ressentiment`)
            let nietzsche_fork = match spec.kind {
                SongAssemblageKind::AmorFatiSelfOvercoming => {
                    (i32::from(self.defeat_shock_bps) * i32::from(self.amor_fati_bps) / 10_000)
                        * 14_500
                        / 10_000
                }
                SongAssemblageKind::RessentimentIntrigue => {
                    let vuln = 14_000 - (i32::from(self.conatus_bps) * 50) / 100;
                    ((i32::from(self.defeat_shock_bps) * i32::from(self.ressentiment_bps) / 10_000)
                        * 14_000
                        / 10_000)
                        * vuln
                        / 10_000
                        - (i32::from(self.amor_fati_bps) * 12) / 100
                }
                _ => 0,
            };

            // 9. Live Northern Song Commonsense Grounding Veto (affordability, illness, freezing weather, venue curfew)
            let adj_cost_wen = pctx.adj_cost_wen[k];
            let affordable =
                !(adj_cost_wen > (self.copper_wen.max(0) * 20) / 100 && adj_cost_wen > 75);
            let healthy_ok = !(self.sick_days > 0 && spec.requires_healthy);
            let weather_ok = !(spec.outdoor_exposed && pctx.frost_uncloaked);
            let venue_ok = ctx.venue_open
                || matches!(
                    spec.kind,
                    SongAssemblageKind::CareOfTheSelfRest
                        | SongAssemblageKind::MatterShapingCraft
                        | SongAssemblageKind::AmorFatiSelfOvercoming
                );
            let cs_ok = affordable && healthy_ok && weather_ok && venue_ok;
            if !cs_ok {
                vetoed_count = vetoed_count.saturating_add(1);
            }

            // 10. Hardened `v28` Drive-Dominant Psychic Fusion (`0.82 * max_drive + 0.38 * residual_mean`)
            let drives: [(PsychicDriverKind, i32); 7] = [
                (PsychicDriverKind::LeibnizLockeSontag, sensory_sontag),
                (PsychicDriverKind::LacanZizekObjetA, lacan_score),
                (PsychicDriverKind::BergsonMemoryCone, bergson_mem),
                (PsychicDriverKind::FreudSublimation, freud_sublimation),
                (PsychicDriverKind::FoucaultCareOfSelf, foucault_care),
                (PsychicDriverKind::SpinozaHegelConatus, spinoza_hegel),
                (PsychicDriverKind::NietzscheExistential, nietzsche_fork),
            ];
            let mut max_d = i32::MIN;
            let mut dom = PsychicDriverKind::SpinozaHegelConatus;
            let mut sum_d = 0i32;
            for &(dk, dv) in &drives {
                sum_d += dv;
                if dv > max_d {
                    max_d = dv;
                    dom = dk;
                }
            }
            let residual_mean = (sum_d - max_d) / 6;
            let fused = (8_200 * max_d + 3_800 * residual_mean) / 10_000 + derrida_drift;
            let score = if cs_ok { fused } else { fused - 120_000 };

            if score > best_score {
                best_score = score;
                best_idx = k;
                best_driver = dom;
                best_valid = cs_ok;
            }
        }

        let conjunctive_joy_bps = ((best_score * 22) / 100).clamp(500, 5_500) as i16;
        SongDesiringDecision {
            chosen: SongAssemblageKind::from_u8(best_idx as u8),
            driver: best_driver,
            winning_score_bps: best_score,
            vetoed_count,
            conjunctive_joy_bps,
            commonsense_valid: best_valid,
        }
    }

    /// Executes one full closed-loop Northern Song resident-day: evaluates the grounded
    /// Desiring-Function, discharges Leibniz apperception, decays Derrida traces, rotates
    /// Lacanian `objet petit a`, updates Bergson's `MemoryCone`, applies Spinozan allostatic
    /// `Conatus` drag, and steps circadian sleep/immunity/burnout/copper ledger!
    pub fn step_autonomous_day(
        &mut self,
        day: u16,
        ctx: &SongWorldContext,
    ) -> SongDesiringDecision {
        let pctx = PreparedSongDayContext::prepare(*ctx);
        self.step_autonomous_day_prepared(day, &pctx)
    }

    /// M46 Hot-path resident-day step reusing pre-hoisted `PreparedSongDayContext` (100% bit-exact
    /// with `step_autonomous_day`).
    #[inline]
    pub fn step_autonomous_day_prepared(
        &mut self,
        day: u16,
        pctx: &PreparedSongDayContext,
    ) -> SongDesiringDecision {
        // Daily micro-cue accumulation (street aroma, bell toll, silk lantern gleam, river breeze)
        let cue = (splitmix64_next(&mut self.rng_state) % SONG_ASSEMBLAGE_COUNT as u64) as u8;
        let micro_int = 1_100 + (rand_bps(&mut self.rng_state) % 2_600);
        let micro_val = (rand_bps(&mut self.rng_state) as i32 - 3_500) / 3;
        self.absorb_micro_perception(cue, micro_int, micro_val as i16);

        // Occasional realistic life setback / guild friction triggering Nietzschean bifurcation
        if rand_bps(&mut self.rng_state) < 550 {
            self.defeat_shock_bps = self.defeat_shock_bps.saturating_add(4_200).min(9_600);
            self.id_frustration_bps = self.id_frustration_bps.saturating_add(1_800).min(9_500);
            self.had_crisis = true;
        }
        // Workplace/civic panoptic discipline drift on busy weekdays
        if day % 7 < 5 {
            self.panoptic_fatigue_bps = self
                .panoptic_fatigue_bps
                .saturating_add(750 + (self.burnout_bps / 12))
                .min(9_600);
        }

        let decision = self.evaluate_desiring_prepared(pctx);
        let k = decision.chosen.index();
        let spec = SONG_ASSEMBLAGE_SPECS[k];

        if decision.vetoed_count > 0 {
            self.veto_redirects = self.veto_redirects.saturating_add(1);
        }
        // Track A->B->A ping-pong oscillation
        if k as u8 == self.prev_kind && k as u8 != self.last_kind {
            self.ping_pong_events = self.ping_pong_events.saturating_add(1);
        }
        self.prev_kind = self.last_kind;
        self.last_kind = k as u8;

        // 1. Exponential Derrida trace decay (`× 0.80`) + stamp chosen assemblage (`+ 3_400 bps`)
        for tr in &mut self.derrida_trace_bps {
            *tr = ((u32::from(*tr) * 80) / 100) as u16;
        }
        self.derrida_trace_bps[k] = self.derrida_trace_bps[k].saturating_add(3_400).min(10_000);

        // 2. Discharge Leibniz apperception (`× 0.25`) so residents never lock in permanent hyper-salience
        if self.petites_acc_bps >= 7_500 {
            self.petites_acc_bps = ((u32::from(self.petites_acc_bps) * 25) / 100) as u16;
        }

        // 3. Lacanian `objet a` attained bitmask rotation (attaining status trophy immediately shifts horizon!)
        if decision.chosen == SongAssemblageKind::PrestigeTrophyChase {
            self.objet_a_attained_mask |= 1u8 << k;
        } else if day.is_multiple_of(14) {
            self.objet_a_attained_mask &= !(1u8 << SongAssemblageKind::PrestigeTrophyChase.index());
        }

        // 4. Deduplicated 8-slot Bergsonian MemoryCone update
        let sal_u8 = ((i32::from(decision.conjunctive_joy_bps) * 255) / 5_500).clamp(45, 250) as u8;
        self.push_memory_dedup(day, k as u8, decision.driver as u8, sal_u8);

        // 5. Spinozan Allostatic `Conatus` update (expands on above-baseline joyful mastery,
        //    contracts on envy or burnout strain, and relaxes toward personal equilibrium!)
        let joy_delta = (i32::from(spec.spinoza_joy_bps) - 4_200) / 16;
        let strain_drag =
            i32::from(self.burnout_bps) / 45 + i32::from(self.panoptic_fatigue_bps) / 65;
        let allostatic_pull =
            (i32::from(self.equilibrium_conatus_bps) - i32::from(self.conatus_bps)) * 20 / 100;
        self.conatus_bps = (i32::from(self.conatus_bps) + joy_delta - strain_drag + allostatic_pull)
            .clamp(1_400, 9_400) as u16;

        // 6. Concrete physiological, social & Yuanfeng economic consequences
        match decision.chosen {
            SongAssemblageKind::MatterShapingCraft => {
                self.skill_mastery_bps = self.skill_mastery_bps.saturating_add(45).min(10_000);
                self.id_frustration_bps = self.id_frustration_bps.saturating_sub(1_600);
                self.burnout_bps = self.burnout_bps.saturating_add(160).min(9_500);
                self.copper_wen += self.daily_wage_wen / 5; // Artisan surplus output
            }
            SongAssemblageKind::CareOfTheSelfRest => {
                self.care_days = self.care_days.saturating_add(1);
                self.burnout_bps = self.burnout_bps.saturating_sub(1_150);
                self.panoptic_fatigue_bps = self.panoptic_fatigue_bps.saturating_sub(2_400);
                self.sleep_debt_h10 = self.sleep_debt_h10.saturating_sub(12);
                self.immune_bps = self.immune_bps.saturating_add(380).min(9_800);
            }
            SongAssemblageKind::PrestigeTrophyChase => {
                self.panoptic_fatigue_bps =
                    self.panoptic_fatigue_bps.saturating_add(850).min(9_600);
                self.burnout_bps = self.burnout_bps.saturating_add(320).min(9_500);
            }
            SongAssemblageKind::AmorFatiSelfOvercoming => {
                self.amor_fati_days = self.amor_fati_days.saturating_add(1);
                self.defeat_shock_bps = self.defeat_shock_bps.saturating_sub(2_800);
                self.skill_mastery_bps = self.skill_mastery_bps.saturating_add(85).min(10_000);
                self.id_frustration_bps = self.id_frustration_bps.saturating_sub(1_200);
            }
            SongAssemblageKind::RessentimentIntrigue => {
                self.ressentiment_days = self.ressentiment_days.saturating_add(1);
                self.defeat_shock_bps = self.defeat_shock_bps.saturating_sub(1_400);
                self.burnout_bps = self.burnout_bps.saturating_add(420).min(9_500);
                self.mood_bps = (i32::from(self.mood_bps) - 450).clamp(-8_000, 9_000) as i16;
            }
            SongAssemblageKind::GuofengAestheticImmersion => {
                self.guofeng_days = self.guofeng_days.saturating_add(1);
                self.burnout_bps = self.burnout_bps.saturating_sub(620);
                self.mood_bps = (i32::from(self.mood_bps) + 520).clamp(-8_000, 9_000) as i16;
                self.couture_dignity_bps = self.couture_dignity_bps.saturating_add(65).min(9_800);
            }
            SongAssemblageKind::MutualRecognitionFeast => {
                self.burnout_bps = self.burnout_bps.saturating_sub(540);
                self.id_frustration_bps = self.id_frustration_bps.saturating_sub(900);
                self.mood_bps = (i32::from(self.mood_bps) + 640).clamp(-8_000, 9_000) as i16;
            }
        }

        // Daily wage, adjusted living cost, weekly rent & gentle circadian homeostasis
        let adj_cost = pctx.adj_cost_wen[k];
        let weekday_pay = if day % 7 < 5 && self.sick_days == 0 {
            self.daily_wage_wen
        } else {
            0
        };
        let rent_due = if day % 7 == 6 {
            self.weekly_rent_wen
        } else {
            0
        };
        self.copper_wen = (self.copper_wen + weekday_pay - adj_cost - rent_due).max(0);

        if self.sick_days > 0 {
            self.sick_days -= 1;
            self.immune_bps = self.immune_bps.saturating_add(250).min(9_600);
        } else if self.burnout_bps > 7_400 && rand_bps(&mut self.rng_state) < 420 {
            self.sick_days = 2;
        }
        if self.sleep_debt_h10 > 38 {
            self.sleep_debt_h10 = self.sleep_debt_h10.saturating_sub(6);
        } else if day % 7 < 5 {
            self.sleep_debt_h10 = (self.sleep_debt_h10 + 3).min(60);
        } else {
            self.sleep_debt_h10 = self.sleep_debt_h10.saturating_sub(8);
        }
        self.defeat_shock_bps = self.defeat_shock_bps.saturating_sub(350);

        decision
    }

    /// Wave-7 (`L6`): Feeds live `LivingResident` physical/economic reality into the 13-thinker
    /// `CompactSongResident` brain before evaluating a discretionary desiring decision (zero heap,
    /// zero POD size change).
    pub fn sync_from_live_resident(
        &mut self,
        copper_wen: u32,
        stress_bps: u16,
        fatigue_bps: u16,
        health_bps: u16,
        craft_skill_bps: u16,
        apparel_wear_bps: u16,
    ) {
        self.copper_wen = copper_wen.min(i32::MAX as u32) as i32;
        self.burnout_bps =
            ((u32::from(self.burnout_bps) + u32::from(stress_bps)) / 2).clamp(500, 9_500) as u16;
        self.sleep_debt_h10 = (fatigue_bps / 150).min(60);
        self.sick_days = if health_bps < 7_400 { 1 } else { 0 };
        self.skill_mastery_bps = self.skill_mastery_bps.max(craft_skill_bps).min(10_000);
        self.couture_dignity_bps =
            ((u32::from(self.couture_dignity_bps) * 2 + u32::from(apparel_wear_bps)) / 3)
                .clamp(1_200, 9_800) as u16;
    }

    /// Wave-7 (`L6`): Maps a grounded 13-thinker `SongDesiringDecision` onto a concrete live
    /// discretionary `LiveActivityGoal` (`WatchingTheater`, `TeaContestSocial`, `TempleWorship`,
    /// `ApparelPurchase`, `BathingWashing`, or `WorkingCraft`), genuinely steering `LivingResident`!
    pub const fn recommend_discretionary_goal(
        decision: SongDesiringDecision,
        leisure_bps: u16,
        hygiene_bps: u16,
        apparel_wear_bps: u16,
        has_winter_cloak: bool,
        is_cold_weather: bool,
    ) -> crate::life_sim::LiveActivityGoal {
        use crate::life_sim::LiveActivityGoal;
        if (is_cold_weather && !has_winter_cloak) || apparel_wear_bps < 5_400 {
            return LiveActivityGoal::ApparelPurchase;
        }
        match decision.chosen {
            SongAssemblageKind::GuofengAestheticImmersion => {
                if apparel_wear_bps < 6_800 {
                    LiveActivityGoal::ApparelPurchase
                } else {
                    LiveActivityGoal::WatchingTheater
                }
            }
            SongAssemblageKind::CareOfTheSelfRest => {
                if hygiene_bps < 6_200 {
                    LiveActivityGoal::BathingWashing
                } else if leisure_bps >= 5_800 {
                    LiveActivityGoal::TempleWorship
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            SongAssemblageKind::MutualRecognitionFeast => {
                if leisure_bps >= 6_200 {
                    LiveActivityGoal::WatchingTheater
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            SongAssemblageKind::AmorFatiSelfOvercoming => LiveActivityGoal::TempleWorship,
            SongAssemblageKind::PrestigeTrophyChase => {
                if apparel_wear_bps < 7_200 {
                    LiveActivityGoal::ApparelPurchase
                } else {
                    LiveActivityGoal::WatchingTheater
                }
            }
            SongAssemblageKind::MatterShapingCraft => LiveActivityGoal::WorkingCraft,
            SongAssemblageKind::RessentimentIntrigue => LiveActivityGoal::TeaContestSocial,
        }
    }

    /// Wave-9 (`VAR-2`): Weather-, shichen-, and personality-aware 13-thinker discretionary steering
    /// across all 40 `LiveActivityGoal`s (adding `PlayingGoChess`, `CalligraphyPainting`,
    /// `PlayingMusic`, `BrowsingNightMarket`, `SummerCoolDrink`, `WinterHearthWarm`, and seasonal
    /// `SummerGauze`/`WinterCloaks` apparel purchases!).
    #[allow(clippy::too_many_arguments)]
    pub const fn recommend_discretionary_goal_contextual(
        decision: SongDesiringDecision,
        leisure_bps: u16,
        hygiene_bps: u16,
        apparel_wear_bps: u16,
        has_winter_cloak: bool,
        has_summer_gauze: bool,
        weather: crate::life_sim::AmbientWeather,
        shichen: u8,
        resident_id: u8,
    ) -> crate::life_sim::LiveActivityGoal {
        use crate::life_sim::{AmbientWeather, LiveActivityGoal};
        if (matches!(weather, AmbientWeather::CrispColdWind) && !has_winter_cloak)
            || (matches!(weather, AmbientWeather::SummerHeat) && !has_summer_gauze)
            || apparel_wear_bps < 5_400
        {
            return LiveActivityGoal::ApparelPurchase;
        }
        if matches!(weather, AmbientWeather::SummerHeat)
            && leisure_bps >= 4_600
            && resident_id.is_multiple_of(3)
        {
            return LiveActivityGoal::SummerCoolDrink;
        }
        if matches!(weather, AmbientWeather::CrispColdWind)
            && leisure_bps >= 4_600
            && resident_id.is_multiple_of(3)
        {
            return LiveActivityGoal::WinterHearthWarm;
        }
        if shichen >= 7
            && matches!(
                decision.chosen,
                SongAssemblageKind::MutualRecognitionFeast
                    | SongAssemblageKind::PrestigeTrophyChase
            )
            && resident_id % 3 == 1
        {
            return LiveActivityGoal::BrowsingNightMarket;
        }
        match decision.chosen {
            SongAssemblageKind::GuofengAestheticImmersion => {
                if apparel_wear_bps < 6_800 {
                    LiveActivityGoal::ApparelPurchase
                } else {
                    match resident_id % 3 {
                        0 => LiveActivityGoal::CalligraphyPainting,
                        1 => LiveActivityGoal::PlayingMusic,
                        _ => LiveActivityGoal::WatchingTheater,
                    }
                }
            }
            SongAssemblageKind::CareOfTheSelfRest => {
                if hygiene_bps < 6_200 {
                    LiveActivityGoal::BathingWashing
                } else if leisure_bps >= 5_800 {
                    LiveActivityGoal::TempleWorship
                } else if resident_id.is_multiple_of(2) {
                    LiveActivityGoal::PlayingGoChess
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
            SongAssemblageKind::MutualRecognitionFeast => match resident_id % 3 {
                0 => LiveActivityGoal::PlayingGoChess,
                1 => LiveActivityGoal::WatchingTheater,
                _ => LiveActivityGoal::TeaContestSocial,
            },
            SongAssemblageKind::AmorFatiSelfOvercoming => {
                if resident_id.is_multiple_of(2) {
                    LiveActivityGoal::TempleWorship
                } else {
                    LiveActivityGoal::CalligraphyPainting
                }
            }
            SongAssemblageKind::PrestigeTrophyChase => {
                if apparel_wear_bps < 7_200 {
                    LiveActivityGoal::ApparelPurchase
                } else if resident_id.is_multiple_of(2) {
                    LiveActivityGoal::PlayingMusic
                } else {
                    LiveActivityGoal::WatchingTheater
                }
            }
            SongAssemblageKind::MatterShapingCraft => LiveActivityGoal::WorkingCraft,
            SongAssemblageKind::RessentimentIntrigue => {
                if resident_id.is_multiple_of(2) {
                    LiveActivityGoal::PlayingGoChess
                } else {
                    LiveActivityGoal::TeaContestSocial
                }
            }
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.id)
            .i32(self.copper_wen)
            .u32(u32::from(self.conatus_bps))
            .u32(u32::from(self.burnout_bps))
            .u32(u32::from(self.skill_mastery_bps))
            .u8(self.last_kind)
            .u8(self.objet_a_attained_mask)
            .u8(self.mem_count);
    }
}

/// Summary audit produced by `run_coupled_song_cohort` (M45 closed-loop cohort examination).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoupledSongCohortReport {
    pub resident_count: usize,
    pub days_simulated: u16,
    pub total_resident_days: u64,
    pub pod_bytes: usize,
    pub mean_conatus_bps: u16,
    pub mean_burnout_bps: u16,
    pub mean_sleep_debt_h10: u16,
    /// Shannon entropy of chosen assemblages scaled by `1000` (`2_200 = 2.200 bits`).
    pub shannon_entropy_x1000: u32,
    pub active_assemblages: u8,
    pub active_drivers: u8,
    pub ping_pong_bps: u16,
    pub apperception_lock_bps: u16,
    pub veto_redirect_bps: u16,
    pub commonsense_violations: u64,
    pub burnout_healed_residents: usize,
    pub amor_fati_sages: usize,
    pub ressentiment_rivals: usize,
    pub foucault_balancers: usize,
    pub guofeng_aesthetes: usize,
    pub assemblage_counts: [u64; SONG_ASSEMBLAGE_COUNT],
    pub state_hash: StateHash,
}

/// Runs a full closed-loop coupled Northern Song autonomous cohort simulation with optional
/// Grand Canal / Maritime price shock (`shock_days = Some((start_day, end_day))`).
pub fn run_coupled_song_cohort(
    resident_count: usize,
    days: u16,
    seed: u64,
    shock_days: Option<(u16, u16)>,
) -> CoupledSongCohortReport {
    let mut rng = RngService::new(seed);
    let base_seed = rng.stream(RngStreamId::AgentVariation).next_u64();
    let mut agents: Vec<CompactSongResident> = (0..resident_count as u32)
        .map(|id| CompactSongResident::from_seed(id, base_seed))
        .collect();
    let initial_burnout: Vec<u16> = agents.iter().map(|a| a.burnout_bps).collect();

    let mut assemblage_counts = [0u64; SONG_ASSEMBLAGE_COUNT];
    let mut driver_counts = [0u64; PsychicDriverKind::COUNT];
    let mut violations = 0u64;
    let mut apperception_locked = 0u64;

    for day in 0..days {
        let shock_active = shock_days.is_some_and(|(s, e)| day >= s && day <= e);
        // Seasonal Northern Song temperature cycle (tenths of °C: winter +2.0°C -> summer +28.5°C)
        let season_step = (i32::from(day % 365) - 182).abs();
        let temp_c_tenths = (285 - (season_step * 265) / 182) as i16;
        let ctx = SongWorldContext {
            food_price_index_bps: if shock_active { 14_500 } else { 10_000 },
            temp_c_tenths,
            shichen: 9,
            venue_open: true,
            has_winter_cloak: true,
        };
        for a in &mut agents {
            let dec = a.step_autonomous_day(day, &ctx);
            assemblage_counts[dec.chosen.index()] += 1;
            driver_counts[dec.driver as usize] += 1;
            if !dec.commonsense_valid {
                violations += 1;
            }
            if a.petites_acc_bps >= 7_500 {
                apperception_locked += 1;
            }
        }
    }

    let total_rd = (resident_count as u64) * u64::from(days.max(1));
    let mut sum_conatus = 0u64;
    let mut sum_burnout = 0u64;
    let mut sum_sleep = 0u64;
    let mut sum_pp = 0u64;
    let mut sum_veto = 0u64;
    let mut healed = 0usize;
    let mut amor_sages = 0usize;
    let mut ress_rivals = 0usize;
    let mut foucault_bal = 0usize;
    let mut guofeng_aest = 0usize;
    let mut hasher = StateHash::builder();

    for (i, a) in agents.iter().enumerate() {
        sum_conatus += u64::from(a.conatus_bps);
        sum_burnout += u64::from(a.burnout_bps);
        sum_sleep += u64::from(a.sleep_debt_h10);
        sum_pp += u64::from(a.ping_pong_events);
        sum_veto += u64::from(a.veto_redirects);
        if a.burnout_bps < initial_burnout[i] && a.care_days >= 3 {
            healed += 1;
        }
        if a.amor_fati_days >= 4 && a.skill_mastery_bps >= 5_500 {
            amor_sages += 1;
        }
        if a.ressentiment_days >= 3 && a.ressentiment_days > a.amor_fati_days {
            ress_rivals += 1;
        }
        if a.care_days >= (days / 10).max(2) && a.burnout_bps < 4_500 {
            foucault_bal += 1;
        }
        if a.guofeng_days >= (days / 8).max(2) && a.couture_dignity_bps >= 5_500 {
            guofeng_aest += 1;
        }
        a.hash_into(&mut hasher);
    }

    // Telemetry-only Shannon entropy (outside sim state transitions!)
    let mut entropy = 0.0_f64;
    for &c in &assemblage_counts {
        if c > 0 {
            let p = c as f64 / total_rd.max(1) as f64;
            entropy -= p * p.log2();
        }
    }

    let n_u64 = (resident_count as u64).max(1);
    CoupledSongCohortReport {
        resident_count,
        days_simulated: days,
        total_resident_days: total_rd,
        pod_bytes: std::mem::size_of::<CompactSongResident>(),
        mean_conatus_bps: (sum_conatus / n_u64) as u16,
        mean_burnout_bps: (sum_burnout / n_u64) as u16,
        mean_sleep_debt_h10: (sum_sleep / n_u64) as u16,
        shannon_entropy_x1000: (entropy * 1_000.0).round() as u32,
        active_assemblages: assemblage_counts.iter().filter(|&&c| c > 0).count() as u8,
        active_drivers: driver_counts.iter().filter(|&&c| c > 0).count() as u8,
        ping_pong_bps: ((sum_pp * 10_000) / total_rd.max(1)).min(10_000) as u16,
        apperception_lock_bps: ((apperception_locked * 10_000) / total_rd.max(1)).min(10_000)
            as u16,
        veto_redirect_bps: ((sum_veto * 10_000) / total_rd.max(1)).min(10_000) as u16,
        commonsense_violations: violations,
        burnout_healed_residents: healed,
        amor_fati_sages: amor_sages,
        ressentiment_rivals: ress_rivals,
        foucault_balancers: foucault_bal,
        guofeng_aesthetes: guofeng_aest,
        assemblage_counts,
        state_hash: hasher.finish(),
    }
}

/// M46 Zero-dependency deterministic parallel coupled Northern Song cohort executor using
/// `std::thread::scope` + pre-hoisted `PreparedSongDayContext` arrays.
///
/// Guarantees **100% bit-exact parity** (`StateHash` + every telemetry counter) with single-threaded
/// `run_coupled_song_cohort` by partitioning residents into deterministic contiguous chunks and
/// reducing & hashing strictly in ascending `0..resident_count` index order.
pub fn run_coupled_song_cohort_parallel(
    resident_count: usize,
    days: u16,
    seed: u64,
    shock_days: Option<(u16, u16)>,
    requested_threads: usize,
) -> CoupledSongCohortReport {
    let mut rng = RngService::new(seed);
    let base_seed = rng.stream(RngStreamId::AgentVariation).next_u64();
    let mut agents: Vec<CompactSongResident> = (0..resident_count as u32)
        .map(|id| CompactSongResident::from_seed(id, base_seed))
        .collect();
    let initial_burnout: Vec<u16> = agents.iter().map(|a| a.burnout_bps).collect();

    // Pre-hoist all per-day PreparedSongDayContext values once before fanning out across cores.
    let day_ctxs: Vec<PreparedSongDayContext> = (0..days)
        .map(|day| {
            let shock_active = shock_days.is_some_and(|(s, e)| day >= s && day <= e);
            let season_step = (i32::from(day % 365) - 182).abs();
            let temp_c_tenths = (285 - (season_step * 265) / 182) as i16;
            PreparedSongDayContext::prepare(SongWorldContext {
                food_price_index_bps: if shock_active { 14_500 } else { 10_000 },
                temp_c_tenths,
                shichen: 9,
                venue_open: true,
                has_winter_cloak: true,
            })
        })
        .collect();

    let threads = requested_threads.max(1).min(resident_count.max(1)).min(32);
    let chunk_size = resident_count.div_ceil(threads).max(1);

    let mut assemblage_counts = [0u64; SONG_ASSEMBLAGE_COUNT];
    let mut driver_counts = [0u64; PsychicDriverKind::COUNT];
    let mut violations = 0u64;
    let mut apperception_locked = 0u64;

    if threads <= 1 {
        for a in &mut agents {
            for (day_i, pctx) in day_ctxs.iter().enumerate() {
                let dec = a.step_autonomous_day_prepared(day_i as u16, pctx);
                assemblage_counts[dec.chosen.index()] += 1;
                driver_counts[dec.driver as usize] += 1;
                if !dec.commonsense_valid {
                    violations += 1;
                }
                if a.petites_acc_bps >= 7_500 {
                    apperception_locked += 1;
                }
            }
        }
    } else {
        let partials: Vec<(
            [u64; SONG_ASSEMBLAGE_COUNT],
            [u64; PsychicDriverKind::COUNT],
            u64,
            u64,
        )> = std::thread::scope(|s| {
            let mut handles = Vec::with_capacity(threads);
            for chunk in agents.chunks_mut(chunk_size) {
                let ct = &day_ctxs;
                handles.push(s.spawn(move || {
                    let mut ac = [0u64; SONG_ASSEMBLAGE_COUNT];
                    let mut dc = [0u64; PsychicDriverKind::COUNT];
                    let mut v = 0u64;
                    let mut al = 0u64;
                    for a in chunk {
                        for (day_i, pctx) in ct.iter().enumerate() {
                            let dec = a.step_autonomous_day_prepared(day_i as u16, pctx);
                            ac[dec.chosen.index()] += 1;
                            dc[dec.driver as usize] += 1;
                            if !dec.commonsense_valid {
                                v += 1;
                            }
                            if a.petites_acc_bps >= 7_500 {
                                al += 1;
                            }
                        }
                    }
                    (ac, dc, v, al)
                }));
            }
            handles
                .into_iter()
                .map(|h| h.join().expect("coupled cohort worker thread panicked"))
                .collect()
        });
        for (ac, dc, v, al) in partials {
            for i in 0..SONG_ASSEMBLAGE_COUNT {
                assemblage_counts[i] += ac[i];
            }
            for i in 0..PsychicDriverKind::COUNT {
                driver_counts[i] += dc[i];
            }
            violations += v;
            apperception_locked += al;
        }
    }

    let total_rd = (resident_count as u64) * u64::from(days.max(1));
    let mut sum_conatus = 0u64;
    let mut sum_burnout = 0u64;
    let mut sum_sleep = 0u64;
    let mut sum_pp = 0u64;
    let mut sum_veto = 0u64;
    let mut healed = 0usize;
    let mut amor_sages = 0usize;
    let mut ress_rivals = 0usize;
    let mut foucault_bal = 0usize;
    let mut guofeng_aest = 0usize;
    let mut hasher = StateHash::builder();

    for (i, a) in agents.iter().enumerate() {
        sum_conatus += u64::from(a.conatus_bps);
        sum_burnout += u64::from(a.burnout_bps);
        sum_sleep += u64::from(a.sleep_debt_h10);
        sum_pp += u64::from(a.ping_pong_events);
        sum_veto += u64::from(a.veto_redirects);
        if a.burnout_bps < initial_burnout[i] && a.care_days >= 3 {
            healed += 1;
        }
        if a.amor_fati_days >= 4 && a.skill_mastery_bps >= 5_500 {
            amor_sages += 1;
        }
        if a.ressentiment_days >= 3 && a.ressentiment_days > a.amor_fati_days {
            ress_rivals += 1;
        }
        if a.care_days >= (days / 10).max(2) && a.burnout_bps < 4_500 {
            foucault_bal += 1;
        }
        if a.guofeng_days >= (days / 8).max(2) && a.couture_dignity_bps >= 5_500 {
            guofeng_aest += 1;
        }
        a.hash_into(&mut hasher);
    }

    let mut entropy = 0.0_f64;
    for &c in &assemblage_counts {
        if c > 0 {
            let p = c as f64 / total_rd.max(1) as f64;
            entropy -= p * p.log2();
        }
    }

    let n_u64 = (resident_count as u64).max(1);
    CoupledSongCohortReport {
        resident_count,
        days_simulated: days,
        total_resident_days: total_rd,
        pod_bytes: std::mem::size_of::<CompactSongResident>(),
        mean_conatus_bps: (sum_conatus / n_u64) as u16,
        mean_burnout_bps: (sum_burnout / n_u64) as u16,
        mean_sleep_debt_h10: (sum_sleep / n_u64) as u16,
        shannon_entropy_x1000: (entropy * 1_000.0).round() as u32,
        active_assemblages: assemblage_counts.iter().filter(|&&c| c > 0).count() as u8,
        active_drivers: driver_counts.iter().filter(|&&c| c > 0).count() as u8,
        ping_pong_bps: ((sum_pp * 10_000) / total_rd.max(1)).min(10_000) as u16,
        apperception_lock_bps: ((apperception_locked * 10_000) / total_rd.max(1)).min(10_000)
            as u16,
        veto_redirect_bps: ((sum_veto * 10_000) / total_rd.max(1)).min(10_000) as u16,
        commonsense_violations: violations,
        burnout_healed_residents: healed,
        amor_fati_sages: amor_sages,
        ressentiment_rivals: ress_rivals,
        foucault_balancers: foucault_bal,
        guofeng_aesthetes: guofeng_aest,
        assemblage_counts,
        state_hash: hasher.finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_song_resident_is_zero_heap_pod_under_256_bytes() {
        let sz = std::mem::size_of::<CompactSongResident>();
        assert!(
            sz <= 256,
            "CompactSongResident must stay <= 256 B POD for 20M empire scale, got {sz} B"
        );
    }

    #[test]
    fn lacan_objet_a_shifts_horizon_away_from_attained_prestige_trophy() {
        let mut r = CompactSongResident::from_seed(7, 42);
        r.copper_wen = 5_000;
        r.big_other_bps = 9_400;
        r.objet_a_restless_bps = 9_000;
        r.panoptic_fatigue_bps = 800;
        r.id_frustration_bps = 1_200;
        r.defeat_shock_bps = 0;
        r.sensory_erotics_bps = 2_000;
        r.guofeng_camp_bps = 1_500;
        r.recognition_hunger_bps = 2_000;
        r.gaudy_excess_bps = 0;

        let ctx = SongWorldContext::default();
        let before = r.evaluate_desiring_grounded(&ctx);
        assert_eq!(before.chosen, SongAssemblageKind::PrestigeTrophyChase);

        // Once the coveted trophy is attained, Lacanian `objet petit a` immediately shifts horizon!
        r.objet_a_attained_mask |= 1u8 << SongAssemblageKind::PrestigeTrophyChase.index();
        let after = r.evaluate_desiring_grounded(&ctx);
        assert_ne!(
            after.chosen,
            SongAssemblageKind::PrestigeTrophyChase,
            "attained trophy must displace objet a toward a fresh creative horizon"
        );
    }

    #[test]
    fn freud_sublimation_and_foucault_care_diverge_cleanly() {
        let ctx = SongWorldContext::default();

        let mut artisan = CompactSongResident::from_seed(11, 99);
        artisan.id_frustration_bps = 9_200;
        artisan.sublimation_bps = 9_400;
        artisan.panoptic_fatigue_bps = 1_200;
        artisan.guofeng_camp_bps = 1_400;
        artisan.defeat_shock_bps = 0;
        let dec_art = artisan.evaluate_desiring_grounded(&ctx);
        assert_eq!(dec_art.chosen, SongAssemblageKind::MatterShapingCraft);
        assert_eq!(dec_art.driver, PsychicDriverKind::FreudSublimation);

        let mut surveilled = CompactSongResident::from_seed(12, 99);
        surveilled.panoptic_fatigue_bps = 9_400;
        surveilled.care_of_self_bps = 9_200;
        surveilled.id_frustration_bps = 1_500;
        surveilled.defeat_shock_bps = 0;
        surveilled.burnout_bps = 7_000;
        let dec_care = surveilled.evaluate_desiring_grounded(&ctx);
        assert_eq!(dec_care.chosen, SongAssemblageKind::CareOfTheSelfRest);
        assert_eq!(dec_care.driver, PsychicDriverKind::FoucaultCareOfSelf);
    }

    #[test]
    fn nietzsche_amor_fati_vs_ressentiment_bifurcates_under_identical_defeat() {
        let ctx = SongWorldContext::default();

        let mut sage = CompactSongResident::from_seed(21, 777);
        sage.defeat_shock_bps = 9_200;
        sage.amor_fati_bps = 9_500;
        sage.ressentiment_bps = 1_000;
        sage.panoptic_fatigue_bps = 1_200;
        sage.id_frustration_bps = 2_000;
        let dec_sage = sage.evaluate_desiring_grounded(&ctx);
        assert_eq!(dec_sage.chosen, SongAssemblageKind::AmorFatiSelfOvercoming);

        let mut rival = CompactSongResident::from_seed(22, 777);
        rival.defeat_shock_bps = 9_200;
        rival.amor_fati_bps = 900;
        rival.ressentiment_bps = 9_500;
        rival.conatus_bps = 2_800;
        rival.panoptic_fatigue_bps = 1_200;
        rival.id_frustration_bps = 1_500;
        let dec_rival = rival.evaluate_desiring_grounded(&ctx);
        assert_eq!(dec_rival.chosen, SongAssemblageKind::RessentimentIntrigue);
    }

    #[test]
    fn commonsense_grounding_vetoes_unaffordable_sick_and_freezing_actions() {
        let mut poor_sick = CompactSongResident::from_seed(33, 55);
        poor_sick.copper_wen = 120;
        poor_sick.sick_days = 2;
        poor_sick.big_other_bps = 9_500;
        poor_sick.guofeng_camp_bps = 9_400;
        poor_sick.sensory_erotics_bps = 9_200;
        poor_sick.petites_acc_bps = 9_000;
        let frost_ctx = SongWorldContext {
            food_price_index_bps: 14_500,
            temp_c_tenths: -35,
            shichen: 9,
            venue_open: true,
            has_winter_cloak: false,
        };
        let dec = poor_sick.evaluate_desiring_grounded(&frost_ctx);
        assert!(dec.commonsense_valid);
        assert!(dec.vetoed_count >= 3);
        assert!(
            matches!(
                dec.chosen,
                SongAssemblageKind::CareOfTheSelfRest
                    | SongAssemblageKind::MatterShapingCraft
                    | SongAssemblageKind::MutualRecognitionFeast
            ),
            "sick & freezing resident must never choose exposed outdoor or unaffordable luxury, got {:?}",
            dec.chosen
        );
    }

    #[test]
    fn coupled_song_2000_residents_365_days_zero_violations_high_entropy_and_deterministic() {
        let r1 = run_coupled_song_cohort(2_000, 365, 42, Some((120, 160)));
        let r2 = run_coupled_song_cohort(2_000, 365, 42, Some((120, 160)));
        assert_eq!(
            r1, r2,
            "coupled Song cohort must be 100% bit-exact deterministic"
        );
        assert_eq!(r1.commonsense_violations, 0);
        assert!(r1.pod_bytes <= 256);
        assert_eq!(
            r1.active_assemblages, 7,
            "all 7 assemblages must stay active (zero extinctions)"
        );
        assert!(
            r1.active_drivers >= 5,
            "at least 5 philosophical drivers must be active, got {}",
            r1.active_drivers
        );
        assert!(
            r1.shannon_entropy_x1000 >= 1_950,
            "expected healthy multi-drive entropy >= 1.950 bits, got {}",
            r1.shannon_entropy_x1000
        );
        assert_eq!(
            r1.apperception_lock_bps, 0,
            "Leibniz apperception must discharge cleanly"
        );
        assert!(
            r1.ping_pong_bps < 1_600,
            "Derrida trace must hold ping-pong < 16%, got {} bps",
            r1.ping_pong_bps
        );
        assert!(
            r1.mean_conatus_bps >= 4_500 && r1.mean_conatus_bps <= 8_400,
            "Allostatic Conatus must stay organically stratified, got {} bps",
            r1.mean_conatus_bps
        );
        assert!(r1.burnout_healed_residents >= 200);
        assert!(r1.amor_fati_sages >= 20);
        assert!(r1.foucault_balancers >= 100);
        assert!(r1.guofeng_aesthetes >= 40);
    }

    #[test]
    fn parallel_coupled_cohort_matches_scalar_bit_exact() {
        let scalar = run_coupled_song_cohort(512, 120, 77, Some((40, 65)));
        let par_4 = run_coupled_song_cohort_parallel(512, 120, 77, Some((40, 65)), 4);
        let par_16 = run_coupled_song_cohort_parallel(512, 120, 77, Some((40, 65)), 16);
        assert_eq!(scalar, par_4, "4-thread cohort must match scalar bit-exact");
        assert_eq!(
            scalar, par_16,
            "16-thread cohort must match scalar bit-exact"
        );
    }

    #[test]
    fn guofeng_couture_dignity_uplifts_joy_and_penalizes_gaudy_excess() {
        let ctx = SongWorldContext::default();
        let mut dignified = CompactSongResident::from_seed(88, 123);
        dignified.copper_wen = 6_000;
        dignified.guofeng_camp_bps = 9_200;
        dignified.sensory_erotics_bps = 8_800;
        dignified.couture_dignity_bps = 9_400;
        dignified.gaudy_excess_bps = 0;
        dignified.panoptic_fatigue_bps = 1_200;
        dignified.id_frustration_bps = 1_500;
        dignified.defeat_shock_bps = 0;
        let dec_dig = dignified.evaluate_desiring_grounded(&ctx);
        assert_eq!(
            dec_dig.chosen,
            SongAssemblageKind::GuofengAestheticImmersion
        );

        let mut gaudy = dignified;
        gaudy.couture_dignity_bps = 1_200;
        gaudy.gaudy_excess_bps = 9_400;
        let dec_gaudy = gaudy.evaluate_desiring_grounded(&ctx);
        assert_ne!(
            dec_gaudy.chosen,
            SongAssemblageKind::GuofengAestheticImmersion,
            "gaudy excess must break tasteful Guofeng aesthetic immersion"
        );
        assert!(
            dec_dig.winning_score_bps > dec_gaudy.winning_score_bps + 800,
            "dignified Song Guofeng couture ({}) must decisively outperform gaudy excess ({})",
            dec_dig.winning_score_bps,
            dec_gaudy.winning_score_bps
        );
    }
}
