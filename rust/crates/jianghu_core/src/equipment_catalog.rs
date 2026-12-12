//! M39 Deterministic Compositional Wuxia × Northern Song Equipment & Item Genome (`> 67,000,000` Unique Coherent Types).
//!
//! Synthesizes classic Wuxia MMORPG itemization (*Tianlong Babu* `手工星级` / `雕纹` / `门派套` / `四属性`,
//! *Justice Online* modular Song craftsmanship, *JX3* poetic lore weapons) with primary-source Northern Song
//! material culture (*Wujing Zongyao*, *Mengxi Bitan* `灌钢法`, Five Great Kilns, *Song Jin* brocade).
//!
//! Every item carries a compact 8-byte `ItemDna(u64)` encoding:
//!   `32 archetypes × 8 base templates (256) × 16 craft lineages × 8 domain materials × 8 domain tempers`
//!   `× 16 domain prefixes × 16 martial suffixes = 67,108,864` non-degenerate coherent item types
//!   (`× 16` Tianlong Babu `雕纹` engravings = **`1,073,741,824`** distinct named/engraved items!),
//!   strictly enforcing:
//!   1. **Domain Coherence**: Robes only roll Song textiles/weaves; blades only roll steels/quenches;
//!      pendants only roll jades/ceramics/lacquers. Zero nonsensical pairings.
//!   2. **Two-Strata Historical → Mythic Escalation**: `1★–3★` items draw strictly from grounded
//!      Northern Song historical materials & craft prefixes; `4★–6★` unlock poetic Wuxia mythic strata.
//!   3. **Zero Memory Bloat**: Full provenance, material, craft technique, engraving, poetic name, and
//!      visual aura DNA reconstruct deterministically on demand from 8 bytes (`ItemDna`).

use crate::{EquipSetId, EquipSlot, ItemAffixes, RngStream};
use serde::{Deserialize, Serialize};

pub const ARCHETYPE_COUNT: usize = 32;
pub const TEMPLATES_PER_ARCHETYPE: usize = 8;
pub const TOTAL_BASE_TEMPLATES: u64 = (ARCHETYPE_COUNT * TEMPLATES_PER_ARCHETYPE) as u64; // 256
pub const LINEAGE_COUNT: u64 = 16;
pub const DOMAIN_MATERIALS: u64 = 8;
pub const DOMAIN_TEMPERS: u64 = 8;
pub const DOMAIN_PREFIXES: u64 = 16;
pub const MARTIAL_SUFFIXES: u64 = 16;
pub const ENGRAVING_COUNT: u64 = 16;

/// Exact count of non-degenerate, domain-coherent structural item types (excluding engravings,
/// gem sockets, star ratings, and micro-roll seeds): **`67,108,864` (> 67× the 1,000,000 target)**.
pub const SEMANTIC_UNIQUE_TYPES: u64 = TOTAL_BASE_TEMPLATES
    * LINEAGE_COUNT
    * DOMAIN_MATERIALS
    * DOMAIN_TEMPERS
    * DOMAIN_PREFIXES
    * MARTIAL_SUFFIXES;

/// Full distinct catalog space including *Tianlong Babu* `雕纹` engravings: **`1,073,741,824`**.
pub const TOTAL_ENGRAVED_UNIQUE_TYPES: u64 = SEMANTIC_UNIQUE_TYPES * ENGRAVING_COUNT;

/// Material grammar domain enforcing 100% historical + Wuxia coherence (no "steel silk" or "silk sword").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MaterialDomain {
    BladeSteel = 0,
    LamellarArmor = 1,
    SongTextile = 2,
    LeatherFootwear = 3,
    JadePorcelain = 4,
    WoodScroll = 5,
}

impl MaterialDomain {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::BladeSteel => "百炼兵刃",
            Self::LamellarArmor => "甲胄护具",
            Self::SongTextile => "宋锦绫罗",
            Self::LeatherFootwear => "革履束带",
            Self::JadePorcelain => "名窑古玉",
            Self::WoodScroll => "典籍漆木",
        }
    }
}

/// Compact 64-bit deterministic equipment & item genome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemDna(pub u64);

