//! Combat resolves road encounters at the attack site. A visual cue has no
//! authority over travelers, convoy raiders, combo counters or settlement.
use super::{DamagePopupKind, SimAudioKind, SimWorld};

impl SimWorld {
    /// Called by the offensive offerings, martial techniques, companion
    /// strikes and keg explosions which can reach the road. Secondary hits
    /// and enemy telegraphs can share their art without another attack.
    pub(super) fn resolve_road_strike(
        &mut self,
        [x_mm, z_mm]: [i32; 2],
        radius_mm: i32,
        charge_stage: u8,
        empowered: bool,
    ) {
        if self.active_tomb.active_inside {
            return;
        }
        let dmg = 78 + i32::from(charge_stage) * 44 + if empowered { 36 } else { 0 };
        let (hits, resolved_now) = self.open_road.damage_highwaymen_in_radius(
            x_mm,
            z_mm,
            radius_mm.max(3_600) + 1_800,
            dmg,
        );
        if hits > 0 {
            self.player.combo_hits = self.player.combo_hits.saturating_add(hits as u32);
            self.player.combo_timer = 210;
            self.grant_rage_bps((hits as u16) * 320);
            self.emit_damage_popup(x_mm, 1_800, z_mm, dmg, DamagePopupKind::Crit);
        }
        if resolved_now {
            self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(240);
            self.open_road.survival.dry_rations = (self.open_road.survival.dry_rations + 1).min(6);
            self.player.kills = self.player.kills.saturating_add(3);
            self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.92);
            self.push_log(
                "【驿路奇遇 · 镖车解围】杀退绿林剪径贼！获镖银 240文、干粮 +1，威远镖头续行姑苏！",
                [0.98, 0.84, 0.36],
            );
        }
        // M74: Offensive Wuxia/Offering skills strike live Convoy Escort Ambush raiders!
        let (c_hits, c_cleared) = self.empire_transit.damage_ambush_raiders_in_radius(
            x_mm,
            z_mm,
            radius_mm.max(4_400) + 2_200,
            dmg,
        );
        if c_hits > 0 {
            self.player.combo_hits = self.player.combo_hits.saturating_add(u32::from(c_hits));
            self.player.combo_timer = 220;
            self.grant_rage_bps(u16::from(c_hits) * 380);
            self.emit_damage_popup(x_mm, 1_900, z_mm, dmg, DamagePopupKind::Crit);
            self.emit_audio(SimAudioKind::Deflect, 0.0, 0.88);
        }
        if let Some((reward_wen, tariff_wen, cargo_zh)) = c_cleared {
            self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(reward_wen);
            self.player.kills = self.player.kills.saturating_add(3);
            self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.96);
            self.push_log(
                format!(
                    "【押镖大捷 · 护漕解围】尽歼劫镖悍匪！护全「{}」，获镖赏与互市净利 {}文（抽分税 {}文）！",
                    cargo_zh, reward_wen, tariff_wen
                ),
                [1.00, 0.86, 0.36],
            );
        }
    }
}

#[cfg(test)]
mod tests;
