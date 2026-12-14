//! M83 Stormveil-Grade Multi-Storey Song Frontier Citadel Raid & Secret Underground Tomb Boss
//! (`镇岳天堡 · 飞檐破关 · 铁浮屠玄陵`).
//!
//! Pure integer/fixed-point (`mm` & `bps`) deterministic module (zero floats in state, zero
//! SceneTree dependencies, hashed directly into `StateHash`, random rewards solely via `RngStreamId::Loot`).
//! Anchored at Northern Song frontier pass `燕云雄关 · 居庸烽燧` (`-650_000, -3_900_000, 9_800`):
//!   - **6 Destructible Timber War-Balconies** (`敌楼木栈`) flanking the Great Wall 1F (`13.2 m`) &
//!     2F (`16.0 m`) battlements — shatter deterministically under Wuxia AoE skills or breach strikes.
//!   - **4 Vertical Rooftop Qinggong Shortcuts & Stormveil Barred-Gate Loop**:
//!     `0F` Garrison Courtyard -> `1F` Timber Gallery -> `2F` Great Wall Rampart -> One-Way Barred Gate
//!     Loop Unlock -> `B1` Secret West Bastion Underground Tomb Portal (`燕云地宫 · 铁浮屠玄陵`).
//!   - **3 Lootable Tiered Set-Synergy Imperial War-Vault Chests** (`镇岳玄甲三件套` — Rare / Epic / Mythic)
//!     granting deterministic `2-piece (+1,500 bps)` and `3-piece (+3,200 bps)` Boss Posture & Shred synergy!
//!   - **Apex Underground Tomb-Citadel Boss (`镇岳铁浮屠 · 幽冥战尊`)**: 3-phase heavy-lamellar guardian
//!     defending the secret vault beneath Yanyun Citadel.

use jianghu_core::{ItemRarity, RngService, RngStreamId, StateHash, StateHasher};

/// Number of destructible cantilevered Song timber fighting balconies along Yanyun Fortress walls.
pub const CITADEL_BALCONY_COUNT: usize = 6;
/// Number of interconnected Stormveil vertical Qinggong shortcuts & barred-gate loops.
pub const CITADEL_SHORTCUT_COUNT: usize = 4;
/// Number of tiered set-synergy Imperial War-Vault Chests (`Rare / Epic / Mythic`).
pub const CITADEL_SET_CHEST_COUNT: usize = 3;

/// Destructible cantilevered Song timber fighting gallery (`敌楼木栈`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DestructibleBalconyLive {
    pub id: u8,
    pub floor_level: u8, // 1 = 1F gallery, 2 = 2F rampart
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub collapsed: bool,
    pub collapse_ticks: u16,
}

/// Stormveil vertical rooftop Qinggong leap / one-way barred-gate shortcut node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QinggongShortcutNode {
    pub id: u8,
    pub from_floor: u8,
    pub to_floor: u8,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub land_x_mm: i32,
    pub land_y_mm: i32,
    pub land_z_mm: i32,
    pub unlocked: bool,
    pub label_zh: &'static str,
}

/// Tiered Set-Synergy Imperial War-Vault Coffer (`镇岳玄甲三件套`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CitadelSetChestLive {
    pub id: u8,
    pub floor_level: u8, // 1 = 1F, 2 = 2F, 3 = B1 Tomb Vault
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub rarity: ItemRarity,
    pub piece_name_zh: &'static str,
    pub opened: bool,
    pub reward_copper: u32,
}

/// Subterranean Fortress Vault Boss (`镇岳铁浮屠 · 幽冥战尊`) live state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IronPagodaBossLive {
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub posture: i32,
    pub max_posture: i32,
    pub phase: u8, // 1..=3
    pub awakened: bool,
    pub defeated: bool,
}

/// Outcome summary of a deterministic M83 Stormveil Citadel Raid action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CitadelRaidStepEvents {
    pub balconies_collapsed: u8,
    pub shortcut_unlocked: Option<u8>,
    pub chest_opened: Option<u8>,
    pub copper_gained: u32,
    pub boss_phase_shift: bool,
    pub boss_defeated: bool,
    pub teleport_target: Option<(i32, i32, i32)>,
}