impl ItemDna {
    /// Packs all semantic coordinates + 27-bit visual/artisan roll seed into a single `u64`.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub const fn pack(
        archetype: u8,
        template: u8,
        lineage: u8,
        material: u8,
        temper: u8,
        prefix: u8,
        suffix: u8,
        engraving: u8,
        stars: u8,
        set_id: u8,
        visual_seed: u32,
    ) -> Self {
        let mut bits = 0u64;
        bits |= (archetype as u64) & 0x1F;
        bits |= ((template as u64) & 0x07) << 5;
        bits |= ((lineage as u64) & 0x0F) << 8;
        bits |= ((material as u64) & 0x07) << 12;
        bits |= ((temper as u64) & 0x07) << 15;
        bits |= ((prefix as u64) & 0x0F) << 18;
        bits |= ((suffix as u64) & 0x0F) << 22;
        bits |= ((engraving as u64) & 0x0F) << 26;
        bits |= ((stars as u64) & 0x07) << 30;
        bits |= ((set_id as u64) & 0x0F) << 33;
        bits |= ((visual_seed as u64) & 0x07FF_FFFF) << 37;
        Self(bits)
    }

    #[inline]
    pub const fn is_valid(self) -> bool {
        self.0 != 0
    }

    #[inline]
    pub const fn archetype(self) -> usize {
        (self.0 & 0x1F) as usize
    }

    #[inline]
    pub const fn template(self) -> usize {
        ((self.0 >> 5) & 0x07) as usize
    }

    #[inline]
    pub const fn lineage(self) -> usize {
        ((self.0 >> 8) & 0x0F) as usize
    }

    #[inline]
    pub const fn material(self) -> usize {
        ((self.0 >> 12) & 0x07) as usize
    }

    #[inline]
    pub const fn temper(self) -> usize {
        ((self.0 >> 15) & 0x07) as usize
    }

    #[inline]
    pub const fn prefix(self) -> usize {
        ((self.0 >> 18) & 0x0F) as usize
    }

    #[inline]
    pub const fn suffix(self) -> usize {
        ((self.0 >> 22) & 0x0F) as usize
    }

    #[inline]
    pub const fn engraving(self) -> usize {
        ((self.0 >> 26) & 0x0F) as usize
    }

    #[inline]
    pub const fn stars(self) -> u8 {
        let v = ((self.0 >> 30) & 0x07) as u8;
        if v < 1 {
            1
        } else if v > 6 {
            6
        } else {
            v
        }
    }

    #[inline]
    pub const fn visual_seed(self) -> u32 {
        ((self.0 >> 37) & 0x07FF_FFFF) as u32
    }

    /// Maps archetype index (`0..32`) cleanly back to its `EquipSlot` (`4` archetypes per slot).
    #[inline]
    pub const fn equip_slot(self) -> EquipSlot {
        EquipSlot::ALL[(self.archetype() / 4) % 8]
    }

    /// Returns the coherent material grammar domain for this item's archetype.
    #[inline]
    pub const fn domain(self) -> MaterialDomain {
        ARCHETYPE_DOMAINS[self.archetype()]
    }

    /// Deterministically rolls a historically-grounded (1★–3★) or Wuxia-mythic (4★–6★) `ItemDna`
    /// from the named `RngStreamId::Loot` stream.
    pub fn roll_for_slot(
        slot: EquipSlot,
        stars: u8,
        set_id: EquipSetId,
        rng: &mut RngStream,
    ) -> Self {
        let stars = stars.clamp(1, 6);
        let slot_base = (slot as usize) * 4;
        let arch = (slot_base + (rng.next_u32() as usize % 4)) as u8;
        let template = (rng.next_u32() % 8) as u8;
        let lineage = (rng.next_u32() % 16) as u8;

        // Two-Strata Escalation Law:
        //   1★–3★ strictly historical Northern Song materials (0..5), tempers (0..5), prefixes (0..8)
        //   4★–6★ unlock Wuxia mythic materials (0..8), tempers (0..8), prefixes (0..16), engravings (1..16)
        let (material, temper, prefix, engraving) = if stars <= 3 {
            (
                (rng.next_u32() % 5) as u8,
                (rng.next_u32() % 5) as u8,
                (rng.next_u32() % 8) as u8,
                if stars == 3 && rng.chance_bps(3_500) {
                    (1 + (rng.next_u32() % 7)) as u8
                } else {
                    0u8
                },
            )
        } else {
            let mat = if stars == 6 && rng.chance_bps(6_800) {
                (5 + (rng.next_u32() % 3)) as u8
            } else {
                (rng.next_u32() % 8) as u8
            };
            let tmp = if stars >= 5 && rng.chance_bps(6_000) {
                (4 + (rng.next_u32() % 4)) as u8
            } else {
                (rng.next_u32() % 8) as u8
            };
            let pfx = if stars >= 5 {
                (6 + (rng.next_u32() % 10)) as u8
            } else {
                (rng.next_u32() % 16) as u8
            };
            let eng = (1 + (rng.next_u32() % 15)) as u8;
            (mat, tmp, pfx, eng)
        };
        let suffix = (rng.next_u32() % 16) as u8;
        let visual_seed = rng.next_u32() & 0x07FF_FFFF;
        Self::pack(
            arch,
            template,
            lineage,
            material,
            temper,
            prefix,
            suffix,
            engraving,
            stars,
            set_id as u8,
            visual_seed,
        )
    }

    /// Synthesizes a fallback deterministic `ItemDna` for legacy save items that predate M39.
    pub fn synthesize_legacy(
        slot: EquipSlot,
        stars: u8,
        set_id: EquipSetId,
        hash_seed: u64,
    ) -> Self {
        let s = hash_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x517C_C1B7_2722_0A95;
        let slot_base = (slot as usize) * 4;
        let arch = (slot_base + ((s as usize) & 3)) as u8;
        let template = ((s >> 4) & 7) as u8;
        let lineage = ((s >> 8) & 15) as u8;
        let mat_cap = if stars <= 3 { 5 } else { 8 };
        let pfx_cap = if stars <= 3 { 8 } else { 16 };
        let material = (((s >> 12) as usize) % mat_cap) as u8;
        let temper = (((s >> 16) as usize) % mat_cap) as u8;
        let prefix = (((s >> 20) as usize) % pfx_cap) as u8;
        let suffix = ((s >> 24) & 15) as u8;
        let engraving = if stars >= 4 {
            (1 + (((s >> 28) as usize) % 15)) as u8
        } else {
            0
        };
        Self::pack(
            arch,
            template,
            lineage,
            material,
            temper,
            prefix,
            suffix,
            engraving,
            stars.clamp(1, 6),
            set_id as u8,
            ((s >> 32) as u32) & 0x07FF_FFFF,
        )
    }

    /// Reconstructs full poetic name, historical/wuxia lineage, material, technique, engraving,
    /// visual aura tint, and bounded *Tianlong Babu* engraving bonus strictly from the 8-byte DNA.
    pub fn describe(self) -> ItemDnaDescriptor {
        let arch = self.archetype();
        let dom = self.domain();
        let dom_i = dom as usize;
        let template_zh = ARCHETYPE_TEMPLATES[arch][self.template()];
        let lineage_zh = CRAFT_LINEAGES[self.lineage()];
        let material_zh = DOMAIN_MATERIAL_NAMES[dom_i][self.material()];
        let temper_zh = DOMAIN_TEMPER_NAMES[dom_i][self.temper()];
        let prefix_zh = DOMAIN_PREFIX_NAMES[dom_i][self.prefix()];
        let suffix_zh = MARTIAL_SUFFIX_NAMES[self.suffix()];
        let engraving_zh = ENGRAVING_NAMES[self.engraving()];
        let is_mythic_stratum = self.material() >= 5 || self.prefix() >= 8;
        let full_name_zh = format!("{prefix_zh}·{suffix_zh}{template_zh}");
        let catalog_code = format!(
            "图谱#{:08X}",
            ((self.0 ^ (self.0 >> 32)) & 0xFFFF_FFFF) as u32
        );
        let accent_rgb = LINEAGE_ACCENT_RGB[self.lineage()];
        ItemDnaDescriptor {
            archetype_zh: ARCHETYPE_NAMES[arch],
            domain: dom,
            template_zh,
            lineage_zh,
            material_zh,
            temper_zh,
            prefix_zh,
            suffix_zh,
            engraving_zh,
            full_name_zh,
            catalog_code,
            is_mythic_stratum,
            accent_rgb,
        }
    }

    /// Applies bounded, zero-P2W *Tianlong Babu* `雕纹` engraving bonuses onto an item's affixes
    /// (called cleanly at forge/drop time so `ComputedStats` honors all hard caps).
    pub fn apply_engraving_bonus(self, affixes: &mut ItemAffixes) {
        let eng = self.engraving();
        if eng == 0 {
            return;
        }
        let scale = i32::from(self.stars());
        match eng {
            1 => affixes.crit_bps += 38 + scale * 12,     // 身法雕纹
            2 => affixes.elem_atk_bps += 55 + scale * 18, // 忘无雕纹
            3 => affixes.qi_flat += 3 + scale,            // 冥想雕纹
            4 => affixes.shred_bps += 42 + scale * 14,    // 破军雕纹
            5 => {
                affixes.hp_flat += 14 + scale * 4;
                affixes.crit_bps += 24 + scale * 8;
            } // 潜龙雕纹
            6 => {
                affixes.elem_axis = 0;
                affixes.elem_atk_bps += 65 + scale * 16;
            } // 冰魄雕纹
            7 => {
                affixes.elem_axis = 1;
                affixes.elem_atk_bps += 65 + scale * 16;
            } // 赤焰雕纹
            8 => {
                affixes.elem_axis = 2;
                affixes.elem_atk_bps += 65 + scale * 16;
            } // 玄雷雕纹
            9 => {
                affixes.elem_axis = 3;
                affixes.elem_atk_bps += 65 + scale * 16;
            } // 碧毒雕纹
            10 => affixes.hp_flat += 22 + scale * 6,      // 铁壁雕纹
            11 => affixes.cdr_bps += 32 + scale * 10,     // 御风雕纹
            12 => {
                affixes.hp_flat += 10 + scale * 3;
                affixes.qi_flat += 3 + scale;
            } // 归元雕纹
            13 => {
                affixes.crit_bps += 30 + scale * 10;
                affixes.cdr_bps += 22 + scale * 8;
            } // 紫微雕纹
            14 => {
                affixes.elem_atk_bps += 45 + scale * 14;
                affixes.shred_bps += 36 + scale * 10;
            } // 虎啸雕纹
            _ => {
                affixes.hp_flat += 12 + scale * 4;
                affixes.elem_atk_bps += 48 + scale * 12;
            } // 沧溟雕纹
        }
    }
}

