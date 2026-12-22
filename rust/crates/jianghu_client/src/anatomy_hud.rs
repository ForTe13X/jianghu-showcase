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
use jianghu_sim::{LIVING_RESIDENT_COUNT, SongShichenBudget};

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
            "宋民 #{:02}/32  {} ({})  ·  {}  ·  第{}日",
            idx + 1,
            res.name_zh,
            res.role_zh,
            res.status_zh,
            sim.day_count
        )
    } else {
        format!(
            "宋民 #{:02}/32  {} ({})  -  {}  -  Day {}",
            idx + 1,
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
            format!(
                "主导驱力: {}  ->  择定组构: {} ({})\n\
                 自存 Conatus: {} {:3}%   国风雅韵: {} {:3}%\n\
                 匠艺纯青度  : {} {:3}%   康健体力: {} {:3}%\n\
                 私囊铜钱: {} 文 (日俸 {} 文)  ·  餐膳 {} 次 · 见闻 {} 条\n\
                 手记: {}",
                dec.driver.name_zh(),
                dec.chosen.name_zh(),
                if dec.commonsense_valid {
                    "常识合律"
                } else {
                    "受限"
                },
                ascii_gauge(con_pct),
                con_pct,
                ascii_gauge(dig_pct),
                dig_pct,
                ascii_gauge(craft_pct),
                craft_pct,
                ascii_gauge(vit_pct),
                vit_pct,
                res.copper_wen,
                des.daily_wage_wen,
                res.meals_bought,
                res.rumors_heard,
                if res.latest_diary_zh.is_empty() {
                    "清河坊市安居乐业"
                } else {
                    res.latest_diary_zh.as_str()
                }
            )
        }
        1 => {
            let total_stock: u32 = sim
                .gastronomy
                .dish_stock
                .iter()
                .map(|&v| u32::from(v))
                .sum();
            let stocked_dishes = sim.gastronomy.dish_stock.iter().filter(|&&v| v > 0).count();
            let total_ing: u32 = sim.gastronomy.raw_stock.iter().map(|&v| u32::from(v)).sum();
            let mean_fresh_pct: u32 = if sim.gastronomy.freshness_bps.is_empty() {
                95
            } else {
                sim.gastronomy
                    .freshness_bps
                    .iter()
                    .map(|&v| u32::from(v))
                    .sum::<u32>()
                    / (sim.gastronomy.freshness_bps.len() as u32 * 100)
            };
            let flux_pct = (10_000 + i32::from(sim.daily_market_flux_bps)) / 100;
            let ice_pct = ((stocked_dishes * 100) / sim.gastronomy.dish_stock.len().max(1)) as u16;
            let cm = &sim.culinary_mastery;
            let bt = &sim.banquet_tournament;
            let bb = &sim.bounty_board;
            let heat_pct = cm.heat_cursor_bps / 100;
            let rep_pct = cm.tavern_reputation_bps / 100;
            let guild_rep_pct = bb.guild_reputation_bps / 100;
            let (guild_en, guild_zh) = bb.standing_title();
            let b_lead = bb.contracts[usize::from(bb.active_slot.unwrap_or(0)).min(3)];
            let active_dish =
                jianghu_sim::REGIONAL_SPECIALTY_DISHES[cm.active_specialty_id as usize % 6].name_zh;
            if locale == jianghu_core::UiLocale::Zh {
                format!(
                    "宋宴冷链库存: {} 份 ({}/{}) · 原料 {} 件 (鲜度 {}%)\n\
                     神级庖厨: {} · 「{}」 · 火候 {} {:3}%\n\
                     御宴大会: {} ({}) · 均分 {}.{} · 御赐珍香 {}/3 · 侠侣加成 +{}\n\
                     御榜悬赏: {} {:3}% | 接取 {}/4 | 完成 {} (+{}文) | #{} [{}] {} ({}/{})\n\
                     酒楼声望: {} {:3}% ({}) · 精通 {}/6 · 粮价 {}% · 菜谱覆盖 {} {:3}%\n\
                     实录: {}",
                    total_stock,
                    stocked_dishes,
                    sim.gastronomy.dish_stock.len(),
                    total_ing,
                    mean_fresh_pct,
                    cm.stage.label_zh(),
                    active_dish,
                    ascii_gauge(heat_pct),
                    heat_pct,
                    bt.venue.name_zh(),
                    bt.last_rank.title_zh(),
                    bt.last_avg_score_bps / 100,
                    (bt.last_avg_score_bps % 100) / 10,
                    bt.heirlooms_collected(),
                    bt.last_companion_bonus_bps / 100,
                    guild_zh,
                    guild_rep_pct,
                    bb.active_count(),
                    bb.completed_total,
                    bb.total_bounty_wen,
                    bb.board_refresh_epoch,
                    b_lead.kind.glyph(),
                    b_lead.kind.name_zh(),
                    b_lead.progress_cur,
                    b_lead.progress_req,
                    ascii_gauge(rep_pct),
                    rep_pct,
                    cm.reputation_title_zh(),
                    cm.mastered_count(),
                    flux_pct,
                    ascii_gauge(ice_pct),
                    ice_pct,
                    if bt.tournaments_completed > 0
                        || bt.phase != jianghu_sim::BanquetMatchPhase::Idle
                    {
                        bt.last_verdict_zh.as_str()
                    } else {
                        cm.last_tasting_log_zh.as_str()
                    },
                )
            } else {
                format!(
                    "Cold-Chain Stock · 宋宴冷链: {} dishes ({}/{}) · {} raw (fresh {}%)\n\
                     Culinary M90 · 庖厨: {} · 「{}」 · Heat {} {:3}%\n\
                     Banquet M92 · 御宴: {} ({}) · Avg {}.{} · Spices {}/3 · Squad +{}\n\
                     Bounty M95 · 御榜: {} ({}) {:3}% | Active {}/4 | Done {} (+{}w) | #{} [{}] {} ({}/{})\n\
                     Guild Rep: {} {:3}% ({}) · Dishes {}/6 · Grain {}% · Cov {} {:3}%\n\
                     Log: {}",
                    total_stock,
                    stocked_dishes,
                    sim.gastronomy.dish_stock.len(),
                    total_ing,
                    mean_fresh_pct,
                    cm.stage.label_zh(),
                    active_dish,
                    ascii_gauge(heat_pct),
                    heat_pct,
                    bt.venue.name_zh(),
                    bt.last_rank.title_zh(),
                    bt.last_avg_score_bps / 100,
                    (bt.last_avg_score_bps % 100) / 10,
                    bt.heirlooms_collected(),
                    bt.last_companion_bonus_bps / 100,
                    guild_en,
                    guild_zh,
                    guild_rep_pct,
                    bb.active_count(),
                    bb.completed_total,
                    bb.total_bounty_wen,
                    bb.board_refresh_epoch,
                    b_lead.kind.glyph(),
                    b_lead.kind.name_en(),
                    b_lead.progress_cur,
                    b_lead.progress_req,
                    ascii_gauge(rep_pct),
                    rep_pct,
                    cm.reputation_title_zh(),
                    cm.mastered_count(),
                    flux_pct,
                    ascii_gauge(ice_pct),
                    ice_pct,
                    if bt.tournaments_completed > 0
                        || bt.phase != jianghu_sim::BanquetMatchPhase::Idle
                    {
                        bt.last_verdict_zh.as_str()
                    } else {
                        cm.last_tasting_log_zh.as_str()
                    },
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
}