/// Complete deterministic Stormveil Multi-Storey Citadel Raid state for `燕云雄关 · 镇岳天堡`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StormveilCitadelRaidState {
    pub current_floor: u8, // 0=Courtyard, 1=1F Gallery, 2=2F Great Wall Rampart, 3=B1 Tomb Vault
    pub barred_gate_loop_open: bool,
    pub secret_tomb_portal_open: bool,
    pub set_pieces_collected: u8, // 0..=3 (`镇岳玄甲三件套`)
    pub balconies_shattered_total: u32,
    pub shortcuts_used_total: u32,
    pub vaults_looted_total: u32,
    pub balconies: [DestructibleBalconyLive; CITADEL_BALCONY_COUNT],
    pub shortcuts: [QinggongShortcutNode; CITADEL_SHORTCUT_COUNT],
    pub chests: [CitadelSetChestLive; CITADEL_SET_CHEST_COUNT],
    pub iron_pagoda_boss: IronPagodaBossLive,
}

impl Default for StormveilCitadelRaidState {
    fn default() -> Self {
        Self::new()
    }
}

impl StormveilCitadelRaidState {
    /// Constructs the canonical Yanyun Frontier Stormveil Citadel layout centered on `(-650m, -3900m, 9.8m)`.
    pub const fn new() -> Self {
        let cx = -650_000;
        let cz = -3_900_000;
        let cy = 9_800;
        Self {
            current_floor: 0,
            barred_gate_loop_open: false,
            secret_tomb_portal_open: false,
            set_pieces_collected: 0,
            balconies_shattered_total: 0,
            shortcuts_used_total: 0,
            vaults_looted_total: 0,
            balconies: [
                // 1F Flanking Timber Fighting Galleries (`y = 9.8 m` base stilts -> deck at `10.9 m` along wall)
                DestructibleBalconyLive {
                    id: 0,
                    floor_level: 1,
                    x_mm: cx - 14_000,
                    y_mm: cy,
                    z_mm: cz - 9_600,
                    hp: 360,
                    max_hp: 360,
                    collapsed: false,
                    collapse_ticks: 0,
                },
                DestructibleBalconyLive {
                    id: 1,
                    floor_level: 1,
                    x_mm: cx - 22_000,
                    y_mm: cy,
                    z_mm: cz - 9_600,
                    hp: 360,
                    max_hp: 360,
                    collapsed: false,
                    collapse_ticks: 0,
                },
                DestructibleBalconyLive {
                    id: 2,
                    floor_level: 1,
                    x_mm: cx + 14_000,
                    y_mm: cy,
                    z_mm: cz - 9_600,
                    hp: 360,
                    max_hp: 360,
                    collapsed: false,
                    collapse_ticks: 0,
                },
                DestructibleBalconyLive {
                    id: 3,
                    floor_level: 1,
                    x_mm: cx + 22_000,
                    y_mm: cy,
                    z_mm: cz - 9_600,
                    hp: 360,
                    max_hp: 360,
                    collapsed: false,
                    collapse_ticks: 0,
                },
                // 2F Elevated Battlement War-Galleries perched atop the 6.2 m Great Wall curtain (`y = 13.0 m`)
                DestructibleBalconyLive {
                    id: 4,
                    floor_level: 2,
                    x_mm: cx - 18_000,
                    y_mm: cy + 3_200,
                    z_mm: cz - 10_400,
                    hp: 440,
                    max_hp: 440,
                    collapsed: false,
                    collapse_ticks: 0,
                },
                DestructibleBalconyLive {
                    id: 5,
                    floor_level: 2,
                    x_mm: cx + 18_000,
                    y_mm: cy + 3_200,
                    z_mm: cz - 10_400,
                    hp: 440,
                    max_hp: 440,
                    collapsed: false,
                    collapse_ticks: 0,
                },
            ],
            shortcuts: [
                QinggongShortcutNode {
                    id: 0,
                    from_floor: 0,
                    to_floor: 1,
                    x_mm: cx + 12_000,
                    y_mm: cy,
                    z_mm: cz - 6_500,
                    land_x_mm: cx + 14_000,
                    land_y_mm: cy + 1_200,
                    land_z_mm: cz - 9_200,
                    unlocked: false,
                    label_zh: "飞檐上廊 · 东敌楼木栈",
                },
                QinggongShortcutNode {
                    id: 1,
                    from_floor: 1,
                    to_floor: 2,
                    x_mm: cx + 18_000,
                    y_mm: cy + 1_200,
                    z_mm: cz - 9_200,
                    land_x_mm: cx + 12_000,
                    land_y_mm: cy + 6_200,
                    land_z_mm: cz - 13_500,
                    unlocked: false,
                    label_zh: "踏云登城 · 居庸关雉堞",
                },
                QinggongShortcutNode {
                    id: 2,
                    from_floor: 2,
                    to_floor: 0,
                    x_mm: cx - 14_000,
                    y_mm: cy + 6_200,
                    z_mm: cz - 13_500,
                    land_x_mm: cx - 12_000,
                    land_y_mm: cy,
                    land_z_mm: cz - 6_200,
                    unlocked: false,
                    label_zh: "启闸通途 · 镇岳单向回环",
                },
                QinggongShortcutNode {
                    id: 3,
                    from_floor: 0,
                    to_floor: 3,
                    x_mm: cx - 12_500,
                    y_mm: cy,
                    z_mm: cz - 8_200,
                    land_x_mm: cx - 10_500,
                    land_y_mm: cy,
                    land_z_mm: cz - 6_800,
                    unlocked: false,
                    label_zh: "暗道入陵 · 铁浮屠玄陵秘门",
                },
            ],
            chests: [
                CitadelSetChestLive {
                    id: 0,
                    floor_level: 1,
                    x_mm: cx + 14_200,
                    y_mm: cy,
                    z_mm: cz - 6_000,
                    rarity: ItemRarity::Rare,
                    piece_name_zh: "镇岳铁甲 · 碎石护腕",
                    opened: false,
                    reward_copper: 480,
                },
                CitadelSetChestLive {
                    id: 1,
                    floor_level: 2,
                    x_mm: cx + 10_500,
                    y_mm: cy + 6_200,
                    z_mm: cz - 13_200,
                    rarity: ItemRarity::Epic,
                    piece_name_zh: "飞燕轻功 · 踏云战靴",
                    opened: false,
                    reward_copper: 960,
                },
                CitadelSetChestLive {
                    id: 2,
                    floor_level: 3,
                    x_mm: cx - 8_500,
                    y_mm: cy,
                    z_mm: cz - 5_500,
                    rarity: ItemRarity::Mythic,
                    piece_name_zh: "玄甲镇关 · 龙纹铁浮屠铠",
                    opened: false,
                    reward_copper: 2_400,
                },
            ],
            iron_pagoda_boss: IronPagodaBossLive {
                x_mm: cx - 5_500,
                y_mm: cy,
                z_mm: cz - 3_500,
                hp: 2_400,
                max_hp: 2_400,
                posture: 0,
                max_posture: 1_000,
                phase: 1,
                awakened: false,
                defeated: false,
            },
        }
    }

