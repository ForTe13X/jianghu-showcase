//! M97 — Report-70 Gap-Aware Project Completion & Progress Evaluation Ledger
//! (`双重真值 · 缺口感知进度评估总账`).
//!
//! Directly operationalizes Report 70 (*Stage Distillation & Whole-Scene Zero-Clip Overhaul Plan*):
//! - **Defeats Struggle 2 ("Proxy-Critic Illusion")**: Never conflates surface map breadth
//!   (e.g., `100.0%` 23/23 geographic circuit coverage) with true full-game production completion.
//! - **Tail-Risk Penalization (`Law 1`)**: Overall Honest Completion weights the **3 weakest
//!   pillars (`35%`)** alongside Production Depth (`40%`) and Surface Breadth (`25%`), and caps
//!   each pillar's effective score at `min(weighted, depth + 8.0%)` so hollow shells cannot
//!   greenwash unclosed gaps.
//! - **Pure Deterministic Fixed-Point (`0..=10_000` bps)**: Zero floats, zero SceneTree, anchored
//!   by a canonical `StateHash`, shared identically by CLI (`GapAuditM97`), `[F12]` Tab 5, and
//!   the `[M]` Song Empire Worldview Atlas.

use crate::{StateHash, UiLocale};

/// Schema version for `UNIFIED_PROGRESS_SNAPSHOT.json`.
pub const UNIFIED_PROGRESS_SCHEMA_VERSION: u16 = 1;
/// Canonical milestone anchor for the live progress ledger.
pub const CANONICAL_MILESTONE_TAG: &str = "M112";
/// Canonical formula string rendered identically in JSON and Markdown exports.
pub const COMPLETION_FORMULA_LABEL: &str = "0.40*DepthMean + 0.35*Worst3Depth + 0.25*BreadthMean";
/// Canonical Song Empire geographic & asset verification counts (SSOT).
pub const CANONICAL_GEO_CIRCUITS_FULL: u16 = 23;
pub const CANONICAL_GEO_CIRCUITS_TOTAL: u16 = 23;
pub const CANONICAL_GEO_REGIONS_PLAYABLE: u16 = 31;
pub const CANONICAL_GEO_REGIONS_TOTAL: u16 = 31;
pub const CANONICAL_AR7_VERIFIED: u16 = 86;
pub const CANONICAL_AR7_TOTAL: u16 = 86;
pub const CANONICAL_QUEST_PINS: u16 = 19;

/// Honest severity classification of remaining gaps in an engineering pillar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GapSeverity {
    Critical = 0,
    High = 1,
    Moderate = 2,
    Low = 3,
}

impl GapSeverity {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Critical => "CRITICAL",
            Self::High => "HIGH",
            Self::Moderate => "MODERATE",
            Self::Low => "LOW",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Critical => "关键缺口",
            Self::High => "高优缺口",
            Self::Moderate => "中度缺口",
            Self::Low => "轻度缺口",
        }
    }
}

/// Authoritative per-pillar completion record separating **Breadth** (shipped surface)
/// from **Depth** (true production quality against Report 70 frontier standards).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PillarCompletionSpec {
    pub code: &'static str,
    pub short_en: &'static str,
    pub title_en: &'static str,
    pub title_zh: &'static str,
    /// Shipped surface / feature-checklist breadth in basis points (`0..=10_000`).
    pub breadth_bps: u16,
    /// Honest production depth against SOTA / Report-70 frontier standard (`0..=10_000`).
    pub depth_bps: u16,
    pub severity: GapSeverity,
    pub report70_ref: &'static str,
    pub verified_en: &'static str,
    pub verified_zh: &'static str,
    pub open_gaps_en: &'static str,
    pub open_gaps_zh: &'static str,
}

impl PillarCompletionSpec {
    /// Gap-penalized effective completion in basis points (`0..=10_000`).
    /// Strictly bounded above by `depth_bps + 800` (`+8.0%`) so 100% breadth can never mask a shallow depth.
    #[inline]
    pub const fn effective_bps(&self) -> u16 {
        let weighted = (self.depth_bps as u32 * 75 + self.breadth_bps as u32 * 25) / 100;
        let cap = (self.depth_bps as u32) + 800;
        let clamped = if weighted < cap { weighted } else { cap };
        if clamped > 10_000 {
            10_000
        } else {
            clamped as u16
        }
    }

    /// Quantifies the unclosed depth gap (`10_000 - depth_bps`) in basis points.
    #[inline]
    pub const fn depth_gap_bps(&self) -> u16 {
        10_000u16.saturating_sub(self.depth_bps)
    }

    /// Quantifies breadth-over-depth proxy overstatement (`breadth - effective`) in basis points.
    #[inline]
    pub const fn overstatement_bps(&self) -> u16 {
        self.breadth_bps.saturating_sub(self.effective_bps())
    }

    /// Compact 4-character Song Chinese label for aligned `[F12]` Tab 5 telemetry columns.
    pub fn short_zh(&self) -> &'static str {
        match self.code {
            "WORLD_ATLAS_BREADTH" => "大宋舆图",
            "CHARGEN_BIOMECH_V2" => "角色仿生",
            "ZEROCLIP_PHYSICS_SDF" => "零穿物理",
            "ASSET_PBR_FIDELITY" => "资产材质",
            "COMBAT_BOSSES_DUNGEONS" => "武学地宫",
            "LIVING_SOCIETY_ECONOMY" => "民生商道",
            "DUAL_VIEW_TOOLING" => "双镜工具",
            "DUAL_TRUTH_QA_CRITICS" => "双真质检",
            _ => self.title_zh,
        }
    }
}

/// Canonical alias for per-pillar completion records exposed by `UnifiedProgressSnapshot`.
pub type PillarProgress = PillarCompletionSpec;

