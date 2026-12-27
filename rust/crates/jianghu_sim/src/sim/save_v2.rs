//! Full World & Gameplay Persistence v2 (`SYS-02`).
//!
//! Exports and restores full deterministic `SimWorld` progress (`active_region`, player pose/vitals,
//! solar calendar & tick, exact `RngService` stream cursors, tomb dungeon, bounty board, banquet
//! tournament, culinary mastery, companion squad, story ledger, raids, M105 living campaign with
//! strict mass/coin conservation, and M106 outer bosses/crypts) while keeping v1 character imports
//! 100% backward-compatible.

use std::{path::Path, time::Instant};

use jianghu_core::{
    BiopicActId, HeroBuild, RngService, RngStreamId, SaveSnapshot, StateHash,
    cultivation::{
        SAVE_FORMAT_VERSION_V2, SavedBanquetState, SavedBountyBoard, SavedBountyContract,
        SavedCampaignChapter, SavedCircuitCrisisNode, SavedCircuitReliefContract,
        SavedCompanionMember, SavedCompanionSquad, SavedCulinaryState, SavedLivingCampaign,
        SavedNarrativeExam, SavedOuterBossesCrypts, SavedPlayerWorldState, SavedRaidsState,
        SavedStoryLedger, SavedTombState, SavedWorldProgress, WorldSaveSnapshot,
    },
};
use jianghu_world::{TOMB_FLOOR_Y_MM, TombSiteId, WorldRegionId};

use super::{ActiveTombState, SimAudioKind, SimWorld, StoryOutcomeKind, confection};
use crate::{
    banquet_tournament::{BanquetMatchPhase, BanquetTrophyRank, BanquetVenueId},
    bounty_board::{BOUNTY_SLOT_COUNT, BountyContract, BountyKind, BountyRank, BountyStatus},
    companion_squad::{COMPANION_COUNT, CompanionId, SquadOrder},
    culinary_mastery::CulinaryStage,
    festivals::{SongFestivalId, WishBlessingKind},
    gastronomy::CulinaryGrade,
    living_campaign::{
        CAMPAIGN_CHAPTER_COUNT, CircuitReliefContract, CrisisKind, SONG_CIRCUIT_TOTAL,
    },
    weather::{SongSeason, WeatherRegime},
};

const fn song_season_from_u8(v: u8) -> SongSeason {
    match v % 4 {
        0 => SongSeason::Spring,
        1 => SongSeason::Summer,
        2 => SongSeason::Autumn,
        _ => SongSeason::Winter,
    }
}

const fn bounty_status_from_u8(v: u8) -> BountyStatus {
    match v {
        1 => BountyStatus::Active,
        2 => BountyStatus::ReadyToClaim,
        _ => BountyStatus::Open,
    }
}

const fn banquet_phase_from_u8(v: u8) -> BanquetMatchPhase {
    match v {
        1 => BanquetMatchPhase::Course1Appetizer,
        2 => BanquetMatchPhase::Course2MainDish,
        3 => BanquetMatchPhase::Course3TeaFinale,
        4 => BanquetMatchPhase::Awarded,
        _ => BanquetMatchPhase::Idle,
    }
}

const fn banquet_rank_from_u8(v: u8) -> BanquetTrophyRank {
    match v {
        1 => BanquetTrophyRank::TownshipLaurel,
        2 => BanquetTrophyRank::PrefectureSpoon,
        3 => BanquetTrophyRank::ImperialChef,
        _ => BanquetTrophyRank::None,
    }
}

const fn culinary_stage_from_u8(v: u8) -> CulinaryStage {
    match v {
        1 => CulinaryStage::PrepIngredients,
        2 => CulinaryStage::WokHeatControl,
        3 => CulinaryStage::GlazeAndPlate,
        4 => CulinaryStage::PatronTasting,
        _ => CulinaryStage::Idle,
    }
}

const fn culinary_grade_from_u8(v: u8) -> CulinaryGrade {
    match v {
        1 => CulinaryGrade::Fine,
        2 => CulinaryGrade::Delicacy,
        3 => CulinaryGrade::Exquisite,
        4 => CulinaryGrade::Divine,
        _ => CulinaryGrade::Common,
    }
}

const fn crisis_kind_from_u8(v: u8) -> CrisisKind {
    match v % 4 {
        0 => CrisisKind::YellowRiverFlood,
        1 => CrisisKind::DroughtFamine,
        2 => CrisisKind::SaltSmugglingRing,
        _ => CrisisKind::BorderEmbargo,
    }
}