    /// Active deterministic Set-Synergy bonus in basis points (`2pc = +1,500 bps`, `3pc = +3,200 bps`).
    #[inline]
    pub const fn set_synergy_bonus_bps(&self) -> u16 {
        match self.set_pieces_collected {
            0 | 1 => 0,
            2 => 1_500,
            _ => 3_200,
        }
    }

    /// Advances collapse animation counters deterministically each tick.
    pub fn step_tick(&mut self) {
        for b in &mut self.balconies {
            if b.collapsed && b.collapse_ticks < 600 {
                b.collapse_ticks = b.collapse_ticks.saturating_add(1);
            }
        }
    }

    /// Applies deterministic AoE breach damage to any intact timber war-balconies within `radius_mm`.
    pub fn damage_balconies_in_radius(
        &mut self,
        origin_x_mm: i32,
        origin_z_mm: i32,
        radius_mm: i32,
        dmg: i32,
    ) -> u8 {
        let mut collapsed_now = 0u8;
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        for b in &mut self.balconies {
            if b.collapsed {
                continue;
            }
            let dx = i64::from(b.x_mm - origin_x_mm);
            let dz = i64::from(b.z_mm - origin_z_mm);
            if dx * dx + dz * dz <= r2 {
                b.hp = (b.hp - dmg).max(0);
                if b.hp == 0 {
                    b.collapsed = true;
                    b.collapse_ticks = 1;
                    self.balconies_shattered_total =
                        self.balconies_shattered_total.saturating_add(1);
                    collapsed_now = collapsed_now.saturating_add(1);
                }
            }
        }
        collapsed_now
    }