/// Canonical 8-pillar honest completion ledger for *Xingzhe Jianghu* (`M97–M112`).
/// Audited directly against repository state and Report 70's 5 Struggles & 7 Laws (zero greenwashing).
pub const JIANGHU_COMPLETION_PILLARS: [PillarCompletionSpec; 8] = [
    PillarCompletionSpec {
        code: "WORLD_ATLAS_BREADTH",
        short_en: "Atlas&Rooms",
        title_en: "World Geography, 23 Circuits & Cutaway Interiors",
        title_zh: "大宋二十三路版图与建筑室内剖面",
        breadth_bps: 10_000,
        depth_bps: 8_550,
        severity: GapSeverity::Moderate,
        report70_ref: "Struggle 1 · Absorption Gap (M102/M111/M112 Interiors, Minimap & Hysteresis)",
        verified_en: "23/23 circuits (100.0% geo), 31/31 playable regions, <=3/3 GPU LRU cap, live Bevy 3D cutaway interior streaming (macro_interior_render.rs wired in macro_streaming.rs), honest 100.0/100 Qinghe ArchViz interior furnishing (50/50 S, >=0.08 props/m2, 0 sparse/zero-lamp rooms), 31-region Pingjiang Tu minimap, zero-overlap [M] atlas, chunk streaming unload-radius hysteresis (0 wasted border reloads), West Lake skiff crossing & Qinghe tea-shop counter cutaway",
        verified_zh: "23路100%地理覆盖、31域直达、<=3/3 GPU LRU、外域宏城室内3D剖面实机流式接线(macro_interior_render.rs)、清河室内软装实测100.0/100(50/50 S·>=0.08件/m2·0空厅暗室)、31域平江图小地图、零重叠[M]舆图、区块卸载半径迟滞(0边界重载)、西湖画舫渡船与清河茶果铺柜台剖切",
        open_gaps_en: "Bespoke hand-authored exterior/interior architectural landmark variety across all 18 outer macro cities (R14-R31) remains open",
        open_gaps_zh: "18座外域宏城(R14-R31)仍需补齐更多独立精雕建筑内外立面与地域特色变体",
    },
    PillarCompletionSpec {
        code: "CHARGEN_BIOMECH_V2",
        short_en: "CharGen v2",
        title_en: "Character Diversity, Rig Fidelity & Biomechanics",
        title_zh: "角色多样性、骨骼精度与仿生步态",
        breadth_bps: 9_800,
        depth_bps: 8_850,
        severity: GapSeverity::Moderate,
        report70_ref: "Report 70 §3.1 & Report 75 · M98/M103/M106/M112 CharGen, VAT & LOD Hysteresis",
        verified_en: "64B ResidentDNA v2.1 (historical_song_strict + 45 deg APoseCalibration45 wired live in chargen_v2.rs, 0/10k mismatches, 132/132 unique), CC0 song_citizen_72j_base.glb wired in actors.rs, live CharGenMorphWeights, 16 centered Song hats, +0.50mm sole guard, crowd_vat.rs near-cam perspective guard + water/willow exclusion & smooth Tier1-Tier2 blend, 12% NPC LOD hysteresis (0 flicker switches), HM08 polish & ADV-01 hero focal pop (|dL*|=8.6)",
        verified_zh: "64B基因v2.1(服饰严谨校验与45度肩部矫正已在chargen_v2实机接线·0/10000冲突)、CC0 72关节素模已在actors实机接线、CharGenMorphWeights、16宋帽居中、+0.50mm鞋底护盾、VAT人群近镜防护与水柳避让、12% NPC LOD迟滞(0抖动切换)、HM08角色精修与主角明度分离(|dL*|=8.6)",
        open_gaps_en: "Artist-sculpted skin pore/normal maps & full live swap of all 132 HM08 crowd instances onto bespoke 72-joint rigs remain open",
        open_gaps_zh: "仍缺美术精雕皮肤毛孔法线贴图及132名HM08人群全量切换至72关节定制骨骼",
    },
    PillarCompletionSpec {
        code: "ZEROCLIP_PHYSICS_SDF",
        short_en: "ZeroClip SDF",
        title_en: "Exact Zero-Clip Geometry & Whole-Scene Physics",
        title_zh: "精确零穿模与全场景刚柔物理",
        breadth_bps: 9_550,
        depth_bps: 8_650,
        severity: GapSeverity::Moderate,
        report70_ref: "Struggle 2-3 · Law 4 (M99/M109/M112 Live 60Hz Crowd & Integer Determinism)",
        verified_en: "Exact Möller TriangleBvh, 4x swept-capsule CCD, single-sided OGC cloth bubble, Whole-Scene FurnAffordanceSDF (4,883->0 tris), 6-DoF slope settling (0.00mm sink), M109 live 60 Hz ZeroClipRuntimePlugin (64-actor Qinghe 97.55mm->0.000mm in 260us), M112 pure-integer isqrt & BTreeMap determinism, 50/50 furnished rooms with 0 wall clips/prop overlaps/stair blocks, walkable market probes & displayed-root readback guard",
        verified_zh: "精确Möller三角面BVH、4x扫掠胶囊CCD、单面OGC布料泡、全场景家具SDF(4883->0)、6-DoF坡面沉降(0.00mm)、M109实机60Hz零穿插件(清河64人260us归零)、M112纯整数isqrt与BTreeMap确定性、50/50室内软装零穿墙零重叠零堵梯与实显根回读护栏",
        open_gaps_en: "GPU skin-matrix readback for full 100k Tier-2 distant actors & live physics settling across all 18 outer-region interiors remain open",
        open_gaps_zh: "十万Tier-2远景人群GPU蒙皮矩阵回读及18座外域宏城室内实时物理沉降仍待接通",
    },
    PillarCompletionSpec {
        code: "ASSET_PBR_FIDELITY",
        short_en: "Assets&PBR",
        title_en: "3D Asset Sculpting, PBR Surfaces & Botaniq Flora",
        title_zh: "3D资产精雕、PBR材质与植被生态",
        breadth_bps: 9_900,
        depth_bps: 8_950,
        severity: GapSeverity::Moderate,
        report70_ref: "Struggle 1 & #6 · M100/M107/M112 Clean-Clone PBR Fallback & Sculpted Props",
        verified_en: "M112 clean-clone procedural PBR fallback (unavailable=0 without external KTX2), 45 Khronos-verified Zstd-18 Wave-5 .ktx2 + live ktx2_runtime.rs, 7/7 Wave 5 + 16/16 Wave 1-4 Yingzao Fashi GLBs, sculpted Song bronze fire-water cistern, staved oak oil vat, coopered cargo casks, roof-clearing (>=16.5m) 2-stage feathered egrets + perched pier egrets, sculpted cranes, Windcliff Song ramparts/merlons/watchtowers, 70 unique procedural UI icons & 9/9 Guoman shader params",
        verified_zh: "M112裸仓程序化PBR兜底(无外部KTX2零缺图)、45张Wave-5 .ktx2与实机加载、23座营造法式地标精雕、太平青铜水缸/箍木榨油桶/铁箍货桶、越顶(>=16.5m)羽翼白鹭与木桩栖鹭、精雕仙鹤、听风悬城宋制雉堞烽台、70枚独立武侠图标与9/9国漫着色参数",
        open_gaps_en: "Wave 1-4 bulk KTX2 texture cook & regional biome clutter asset variety across all 31 regions remain open",
        open_gaps_zh: "Wave 1-4批量KTX2纹理烘焙及31域地域杂物道具变体仍待补齐",
    },
    PillarCompletionSpec {
        code: "COMBAT_BOSSES_DUNGEONS",
        short_en: "Combat&Boss",
        title_en: "Real-Time ACT Combat, Bosses & PCG Crypts",
        title_zh: "实时武学战斗、首领连战与地宫",
        breadth_bps: 9_700,
        depth_bps: 8_800,
        severity: GapSeverity::Moderate,
        report70_ref: "M80/M83/M88/M106/M112 Outer Crypts, Kinesthetics & Camera Feel",
        verified_en: "3-page Offering Deck, 6-tier Sekiro/Wukong Boss Gauntlet (6/6 skilled vs 1/6 novice), 10/10 outer Wave 4-5B bosses & secret crypts wired live in sim.rs & tomb_render.rs (26 phases, 37 BFS rooms), plus M112 ADV-04 deterministic 6-tick (100ms) input buffering, 6-tick ledge coyote time, locally-scoped hitstop, GAME_FEEL_KINESTHETICS domain check, exponential frame-rate-invariant camera damping, dead-zone & quadratic trauma^2 shake",
        verified_zh: "三页供物盘、六阶只狼/悟空首领连战、10/10外域首领与暗窟已在sim与tomb_render实机接线(26阶段/37地室)，及M112 ADV-04确定性6帧输入缓冲、6帧离崖土狼时间、局部顿帧、手感核验门、帧率无关指数相机阻尼、死区与二次创伤震屏",
        open_gaps_en: "Bespoke sculpted outer-boss rig meshes & multi-floor 3D subterranean crypt art diversity across all 10 outer crypts remain open",
        open_gaps_zh: "仍缺10座外域专属首领精雕骨骼网格及多层地下暗窟独立美术变体",
    },
    PillarCompletionSpec {
        code: "LIVING_SOCIETY_ECONOMY",
        short_en: "Life&Econ",
        title_en: "100k Society, Gastronomy, Supply Chain & Bounties",
        title_zh: "十万民生、神级庖厨、商道与御榜悬赏",
        breadth_bps: 9_700,
        depth_bps: 8_600,
        severity: GapSeverity::Moderate,
        report70_ref: "M45/M48/M49/M105/M112 Wired Campaign, Exams & Live Mix Audio",
        verified_en: "100k/20M SoA (0.073 ms/tick), 13-thinker cohort (0 viol), 48-commodity DAG, M105 8-chapter biopic campaign & M49 NarrativeExam wired live in sim.rs/interaction.rs/save_v2.rs (8/8 WIRED, spatial [V] exam triggers, WorldSaveSnapshot v2), strictly read-only Res<SimRes> UI/audio, 32-source spatial acoustics, 8/8 LOD0 SLM firewall & M112 live SFX anti-machine-gun pitch jitter (std>=0.03) + smooth BGM ducking (-4.5..-5.0 dB)",
        verified_zh: "10万/2000万SoA、十三哲零违例、48品物产链、M105八章列传与M49科举已全量实机接线(8/8 WIRED·[V]空间触发·WorldSaveSnapshot v2)、只读SimRes隔离、32声源空间声学、8/8小模型防火墙与M112音效防机关枪变调+对话战斗背景音平滑闪避",
        open_gaps_en: "Live Bevy UI quest-journal HUD & optional local GPU SLM weights behind the verified firewall remain open",
        open_gaps_zh: "仍缺Bevy实机列传任务志UI界面及防火墙后方的可选本地GPU小模型权重接入",
    },
    PillarCompletionSpec {
        code: "DUAL_VIEW_TOOLING",
        short_en: "DualView",
        title_en: "Dual View Modes (Iso Play vs ArchViz Dev) & Authoring",
        title_zh: "双视角模式（等距实战/建筑运维）与开发工具链",
        breadth_bps: 9_950,
        depth_bps: 9_400,
        severity: GapSeverity::Low,
        report70_ref: "Law 5 · M104/M110/M112 Portable WCAG Options, Story Scrim & Tooling",
        verified_en: "PlayIsometric vs ArchVizDev [F10] (far/near 30,000:1 <= 40k), default UiLocale::Zh, zero-recompile Guoman Huijuan vs Song Photoreal [Ctrl+F8]/[O], 5/5 ink cutscene plates & portraits, Heluo branching RPG UI with ADV-01 dark scrim, portable UserOptions with WCAG 2.2 accessibility controls (screen_shake_pct, reduce_motion, high_contrast_ui) wired end-to-end into [O] & update_camera, WorldSaveSnapshot v2, Law-5 JSON hot-reload, portable bevy_dev/guard & standalone dashboard",
        verified_zh: "等距与[F10]建筑运维双模式(远近裁比30000:1)、默认中文、零重编国漫/写实双画风、5/5水墨插画立绘、河洛奇遇UI配暗色遮罩、可移植UserOptions集成WCAG无障碍选项(震屏缩放/减弱动效/高对比UI)端到端接线、WorldSaveSnapshot v2、JSON热重载与跨机便携工具链",
        open_gaps_en: "Dual-GPU 4090+8060S DX12 capture split & migrating legacy M0-M96 Rust beats to JSON specs remain open",
        open_gaps_zh: "双GPU 4090+8060S DX12分工捕获管线及将既有M0-M96 Rust巡演镜头迁移至JSON规格待完成",
    },
    PillarCompletionSpec {
        code: "DUAL_TRUTH_QA_CRITICS",
        short_en: "DualTruthQA",
        title_en: "Dual-Truth Critics, Tail-Risk Gates & Human Playtest",
        title_zh: "双重真值质检、尾险门禁与真人实玩",
        breadth_bps: 9_900,
        depth_bps: 8_350,
        severity: GapSeverity::Moderate,
        report70_ref: "Law 1 · Dual-Truth V2 + Critic Advanced V3 (ADV-01..07) + M108 Playtest",
        verified_en: "SSOT UNIFIED_PROGRESS_SNAPSHOT.json + check_progress_sync.py --verify-wiring (8/8 WIRED), 21-axis monotonic ratchet + 29-rule Critic Advanced V3 (ADV-01..ADV-07: Lab figure-ground/squint/scrim & color-cast, P50/P95/P99/hitch>33ms tail budget, kinesthetics/hysteresis, 3-frame Z-fight flicker, WCAG/colorblind & acoustic mix), Dual-Truth V2 full-frame RGB>245/occlusion/UI/Zh-leak/measured-audio gates, 604+ Python + 640+ Rust tests & M108 P99 playtest recorder",
        verified_zh: "SSOT进度快照与8/8实机接线门、21轴单调棘轮+29项Critic Advanced V3(ADV-01..07:Lab图底/色偏/遮罩、P95/P99尾延迟、手感/迟滞、三帧闪烁、WCAG/色盲与混音)、Dual-Truth V2全帧高光/遮挡/UI/中文泄漏/实测音频门、604+ Python与640+ Rust单测及P99遥测录制",
        open_gaps_en: "0 external independent human blind playtest sessions recorded yet across the 31-region client (live P99 recorder, intake CLI & Chinese volunteer guide ready; awaiting external human participants)",
        open_gaps_zh: "31域客户端尚有0场外部独立真人盲测记录（P99实机录制、接入CLI与中文志愿指南已就绪，待外部真人参与）",
    },
];