impl SimWorld {
    /// Exports a full Save v2 snapshot capturing world, player, RNG cursors, and gameplay ledgers.
    pub fn export_world_save_v2(&self) -> SaveSnapshot {
        let mut base = self.export_save_snapshot();
        base.format_version = SAVE_FORMAT_VERSION_V2;

        let world = SavedWorldProgress {
            active_region: self.active_region as u8,
            day_count: self.day_count,
            solar_hour_bps: self.solar_hour_bps,
            daily_market_flux_bps: self.daily_market_flux_bps,
            crime_heat_bps: self.crime_heat_bps,
            node_harvested: self.node_harvested.clone(),
            maze_levers_pulled: self.maze_levers_pulled,
            pressure_plates_active: self.pressure_plates_active,
            signal_beacons_lit: self.signal_beacons_lit,
            tomb_braziers_lit: self.tomb_braziers_lit,
            windows_breached_total: self.windows_breached_total,
            keg_explosions_total: self.keg_explosions_total,
            activities_performed_mask: self.activities_performed_mask,
            menpai_cd_ticks: self.menpai_cd_ticks,
            deck_active_page: self.deck.active_page as u8,
            deck_active_slot: self.deck.active_slot as u8,
            deck_empowered: self.deck.empowered,
            deck_cooldowns: self.deck.cooldowns.to_vec(),
            last_local_receipt: self.last_local_receipt,
            counter_plated: self.counter_plated,
            weather_season: self.weather.season as u8,
            weather_regime: self.weather.regime as u8,
            weather_ambient_temp_c_tenths: self.weather.ambient_temp_c_tenths,
            weather_precip_bps: self.weather.precip_bps,
            weather_fog_density_bps: self.weather.fog_density_bps,
            weather_wetness_bps: self.weather.wetness_bps,
            weather_snow_cover_bps: self.weather.snow_cover_bps,
            weather_wind_x_bps: self.weather.wind_x_bps,
            weather_wind_z_bps: self.weather.wind_z_bps,
            weather_next_transition_ticks: self.weather.next_transition_ticks,
            weather_transitions_total: self.weather.transitions_total,
            weather_manual_override_ticks: self.weather.manual_override_ticks,
            festival_active: self.festivals.active as u8,
            festival_celebrated_mask: self.festivals.celebrated_mask,
            festival_transitions_total: self.festivals.transitions_total,
            festival_manual_override_ticks: self.festivals.manual_override_ticks,
            festival_selected_blessing: self.festivals.selected_blessing as u8,
            festival_wishes_launched_total: self.festivals.wishes_launched_total,
            festival_boat_boarded_idx: self.festivals.boat_ride.boarded_boat_idx,
            festival_boat_ride_ticks: self.festivals.boat_ride.ride_ticks,
            festival_boat_rides_completed: self.festivals.boat_ride.rides_completed,
            festival_chabaixi_stage: self.festivals.chabaixi_player.whisk_stage,
            festival_chabaixi_foam_bps: self.festivals.chabaixi_player.foam_quality_bps,
            festival_chabaixi_wins: self.festivals.chabaixi_player.player_wins,
            festival_chabaixi_reputation: self.festivals.chabaixi_player.tea_reputation,
            festival_chabaixi_pattern_idx: self.festivals.chabaixi_player.pattern_idx,
            skill_casts_total: self.skill_casts_total,
            reactions_triggered_total: self.reactions_triggered_total,
            ultimates_cast_total: self.ultimates_cast_total,
            boss_telegraphs_fired: self.boss_telegraphs_fired,
            boss_telegraphs_deflected: self.boss_telegraphs_deflected,
            substance_reactions_total: self.substance_reactions_total,
            next_id: self.next_id,
        };

        let player = SavedPlayerWorldState {
            x_mm: self.player.x_mm,
            z_mm: self.player.z_mm,
            elevation_mm: self.player.elevation_mm,
            vel_x_mm: self.player.vel_x_mm,
            vel_y_mm: self.player.vel_y_mm,
            vel_z_mm: self.player.vel_z_mm,
            yaw_u16: self.player.yaw_u16,
            move_yaw_u16: self.player.move_yaw_u16,
            floor_level: self.player.floor_level,
            on_rooftop: self.player.on_rooftop,
            air_jumps_used: self.player.air_jumps_used,
            hp: self.player.hp,
            max_hp: self.player.max_hp,
            qi_x10: self.player.qi_x10,
            max_qi_x10: self.player.max_qi_x10,
            rage_bps: self.player.rage_bps,
            fury_ramp_stacks: self.player.fury_ramp_stacks,
            fury_ramp_timer: self.player.fury_ramp_timer,
            combo_hits: self.player.combo_hits,
            combo_timer: self.player.combo_timer,
            last_dc_count: self.player.last_dc_count,
            mounted_horse_idx: self.player.mounted_horse_idx,
        };

        let at = &self.active_tomb;
        let lp = &at.layout.light_puzzle;
        let tomb = SavedTombState {
            active_inside: at.active_inside,
            site: at.layout.site as u8,
            run_index: at.layout.run_index,
            layout_revision: at.layout_revision,
            return_x_mm: at.return_x_mm,
            return_z_mm: at.return_z_mm,
            run_counts: at.run_counts,
            total_clears: at.total_clears,
            secret_luck_bps: at.secret_luck_bps,
            puzzles_solved: at.layout.puzzles.iter().map(|p| p.solved).collect(),
            gates_opened: at.layout.gates.iter().map(|g| g.opened).collect(),
            chests_opened: at.layout.chests.iter().map(|c| c.opened).collect(),
            mirror_octants: [
                lp.mirrors[0].yaw_octant,
                lp.mirrors[1].yaw_octant,
                lp.mirrors[2].yaw_octant,
            ],
            seal_unlocked: lp.seal_unlocked,
            relic_vault_claimed: lp.relic_vault_claimed,
            boss_alive: at.boss.alive,
            boss_hp: at.boss.hp,
            boss_poise: at.boss.poise,
            boss_phase: at.boss.phase,
            boss_defeated_this_run: at.boss.defeated_this_run,
            guards_alive: at.guards.iter().map(|g| g.alive).collect(),
            guards_hp: at.guards.iter().map(|g| g.hp).collect(),
        };

        let bounties = SavedBountyBoard {
            contracts: self
                .bounty_board
                .contracts
                .iter()
                .map(|c| SavedBountyContract {
                    contract_id: c.contract_id,
                    kind: c.kind as u8,
                    rank: c.rank as u8,
                    target_region: c.target_region as u8,
                    status: c.status as u8,
                    progress_cur: c.progress_cur,
                    progress_req: c.progress_req,
                    reward_wen: c.reward_wen,
                    reward_rep_bps: c.reward_rep_bps,
                })
                .collect(),
            active_slot: self.bounty_board.active_slot,
            next_contract_id: self.bounty_board.next_contract_id,
            completed_total: self.bounty_board.completed_total,
            total_bounty_wen: self.bounty_board.total_bounty_wen,
            guild_reputation_bps: self.bounty_board.guild_reputation_bps,
            board_refresh_epoch: self.bounty_board.board_refresh_epoch,
        };

        let banquet = SavedBanquetState {
            venue: self.banquet_tournament.venue as u8,
            phase: self.banquet_tournament.phase as u8,
            course_scores_bps: self.banquet_tournament.course_scores_bps,
            last_companion_bonus_bps: self.banquet_tournament.last_companion_bonus_bps,
            last_rank: self.banquet_tournament.last_rank as u8,
            last_avg_score_bps: self.banquet_tournament.last_avg_score_bps,
            tournaments_completed: self.banquet_tournament.tournaments_completed,
            imperial_titles_won: self.banquet_tournament.imperial_titles_won,
            heirloom_bitmask: self.banquet_tournament.heirloom_bitmask,
        };

        let culinary = SavedCulinaryState {
            stage: self.culinary_mastery.stage as u8,
            active_specialty_id: self.culinary_mastery.active_specialty_id,
            heat_cursor_bps: self.culinary_mastery.heat_cursor_bps,
            heat_rising: self.culinary_mastery.heat_rising,
            session_freshness_bps: self.culinary_mastery.session_freshness_bps,
            session_heat_mastery_bps: self.culinary_mastery.session_heat_mastery_bps,
            session_plating_mastery_bps: self.culinary_mastery.session_plating_mastery_bps,
            tavern_reputation_bps: self.culinary_mastery.tavern_reputation_bps,
            mastered_dishes_mask: self.culinary_mastery.mastered_dishes_mask,
            sessions_completed_total: self.culinary_mastery.sessions_completed_total,
            divine_dishes_total: self.culinary_mastery.divine_dishes_total,
            copper_earned_total: self.culinary_mastery.copper_earned_total,
            last_sensory_score: self.culinary_mastery.last_sensory_score,
            last_grade: self.culinary_mastery.last_grade as u8,
            gastronomy_raw_stock: self.gastronomy.raw_stock.to_vec(),
            gastronomy_freshness_bps: self.gastronomy.freshness_bps.to_vec(),
            gastronomy_dish_stock: self.gastronomy.dish_stock.to_vec(),
            gastronomy_dishes_cooked_total: self.gastronomy.dishes_cooked_total,
            gastronomy_dishes_served_total: self.gastronomy.dishes_served_total,
            gastronomy_guild_kitchen_copper: self.gastronomy.guild_kitchen_copper,
            gastronomy_player_culinary_rank: self.gastronomy.player_culinary_rank,
        };

        let companions = SavedCompanionSquad {
            members: self
                .companion_squad
                .members
                .iter()
                .map(|m| SavedCompanionMember {
                    id: m.id as u8,
                    recruited: m.recruited,
                    x_mm: m.x_mm,
                    z_mm: m.z_mm,
                    yaw_u16: m.yaw_u16,
                    hp: m.hp,
                    qi: m.qi,
                    affinity_bps: m.affinity_bps,
                    combo_cooldown_ticks: m.combo_cooldown_ticks,
                    region: m.region as u8,
                })
                .collect(),
            order: self.companion_squad.order as u8,
            combos_executed_total: self.companion_squad.combos_executed_total,
            total_combo_damage: self.companion_squad.total_combo_damage,
            region_syncs_total: self.companion_squad.region_syncs_total,
            banter_count: self.companion_squad.banter_count,
            aegis_safe_steps: self.companion_squad.aegis_safe_steps,
        };

        let story = SavedStoryLedger {
            resolved_encounters_mask: self.story_ledger.resolved_encounters_mask,
            total_reputation_delta: self.story_ledger.total_reputation_delta,
            choices_made_total: self.story_ledger.choices_made_total,
            last_encounter_id: self.story_ledger.last_encounter_id,
            last_choice_idx: self.story_ledger.last_choice_idx,
            last_outcome_code: self.story_ledger.last_outcome as u8,
            outcome_flags_mask: self.story_ledger.outcome_flags_mask,
            biopic_current_act: self.biopic.current_act as u8,
            biopic_frontiers_conquered_mask: self.biopic.frontiers_conquered_mask,
            biopic_vaults_raided_mask: self.biopic.vaults_raided_mask,
            biopic_cookers_owned_mask: self.biopic.cookers_owned_mask,
            biopic_tricks_learned_mask: self.biopic.tricks_learned_mask,
            biopic_reputation_fame: self.biopic.reputation_fame,
            biopic_married_to_spouse: self.biopic.married_to_spouse,
            biopic_decadent_banquet_won: self.biopic.decadent_banquet_won,
            biopic_duree_depth_bps: self.biopic.duree_depth_bps,
        };

        let raids = SavedRaidsState {
            active_legend_boss: self.wuxia_gauntlet.active_idx.map(|i| i as u8),
            legend_defeated_mask: self.wuxia_gauntlet.defeated_mask,
            legend_duels_cleared: self.wuxia_gauntlet.total_duels_cleared,
            legend_boss_hp: self.wuxia_gauntlet.bosses.iter().map(|b| b.hp).collect(),
            legend_boss_poise: self.wuxia_gauntlet.bosses.iter().map(|b| b.poise).collect(),
            legend_boss_phase: self.wuxia_gauntlet.bosses.iter().map(|b| b.phase).collect(),
            legend_boss_engaged: self
                .wuxia_gauntlet
                .bosses
                .iter()
                .map(|b| b.engaged)
                .collect(),
            legend_boss_clears: self
                .wuxia_gauntlet
                .bosses
                .iter()
                .map(|b| b.clears)
                .collect(),
            act_focus_bps: self.wuxia_gauntlet.act.focus_bps,
            act_perfect_deflects_total: self.wuxia_gauntlet.act.perfect_deflects_total,
            act_mikiri_counters_total: self.wuxia_gauntlet.act.mikiri_counters_total,
            act_sweep_vaults_total: self.wuxia_gauntlet.act.sweep_vaults_total,
            act_shadow_clones_total: self.wuxia_gauntlet.act.shadow_clones_total,
            act_see_throughs_total: self.wuxia_gauntlet.act.see_throughs_total,
            act_deathblows_total: self.wuxia_gauntlet.act.deathblows_total,
            active_lair: self.squads_lairs.active_lair,
            lairs_awakened_mask: self.squads_lairs.lairs_awakened_mask,
            total_squad_kills: self.squads_lairs.total_squad_kills,
            total_shields_broken: self.squads_lairs.total_shields_broken,
            total_cover_destroyed: self.squads_lairs.total_cover_destroyed,
            guard_hp: self.squads_lairs.guards.iter().map(|g| g.hp).collect(),
            guard_awake: self.squads_lairs.guards.iter().map(|g| g.awake).collect(),
            cover_broken: self.squads_lairs.cover.iter().map(|c| c.broken).collect(),
            citadel_floor: self.citadel_raid.current_floor,
            citadel_barred_gate_loop_open: self.citadel_raid.barred_gate_loop_open,
            citadel_secret_tomb_portal_open: self.citadel_raid.secret_tomb_portal_open,
            citadel_set_pieces_collected: self.citadel_raid.set_pieces_collected,
            citadel_balconies_shattered_total: self.citadel_raid.balconies_shattered_total,
            citadel_shortcuts_used_total: self.citadel_raid.shortcuts_used_total,
            citadel_vaults_looted_total: self.citadel_raid.vaults_looted_total,
            citadel_balcony_hp: self.citadel_raid.balconies.iter().map(|b| b.hp).collect(),
            citadel_balcony_collapsed: self
                .citadel_raid
                .balconies
                .iter()
                .map(|b| b.collapsed)
                .collect(),
            citadel_shortcut_unlocked: self
                .citadel_raid
                .shortcuts
                .iter()
                .map(|s| s.unlocked)
                .collect(),
            citadel_chest_opened: self.citadel_raid.chests.iter().map(|c| c.opened).collect(),
            citadel_boss_hp: self.citadel_raid.iron_pagoda_boss.hp,
            citadel_boss_posture: self.citadel_raid.iron_pagoda_boss.posture,
            citadel_boss_phase: self.citadel_raid.iron_pagoda_boss.phase,
            citadel_boss_awakened: self.citadel_raid.iron_pagoda_boss.awakened,
            citadel_boss_defeated: self.citadel_raid.iron_pagoda_boss.defeated,
            transit_escorts_completed: self.empire_transit.escorts_completed,
            transit_escort_ambushes_repelled: self.empire_transit.escort_ambushes_repelled,
            transit_escort_rewards_wen: self.empire_transit.escort_rewards_wen,
            transit_arbitrage_trades_completed: self.empire_transit.arbitrage_trades_completed,
            transit_arbitrage_profit_wen: self.empire_transit.arbitrage_profit_wen,
            transit_convoy_passages_taken: self.empire_transit.convoy_passages_taken,
        };

        let lc = &self.living_campaign;
        let living_campaign = SavedLivingCampaign {
            campaign_tick: lc.biopic.tick,
            current_region: lc.biopic.current_region,
            completed_chapters_mask: lc.biopic.completed_chapters_mask,
            visited_regions_mask: lc.biopic.visited_regions_mask,
            total_copper_wen: lc.biopic.total_copper_wen,
            total_reputation: lc.biopic.total_reputation,
            heirlooms_unlocked_mask: lc.biopic.heirlooms_unlocked_mask,
            actions_accepted: lc.biopic.actions_accepted,
            chapters: lc
                .biopic
                .chapters
                .iter()
                .map(|ch| SavedCampaignChapter {
                    started: ch.started,
                    completed: ch.completed,
                    objective_counts: ch.objective_counts,
                    completed_tick: ch.completed_tick,
                })
                .collect(),
            crisis_tick: lc.crisis.tick,
            imperial_granary_grain: lc.crisis.imperial_granary_grain,
            player_caravan_grain: lc.crisis.player_caravan_grain,
            imperial_salt_depot: lc.crisis.imperial_salt_depot,
            player_caravan_salt: lc.crisis.player_caravan_salt,
            imperial_relief_treasury_wen: lc.crisis.imperial_relief_treasury_wen,
            escrowed_contract_wen: lc.crisis.escrowed_contract_wen,
            player_copper_wen: lc.crisis.player_copper_wen,
            initial_total_grain_units: lc.crisis.initial_total_grain_units,
            initial_total_salt_units: lc.crisis.initial_total_salt_units,
            initial_total_copper_wen: lc.crisis.initial_total_copper_wen,
            next_contract_id: lc.crisis.next_contract_id,
            crises_triggered_total: lc.crisis.crises_triggered_total,
            crises_resolved_total: lc.crisis.crises_resolved_total,
            propagation_events_total: lc.crisis.propagation_events_total,
            circuits: lc
                .crisis
                .circuits
                .iter()
                .map(|c| SavedCircuitCrisisNode {
                    circuit_id: c.circuit_id,
                    active_crisis: c.active_crisis.map(|k| k as u8),
                    severity_bps: c.severity_bps,
                    price_mult_bps: c.price_mult_bps,
                    convoy_delay_ticks: c.convoy_delay_ticks,
                    grain_deficit_units: c.grain_deficit_units,
                    grain_stock_units: c.grain_stock_units,
                    grain_delivered_relief: c.grain_delivered_relief,
                    salt_stock_units: c.salt_stock_units,
                    smuggler_hoard_salt: c.smuggler_hoard_salt,
                    salt_delivered_relief: c.salt_delivered_relief,
                    smuggling_arrests_done: c.smuggling_arrests_done,
                    ever_affected: c.ever_affected,
                    resolved_count: c.resolved_count,
                    active_contract: c.active_contract.map(|ct| SavedCircuitReliefContract {
                        contract_id: ct.contract_id,
                        circuit_id: ct.circuit_id,
                        crisis_kind: ct.crisis_kind as u8,
                        required_grain_units: ct.required_grain_units,
                        required_salt_units: ct.required_salt_units,
                        required_arrests: ct.required_arrests,
                        escrow_total_wen: ct.escrow_total_wen,
                        escrow_remaining_wen: ct.escrow_remaining_wen,
                        resolved: ct.resolved,
                    }),
                })
                .collect(),
            ticks_elapsed: lc.ticks_elapsed,
            last_propagation_tick: lc.last_propagation_tick,
            auto_crisis_seed_cursor: lc.auto_crisis_seed_cursor,
        };

        let ob = &self.outer_bosses_crypts;
        let outer_bosses = SavedOuterBossesCrypts {
            active_boss_idx: ob.active_boss_idx,
            active_crypt_idx: ob.active_crypt_idx,
            active_crypt_room_idx: ob.active_crypt_room_idx,
            return_x_mm: ob.return_x_mm,
            return_z_mm: ob.return_z_mm,
            return_elev_mm: ob.return_elev_mm,
            bosses_defeated_mask: ob.bosses_defeated_mask,
            crypts_discovered_mask: ob.crypts_discovered_mask,
            crypts_cleared_mask: ob.crypts_cleared_mask,
            total_outer_boss_kills: ob.total_outer_boss_kills,
            total_crypt_clears: ob.total_crypt_clears,
            total_crypt_props_broken: ob.total_crypt_props_broken,
            boss_hp: ob.bosses.iter().map(|b| b.hp).collect(),
            boss_poise: ob.bosses.iter().map(|b| b.poise).collect(),
            boss_phase: ob.bosses.iter().map(|b| b.phase).collect(),
            boss_engaged: ob.bosses.iter().map(|b| b.engaged).collect(),
            boss_defeated: ob.bosses.iter().map(|b| b.defeated).collect(),
            crypt_discovered: ob.crypts.iter().map(|c| c.discovered).collect(),
            crypt_cleared: ob.crypts.iter().map(|c| c.cleared).collect(),
            crypt_rooms_cleared_mask: ob.crypts.iter().map(|c| c.rooms_cleared_mask).collect(),
            crypt_props_broken_count: ob.crypts.iter().map(|c| c.props_broken_count).collect(),
        };

        let ne = &self.narrative_exam;
        let narrative_exam = SavedNarrativeExam {
            passed_invariants_mask: ne.passed_invariants_mask,
            latest_score_bps: ne.latest_score_bps,
            best_score_bps: ne.best_score_bps,
            exams_completed: ne.exams_completed,
            reputation_awarded_total: ne.reputation_awarded_total,
            stipend_awarded_wen: ne.stipend_awarded_wen,
            venues_completed_mask: ne.venues_completed_mask,
            title_rank: ne.title_rank,
            last_exam_tick: ne.last_exam_tick,
            last_venue: ne.last_venue,
            last_exam_hash_lo: ne.last_exam_hash_lo,
        };

        base.world_v2 = Some(WorldSaveSnapshot {
            world_state_hash_hex: self.state_hash().to_string(),
            rng: self.rng.clone(),
            world,
            player,
            tomb,
            bounties,
            banquet,
            culinary,
            companions,
            story,
            raids,
            living_campaign,
            outer_bosses,
            narrative_exam,
        });
        base
    }