/// Expanded human-readable provenance & crafting breakdown decoded from an 8-byte `ItemDna`.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemDnaDescriptor {
    pub archetype_zh: &'static str,
    pub domain: MaterialDomain,
    pub template_zh: &'static str,
    pub lineage_zh: &'static str,
    pub material_zh: &'static str,
    pub temper_zh: &'static str,
    pub prefix_zh: &'static str,
    pub suffix_zh: &'static str,
    pub engraving_zh: &'static str,
    pub full_name_zh: String,
    pub catalog_code: String,
    pub is_mythic_stratum: bool,
    pub accent_rgb: [f32; 3],
}

const ARCHETYPE_DOMAINS: [MaterialDomain; ARCHETYPE_COUNT] = [
    // Slot 0: Weapon (0..4)
    MaterialDomain::BladeSteel,
    MaterialDomain::BladeSteel,
    MaterialDomain::BladeSteel,
    MaterialDomain::BladeSteel,
    // Slot 1: Robe (4..8)
    MaterialDomain::SongTextile,
    MaterialDomain::LamellarArmor,
    MaterialDomain::SongTextile,
    MaterialDomain::SongTextile,
    // Slot 2: Headgear (8..12)
    MaterialDomain::WoodScroll,
    MaterialDomain::SongTextile,
    MaterialDomain::LamellarArmor,
    MaterialDomain::JadePorcelain,
    // Slot 3: Bracers (12..16)
    MaterialDomain::LamellarArmor,
    MaterialDomain::SongTextile,
    MaterialDomain::BladeSteel,
    MaterialDomain::LeatherFootwear,
    // Slot 4: Belt (16..20)
    MaterialDomain::LeatherFootwear,
    MaterialDomain::JadePorcelain,
    MaterialDomain::SongTextile,
    MaterialDomain::LamellarArmor,
    // Slot 5: Boots (20..24)
    MaterialDomain::LeatherFootwear,
    MaterialDomain::SongTextile,
    MaterialDomain::LeatherFootwear,
    MaterialDomain::LamellarArmor,
    // Slot 6: Pendant (24..28)
    MaterialDomain::JadePorcelain,
    MaterialDomain::JadePorcelain,
    MaterialDomain::SongTextile,
    MaterialDomain::BladeSteel,
    // Slot 7: Codex (28..32)
    MaterialDomain::WoodScroll,
    MaterialDomain::WoodScroll,
    MaterialDomain::WoodScroll,
    MaterialDomain::JadePorcelain,
];

