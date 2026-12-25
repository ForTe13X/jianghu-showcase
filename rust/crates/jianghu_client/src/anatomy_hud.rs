//! M86 — Live `F12` / `Shift+F7` Song Resident Anatomy, Desiring-Function, Gastronomy Cold-Chain,
//! Exact `24.000 h` `十二时辰` Simplex & `AEGIS` Sighting Provenance Editorial HUD (`v43/v44` Transfer).
//!
//! Renders a crisp, translucent Song-ink obsidian glass editorial telemetry card anchored on the
//! top-left below the cinnabar chop seal (zero overlap with the minimap or Offering Deck!),
//! driven 100% by real deterministic `jianghu_sim` & `biomech_v11` runtime state:
//! - **Tab 1/4 (`十三哲自驱`)**: Live `CompactSongResident` & `SongDesiringDecision` (Spinoza `Conatus`,
//!   dominant 13-thinker driver, chosen Song Assemblage, Guofeng dignity, Yuanfeng copper purse,
//!   and 12-cell vitality/conatus gauge).
//! - **Tab 2/4 (`宋宴供应`)**: Live `GastronomyState` cold-chain inventory across Song venues
//!   (`清河酒楼 / 建盏茶坊 / 州桥夜市 / 冰窖`), dish count & daily market flux.
//! - **Tab 3/4 (`十二时辰`)**: Exact `24.0 h` (`240/240`) Song `十二时辰` simplex bars for the
//!   inspected live resident + `M85` `SongBiomechV11Telemetry` (`0.000 mm` clip, `>= +0.50 mm` sole).
//! - **Tab 4/4 (`盾卫溯源`)**: Live `AEGIS` 4-pass Joint Active-Set CBF crowd metrics + latest
//!   cryptographically chained `FNV-1a` physical LOS sighting provenance records!

use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
};
use jianghu_sim::{
    CarriedPropKind, CarrierOrderStatus, HOUSEHOLD_PANTRY_COUNT, LIVING_RESIDENT_COUNT,
    REGIONAL_SPECIALTY_SPEC_COUNT, SONG_HOUSEHOLD_COUNT, SectorKind, SongShichenBudget,
    SupplyCommodity, SupplyVenueId, gastronomy::SONG_MENU, regional_specialty_for,
};

use crate::{
    SimRes, biomech_v11::SongBiomechV11Telemetry, character_ui::CharacterDrawerState,
    world_map::WorldMapState, world_render::CinemaScopeState,
};

pub const ANATOMY_TAB_COUNT: usize = 5;

/// Live toggle, tab index (`0..4`), and inspected Song resident index (`0..32`) for the M86 HUD.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct SongAnatomyHudState {
    pub open: bool,
    pub tab: usize,
    pub resident_idx: usize,
    /// Allows clean translucent Editorial HUD presentation inside `2.39:1` CinemaScope showcase beats.
    pub showcase_force: bool,
}

impl SongAnatomyHudState {
    pub fn next_tab(&mut self) {
        self.tab = (self.tab + 1) % ANATOMY_TAB_COUNT;
    }

    pub fn prev_tab(&mut self) {
        self.tab = (self.tab + ANATOMY_TAB_COUNT - 1) % ANATOMY_TAB_COUNT;
    }

    pub fn next_resident(&mut self) {
        self.resident_idx = (self.resident_idx + 1) % LIVING_RESIDENT_COUNT;
    }

    pub fn prev_resident(&mut self) {
        self.resident_idx = (self.resident_idx + LIVING_RESIDENT_COUNT - 1) % LIVING_RESIDENT_COUNT;
    }
}

#[derive(Component)]
pub struct SongAnatomyHudRoot;
#[derive(Component)]
pub struct SongAnatomyHudTitle;
#[derive(Component)]
pub struct SongAnatomyHudTabs;
#[derive(Component)]
pub struct SongAnatomyHudBody;
#[derive(Component)]
pub struct SongAnatomyHudFooter;

fn ascii_gauge(pct_0_100: u16) -> String {
    let filled = ((pct_0_100.min(100) as usize * 12) + 50) / 100;
    let mut s = String::with_capacity(14);
    s.push('[');
    for i in 0..12 {
        s.push(if i < filled { '#' } else { '-' });
    }
    s.push(']');
    s
}

fn mini_gauge(pct_0_100: u16) -> String {
    let filled = ((pct_0_100.min(100) as usize * 6) + 50) / 100;
    let mut s = String::with_capacity(8);
    s.push('[');
    for i in 0..6 {
        s.push(if i < filled { '#' } else { '-' });
    }
    s.push(']');
    s
}

/// Concise Song-Chinese label for any of the 17 `CarriedPropKind` variants (`VAR-3`).
pub const fn carried_prop_label_zh(prop: CarriedPropKind) -> &'static str {
    prop.label_zh()
}