    /// Validates a v2 full-world snapshot without mutating `self`.
    pub fn validate_world_save_v2(&self, snap: &SaveSnapshot) -> Result<(), &'static str> {
        if snap.format_version != SAVE_FORMAT_VERSION_V2 {
            return Err("存档版本不兼容");
        }
        let Some(v2) = snap.world_v2.as_ref() else {
            return Err("v2存档缺少世界数据");
        };
        if snap.world_seed != self.rng.root_seed() || v2.rng.root_seed() != self.rng.root_seed() {
            return Err("世界种子不一致");
        }
        if snap.chest_opened.len() != self.chest_opened.len() || !(1..=99).contains(&snap.raid_tier)
        {
            return Err("劫数或宝箱记录不兼容");
        }
        let saved = &snap.hero_build;
        if saved.stash_gear.len() > jianghu_core::MAX_STASH_GEAR
            || saved.spare_jades.len() > jianghu_core::MAX_SPARE_JADES
        {
            return Err("存档超出当前行囊容量");
        }
        if saved.gear.len() != self.hero_build.gear.len()
            || !self
                .hero_build
                .gear
                .iter()
                .all(|item| saved.gear.iter().any(|g| g.slot == item.slot))
            || saved.manuals.len() != self.hero_build.manuals.len()
            || !self
                .hero_build
                .manuals
                .iter()
                .all(|manual| saved.manuals.iter().any(|m| m.id == manual.id))
        {
            return Err("装备或心法记录残缺");
        }
        if !v2.world.node_harvested.is_empty()
            && v2.world.node_harvested.len() != self.node_harvested.len()
        {
            return Err("采集节点记录不兼容");
        }
        if !v2.bounties.contracts.is_empty() && v2.bounties.contracts.len() != BOUNTY_SLOT_COUNT {
            return Err("悬赏榜记录不兼容");
        }
        if !v2.companions.members.is_empty() && v2.companions.members.len() != COMPANION_COUNT {
            return Err("侠侣名册记录不兼容");
        }
        if !v2.living_campaign.chapters.is_empty()
            && v2.living_campaign.chapters.len() != CAMPAIGN_CHAPTER_COUNT
        {
            return Err("列传章节记录不兼容");
        }
        if !v2.living_campaign.circuits.is_empty()
            && v2.living_campaign.circuits.len() != SONG_CIRCUIT_TOTAL
        {
            return Err("二十三路灾情记录不兼容");
        }
        Ok(())
    }

    /// Atomically restores full deterministic world & gameplay state from a v2 snapshot.
    pub fn apply_world_save_v2(&mut self, snap: &SaveSnapshot) -> Result<(), &'static str> {
        self.validate_world_save_v2(snap)?;
        let v2 = snap.world_v2.as_ref().ok_or("v2存档缺少世界数据")?;

        // Reset transient combat/counter state cleanly before applying restored state.
        self.counter = confection::Counter::default();
        self.boss_telegraphs.clear();
        self.pending_keg_blasts.clear();
        self.projectiles.clear();
        self.skill_fields.clear();
        self.hitstop_ticks = 0;
        self.screen_shake_bps = 0;
        self.prev_trigger_held = false;
        self.prev_charge_stage = 0;
        self.deck.charging = false;
        self.deck.charge_ticks = 0;
        self.player.jump_buffer_ticks = 0;
        self.player.dash_buffer_ticks = 0;
        self.player.attack_buffer_ticks = 0;
        self.player.attack_buffer_stage = 0;
        self.player.menpai_buffer_skill = None;
        self.player.menpai_buffer_ticks = 0;
        self.player.coyote_ticks = 0;
        self.player.jumped_from_ground = false;

        // 1. Core tick, RNG cursors, hero build & raid counters
        self.tick = snap.tick;
        self.rng = v2.rng.clone();
        self.hero_build = HeroBuild::from_saved(&snap.hero_build);
        self.raid_tier = snap.raid_tier;
        self.raid_clears = snap.raid_clears;
        self.player.kills = snap.player_kills;
        self.chest_opened.clone_from_slice(&snap.chest_opened);
        self.recompute_hero_stats();

        // 2. World progress, calendar, weather, festival & deck state
        let w = &v2.world;
        self.active_region = WorldRegionId::from_u8(w.active_region);
        self.day_count = w.day_count.max(1);
        self.solar_hour_bps = w.solar_hour_bps % 10_000;
        self.daily_market_flux_bps = w.daily_market_flux_bps;
        self.crime_heat_bps = w.crime_heat_bps.clamp(0, 10_000);
        if w.node_harvested.len() == self.node_harvested.len() {
            self.node_harvested.clone_from_slice(&w.node_harvested);
        }
        self.maze_levers_pulled = w.maze_levers_pulled;
        self.pressure_plates_active = w.pressure_plates_active;
        self.signal_beacons_lit = w.signal_beacons_lit;
        self.tomb_braziers_lit = w.tomb_braziers_lit;
        self.windows_breached_total = w.windows_breached_total;
        self.keg_explosions_total = w.keg_explosions_total;
        self.activities_performed_mask = w.activities_performed_mask;
        self.menpai_cd_ticks = w.menpai_cd_ticks;
        self.deck.active_page = usize::from(w.deck_active_page) % crate::deck::PAGE_COUNT;
        self.deck.active_slot = usize::from(w.deck_active_slot) % crate::deck::OFFERINGS_PER_PAGE;
        self.deck.empowered = w.deck_empowered;
        for (dst, &src) in self.deck.cooldowns.iter_mut().zip(w.deck_cooldowns.iter()) {
            *dst = src;
        }
        self.last_local_receipt = w.last_local_receipt;
        self.counter_plated = w.counter_plated;
        self.weather.season = song_season_from_u8(w.weather_season);
        self.weather.regime = WeatherRegime::from_u8(w.weather_regime);
        self.weather.ambient_temp_c_tenths = w.weather_ambient_temp_c_tenths;
        self.weather.precip_bps = w.weather_precip_bps;
        self.weather.fog_density_bps = w.weather_fog_density_bps;
        self.weather.wetness_bps = w.weather_wetness_bps;
        self.weather.snow_cover_bps = w.weather_snow_cover_bps;
        self.weather.wind_x_bps = w.weather_wind_x_bps;
        self.weather.wind_z_bps = w.weather_wind_z_bps;
        self.weather.next_transition_ticks = w.weather_next_transition_ticks;
        self.weather.transitions_total = w.weather_transitions_total;
        self.weather.manual_override_ticks = w.weather_manual_override_ticks;

        let fest = SongFestivalId::from_u8(w.festival_active);
        self.festivals.active = fest;
        self.festivals.lantern_count = fest.sky_lantern_count();
        self.festivals.cultural_uplift_bps = fest.cultural_uplift_bps();
        self.festivals.celebrated_mask = w.festival_celebrated_mask;
        self.festivals.transitions_total = w.festival_transitions_total;
        self.festivals.manual_override_ticks = w.festival_manual_override_ticks;
        self.festivals.selected_blessing = WishBlessingKind::from_u8(w.festival_selected_blessing);
        self.festivals.wishes_launched_total = w.festival_wishes_launched_total;
        self.festivals.boat_ride.boarded_boat_idx = w.festival_boat_boarded_idx;
        self.festivals.boat_ride.ride_ticks = w.festival_boat_ride_ticks;
        self.festivals.boat_ride.rides_completed = w.festival_boat_rides_completed;
        self.festivals.west_pier = Default::default();
        self.festivals.chabaixi_player.whisk_stage = w.festival_chabaixi_stage;
        self.festivals.chabaixi_player.foam_quality_bps = w.festival_chabaixi_foam_bps;
        self.festivals.chabaixi_player.player_wins = w.festival_chabaixi_wins;
        self.festivals.chabaixi_player.tea_reputation = w.festival_chabaixi_reputation;
        self.festivals.chabaixi_player.pattern_idx = w.festival_chabaixi_pattern_idx % 4;
        self.skill_casts_total = w.skill_casts_total;
        self.reactions_triggered_total = w.reactions_triggered_total;
        self.ultimates_cast_total = w.ultimates_cast_total;
        self.boss_telegraphs_fired = w.boss_telegraphs_fired;
        self.boss_telegraphs_deflected = w.boss_telegraphs_deflected;
        self.substance_reactions_total = w.substance_reactions_total;
        self.next_id = w.next_id.max(1);

        // 3. Player spatial coordinates, facing, vitals, and gauges
        let p = &v2.player;
        self.player.x_mm = p.x_mm;
        self.player.z_mm = p.z_mm;
        self.player.elevation_mm = p.elevation_mm;
        self.player.vel_x_mm = p.vel_x_mm;
        self.player.vel_y_mm = p.vel_y_mm;
        self.player.vel_z_mm = p.vel_z_mm;
        self.player.yaw_u16 = p.yaw_u16;
        self.player.move_yaw_u16 = p.move_yaw_u16;
        self.player.floor_level = p.floor_level;
        self.player.on_rooftop = p.on_rooftop;
        self.player.air_jumps_used = p.air_jumps_used;
        self.player.hp = p.hp.clamp(1, self.player.max_hp);
        self.player.qi_x10 = p.qi_x10.clamp(0, self.player.max_qi_x10);
        self.player.rage_bps = p.rage_bps.min(super::RAGE_MAX_BPS);
        self.player.fury_ramp_stacks = p.fury_ramp_stacks;
        self.player.fury_ramp_timer = p.fury_ramp_timer;
        self.player.combo_hits = p.combo_hits;
        self.player.combo_timer = p.combo_timer;
        self.player.last_dc_count = p.last_dc_count;
        self.player.mounted_horse_idx = p
            .mounted_horse_idx
            .filter(|&i| usize::from(i) < self.horse_mounts.len());

        // 4. M34/M88 Underground Tomb-City state
        let tb = &v2.tomb;
        let site = TombSiteId::from_u8(tb.site);
        let mut restored_tomb =
            ActiveTombState::new(self.rng.root_seed(), site, tb.run_index, tb.layout_revision);
        restored_tomb.active_inside = tb.active_inside;
        restored_tomb.return_x_mm = tb.return_x_mm;
        restored_tomb.return_z_mm = tb.return_z_mm;
        restored_tomb.run_counts = tb.run_counts;
        restored_tomb.total_clears = tb.total_clears;
        restored_tomb.secret_luck_bps = tb.secret_luck_bps;
        for (puz, &solved) in restored_tomb
            .layout
            .puzzles
            .iter_mut()
            .zip(tb.puzzles_solved.iter())
        {
            puz.solved = solved;
        }
        for (gate, &opened) in restored_tomb
            .layout
            .gates
            .iter_mut()
            .zip(tb.gates_opened.iter())
        {
            gate.opened = opened;
        }
        for (ch, &opened) in restored_tomb
            .layout
            .chests
            .iter_mut()
            .zip(tb.chests_opened.iter())
        {
            ch.opened = opened;
        }
        for (m, &oct) in restored_tomb
            .layout
            .light_puzzle
            .mirrors
            .iter_mut()
            .zip(tb.mirror_octants.iter())
        {
            m.yaw_octant = oct & 7;
        }
        let _ = restored_tomb.layout.light_puzzle.evaluate_chain();
        restored_tomb.layout.light_puzzle.seal_unlocked |= tb.seal_unlocked;
        restored_tomb.layout.light_puzzle.relic_vault_claimed = tb.relic_vault_claimed;
        restored_tomb.boss.alive = tb.boss_alive;
        restored_tomb.boss.hp = tb.boss_hp.clamp(0, restored_tomb.boss.max_hp);
        restored_tomb.boss.poise = tb.boss_poise.clamp(0, restored_tomb.boss.max_poise);
        restored_tomb.boss.phase = tb.boss_phase.max(1);
        restored_tomb.boss.defeated_this_run = tb.boss_defeated_this_run;
        for (i, g) in restored_tomb.guards.iter_mut().enumerate() {
            if let Some(&alive) = tb.guards_alive.get(i) {
                g.alive = alive;
            }
            if let Some(&hp) = tb.guards_hp.get(i) {
                g.hp = hp.clamp(0, g.max_hp);
            }
        }
        self.active_tomb = restored_tomb;

        // Recompute room / indoor context & chunk window from restored coordinates
        if self.active_tomb.active_inside {
            self.player.elevation_mm = TOMB_FLOOR_Y_MM;
            self.player.is_indoors = true;
            self.player.active_building = None;
            self.player.room_name_zh = "地宫玄关 · 归墟石龛";
        } else {
            self.player.active_building = self
                .scene
                .building_containing(self.player.x_mm, self.player.z_mm)
                .map(|b| b.id);
            let (room_zh, indoors) = self.scene.room_label_at_floor(
                self.player.x_mm,
                self.player.z_mm,
                self.player.floor_level,
            );
            self.player.room_name_zh = room_zh;
            self.player.is_indoors = indoors;
        }
        self.chunk_window.update_for_local_pos(
            &self.atlas,
            self.agents.origin_chunk,
            self.player.x_mm,
            self.player.z_mm,
        );

        // 5. M95 Bounty Board
        let bb = &v2.bounties;
        if bb.contracts.len() == BOUNTY_SLOT_COUNT {
            for (slot, sc) in bb.contracts.iter().enumerate() {
                self.bounty_board.contracts[slot] = BountyContract {
                    contract_id: sc.contract_id,
                    kind: BountyKind::from_u8(sc.kind),
                    rank: BountyRank::from_u8(sc.rank),
                    target_region: WorldRegionId::from_u8(sc.target_region),
                    status: bounty_status_from_u8(sc.status),
                    progress_cur: sc.progress_cur,
                    progress_req: sc.progress_req.max(1),
                    reward_wen: sc.reward_wen,
                    reward_rep_bps: sc.reward_rep_bps,
                };
            }
            self.bounty_board.active_slot = bb
                .active_slot
                .filter(|&s| usize::from(s) < BOUNTY_SLOT_COUNT);
            self.bounty_board.next_contract_id = bb.next_contract_id.max(1);
            self.bounty_board.completed_total = bb.completed_total;
            self.bounty_board.total_bounty_wen = bb.total_bounty_wen;
            self.bounty_board.guild_reputation_bps = bb.guild_reputation_bps.min(10_000);
            self.bounty_board.board_refresh_epoch = bb.board_refresh_epoch.max(1);
        }

        // 6. M92 Banquet Tournament
        let bq = &v2.banquet;
        self.banquet_tournament.venue = BanquetVenueId::from_u8(bq.venue);
        self.banquet_tournament.phase = banquet_phase_from_u8(bq.phase);
        self.banquet_tournament.course_scores_bps = bq.course_scores_bps;
        self.banquet_tournament.last_companion_bonus_bps = bq.last_companion_bonus_bps;
        self.banquet_tournament.last_rank = banquet_rank_from_u8(bq.last_rank);
        self.banquet_tournament.last_avg_score_bps = bq.last_avg_score_bps;
        self.banquet_tournament.tournaments_completed = bq.tournaments_completed;
        self.banquet_tournament.imperial_titles_won = bq.imperial_titles_won;
        self.banquet_tournament.heirloom_bitmask = bq.heirloom_bitmask;

        // 7. M90 Culinary Mastery & M39 Gastronomy
        let cul = &v2.culinary;
        self.culinary_mastery.stage = culinary_stage_from_u8(cul.stage);
        self.culinary_mastery.active_specialty_id = cul.active_specialty_id % 6;
        self.culinary_mastery.heat_cursor_bps = cul.heat_cursor_bps.min(10_000);
        self.culinary_mastery.heat_rising = cul.heat_rising;
        self.culinary_mastery.session_freshness_bps = cul.session_freshness_bps.min(10_000);
        self.culinary_mastery.session_heat_mastery_bps = cul.session_heat_mastery_bps.min(10_000);
        self.culinary_mastery.session_plating_mastery_bps =
            cul.session_plating_mastery_bps.min(10_000);
        self.culinary_mastery.tavern_reputation_bps = cul.tavern_reputation_bps.min(10_000);
        self.culinary_mastery.mastered_dishes_mask = cul.mastered_dishes_mask;
        self.culinary_mastery.sessions_completed_total = cul.sessions_completed_total;
        self.culinary_mastery.divine_dishes_total = cul.divine_dishes_total;
        self.culinary_mastery.copper_earned_total = cul.copper_earned_total;
        self.culinary_mastery.last_sensory_score = cul.last_sensory_score;
        self.culinary_mastery.last_grade = culinary_grade_from_u8(cul.last_grade);
        if cul.gastronomy_raw_stock.len() == self.gastronomy.raw_stock.len() {
            self.gastronomy
                .raw_stock
                .copy_from_slice(&cul.gastronomy_raw_stock);
        }
        if cul.gastronomy_freshness_bps.len() == self.gastronomy.freshness_bps.len() {
            self.gastronomy
                .freshness_bps
                .copy_from_slice(&cul.gastronomy_freshness_bps);
        }
        if cul.gastronomy_dish_stock.len() == self.gastronomy.dish_stock.len() {
            self.gastronomy
                .dish_stock
                .copy_from_slice(&cul.gastronomy_dish_stock);
        }
        self.gastronomy.dishes_cooked_total = cul.gastronomy_dishes_cooked_total;
        self.gastronomy.dishes_served_total = cul.gastronomy_dishes_served_total;
        self.gastronomy.guild_kitchen_copper = cul.gastronomy_guild_kitchen_copper;
        if cul.gastronomy_player_culinary_rank > 0 {
            self.gastronomy.player_culinary_rank = cul.gastronomy_player_culinary_rank.clamp(1, 9);
        }

        // 8. M89 Companion Squad
        let cs = &v2.companions;
        if cs.members.len() == COMPANION_COUNT {
            for (i, sm) in cs.members.iter().enumerate() {
                let m = &mut self.companion_squad.members[i];
                m.id = CompanionId::from_u8(sm.id);
                m.recruited = sm.recruited;
                m.x_mm = sm.x_mm;
                m.z_mm = sm.z_mm;
                m.vx_mm = 0;
                m.vz_mm = 0;
                m.yaw_u16 = sm.yaw_u16;
                m.hp = sm.hp.clamp(1, m.max_hp);
                m.qi = sm.qi.clamp(0, m.max_qi);
                m.affinity_bps = sm.affinity_bps.min(10_000);
                m.combo_cooldown_ticks = sm.combo_cooldown_ticks;
                m.region = WorldRegionId::from_u8(sm.region);
            }
            self.companion_squad.order = SquadOrder::from_u8(cs.order);
            self.companion_squad.combos_executed_total = cs.combos_executed_total;
            self.companion_squad.total_combo_damage = cs.total_combo_damage;
            self.companion_squad.region_syncs_total = cs.region_syncs_total;
            self.companion_squad.banter_count = cs.banter_count;
            self.companion_squad.aegis_safe_steps = cs.aegis_safe_steps;
        }

        // 9. M110 Story Ledger & M41 Biopic
        let st = &v2.story;
        self.story_ledger.resolved_encounters_mask = st.resolved_encounters_mask;
        self.story_ledger.total_reputation_delta = st.total_reputation_delta;
        self.story_ledger.choices_made_total = st.choices_made_total;
        self.story_ledger.last_encounter_id = st.last_encounter_id;
        self.story_ledger.last_choice_idx = st.last_choice_idx;
        self.story_ledger.last_outcome = StoryOutcomeKind::from_u8(st.last_outcome_code);
        self.story_ledger.outcome_flags_mask = st.outcome_flags_mask;
        self.biopic.current_act = BiopicActId::from_u8(st.biopic_current_act);
        self.biopic.frontiers_conquered_mask = st.biopic_frontiers_conquered_mask;
        self.biopic.vaults_raided_mask = st.biopic_vaults_raided_mask;
        self.biopic.cookers_owned_mask = st.biopic_cookers_owned_mask;
        self.biopic.tricks_learned_mask = st.biopic_tricks_learned_mask;
        self.biopic.reputation_fame = st.biopic_reputation_fame;
        self.biopic.married_to_spouse = st.biopic_married_to_spouse;
        self.biopic.decadent_banquet_won = st.biopic_decadent_banquet_won;
        self.biopic.duree_depth_bps = st.biopic_duree_depth_bps;

        // 10. M80 / M81 / M83 / M73 Raids & Transit counters
        let rd = &v2.raids;
        self.wuxia_gauntlet.active_idx = rd
            .active_legend_boss
            .map(usize::from)
            .filter(|&i| i < self.wuxia_gauntlet.bosses.len());
        self.wuxia_gauntlet.defeated_mask = rd.legend_defeated_mask;
        self.wuxia_gauntlet.total_duels_cleared = rd.legend_duels_cleared;
        for (i, b) in self.wuxia_gauntlet.bosses.iter_mut().enumerate() {
            if let Some(&hp) = rd.legend_boss_hp.get(i) {
                b.hp = hp.clamp(0, b.max_hp);
            }
            if let Some(&poise) = rd.legend_boss_poise.get(i) {
                b.poise = poise.clamp(0, b.max_poise);
            }
            if let Some(&phase) = rd.legend_boss_phase.get(i) {
                b.phase = phase.max(1);
            }
            if let Some(&eng) = rd.legend_boss_engaged.get(i) {
                b.engaged = eng;
            }
            if let Some(&clears) = rd.legend_boss_clears.get(i) {
                b.clears = clears;
                b.defeated_once = clears > 0 || (rd.legend_defeated_mask & (1u8 << i)) != 0;
            }
        }
        self.wuxia_gauntlet.act.focus_bps = rd.act_focus_bps.min(30_000);
        self.wuxia_gauntlet.act.perfect_deflects_total = rd.act_perfect_deflects_total;
        self.wuxia_gauntlet.act.mikiri_counters_total = rd.act_mikiri_counters_total;
        self.wuxia_gauntlet.act.sweep_vaults_total = rd.act_sweep_vaults_total;
        self.wuxia_gauntlet.act.shadow_clones_total = rd.act_shadow_clones_total;
        self.wuxia_gauntlet.act.see_throughs_total = rd.act_see_throughs_total;
        self.wuxia_gauntlet.act.deathblows_total = rd.act_deathblows_total;

        self.squads_lairs.active_lair = rd.active_lair;
        self.squads_lairs.lairs_awakened_mask = rd.lairs_awakened_mask;
        self.squads_lairs.total_squad_kills = rd.total_squad_kills;
        self.squads_lairs.total_shields_broken = rd.total_shields_broken;
        self.squads_lairs.total_cover_destroyed = rd.total_cover_destroyed;
        for (i, g) in self.squads_lairs.guards.iter_mut().enumerate() {
            if let Some(&hp) = rd.guard_hp.get(i) {
                g.hp = hp.clamp(0, g.max_hp);
            }
            if let Some(&awake) = rd.guard_awake.get(i) {
                g.awake = awake;
            }
        }
        for (i, c) in self.squads_lairs.cover.iter_mut().enumerate() {
            if let Some(&broken) = rd.cover_broken.get(i) {
                c.broken = broken;
                if broken {
                    c.hp = 0;
                }
            }
        }

        self.citadel_raid.current_floor = rd.citadel_floor;
        self.citadel_raid.barred_gate_loop_open = rd.citadel_barred_gate_loop_open;
        self.citadel_raid.secret_tomb_portal_open = rd.citadel_secret_tomb_portal_open;
        self.citadel_raid.set_pieces_collected = rd.citadel_set_pieces_collected.min(3);
        self.citadel_raid.balconies_shattered_total = rd.citadel_balconies_shattered_total;
        self.citadel_raid.shortcuts_used_total = rd.citadel_shortcuts_used_total;
        self.citadel_raid.vaults_looted_total = rd.citadel_vaults_looted_total;
        for (i, b) in self.citadel_raid.balconies.iter_mut().enumerate() {
            if let Some(&hp) = rd.citadel_balcony_hp.get(i) {
                b.hp = hp.clamp(0, b.max_hp);
            }
            if let Some(&col) = rd.citadel_balcony_collapsed.get(i) {
                b.collapsed = col;
            }
        }
        for (i, s) in self.citadel_raid.shortcuts.iter_mut().enumerate() {
            if let Some(&unl) = rd.citadel_shortcut_unlocked.get(i) {
                s.unlocked = unl;
            }
        }
        for (i, c) in self.citadel_raid.chests.iter_mut().enumerate() {
            if let Some(&op) = rd.citadel_chest_opened.get(i) {
                c.opened = op;
            }
        }
        if rd.citadel_boss_hp > 0 || rd.citadel_boss_defeated {
            self.citadel_raid.iron_pagoda_boss.hp = rd
                .citadel_boss_hp
                .clamp(0, self.citadel_raid.iron_pagoda_boss.max_hp);
            self.citadel_raid.iron_pagoda_boss.posture = rd
                .citadel_boss_posture
                .clamp(0, self.citadel_raid.iron_pagoda_boss.max_posture);
            self.citadel_raid.iron_pagoda_boss.phase = rd.citadel_boss_phase.clamp(1, 3);
            self.citadel_raid.iron_pagoda_boss.awakened = rd.citadel_boss_awakened;
            self.citadel_raid.iron_pagoda_boss.defeated = rd.citadel_boss_defeated;
        }
        self.empire_transit.escorts_completed = rd.transit_escorts_completed;
        self.empire_transit.escort_ambushes_repelled = rd.transit_escort_ambushes_repelled;
        self.empire_transit.escort_rewards_wen = rd.transit_escort_rewards_wen;
        self.empire_transit.arbitrage_trades_completed = rd.transit_arbitrage_trades_completed;
        self.empire_transit.arbitrage_profit_wen = rd.transit_arbitrage_profit_wen;
        self.empire_transit.convoy_passages_taken = rd.transit_convoy_passages_taken;

        // 11. M105 Living Campaign (preserving exact mass/coin conservation pools)
        let slc = &v2.living_campaign;
        if slc.chapters.len() == CAMPAIGN_CHAPTER_COUNT {
            self.living_campaign.biopic.tick = slc.campaign_tick;
            self.living_campaign.biopic.current_region = slc.current_region;
            self.living_campaign.biopic.completed_chapters_mask = slc.completed_chapters_mask;
            self.living_campaign.biopic.visited_regions_mask = slc.visited_regions_mask;
            self.living_campaign.biopic.total_copper_wen = slc.total_copper_wen;
            self.living_campaign.biopic.total_reputation = slc.total_reputation;
            self.living_campaign.biopic.heirlooms_unlocked_mask = slc.heirlooms_unlocked_mask;
            self.living_campaign.biopic.actions_accepted = slc.actions_accepted;
            for (dst, src) in self
                .living_campaign
                .biopic
                .chapters
                .iter_mut()
                .zip(slc.chapters.iter())
            {
                dst.started = src.started;
                dst.completed = src.completed;
                dst.objective_counts = src.objective_counts;
                dst.completed_tick = src.completed_tick;
            }
        }
        if slc.circuits.len() == SONG_CIRCUIT_TOTAL {
            self.living_campaign.crisis.tick = slc.crisis_tick;
            self.living_campaign.crisis.imperial_granary_grain = slc.imperial_granary_grain;
            self.living_campaign.crisis.player_caravan_grain = slc.player_caravan_grain;
            self.living_campaign.crisis.imperial_salt_depot = slc.imperial_salt_depot;
            self.living_campaign.crisis.player_caravan_salt = slc.player_caravan_salt;
            self.living_campaign.crisis.imperial_relief_treasury_wen =
                slc.imperial_relief_treasury_wen;
            self.living_campaign.crisis.escrowed_contract_wen = slc.escrowed_contract_wen;
            self.living_campaign.crisis.player_copper_wen = slc.player_copper_wen;
            self.living_campaign.crisis.initial_total_grain_units = slc.initial_total_grain_units;
            self.living_campaign.crisis.initial_total_salt_units = slc.initial_total_salt_units;
            self.living_campaign.crisis.initial_total_copper_wen = slc.initial_total_copper_wen;
            self.living_campaign.crisis.next_contract_id = slc.next_contract_id.max(1);
            self.living_campaign.crisis.crises_triggered_total = slc.crises_triggered_total;
            self.living_campaign.crisis.crises_resolved_total = slc.crises_resolved_total;
            self.living_campaign.crisis.propagation_events_total = slc.propagation_events_total;
            for (dst, src) in self
                .living_campaign
                .crisis
                .circuits
                .iter_mut()
                .zip(slc.circuits.iter())
            {
                dst.circuit_id = src.circuit_id;
                dst.active_crisis = src.active_crisis.map(crisis_kind_from_u8);
                dst.severity_bps = src.severity_bps.min(10_000);
                dst.price_mult_bps = src.price_mult_bps.max(10_000);
                dst.convoy_delay_ticks = src.convoy_delay_ticks;
                dst.grain_deficit_units = src.grain_deficit_units;
                dst.grain_stock_units = src.grain_stock_units;
                dst.grain_delivered_relief = src.grain_delivered_relief;
                dst.salt_stock_units = src.salt_stock_units;
                dst.smuggler_hoard_salt = src.smuggler_hoard_salt;
                dst.salt_delivered_relief = src.salt_delivered_relief;
                dst.smuggling_arrests_done = src.smuggling_arrests_done;
                dst.ever_affected = src.ever_affected;
                dst.resolved_count = src.resolved_count;
                dst.active_contract =
                    src.active_contract
                        .as_ref()
                        .map(|ct| CircuitReliefContract {
                            contract_id: ct.contract_id,
                            circuit_id: ct.circuit_id,
                            crisis_kind: crisis_kind_from_u8(ct.crisis_kind),
                            required_grain_units: ct.required_grain_units,
                            required_salt_units: ct.required_salt_units,
                            required_arrests: ct.required_arrests,
                            escrow_total_wen: ct.escrow_total_wen,
                            escrow_remaining_wen: ct.escrow_remaining_wen,
                            resolved: ct.resolved,
                        });
            }
        }
        self.living_campaign.ticks_elapsed = slc.ticks_elapsed;
        self.living_campaign.last_propagation_tick = slc.last_propagation_tick;
        self.living_campaign.auto_crisis_seed_cursor = slc.auto_crisis_seed_cursor;

        // 12. M106 Outer Wave 4–5B Bosses & Secret Crypts
        let sob = &v2.outer_bosses;
        self.outer_bosses_crypts.active_boss_idx = sob
            .active_boss_idx
            .filter(|&i| usize::from(i) < self.outer_bosses_crypts.bosses.len());
        self.outer_bosses_crypts.active_crypt_idx = sob
            .active_crypt_idx
            .filter(|&i| usize::from(i) < self.outer_bosses_crypts.crypts.len());
        self.outer_bosses_crypts.active_crypt_room_idx = sob.active_crypt_room_idx;
        self.outer_bosses_crypts.return_x_mm = sob.return_x_mm;
        self.outer_bosses_crypts.return_z_mm = sob.return_z_mm;
        self.outer_bosses_crypts.return_elev_mm = sob.return_elev_mm;
        self.outer_bosses_crypts.bosses_defeated_mask = sob.bosses_defeated_mask;
        self.outer_bosses_crypts.crypts_discovered_mask = sob.crypts_discovered_mask;
        self.outer_bosses_crypts.crypts_cleared_mask = sob.crypts_cleared_mask;
        self.outer_bosses_crypts.total_outer_boss_kills = sob.total_outer_boss_kills;
        self.outer_bosses_crypts.total_crypt_clears = sob.total_crypt_clears;
        self.outer_bosses_crypts.total_crypt_props_broken = sob.total_crypt_props_broken;
        for (i, b) in self.outer_bosses_crypts.bosses.iter_mut().enumerate() {
            if let Some(&hp) = sob.boss_hp.get(i) {
                b.hp = hp.clamp(0, b.max_hp);
            }
            if let Some(&poise) = sob.boss_poise.get(i) {
                b.poise = poise.clamp(0, b.max_poise);
            }
            if let Some(&phase) = sob.boss_phase.get(i) {
                b.phase = phase.clamp(1, b.max_phases);
            }
            if let Some(&eng) = sob.boss_engaged.get(i) {
                b.engaged = eng;
            }
            if let Some(&def) = sob.boss_defeated.get(i) {
                b.defeated = def;
            }
        }
        for (i, c) in self.outer_bosses_crypts.crypts.iter_mut().enumerate() {
            if let Some(&disc) = sob.crypt_discovered.get(i) {
                c.discovered = disc;
            }
            if let Some(&clr) = sob.crypt_cleared.get(i) {
                c.cleared = clr;
            }
            if let Some(&mask) = sob.crypt_rooms_cleared_mask.get(i) {
                c.rooms_cleared_mask = mask;
            }
            if let Some(&broken) = sob.crypt_props_broken_count.get(i) {
                c.props_broken_count = broken.min(c.total_props);
            }
        }

        // 13. M49 Imperial Academy & Narrative Examination State
        let sne = &v2.narrative_exam;
        self.narrative_exam = super::NarrativeExam {
            passed_invariants_mask: sne.passed_invariants_mask,
            latest_score_bps: sne.latest_score_bps.min(10_000),
            best_score_bps: sne.best_score_bps.min(10_000),
            exams_completed: sne.exams_completed,
            reputation_awarded_total: sne.reputation_awarded_total,
            stipend_awarded_wen: sne.stipend_awarded_wen,
            venues_completed_mask: sne.venues_completed_mask & 0x0F,
            title_rank: sne.title_rank.min(3),
            last_exam_tick: sne.last_exam_tick,
            last_venue: sne.last_venue % 4,
            last_exam_hash_lo: sne.last_exam_hash_lo,
        };

        // 14. Wave U2/U5 transient V2 physics, PARITY-4 AI, destructibles, and acoustic state reset
        //     so reloading never leaks pre-load blade velocities, delay buffers, shattered props,
        //     or VFX/acoustic events from an abandoned timeline (zero impact on legacy V2=false).
        self.combat_physics_v2 = super::CombatPhysicsV2State::new();
        self.parity_ai_v2 = super::ParityAiRoster16::new();
        self.destructibles_v2 = super::DestructibleBubble192::empty();
        self.destructibles_v2_snap = super::SimDestructibleSnapshot::default();
        self.destructible_break_events_v2.clear();
        self.destructible_break_history.clear();
        self.acoustic_combat_events_v2.clear();
        self.pending_validated_cmd = None;
        if self.combat_physics_v2_enabled {
            self.combat_physics_v2.snapshot.enabled = true;
            self.elevation_datum_receipts_v2 =
                super::combat_physics::compute_elevation_datum_receipts(&self.scene);
            self.combat_physics_v2.snapshot.elevation_datum_hash =
                super::combat_physics::fold_elevation_datum_hash(&self.elevation_datum_receipts_v2);
            self.acoustic_router_v2 = self.build_acoustic_router_from_scene();
            self.sync_destructibles_v2_from_scene();
        } else {
            self.elevation_datum_receipts_v2.clear();
            self.acoustic_router_v2 = crate::living_campaign::AcousticOcclusionRouter::new();
        }

        self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.86);
        self.push_log(
            format!(
                "【已读入世界存档 v2】{} · 第{}日 {} · 历{}刻 · 破关 {}",
                self.active_region.name_zh(),
                self.day_count,
                self.solar_shichen_zh(),
                self.tick,
                self.raid_clears
            ),
            [0.56, 0.92, 0.84],
        );
        Ok(())
    }

    /// Clean file-helper API writing a full v2 world snapshot atomically to `path`.
    pub fn save_v2_to_path(&self, path: &Path) -> Result<SaveSnapshot, String> {
        let snap = self.export_world_save_v2();
        snap.write_to_path(path)?;
        Ok(snap)
    }

    /// Clean file-helper API loading a v1 or v2 snapshot from `path` into `self`.
    pub fn load_from_path(&mut self, path: &Path) -> Result<SaveSnapshot, String> {
        let snap = SaveSnapshot::read_from_path(path)?;
        self.apply_save_snapshot(&snap).map_err(str::to_owned)?;
        Ok(snap)
    }
}

