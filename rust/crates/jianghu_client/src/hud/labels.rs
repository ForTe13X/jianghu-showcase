//! Compact English labels for the street. The deck carries its own
//! translations. Proper names in overheard dialogue stay in the journal.
use jianghu_core::{
    EquipSetId, HeroUniformId, MenpaiId, MenpaiSkillId, MeridianStance, RecipeId, WeaponClass,
};
use jianghu_sim::SimWorld;

pub(super) fn gear(w: &SimWorld) -> String {
    let b = &w.hero_build;
    let school = match b.menpai {
        MenpaiId::Gaibang => "Beggar Sect",
        MenpaiId::DaliTianlong => "Dali Tianlong",
        MenpaiId::Wudang => "Wudang",
        MenpaiId::Xiaoyao => "Xiaoyao",
    };
    let cloth = match b.uniform {
        HeroUniformId::XingzheCloth => "Travel clothes",
        HeroUniformId::MingFlameRobe => "Flame robe",
        HeroUniformId::SixDoorsFeiyu => "Feiyu robe",
        HeroUniformId::QixiaJade => "Qixia green",
        HeroUniformId::WindcliffIronGuard => "Iron guard",
        HeroUniformId::SilkRoadNomad => "Desert coat",
        HeroUniformId::JiangnanBlossom => "Blossom robe",
    };
    let mut text = format!("{school}   ·   {}   ·   {cloth}\n", weapon(b.weapon_class));
    // max_by_key keeps the last match. Reverse so tied sets follow
    // the same catalogue priority as HeroBuild::suit_summary_zh.
    if let Some(best) = b
        .active_set_bonuses()
        .into_iter()
        .rev()
        .max_by_key(|bonus| bonus.pieces)
    {
        let set = match best.set {
            EquipSetId::None => "Mixed",
            EquipSetId::ZhenyueIron => "Iron Guard",
            EquipSetId::XiaoyaoWave => "Ripple",
            EquipSetId::TaijiXuanzhen => "Taiji",
            EquipSetId::DagouRanger => "Ranger",
            EquipSetId::TianlongBrocade => "Brocade",
            EquipSetId::JiangnanDrunken => "Blossom",
        };
        text += &format!("{set} set ×{}", best.pieces);
    } else {
        text += "Mixed gear";
    }
    if let Some(horse) = w
        .player
        .mounted_horse_idx
        .and_then(|i| w.horse_mounts.get(usize::from(i)))
    {
        text += "   ·   ";
        text += match horse.id {
            0 => "Jade Lion",
            1 => "Wuzhui",
            2 => "Chestnut",
            3 => "Blood Bay",
            4 => "Ironclad",
            5 => "Heavenly Steed",
            _ => horse.name_zh,
        }
    }
    text
}

pub(super) const fn weapon(item: WeaponClass) -> &'static str {
    use WeaponClass::*;
    match item {
        Jian => "Jian",
        Dadao => "Dadao",
        Qiang => "Qiang",
        Tiegon => "Staff",
        Tieshan => "Iron fan",
        Shuangbi => "Twin blades",
    }
}

pub(super) const fn stance(s: MeridianStance) -> &'static str {
    use MeridianStance::*;
    match s {
        Balanced => "Balance",
        SwiftGale => "Gale",
        FlameBreaker => "Flame",
        IronBastion => "Bastion",
    }
}

pub(super) const fn art(s: MenpaiSkillId) -> &'static str {
    use MenpaiSkillId::*;
    match s {
        TianxiaWugou => "Hound Breaker",
        FeilongZaitian => "Flying Dragon",
        LiumaiWaveStream => "Six Meridians",
        ZhongchongCannon => "Zhongchong",
        ShaoshangPulse => "Shaoshang",
        StarChartMythic => "Seven Stars",
        LingboMirage => "Mirage",
        GoldenPalmBell => "Golden Bell",
        FrostLotusBloom => "Frost Lotus",
        PeachBlossomTempest => "Petal Storm",
        AzureDragonDescent => "Azure Dragon",
    }
}

pub(super) const fn dish(s: RecipeId) -> &'static str {
    use RecipeId::*;
    match s {
        SteamedCarp => "Steamed carp",
        LotusBambooSoup => "Lotus soup",
        ReishiElixir => "Reishi elixir",
        GinsengHotpot => "Ginseng pot",
        DongpoPork => "Dongpo pork",
        MuttonStew => "Mutton stew",
        SnowLotusDew => "Lotus dew",
        CrabStuffedOrange => "Crab in orange",
        LongjingTeaPot => "Longjing tea",
        NineTurnPill => "Nine-turn pill",
    }
}