const ARCHETYPE_NAMES: [&str; ARCHETYPE_COUNT] = [
    "古剑",
    "战刀",
    "长兵",
    "奇门",
    "宋锦武袍",
    "山文甲胄",
    "文士襕衫",
    "江湖褙子",
    "竹编斗笠",
    "宋制幞头",
    "凤翅兜鍪",
    "玉簪束冠",
    "铁甲护臂",
    "织锦袖护",
    "精钢腕环",
    "熟革护腕",
    "蹀躞革带",
    "玉带銙具",
    "宫绦丝带",
    "铁链战带",
    "云头官靴",
    "行滕绑腿",
    "踏雪软履",
    "铁胫战靴",
    "古玉佩饰",
    "名窑瓷玦",
    "绣囊香佩",
    "青铜符印",
    "宋版秘籍",
    "竹简心法",
    "星象图卷",
    "玉简玄录",
];

/// 32 archetypes × 8 distinct Song historical & classical Wuxia templates = 256 base forms.
const ARCHETYPE_TEMPLATES: [[&str; TEMPLATES_PER_ARCHETYPE]; ARCHETYPE_COUNT] = [
    // 0..4 Weapons
    [
        "龙泉剑",
        "湛卢剑",
        "七星剑",
        "环首直剑",
        "青霜剑",
        "松纹古剑",
        "太阿剑",
        "秋水长剑",
    ],
    [
        "雁翎刀",
        "斩马刀",
        "手刀",
        "朴刀",
        "眉尖刀",
        "掉刀",
        "环首横刀",
        "绣春长刀",
    ],
    [
        "素木枪",
        "捣马突枪",
        "银龙长枪",
        "盘龙铁棍",
        "齐眉哨棒",
        "狼牙重槊",
        "青龙偃月戟",
        "打狗翠竹杖",
    ],
    [
        "铁骨折扇",
        "峨眉双刺",
        "鱼肠双匕",
        "鸳鸯短刃",
        "子午判官笔",
        "梅花暗器匣",
        "鎏金血滴轮",
        "玉箫剑笛",
    ],
    // 4..8 Robes & Armors
    [
        "交领武袍",
        "宋锦飞鱼服",
        "玄素剑袍",
        "云纹行者袍",
        "青衫窄袖袍",
        "鹤氅长袍",
        "团花劲装",
        "素绫道袍",
    ],
    [
        "山文甲",
        "步人重甲",
        "鱼鳞锁子甲",
        "明光护心甲",
        "细鳞轻铠",
        "玄铁扎甲",
        "虎贲战甲",
        "玄冥软猬甲",
    ],
    [
        "圆领襕衫",
        "直裰长衫",
        "鹤纹儒袍",
        "素白书院衫",
        "月白深衣",
        "松烟道服",
        "青衿长袍",
        "宣和文士袍",
    ],
    [
        "长袖褙子",
        "暗花罗衫",
        "湘妃云肩袍",
        "竹青轻衫",
        "绯红侠女袍",
        "素绡披帛衣",
        "浣花锦袍",
        "江南烟雨衫",
    ],
    // 8..12 Headgear
    [
        "青竹斗笠",
        "油纸行者笠",
        "细编蓑笠",
        "焦尾竹笠",
        "烟雨宽檐笠",
        "侠客尖顶笠",
        "松烟渔笠",
        "紫竹风笠",
    ],
    [
        "东坡巾",
        "展脚幞头",
        "软脚幞头",
        "程子巾",
        "幅巾",
        "逍遥方巾",
        "山人葛巾",
        "云纹纶巾",
    ],
    [
        "凤翅兜鍪",
        "铁笠战盔",
        "顿项铁盔",
        "狮子头盔",
        "玄铁护颈盔",
        "虎威战盔",
        "鎏金亮银盔",
        "锁子护面兜",
    ],
    [
        "白玉束发冠",
        "青玉莲花簪",
        "鎏金芙蓉冠",
        "紫檀玉钗",
        "冰玉龙首冠",
        "玄玉道冠",
        "点翠玉步摇",
        "昆仑星宿冠",
    ],
    // 12..16 Bracers
    [
        "山文铁护臂",
        "鱼鳞臂甲",
        "熟铁鎏金护腕",
        "玄甲吞兽臂",
        "锁子轻护臂",
        "精钢扣腕甲",
        "虎头护肘",
        "银鳞飞臂",
    ],
    [
        "宋锦护袖",
        "云纹射箭袖",
        "绣龙缚腕",
        "冰蚕丝护手",
        "青罗紧袖",
        "金线蟠螭袖",
        "湘绣灵护",
        "月白剑袖",
    ],
    [
        "玄铁震腕环",
        "鎏金双龙镯",
        "百炼铁臂环",
        "寒铁护指套",
        "赤铜盘蛇钏",
        "乌金破甲环",
        "青铜八卦钏",
        "星铁乾坤圈",
    ],
    [
        "熟牛皮护腕",
        "犀革射鞲",
        "玄革双扣腕",
        "鹿皮轻灵护",
        "虎皮束臂",
        "油革箭护",
        "狼皮边军护",
        "鲨革防滑腕",
    ],
    // 16..20 Belts
    [
        "蹀躞七事带",
        "铜銙革腰带",
        "玄革双环带",
        "犀皮战束带",
        "西域银扣带",
        "虎头熟革带",
        "边军蹀躞带",
        "游侠箭囊带",
    ],
    [
        "羊脂白玉带",
        "青玉十三銙带",
        "汝瓷镶金带",
        "翡翠螭龙带",
        "蓝田玉环带",
        "紫玉祥云带",
        "墨玉镇岳带",
        "冰玉天枢带",
    ],
    [
        "织锦宫绦",
        "儒生大带",
        "金丝流苏绦",
        "青罗束腰带",
        "朱砂蟠结带",
        "云纹绣丝带",
        "鹤羽轻功绦",
        "冰蚕软玉带",
    ],
    [
        "玄铁锁链带",
        "山文护腹带",
        "精钢九节腰带",
        "铜鳞虎贲带",
        "乌金嵌宝战带",
        "百炼钢环带",
        "赤铜镇关带",
        "陨铁护腰甲",
    ],
    // 20..24 Boots
    [
        "云头乌皮靴",
        "六合快靴",
        "翘头武靴",
        "鹿革轻行靴",
        "黑牛皮马靴",
        "虎皮翻毛靴",
        "边关踏雪靴",
        "游侠长筒靴",
    ],
    [
        "青布行滕履",
        "麻鞋绑腿",
        "宋锦云履",
        "千层布武鞋",
        "冰蚕轻功履",
        "墨青草履",
        "鹤绒踏风鞋",
        "丝履飞鱼靴",
    ],
    [
        "踏雪软底靴",
        "飞檐猫步履",
        "无声鹿皮靴",
        "轻烟涉水靴",
        "游龙步法履",
        "追风短靴",
        "夜行玄革履",
        "灵猿攀岩靴",
    ],
    [
        "铁胫战靴",
        "山文护膝靴",
        "玄铁重步靴",
        "鱼鳞铁履",
        "精钢踏镫靴",
        "铜甲镇山靴",
        "明光铁靴",
        "寒铁破冰靴",
    ],
    // 24..28 Pendants
    [
        "古岫蟠螭玉佩",
        "和田双龙玉璧",
        "青玉鱼形佩",
        "白玉蝉形坠",
        "墨玉八卦佩",
        "羊脂玉平安扣",
        "翡翠云凤佩",
        "昆仑玄冰玉玦",
    ],
    [
        "汝窑天青佩",
        "定窑刻花坠",
        "建盏兔毫符",
        "龙泉梅青玦",
        "哥窑金丝佩",
        "钧窑窑变坠",
        "官窑冰裂佩",
        "影青莲瓣佩",
    ],
    [
        "苏绣沉香囊",
        "龙脑玉兰佩",
        "艾草辟邪囊",
        "宋锦同心结",
        "金丝百花香袋",
        "朱砂平安绣囊",
        "兰草诗意佩",
        "药王百草囊",
    ],
    [
        "青铜八卦镜",
        "鎏金虎符佩",
        "古铜星宿牌",
        "玄铁门派令",
        "赤铜镇邪印",
        "错金银腰牌",
        "青铜饕餮坠",
        "太乙铜符佩",
    ],
    // 28..32 Codices
    [
        "建阳宋版剑谱",
        "临安精刻拳经",
        "清河剑意手抄",
        "汴京武学辑要",
        "打狗棒法秘录",
        "太极心法钞本",
        "六脉图解全本",
        "凌波微步画卷",
    ],
    [
        "古竹简兵书",
        "漆木武经总要",
        "檀香匣心法",
        "竹刻内功诀",
        "青竹经脉简",
        "古藤轻功卷",
        "沉香盒阵图",
        "松烟木版拳谱",
    ],
    [
        "紫微北斗星图",
        "太乙奇门遁甲",
        "河图洛书秘卷",
        "周易参同契",
        "二十八宿剑图",
        "九宫八卦步图",
        "天机算经卷",
        "青囊针灸经",
    ],
    [
        "白玉篆刻心经",
        "青玉石碑拓本",
        "墨玉神功铭",
        "寒玉内功碑",
        "琥珀封存古卷",
        "琉璃玄门秘典",
        "赤玉焚天录",
        "昆仑玉简真经",
    ],
];