// ============================================================================
// Wave U5 (`LWR-12`) — 16-Shard BLAKE3 Merkle WorldSaveSnapshot Soak & 7/7 Tamper Quarantine
// ============================================================================

/// Fixed shard count for parallelizable, incrementally-verifiable 100k+ resident saves.
pub const MERKLE_SHARD_COUNT: usize = 16;
/// Canonical soak population per shard (`16 × 6,400 = 102,400` residents).
pub const MERKLE_SOAK_RESIDENTS_PER_SHARD: usize = 6_400;
/// Exact fixed byte width per packed resident record (zero-`unsafe` little-endian encoding).
pub const MERKLE_SHARD_RECORD_BYTES: usize = 32;
/// Magic bytes identifying a 16-shard BLAKE3 Merkle Song archive.
pub const MERKLE_ARCHIVE_MAGIC: [u8; 8] = *b"SLSAVE16";
/// Supported archive schema version.
pub const MERKLE_ARCHIVE_VERSION: u16 = 2;

/// Compact 32-byte deterministic resident record serialized into 16 BLAKE3-verified shards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactShardResident {
    pub agent_id: u32,
    pub region_id: u8,
    pub faction: u8,
    pub tier: u8,
    pub flags: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub hp: i16,
    pub max_hp: i16,
    pub copper_wen: u32,
    pub reputation: i32,
    pub seed_mix: u32,
}

