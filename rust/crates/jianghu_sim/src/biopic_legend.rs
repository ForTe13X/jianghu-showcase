//! M41 Deterministic Culinary Master Biopic Narrative & Bergson × Spinoza Atomic Engine.
//!
//! Zero floats in simulation rules, zero extra bytes on the 100K `AgentStore` SoA arrays,
//! 100% deterministic integer state hashed directly into `SimWorld::state_hash()`.

use jianghu_core::{
    ANECDOTE_TRICKS, BiopicActId, CulinaryEpiphanyDish, ExtremeFrontier, HIGH_SECURITY_VAULTS,
    INSTRUMENTAL_AXIS_COUNT, InstrumentalAxis, LEGENDARY_COOKERS, MemoryImprint, POWER_WEB_CAST,
    POWER_WEB_CAST_COUNT, PowerWebRole, RARE_ATOMIC_INGREDIENTS, RARE_INGREDIENT_COUNT, RngService,
    RngStreamId, SpinozaAffect, compute_epiphany_hash, hash::StateHasher,
};

const MAX_MEMORY_CONE_LAYERS: usize = 64;
const MAX_EPIPHANY_ARCHIVE: usize = 32;

/// Live Spinoza-Mode node inside the 10-character Culinary Power Web.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerWebLiveNode {
    pub role: PowerWebRole,
    pub affinity: i16,
    pub envy_bps: u16,
    pub conatus_bps: u16,
    pub active_affect: SpinozaAffect,
}

/// Complete deterministic runtime state for `《味圣行纪 · 庖丁化境》`.
#[derive(Clone, Debug)]
pub struct CulinaryBiopicState {
    pub current_act: BiopicActId,
    pub divine_guidance_bps: u16,
    pub instrumental_mastery: [u16; INSTRUMENTAL_AXIS_COUNT],
    pub frontiers_conquered_mask: u8,
    pub rare_ingredients_bag: [u8; RARE_INGREDIENT_COUNT],
    pub tricks_learned_mask: u8,
    pub vaults_raided_mask: u8,
    pub cookers_owned_mask: u8,
    pub married_to_spouse: bool,
    pub decadent_banquet_won: bool,
    pub reputation_fame: u32,
    pub rival_envy_pressure: u16,
    pub conatus_power_bps: u16,
    pub dominant_affect: SpinozaAffect,
    pub power_web: [PowerWebLiveNode; POWER_WEB_CAST_COUNT],
    pub duree_depth_bps: u32,
    pub memory_cone: Vec<MemoryImprint>,
    pub memory_cone_hash: u64,
    pub epiphanies: Vec<CulinaryEpiphanyDish>,
    pub last_chronicle_zh: String,
    pub last_chronicle_en: String,
}

impl Default for CulinaryBiopicState {
    fn default() -> Self {
        Self::new()
    }
}