const CRAFT_LINEAGES: [&str; 16] = [
    "汴京御作监",
    "龙泉欧冶坊",
    "西夏冷锻窑",
    "姑苏锦织局",
    "景德官窑",
    "武当丹炉",
    "丐帮打狗堂",
    "大理天龙寺",
    "逍遥灵鹫宫",
    "昆仑寒渊",
    "敦煌西域坊",
    "少林达摩院",
    "蜀中唐门",
    "巴蜀青城",
    "燕云边军",
    "栖霞书院",
];

const LINEAGE_ACCENT_RGB: [[f32; 3]; 16] = [
    [0.94, 0.74, 0.28], // 汴京御作监 (Imperial Gold)
    [0.36, 0.84, 0.90], // 龙泉欧冶坊 (Longquan Cyan Steel)
    [0.54, 0.66, 0.84], // 西夏冷锻窑 (Cold Iron Blue)
    [0.38, 0.82, 0.66], // 姑苏锦织局 (Suzhou Celadon)
    [0.64, 0.88, 0.96], // 景德官窑 (Ru Porcelain Sky)
    [0.44, 0.72, 0.98], // 武当丹炉 (Taiji Azure)
    [0.32, 0.86, 0.48], // 丐帮打狗堂 (Emerald Bamboo)
    [0.96, 0.78, 0.34], // 大理天龙寺 (Dali Golden)
    [0.74, 0.56, 0.96], // 逍遥灵鹫宫 (Amethyst Cloud)
    [0.46, 0.92, 1.00], // 昆仑寒渊 (Glacial Ice)
    [0.92, 0.58, 0.28], // 敦煌西域坊 (Silk-Road Ochre)
    [0.94, 0.62, 0.22], // 少林达摩院 (Amber Gold)
    [0.34, 0.92, 0.52], // 蜀中唐门 (Jade Venom)
    [0.42, 0.80, 0.62], // 巴蜀青城 (Pine Jade)
    [0.88, 0.30, 0.24], // 燕云边军 (Frontier Cinnabar)
    [0.82, 0.76, 0.62], // 栖霞书院 (Xuan Paper Ivory)
];