impl CompactShardResident {
    #[inline]
    pub fn write_le_bytes(&self, dst: &mut [u8; MERKLE_SHARD_RECORD_BYTES]) {
        dst[0..4].copy_from_slice(&self.agent_id.to_le_bytes());
        dst[4] = self.region_id;
        dst[5] = self.faction;
        dst[6] = self.tier;
        dst[7] = self.flags;
        dst[8..12].copy_from_slice(&self.x_mm.to_le_bytes());
        dst[12..16].copy_from_slice(&self.z_mm.to_le_bytes());
        dst[16..18].copy_from_slice(&self.hp.to_le_bytes());
        dst[18..20].copy_from_slice(&self.max_hp.to_le_bytes());
        dst[20..24].copy_from_slice(&self.copper_wen.to_le_bytes());
        dst[24..28].copy_from_slice(&self.reputation.to_le_bytes());
        dst[28..32].copy_from_slice(&self.seed_mix.to_le_bytes());
    }
}

/// One integrity-checked resident shard (`6,400 × 32 B = 204.8 KiB` in 102.4k soak).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MerkleSaveShard {
    pub shard_id: u8,
    pub resident_count: u32,
    pub payload: Vec<u8>,
    pub leaf_hash: StateHash,
}

/// 16-shard `BLAKE3` Merkle archive guaranteeing atomic load-or-quarantine integrity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MerkleSaveArchive {
    pub magic: [u8; 8],
    pub format_version: u16,
    pub world_tick: u64,
    pub total_residents: u32,
    pub header_hash: StateHash,
    pub shard_hashes: [StateHash; MERKLE_SHARD_COUNT],
    pub merkle_root: StateHash,
    pub shards: Vec<MerkleSaveShard>,
}