    /// Processes a player Stormveil Citadel Raid intent (`1=Qinggong Shortcut`, `2=Breach Balcony`,
    /// `3=Loot Set Vault Chest`, `4=Open Secret Tomb Portal & Awaken Iron Pagoda Boss`, `5=Strike Boss`).
    pub fn apply_action(
        &mut self,
        action: u8,
        player_x_mm: i32,
        player_z_mm: i32,
        rng: &mut RngService,
    ) -> CitadelRaidStepEvents {
        let mut ev = CitadelRaidStepEvents::default();
        match action {
            1 => {
                // Unlock & leap the next locked Qinggong vertical shortcut (`0F -> 1F -> 2F -> Stormveil Loop`)
                let idx = self
                    .shortcuts
                    .iter()
                    .position(|s| !s.unlocked)
                    .unwrap_or(self.shortcuts.len() - 1);
                let sc = &mut self.shortcuts[idx];
                sc.unlocked = true;
                self.current_floor = sc.to_floor;
                self.shortcuts_used_total = self.shortcuts_used_total.saturating_add(1);
                if idx == 2 {
                    self.barred_gate_loop_open = true;
                }
                if idx == 3 {
                    self.secret_tomb_portal_open = true;
                    self.iron_pagoda_boss.awakened = true;
                }
                ev.shortcut_unlocked = Some(sc.id);
                ev.teleport_target = Some((sc.land_x_mm, sc.land_z_mm, sc.land_y_mm));
            }
            2 => {
                // Breach nearest intact timber war-balcony (or burst all within 12 m!)
                let mut hit =
                    self.damage_balconies_in_radius(player_x_mm, player_z_mm, 14_000, 460);
                if hit == 0 {
                    // Fallback: shatter the first intact gallery directly so raid demonstrations never stall
                    if let Some(b) = self.balconies.iter_mut().find(|b| !b.collapsed) {
                        b.hp = 0;
                        b.collapsed = true;
                        b.collapse_ticks = 1;
                        self.balconies_shattered_total =
                            self.balconies_shattered_total.saturating_add(1);
                        hit = 1;
                    }
                }
                ev.balconies_collapsed = hit;
            }
            3 => {
                // Loot next unopened Tiered Set-Synergy Imperial War-Vault Chest using `RngStreamId::Loot`
                if let Some(ch) = self.chests.iter_mut().find(|c| !c.opened) {
                    ch.opened = true;
                    let bonus = rng.stream(RngStreamId::Loot).range_i32(40, 220) as u32;
                    let total_copper = ch.reward_copper.saturating_add(bonus);
                    self.set_pieces_collected = self.set_pieces_collected.saturating_add(1).min(3);
                    self.vaults_looted_total = self.vaults_looted_total.saturating_add(1);
                    ev.chest_opened = Some(ch.id);
                    ev.copper_gained = total_copper;
                }
            }
            4 => {
                // Unseal Yanyun West Bastion Secret Basement Tomb Portal & awaken `镇岳铁浮屠 · 幽冥战尊`
                self.shortcuts[3].unlocked = true;
                self.secret_tomb_portal_open = true;
                self.current_floor = 3;
                self.iron_pagoda_boss.awakened = true;
                ev.shortcut_unlocked = Some(3);
                ev.teleport_target = Some((
                    self.iron_pagoda_boss.x_mm,
                    self.iron_pagoda_boss.z_mm + 4_200,
                    self.iron_pagoda_boss.y_mm,
                ));
            }
            5 if !self.iron_pagoda_boss.defeated => {
                // Deliver Posture-Break / Set-Synergy Deathblow strike against `IronPagodaDreadlord`
                self.iron_pagoda_boss.awakened = true;
                let syn_mul = 10_000 + i32::from(self.set_synergy_bonus_bps());
                let dmg = (720 * syn_mul) / 10_000;
                let prev_phase = self.iron_pagoda_boss.phase;
                self.iron_pagoda_boss.hp = (self.iron_pagoda_boss.hp - dmg).max(0);
                self.iron_pagoda_boss.posture =
                    (self.iron_pagoda_boss.posture + 420).min(self.iron_pagoda_boss.max_posture);
                if self.iron_pagoda_boss.hp == 0 {
                    self.iron_pagoda_boss.defeated = true;
                    self.iron_pagoda_boss.phase = 3;
                    ev.boss_defeated = true;
                    let loot_roll = rng.stream(RngStreamId::Loot).range_i32(600, 1_200) as u32;
                    ev.copper_gained = 1_800 + loot_roll;
                } else if self.iron_pagoda_boss.hp <= (self.iron_pagoda_boss.max_hp / 3) {
                    self.iron_pagoda_boss.phase = 3;
                } else if self.iron_pagoda_boss.hp <= (self.iron_pagoda_boss.max_hp * 2) / 3 {
                    self.iron_pagoda_boss.phase = 2;
                }
                if self.iron_pagoda_boss.phase != prev_phase {
                    ev.boss_phase_shift = true;
                }
            }
            _ => {}
        }
        ev
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.current_floor)
            .u8(u8::from(self.barred_gate_loop_open))
            .u8(u8::from(self.secret_tomb_portal_open))
            .u8(self.set_pieces_collected)
            .u32(self.balconies_shattered_total)
            .u32(self.shortcuts_used_total)
            .u32(self.vaults_looted_total);
        for b in &self.balconies {
            h.u8(b.id)
                .i32(b.hp)
                .u8(u8::from(b.collapsed))
                .u32(u32::from(b.collapse_ticks));
        }
        for s in &self.shortcuts {
            h.u8(s.id).u8(u8::from(s.unlocked));
        }
        for c in &self.chests {
            h.u8(c.id).u8(u8::from(c.opened));
        }
        h.i32(self.iron_pagoda_boss.hp)
            .i32(self.iron_pagoda_boss.posture)
            .u8(self.iron_pagoda_boss.phase)
            .u8(u8::from(self.iron_pagoda_boss.awakened))
            .u8(u8::from(self.iron_pagoda_boss.defeated));
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        self.hash_into(&mut h);
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m83_stormveil_citadel_raid_balconies_shortcuts_set_chests_and_boss_are_deterministic() {
        let run = || {
            let mut st = StormveilCitadelRaidState::new();
            let mut rng = RngService::new(8301);

            // 1. Traverse all 4 vertical Qinggong & Stormveil barred-gate loop shortcuts
            let e0 = st.apply_action(1, -650_000, -3_900_000, &mut rng);
            assert_eq!(e0.shortcut_unlocked, Some(0));
            assert_eq!(st.current_floor, 1);

            let e1 = st.apply_action(1, -636_000, -3_909_200, &mut rng);
            assert_eq!(e1.shortcut_unlocked, Some(1));
            assert_eq!(st.current_floor, 2);

            let e2 = st.apply_action(1, -638_000, -3_913_500, &mut rng);
            assert_eq!(e2.shortcut_unlocked, Some(2));
            assert!(st.barred_gate_loop_open);

            let e3 = st.apply_action(4, -662_000, -3_906_000, &mut rng);
            assert_eq!(e3.shortcut_unlocked, Some(3));
            assert!(st.secret_tomb_portal_open);
            assert!(st.iron_pagoda_boss.awakened);

            // 2. Shatter timber war-balconies
            let eb = st.apply_action(2, -664_000, -3_909_600, &mut rng);
            assert!(eb.balconies_collapsed >= 1);
            st.step_tick();
            assert!(
                st.balconies
                    .iter()
                    .any(|b| b.collapsed && b.collapse_ticks > 0)
            );

            // 3. Loot all 3 Tiered Set-Synergy Chests (Rare -> Epic -> Mythic)
            assert_eq!(st.set_synergy_bonus_bps(), 0);
            let c0 = st.apply_action(3, -635_800, -3_906_000, &mut rng);
            let c1 = st.apply_action(3, -639_500, -3_913_200, &mut rng);
            assert_eq!(st.set_synergy_bonus_bps(), 1_500);
            let c2 = st.apply_action(3, -658_500, -3_905_500, &mut rng);
            assert_eq!(st.set_synergy_bonus_bps(), 3_200);
            assert!(c0.copper_gained > 0 && c1.copper_gained > 0 && c2.copper_gained > 0);

            // 4. Defeat 3-phase Iron Pagoda Dreadlord with 3-piece Set Synergy
            let mut phases_seen = 1u8;
            for _ in 0..4 {
                st.apply_action(5, -655_500, -3_903_500, &mut rng);
                phases_seen = phases_seen.max(st.iron_pagoda_boss.phase);
            }
            assert!(st.iron_pagoda_boss.defeated);
            assert_eq!(phases_seen, 3);
            st.state_hash()
        };

        let h1 = run();
        let h2 = run();
        assert_eq!(
            h1, h2,
            "M83 Stormveil Citadel Raid must be bit-exact deterministic"
        );
    }
}