/// Aggregate deterministic summary returned by `CompletionRollup::evaluate()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionRollup {
    /// Mean shipped surface breadth (`0..=10_000` bps).
    pub breadth_mean_bps: u16,
    /// Mean honest production depth (`0..=10_000` bps).
    pub depth_mean_bps: u16,
    /// Mean of the 3 weakest pillars' production depth (`0..=10_000` bps) — Report 70 Tail-Risk anchor.
    pub worst3_depth_bps: u16,
    /// Gap-penalized honest overall project completion (`0..=10_000` bps):
    /// `0.40 * depth_mean + 0.35 * worst3_depth + 0.25 * breadth_mean`.
    pub honest_overall_bps: u16,
    /// Remaining unclosed full-production gap (`10_000 - honest_overall_bps`).
    pub unclosed_gap_bps: u16,
    /// Breadth-over-honest-completion inflation delta (`breadth_mean - honest_overall`).
    pub proxy_inflation_bps: u16,
    pub critical_gap_count: u8,
    pub high_gap_count: u8,
    pub moderate_gap_count: u8,
    pub low_gap_count: u8,
    pub ledger_hash: StateHash,
}

impl CompletionRollup {
    /// Evaluates the canonical 8-pillar *Jianghu* ledger deterministically.
    pub fn canonical() -> Self {
        Self::evaluate(&JIANGHU_COMPLETION_PILLARS)
    }

    /// Evaluates any slice of `PillarCompletionSpec` deterministically using integer arithmetic only.
    pub fn evaluate(pillars: &[PillarCompletionSpec]) -> Self {
        let n = pillars.len().max(1) as u32;
        let mut sum_breadth = 0u32;
        let mut sum_depth = 0u32;
        let mut depths: Vec<u16> = Vec::with_capacity(pillars.len());
        let mut crit = 0u8;
        let mut high = 0u8;
        let mut modr = 0u8;
        let mut low = 0u8;

        let mut hb = StateHash::builder();
        hb.u32(pillars.len() as u32);
        for p in pillars {
            sum_breadth += u32::from(p.breadth_bps);
            sum_depth += u32::from(p.depth_bps);
            depths.push(p.depth_bps);
            match p.severity {
                GapSeverity::Critical => crit = crit.saturating_add(1),
                GapSeverity::High => high = high.saturating_add(1),
                GapSeverity::Moderate => modr = modr.saturating_add(1),
                GapSeverity::Low => low = low.saturating_add(1),
            }
            hb.u32(u32::from(p.breadth_bps))
                .u32(u32::from(p.depth_bps))
                .u32(u32::from(p.effective_bps()))
                .u8(p.severity as u8);
        }

        depths.sort_unstable();
        let w_cnt = depths.len().clamp(1, 3) as u32;
        let worst3_sum: u32 = depths.iter().take(3).map(|&d| u32::from(d)).sum();

        let breadth_mean_bps = (sum_breadth / n) as u16;
        let depth_mean_bps = (sum_depth / n) as u16;
        let worst3_depth_bps = (worst3_sum / w_cnt) as u16;
        let honest_overall_bps = ((40 * u32::from(depth_mean_bps)
            + 35 * u32::from(worst3_depth_bps)
            + 25 * u32::from(breadth_mean_bps))
            / 100) as u16;
        let unclosed_gap_bps = 10_000u16.saturating_sub(honest_overall_bps);
        let proxy_inflation_bps = breadth_mean_bps.saturating_sub(honest_overall_bps);

        hb.u32(u32::from(breadth_mean_bps))
            .u32(u32::from(depth_mean_bps))
            .u32(u32::from(worst3_depth_bps))
            .u32(u32::from(honest_overall_bps));

        Self {
            breadth_mean_bps,
            depth_mean_bps,
            worst3_depth_bps,
            honest_overall_bps,
            unclosed_gap_bps,
            proxy_inflation_bps,
            critical_gap_count: crit,
            high_gap_count: high,
            moderate_gap_count: modr,
            low_gap_count: low,
            ledger_hash: hb.finish(),
        }
    }

    /// Formats a basis-point value (`0..=10_000`) as `XX.X%` without floating-point drift.
    pub fn fmt_pct_x10(bps: u16) -> String {
        let tenths = (u32::from(bps) + 5) / 10;
        format!("{}.{}%", tenths / 10, tenths % 10)
    }

    /// Formats a compact EN-first honest progress clause reused across HUD/overlay surfaces.
    pub fn format_honest_summary(&self) -> String {
        format!(
            "Prod {} (Gap -{}, {} Crit)",
            Self::fmt_pct_x10(self.honest_overall_bps),
            Self::fmt_pct_x10(self.unclosed_gap_bps),
            self.critical_gap_count,
        )
    }

    /// Renders a clean EN-first / ZH-auxiliary Markdown audit report exposing both shipped breadth
    /// and unclosed Report-70 gaps.
    pub fn to_markdown(&self, pillars: &[PillarCompletionSpec]) -> String {
        self.to_markdown_for_milestone(pillars, CANONICAL_MILESTONE_TAG)
    }

    /// Renders the Markdown audit report tagged for a specific milestone while keeping every
    /// metric synchronized with `UnifiedProgressSnapshot::to_json()`.
    pub fn to_markdown_for_milestone(
        &self,
        pillars: &[PillarCompletionSpec],
        milestone_tag: &str,
    ) -> String {
        let mut out = String::with_capacity(4096);
        out.push_str(&format!(
            "# Xingzhe Jianghu — M97–{milestone_tag} Report-70 Gap-Aware Completion & Progress Ledger (缺口感知进度总账)\n\n"
        ));
        out.push_str(&format!(
            "- **Honest Full-Game Completion (缺口折算综合完成度)**: **`{}`** | **Unclosed Gap (待闭环缺口)**: **`{}`**\n",
            Self::fmt_pct_x10(self.honest_overall_bps),
            Self::fmt_pct_x10(self.unclosed_gap_bps),
        ));
        out.push_str(&format!(
            "- **Surface Breadth Mean (表层覆盖均值)**: `{}` vs. **Production Depth Mean (深度实装均值)**: `{}` | **Worst-3 Tail Depth (最弱三项尾险)**: `{}`\n",
            Self::fmt_pct_x10(self.breadth_mean_bps),
            Self::fmt_pct_x10(self.depth_mean_bps),
            Self::fmt_pct_x10(self.worst3_depth_bps),
        ));
        out.push_str(&format!(
            "- **Proxy Overstatement Guard (防虚高校验)**: Breadth-only checklists would overstate completion by **`+{}`**; open gaps: **`{} Critical` · `{} High` · `{} Moderate`**\n",
            Self::fmt_pct_x10(self.proxy_inflation_bps),
            self.critical_gap_count,
            self.high_gap_count,
            self.moderate_gap_count,
        ));
        out.push_str(&format!(
            "- **Deterministic Ledger Hash**: `{}` (formula: `{}`)\n\n",
            self.ledger_hash.short_hex(),
            COMPLETION_FORMULA_LABEL,
        ));
        out.push_str("## 1. Eight-Pillar Breakdown (Breadth vs. Depth & Explicit Open Gaps)\n\n");
        out.push_str("| Pillar | Breadth | Depth | Effective | Gap | Severity | Report-70 Anchor | Verified Now | Open Gaps (Zero Greenwashing) |\n");
        out.push_str("|---|---:|---:|---:|---:|:---:|---|---|---|\n");
        for p in pillars {
            out.push_str(&format!(
                "| `{}` ({}) | {} | **{}** | **{}** | -{} | **{}** | {} | {} | {} |\n",
                p.code,
                p.title_zh,
                Self::fmt_pct_x10(p.breadth_bps),
                Self::fmt_pct_x10(p.depth_bps),
                Self::fmt_pct_x10(p.effective_bps()),
                Self::fmt_pct_x10(p.depth_gap_bps()),
                p.severity.label_en(),
                p.report70_ref,
                p.verified_en,
                p.open_gaps_en,
            ));
        }
        out.push_str("\n## 2. Highest-Leverage Gap Closure Queue (Ordered by Report-70 ROI)\n\n");
        let mut ranked: Vec<&PillarCompletionSpec> = pillars.iter().collect();
        ranked.sort_by_key(|p| (p.severity as u8, p.depth_bps, p.code));
        for (i, p) in ranked.iter().take(5).enumerate() {
            out.push_str(&format!(
                "{}. **{} (`{}` depth) — `{}`**: {}\n",
                i + 1,
                p.severity.label_en(),
                Self::fmt_pct_x10(p.depth_bps),
                p.code,
                p.open_gaps_en,
            ));
        }
        out
    }
}