/// Distinct tamper/corruption classes rejected atomically during shard Merkle verification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MerkleTamperError {
    BadMagicHeader,
    UnsupportedVersion(u16),
    HeaderHashMismatch,
    ShardCountMismatch(usize),
    ShardIndexOrderMismatch {
        expected: u8,
        actual: u8,
    },
    ShardPayloadLengthMismatch {
        shard_id: u8,
        expected_bytes: usize,
        actual_bytes: usize,
    },
    ShardLeafHashMismatch(u8),
    MerkleRootMismatch,
}

#[inline]
fn hash_merkle_header(
    magic: [u8; 8],
    format_version: u16,
    world_tick: u64,
    total_residents: u32,
) -> StateHash {
    let mut h = StateHash::builder();
    h.bytes(b"jianghu.merkle.header.v2")
        .bytes(&magic)
        .u32(u32::from(format_version))
        .u64(world_tick)
        .u32(total_residents);
    h.finish()
}

#[inline]
fn hash_merkle_shard(shard_id: u8, resident_count: u32, payload: &[u8]) -> StateHash {
    let mut h = StateHash::builder();
    h.bytes(b"jianghu.merkle.shard.v2")
        .u8(shard_id)
        .u32(resident_count)
        .bytes(payload);
    h.finish()
}

#[inline]
fn hash_merkle_pair(level: u8, left: StateHash, right: StateHash) -> StateHash {
    let mut h = StateHash::builder();
    h.bytes(b"jianghu.merkle.node.v2")
        .u8(level)
        .bytes(&left.0)
        .bytes(&right.0);
    h.finish()
}

#[inline]
fn compute_merkle_root(
    header_hash: StateHash,
    shard_hashes: &[StateHash; MERKLE_SHARD_COUNT],
) -> StateHash {
    let mut lvl1 = [StateHash([0u8; 32]); 8];
    for (i, slot) in lvl1.iter_mut().enumerate() {
        *slot = hash_merkle_pair(1, shard_hashes[i * 2], shard_hashes[i * 2 + 1]);
    }
    let mut lvl2 = [StateHash([0u8; 32]); 4];
    for (i, slot) in lvl2.iter_mut().enumerate() {
        *slot = hash_merkle_pair(2, lvl1[i * 2], lvl1[i * 2 + 1]);
    }
    let lvl3_0 = hash_merkle_pair(3, lvl2[0], lvl2[1]);
    let lvl3_1 = hash_merkle_pair(3, lvl2[2], lvl2[3]);
    let tree_root = hash_merkle_pair(4, lvl3_0, lvl3_1);
    hash_merkle_pair(5, header_hash, tree_root)
}

