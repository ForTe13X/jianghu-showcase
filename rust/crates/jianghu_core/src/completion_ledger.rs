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
pub const CANONICAL_MILESTONE_TAG: &str = "M111";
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

/// Canonical 8-pillar honest completion ledger for *Xingzhe Jianghu* (`M97–M111`).
/// Audited directly against repository state and Report 70's 5 Struggles & 7 Laws (zero greenwashing).
pub const JIANGHU_COMPLETION_PILLARS: [PillarCompletionSpec; 8] = [
    PillarCompletionSpec {
        code: "WORLD_ATLAS_BREADTH",
        short_en: "Atlas&Rooms",
        title_en: "World Geography, 23 Circuits & Cutaway Interiors",
        title_zh: "大宋二十三路版图与建筑室内剖面",
        breadth_bps: 10_000,
        depth_bps: 8_350,
        severity: GapSeverity::Moderate,
        report70_ref: "Struggle 1 · Absorption Gap (M102 + M111 West Lake & Qinghe)",
        verified_en: "23/23 circuits (100.0% geo), 31/31 playable regions, <=3/3 GPU LRU cap, 16 Core Hub + 18/18 outer macro cities (R14-R31) deterministic walkable cutaway interiors (44/44 BFS rooms, 52 doorways >=1.8m, 199 solid props), 18/18 MacroPadExclusionZones suppressing 2,249/2,249 pad pebbles, plus M111 West Lake interactive skiff crossing, boarding sightline/passenger canopy cutaway, Su Causeway hillside planting, lotus beds, ten-sided pagoda plinth & Qinghe tea-shop counter cutaway",
        verified_zh: "23路100%地理覆盖、31域直达、<=3/3 GPU LRU、核心镇16栋+18/18外域宏城(R14-R31)确定性可入剖面室内(44/44 BFS房间/52门洞>=1.8m/199实心家具)、18/18台基禁区清除2249碎石，及M111西湖画舫渡船/登船视线与船篷剖切/苏堤山体植栽/荷田/十面塔座与清河茶果铺柜台剖切",
        open_gaps_en: "Live 3D Bevy cutaway mesh streaming for the 18 outer macro interiors remains open (currently verified in deterministic world/BFS/prop kernel)",
        open_gaps_zh: "18座外域宏城室内的Bevy实机3D剖面网格流式加载待接通（当前已由确定性世界与BFS/家具核实证）",
    },
    PillarCompletionSpec {
        code: "CHARGEN_BIOMECH_V2",
        short_en: "CharGen v2",
        title_en: "Character Diversity, Rig Fidelity & Biomechanics",
        title_zh: "角色多样性、骨骼精度与仿生步态",
        breadth_bps: 9_750,
        depth_bps: 8_750,
        severity: GapSeverity::Moderate,
        report70_ref: "Report 70 §3.1 & Report 75 · M98/M103/M106/M111 CharGen & Fitted Cast",
        verified_en: "64B ResidentDNA v2.1 (historical_song_strict 0/10,000 garment/footwear mismatches + 45 deg APoseCalibration45, 132/132 unique, 10k SoA 640KB), CC0 song_citizen_72j_base.glb (72-joint + 8 morphs + 5 PBR + AR7 1.7200m), live CharGenMorphWeights, 16 centered Song hats (|z|<=0.012m), +0.50mm sole guard, plus M111 fitted travelling coat/breeches/leg wraps, Gu bespoke face, moving face/eyelid/iris expressions, bound hair locks, 2-band reflected counter portrait lighting & bridge/lake heel transfer",
        verified_zh: "64B基因v2.1(0/10000服饰鞋履冲突+45度肩部矫正·132/132唯一·万民SoA)、自研CC0 72关节8形态5材质素模(AR7 1.7200m)、实机CharGenMorphWeights、全16款宋帽居中、+0.50mm鞋底护盾，及M111贴合行衣/袴裤/绑腿、顾掌柜专属面容、活动眉眼瞳孔神态、束发随转、柜台双段反射人像布光与桥埠脚跟重心转换",
        open_gaps_en: "Artist-sculpted pore/normal maps & live swap of 132 HM08 instances onto song_citizen_72j_base.glb remain open",
        open_gaps_zh: "仍缺美术精雕皮肤毛孔法线贴图及132名HM08人群实机切换至song_citizen_72j_base.glb",
    },
    PillarCompletionSpec {
        code: "ZEROCLIP_PHYSICS_SDF",
        short_en: "ZeroClip SDF",
        title_en: "Exact Zero-Clip Geometry & Whole-Scene Physics",
        title_zh: "精确零穿模与全场景刚柔物理",
        breadth_bps: 9_500,
        depth_bps: 8_600,
        severity: GapSeverity::Moderate,
        report70_ref: "Struggle 2-3 · Law 4 (M99 v14/v15 + M109/M111 Live 60Hz Crowd)",
        verified_en: "Exact Möller TriangleBvh, 4x swept-capsule CCD, single-sided OGC cloth bubble, Whole-Scene FurnAffordanceSDF (4,883->0 tris across 32 frames), 6-DoF slope settling (0.00mm sink), M109 live 60 Hz Bevy ECS ZeroClipRuntimePlugin (64-actor Qinghe 97.55mm->0.000mm in 260us <= 500us), plus M111 walkable market contact probes, prop breakage/restore scene refresh, active-region displayed-root audit & readback-safe single-pass root displacement",
        verified_zh: "精确Möller三角面BVH、4x扫掠胶囊CCD、单面OGC布料安全泡、全场景家具SDF(32帧4883->0)、6-DoF坡面沉降(0.00mm)、M109实机60Hz人群零穿插件(清河64人97.55mm->0.000mm耗时260us<=500us)，及M111可步集市几何接触探针、物件损毁恢复刷新、活跃域实显根节点核验与防重复位移护栏",
        open_gaps_en: "GPU skin-matrix readback for full 100k Tier-2 distant actors & all 18 outer-region interiors remain open",
        open_gaps_zh: "十万Tier-2远景人群GPU蒙皮矩阵回读及18座外域宏城室内零穿仍待接通",
    },
    PillarCompletionSpec {
        code: "ASSET_PBR_FIDELITY",
        short_en: "Assets&PBR",
        title_en: "3D Asset Sculpting, PBR Surfaces & Botaniq Flora",
        title_zh: "3D资产精雕、PBR材质与植被生态",
        breadth_bps: 9_850,
        depth_bps: 8_800,
        severity: GapSeverity::Moderate,
        report70_ref: "Struggle 1 & #6 · M100/M107/M111 Hero GLB, KTX2 & Qinghe Roofs/Flora",
        verified_en: "M107 15/15 (100%) PoT Songti signage PNGs, 45 Khronos-verified Zstd-18 BC7/BC5 Wave-5 .ktx2 + 141-entry manifest + live Bevy ktx2_runtime.rs loader, 7/7 Wave 5A/5B (115,348 tris) + 16/16 upgraded Wave 1-4 Yingzao Fashi hero GLBs (11.05x 20.4k->225.8k tris, AR7 max 2.48%), 6-DoF slope validator, plus M111 Qinghe 4-rafter closed tiled roofs, surveyed-beam market linen awnings with headroom, river willow/ginkgo fork canopies, wet/worn pier timber & rice-paper/paper-lamp exposure grade",
        verified_zh: "M107 15/15二次幂宋体招牌贴图、45张Khronos校验Wave-5 .ktx2+141项清单+实机ktx2_runtime加载、7/7 Wave5+16/16 Wave1-4营造法式地标精雕升级(11.05x 22.58万面·AR7最大2.48%)、6-DoF坡面校验，及M111清河四椽闭拢瓦顶、实测梁架市集布篷净空、河岸柳杏分叉树冠、栈桥湿木水纹与宣纸灯影曝光校色",
        open_gaps_en: "Wave 1-4 bulk KTX2 texture cook & distant clutter LODs remain open",
        open_gaps_zh: "Wave 1-4批量KTX2纹理烘焙与远景杂物LOD仍待补齐",
    },
    PillarCompletionSpec {
        code: "COMBAT_BOSSES_DUNGEONS",
        short_en: "Combat&Boss",
        title_en: "Real-Time ACT Combat, Bosses & PCG Crypts",
        title_zh: "实时武学战斗、首领连战与地宫",
        breadth_bps: 9_600,
        depth_bps: 8_600,
        severity: GapSeverity::Moderate,
        report70_ref: "M80/M83/M88/M106 Outer Bosses & Crypts Audit",
        verified_en: "3-page Offering Deck, 6-tier Sekiro/Wukong Boss Gauntlet (6/6 skilled vs 1/6 novice), 6 PCG crypts + Stormveil citadel, M106 10/10 outer Wave 4-5B bespoke local bosses (26 phases, skilled 100.0% vs novice 3.3% win rate) & 10/10 secret underground crypt entrances (37 BFS rooms, 77 destructible props, 10/10 shortcuts, 6/6 anti-tautology controls)",
        verified_zh: "三页供物技能盘、六阶只狼/悟空首领连战、六座PCG铜镜地宫与立体悬城、M106 10/10外域4-5B专属首领(26阶段·熟手100.0%对新手3.3%胜率)与10/10地下暗窟入口(37连通地室/77可毁物理家具/10捷径/6反例全过)",
        open_gaps_en: "Live 3D Bevy subterranean crypt level-streaming & bespoke sculpted outer-boss rig meshes remain open",
        open_gaps_zh: "仍缺地下暗窟的Bevy实机3D关卡流式加载与外域专属首领精雕骨骼网格",
    },
    PillarCompletionSpec {
        code: "LIVING_SOCIETY_ECONOMY",
        short_en: "Life&Econ",
        title_en: "100k Society, Gastronomy, Supply Chain & Bounties",
        title_zh: "十万民生、神级庖厨、商道与御榜悬赏",
        breadth_bps: 9_600,
        depth_bps: 8_400,
        severity: GapSeverity::Moderate,
        report70_ref: "M45/M48/M90/M92/M95/M105 & Report-74 Audit",
        verified_en: "100k/20M SoA (0.073 ms/tick), 13-thinker cohort (0 viol), 48-commodity DAG, 4-stage culinary/banquets/bounties, M105 8-chapter biopic campaign across 31/31 regions, 23/23 inter-circuit famine/flood/smuggling crises (100% conservation), 32-source spatial acoustics (<0.02 ms), and 8/8 LOD0 SLM firewall (0 leaks, 0 FP)",
        verified_zh: "10万/2000万级SoA内核、十三哲自驱零违例、48品物产链、四阶庖厨/御宴/御榜、M105横跨31/31域八章列传主线、23/23路灾异与盐茶商潮(100%守恒)、32声源空间声学(<0.02 ms)与8/8 LOD0小模型防火墙(0泄漏/0误杀)",
        open_gaps_en: "Live Bevy UI quest-journal HUD & optional local GPU SLM weights behind the verified firewall remain open",
        open_gaps_zh: "仍缺Bevy实机列传任务志UI界面及防火墙后方的可选本地GPU小模型权重接入",
    },
    PillarCompletionSpec {
        code: "DUAL_VIEW_TOOLING",
        short_en: "DualView",
        title_en: "Dual View Modes (Iso Play vs ArchViz Dev) & Authoring",
        title_zh: "双视角模式（等距实战/建筑运维）与开发工具链",
        breadth_bps: 9_950,
        depth_bps: 9_300,
        severity: GapSeverity::Low,
        report70_ref: "Law 5 · Zero-Recompile Spec Plane & M104/M106/M110/M111 Guoman UI",
        verified_en: "Unified PlayIsometric vs ArchVizDev [F10], default Chinese UiLocale::Zh across all player-facing HUD/Options/Atlas/ArchViz/[F12] surfaces, M110 selectable zero-recompile Guoman Huijuan vs Song Photoreal dual art-style mode [Ctrl+F8]/[O], 5/5 hand-painted ink-wash cutscene plates & RGBA half-body portraits, Heluo-style teal-cyan multi-solution branching RPG choice UI [Ctrl+G], unified single corner 12-Shichen clock + sliding ink compass bearings (720p..4K zero-overlap), Law-5 live JSON spec playback ([Ctrl+F6]/--spec-play) + FNV-1a <0.1 ms hot-reload, unified cross-engine dashboard",
        verified_zh: "等距实战与[F10]建筑检视双模式、玩家界面全量默认中文UiLocale::Zh(HUD/选项/舆图/建筑检视/[F12])、M110零重编国漫绘卷/写实古韵双画风[Ctrl+F8]/[O]切换、5/5手绘水墨国漫过场插画与RGBA立绘、河洛青碧多解分支奇遇UI[Ctrl+G]、统一地名十二时辰角标与滑动水墨罗盘(720p至4K零重叠)、第5铁律[Ctrl+F6] JSON规格实机回放热重载及跨引擎进度仪表盘",
        open_gaps_en: "Dual-GPU 4090+8060S DX12 capture split & migrating legacy M0-M96 Rust beats to JSON specs remain open",
        open_gaps_zh: "双GPU 4090+8060S DX12分工捕获管线及将既有M0-M96 Rust巡演镜头迁移至JSON规格待完成",
    },
    PillarCompletionSpec {
        code: "DUAL_TRUTH_QA_CRITICS",
        short_en: "DualTruthQA",
        title_en: "Dual-Truth Critics, Tail-Risk Gates & Human Playtest",
        title_zh: "双重真值质检、尾险门禁与真人实玩",
        breadth_bps: 9_800,
        depth_bps: 8_100,
        severity: GapSeverity::Moderate,
        report70_ref: "Law 1 · Tail-Risk + Ratchet + M101/M108 Playtest",
        verified_en: "Unified SSOT UNIFIED_PROGRESS_SNAPSHOT.json + check_progress_sync.py, 21-axis auto-ratcheting tools/critic_policy.json + check_critic_ratchet.py, 380+ Rust + 100+ Python tests, 9-axis tail-risk SOTA + 12-discipline + 13-axis CityArch critics, M108 live --record-playtest / [Shift+F12] client telemetry recorder + tools/record_human_playtest.py intake/SUS questionnaire + Chinese volunteer guide verified end-to-end",
        verified_zh: "统一进度SSOT快照与防漂移门禁、21轴单调棘轮质检策略、380+ Rust与100+ Python单测、九轴尾险SOTA/十二科/十三轴城建评审、M108实机--record-playtest/[Shift+F12]遥测录制器+tools/record_human_playtest.py真人接入/SUS问卷及中文志愿试玩指南全链路验证",
        open_gaps_en: "0 external independent human blind playtest sessions recorded yet across the 31-region client (live recorder, intake CLI & Chinese volunteer guide ready; awaiting external human participants)",
        open_gaps_zh: "31域客户端尚有0场外部独立真人盲测记录（实机录制、接入CLI与中文志愿指南已就绪，待外部真人参与）",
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

/// Extracts the primary gap clause without em-dash tofu for compact HUD cards,
/// truncating cleanly on a word boundary so rows fit inside the `564 px` Tab 5 card.
fn compact_gap_clause(open_gaps_en: &str, max_chars: usize) -> String {
    let first = open_gaps_en
        .split(';')
        .next()
        .unwrap_or(open_gaps_en)
        .trim()
        .replace('\u{2014}', " - ");
    if first.chars().count() <= max_chars {
        return first;
    }
    let keep = max_chars.saturating_sub(3);
    let prefix: String = first.chars().take(keep).collect();
    let trimmed = match prefix.rfind(' ') {
        Some(idx) if idx > keep / 2 => prefix[..idx].trim_end(),
        _ => prefix.trim_end(),
    };
    format!("{trimmed}...")
}

/// Extracts a concise Chinese gap summary bounded by `max_chars` without em-dash tofu,
/// guaranteeing zero horizontal wrap inside the `564 px` `[F12]` Tab 5 card.
fn compact_gap_clause_zh(open_gaps_zh: &str, max_chars: usize) -> String {
    let first = open_gaps_zh
        .split(['；', ';'])
        .next()
        .unwrap_or(open_gaps_zh)
        .trim()
        .replace('\u{2014}', " - ");
    if first.chars().count() <= max_chars {
        return first;
    }
    let keep = max_chars.saturating_sub(1);
    let prefix: String = first.chars().take(keep).collect();
    format!("{prefix}…")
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
        for (i, p) in open.iter().take(3).enumerate() {
            rows.push_str(&format!(
                "\n  [{}] {} ({}): {}",
                i + 1,
                p.short_en,
                CompletionRollup::fmt_pct_x10(p.depth_bps),
                compact_gap_clause(p.open_gaps_en, 62),
            ));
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
        for (i, p) in open.iter().take(3).enumerate() {
            rows.push_str(&format!(
                "\n  [{}] {} ({}): {}",
                i + 1,
                p.short_zh(),
                CompletionRollup::fmt_pct_x10(p.depth_bps),
                compact_gap_clause_zh(p.open_gaps_zh, 26),
            ));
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
            r1.unclosed_gap_bps >= 1_200 && r1.honest_overall_bps < 9_000,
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
        assert_eq!(parsed["milestone_tag"].as_str(), Some("M111"));
        assert_eq!(s1.rollup.breadth_mean_bps, 9_756);
        assert_eq!(s1.rollup.depth_mean_bps, 8_612);
        assert_eq!(s1.rollup.worst3_depth_bps, 8_283);
        assert_eq!(s1.rollup.honest_overall_bps, 8_782);
        assert_eq!(s1.rollup.unclosed_gap_bps, 1_218);
        assert_eq!(s1.rollup.proxy_inflation_bps, 974);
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
        assert!(b_tab5_body_zh.contains("双真质检 (81.0%)"));
        assert!(m_tab5_body_zh.contains("关键缺口 (1):"));
        assert!(m_tab5_body_zh.contains("合成关键质检缺陷证明无硬编码"));
        assert!(!b_tab5_body_zh.contains('\u{2014}') && !m_tab5_body_zh.contains('\u{2014}'));
        for line in b_tab5_body_zh.lines() {
            assert!(
                line.chars().count() <= 54,
                "Tab 5 ZH row too wide for 564px card: `{line}`"
            );
        }

        let b_tab5_body = base.format_anatomy_tab5_body();
        let m_tab5_body = mutated.format_anatomy_tab5_body();
        assert_ne!(b_tab5_body, m_tab5_body);
        assert!(b_tab5_body.contains("NEXT MOD GAPS (7, 0 Crit/High):"));
        assert!(b_tab5_body.contains("DualTruthQA (81.0%)"));
        assert!(b_tab5_body.contains("Atlas&Rooms (83.5%)"));
        assert!(b_tab5_body.contains("Life&Econ (84.0%)"));
        assert!(m_tab5_body.contains("CRITICAL GAPS (1):"));
        assert!(
            m_tab5_body.contains("Synthetic critical QA defect proving zero hardcoded HUD text")
        );
        assert!(!b_tab5_body.contains('\u{2014}'));
        assert!(!m_tab5_body.contains('\u{2014}'));

        let b_beat3 = base.format_showcase_beat3_caption();
        let m_beat3 = mutated.format_showcase_beat3_caption();
        assert_ne!(b_beat3, m_beat3);
        assert!(b_beat3.contains("M97-M111") && b_beat3.contains("Moderate Gaps"));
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