/// Domain-strict materials: indices `0..5` = authentic Northern Song historical; `5..8` = Wuxia mythic (`4★–6★`).
const DOMAIN_MATERIAL_NAMES: [[&str; 8]; 6] = [
    // 0: BladeSteel
    [
        "熟铁包钢",
        "百炼精钢",
        "灌钢青铁",
        "西域镔铁",
        "赤铜合钢",
        "昆仑玄冰铁",
        "天外星陨铁",
        "南疆乌金钢",
    ],
    // 1: LamellarArmor
    [
        "熟铁甲叶",
        "冷锻钢叶",
        "犀牛厚革",
        "黄铜鳞片",
        "夹钢铁札",
        "玄冥寒铁鳞",
        "鎏金龙纹钢",
        "天蚕金丝甲",
    ],
    // 2: SongTextile
    [
        "青州麻葛",
        "湖州素绫",
        "苏州宋锦",
        "蜀地云锦",
        "宣和暗花罗",
        "天山冰蚕丝",
        "太乙云霞锦",
        "鲛绡避水绫",
    ],
    // 3: LeatherFootwear
    [
        "熟黄牛革",
        "江南水牛革",
        "塞外马革",
        "山林鹿皮",
        "西域犀革",
        "雪山白虎革",
        "沧浪蛟龙革",
        "踏云玄麟皮",
    ],
    // 4: JadePorcelain
    [
        "青田古石",
        "蓝田苍玉",
        "定窑白瓷",
        "龙泉青瓷",
        "汝窑天青釉",
        "和田羊脂玉",
        "昆仑万年寒玉",
        "太行赤血玉髓",
    ],
    // 5: WoodScroll
    [
        "青竹细篾",
        "建阳麻纸",
        "宣州澄心纸",
        "温州朱漆木",
        "小叶紫檀",
        "万年沉香心",
        "雷击枣木",
        "先天紫金竹",
    ],
];