/// Pack `residents` into `16` deterministic shards and seal with a 5-level `BLAKE3` Merkle tree.
#[must_use]
pub fn build_sharded_merkle_save(
    world_tick: u64,
    residents: &[CompactShardResident],
) -> MerkleSaveArchive {
    let total_residents = residents.len() as u32;
    let base_chunk = residents.len() / MERKLE_SHARD_COUNT;
    let rem = residents.len() % MERKLE_SHARD_COUNT;

    let mut shards = Vec::with_capacity(MERKLE_SHARD_COUNT);
    let mut shard_hashes = [StateHash([0u8; 32]); MERKLE_SHARD_COUNT];
    let mut offset = 0usize;

    for (sid, sh_hash) in shard_hashes.iter_mut().enumerate() {
        let count = base_chunk + usize::from(sid < rem);
        let slice = &residents[offset..(offset + count)];
        offset += count;
        let mut payload = vec![0u8; count * MERKLE_SHARD_RECORD_BYTES];
        for (idx, res) in slice.iter().enumerate() {
            let start = idx * MERKLE_SHARD_RECORD_BYTES;
            let mut rec = [0u8; MERKLE_SHARD_RECORD_BYTES];
            res.write_le_bytes(&mut rec);
            payload[start..(start + MERKLE_SHARD_RECORD_BYTES)].copy_from_slice(&rec);
        }
        let leaf_hash = hash_merkle_shard(sid as u8, count as u32, &payload);
        *sh_hash = leaf_hash;
        shards.push(MerkleSaveShard {
            shard_id: sid as u8,
            resident_count: count as u32,
            payload,
            leaf_hash,
        });
    }

    let header_hash = hash_merkle_header(
        MERKLE_ARCHIVE_MAGIC,
        MERKLE_ARCHIVE_VERSION,
        world_tick,
        total_residents,
    );
    let merkle_root = compute_merkle_root(header_hash, &shard_hashes);

    MerkleSaveArchive {
        magic: MERKLE_ARCHIVE_MAGIC,
        format_version: MERKLE_ARCHIVE_VERSION,
        world_tick,
        total_residents,
        header_hash,
        shard_hashes,
        merkle_root,
        shards,
    }
}

/// Atomically verify header, shard count/ordering, byte lengths, all 16 `BLAKE3` leaf hashes,
/// and the sealed Merkle root — returning `Err(MerkleTamperError)` on any corruption/tamper!
pub fn verify_sharded_merkle_save(
    archive: &MerkleSaveArchive,
) -> Result<StateHash, MerkleTamperError> {
    if archive.magic != MERKLE_ARCHIVE_MAGIC {
        return Err(MerkleTamperError::BadMagicHeader);
    }
    if archive.format_version != MERKLE_ARCHIVE_VERSION {
        return Err(MerkleTamperError::UnsupportedVersion(
            archive.format_version,
        ));
    }
    let expected_header = hash_merkle_header(
        archive.magic,
        archive.format_version,
        archive.world_tick,
        archive.total_residents,
    );
    if archive.header_hash != expected_header {
        return Err(MerkleTamperError::HeaderHashMismatch);
    }
    if archive.shards.len() != MERKLE_SHARD_COUNT {
        return Err(MerkleTamperError::ShardCountMismatch(archive.shards.len()));
    }

    let mut recomputed_leaves = [StateHash([0u8; 32]); MERKLE_SHARD_COUNT];
    let mut sum_residents = 0u64;
    for (idx, shard) in archive.shards.iter().enumerate() {
        let expected_id = idx as u8;
        if shard.shard_id != expected_id {
            return Err(MerkleTamperError::ShardIndexOrderMismatch {
                expected: expected_id,
                actual: shard.shard_id,
            });
        }
        let expected_bytes = (shard.resident_count as usize) * MERKLE_SHARD_RECORD_BYTES;
        if shard.payload.len() != expected_bytes {
            return Err(MerkleTamperError::ShardPayloadLengthMismatch {
                shard_id: shard.shard_id,
                expected_bytes,
                actual_bytes: shard.payload.len(),
            });
        }
        let leaf = hash_merkle_shard(shard.shard_id, shard.resident_count, &shard.payload);
        if leaf != shard.leaf_hash || leaf != archive.shard_hashes[idx] {
            return Err(MerkleTamperError::ShardLeafHashMismatch(shard.shard_id));
        }
        recomputed_leaves[idx] = leaf;
        sum_residents += u64::from(shard.resident_count);
    }
    if sum_residents != u64::from(archive.total_residents) {
        return Err(MerkleTamperError::HeaderHashMismatch);
    }

    let root = compute_merkle_root(expected_header, &recomputed_leaves);
    if root != archive.merkle_root {
        return Err(MerkleTamperError::MerkleRootMismatch);
    }
    Ok(root)
}

/// Complete Wave `U5` (`LWR-12`) 16-shard `102,400`-resident `BLAKE3` Merkle soak report.
#[derive(Clone, Debug)]
pub struct MerkleSoakAuditReport {
    pub shard_count: usize,
    pub total_residents: usize,
    pub total_payload_bytes: usize,
    pub save_102k_ms: f64,
    pub verify_102k_ms: f64,
    pub clean_verify_ok: bool,
    pub tamper_quarantined: usize,
    pub tamper_total: usize,
    pub merkle_root: StateHash,
}