impl CulinaryBiopicState {
    #[must_use]
    pub fn new() -> Self {
        let mut power_web = [PowerWebLiveNode {
            role: PowerWebRole::VillageMentor,
            affinity: 0,
            envy_bps: 0,
            conatus_bps: 5_000,
            active_affect: SpinozaAffect::Laetitia,
        }; POWER_WEB_CAST_COUNT];
        for (i, spec) in POWER_WEB_CAST.iter().enumerate() {
            power_web[i] = PowerWebLiveNode {
                role: spec.role,
                affinity: spec.init_affinity,
                envy_bps: spec.init_envy * 10,
                conatus_bps: 5_200,
                active_affect: spec.init_affect,
            };
        }

        let mut st = Self {
            current_act: BiopicActId::VillageHearthAwakening,
            divine_guidance_bps: 2_400,
            instrumental_mastery: [140, 110, 120, 130, 160, 150, 175, 190, 95, 80],
            frontiers_conquered_mask: 0,
            rare_ingredients_bag: [0; RARE_INGREDIENT_COUNT],
            tricks_learned_mask: 0,
            vaults_raided_mask: 0,
            cookers_owned_mask: 0,
            married_to_spouse: false,
            decadent_banquet_won: false,
            reputation_fame: 120,
            rival_envy_pressure: 1_200,
            conatus_power_bps: 4_800,
            dominant_affect: SpinozaAffect::Cupiditas,
            power_web,
            duree_depth_bps: 420,
            memory_cone: Vec::with_capacity(24),
            memory_cone_hash: 0x517C_C1B7_2722_0A95,
            epiphanies: Vec::with_capacity(12),
            last_chronicle_zh: "生于杏花灶村，柴火微明中天启味觉初醒，立誓挣脱庸俗尘网，踏遍山海极境求索至味。".to_owned(),
            last_chronicle_en: "Born in Apricot-Hearth Village; divine palate awakens over humble embers, vowing to break worldly chains in pursuit of cosmic flavor.".to_owned(),
        };
        st.push_memory(
            1,
            3,
            BiopicActId::VillageHearthAwakening,
            SpinozaAffect::Cupiditas,
            380,
            0xA91C_0001,
            "杏花灶村初沸：一勺山泉野葱汤，照见万味天启。",
            "First village simmer: wild scallion broth reveals divine sensory awakening.",
        );
        st
    }

    #[must_use]
    pub fn frontiers_conquered_count(&self) -> u32 {
        self.frontiers_conquered_mask.count_ones()
    }

    #[must_use]
    pub fn vaults_raided_count(&self) -> u32 {
        self.vaults_raided_mask.count_ones()
    }

    #[must_use]
    pub fn cookers_owned_count(&self) -> u32 {
        self.cookers_owned_mask.count_ones()
    }

    #[must_use]
    pub fn tricks_learned_count(&self) -> u32 {
        self.tricks_learned_mask.count_ones()
    }

    #[must_use]
    pub fn total_rare_ingredients(&self) -> u32 {
        self.rare_ingredients_bag
            .iter()
            .map(|&c| u32::from(c))
            .sum()
    }

    #[must_use]
    pub fn avg_instrumental_mastery(&self) -> u16 {
        let sum: u32 = self
            .instrumental_mastery
            .iter()
            .map(|&v| u32::from(v))
            .sum();
        (sum / INSTRUMENTAL_AXIS_COUNT as u32) as u16
    }