/// Pure integer 12-cell ASCII progress gauge (`0..=100` percent, zero floats).
fn ascii_gauge_12(pct_0_100: u16) -> String {
    let filled = ((usize::from(pct_0_100.min(100)) * 12) + 50) / 100;
    let mut s = String::with_capacity(14);
    s.push('[');
    for i in 0..12 {
        s.push(if i < filled { '#' } else { '-' });
    }
    s.push(']');
    s
}

/// Deterministic RFC 8259 JSON string escaping (zero external serializer variance).
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Formats a full untruncated English gap row wrapped cleanly onto indented continuation lines
/// so zero open gaps are cut mid-word with `...` inside the `[F12]` Tab 5 panel (`VIS-20`).
fn format_wrapped_gap_en(prefix: &str, open_gaps_en: &str, max_cols: usize) -> String {
    let clean = open_gaps_en.trim().replace('\u{2014}', " - ");
    let indent = "      ";
    let mut out = String::from(prefix);
    let mut col = prefix.chars().count();
    let mut first_word = true;
    for word in clean.split_whitespace() {
        let wlen = word.chars().count();
        let need = if first_word { wlen } else { wlen + 1 };
        if !first_word && col + need > max_cols {
            out.push('\n');
            out.push_str(indent);
            out.push_str(word);
            col = indent.len() + wlen;
        } else {
            if !first_word {
                out.push(' ');
                col += 1;
            }
            out.push_str(word);
            col += wlen;
        }
        first_word = false;
    }
    out
}

/// Formats a full untruncated Chinese gap row wrapped cleanly onto indented continuation lines
/// strictly within `max_cols` (`<= 54`) chars per line with ZERO mid-word `…` slicing (`VIS-20`).
fn format_wrapped_gap_zh(prefix: &str, open_gaps_zh: &str, max_cols: usize) -> String {
    let clean = open_gaps_zh.trim().replace('\u{2014}', " - ");
    let indent = "      ";
    let mut out = String::from(prefix);
    let mut col = prefix.chars().count();
    let chars: Vec<char> = clean.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        // Keep contiguous ASCII tokens (e.g. `HM08`, `KTX2`, `GPU`, `Bevy`, `.glb`) atomic when wrapping!
        let start = i;
        let is_ascii_tok =
            chars[i].is_ascii_alphanumeric() || matches!(chars[i], '.' | '-' | '_' | '/');
        if is_ascii_tok {
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '.' | '-' | '_' | '/'))
            {
                i += 1;
            }
        } else {
            i += 1;
        }
        let tok_len = i - start;
        if col + tok_len > max_cols && col > indent.len() {
            out.push('\n');
            out.push_str(indent);
            col = indent.len();
        }
        for &ch in &chars[start..i] {
            out.push(ch);
        }
        col += tok_len;
    }
    out
}

/// Single-Source-of-Truth (`SSOT`) deterministic progress & completion snapshot shared identically
/// across CLI (`jianghu_bench`), `[M]` Song Empire Atlas, `[F10]` ArchViz HUD, `[F12]` Tab 5,
/// Showcase captions/title cards, and `reports/bevy_showcase/UNIFIED_PROGRESS_SNAPSHOT.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnifiedProgressSnapshot {
    pub schema_version: u16,
    pub milestone_tag: &'static str,
    pub rollup: CompletionRollup,
    pub geo_circuits_full: u16,
    pub geo_circuits_total: u16,
    pub geo_regions_playable: u16,
    pub geo_regions_total: u16,
    pub geo_coverage_bps: u16,
    pub ar7_verified: u16,
    pub ar7_total: u16,
    pub quest_pins: u16,
    pub pillars: &'static [PillarProgress],
}

impl UnifiedProgressSnapshot {
    /// Deterministic integer fixed-point geographic coverage in basis points (`0..=10_000`).
    #[inline]
    pub const fn compute_geo_coverage_bps(full: u16, total: u16) -> u16 {
        if total == 0 {
            return 0;
        }
        let bps = (full as u32 * 10_000) / (total as u32);
        if bps > 10_000 { 10_000 } else { bps as u16 }
    }

    /// Evaluates the canonical *Xingzhe Jianghu* SSOT snapshot deterministically.
    pub fn canonical() -> Self {
        Self::new(
            CANONICAL_MILESTONE_TAG,
            &JIANGHU_COMPLETION_PILLARS,
            CANONICAL_GEO_CIRCUITS_FULL,
            CANONICAL_GEO_CIRCUITS_TOTAL,
            CANONICAL_GEO_REGIONS_PLAYABLE,
            CANONICAL_GEO_REGIONS_TOTAL,
            CANONICAL_AR7_VERIFIED,
            CANONICAL_AR7_TOTAL,
            CANONICAL_QUEST_PINS,
        )
    }

    /// Evaluates a snapshot over any static pillar slice using canonical geographic counts.
    pub fn from_pillars(pillars: &'static [PillarProgress]) -> Self {
        Self::new(
            CANONICAL_MILESTONE_TAG,
            pillars,
            CANONICAL_GEO_CIRCUITS_FULL,
            CANONICAL_GEO_CIRCUITS_TOTAL,
            CANONICAL_GEO_REGIONS_PLAYABLE,
            CANONICAL_GEO_REGIONS_TOTAL,
            CANONICAL_AR7_VERIFIED,
            CANONICAL_AR7_TOTAL,
            CANONICAL_QUEST_PINS,
        )
    }