/// Execute the `102,400`-resident `16`-shard `BLAKE3` Merkle save soak (`< 10.0 ms` in release)
/// plus all `7/7` synthetic tamper quarantine scenarios!
#[must_use]
pub fn run_u5_merkle_save_soak_audit(seed: u64) -> MerkleSoakAuditReport {
    const TOTAL_RESIDENTS: usize = MERKLE_SHARD_COUNT * MERKLE_SOAK_RESIDENTS_PER_SHARD;
    let mut rng = RngService::new(seed ^ 0x1024_0016);
    let stream = rng.stream(RngStreamId::World);

    let mut residents = Vec::with_capacity(TOTAL_RESIDENTS);
    for i in 0..TOTAL_RESIDENTS {
        let bits = stream.next_u64();
        residents.push(CompactShardResident {
            agent_id: i as u32,
            region_id: (bits & 0x1F) as u8 % 31,
            faction: ((bits >> 8) & 0x07) as u8,
            tier: if i < 120 {
                0
            } else if i < 2_400 {
                1
            } else {
                2
            },
            flags: ((bits >> 16) & 0xFF) as u8,
            x_mm: (((bits >> 24) & 0x3_FFFF) as i32) - 131_072,
            z_mm: (((bits >> 42) & 0x3_FFFF) as i32) - 131_072,
            hp: 100 + ((bits & 0x7F) as i16),
            max_hp: 240,
            copper_wen: (bits & 0xFFFF) as u32,
            reputation: ((bits >> 32) & 0x0FFF) as i32,
            seed_mix: (bits >> 32) as u32,
        });
    }

    let mut best_save_ms = f64::MAX;
    let mut best_verify_ms = f64::MAX;
    let mut archive = build_sharded_merkle_save(12_000, &residents);
    for _ in 0..3 {
        let t0 = Instant::now();
        let built = build_sharded_merkle_save(12_000, &residents);
        let save_ms = t0.elapsed().as_secs_f64() * 1_000.0;
        if save_ms < best_save_ms {
            best_save_ms = save_ms;
        }
        let t1 = Instant::now();
        let verified = verify_sharded_merkle_save(&built);
        let verify_ms = t1.elapsed().as_secs_f64() * 1_000.0;
        if verify_ms < best_verify_ms {
            best_verify_ms = verify_ms;
        }
        assert!(verified.is_ok());
        archive = built;
    }

    let clean_verify_ok = verify_sharded_merkle_save(&archive) == Ok(archive.merkle_root);
    let total_payload_bytes: usize = archive.shards.iter().map(|s| s.payload.len()).sum();

    // 7/7 synthetic tamper scenarios — every single attack class must quarantine cleanly!
    let mut quarantined = 0usize;

    // Tamper 1: Corrupted magic header bytes
    let mut t1 = archive.clone();
    t1.magic[0] ^= 0xFF;
    if matches!(
        verify_sharded_merkle_save(&t1),
        Err(MerkleTamperError::BadMagicHeader)
    ) {
        quarantined += 1;
    }

    // Tamper 2: Unsupported future schema version
    let mut t2 = archive.clone();
    t2.format_version = 99;
    if matches!(
        verify_sharded_merkle_save(&t2),
        Err(MerkleTamperError::UnsupportedVersion(99))
    ) {
        quarantined += 1;
    }

    // Tamper 3: World tick header rollback tampering
    let mut t3 = archive.clone();
    t3.world_tick = t3.world_tick.wrapping_add(1);
    if matches!(
        verify_sharded_merkle_save(&t3),
        Err(MerkleTamperError::HeaderHashMismatch)
    ) {
        quarantined += 1;
    }

    // Tamper 4: Single-bit payload flip deep inside shard 7 (bit-level BLAKE3 avalanche!)
    let mut t4 = archive.clone();
    t4.shards[7].payload[1_024] ^= 0x01;
    if matches!(
        verify_sharded_merkle_save(&t4),
        Err(MerkleTamperError::ShardLeafHashMismatch(7))
    ) {
        quarantined += 1;
    }

    // Tamper 5: Swapped shard ordering (`shard 3 <-> shard 11`)
    let mut t5 = archive.clone();
    t5.shards.swap(3, 11);
    if matches!(
        verify_sharded_merkle_save(&t5),
        Err(MerkleTamperError::ShardIndexOrderMismatch {
            expected: 3,
            actual: 11
        })
    ) {
        quarantined += 1;
    }

    // Tamper 6: Truncated shard payload bytes (`shard 14`)
    let mut t6 = archive.clone();
    t6.shards[14].payload.truncate(128);
    if matches!(
        verify_sharded_merkle_save(&t6),
        Err(MerkleTamperError::ShardPayloadLengthMismatch { shard_id: 14, .. })
    ) {
        quarantined += 1;
    }

    // Tamper 7: Forged top-level Merkle root digest
    let mut t7 = archive.clone();
    t7.merkle_root.0[0] ^= 0x80;
    if matches!(
        verify_sharded_merkle_save(&t7),
        Err(MerkleTamperError::MerkleRootMismatch)
    ) {
        quarantined += 1;
    }

    MerkleSoakAuditReport {
        shard_count: archive.shards.len(),
        total_residents: TOTAL_RESIDENTS,
        total_payload_bytes,
        save_102k_ms: best_save_ms,
        verify_102k_ms: best_verify_ms,
        clean_verify_ok,
        tamper_quarantined: quarantined,
        tamper_total: 7,
        merkle_root: archive.merkle_root,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{LivingCampaignIntent, OuterBossCryptIntent, PlayerIntent, StoryChoiceIntent};
    use jianghu_core::ContentRegistry;

    #[test]
    fn u5_16shard_merkle_save_soak_and_7of7_tamper_quarantine() {
        let rep = run_u5_merkle_save_soak_audit(0x507A_5A7E_0005);
        assert_eq!(rep.shard_count, MERKLE_SHARD_COUNT);
        assert_eq!(rep.total_residents, 102_400);
        assert_eq!(rep.total_payload_bytes, 102_400 * MERKLE_SHARD_RECORD_BYTES);
        assert!(rep.clean_verify_ok);
        assert_eq!(rep.tamper_quarantined, 7);
        assert_eq!(rep.tamper_total, 7);
        let budget_ms = if cfg!(debug_assertions) { 80.0 } else { 10.0 };
        assert!(
            rep.save_102k_ms <= budget_ms && rep.verify_102k_ms <= budget_ms,
            "16-shard 102.4k Merkle soak exceeded {budget_ms:.1} ms: save={:.2} ms verify={:.2} ms",
            rep.save_102k_ms,
            rep.verify_102k_ms
        );
    }

    #[test]
    fn u5_save_v2_load_resets_combat_physics_v2_and_parity_ai_transient_state_atomically() {
        let v2_subsystem_hash = |w: &SimWorld| -> StateHash {
            let mut h = StateHash::builder();
            w.combat_physics_v2.hash_into(&mut h);
            w.parity_ai_v2.hash_into(&mut h);
            w.destructibles_v2.hash_into(&mut h);
            h.u32(w.destructible_break_history.len() as u32)
                .u32(w.acoustic_combat_events_v2.len() as u32)
                .u64(w.combat_physics_v2.snapshot.elevation_datum_hash);
            h.finish()
        };

        let content = ContentRegistry::default();
        let mut src = SimWorld::new(505, 128, 32, &content);
        src.set_combat_physics_v2_enabled(true);
        src.step(PlayerIntent {
            move_x: 600,
            ..Default::default()
        });
        let snap = src.export_world_save_v2();

        // Dirty world fights a boss duel & steps 45 V2 combat ticks, mutating blade velocities,
        // PARITY-4 delay buffers, break history, VFX, and acoustics.
        let mut dst_dirty = SimWorld::new(505, 128, 32, &content);
        dst_dirty.set_combat_physics_v2_enabled(true);
        let _ = dst_dirty
            .wuxia_gauntlet
            .start_duel(crate::wuxia_boss_gauntlet::WuxiaLegendBossId::ShenTanhua);
        for t in 0..45u32 {
            dst_dirty.step(PlayerIntent {
                freeform_guard_stance: Some(if t % 12 < 6 { 1 } else { 6 }),
                freeform_compound_strike: (t % 12 == 6).then_some(1),
                freeform_shove_pressed: t == 20,
                ..Default::default()
            });
        }
        assert!(dst_dirty.parity_ai_roster().total_decisions > 0);

        // Two fresh clean V2 worlds with zero prior combat history.
        let mut dst_clean_a = SimWorld::new(505, 128, 32, &content);
        dst_clean_a.set_combat_physics_v2_enabled(true);
        let mut dst_clean_b = SimWorld::new(505, 128, 32, &content);
        dst_clean_b.set_combat_physics_v2_enabled(true);
        assert_ne!(
            v2_subsystem_hash(&dst_dirty),
            v2_subsystem_hash(&dst_clean_a),
            "pre-load dirty V2 state must differ from clean V2 state"
        );

        // Loading the same v2 snapshot resets ALL V2 transient subsystems identically!
        dst_dirty
            .apply_save_snapshot(&snap)
            .expect("load v2 into dirty V2 world");
        dst_clean_a
            .apply_save_snapshot(&snap)
            .expect("load v2 into clean V2 world A");
        dst_clean_b
            .apply_save_snapshot(&snap)
            .expect("load v2 into clean V2 world B");

        assert!(dst_dirty.combat_physics_snapshot().enabled);
        assert_eq!(dst_dirty.parity_ai_roster().total_decisions, 0);
        assert!(dst_dirty.combat_vfx_events().is_empty());
        assert!(dst_dirty.destructible_break_events().is_empty());
        assert!(dst_dirty.destructible_break_history().is_empty());
        assert!(dst_dirty.acoustic_combat_events().is_empty());
        assert_eq!(
            v2_subsystem_hash(&dst_dirty),
            v2_subsystem_hash(&dst_clean_a),
            "reloaded dirty V2 world must have zero V2 transient state leakage"
        );
        assert_eq!(dst_clean_a.state_hash(), dst_clean_b.state_hash());

        // Full post-load V2 deterministic replay parity across 45 ticks!
        for t in 0..45u32 {
            let intent = PlayerIntent {
                move_x: if t < 20 { 500 } else { -500 },
                freeform_guard_stance: Some(if t % 10 < 5 { 1 } else { 6 }),
                freeform_compound_strike: (t % 10 == 5).then_some(1),
                ..Default::default()
            };
            dst_clean_a.step(intent);
            dst_clean_b.step(intent);
        }
        assert_eq!(dst_clean_a.state_hash(), dst_clean_b.state_hash());
    }

    #[test]
    fn save_v2_roundtrip_restores_world_region_coords_calendar_subsystems_rng_and_state_hash_parity()
     {
        let content = ContentRegistry::default();
        let mut src = SimWorld::new(777, 256, 24, &content);

        // Mutate across every persisted subsystem!
        src.step(PlayerIntent {
            citadel_action: Some(1),
            ..Default::default()
        });
        src.travel_to_region(WorldRegionId::LinanWestLake);
        src.day_count = 14;
        src.solar_hour_bps = 6_250;
        src.player.x_mm = 1_854_320;
        src.player.z_mm = 2_208_410;
        src.player.yaw_u16 = 24_576;
        src.player.hp = (src.player.max_hp - 45).max(1);
        src.player.qi_x10 = (src.player.max_qi_x10 - 120).max(0);
        src.hero_build.copper_wen = 19_876;

        src.step(PlayerIntent {
            reforge_slot: Some(0),
            culinary_action: Some(20),
            banquet_action: Some(20),
            bounty_action: Some(40),
            companion_action: Some(12),
            living_campaign_action: Some(LivingCampaignIntent::StartChapter(0)),
            outer_boss_crypt_action: Some(OuterBossCryptIntent::DiscoverCrypt(0)),
            story_choice: Some(StoryChoiceIntent {
                encounter_idx: 0,
                choice_idx: 0,
                outcome: StoryOutcomeKind::M105Ch1CulinaryOath,
                reputation_delta: 35,
            }),
            ..Default::default()
        });
        src.step(PlayerIntent {
            living_campaign_action: Some(LivingCampaignIntent::TriggerCrisis {
                circuit_id: 1,
                kind_u8: 0,
                severity_bps: 7_200,
            }),
            narrative_exam_action: Some(0),
            ..Default::default()
        });
        // Advance tomb run count & mirror state
        src.active_tomb.run_counts[0] = 3;
        src.active_tomb.total_clears = 2;
        src.active_tomb.layout.light_puzzle.mirrors[0].yaw_octant = 5;

        let snap = src.export_world_save_v2();
        assert_eq!(snap.format_version, SAVE_FORMAT_VERSION_V2);
        assert!(snap.is_world_v2());
        let json = snap.to_json_pretty().expect("serialize v2 JSON");
        let parsed = SaveSnapshot::from_json(&json).expect("parse v2 JSON");
        assert_eq!(parsed, snap);

        // Load into TWO independent fresh SimWorlds to verify full state + RNG + StateHash parity!
        let mut dst_a = SimWorld::new(777, 256, 24, &content);
        let mut dst_b = SimWorld::new(777, 256, 24, &content);
        dst_a.apply_save_snapshot(&parsed).expect("apply v2 A");
        dst_b.apply_save_snapshot(&parsed).expect("apply v2 B");

        assert_eq!(dst_a.tick, src.tick);
        assert_eq!(dst_a.active_region, WorldRegionId::LinanWestLake);
        assert_eq!(dst_a.day_count, src.day_count);
        assert_eq!(dst_a.solar_hour_bps, src.solar_hour_bps);
        assert_eq!(
            (dst_a.player.x_mm, dst_a.player.z_mm, dst_a.player.yaw_u16),
            (src.player.x_mm, src.player.z_mm, src.player.yaw_u16)
        );
        assert_eq!(
            (dst_a.player.hp, dst_a.player.qi_x10),
            (src.player.hp, src.player.qi_x10)
        );
        assert_eq!(dst_a.hero_build, src.hero_build);
        assert_eq!(dst_a.rng.all_states(), src.rng.all_states());
        assert_eq!(dst_a.active_tomb.run_counts, src.active_tomb.run_counts);
        assert_eq!(dst_a.active_tomb.total_clears, src.active_tomb.total_clears);
        assert_eq!(
            dst_a.active_tomb.layout.light_puzzle.mirrors[0].yaw_octant,
            5
        );
        assert_eq!(dst_a.bounty_board.active_slot, src.bounty_board.active_slot);
        assert_eq!(dst_a.banquet_tournament.phase, src.banquet_tournament.phase);
        assert_eq!(dst_a.culinary_mastery.stage, src.culinary_mastery.stage);
        assert_eq!(dst_a.companion_squad.order, src.companion_squad.order);
        assert_eq!(dst_a.story_ledger, src.story_ledger);
        assert_eq!(
            dst_a.citadel_raid.shortcuts[0].unlocked,
            src.citadel_raid.shortcuts[0].unlocked
        );
        assert_eq!(dst_a.living_campaign, src.living_campaign);
        assert!(
            dst_a
                .living_campaign
                .crisis
                .check_conservation()
                .all_conserved
        );
        assert_eq!(dst_a.outer_bosses_crypts, src.outer_bosses_crypts);
        assert_eq!(dst_a.narrative_exam, src.narrative_exam);
        assert_eq!(dst_a.narrative_exam.exams_completed, 1);

        // Post-load RNG continuation parity between original world & loaded fresh world!
        let r_src = src.rng.stream(RngStreamId::Loot).next_u64();
        let r_dst = dst_a.rng.stream(RngStreamId::Loot).next_u64();
        assert_eq!(r_src, r_dst);
        let _ = dst_b.rng.stream(RngStreamId::Loot).next_u64();

        // Bit-exact StateHash parity across 120 post-load ticks on independent fresh worlds!
        assert_eq!(dst_a.state_hash(), dst_b.state_hash());
        for tick_i in 0..120u32 {
            let intent = PlayerIntent {
                move_x: if tick_i % 20 < 10 { 600 } else { -400 },
                move_z: 300,
                reforge_slot: (tick_i == 30).then_some(1),
                bounty_action: (tick_i == 60).then_some(30),
                living_campaign_action: (tick_i == 90)
                    .then_some(LivingCampaignIntent::StepCrisisPropagation),
                ..Default::default()
            };
            dst_a.step(intent);
            dst_b.step(intent);
        }
        assert_eq!(dst_a.state_hash(), dst_b.state_hash());
        assert_eq!(dst_a.rng.all_states(), dst_b.rng.all_states());

        // Second-order idempotency: saving dst_a -> loading into dst_c preserves exact StateHash!
        let snap2 = dst_a.export_world_save_v2();
        let mut dst_c = SimWorld::new(777, 256, 24, &content);
        dst_c.apply_save_snapshot(&snap2).expect("apply v2 C");
        assert_eq!(
            dst_c.export_world_save_v2().world_v2.as_ref().unwrap().rng,
            dst_a.rng
        );
        assert_eq!(dst_c.living_campaign, dst_a.living_campaign);
        assert_eq!(dst_c.outer_bosses_crypts, dst_a.outer_bosses_crypts);
    }

    #[test]
    fn legacy_v1_snapshot_without_world_v2_still_loads_and_malformed_v2_is_atomic() {
        let content = ContentRegistry::default();
        let mut src = SimWorld::new(42, 256, 24, &content);
        src.hero_build.copper_wen = 9_999;
        src.player.kills = 17;
        let v1_json = src.export_save_snapshot().to_json_pretty().unwrap();
        assert!(!v1_json.contains("world_v2"));
        let v1_loaded = SaveSnapshot::from_json(&v1_json).unwrap();
        assert!(!v1_loaded.is_world_v2());

        let mut dst = SimWorld::new(42, 256, 24, &content);
        dst.travel_to_region(WorldRegionId::BianjingMetro);
        let tick_before = dst.tick;
        dst.apply_save_snapshot(&v1_loaded).unwrap();
        assert_eq!(dst.hero_build.copper_wen, 9_999);
        assert_eq!(dst.player.kills, 17);
        assert_eq!(dst.active_region, WorldRegionId::BianjingMetro);
        assert_eq!(dst.tick, tick_before);

        // Malformed v2 with wrong seed or truncated payload must leave world untouched.
        let hash_before = dst.state_hash();
        let mut bad_v2 = dst.export_world_save_v2();
        bad_v2.world_seed += 1;
        assert!(dst.apply_save_snapshot(&bad_v2).is_err());
        assert_eq!(dst.state_hash(), hash_before);

        let mut missing_payload = dst.export_world_save_v2();
        missing_payload.world_v2 = None;
        assert!(dst.apply_save_snapshot(&missing_payload).is_err());
        assert_eq!(dst.state_hash(), hash_before);
    }
}