    #[allow(clippy::too_many_arguments)]
    fn push_memory(
        &mut self,
        day: u32,
        shichen: u8,
        act: BiopicActId,
        affect: SpinozaAffect,
        duree_weight: u16,
        matter_sig: u32,
        zh: impl Into<String>,
        en: impl Into<String>,
    ) {
        let summary_zh = zh.into();
        let summary_en = en.into();
        // Mix new layer into the inverted Bergson Memory Cone hash (irreversible Durée!).
        let mut h = self.memory_cone_hash ^ u64::from(matter_sig);
        for w in [
            u64::from(day),
            u64::from(shichen),
            u64::from(act as u8),
            u64::from(affect as u8),
            u64::from(duree_weight),
        ] {
            h ^= w;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        self.memory_cone_hash = h;
        self.duree_depth_bps = self.duree_depth_bps.saturating_add(u32::from(duree_weight));

        if self.memory_cone.len() >= MAX_MEMORY_CONE_LAYERS {
            self.memory_cone.remove(0);
        }
        self.memory_cone.push(MemoryImprint {
            day,
            shichen,
            act,
            affect,
            duree_weight,
            matter_sig,
            summary_zh: summary_zh.clone(),
            summary_en: summary_en.clone(),
        });
        self.last_chronicle_zh = summary_zh;
        self.last_chronicle_en = summary_en;
    }

    fn propagate_spinoza_affects(&mut self, ally_delta: i16, envy_delta: i16) {
        let mut total_envy: u32 = 0;
        let mut rival_cnt: u32 = 0;
        for node in &mut self.power_web {
            match node.role {
                PowerWebRole::SaltViceroy
                | PowerWebRole::ImperialKitchenChief
                | PowerWebRole::AvantGardeSonicCult => {
                    node.envy_bps =
                        (i32::from(node.envy_bps) + i32::from(envy_delta)).clamp(0, 10_000) as u16;
                    node.affinity = (i32::from(node.affinity) - i32::from(envy_delta) / 14)
                        .clamp(-1000, 1000) as i16;
                    node.active_affect = if self.decadent_banquet_won && node.envy_bps < 4_500 {
                        SpinozaAffect::Laetitia
                    } else if node.envy_bps >= 5_500 {
                        SpinozaAffect::Invidia
                    } else {
                        SpinozaAffect::Cupiditas
                    };
                    total_envy += u32::from(node.envy_bps);
                    rival_cnt += 1;
                }
                _ => {
                    node.affinity = (i32::from(node.affinity) + i32::from(ally_delta))
                        .clamp(-1000, 1000) as i16;
                    node.conatus_bps = (i32::from(node.conatus_bps) + i32::from(ally_delta) * 3)
                        .clamp(2_000, 10_000) as u16;
                    if node.affinity >= 850 {
                        node.active_affect = SpinozaAffect::AmorIntellectualis;
                    } else if node.affinity >= 500 {
                        node.active_affect = SpinozaAffect::Laetitia;
                    }
                }
            }
        }
        if let Some(avg) = total_envy.checked_div(rival_cnt) {
            self.rival_envy_pressure = avg as u16;
        }
    }

    /// Passive daily/shichen update coupling biopic *Durée* to real world days & player deeds.
    pub fn on_shichen_tick(
        &mut self,
        day: u32,
        shichen: u8,
        dishes_cooked_total: u32,
        windows_breached: u32,
        copper_wen: u32,
    ) {
        self.duree_depth_bps = self.duree_depth_bps.saturating_add(18 + u32::from(shichen));
        // Real simulation deeds feed directly into Instrumental Means (Spinoza Monistic Unity!).
        if dishes_cooked_total > 0 {
            let bonus = (dishes_cooked_total * 12).min(260) as u16;
            self.instrumental_mastery[InstrumentalAxis::ThermalKnowledge as usize] = self
                .instrumental_mastery[InstrumentalAxis::ThermalKnowledge as usize]
                .max(190 + bonus)
                .min(1000);
        }
        if windows_breached > 0 {
            let bonus = (windows_breached * 45).min(300) as u16;
            self.instrumental_mastery[InstrumentalAxis::QinggongAgility as usize] = self
                .instrumental_mastery[InstrumentalAxis::QinggongAgility as usize]
                .max(180 + bonus)
                .min(1000);
        }
        if copper_wen > 3_000 {
            let cap_bonus = ((copper_wen - 3_000) / 80).min(320) as u16;
            self.instrumental_mastery[InstrumentalAxis::CapitalPatronage as usize] = self
                .instrumental_mastery[InstrumentalAxis::CapitalPatronage as usize]
                .max(120 + cap_bonus)
                .min(1000);
        }
        let _ = day;
    }

    /// Executes a deterministic biopic chapter / expedition / vault heist / Creative Evolution synthesis.
    /// Returns `(log_line_zh, accent_rgb)`.
    pub fn execute_action(
        &mut self,
        code: u8,
        day: u32,
        shichen: u8,
        rng: &mut RngService,
    ) -> (String, [f32; 3]) {
        // Smart auto-advance (`255`): steps gracefully through the complete 7-act culinary legend!
        let resolved = if code == 255 {
            self.choose_next_auto_action()
        } else {
            code
        };

        match resolved {
            0 => self.action_train_brigade_and_means(day, shichen),
            1..=8 => self.action_expedition_frontier(resolved - 1, day, shichen, rng),
            10..=13 => self.action_raid_viceroy_vault(resolved - 10, day, shichen, rng),
            20 => self.action_romance_marriage_power_web(day, shichen),
            21 => self.action_decadent_banquet_trial(day, shichen),
            _ => self.action_synthesize_creative_evolution_dish(day, shichen, rng),
        }
    }

    fn choose_next_auto_action(&self) -> u8 {
        if self.current_act == BiopicActId::VillageHearthAwakening {
            return 0;
        }
        // Conquer next unconquered extreme frontier (Desert -> Wasteland -> Glacier -> Swamp -> Rainforest -> Volcano -> Ocean -> Peak)
        for f in 0..8u8 {
            if (self.frontiers_conquered_mask & (1 << f)) == 0 {
                return 1 + f;
            }
        }
        // Raid next unraided High-Security Vault / Viceroy Mansion!
        for v in 0..4u8 {
            if (self.vaults_raided_mask & (1 << v)) == 0 {
                return 10 + v;
            }
        }
        if !self.married_to_spouse {
            return 20;
        }
        if !self.decadent_banquet_won {
            return 21;
        }
        22
    }

    fn action_train_brigade_and_means(&mut self, day: u32, shichen: u8) -> (String, [f32; 3]) {
        for v in &mut self.instrumental_mastery {
            *v = (*v + 125).min(1000);
        }
        self.divine_guidance_bps = (self.divine_guidance_bps + 850).min(10_000);
        self.conatus_power_bps = (self.conatus_power_bps + 650).min(10_000);
        self.reputation_fame = self.reputation_fame.saturating_add(280);
        self.dominant_affect = SpinozaAffect::Cupiditas;
        if (self.current_act as u8) < BiopicActId::BrigadeAndInstrumentalCraft as u8 {
            self.current_act = BiopicActId::BrigadeAndInstrumentalCraft;
        }
        self.propagate_spinoza_affects(65, 220);
        let avg = self.avg_instrumental_mastery();
        self.push_memory(
            day,
            shichen,
            BiopicActId::BrigadeAndInstrumentalCraft,
            SpinozaAffect::Cupiditas,
            520,
            0xB416_0002,
            format!("唯诺灶台 · 十艺齐砺（武刀/商议/轻身/银本/门徒均达 {avg}/1000），一切皆为至味之器！"),
            format!("Brigade forged & 10 instrumental arts honed (avg {avg}/1000) purely to serve the culinary quest."),
        );
        (
            format!("【味圣行纪】第二幕 · 庖丁入世：十艺均达 {avg}/1000，门徒成列！"),
            [0.98, 0.78, 0.36],
        )
    }

    fn action_expedition_frontier(
        &mut self,
        f_idx: u8,
        day: u32,
        shichen: u8,
        rng: &mut RngService,
    ) -> (String, [f32; 3]) {
        let frontier = ExtremeFrontier::from_u8(f_idx);
        let bit = 1u8 << (frontier as u8);
        self.frontiers_conquered_mask |= bit;
        self.tricks_learned_mask |= bit;
        let ing_a_idx = (frontier as usize) * 2;
        let ing_b_idx = ing_a_idx + 1;
        let yield_bonus = 1 + (rng.stream(RngStreamId::World).next_u32() % 2) as u8;
        self.rare_ingredients_bag[ing_a_idx] =
            self.rare_ingredients_bag[ing_a_idx].saturating_add(yield_bonus);
        self.rare_ingredients_bag[ing_b_idx] =
            self.rare_ingredients_bag[ing_b_idx].saturating_add(yield_bonus);

        // Extreme expeditions harden strength, agility, intellect & thermal science.
        for ax in [
            InstrumentalAxis::PhysicalStrength,
            InstrumentalAxis::QinggongAgility,
            InstrumentalAxis::CulinaryIntellect,
            InstrumentalAxis::ThermalKnowledge,
            InstrumentalAxis::MerchandiseLogistics,
        ] {
            let slot = &mut self.instrumental_mastery[ax as usize];
            *slot = (*slot + 58).min(1000);
        }

        let ing_a = RARE_ATOMIC_INGREDIENTS[ing_a_idx];
        let ing_b = RARE_ATOMIC_INGREDIENTS[ing_b_idx];
        let trick = ANECDOTE_TRICKS[frontier as usize];
        self.divine_guidance_bps = (self.divine_guidance_bps + 480).min(10_000);
        self.conatus_power_bps = (self.conatus_power_bps + 420).min(10_000);
        self.reputation_fame = self.reputation_fame.saturating_add(450);
        self.dominant_affect = SpinozaAffect::Cupiditas;
        if (self.current_act as u8) < BiopicActId::EightExtremeFrontiers as u8 {
            self.current_act = BiopicActId::EightExtremeFrontiers;
        }
        self.propagate_spinoza_affects(40, 260);
        self.push_memory(
            day,
            shichen,
            BiopicActId::EightExtremeFrontiers,
            SpinozaAffect::Cupiditas,
            680,
            ing_a.mineral_sig ^ ing_b.mineral_sig,
            format!(
                "深入【{}】采得「{}」与「{}」，习得隐士偏方『{}』！",
                frontier.name_zh(),
                ing_a.name_zh,
                ing_b.name_zh,
                trick.name_zh
            ),
            format!(
                "Expedition to {}: harvested {} & {}, mastered hermit trick '{}'.",
                frontier.name_en(),
                ing_a.name_en,
                ing_b.name_en,
                trick.name_en
            ),
        );
        (
            format!(
                "【八极寻珍 {}/8】{}：获「{}」「{}」+ 秘技『{}』",
                self.frontiers_conquered_count(),
                frontier.name_zh(),
                ing_a.name_zh,
                ing_b.name_zh,
                trick.name_zh
            ),
            [0.38, 0.92, 0.84],
        )
    }

    fn action_raid_viceroy_vault(
        &mut self,
        v_idx: u8,
        day: u32,
        shichen: u8,
        rng: &mut RngService,
    ) -> (String, [f32; 3]) {
        let vault = HIGH_SECURITY_VAULTS[(v_idx as usize) % HIGH_SECURITY_VAULTS.len()];
        let bit = 1u8 << vault.id;
        self.vaults_raided_mask |= bit;
        self.cookers_owned_mask |= (1u8 << vault.cooker_a) | (1u8 << vault.cooker_b);

        // Nocturnal vault burglary trains Martial, Agility, Social distraction & Capital leverage!
        let _stealth_roll = rng.stream(RngStreamId::Encounter).next_u32() % 100;
        for ax in [
            InstrumentalAxis::MartialKnife,
            InstrumentalAxis::QinggongAgility,
            InstrumentalAxis::SocialRhetoric,
            InstrumentalAxis::TradingNegotiation,
        ] {
            let slot = &mut self.instrumental_mastery[ax as usize];
            *slot = (*slot + 72).min(1000);
        }

        let ca = LEGENDARY_COOKERS[vault.cooker_a as usize];
        let cb = LEGENDARY_COOKERS[vault.cooker_b as usize];
        self.conatus_power_bps = (self.conatus_power_bps + 540).min(10_000);
        self.reputation_fame = self.reputation_fame.saturating_add(780);
        self.dominant_affect = SpinozaAffect::Cupiditas;
        if (self.current_act as u8) < BiopicActId::ManiacVaultHeists as u8 {
            self.current_act = BiopicActId::ManiacVaultHeists;
        }
        // Breaking into a Viceroy's vault solely for a wok infuriates aristocratic Envy (Invidia)!
        self.propagate_spinoza_affects(55, 720);
        self.push_memory(
            day,
            shichen,
            BiopicActId::ManiacVaultHeists,
            SpinozaAffect::Invidia,
            840,
            ca.signature_hash ^ cb.signature_hash,
            format!(
                "夜闯【{}】不取金银，狂夺传世厨器「{}」「{}」！权贵嫉火暴涨。",
                vault.name_zh, ca.name_zh, cb.name_zh
            ),
            format!(
                "Manic rooftop heist at {}: ignored gold, liberated {} & {}! Viceroy Invidia surges.",
                vault.name_en, ca.name_en, cb.name_en
            ),
        );
        (
            format!(
                "【窃鼎闯府 {}/4】夜破{}：夺「{}」&「{}」",
                self.vaults_raided_count(),
                vault.name_zh,
                ca.name_zh,
                cb.name_zh
            ),
            [0.98, 0.44, 0.28],
        )
    }

    fn action_romance_marriage_power_web(&mut self, day: u32, shichen: u8) -> (String, [f32; 3]) {
        self.married_to_spouse = true;
        self.conatus_power_bps = (self.conatus_power_bps + 900).min(10_000);
        self.divine_guidance_bps = (self.divine_guidance_bps + 950).min(10_000);
        self.reputation_fame = self.reputation_fame.saturating_add(1_100);
        self.dominant_affect = SpinozaAffect::Laetitia;
        if (self.current_act as u8) < BiopicActId::RomanceAndPowerWeb as u8 {
            self.current_act = BiopicActId::RomanceAndPowerWeb;
        }
        for ax in [
            InstrumentalAxis::SocialRhetoric,
            InstrumentalAxis::CapitalPatronage,
            InstrumentalAxis::BrigadeFollowers,
        ] {
            let slot = &mut self.instrumental_mastery[ax as usize];
            *slot = (*slot + 110).min(1000);
        }
        self.propagate_spinoza_affects(180, 480);
        self.push_memory(
            day,
            shichen,
            BiopicActId::RomanceAndPowerWeb,
            SpinozaAffect::Laetitia,
            960,
            0x10FE_0005,
            "与苏青蘅以一席慢炖家宴结为连理，挚友陆大锤铸铁为贺；然盐铁节度与御膳总管暗结权网妒局。",
            "Culinary marriage with Su Qingheng over a slow-simmered hearth supper; Iron-Smith Lu celebrates as Envy tightens the court Power Web.",
        );
        (
            "【味圣行纪】第五幕 · 情火恩仇：同灶结发获大欢悦 (Laetitia)，权网妒火暗涌！".to_owned(),
            [0.98, 0.62, 0.72],
        )
    }

    fn action_decadent_banquet_trial(&mut self, day: u32, shichen: u8) -> (String, [f32; 3]) {
        self.decadent_banquet_won = true;
        self.conatus_power_bps = (self.conatus_power_bps + 1_000).min(10_000);
        self.divine_guidance_bps = (self.divine_guidance_bps + 1_100).min(10_000);
        self.reputation_fame = self.reputation_fame.saturating_add(2_200);
        self.dominant_affect = SpinozaAffect::AmorIntellectualis;
        if (self.current_act as u8) < BiopicActId::DecadentBanquetTrial as u8 {
            self.current_act = BiopicActId::DecadentBanquetTrial;
        }
        // Honest memory-infused charcoal bowl dissolves enemy Envy!
        self.propagate_spinoza_affects(160, -3_200);
        self.push_memory(
            day,
            shichen,
            BiopicActId::DecadentBanquetTrial,
            SpinozaAffect::AmorIntellectualis,
            1_280,
            0xBA70_0006,
            "暗宴试炼：面对权贵浮华奇巧与先锋听味教派，只呈一碗炭火葱油销魂饭，令满座落泪、嫉火尽消。",
            "Decadent Banquet Trial: answered pretentious court spectacle with one honest memory-laden charcoal bowl, shattering aristocratic Invidia.",
        );
        (
            "【味圣行纪】第六幕 · 暗宴试炼：一碗炭火真味破浮华暗宴，仇敌折服！".to_owned(),
            [0.99, 0.84, 0.34],
        )
    }

    fn action_synthesize_creative_evolution_dish(
        &mut self,
        day: u32,
        shichen: u8,
        rng: &mut RngService,
    ) -> (String, [f32; 3]) {
        // Choose 2 distinct rare ingredients (prioritizing harvested extreme-frontier stock)
        let mut owned_ings: Vec<u8> = (0..RARE_INGREDIENT_COUNT as u8)
            .filter(|&i| self.rare_ingredients_bag[i as usize] > 0)
            .collect();
        if owned_ings.len() < 2 {
            owned_ings = vec![0, 4, 10, 12, 14];
        }
        let r0 = rng.stream(RngStreamId::World).next_u32() as usize;
        let r1 = rng.stream(RngStreamId::World).next_u32() as usize;
        let ing_a = owned_ings[r0 % owned_ings.len()];
        let ing_b = owned_ings[(r1 + 1) % owned_ings.len()];
        let ing_b = if ing_b == ing_a {
            (ing_a + 1) % RARE_INGREDIENT_COUNT as u8
        } else {
            ing_b
        };
        let cooker_id = (0..8u8)
            .rev()
            .find(|&c| (self.cookers_owned_mask & (1 << c)) != 0)
            .unwrap_or((r0 % 8) as u8);
        let trick_id = (0..8u8)
            .rev()
            .find(|&t| (self.tricks_learned_mask & (1 << t)) != 0)
            .unwrap_or((r1 % 8) as u8);

        let affect = if self.decadent_banquet_won {
            SpinozaAffect::AmorIntellectualis
        } else {
            self.dominant_affect
        };
        let epiphany_hash = compute_epiphany_hash(
            ing_a,
            ing_b,
            cooker_id,
            trick_id,
            affect,
            self.memory_cone_hash,
            self.duree_depth_bps,
            shichen,
        );

        let ma = RARE_ATOMIC_INGREDIENTS[ing_a as usize];
        let mb = RARE_ATOMIC_INGREDIENTS[ing_b as usize];
        let ck = LEGENDARY_COOKERS[cooker_id as usize];
        let tr = ANECDOTE_TRICKS[trick_id as usize];

        let joy_bps = ((u32::from(ma.umami_bps) + u32::from(mb.umami_bps)) / 2
            + u32::from(ck.power_bps) / 4
            + u32::from(tr.thermal_bonus_bps) / 4)
            .min(10_000) as u16;

        let title_zh = format!(
            "『{}』· {} × {} ({})",
            tr.name_zh, ma.name_zh, mb.name_zh, ck.name_zh
        );
        let title_en = format!(
            "Creative Evolution: {} + {} via {} ({})",
            ma.name_en, mb.name_en, tr.name_en, ck.name_en
        );

        if self.epiphanies.len() >= MAX_EPIPHANY_ARCHIVE {
            self.epiphanies.remove(0);
        }
        self.epiphanies.push(CulinaryEpiphanyDish {
            epiphany_hash,
            day_created: day,
            ingredient_a: ing_a,
            ingredient_b: ing_b,
            cookware_id: cooker_id,
            trick_id,
            dominant_affect: affect,
            memory_layers_contracted: self.memory_cone.len() as u16,
            duree_depth_bps: self.duree_depth_bps,
            conatus_joy_bps: joy_bps,
            title_zh: title_zh.clone(),
            title_en: title_en.clone(),
        });

        self.current_act = BiopicActId::SaintCreativeEvolution;
        self.dominant_affect = SpinozaAffect::AmorIntellectualis;
        self.divine_guidance_bps = 10_000;
        self.conatus_power_bps = 10_000;
        self.reputation_fame = self.reputation_fame.saturating_add(3_000);
        self.propagate_spinoza_affects(140, -1_200);
        self.push_memory(
            day,
            shichen,
            BiopicActId::SaintCreativeEvolution,
            SpinozaAffect::AmorIntellectualis,
            1_440,
            (epiphany_hash & 0xFFFF_FFFF) as u32,
            format!(
                "庖丁化境 · 创造进化新味诞生：{title_zh} [#{:08x}]",
                epiphany_hash as u32
            ),
            format!(
                "Bergson Creative Evolution dish born: {title_en} [#{:08x}]",
                epiphany_hash as u32
            ),
        );
        (
            format!("【第七幕 · 庖丁化境】柏格森记忆圆锥收缩创味：{title_zh} · 喜悦 {joy_bps}bps"),
            [0.98, 0.86, 0.42],
        )
    }

    pub fn write_hash(&self, h: &mut StateHasher) {
        h.u8(self.current_act as u8)
            .u32(u32::from(self.divine_guidance_bps))
            .u8(self.frontiers_conquered_mask)
            .u8(self.tricks_learned_mask)
            .u8(self.vaults_raided_mask)
            .u8(self.cookers_owned_mask)
            .u8(u8::from(self.married_to_spouse))
            .u8(u8::from(self.decadent_banquet_won))
            .u32(self.reputation_fame)
            .u32(u32::from(self.rival_envy_pressure))
            .u32(u32::from(self.conatus_power_bps))
            .u8(self.dominant_affect as u8)
            .u32(self.duree_depth_bps)
            .u64(self.memory_cone_hash)
            .u32(self.memory_cone.len() as u32)
            .u32(self.epiphanies.len() as u32);
        for v in self.instrumental_mastery {
            h.u32(u32::from(v));
        }
        for c in self.rare_ingredients_bag {
            h.u8(c);
        }
        for node in self.power_web {
            h.i32(i32::from(node.affinity))
                .u32(u32::from(node.envy_bps))
                .u32(u32::from(node.conatus_bps))
                .u8(node.active_affect as u8);
        }
        for ep in &self.epiphanies {
            h.u64(ep.epiphany_hash);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_seven_act_culinary_biopic_and_bergson_spinoza_infinity_is_deterministic() {
        let run = || {
            let mut rng = RngService::new(4100);
            let mut st = CulinaryBiopicState::new();
            assert_eq!(st.current_act, BiopicActId::VillageHearthAwakening);

            // Auto-advance through Act II (Brigade), all 8 Extreme Frontiers, all 4 Viceroy Vaults,
            // Act V (Romance/Marriage/Power Web), Act VI (Decadent Banquet Trial), and 2 Act VII Creative Evolution dishes!
            for step in 0..17u32 {
                st.execute_action(255, 1 + step * 5, (step % 12) as u8, &mut rng);
            }

            assert_eq!(st.current_act, BiopicActId::SaintCreativeEvolution);
            assert_eq!(st.frontiers_conquered_count(), 8);
            assert_eq!(st.tricks_learned_count(), 8);
            assert_eq!(st.vaults_raided_count(), 4);
            assert_eq!(st.cookers_owned_count(), 8);
            assert!(st.married_to_spouse);
            assert!(st.decadent_banquet_won);
            assert_eq!(st.dominant_affect, SpinozaAffect::AmorIntellectualis);
            assert!(st.epiphanies.len() >= 2);
            // Two consecutive Bergson Creative Evolution dishes are unrepeatable due to advancing Memory Cone Durée!
            assert_ne!(
                st.epiphanies[0].epiphany_hash,
                st.epiphanies[1].epiphany_hash
            );
            assert!(st.memory_cone.len() >= 18);

            let mut hb = jianghu_core::StateHash::builder();
            st.write_hash(&mut hb);
            hb.finish()
        };

        let h1 = run();
        let h2 = run();
        assert_eq!(
            h1, h2,
            "M41 Biopic + Bergson-Spinoza engine must be bit-for-bit deterministic"
        );
    }
}