    /// Evaluates a snapshot with explicit milestone, pillars, and geographic/asset counts.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        milestone_tag: &'static str,
        pillars: &'static [PillarProgress],
        geo_circuits_full: u16,
        geo_circuits_total: u16,
        geo_regions_playable: u16,
        geo_regions_total: u16,
        ar7_verified: u16,
        ar7_total: u16,
        quest_pins: u16,
    ) -> Self {
        let rollup = CompletionRollup::evaluate(pillars);
        let geo_coverage_bps =
            Self::compute_geo_coverage_bps(geo_circuits_full, geo_circuits_total);
        Self {
            schema_version: UNIFIED_PROGRESS_SCHEMA_VERSION,
            milestone_tag,
            rollup,
            geo_circuits_full,
            geo_circuits_total,
            geo_regions_playable,
            geo_regions_total,
            geo_coverage_bps,
            ar7_verified,
            ar7_total,
            quest_pins,
            pillars,
        }
    }

    /// Canonical 16-hex deterministic `StateHash` matching Markdown and JSON exports.
    pub fn state_hash_hex(&self) -> String {
        self.rollup.ledger_hash.short_hex()
    }

    /// Renders the canonical Markdown audit report synced bit-for-bit with `to_json()`.
    pub fn to_markdown(&self) -> String {
        self.rollup
            .to_markdown_for_milestone(self.pillars, self.milestone_tag)
    }

    /// Renders deterministic, hand-formatted canonical JSON (`UNIFIED_PROGRESS_SNAPSHOT.json`).
    pub fn to_json(&self) -> String {
        let r = &self.rollup;
        let mut out = String::with_capacity(6144);
        out.push_str("{\n");
        out.push_str(&format!("  \"schema_version\": {},\n", self.schema_version));
        out.push_str(&format!(
            "  \"milestone_tag\": \"{}\",\n",
            json_escape(self.milestone_tag)
        ));
        out.push_str(&format!(
            "  \"state_hash_hex\": \"{}\",\n",
            self.state_hash_hex()
        ));
        out.push_str(&format!(
            "  \"formula\": \"{}\",\n",
            json_escape(COMPLETION_FORMULA_LABEL)
        ));
        out.push_str("  \"rollup\": {\n");
        out.push_str(&format!(
            "    \"breadth_mean_bps\": {},\n",
            r.breadth_mean_bps
        ));
        out.push_str(&format!("    \"depth_mean_bps\": {},\n", r.depth_mean_bps));
        out.push_str(&format!(
            "    \"worst3_depth_bps\": {},\n",
            r.worst3_depth_bps
        ));
        out.push_str(&format!(
            "    \"honest_overall_bps\": {},\n",
            r.honest_overall_bps
        ));
        out.push_str(&format!(
            "    \"unclosed_gap_bps\": {},\n",
            r.unclosed_gap_bps
        ));
        out.push_str(&format!(
            "    \"proxy_inflation_bps\": {},\n",
            r.proxy_inflation_bps
        ));
        out.push_str(&format!(
            "    \"breadth_mean_pct\": \"{}\",\n",
            CompletionRollup::fmt_pct_x10(r.breadth_mean_bps)
        ));
        out.push_str(&format!(
            "    \"depth_mean_pct\": \"{}\",\n",
            CompletionRollup::fmt_pct_x10(r.depth_mean_bps)
        ));
        out.push_str(&format!(
            "    \"worst3_depth_pct\": \"{}\",\n",
            CompletionRollup::fmt_pct_x10(r.worst3_depth_bps)
        ));
        out.push_str(&format!(
            "    \"honest_overall_pct\": \"{}\",\n",
            CompletionRollup::fmt_pct_x10(r.honest_overall_bps)
        ));
        out.push_str(&format!(
            "    \"unclosed_gap_pct\": \"{}\",\n",
            CompletionRollup::fmt_pct_x10(r.unclosed_gap_bps)
        ));
        out.push_str(&format!(
            "    \"proxy_inflation_pct\": \"{}\",\n",
            CompletionRollup::fmt_pct_x10(r.proxy_inflation_bps)
        ));
        out.push_str(&format!(
            "    \"critical_gap_count\": {},\n",
            r.critical_gap_count
        ));
        out.push_str(&format!("    \"high_gap_count\": {},\n", r.high_gap_count));
        out.push_str(&format!(
            "    \"moderate_gap_count\": {},\n",
            r.moderate_gap_count
        ));
        out.push_str(&format!("    \"low_gap_count\": {}\n", r.low_gap_count));
        out.push_str("  },\n");
        out.push_str("  \"geo\": {\n");
        out.push_str(&format!(
            "    \"geo_circuits_full\": {},\n",
            self.geo_circuits_full
        ));
        out.push_str(&format!(
            "    \"geo_circuits_total\": {},\n",
            self.geo_circuits_total
        ));
        out.push_str(&format!(
            "    \"geo_regions_playable\": {},\n",
            self.geo_regions_playable
        ));
        out.push_str(&format!(
            "    \"geo_regions_total\": {},\n",
            self.geo_regions_total
        ));
        out.push_str(&format!(
            "    \"geo_coverage_bps\": {},\n",
            self.geo_coverage_bps
        ));
        out.push_str(&format!(
            "    \"geo_coverage_pct\": \"{}\",\n",
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps)
        ));
        out.push_str(&format!("    \"ar7_verified\": {},\n", self.ar7_verified));
        out.push_str(&format!("    \"ar7_total\": {},\n", self.ar7_total));
        out.push_str(&format!("    \"quest_pins\": {}\n", self.quest_pins));
        out.push_str("  },\n");
        out.push_str("  \"pillars\": [\n");
        for (i, p) in self.pillars.iter().enumerate() {
            let eff = p.effective_bps();
            let gap = p.depth_gap_bps();
            let over = p.overstatement_bps();
            out.push_str("    {\n");
            out.push_str(&format!("      \"code\": \"{}\",\n", json_escape(p.code)));
            out.push_str(&format!(
                "      \"short_en\": \"{}\",\n",
                json_escape(p.short_en)
            ));
            out.push_str(&format!(
                "      \"title_en\": \"{}\",\n",
                json_escape(p.title_en)
            ));
            out.push_str(&format!(
                "      \"title_zh\": \"{}\",\n",
                json_escape(p.title_zh)
            ));
            out.push_str(&format!("      \"breadth_bps\": {},\n", p.breadth_bps));
            out.push_str(&format!("      \"depth_bps\": {},\n", p.depth_bps));
            out.push_str(&format!("      \"effective_bps\": {},\n", eff));
            out.push_str(&format!("      \"depth_gap_bps\": {},\n", gap));
            out.push_str(&format!("      \"overstatement_bps\": {},\n", over));
            out.push_str(&format!(
                "      \"breadth_pct\": \"{}\",\n",
                CompletionRollup::fmt_pct_x10(p.breadth_bps)
            ));
            out.push_str(&format!(
                "      \"depth_pct\": \"{}\",\n",
                CompletionRollup::fmt_pct_x10(p.depth_bps)
            ));
            out.push_str(&format!(
                "      \"effective_pct\": \"{}\",\n",
                CompletionRollup::fmt_pct_x10(eff)
            ));
            out.push_str(&format!(
                "      \"depth_gap_pct\": \"{}\",\n",
                CompletionRollup::fmt_pct_x10(gap)
            ));
            out.push_str(&format!(
                "      \"overstatement_pct\": \"{}\",\n",
                CompletionRollup::fmt_pct_x10(over)
            ));
            out.push_str(&format!(
                "      \"severity\": \"{}\",\n",
                json_escape(p.severity.label_en())
            ));
            out.push_str(&format!(
                "      \"severity_zh\": \"{}\",\n",
                json_escape(p.severity.label_zh())
            ));
            out.push_str(&format!(
                "      \"report70_ref\": \"{}\",\n",
                json_escape(p.report70_ref)
            ));
            out.push_str(&format!(
                "      \"verified_en\": \"{}\",\n",
                json_escape(p.verified_en)
            ));
            out.push_str(&format!(
                "      \"verified_zh\": \"{}\",\n",
                json_escape(p.verified_zh)
            ));
            out.push_str(&format!(
                "      \"open_gaps_en\": \"{}\",\n",
                json_escape(p.open_gaps_en)
            ));
            out.push_str(&format!(
                "      \"open_gaps_zh\": \"{}\"\n",
                json_escape(p.open_gaps_zh)
            ));
            if i + 1 < self.pillars.len() {
                out.push_str("    },\n");
            } else {
                out.push_str("    }\n");
            }
        }
        out.push_str("  ]\n");
        out.push_str("}\n");
        out
    }

    /// Canonical EN-first / ZH-auxiliary coverage banner for `[M]` Song Empire Worldview Atlas.
    pub fn format_atlas_banner(&self, filter_label: &str) -> String {
        format!(
            "Geo {} ({}/{}) · {} · {}/{} Regions · AR7 {}/{} · {} Quests · Filter: {} (缺口实估)",
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            self.geo_circuits_full,
            self.geo_circuits_total,
            self.rollup.format_honest_summary(),
            self.geo_regions_playable,
            self.geo_regions_total,
            self.ar7_verified,
            self.ar7_total,
            self.quest_pins,
            filter_label,
        )
    }

    /// Locale-aware `[M]` Atlas coverage banner sharing the exact SSOT rollup and geo metrics.
    pub fn format_atlas_banner_localized(
        &self,
        locale: UiLocale,
        filter_label: &str,
        banquets_done: u32,
        bounties_done: u32,
    ) -> String {
        let geo_s = CompletionRollup::fmt_pct_x10(self.geo_coverage_bps);
        let prod_s = CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps);
        let gap_s = CompletionRollup::fmt_pct_x10(self.rollup.unclosed_gap_bps);
        match locale {
            UiLocale::Zh => format!(
                "舆图大观 · 地理 {geo_s} ({}/{}) · 实装 {prod_s} (缺口 -{gap_s} · {}关键) · {}/{}域 · {}奇遇 · 御宴{banquets_done}/3 · 悬赏{bounties_done} · 筛选:{filter_label}",
                self.geo_circuits_full,
                self.geo_circuits_total,
                self.rollup.critical_gap_count,
                self.geo_regions_playable,
                self.geo_regions_total,
                self.quest_pins,
            ),
            UiLocale::En => format!(
                "Geo {geo_s} ({}/{}) · {} · {}/{} Regions · AR7 {}/{} · {} Quests · Bounties {bounties_done}",
                self.geo_circuits_full,
                self.geo_circuits_total,
                self.rollup.format_honest_summary(),
                self.geo_regions_playable,
                self.geo_regions_total,
                self.ar7_verified,
                self.ar7_total,
                self.quest_pins,
            ),
            UiLocale::Bilingual => self.format_atlas_banner(filter_label),
        }
    }

    /// Dynamic Chinese atlas header string avoiding hardcoded geographic percentages.
    pub fn format_atlas_title_zh(&self, region_area_wan_km2: u64) -> String {
        format!(
            "舆图大观 · 实测SRTM宋境 ({}万km² · {}/{}路覆盖 {})",
            region_area_wan_km2,
            self.geo_circuits_full,
            self.geo_circuits_total,
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
        )
    }

    /// Canonical Report-70 gap footer appended to the `[F10]` ArchViz Dev inspection card.
    pub fn format_archviz_gap_tail(&self) -> String {
        format!(
            "\nProd {} (Geo {} · Gap -{} · {} Crit) · [F10] ISO · [PgUp/Dn] Elev · [↑↓] Pitch · [F12] Gaps",
            CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps),
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            CompletionRollup::fmt_pct_x10(self.rollup.unclosed_gap_bps),
            self.rollup.critical_gap_count,
        )
    }

    /// Locale-aware Report-70 gap footer for the `[F10]` ArchViz inspection card (zero hardcoded `%`).
    pub fn format_archviz_gap_tail_localized(&self, locale: UiLocale) -> String {
        let prod_s = CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps);
        let geo_s = CompletionRollup::fmt_pct_x10(self.geo_coverage_bps);
        let gap_s = CompletionRollup::fmt_pct_x10(self.rollup.unclosed_gap_bps);
        let crit = self.rollup.critical_gap_count;
        match locale {
            UiLocale::Zh => format!(
                "\n实装 {prod_s} (地理 {geo_s} · 缺口 -{gap_s} · {crit}关键)\n[F10] 等距 · [PgUp/Dn] 升降 · [↑↓] 俯仰 · [F12] 缺口总账"
            ),
            UiLocale::En => self.format_archviz_gap_tail(),
            UiLocale::Bilingual => format!(
                "\n实装/Prod {prod_s} (地理/Geo {geo_s} · 缺口 -{gap_s} · {crit} Crit)\n[F10] 等距/ISO · [PgUp/Dn] 升降 · [↑↓] 俯仰 · [F12] 缺口"
            ),
        }
    }

    /// Canonical `[F12]` Tab 5 title line (zero em-dash tofu).
    pub fn format_anatomy_tab5_title(&self) -> String {
        format!(
            "Report-70 Honest Progress {} (Gap -{}) · 进度与缺口总账 [{}]",
            CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps),
            CompletionRollup::fmt_pct_x10(self.rollup.unclosed_gap_bps),
            self.state_hash_hex(),
        )
    }

    /// Locale-aware `[F12]` Tab 5 title line (zero em-dash tofu, zero hardcoded `%`).
    pub fn format_anatomy_tab5_title_localized(&self, locale: UiLocale) -> String {
        let prod_s = CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps);
        let gap_s = CompletionRollup::fmt_pct_x10(self.rollup.unclosed_gap_bps);
        let hash = self.state_hash_hex();
        match locale {
            UiLocale::Zh => {
                format!("江湖实估进度 {prod_s} (缺口 -{gap_s}) · 进度与缺口总账 [{hash}]")
            }
            UiLocale::En => format!("Report-70 Honest Progress {prod_s} (Gap -{gap_s}) [{hash}]"),
            UiLocale::Bilingual => self.format_anatomy_tab5_title(),
        }
    }

    /// Canonical `[F12]` Tab 5 body dynamically listing all pillars and open Critical/High gaps
    /// directly from `self.pillars` with zero hardcoded gap text or percentages.
    pub fn format_anatomy_tab5_body(&self) -> String {
        let r = &self.rollup;
        let mut rows = String::with_capacity(960);
        rows.push_str(&format!(
            "Geo {} ({}/{}) | Breadth {} vs Depth {} | Worst-3 Tail {} | Proxy Overstate +{}\n",
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            self.geo_circuits_full,
            self.geo_circuits_total,
            CompletionRollup::fmt_pct_x10(r.breadth_mean_bps),
            CompletionRollup::fmt_pct_x10(r.depth_mean_bps),
            CompletionRollup::fmt_pct_x10(r.worst3_depth_bps),
            CompletionRollup::fmt_pct_x10(r.proxy_inflation_bps),
        ));
        for (idx, p) in self.pillars.iter().enumerate() {
            let sev = match p.severity {
                GapSeverity::Critical => "CRIT",
                GapSeverity::High => "HIGH",
                GapSeverity::Moderate => "MOD ",
                GapSeverity::Low => "LOW ",
            };
            let eff_bps = p.effective_bps();
            rows.push_str(&format!(
                "{}. {:<12} {} {:>5} (B:{:>6} D:{:>5}) [{}]\n",
                idx + 1,
                p.short_en,
                ascii_gauge_12(eff_bps / 100),
                CompletionRollup::fmt_pct_x10(eff_bps),
                CompletionRollup::fmt_pct_x10(p.breadth_bps),
                CompletionRollup::fmt_pct_x10(p.depth_bps),
                sev,
            ));
        }

        let (target_sev, header) = if r.critical_gap_count > 0 {
            (
                GapSeverity::Critical,
                format!("CRITICAL GAPS ({}):", r.critical_gap_count),
            )
        } else if r.high_gap_count > 0 {
            (
                GapSeverity::High,
                format!("HIGH GAPS ({}, 0 Crit):", r.high_gap_count),
            )
        } else if r.moderate_gap_count > 0 {
            (
                GapSeverity::Moderate,
                format!("NEXT MOD GAPS ({}, 0 Crit/High):", r.moderate_gap_count),
            )
        } else {
            rows.push_str("ALL GAPS CLOSED (0 Crit, 0 High, 0 Mod)");
            return rows;
        };

        let mut open: Vec<&PillarProgress> = self
            .pillars
            .iter()
            .filter(|p| p.severity == target_sev)
            .collect();
        open.sort_by_key(|p| (p.depth_bps, p.code));
        rows.push_str(&header);
        for (i, p) in open.iter().enumerate() {
            let prefix = format!(
                "  [{}] {} ({}): ",
                i + 1,
                p.short_en,
                CompletionRollup::fmt_pct_x10(p.depth_bps),
            );
            rows.push('\n');
            rows.push_str(&format_wrapped_gap_en(&prefix, p.open_gaps_en, 88));
        }
        rows
    }

    /// Locale-aware `[F12]` Tab 5 body dynamically driven by `self.pillars` with zero hardcoded `%`
    /// and tight per-line column budgets so zero rows wrap inside the `564 px` card.
    pub fn format_anatomy_tab5_body_localized(&self, locale: UiLocale) -> String {
        if locale != UiLocale::Zh {
            return self.format_anatomy_tab5_body();
        }
        let r = &self.rollup;
        let mut rows = String::with_capacity(960);
        rows.push_str(&format!(
            "地理 {}({}/{}) | 表{}/深{} | 尾险{} | 防虚高+{}\n",
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            self.geo_circuits_full,
            self.geo_circuits_total,
            CompletionRollup::fmt_pct_x10(r.breadth_mean_bps),
            CompletionRollup::fmt_pct_x10(r.depth_mean_bps),
            CompletionRollup::fmt_pct_x10(r.worst3_depth_bps),
            CompletionRollup::fmt_pct_x10(r.proxy_inflation_bps),
        ));
        for (idx, p) in self.pillars.iter().enumerate() {
            let sev = match p.severity {
                GapSeverity::Critical => "关键",
                GapSeverity::High => "高优",
                GapSeverity::Moderate => "中度",
                GapSeverity::Low => "轻度",
            };
            let eff_bps = p.effective_bps();
            rows.push_str(&format!(
                "{}. {} {} {:>5} (表:{:>6} 深:{:>5}) [{}]\n",
                idx + 1,
                p.short_zh(),
                ascii_gauge_12(eff_bps / 100),
                CompletionRollup::fmt_pct_x10(eff_bps),
                CompletionRollup::fmt_pct_x10(p.breadth_bps),
                CompletionRollup::fmt_pct_x10(p.depth_bps),
                sev,
            ));
        }

        let (target_sev, header) = if r.critical_gap_count > 0 {
            (
                GapSeverity::Critical,
                format!("关键缺口 ({}):", r.critical_gap_count),
            )
        } else if r.high_gap_count > 0 {
            (
                GapSeverity::High,
                format!("高优缺口 ({} · 0关键):", r.high_gap_count),
            )
        } else if r.moderate_gap_count > 0 {
            (
                GapSeverity::Moderate,
                format!("待闭环中度缺口 ({} · 0关键/高优):", r.moderate_gap_count),
            )
        } else {
            rows.push_str("全部缺口已闭环 (0关键 · 0高优 · 0中度)");
            return rows;
        };

        let mut open: Vec<&PillarProgress> = self
            .pillars
            .iter()
            .filter(|p| p.severity == target_sev)
            .collect();
        open.sort_by_key(|p| (p.depth_bps, p.code));
        rows.push_str(&header);
        for (i, p) in open.iter().enumerate() {
            let prefix = format!(
                "  [{}] {} ({}): ",
                i + 1,
                p.short_zh(),
                CompletionRollup::fmt_pct_x10(p.depth_bps),
            );
            rows.push('\n');
            rows.push_str(&format_wrapped_gap_zh(&prefix, p.open_gaps_zh, 48));
        }
        rows
    }

    /// Canonical Beat 3 caption for M97+ `[F12]` Tab 5 Gap-Aware Ledger inspection.
    pub fn format_showcase_beat3_caption(&self) -> String {
        let gap_label = if self.rollup.critical_gap_count > 0 {
            "Critical Gaps"
        } else if self.rollup.high_gap_count > 0 {
            "High Gaps"
        } else {
            "Moderate Gaps"
        };
        format!(
            "M97-{} Beat 3 · [F12] Tab 5 Report-70 Gap-Aware Completion Ledger (进度与缺口) · Breadth vs Depth, Worst-3 Tail & {}",
            self.milestone_tag, gap_label,
        )
    }

    /// Canonical CinemaScope finale intertitle subtitle for M97+ showcases.
    pub fn format_showcase_finale_subtitle(&self) -> String {
        format!(
            "GEO {} ({}/{}) · PROD {} (GAP -{} · {} CRIT) · TAIL-RISK CRITIC · ZERO GREENWASHING · M97-{}",
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            self.geo_circuits_full,
            self.geo_circuits_total,
            CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps),
            CompletionRollup::fmt_pct_x10(self.rollup.unclosed_gap_bps),
            self.rollup.critical_gap_count,
            self.milestone_tag,
        )
    }

    /// Canonical Beat 4 caption for M97+ Worldview Atlas dual-% verification.
    pub fn format_showcase_beat4_caption(&self) -> String {
        format!(
            "M97-{} Beat 4 · Honest Dual-% Worldview Atlas (舆图大观) · Geo {} ({}/{}) Alongside Honest Prod {} & {} Crit",
            self.milestone_tag,
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            self.geo_circuits_full,
            self.geo_circuits_total,
            CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps),
            self.rollup.critical_gap_count,
        )
    }

    /// Canonical Beat 14 controller badge for M97+ safe-frame dual-view verification.
    pub fn format_showcase_beat14_badge(&self) -> String {
        format!(
            "[F9] Safe-Frame HUD · Dual View [F10] (ISO/ArchViz) · Geo {} / Prod {} · [F12] Gaps",
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps),
        )
    }

    /// Canonical caption for `WorldMapShot` (`ShowcaseKind::WorldMapCoverageAtlas`).
    pub fn format_world_map_shot_caption(&self) -> String {
        format!(
            "Song Empire Worldview Atlas · M97-{} (Geo {} {}/{} · Prod {} Gap-Aware · {}/{} Regions · AR7 {}/{} · {} Quests · 舆图大观)",
            self.milestone_tag,
            CompletionRollup::fmt_pct_x10(self.geo_coverage_bps),
            self.geo_circuits_full,
            self.geo_circuits_total,
            CompletionRollup::fmt_pct_x10(self.rollup.honest_overall_bps),
            self.geo_regions_playable,
            self.geo_regions_total,
            self.ar7_verified,
            self.ar7_total,
            self.quest_pins,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m97_completion_ledger_penalizes_unclosed_gaps_and_is_deterministic() {
        let r1 = CompletionRollup::canonical();
        let r2 = CompletionRollup::canonical();
        assert_eq!(r1, r2, "Completion ledger must be bit-exact deterministic");
        assert!(
            r1.breadth_mean_bps > r1.honest_overall_bps,
            "Honest gap-aware completion ({}) must stay strictly below breadth-only average ({})",
            r1.honest_overall_bps,
            r1.breadth_mean_bps
        );
        assert!(r1.worst3_depth_bps <= r1.depth_mean_bps);
        assert_eq!(
            u32::from(r1.honest_overall_bps) + u32::from(r1.unclosed_gap_bps),
            10_000
        );
        assert_eq!(
            r1.critical_gap_count, 0,
            "M98-M100 closed both Report-70 Critical gaps (CharGen & ZeroClip) honestly"
        );
        assert_eq!(
            r1.high_gap_count, 0,
            "M101-M103 closed all three Report-70 High gaps (QA/BlindPlaytest, Outer Macro Interiors/Pebbles, CharGen 72j/Morph/Headwear) honestly"
        );
        assert_eq!(
            r1.moderate_gap_count, 7,
            "7 pillars retain explicit real Moderate sub-gaps (zero greenwashing)"
        );
        assert_eq!(
            r1.low_gap_count, 1,
            "DUAL_VIEW_TOOLING reached Low severity in M110 while retaining explicit open sub-gaps"
        );
        assert!(
            r1.unclosed_gap_bps >= 1_000 && r1.honest_overall_bps < 9_000,
            "Honest completion ({}) must stay strictly below 90% while 7 real Moderate sub-gaps & 0 human sessions remain open",
            r1.honest_overall_bps
        );
        let md = r1.to_markdown(&JIANGHU_COMPLETION_PILLARS);
        assert!(md.contains("CHARGEN_BIOMECH_V2"));
        assert!(md.contains("ZEROCLIP_PHYSICS_SDF"));
        assert!(md.contains("ASSET_PBR_FIDELITY"));
        assert!(md.contains("Honest Full-Game Completion"));
        assert!(md.contains("0 Critical"));
    }

    #[test]
    fn m97_completion_ledger_negative_control_rejects_breadth_inflation() {
        let hollow = [PillarCompletionSpec {
            code: "NEG_CTRL_HOLLOW_SHELL",
            short_en: "Hollow",
            title_en: "Hollow 100% Surface Shell",
            title_zh: "空壳反例",
            breadth_bps: 10_000,
            depth_bps: 2_000,
            severity: GapSeverity::Critical,
            report70_ref: "Negative Control",
            verified_en: "Empty stubs exist",
            verified_zh: "仅占位",
            open_gaps_en: "80% depth missing",
            open_gaps_zh: "80%深度缺失",
        }];
        assert!(
            hollow[0].effective_bps() <= 2_800,
            "100% breadth must never inflate 20% depth above 28% (got {})",
            hollow[0].effective_bps()
        );
        let roll = CompletionRollup::evaluate(&hollow);
        assert!(
            roll.honest_overall_bps <= 4_000,
            "Hollow prototype rollup must stay <= 40% (got {})",
            roll.honest_overall_bps
        );
        assert!(
            roll.proxy_inflation_bps >= 6_000,
            "Proxy inflation delta must expose >= 60% overstatement"
        );
    }

    #[test]
    fn m101_unified_progress_snapshot_json_is_valid_deterministic_and_synced_with_markdown() {
        let s1 = UnifiedProgressSnapshot::canonical();
        let s2 = UnifiedProgressSnapshot::canonical();
        assert_eq!(
            s1, s2,
            "UnifiedProgressSnapshot must be bit-exact deterministic"
        );

        let json1 = s1.to_json();
        let json2 = s2.to_json();
        assert_eq!(
            json1, json2,
            "to_json() must be deterministic byte-for-byte"
        );

        let md = s1.to_markdown();
        assert_eq!(md, s1.rollup.to_markdown(&JIANGHU_COMPLETION_PILLARS));

        let parsed: serde_json::Value =
            serde_json::from_str(&json1).expect("to_json() must emit valid RFC 8259 JSON");
        assert_eq!(parsed["schema_version"].as_u64(), Some(1));
        assert_eq!(parsed["milestone_tag"].as_str(), Some("M112"));
        assert_eq!(s1.rollup.breadth_mean_bps, 9_812);
        assert_eq!(s1.rollup.depth_mean_bps, 8_768);
        assert_eq!(s1.rollup.worst3_depth_bps, 8_500);
        assert_eq!(s1.rollup.honest_overall_bps, 8_935);
        assert_eq!(s1.rollup.unclosed_gap_bps, 1_065);
        assert_eq!(s1.rollup.proxy_inflation_bps, 877);
        let expected_hash = s1.state_hash_hex();
        assert_eq!(
            parsed["state_hash_hex"].as_str(),
            Some(expected_hash.as_str())
        );
        assert!(md.contains(&expected_hash));

        let rollup = &parsed["rollup"];
        assert_eq!(
            rollup["honest_overall_bps"].as_u64(),
            Some(u64::from(s1.rollup.honest_overall_bps))
        );
        assert_eq!(
            rollup["unclosed_gap_bps"].as_u64(),
            Some(u64::from(s1.rollup.unclosed_gap_bps))
        );
        assert_eq!(
            rollup["breadth_mean_bps"].as_u64(),
            Some(u64::from(s1.rollup.breadth_mean_bps))
        );
        assert_eq!(
            rollup["depth_mean_bps"].as_u64(),
            Some(u64::from(s1.rollup.depth_mean_bps))
        );
        assert_eq!(
            rollup["worst3_depth_bps"].as_u64(),
            Some(u64::from(s1.rollup.worst3_depth_bps))
        );
        assert_eq!(
            rollup["proxy_inflation_bps"].as_u64(),
            Some(u64::from(s1.rollup.proxy_inflation_bps))
        );
        assert_eq!(
            rollup["honest_overall_pct"].as_str(),
            Some(CompletionRollup::fmt_pct_x10(s1.rollup.honest_overall_bps).as_str())
        );
        assert!(md.contains(rollup["honest_overall_pct"].as_str().unwrap()));
        assert!(md.contains(rollup["unclosed_gap_pct"].as_str().unwrap()));
        assert!(md.contains(rollup["breadth_mean_pct"].as_str().unwrap()));
        assert!(md.contains(rollup["depth_mean_pct"].as_str().unwrap()));
        assert!(md.contains(rollup["worst3_depth_pct"].as_str().unwrap()));
        assert!(md.contains(rollup["proxy_inflation_pct"].as_str().unwrap()));

        let geo = &parsed["geo"];
        assert_eq!(geo["geo_circuits_full"].as_u64(), Some(23));
        assert_eq!(geo["geo_circuits_total"].as_u64(), Some(23));
        assert_eq!(geo["geo_regions_playable"].as_u64(), Some(31));
        assert_eq!(geo["geo_regions_total"].as_u64(), Some(31));
        assert_eq!(geo["geo_coverage_bps"].as_u64(), Some(10_000));
        assert_eq!(geo["geo_coverage_pct"].as_str(), Some("100.0%"));
        assert_eq!(geo["ar7_verified"].as_u64(), Some(86));
        assert_eq!(geo["ar7_total"].as_u64(), Some(86));
        assert_eq!(geo["quest_pins"].as_u64(), Some(19));

        let pillars = parsed["pillars"]
            .as_array()
            .expect("pillars must serialize as a JSON array");
        assert_eq!(pillars.len(), 8);
        for (jv, spec) in pillars.iter().zip(JIANGHU_COMPLETION_PILLARS.iter()) {
            assert_eq!(jv["code"].as_str(), Some(spec.code));
            assert_eq!(
                jv["breadth_bps"].as_u64(),
                Some(u64::from(spec.breadth_bps))
            );
            assert_eq!(jv["depth_bps"].as_u64(), Some(u64::from(spec.depth_bps)));
            assert_eq!(
                jv["effective_bps"].as_u64(),
                Some(u64::from(spec.effective_bps()))
            );
            assert_eq!(
                jv["depth_gap_bps"].as_u64(),
                Some(u64::from(spec.depth_gap_bps()))
            );
            assert_eq!(jv["severity"].as_str(), Some(spec.severity.label_en()));
            assert!(md.contains(spec.code));
        }
    }

    const fn make_mutated_pillars() -> [PillarProgress; 8] {
        let mut p = JIANGHU_COMPLETION_PILLARS;
        p[0].depth_bps = 9_200;
        p[0].severity = GapSeverity::Low;
        p[0].open_gaps_en = "Only polish passes left on outer macro interiors";
        p[0].open_gaps_zh = "外域宏城仅剩细节打磨";
        p[7].depth_bps = 4_000;
        p[7].severity = GapSeverity::Critical;
        p[7].open_gaps_en = "Synthetic critical QA defect proving zero hardcoded HUD text";
        p[7].open_gaps_zh = "合成关键质检缺陷证明无硬编码";
        p
    }

    const MUTATED_PILLARS: [PillarProgress; 8] = make_mutated_pillars();

    #[test]
    fn m101_dynamic_pillar_mutation_changes_all_ui_formatters_negative_control() {
        let base = UnifiedProgressSnapshot::canonical();
        let mutated =
            UnifiedProgressSnapshot::new("M101-MUT", &MUTATED_PILLARS, 19, 23, 27, 31, 80, 86, 15);

        assert_ne!(
            base.rollup.honest_overall_bps, mutated.rollup.honest_overall_bps,
            "mutated pillars must change honest_overall_bps"
        );
        assert_ne!(base.geo_coverage_bps, mutated.geo_coverage_bps);
        assert_eq!(mutated.geo_coverage_bps, 8_260);
        assert_ne!(base.state_hash_hex(), mutated.state_hash_hex());

        let base_pct = CompletionRollup::fmt_pct_x10(base.rollup.honest_overall_bps);
        let mut_pct = CompletionRollup::fmt_pct_x10(mutated.rollup.honest_overall_bps);
        assert_ne!(base_pct, mut_pct);

        let b_atlas = base.format_atlas_banner("All 23");
        let m_atlas = mutated.format_atlas_banner("All 23");
        assert_ne!(b_atlas, m_atlas);
        assert!(m_atlas.contains("Geo 82.6% (19/23)"));
        assert!(m_atlas.contains(&mut_pct));
        assert!(m_atlas.contains("1 Crit"));
        assert!(m_atlas.contains("27/31 Regions"));
        assert!(m_atlas.contains("AR7 80/86"));
        assert!(m_atlas.contains("15 Quests"));
        assert!(!m_atlas.contains(&base_pct));

        let b_atlas_zh = base.format_atlas_banner_localized(UiLocale::Zh, "全23路", 2, 4);
        let m_atlas_zh = mutated.format_atlas_banner_localized(UiLocale::Zh, "全23路", 2, 4);
        assert_ne!(b_atlas_zh, m_atlas_zh);
        assert!(b_atlas_zh.starts_with("舆图大观 · 地理 100.0% (23/23) · 实装 "));
        assert!(m_atlas_zh.contains("地理 82.6% (19/23)"));
        assert!(m_atlas_zh.contains("1关键"));
        assert_ne!(
            base.format_atlas_banner_localized(UiLocale::En, "All 23", 2, 4),
            mutated.format_atlas_banner_localized(UiLocale::En, "All 23", 2, 4),
        );

        let b_arch = base.format_archviz_gap_tail();
        let m_arch = mutated.format_archviz_gap_tail();
        assert_ne!(b_arch, m_arch);
        assert!(m_arch.contains("Geo 82.6%"));
        assert!(m_arch.contains(&mut_pct));
        assert!(m_arch.contains("1 Crit"));
        assert!(!m_arch.contains("Geo 100.0%"));

        let b_arch_zh = base.format_archviz_gap_tail_localized(UiLocale::Zh);
        let m_arch_zh = mutated.format_archviz_gap_tail_localized(UiLocale::Zh);
        assert_ne!(b_arch_zh, m_arch_zh);
        assert!(b_arch_zh.contains("实装 ") && b_arch_zh.contains("缺口总账"));
        assert!(m_arch_zh.contains("地理 82.6%") && m_arch_zh.contains("1关键"));

        let b_tab5_title = base.format_anatomy_tab5_title();
        let m_tab5_title = mutated.format_anatomy_tab5_title();
        assert_ne!(b_tab5_title, m_tab5_title);
        assert!(m_tab5_title.contains(&mut_pct));
        assert!(m_tab5_title.contains(&mutated.state_hash_hex()));
        assert!(!m_tab5_title.contains('\u{2014}'));

        let b_tab5_title_zh = base.format_anatomy_tab5_title_localized(UiLocale::Zh);
        let m_tab5_title_zh = mutated.format_anatomy_tab5_title_localized(UiLocale::Zh);
        assert_ne!(b_tab5_title_zh, m_tab5_title_zh);
        assert!(b_tab5_title_zh.starts_with("江湖实估进度 "));
        assert!(m_tab5_title_zh.contains(&mut_pct) && !m_tab5_title_zh.contains('\u{2014}'));

        let b_tab5_body_zh = base.format_anatomy_tab5_body_localized(UiLocale::Zh);
        let m_tab5_body_zh = mutated.format_anatomy_tab5_body_localized(UiLocale::Zh);
        assert_ne!(b_tab5_body_zh, m_tab5_body_zh);
        assert!(b_tab5_body_zh.contains("待闭环中度缺口 (7 · 0关键/高优):"));
        assert!(b_tab5_body_zh.contains("双真质检 (83.5%)"));
        assert!(m_tab5_body_zh.contains("关键缺口 (1):"));
        assert!(m_tab5_body_zh.contains("合成关键质检缺陷证明无硬编码"));
        assert!(!b_tab5_body_zh.contains('\u{2014}') && !m_tab5_body_zh.contains('\u{2014}'));
        assert!(
            !b_tab5_body_zh.contains('…') && !b_tab5_body_zh.contains("..."),
            "VIS-20: Tab 5 ZH must never mid-word truncate open gaps"
        );
        for g_idx in 1..=usize::from(base.rollup.moderate_gap_count) {
            assert!(
                b_tab5_body_zh.contains(&format!("[{g_idx}]")),
                "VIS-20: Tab 5 ZH must display all 7/7 open moderate gaps (missing [{g_idx}])"
            );
        }
        for line in b_tab5_body_zh.lines() {
            assert!(
                line.chars().count() <= 54,
                "Tab 5 ZH row too wide for card budget: `{line}`"
            );
        }

        let b_tab5_body = base.format_anatomy_tab5_body();
        let m_tab5_body = mutated.format_anatomy_tab5_body();
        assert_ne!(b_tab5_body, m_tab5_body);
        assert!(b_tab5_body.contains("NEXT MOD GAPS (7, 0 Crit/High):"));
        assert!(b_tab5_body.contains("DualTruthQA (83.5%)"));
        assert!(b_tab5_body.contains("Atlas&Rooms (85.5%)"));
        assert!(b_tab5_body.contains("Life&Econ (86.0%)"));
        assert!(
            !b_tab5_body.contains("..."),
            "VIS-20: Tab 5 EN must never mid-word truncate open gaps"
        );
        for g_idx in 1..=usize::from(base.rollup.moderate_gap_count) {
            assert!(
                b_tab5_body.contains(&format!("[{g_idx}]")),
                "VIS-20: Tab 5 EN must display all 7/7 open moderate gaps (missing [{g_idx}])"
            );
        }
        assert!(m_tab5_body.contains("CRITICAL GAPS (1):"));
        assert!(
            m_tab5_body.contains("Synthetic critical QA defect proving zero hardcoded HUD text")
        );
        assert!(!b_tab5_body.contains('\u{2014}'));
        assert!(!m_tab5_body.contains('\u{2014}'));

        let b_beat3 = base.format_showcase_beat3_caption();
        let m_beat3 = mutated.format_showcase_beat3_caption();
        assert_ne!(b_beat3, m_beat3);
        assert!(b_beat3.contains("M97-M112") && b_beat3.contains("Moderate Gaps"));
        assert!(m_beat3.contains("M97-M101-MUT") && m_beat3.contains("Critical Gaps"));

        let b_finale = base.format_showcase_finale_subtitle();
        let m_finale = mutated.format_showcase_finale_subtitle();
        assert_ne!(b_finale, m_finale);
        assert!(m_finale.contains("GEO 82.6% (19/23)"));
        assert!(m_finale.contains(&format!("PROD {mut_pct}")));
        assert!(m_finale.contains("1 CRIT"));
        assert!(m_finale.contains("M97-M101-MUT"));

        let b_beat4 = base.format_showcase_beat4_caption();
        let m_beat4 = mutated.format_showcase_beat4_caption();
        assert_ne!(b_beat4, m_beat4);
        assert!(m_beat4.contains("Geo 82.6% (19/23)"));
        assert!(m_beat4.contains(&mut_pct));

        let b_beat14 = base.format_showcase_beat14_badge();
        let m_beat14 = mutated.format_showcase_beat14_badge();
        assert_ne!(b_beat14, m_beat14);
        assert!(m_beat14.contains("Geo 82.6%"));
        assert!(m_beat14.contains(&mut_pct));

        let b_mapshot = base.format_world_map_shot_caption();
        let m_mapshot = mutated.format_world_map_shot_caption();
        assert_ne!(b_mapshot, m_mapshot);
        assert!(m_mapshot.contains("Geo 82.6% 19/23"));
        assert!(m_mapshot.contains(&mut_pct));
        assert!(m_mapshot.contains("27/31 Regions"));
        assert!(m_mapshot.contains("AR7 80/86"));
        assert!(m_mapshot.contains("15 Quests"));

        let parsed: serde_json::Value =
            serde_json::from_str(&mutated.to_json()).expect("mutated snapshot JSON must be valid");
        assert_eq!(parsed["milestone_tag"].as_str(), Some("M101-MUT"));
        assert_eq!(parsed["geo"]["geo_coverage_bps"].as_u64(), Some(8_260));
        assert_eq!(parsed["rollup"]["critical_gap_count"].as_u64(), Some(1));
    }
}