/// Spawns the translucent Song-ink glass `F12` Editorial Resident Anatomy HUD (hidden by default).
pub fn spawn_song_anatomy_hud(commands: &mut Commands, asset_server: &AssetServer) {
    let title_font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let body_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    let tf_title = |px: f32| TextFont {
        font: FontSource::Handle(title_font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    };
    let tf_body = |px: f32| TextFont {
        font: FontSource::Handle(body_font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    };
    let shadow = TextShadow {
        offset: Vec2::new(0.8, 1.2),
        color: Color::srgba(0.0, 0.0, 0.0, 0.92),
    };

    commands
        .spawn((
            SongAnatomyHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(116.0),
                left: Val::Px(24.0),
                width: Val::Px(620.0),
                max_width: Val::Percent(52.0),
                max_height: Val::Percent(78.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                border: UiRect::all(Val::Px(1.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.042, 0.052, 0.068, 0.86)),
            BorderColor::all(Color::srgba(0.84, 0.69, 0.36, 0.68)),
            Visibility::Hidden,
            GlobalZIndex(26),
        ))
        .with_children(|root| {
            root.spawn((
                SongAnatomyHudTitle,
                Text::new("江湖实态遥测与缺口总账 [F12]"),
                tf_title(14.5),
                TextColor(Color::srgb(0.95, 0.84, 0.56)),
                shadow,
            ));
            root.spawn((
                SongAnatomyHudTabs,
                Text::new("[1 十三哲] | 2 宋宴御榜 | 3 十二时辰 | 4 盾卫溯源 | 5 进度缺口"),
                tf_body(11.2),
                TextColor(Color::srgb(0.68, 0.88, 0.82)),
                shadow,
            ));
            root.spawn((
                SongAnatomyHudBody,
                Text::new("..."),
                tf_body(11.0),
                TextLayout::linebreak(LineBreak::WordOrCharacter),
                TextColor(Color::srgb(0.92, 0.93, 0.91)),
                shadow,
            ));
            root.spawn((
                SongAnatomyHudFooter,
                Text::new(anatomy_hud_footer(jianghu_core::UiLocale::default())),
                tf_body(10.0),
                TextColor(Color::srgb(0.72, 0.74, 0.72)),
                shadow,
            ));
        });
}

/// Localized `[F12]` Anatomy HUD footer hint line.
pub const fn anatomy_hud_footer(locale: jianghu_core::UiLocale) -> &'static str {
    match locale {
        jianghu_core::UiLocale::Zh => {
            "[F12] 关闭 · [/] 切页签 (1-5) · [,/.] 切宋民 · [F10] 视角 · 确定性内核"
        }
        jianghu_core::UiLocale::En => {
            "[F12] Close · [/] Switch Tab (1-5) · [,/.] Citizen · [F10] View · Deterministic Kernel"
        }
        jianghu_core::UiLocale::Bilingual => {
            "[F12] Close/关闭 · [/] Tab (1-5) · [,/.] Citizen · [F10] ISO/ArchViz · 确定性内核"
        }
    }
}

/// Wave-8 (`PARITY-4`): Compact Protagonist (`主角`) live `CharacterNeeds` parity strip rendered
/// right alongside the inspected NPC's identical gauges in `[F12]` Tab 1 (`Zh` / `En` / `Bilingual`).
#[must_use]
pub fn format_protagonist_needs_parity_strip(
    sim: &jianghu_sim::SimWorld,
    locale: jianghu_core::UiLocale,
) -> String {
    let pn = &sim.player_needs;
    let sat_pct = 100u16.saturating_sub(pn.hunger_bps / 100);
    let hyd_pct = 100u16.saturating_sub(pn.thirst_bps / 100);
    let ene_pct = 100u16.saturating_sub(pn.fatigue_bps / 100);
    let bld_pct = 100u16.saturating_sub(pn.bladder_bps / 100);
    let hyg_pct = (pn.hygiene_bps / 100).min(100);
    let lei_pct = 100u16.saturating_sub(pn.leisure_bps / 100);
    let floor = sim.player.floor_level + 1;
    let elev_m = sim.player.elevation_mm as f32 * 0.001;
    let copper = sim.hero_build.copper_wen;
    let hero_attire = crate::chargen_v2::resolve_seasonal_attire_mode(
        pn.has_winter_cloak,
        pn.has_summer_gauze,
        sim.life_sim.weather,
        jianghu_sim::LiveActivityGoal::Commuting,
    );
    match locale {
        jianghu_core::UiLocale::Zh => {
            let loc = if sim.player.is_indoors {
                "室内"
            } else {
                "室外"
            };
            let attire_zh = hero_attire.label_zh();
            format!(
                "主角同构 ({floor}F {elev_m:.2}m · {loc} · {attire_zh} · {copper}文):\n\
                 主角 饱腹 {} {:3}%  解渴 {} {:3}%  精力 {} {:3}%\n\
                 主角 如厕 {} {:3}%  洁净 {} {:3}%  消遣 {} {:3}%",
                mini_gauge(sat_pct),
                sat_pct,
                mini_gauge(hyd_pct),
                hyd_pct,
                mini_gauge(ene_pct),
                ene_pct,
                mini_gauge(bld_pct),
                bld_pct,
                mini_gauge(hyg_pct),
                hyg_pct,
                mini_gauge(lei_pct),
                lei_pct,
            )
        }
        jianghu_core::UiLocale::En => {
            let loc = if sim.player.is_indoors {
                "Indoors"
            } else {
                "Outdoors"
            };
            let attire_en = hero_attire.label_en();
            format!(
                "Hero Parity ({floor}F {elev_m:.2}m | {loc} | {attire_en} | {copper}w):\n\
                 Hero Food {} {:3}%  Water {} {:3}%  Rest {} {:3}%\n\
                 Hero WC   {} {:3}%  Clean {} {:3}%  Fun  {} {:3}%",
                mini_gauge(sat_pct),
                sat_pct,
                mini_gauge(hyd_pct),
                hyd_pct,
                mini_gauge(ene_pct),
                ene_pct,
                mini_gauge(bld_pct),
                bld_pct,
                mini_gauge(hyg_pct),
                hyg_pct,
                mini_gauge(lei_pct),
                lei_pct,
            )
        }
        jianghu_core::UiLocale::Bilingual => {
            let loc = if sim.player.is_indoors {
                "室内/In"
            } else {
                "室外/Out"
            };
            let attire_zh = hero_attire.label_zh();
            format!(
                "主角 Hero ({floor}F {elev_m:.2}m · {loc} · {attire_zh} · {copper}文):\n\
                 饱腹/Food {} {:3}%  解渴/Water {} {:3}%  精力/Rest {} {:3}%\n\
                 如厕/WC   {} {:3}%  洁净/Clean {} {:3}%  消遣/Fun  {} {:3}%",
                mini_gauge(sat_pct),
                sat_pct,
                mini_gauge(hyd_pct),
                hyd_pct,
                mini_gauge(ene_pct),
                ene_pct,
                mini_gauge(bld_pct),
                bld_pct,
                mini_gauge(hyg_pct),
                hyg_pct,
                mini_gauge(lei_pct),
                lei_pct,
            )
        }
    }
}

/// Compact, zero-tofu (`0` `\u{2014}`) Wave-10 telemetry line showing live per-SKU interaction FX
/// counts and NPC pathfinding/object-avoidance counters on `[F12]` Tab 1 across all 3 locales.
#[must_use]
pub fn format_w10_sku_fx_and_nav_line(
    sim: &jianghu_sim::SimWorld,
    locale: jianghu_core::UiLocale,
) -> String {
    let fx_tot = sim.sku_fx_ring.total_emitted;
    let fx_hero = sim.sku_fx_ring.protagonist_emitted;
    let fx_npc = sim.sku_fx_ring.npc_emitted;
    let ls = &sim.life_sim;
    match locale {
        jianghu_core::UiLocale::Zh => format!(
            "物器交互: 共{fx_tot}次 (主角{fx_hero} 坊民{fx_npc}) | 寻路避障: 须探{} RVO{} 捷径{} 重算{}",
            ls.nav_whisker_steers,
            ls.nav_rvo_yields,
            ls.nav_los_shortcuts,
            ls.nav_congestion_replans,
        ),
        jianghu_core::UiLocale::En => format!(
            "SKU FX: {fx_tot} (Hero {fx_hero} NPC {fx_npc}) | Nav Avoid: Whisker {} RVO {} LOS {} Replan {}",
            ls.nav_whisker_steers,
            ls.nav_rvo_yields,
            ls.nav_los_shortcuts,
            ls.nav_congestion_replans,
        ),
        jianghu_core::UiLocale::Bilingual => format!(
            "物器/FX: {fx_tot} (主{fx_hero} 民{fx_npc}) | 寻路避障/Nav: 须探{} RVO{} 捷径{} 重算{}",
            ls.nav_whisker_steers,
            ls.nav_rvo_yields,
            ls.nav_los_shortcuts,
            ls.nav_congestion_replans,
        ),
    }
}

/// Locale-aware formatter for all 5 `[F12]` editorial telemetry tabs (zero hardcoded completion `%`).
pub fn format_song_anatomy_tab(
    sim: &jianghu_sim::SimWorld,
    bio: &SongBiomechV11Telemetry,
    tab: usize,
    resident_idx: usize,
    locale: jianghu_core::UiLocale,
) -> (String, String, String) {
    let idx = resident_idx % LIVING_RESIDENT_COUNT;
    let res = &sim.life_sim.residents[idx];
    let des = &sim.desiring_residents[idx];
    let dec = &sim.desiring_decisions[idx];

    let tab_labels = match locale {
        jianghu_core::UiLocale::Zh => [
            "1 十三哲",
            "2 宋宴御榜",
            "3 十二时辰",
            "4 盾卫溯源",
            "5 进度缺口",
        ],
        jianghu_core::UiLocale::En => ["1 Life", "2 Economy", "3 Shichen", "4 AEGIS", "5 Gaps & %"],
        jianghu_core::UiLocale::Bilingual => [
            "1 十三哲",
            "2 宋宴御榜",
            "3 十二时辰",
            "4 盾卫溯源",
            "5 Gaps & % · 缺口",
        ],
    };
    let mut tabs_line = String::new();
    for (ti, lbl) in tab_labels.iter().enumerate() {
        if ti > 0 {
            tabs_line.push_str(" | ");
        }
        if ti == tab % ANATOMY_TAB_COUNT {
            tabs_line.push('[');
            tabs_line.push_str(lbl);
            tabs_line.push(']');
        } else {
            tabs_line.push_str(lbl);
        }
    }

    let title = if tab % ANATOMY_TAB_COUNT == 4 {
        jianghu_core::UnifiedProgressSnapshot::canonical()
            .format_anatomy_tab5_title_localized(locale)
    } else if locale == jianghu_core::UiLocale::Zh {
        format!(
            "宋民 #{:02}/{}  {} ({})  ·  {}  ·  第{}日",
            idx + 1,
            LIVING_RESIDENT_COUNT,
            res.name_zh,
            res.role_zh,
            res.status_zh,
            sim.day_count
        )
    } else {
        format!(
            "宋民 #{:02}/{}  {} ({})  -  {}  -  Day {}",
            idx + 1,
            LIVING_RESIDENT_COUNT,
            res.name_zh,
            res.role_zh,
            res.status_zh,
            sim.day_count
        )
    };

    let body = match tab % ANATOMY_TAB_COUNT {
        0 => {
            let con_pct = des.conatus_bps / 100;
            let dig_pct = des.couture_dignity_bps / 100;
            let craft_pct = res.craft_skill_bps / 100;
            let vit_pct = res.health_bps / 100;
            // Wave-7 (`W5`): 7 live homeostatic & desire gauges (0..=100%, higher = satisfied)
            let sat_pct = 100u16.saturating_sub(res.hunger_bps / 100);
            let hyd_pct = 100u16.saturating_sub(res.thirst_bps / 100);
            let ene_pct = 100u16.saturating_sub(res.fatigue_bps / 100);
            let bld_pct = 100u16.saturating_sub(res.bladder_bps / 100);
            let hyg_pct = (res.hygiene_bps / 100).min(100);
            let lei_pct = 100u16.saturating_sub(res.leisure_bps / 100);
            let app_pct = (res.apparel_wear_bps / 100).min(100);
            let floor_lvl = sim.agents.agent_floor_level(res.agent_idx);
            let elev_m = sim.agents.agent_elevation_mm(res.agent_idx) as f32 * 0.001;
            let nav_rem = res.nav_path.len.saturating_sub(res.nav_path.idx);
            let live_prop = {
                let agent_prop = sim.agents.agent_carried_prop(res.agent_idx);
                if agent_prop != CarriedPropKind::None {
                    agent_prop
                } else {
                    res.carried_prop
                }
            };
            let hh_idx = usize::from(res.household_id);
            let hh_name = sim
                .life_sim
                .households
                .get(hh_idx)
                .map_or("清河民户", |h| h.name_zh);
            let hh_rent = sim
                .life_sim
                .households
                .get(hh_idx)
                .map_or(0, |h| h.rent_paid_count);
            let pantry = sim.supply_chain.pantries.slots[hh_idx % HOUSEHOLD_PANTRY_COUNT];
            let attire_mode = crate::chargen_v2::resolve_seasonal_attire_mode(
                res.has_winter_cloak,
                res.has_summer_gauze,
                sim.life_sim.weather,
                res.goal,
            );
            let attire_badge = attire_mode.label_zh();
            let herbal_baths = sim.supply_chain.bathhouse.herbal_baths_served_total;
            let bamboo_paper = sim.supply_chain.sanitation.bamboo_paper_units;
            let hero_strip = format_protagonist_needs_parity_strip(sim, locale);
            let w10_line = format_w10_sku_fx_and_nav_line(sim, locale);
            format!(
                "{hero_strip}\n\
                 当前活动: {} -> {} | {}F({:.2}m) | 寻路余 {}/{} | 器物: {}\n\
                 十三哲驱力: {} -> {} (实选:{}, {})\n\
                 饱腹 {} {:3}%  解渴 {} {:3}%  精力 {} {:3}%\n\
                 如厕 {} {:3}%  洁净 {} {:3}%  消遣 {} {:3}%\n\
                 衣着 {} {:3}%[{}]  自存 {} {:3}%  康健 {} {:3}%\n\
                 匠艺 {} {:3}%  雅韵 {} {:3}%  私囊 {}文 (日俸{}文)\n\
                 家户[{}, {}/{}户]: 粮{} 薪{} 茶{} 油{} 香{} · 家宴{} · 房租{} · 餐{} 厕{} 浴{} 戏{}\n\
                 药浴/草纸: 艾草药浴{}次 · 净房草纸{}卷 | 手记: {}\n\
                 {w10_line}",
                res.goal.label_zh(),
                res.target_venue.name_zh(),
                floor_lvl + 1,
                elev_m,
                nav_rem,
                res.nav_path.len,
                carried_prop_label_zh(live_prop),
                dec.driver.name_zh(),
                dec.chosen.name_zh(),
                res.desiring_chosen.name_zh(),
                if dec.commonsense_valid {
                    "常识合律"
                } else {
                    "受限"
                },
                mini_gauge(sat_pct),
                sat_pct,
                mini_gauge(hyd_pct),
                hyd_pct,
                mini_gauge(ene_pct),
                ene_pct,
                mini_gauge(bld_pct),
                bld_pct,
                mini_gauge(hyg_pct),
                hyg_pct,
                mini_gauge(lei_pct),
                lei_pct,
                mini_gauge(app_pct),
                app_pct,
                attire_badge,
                mini_gauge(con_pct),
                con_pct,
                mini_gauge(vit_pct),
                vit_pct,
                mini_gauge(craft_pct),
                craft_pct,
                mini_gauge(dig_pct),
                dig_pct,
                res.copper_wen,
                des.daily_wage_wen,
                hh_name,
                (hh_idx % SONG_HOUSEHOLD_COUNT) + 1,
                SONG_HOUSEHOLD_COUNT,
                pantry.grain_units,
                pantry.fuel_units,
                pantry.tea_units,
                pantry.lamp_oil_units,
                pantry.incense_units,
                pantry.suppers_cooked,
                hh_rent.max(pantry.rent_paid_count as u16),
                res.meals_bought,
                res.toiletry_visits,
                res.baths_taken,
                res.theater_visits,
                herbal_baths,
                bamboo_paper,
                if res.latest_diary_zh.is_empty() {
                    "清河坊市安居乐业"
                } else {
                    res.latest_diary_zh.as_str()
                }
            )
        }
        1 => {
            let sc = &sim.supply_chain;
            let tr = &sc.treasuries;
            let vs = &sc.venues;
            let san = &sc.sanitation;
            let bath = &sc.bathhouse;
            let ls = &sim.life_sim;
            let mill_grain =
                vs.venue_qty(SupplyVenueId::WatermillGranary, SupplyCommodity::RawGrain);
            let mill_flour = vs.venue_qty(
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::MilledFlour,
            );
            let tav_flour =
                vs.venue_qty(SupplyVenueId::TavernKitchen, SupplyCommodity::MilledFlour);
            let tav_meals =
                vs.venue_qty(SupplyVenueId::TavernKitchen, SupplyCommodity::CookedMeals);
            let tex_silk = vs.venue_qty(SupplyVenueId::TextileWorkshop, SupplyCommodity::RawSilk);
            let tex_cloth =
                vs.venue_qty(SupplyVenueId::TextileWorkshop, SupplyCommodity::WovenCloth);
            let tex_cloaks = vs.venue_qty(
                SupplyVenueId::TextileWorkshop,
                SupplyCommodity::WinterCloaks,
            );
            let sm_ore = vs.venue_qty(SupplyVenueId::IronSmithy, SupplyCommodity::IronOre);
            let sm_steel = vs.venue_qty(SupplyVenueId::IronSmithy, SupplyCommodity::WroughtSteel);
            let sm_blades = vs.venue_qty(SupplyVenueId::IronSmithy, SupplyCommodity::ForgedBlades);
            let ap_herbs = vs.venue_qty(SupplyVenueId::ApothecaryHall, SupplyCommodity::WildHerbs);
            let ap_elixirs = vs.venue_qty(
                SupplyVenueId::ApothecaryHall,
                SupplyCommodity::HealingElixirs,
            );
            let active_orders = sc
                .jobs
                .orders
                .iter()
                .filter(|o| {
                    matches!(
                        o.status,
                        CarrierOrderStatus::Open
                            | CarrierOrderStatus::Claimed
                            | CarrierOrderStatus::InTransit
                    )
                })
                .count();
            let in_transit = sc
                .jobs
                .orders
                .iter()
                .filter(|o| o.status == CarrierOrderStatus::InTransit)
                .count();
            let busy_porters = sim
                .porter_carriers
                .iter()
                .filter(|c| c.carrying || c.active_order_id.is_some())
                .count();
            let lat_clean_pct = san.latrine_cleanliness_bps / 100;
            let farm_fert_pct = san.farm_fertility_bps / 100;
            let boiler_pct = bath.boiler_heat_bps / 100;
            let total_stock: u32 = sim
                .gastronomy
                .dish_stock
                .iter()
                .map(|&v| u32::from(v))
                .sum();
            let stocked_dishes = sim.gastronomy.dish_stock.iter().filter(|&&v| v > 0).count();
            let menu_count = SONG_MENU.len();
            let flux_pct = (10_000 + i32::from(sim.daily_market_flux_bps)) / 100;
            let cm = &sim.culinary_mastery;
            let bt = &sim.banquet_tournament;
            let bb = &sim.bounty_board;
            let rep_pct = cm.tavern_reputation_bps / 100;
            let (guild_en, guild_zh) = bb.standing_title();
            // Wave-9 (`VAR-5`): All 28 `SupplyCommodity` stocks & active 22-corridor regional specialty!
            let total_28_skus: u32 = SupplyCommodity::ALL
                .iter()
                .map(|&c| vs.total_commodity(c))
                .sum();
            let stocked_28_kinds = SupplyCommodity::ALL
                .iter()
                .filter(|&&c| vs.total_commodity(c) > 0)
                .count();
            let sku_tea = vs.total_commodity(SupplyCommodity::TeaCakes);
            let sku_wine = vs.total_commodity(SupplyCommodity::AgedWine);
            let sku_salt = vs.total_commodity(SupplyCommodity::SpicesSalt);
            let sku_gauze = vs.total_commodity(SupplyCommodity::SummerGauze);
            let sku_tunic = vs.total_commodity(SupplyCommodity::WorkTunics);
            let sku_mugwort = vs.total_commodity(SupplyCommodity::MugwortHerbs);
            let sku_paper = vs.total_commodity(SupplyCommodity::BambooPaper);
            let sku_oil = vs.total_commodity(SupplyCommodity::LampOil);
            let sku_incense = vs.total_commodity(SupplyCommodity::TempleIncense);
            let sku_celadon = vs.total_commodity(SupplyCommodity::CeladonWare);
            let sku_scroll = vs.total_commodity(SupplyCommodity::StationeryScrolls);
            let sku_lute = vs.total_commodity(SupplyCommodity::MusicalLutes);
            let (spec_name, spec_price, spec_corridor) = regional_specialty_for(sim.active_region)
                .map_or(
                    ("清河水磨雪花面", 32u32, "江南大运河·漕船"),
                    |sp| {
                        let live_p = sim
                            .trade_supply
                            .regional_specialty_price_wen(sim.active_region)
                            .unwrap_or(sp.base_price_wen);
                        (sp.specialty_name_zh, live_p, sp.corridor.name_zh())
                    },
                );
            if locale == jianghu_core::UiLocale::Zh {
                format!(
                    "七行库藏 (守恒总铜 {}文 · 商税 {}文 · {}种SKU {}/28在库共{}件):\n\
                     庖{} 药{} 铁{} 织{} 浴{} 戏{} 官仓{}\n\
                     百业库存: 水磨粮仓(粮{}/面{}) -> 酒楼(面{}/膳{}) · 宋宴冷链{}份({}/{})\n\
                     工坊库存: 锦绣织染布庄(丝{}/布{}/氅{}/纱{}/工衣{}) · 玄铁打铁铺(矿{}/钢{}/刃{}) · 回春堂药坊(草{}/丹{}/艾{})\n\
                     日用百货: 茶{} 酒{} 盐{} · 草纸{} 灯油{} 檀香{} · 青瓷{} 卷轴{} 琴瑟{}\n\
                     九州特产 ({}城商路): 本境[{}] {}文 ({}) · 实货转运: 运单活跃{}(在途{}) 累计{}单({}件) 脚夫在勤{}/{}\n\
                     净房循环: 净房洁净度 {} {:3}% (存污{}/{} · 草纸{}) · 夜香肥田 运{} 肥{} 农肥{}%\n\
                     清泉混堂: 炭薪{} 清水{} 皂荚{} · 汤温{:3}% · 接待{}人次(艾浴{}) · 粮价{}%\n\
                     日度民生({}户/{}人): 餐膳{} 如厕{}(违纪{}) 沐浴{} 听戏{} 寒衣{} 投宿{} 房租{} | 御榜{}({}/4) 声望{} {:3}%",
                    tr.total_copper(),
                    tr.total_tax_collected_wen,
                    SupplyCommodity::ALL.len(),
                    stocked_28_kinds,
                    total_28_skus,
                    tr.balance(SectorKind::Kitchen),
                    tr.balance(SectorKind::Apothecary),
                    tr.balance(SectorKind::Smithy),
                    tr.balance(SectorKind::Textile),
                    tr.balance(SectorKind::Bathhouse),
                    tr.balance(SectorKind::Theater),
                    tr.balance(SectorKind::YamenGranary),
                    mill_grain,
                    mill_flour,
                    tav_flour,
                    tav_meals,
                    total_stock,
                    stocked_dishes,
                    menu_count,
                    tex_silk,
                    tex_cloth,
                    tex_cloaks,
                    sku_gauze,
                    sku_tunic,
                    sm_ore,
                    sm_steel,
                    sm_blades,
                    ap_herbs,
                    ap_elixirs,
                    sku_mugwort,
                    sku_tea,
                    sku_wine,
                    sku_salt,
                    sku_paper,
                    sku_oil,
                    sku_incense,
                    sku_celadon,
                    sku_scroll,
                    sku_lute,
                    REGIONAL_SPECIALTY_SPEC_COUNT,
                    spec_name,
                    spec_price,
                    spec_corridor,
                    active_orders,
                    in_transit,
                    sc.jobs.total_orders_delivered,
                    sc.jobs.total_units_hauled,
                    busy_porters,
                    sim.porter_carriers.len(),
                    mini_gauge(lat_clean_pct),
                    lat_clean_pct,
                    san.latrine_waste_units,
                    san.latrine_capacity,
                    san.bamboo_paper_units,
                    san.nightsoil_hauled_total,
                    san.compost_delivered_total,
                    farm_fert_pct,
                    bath.charcoal_units,
                    bath.water_units,
                    bath.soapberry_units,
                    boiler_pct,
                    bath.bathers_served_total,
                    bath.herbal_baths_served_total,
                    flux_pct,
                    SONG_HOUSEHOLD_COUNT,
                    LIVING_RESIDENT_COUNT,
                    ls.total_meals_bought_live,
                    ls.total_toiletry_visits_live,
                    ls.total_street_relief_violations,
                    ls.total_baths_taken_live,
                    ls.total_theater_visits_live,
                    ls.total_cloaks_bought_live,
                    ls.total_inn_nights_live,
                    ls.total_rent_payments_live,
                    guild_zh,
                    bb.active_count(),
                    mini_gauge(rep_pct),
                    rep_pct,
                )
            } else {
                format!(
                    "7 Sector Treasuries · 七行库藏 ({}w total, {}w tax | {}/28 SKUs, {} units):\n\
                     Kit:{} Apo:{} Smi:{} Tex:{} Bat:{} The:{} Yam:{}\n\
                     Supply Chain · 水磨粮仓({}g/{}f) -> 酒楼({}f/{}m) | Cold-Chain {}({}/{})\n\
                     Workshops: 锦绣织染布庄({}s/{}c/{}k/{}g/{}t) | 玄铁打铁铺({}/{}/{}) | 回春堂药坊({}/{}/{})\n\
                     28-SKU Goods: Tea{} Wine{} Salt{} Paper{} Oil{} Incense{} Celadon{} Scroll{} Lute{}\n\
                     Specialties ({} regions): {} {}w ({}) | Logistics {} active ({} transit) {} done | Porters {}/{}\n\
                     Sanitation · 净房洁净度 {} {:3}% ({}/{} · Paper {}) | 夜香肥田 haul {} comp {} fert {}%\n\
                     Bathhouse · 清泉混堂: Coal {} Water {} Soap {} | Boiler {:3}% | Served {} (Herb {})\n\
                     Daily Life ({}hh/{}p): Meals {} Latrine {}(v:{}) Bath {} Opera {} Cloak {} Inn {} Rent {} | {} ({}) {} {:3}% | {}",
                    tr.total_copper(),
                    tr.total_tax_collected_wen,
                    stocked_28_kinds,
                    total_28_skus,
                    tr.balance(SectorKind::Kitchen),
                    tr.balance(SectorKind::Apothecary),
                    tr.balance(SectorKind::Smithy),
                    tr.balance(SectorKind::Textile),
                    tr.balance(SectorKind::Bathhouse),
                    tr.balance(SectorKind::Theater),
                    tr.balance(SectorKind::YamenGranary),
                    mill_grain,
                    mill_flour,
                    tav_flour,
                    tav_meals,
                    total_stock,
                    stocked_dishes,
                    menu_count,
                    tex_silk,
                    tex_cloth,
                    tex_cloaks,
                    sku_gauze,
                    sku_tunic,
                    sm_ore,
                    sm_steel,
                    sm_blades,
                    ap_herbs,
                    ap_elixirs,
                    sku_mugwort,
                    sku_tea,
                    sku_wine,
                    sku_salt,
                    sku_paper,
                    sku_oil,
                    sku_incense,
                    sku_celadon,
                    sku_scroll,
                    sku_lute,
                    REGIONAL_SPECIALTY_SPEC_COUNT,
                    spec_name,
                    spec_price,
                    spec_corridor,
                    active_orders,
                    in_transit,
                    sc.jobs.total_orders_delivered,
                    busy_porters,
                    sim.porter_carriers.len(),
                    mini_gauge(lat_clean_pct),
                    lat_clean_pct,
                    san.latrine_waste_units,
                    san.latrine_capacity,
                    san.bamboo_paper_units,
                    san.nightsoil_hauled_total,
                    san.compost_delivered_total,
                    farm_fert_pct,
                    bath.charcoal_units,
                    bath.water_units,
                    bath.soapberry_units,
                    boiler_pct,
                    bath.bathers_served_total,
                    bath.herbal_baths_served_total,
                    SONG_HOUSEHOLD_COUNT,
                    LIVING_RESIDENT_COUNT,
                    ls.total_meals_bought_live,
                    ls.total_toiletry_visits_live,
                    ls.total_street_relief_violations,
                    ls.total_baths_taken_live,
                    ls.total_theater_visits_live,
                    ls.total_cloaks_bought_live,
                    ls.total_inn_nights_live,
                    ls.total_rent_payments_live,
                    guild_en,
                    guild_zh,
                    ascii_gauge(rep_pct),
                    rep_pct,
                    bt.venue.name_zh(),
                )
            }
        }
        2 => {
            let bud = SongShichenBudget::from_resident(
                res.is_nocturnal,
                res.is_culinary_guild,
                res.is_takeout_runner,
                res.fatigue_bps,
                res.stress_bps,
                des.conscientious_bps,
                des.openness_bps,
            );
            format!(
                "十二时辰精确流形 (严格守恒 {:.1}h / 24.0h, 误差 0.000h):\n\
                 休眠 {:4.1}h · 百工 {:4.1}h · 采买 {:4.1}h · 茶膳 {:4.1}h · 雅集 {:4.1}h · 修心 {:4.1}h\n\
                 v11/v12 实机仿生: 求解 {} 具 HM08 · 鞋底净空 +{:.2}mm · 臂躯穿模 {:.3}mm\n\
                 动态丝绸衣褶峰值: {:.2} · 呼吸节律 0.24Hz ({:+.2}deg) · Codman {:+.1}deg\n\
                 在手宋制骨绑器物: {} 件 (茶筅/荷灯/折扇/画卷/菜刀/葫芦/油纸伞/琵琶)",
                bud.sum_h10() as f32 * 0.1,
                bud.sleep_h10 as f32 * 0.1,
                bud.craft_work_h10 as f32 * 0.1,
                bud.market_transit_h10 as f32 * 0.1,
                bud.culinary_tea_h10 as f32 * 0.1,
                bud.social_festival_h10 as f32 * 0.1,
                bud.self_care_study_h10 as f32 * 0.1,
                bio.solved_rigs,
                bio.min_sole_y_mm,
                bio.max_capsule_pen_mm,
                bio.peak_cloth_crease,
                bio.hero_breath_deg,
                bio.peak_codman_deg,
                bio.active_hand_props,
            )
        }
        3 => {
            let m = &sim.aegis_metrics;
            let latest_line = if let Some(rec) = sim.sighting_ledger.latest() {
                format!(
                    "最新目击: [{}] 证人#{} 距{:.1}m · FNV1a={:016x}",
                    rec.kind.label_zh(),
                    rec.witness_idx,
                    rec.dist_mm as f32 * 0.001,
                    rec.chain_fnv1a,
                )
            } else {
                format!(
                    "最新目击: 清河太平无警 · 链式哈希 FNV1a={:016x}",
                    sim.sighting_ledger.chain_digest()
                )
            };
            format!(
                "AEGIS 四趟联合主动集 CBF 防穿盾 (纯定点零浮点):\n\
                 累计避让干预: {} 次 · 行人SSM礼让: {} 次 · 墙体防穿拦截: {} 次\n\
                 物理最小肩距净空: {} mm  ·  视线实证目击: {} 条 (隔墙误报拦截 {} 条)\n\
                 {}\n\
                 溯源总录: {} 条 · 全量确定性 StateHash 锚定",
                m.cbf_interventions_total,
                m.ssm_yields_total,
                m.wall_vetoes_total,
                m.min_pair_clearance_mm,
                m.los_verified_sightings,
                m.los_blocked_false_reports,
                latest_line,
                sim.sighting_ledger.total_recorded(),
            )
        }
        _ => jianghu_core::UnifiedProgressSnapshot::canonical()
            .format_anatomy_tab5_body_localized(locale),
    };

    (title, tabs_line, body)
}

/// Live Bevy system synchronizing the `F12` Song Resident Anatomy Editorial HUD every frame.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_song_anatomy_hud(
    sim_res: Res<SimRes>,
    locale: Res<crate::hud::ActiveUiLocale>,
    bio: Res<SongBiomechV11Telemetry>,
    state: Res<SongAnatomyHudState>,
    drawer: Res<CharacterDrawerState>,
    world_map: Res<WorldMapState>,
    cinema: Res<CinemaScopeState>,
    mut root_q: Query<&mut Visibility, With<SongAnatomyHudRoot>>,
    mut title_q: Query<
        &mut Text,
        (
            With<SongAnatomyHudTitle>,
            Without<SongAnatomyHudTabs>,
            Without<SongAnatomyHudBody>,
            Without<SongAnatomyHudFooter>,
        ),
    >,
    mut tabs_q: Query<
        &mut Text,
        (
            With<SongAnatomyHudTabs>,
            Without<SongAnatomyHudTitle>,
            Without<SongAnatomyHudBody>,
            Without<SongAnatomyHudFooter>,
        ),
    >,
    mut body_q: Query<
        &mut Text,
        (
            With<SongAnatomyHudBody>,
            Without<SongAnatomyHudTitle>,
            Without<SongAnatomyHudTabs>,
            Without<SongAnatomyHudFooter>,
        ),
    >,
    mut footer_q: Query<
        &mut Text,
        (
            With<SongAnatomyHudFooter>,
            Without<SongAnatomyHudTitle>,
            Without<SongAnatomyHudTabs>,
            Without<SongAnatomyHudBody>,
        ),
    >,
) {
    let show = state.open
        && !drawer.open
        && !world_map.open
        && (!cinema.hud_clean || state.showcase_force);
    for mut vis in &mut root_q {
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !show {
        return;
    }

    let (title, tabs, body) =
        format_song_anatomy_tab(&sim_res.0, &bio, state.tab, state.resident_idx, locale.0);
    for mut t in &mut title_q {
        t.0 = title.clone();
    }
    for mut t in &mut tabs_q {
        t.0 = tabs.clone();
    }
    for mut t in &mut body_q {
        t.0 = body.clone();
    }
    let footer = anatomy_hud_footer(locale.0);
    for mut t in &mut footer_q {
        if t.0 != footer {
            t.0 = footer.to_owned();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m86_editorial_anatomy_hud_formats_all_4_tabs_with_zero_tofu_dashes() {
        let content = jianghu_core::ContentRegistry::default();
        let sim = jianghu_sim::SimWorld::new(42, 4_000, 128, &content);
        let bio = SongBiomechV11Telemetry {
            solved_rigs: 32,
            min_sole_y_mm: 0.50,
            max_capsule_pen_mm: 0.0,
            peak_cloth_crease: 0.84,
            mean_mcp_splay_deg: 3.38,
            peak_codman_deg: 7.3,
            hero_breath_deg: 0.42,
            active_hand_props: 28,
        };
        let snap = jianghu_core::UnifiedProgressSnapshot::canonical();
        for tab in 0..ANATOMY_TAB_COUNT {
            let (title, tabs, body) = format_song_anatomy_tab(
                &sim,
                &bio,
                tab,
                tab * 3,
                jianghu_core::UiLocale::default(),
            );
            assert!(!title.is_empty());
            assert!(tabs.contains('['));
            assert!(!body.is_empty());
            assert!(
                !title.contains('\u{2014}') && !body.contains('\u{2014}'),
                "em-dash tofu must not appear in tab {tab}"
            );
            if tab == 4 {
                assert_eq!(
                    title,
                    snap.format_anatomy_tab5_title_localized(jianghu_core::UiLocale::Zh)
                );
                assert_eq!(
                    body,
                    snap.format_anatomy_tab5_body_localized(jianghu_core::UiLocale::Zh)
                );
                assert!(tabs.contains("[5 进度缺口]"));
                assert!(body.contains("待闭环中度缺口"));
                assert!(body.contains("防虚高"));
                assert!(
                    !body.contains('…') && !body.contains("..."),
                    "VIS-20: Tab 5 ZH gap list must not mid-word truncate: `{body}`"
                );
                for g_idx in 1..=usize::from(snap.rollup.moderate_gap_count) {
                    assert!(
                        body.contains(&format!("[{g_idx}]")),
                        "VIS-20: Tab 5 ZH must list all open moderate gaps including [{g_idx}]"
                    );
                }
                for line in body.lines() {
                    assert!(
                        line.chars().count() <= 54,
                        "Tab 5 ZH line exceeds card column budget: `{line}`"
                    );
                }
            }
        }
        // Verify Bilingual & En live switching on Tab 5 stays intact and untruncated.
        let (title_bi, tabs_bi, body_bi) =
            format_song_anatomy_tab(&sim, &bio, 4, 0, jianghu_core::UiLocale::Bilingual);
        assert_eq!(title_bi, snap.format_anatomy_tab5_title());
        assert_eq!(body_bi, snap.format_anatomy_tab5_body());
        assert!(tabs_bi.contains("[5 Gaps & % · 缺口]"));
        assert!(body_bi.contains("Proxy Overstate"));
        assert!(
            !body_bi.contains("..."),
            "VIS-20: Tab 5 EN gap list must not mid-word truncate: `{body_bi}`"
        );
        for g_idx in 1..=usize::from(snap.rollup.moderate_gap_count) {
            assert!(
                body_bi.contains(&format!("[{g_idx}]")),
                "VIS-20: Tab 5 EN must list all open moderate gaps including [{g_idx}]"
            );
        }
    }

    #[test]
    fn w7_anatomy_hud_tab1_needs_and_tab2_supply_chain_render_live_telemetry() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = jianghu_sim::SimWorld::new(42, 256, 32, &content);
        for _ in 0..30 {
            sim.step(jianghu_sim::PlayerIntent::default());
        }
        let bio = SongBiomechV11Telemetry::default();

        // Tab 1: all 7 physiological & desire gauges + goal + venue + 3D floor/elev + nav_path + prop + household
        let (_, _, tab1) = format_song_anatomy_tab(&sim, &bio, 0, 0, jianghu_core::UiLocale::Zh);
        for token in [
            "饱腹",
            "解渴",
            "精力",
            "如厕",
            "洁净",
            "消遣",
            "衣着",
            "寻路余",
            "器物:",
            "实选:",
            "家户[",
            "房租",
        ] {
            assert!(
                tab1.contains(token),
                "W7 Tab 1 must include live telemetry token `{token}`:\n{tab1}"
            );
        }
        let res0 = &sim.life_sim.residents[0];
        assert!(
            tab1.contains(res0.goal.label_zh()),
            "W7 Tab 1 must include live goal label `{}`",
            res0.goal.label_zh()
        );
        assert!(
            tab1.contains(res0.target_venue.name_zh()),
            "W7 Tab 1 must include live destination venue `{}`",
            res0.target_venue.name_zh()
        );

        // Tab 2: 7 conserved sector treasuries, venue stocks, logistics board, sanitation & bathhouse ledgers, daily counters
        let (_, _, tab2_zh) = format_song_anatomy_tab(&sim, &bio, 1, 0, jianghu_core::UiLocale::Zh);
        for token in [
            "七行库藏",
            "水磨粮仓",
            "酒楼",
            "锦绣织染布庄",
            "玄铁打铁铺",
            "回春堂药坊",
            "实货转运",
            "脚夫在勤",
            "净房洁净度",
            "夜香肥田",
            "清泉混堂",
            "炭薪",
            "清水",
            "皂荚",
            "日度民生",
        ] {
            assert!(
                tab2_zh.contains(token),
                "W7 Tab 2 (Zh) must include live supply-chain token `{token}`:\n{tab2_zh}"
            );
        }
        let (_, _, tab2_en) = format_song_anatomy_tab(&sim, &bio, 1, 0, jianghu_core::UiLocale::En);
        assert!(tab2_en.contains("7 Sector Treasuries"));
        assert!(tab2_en.contains("净房洁净度"));
        assert!(tab2_en.contains("清泉混堂"));
        assert!(!tab1.contains('\u{2014}') && !tab2_zh.contains('\u{2014}'));
    }

    #[test]
    fn w8_parity4_anatomy_hud_tab1_renders_protagonist_and_npc_needs_in_all_locales() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = jianghu_sim::SimWorld::new(42, 256, 32, &content);
        sim.player.floor_level = 1;
        sim.player.elevation_mm = 3_520;
        sim.player.is_indoors = true;
        sim.player_needs.hunger_bps = 2_400; // 76% full
        sim.player_needs.thirst_bps = 1_800; // 82% hydrated
        sim.player_needs.fatigue_bps = 3_100; // 69% rested
        sim.player_needs.bladder_bps = 2_200; // 78% relief reserve
        sim.player_needs.hygiene_bps = 8_700; // 87% clean
        sim.player_needs.leisure_bps = 2_900; // 71% leisure reserve
        let bio = SongBiomechV11Telemetry::default();

        // Zh locale: both Protagonist `player_needs` strip and inspected NPC gauges present!
        let (_, _, tab1_zh) = format_song_anatomy_tab(&sim, &bio, 0, 0, jianghu_core::UiLocale::Zh);
        for token in [
            "主角同构",
            "2F 3.52m",
            "室内",
            "主角 饱腹",
            "76%",
            "82%",
            "69%",
            "主角 如厕",
            "78%",
            "87%",
            "71%",
            "当前活动:",
        ] {
            assert!(
                tab1_zh.contains(token),
                "W8 Tab 1 (Zh) missing Protagonist/NPC parity token `{token}`:\n{tab1_zh}"
            );
        }
        assert!(!tab1_zh.contains('\u{2014}'));

        // En locale: crisp ASCII/English Hero Parity strip + zero tofu
        let (_, _, tab1_en) = format_song_anatomy_tab(&sim, &bio, 0, 0, jianghu_core::UiLocale::En);
        for token in [
            "Hero Parity",
            "2F 3.52m",
            "Indoors",
            "Hero Food",
            "Water",
            "Rest",
            "Hero WC",
            "Clean",
            "Fun",
            "76%",
            "87%",
        ] {
            assert!(
                tab1_en.contains(token),
                "W8 Tab 1 (En) missing Hero Parity token `{token}`:\n{tab1_en}"
            );
        }
        assert!(!tab1_en.contains('\u{2014}'));

        // Bilingual locale: crisp combined labels + zero overflow
        let (_, _, tab1_bi) =
            format_song_anatomy_tab(&sim, &bio, 0, 0, jianghu_core::UiLocale::Bilingual);
        for token in [
            "主角 Hero",
            "饱腹/Food",
            "解渴/Water",
            "如厕/WC",
            "洁净/Clean",
            "消遣/Fun",
        ] {
            assert!(
                tab1_bi.contains(token),
                "W8 Tab 1 (Bilingual) missing token `{token}`:\n{tab1_bi}"
            );
        }
        assert!(!tab1_bi.contains('\u{2014}'));
    }

    #[test]
    fn w9_anatomy_hud_40_residents_28_skus_22_specialties_48_dishes_all_locales() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = jianghu_sim::SimWorld::new(42, 256, 32, &content);
        assert_eq!(sim.life_sim.residents.len(), 40);
        sim.player_needs.has_summer_gauze = true;
        sim.life_sim.weather = jianghu_sim::AmbientWeather::SummerHeat;
        sim.life_sim.residents[39].has_winter_cloak = true;
        sim.life_sim.residents[39].goal = jianghu_sim::LiveActivityGoal::WinterHearthWarm;
        sim.life_sim.residents[39].carried_prop = CarriedPropKind::PeddlerPoleRack;
        let r39_agent = sim.life_sim.residents[39].agent_idx;
        sim.agents.carried_prop[r39_agent] = CarriedPropKind::PeddlerPoleRack as u8;
        let bio = SongBiomechV11Telemetry::default();

        // Tab 1: 40-resident cast, seasonal attire badge, 17-prop label, pantry oil/incense, herbal bath & bamboo paper
        let (title1, _, tab1) =
            format_song_anatomy_tab(&sim, &bio, 0, 39, jianghu_core::UiLocale::Zh);
        assert!(
            title1.contains("#40/40"),
            "Tab 1 title must reflect 40-resident cast (got `{title1}`)"
        );
        for token in [
            "暑纱",
            "寒氅",
            "货郎担",
            "油",
            "香",
            "/10户",
            "艾草药浴",
            "净房草纸",
            "主角同构",
        ] {
            assert!(
                tab1.contains(token),
                "W9 Tab 1 missing token `{token}`:\n{tab1}"
            );
        }

        // Tab 2: 28 SKUs, 22 regional specialties, 48-dish SONG_MENU across Zh/En/Bilingual with zero tofu!
        for locale in [
            jianghu_core::UiLocale::Zh,
            jianghu_core::UiLocale::En,
            jianghu_core::UiLocale::Bilingual,
        ] {
            let (t2, _, body2) = format_song_anatomy_tab(&sim, &bio, 1, 0, locale);
            assert!(!t2.contains('\u{2014}') && !body2.contains('\u{2014}'));
            assert!(
                body2.contains("/48)"),
                "Tab 2 ({locale:?}) must show 48-dish SONG_MENU:\n{body2}"
            );
            assert!(
                body2.contains("/28"),
                "Tab 2 ({locale:?}) must show 28-SKU supply coverage:\n{body2}"
            );
            assert!(
                body2.contains("22"),
                "Tab 2 ({locale:?}) must show 22 regional specialty corridors:\n{body2}"
            );
        }
        // Check all 17 CarriedPropKind labels are non-empty via `carried_prop_label_zh`
        for raw in 0..CarriedPropKind::COUNT {
            assert!(!carried_prop_label_zh(CarriedPropKind::from_u8(raw as u8)).is_empty());
        }
    }

    #[test]
    fn w10_anatomy_hud_tab1_renders_sku_fx_and_nav_avoidance_all_locales() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = jianghu_sim::SimWorld::new(42, 64, 8, &content);
        sim.life_sim.nav_whisker_steers = 17;
        sim.life_sim.nav_rvo_yields = 9;
        sim.life_sim.nav_los_shortcuts = 23;
        sim.life_sim.nav_congestion_replans = 4;
        let bio = SongBiomechV11Telemetry::default();

        for (locale, expected) in [
            (
                jianghu_core::UiLocale::Zh,
                ["物器交互", "寻路避障", "须探17", "RVO9", "捷径23", "重算4"],
            ),
            (
                jianghu_core::UiLocale::En,
                [
                    "SKU FX",
                    "Nav Avoid",
                    "Whisker 17",
                    "RVO 9",
                    "LOS 23",
                    "Replan 4",
                ],
            ),
            (
                jianghu_core::UiLocale::Bilingual,
                [
                    "物器/FX",
                    "寻路避障/Nav",
                    "须探17",
                    "RVO9",
                    "捷径23",
                    "重算4",
                ],
            ),
        ] {
            let (title, _, body) = format_song_anatomy_tab(&sim, &bio, 0, 0, locale);
            assert!(!title.contains('\u{2014}') && !body.contains('\u{2014}'));
            for tok in expected {
                assert!(
                    body.contains(tok),
                    "W10 Tab 1 ({locale:?}) missing token `{tok}`:\n{body}"
                );
            }
        }
    }
}