/// Domain-strict crafting techniques (`0..5` historical Song craft; `5..8` Wuxia masterwork).
const DOMAIN_TEMPER_NAMES: [[&str; 8]; 6] = [
    // 0: BladeSteel
    [
        "百炼折叠",
        "沈括灌钢法",
        "错金银嵌纹",
        "寒泉淬火",
        "包钢夹铁",
        "龙血古淬",
        "星芒锻纹",
        "剑意开锋",
    ],
    // 1: LamellarArmor
    [
        "西夏冷锻",
        "双层叠札",
        "鎏金錾花",
        "生漆防锈",
        "丝绦穿甲",
        "玄冰回火",
        "金丝锁甲",
        "真气铭阵",
    ],
    // 2: SongTextile
    [
        "双面提花",
        "苏绣盘金",
        "植物靛染",
        "朱砂描边",
        "暗纹缂丝",
        "冰蚕密织",
        "云霞流光绣",
        "护体灵纹织",
    ],
    // 3: LeatherFootwear
    [
        "桐油鞣制",
        "双针密缝",
        "错银铜銙",
        "柔革衬里",
        "纳底千层",
        "轻功气垫缝",
        "龙筋贯底",
        "踏风阵纹",
    ],
    // 4: JadePorcelain
    [
        "砣机精琢",
        "蟹爪冰裂釉",
        "双面镂雕",
        "金丝镶嵌",
        "玛瑙入釉",
        "聚灵温养",
        "北斗星雕",
        "太虚玉篆",
    ],
    // 5: WoodScroll
    [
        "宋版精雕",
        "朱墨套印",
        "温州剔红漆",
        "螺钿镶嵌",
        "古法装裱",
        "丹砂灵墨书",
        "剑气刻简",
        "玄门金篆",
    ],
];

/// Domain-strict prefixes (`0..8` historical Northern Song; `8..16` poetic Wuxia fantasy for `4★–6★`).
const DOMAIN_PREFIX_NAMES: [[&str; 16]; 6] = [
    // 0: BladeSteel
    [
        "汴京官造",
        "龙泉精锻",
        "边军百炼",
        "虎贲锐利",
        "青州铁坊",
        "江淮名匠",
        "欧冶传世",
        "宣和御制",
        "青霜破云",
        "玄冥饮血",
        "赤霄焚风",
        "紫微惊雷",
        "太白剑意",
        "苍龙啸天",
        "孤星断岳",
        "归墟无双",
    ],
    // 1: LamellarArmor
    [
        "禁军制式",
        "西夏冷锻",
        "铁壁重护",
        "镇关守御",
        "汴梁武库",
        "靖康遗甲",
        "步人精工",
        "燕云虎甲",
        "玄武镇岳",
        "金钟护体",
        "苍穹玄甲",
        "冰魄寒铠",
        "赤焰龙鳞",
        "混元无漏",
        "凌霄神御",
        "不动明王",
    ],
    // 2: SongTextile
    [
        "姑苏织造",
        "清明风雅",
        "素雅书院",
        "江湖游侠",
        "宣和锦绣",
        "湖州轻罗",
        "西湖烟雨",
        "蜀锦华章",
        "踏雪无痕",
        "紫气东来",
        "流云飞袖",
        "沧溟御风",
        "冰蚕护心",
        "落英醉仙",
        "逍遥青冥",
        "九霄霓裳",
    ],
    // 3: LeatherFootwear
    [
        "六扇急行",
        "驿道疾走",
        "关外行旅",
        "市井轻便",
        "边关耐磨",
        "江湖远行",
        "禁军马政",
        "御作精革",
        "梯云纵影",
        "凌波微步",
        "追风逐电",
        "飞鱼掠檐",
        "踏火凌波",
        "御风缩地",
        "暗影无声",
        "登萍渡水",
    ],
    // 4: JadePorcelain
    [
        "官窑天青",
        "宣和博古",
        "君子佩玉",
        "姑苏雅玩",
        "汴京秘藏",
        "古岫温润",
        "西山灵玉",
        "景德珍瓷",
        "北斗星辉",
        "广寒冰心",
        "丹心赤魄",
        "太虚灵韵",
        "沧浪龙珠",
        "昆仑仙玉",
        "九幽寒魄",
        "乾坤清气",
    ],
    // 5: WoodScroll
    [
        "建阳善本",
        "书院秘藏",
        "名家手钞",
        "武库孤本",
        "山中旧卷",
        "古刹拓片",
        "太学辑录",
        "汴京珍本",
        "降龙真解",
        "六脉神诀",
        "太极无极",
        "北冥玄录",
        "易筋洗髓",
        "独孤剑经",
        "天山折梅",
        "九阴真经",
    ],
];

const MARTIAL_SUFFIX_NAMES: [&str; 16] = [
    "破军", "惊鸿", "寒霜", "焚天", "紫微", "碧落", "踏雪", "归元", "磐石", "游龙", "听风", "沧浪",
    "斩岳", "凌波", "太初", "混元",
];

const ENGRAVING_NAMES: [&str; 16] = [
    "未铭雕纹",
    "身法雕纹",
    "忘无雕纹",
    "冥想雕纹",
    "破军雕纹",
    "潜龙雕纹",
    "冰魄雕纹",
    "赤焰雕纹",
    "玄雷雕纹",
    "碧毒雕纹",
    "铁壁雕纹",
    "御风雕纹",
    "归元雕纹",
    "紫微雕纹",
    "虎啸雕纹",
    "沧溟雕纹",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RngService, RngStreamId};
    use std::collections::HashSet;

    #[test]
    fn compositional_catalog_exceeds_one_million_coherent_unique_types() {
        assert_eq!(TOTAL_BASE_TEMPLATES, 256);
        assert_eq!(SEMANTIC_UNIQUE_TYPES, 67_108_864);
        const { assert!(SEMANTIC_UNIQUE_TYPES > 1_000_000) };
        assert_eq!(TOTAL_ENGRAVED_UNIQUE_TYPES, 1_073_741_824);
    }

    #[test]
    fn item_dna_roundtrips_and_enforces_historical_mythic_strata_and_domain_coherence() {
        let mut rng = RngService::new(0x5067_3901);
        let s = rng.stream(RngStreamId::Loot);
        let mut seen_dna = HashSet::with_capacity(8_192);
        let mut seen_names = HashSet::with_capacity(8_192);

        for i in 0..4_000u32 {
            let slot = EquipSlot::ALL[(i as usize) % 8];
            let stars = (1 + (i % 6)) as u8;
            let set_id = if stars >= 4 {
                EquipSetId::SETS[(i as usize) % EquipSetId::SETS.len()]
            } else {
                EquipSetId::None
            };
            let dna = ItemDna::roll_for_slot(slot, stars, set_id, s);
            assert_eq!(dna.equip_slot(), slot);
            assert_eq!(dna.stars(), stars);

            // Historical Northern Song stratum invariant: 1★–3★ NEVER roll mythic materials/prefixes!
            let desc = dna.describe();
            if stars <= 3 {
                assert!(
                    !desc.is_mythic_stratum,
                    "Low-star {stars}★ item leaked mythic stratum: {}",
                    desc.full_name_zh
                );
                assert!(dna.material() < 5);
                assert!(dna.prefix() < 8);
            }
            // Domain coherence invariant: weapons always BladeSteel; robes Textile or LamellarArmor!
            match slot {
                EquipSlot::Weapon => assert_eq!(desc.domain, MaterialDomain::BladeSteel),
                EquipSlot::Robe => assert!(matches!(
                    desc.domain,
                    MaterialDomain::SongTextile | MaterialDomain::LamellarArmor
                )),
                _ => {}
            }
            seen_dna.insert(dna.0);
            seen_names.insert(desc.full_name_zh);
        }
        // Out of 4,000 random rolls across 67,108,864 coherent types:
        // - 100% unique 64-bit ItemDna genomes (4,000 / 4,000)
        // - ~3,880 expected unique short display names out of 65,536 prefix×suffix×template combos (birthday paradox)
        assert_eq!(seen_dna.len(), 4_000);
        assert!(
            seen_names.len() > 3_800,
            "Expected high lexical diversity, got {}",
            seen_names.len()
        );
    }
}
