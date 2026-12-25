//! Wave-10 (`M118`) Unified Deterministic Per-SKU Interaction FX Ring & Resolver (`jianghu_sim::sku_fx`).
//!
//! Covers ALL `66/66` `FINISHED_SUPPLIES` SKUs, `28/28` `SupplyCommodity`s, `48/48` `SONG_MENU`
//! dishes (refined by `DishThermalProfile` & `CulinaryCategory`), `16/16` `SectorBomRecipe`s,
//! and `13/13` `CivicActionKind`s — emitted identically for **Protagonist**, **40 Qinghe residents**,
//! **physical carriers**, and **outer 18-city citizens** (pure integer, zero float math, deterministic).

use crate::{
    character_kernel::{CivicActionKind, CivicActionOutcome},
    gastronomy::{CulinaryCategory, DishThermalProfile, SONG_DISH_COUNT, SONG_MENU},
    supply_chain::{SectorBomRecipe, SupplyCommodity},
};
use jianghu_core::{
    hash::StateHasher,
    ontology::{
        FINISHED_SUPPLY_COUNT, SKU_BAMBOO_PAPER, SKU_COOL_PERILLA_DRINK, SKU_GINGER_TEA,
        SKU_HUZHOU_BRUSH_INK, SKU_JINGDE_CELADON_CUP, SKU_LAMP_OIL, SKU_LUAN_BRICK_TEA,
        SKU_MUGWORT_BATH_HERBS, SKU_SUMMER_SILK_GAUZE, SKU_TEMPLE_INCENSE, SKU_WORK_TUNIC,
        SKU_ZIGONG_WELL_SALT,
    },
    sku_fx::{
        SkuAnimClass, SkuCgiPropClass, SkuFxProfile, SkuSfxClass, SkuVfxClass, sku_fx_profile,
    },
};
use jianghu_world::WorldRegionId;

/// Fixed-capacity deterministic ring buffer size for per-SKU interaction FX events (`0` heap!).
/// Wave-11 (`RC-5`): Raised `64 -> 128` alongside active-region filtering so bursty multi-substep
/// frames never evict local resident or protagonist FX cues before client systems poll.
pub const SKU_FX_RING_CAP: usize = 128;

/// Actor class emitting a unified per-SKU interaction FX event (Protagonist == NPC parity).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkuFxActorKind {
    Protagonist,
    QingheResident(u8),
    Carrier(u8),
    OuterCitizen(u16),
}

impl SkuFxActorKind {
    #[inline]
    pub const fn tag_u8(self) -> u8 {
        match self {
            Self::Protagonist => 0,
            Self::QingheResident(_) => 1,
            Self::Carrier(_) => 2,
            Self::OuterCitizen(_) => 3,
        }
    }

    #[inline]
    pub const fn actor_id_u16(self) -> u16 {
        match self {
            Self::Protagonist => 0,
            Self::QingheResident(id) => id as u16,
            Self::Carrier(id) => id as u16,
            Self::OuterCitizen(id) => id,
        }
    }

    #[inline]
    pub const fn is_protagonist(self) -> bool {
        matches!(self, Self::Protagonist)
    }
}

/// Single deterministic per-SKU interaction FX event consumed read-only by client Anim/SFX/VFX/CGI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkuInteractionFxEvent {
    pub seq: u64,
    pub tick: u32,
    pub actor_kind: SkuFxActorKind,
    pub actor_agent_idx: Option<usize>,
    pub region: WorldRegionId,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub floor_level: u8,
    pub action: CivicActionKind,
    pub ontology_sku_id: u8,
    pub commodity: Option<SupplyCommodity>,
    pub dish_id: Option<u8>,
    pub profile: SkuFxProfile,
}

/// Monotonic 64-slot ring buffer of deterministic per-SKU interaction FX events on `SimWorld`.
///
/// Client audio/VFX/CGI/animation systems inspect this strictly read-only via [`Self::events_since`]
/// with their own local `last_seq` cursor, guaranteeing zero mutation of `SimWorld` / `StateHash`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkuInteractionFxRing {
    slots: [Option<SkuInteractionFxEvent>; SKU_FX_RING_CAP],
    pub next_seq: u64,
    pub total_emitted: u64,
    pub protagonist_emitted: u64,
    pub npc_emitted: u64,
}

impl Default for SkuInteractionFxRing {
    fn default() -> Self {
        Self::new()
    }
}

impl SkuInteractionFxRing {
    pub const fn new() -> Self {
        Self {
            slots: [None; SKU_FX_RING_CAP],
            next_seq: 1,
            total_emitted: 0,
            protagonist_emitted: 0,
            npc_emitted: 0,
        }
    }

    /// Assigns the next monotonic sequence number, stores the event in the ring, and returns `seq`.
    pub fn push(&mut self, mut ev: SkuInteractionFxEvent) -> u64 {
        let seq = self.next_seq;
        ev.seq = seq;
        let idx = ((seq - 1) as usize) % SKU_FX_RING_CAP;
        self.slots[idx] = Some(ev);
        self.next_seq = self.next_seq.saturating_add(1);
        self.total_emitted = self.total_emitted.saturating_add(1);
        if ev.actor_kind.is_protagonist() {
            self.protagonist_emitted = self.protagonist_emitted.saturating_add(1);
        } else {
            self.npc_emitted = self.npc_emitted.saturating_add(1);
        }
        seq
    }

    /// Highest emitted sequence number (`0` when empty).
    #[inline]
    pub const fn latest_seq(&self) -> u64 {
        self.next_seq.saturating_sub(1)
    }

    /// Read-only ascending-`seq` iterator over buffered events strictly newer than `last_seq`.
    pub fn events_since(&self, last_seq: u64) -> SkuFxEventsSince<'_> {
        let latest = self.latest_seq();
        let oldest_available = latest
            .saturating_sub((SKU_FX_RING_CAP as u64).saturating_sub(1))
            .max(1);
        let cur_seq = last_seq.saturating_add(1).max(oldest_available);
        SkuFxEventsSince {
            ring: self,
            cur_seq,
            end_seq_inclusive: latest,
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.bytes(b"jianghu.w10.sku_fx_ring.v1")
            .u64(self.next_seq)
            .u64(self.total_emitted)
            .u64(self.protagonist_emitted)
            .u64(self.npc_emitted);
        let latest = self.latest_seq();
        let start = latest.saturating_sub(15).max(1);
        for seq in start..=latest {
            let idx = ((seq - 1) as usize) % SKU_FX_RING_CAP;
            if let Some(ev) = self.slots[idx]
                && ev.seq == seq
            {
                h.u64(ev.seq)
                    .u32(ev.tick)
                    .u8(ev.actor_kind.tag_u8())
                    .u32(u32::from(ev.actor_kind.actor_id_u16()))
                    .u8(ev.region as u8)
                    .i32(ev.x_mm)
                    .i32(ev.z_mm)
                    .u8(ev.floor_level)
                    .u8(ev.action as u8)
                    .u8(ev.ontology_sku_id)
                    .u8(ev.commodity.map_or(u8::MAX, |c| c as u8))
                    .u8(ev.dish_id.unwrap_or(u8::MAX))
                    .u8(ev.profile.anim as u8)
                    .u8(ev.profile.sfx as u8)
                    .u8(ev.profile.vfx as u8)
                    .u8(ev.profile.cgi_prop as u8);
            }
        }
    }
}

/// Zero-allocation read-only iterator returned by [`SkuInteractionFxRing::events_since`].
pub struct SkuFxEventsSince<'a> {
    ring: &'a SkuInteractionFxRing,
    cur_seq: u64,
    end_seq_inclusive: u64,
}

impl<'a> Iterator for SkuFxEventsSince<'a> {
    type Item = &'a SkuInteractionFxEvent;

    fn next(&mut self) -> Option<Self::Item> {
        while self.cur_seq <= self.end_seq_inclusive {
            let seq = self.cur_seq;
            self.cur_seq += 1;
            let idx = ((seq - 1) as usize) % SKU_FX_RING_CAP;
            if let Some(ev) = self.ring.slots[idx].as_ref()
                && ev.seq == seq
            {
                return Some(ev);
            }
        }
        None
    }
}

/// Maps every `SupplyCommodity` (`28/28`) onto a valid `FINISHED_SUPPLIES` SKU index (`0..66`).
#[inline]
pub const fn commodity_ontology_sku_id(commodity: SupplyCommodity) -> u8 {
    if let Some(id) = commodity.to_ontology_finished_id() {
        return id;
    }
    match commodity {
        SupplyCommodity::RawGrain => 19, // sup.wuda_steamed_bun (wheat grain)
        SupplyCommodity::IronOre => 43,  // sup.shanwenjia_cuirass (iron/steel)
        SupplyCommodity::CharcoalFuel => SKU_LAMP_OIL, // hearth fuel / lamp oil
        SupplyCommodity::WildHerbs => 24, // sup.jinchuang_balm (wild apothecary herbs)
        SupplyCommodity::RawSilk => 0,   // sup.beizi_celadon (Huzhou silk)
        SupplyCommodity::CleanWater => 8, // sup.rose_dew_flask (clear spring water)
        SupplyCommodity::Soapberry => SKU_MUGWORT_BATH_HERBS, // bathhouse soapberry/herbs
        SupplyCommodity::NightsoilCompost => SKU_BAMBOO_PAPER, // sanitation ledger
        _ => SKU_LAMP_OIL,
    }
}

/// Resolves any of the `66/66` finished ontology SKUs directly onto its canonical [`SkuFxProfile`].
#[inline]
pub const fn resolve_finished_sku_fx(finished_sku_id: u8) -> (u8, SkuFxProfile) {
    let clamped = if (finished_sku_id as usize) < FINISHED_SUPPLY_COUNT {
        finished_sku_id
    } else {
        (FINISHED_SUPPLY_COUNT - 1) as u8
    };
    (clamped, sku_fx_profile(clamped))
}

/// Resolves any of the `28/28` [`SupplyCommodity`]s onto `(ontology_sku_id, SkuFxProfile)`.
pub const fn resolve_commodity_sku_fx(commodity: SupplyCommodity) -> (u8, SkuFxProfile) {
    let sku_id = commodity_ontology_sku_id(commodity);
    let mut prof = sku_fx_profile(sku_id);
    match commodity {
        SupplyCommodity::RawGrain | SupplyCommodity::MilledFlour => {
            prof.anim = SkuAnimClass::GrindBrewApothecary;
            prof.sfx = SkuSfxClass::StoneMillGrind;
            prof.vfx = SkuVfxClass::FlourDustPuff;
            prof.cgi_prop = SkuCgiPropClass::PastryPlatterBox;
        }
        SupplyCommodity::CleanWater => {
            prof.anim = SkuAnimClass::WashSanitize;
            prof.sfx = SkuSfxClass::WarmWaterSplash;
            prof.vfx = SkuVfxClass::WaterSplashDroplets;
            prof.cgi_prop = SkuCgiPropClass::MugwortBathLadle;
        }
        SupplyCommodity::Soapberry => {
            prof.anim = SkuAnimClass::PourScoopBath;
            prof.sfx = SkuSfxClass::WarmWaterSplash;
            prof.vfx = SkuVfxClass::BathSteamCloud;
            prof.cgi_prop = SkuCgiPropClass::MugwortBathLadle;
        }
        SupplyCommodity::MugwortHerbs => {
            prof.anim = SkuAnimClass::PourScoopBath;
            prof.sfx = SkuSfxClass::WarmWaterSplash;
            prof.vfx = SkuVfxClass::HerbalJadeMist;
            prof.cgi_prop = SkuCgiPropClass::MugwortBathLadle;
        }
        SupplyCommodity::CharcoalFuel => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::CrateTimberThud;
            prof.vfx = SkuVfxClass::WarmLampEmber;
            prof.cgi_prop = SkuCgiPropClass::OilLampLanternGlow;
        }
        SupplyCommodity::IronOre
        | SupplyCommodity::WroughtSteel
        | SupplyCommodity::ForgedBlades => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::IronForgeRing;
            prof.vfx = SkuVfxClass::KilnForgeSparks;
            prof.cgi_prop = SkuCgiPropClass::CraftHammerAnvil;
        }
        SupplyCommodity::RawSilk | SupplyCommodity::WovenCloth => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::LoomShuttleClack;
            prof.vfx = SkuVfxClass::SilkPetalShimmer;
            prof.cgi_prop = SkuCgiPropClass::SilkGarmentSwatch;
        }
        SupplyCommodity::SummerGauze
        | SupplyCommodity::WinterCloaks
        | SupplyCommodity::WorkTunics => {
            prof.anim = SkuAnimClass::DrapeEquipGarment;
            prof.sfx = SkuSfxClass::SilkClothRustle;
            prof.vfx = SkuVfxClass::SilkPetalShimmer;
            prof.cgi_prop = SkuCgiPropClass::SilkGarmentSwatch;
        }
        SupplyCommodity::BambooPaper => {
            prof.anim = SkuAnimClass::WashSanitize;
            prof.sfx = SkuSfxClass::BambooPaperRustle;
            prof.vfx = SkuVfxClass::PaperLeafFlutter;
            prof.cgi_prop = SkuCgiPropClass::BambooPaperRoll;
        }
        SupplyCommodity::NightsoilCompost => {
            prof.anim = SkuAnimClass::CoinParcelTrade;
            prof.sfx = SkuSfxClass::CrateTimberThud;
            prof.vfx = SkuVfxClass::WaterSplashDroplets;
            prof.cgi_prop = SkuCgiPropClass::MugwortBathLadle;
        }
        SupplyCommodity::TempleIncense => {
            prof.anim = SkuAnimClass::OfferIncenseBow;
            prof.sfx = SkuSfxClass::IncenseSparkCrackle;
            prof.vfx = SkuVfxClass::IncenseSmokeRibbon;
            prof.cgi_prop = SkuCgiPropClass::LitIncenseSticks;
        }
        SupplyCommodity::LampOil => {
            prof.anim = SkuAnimClass::CoinParcelTrade;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.vfx = SkuVfxClass::WarmLampEmber;
            prof.cgi_prop = SkuCgiPropClass::OilLampLanternGlow;
        }
        SupplyCommodity::CeladonWare => {
            prof.anim = SkuAnimClass::CoinParcelTrade;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.vfx = SkuVfxClass::GoldCopperGlint;
            prof.cgi_prop = SkuCgiPropClass::PorcelainVasePiece;
        }
        SupplyCommodity::StationeryScrolls => {
            prof.anim = SkuAnimClass::BrushCalligraphyScroll;
            prof.sfx = SkuSfxClass::InkBrushScrollUnroll;
            prof.vfx = SkuVfxClass::InkWashMotes;
            prof.cgi_prop = SkuCgiPropClass::CalligraphyScrollBrush;
        }
        SupplyCommodity::MusicalLutes => {
            prof.anim = SkuAnimClass::StrumPlayInstrument;
            prof.sfx = SkuSfxClass::PipaGuqinPluck;
            prof.vfx = SkuVfxClass::AcousticInkRipple;
            prof.cgi_prop = SkuCgiPropClass::PipaGuqinInstrument;
        }
        SupplyCommodity::WildHerbs | SupplyCommodity::HealingElixirs => {
            prof.anim = SkuAnimClass::GrindBrewApothecary;
            prof.sfx = SkuSfxClass::StoneMillGrind;
            prof.vfx = SkuVfxClass::HerbalJadeMist;
            prof.cgi_prop = SkuCgiPropClass::ApothecaryMortar;
        }
        SupplyCommodity::TeaCakes => {
            prof.anim = SkuAnimClass::SipTeaWine;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.vfx = SkuVfxClass::HotSteamCurl;
            prof.cgi_prop = SkuCgiPropClass::CeladonTeaBowlPour;
        }
        SupplyCommodity::AgedWine => {
            prof.anim = SkuAnimClass::SipTeaWine;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.vfx = SkuVfxClass::WarmLampEmber;
            prof.cgi_prop = SkuCgiPropClass::WineJugCup;
        }
        SupplyCommodity::SpicesSalt => {
            prof.anim = SkuAnimClass::CoinParcelTrade;
            prof.sfx = SkuSfxClass::CopperCoinCascade;
            prof.vfx = SkuVfxClass::FlourDustPuff;
            prof.cgi_prop = SkuCgiPropClass::CopperCoinPouchArc;
        }
        SupplyCommodity::CookedMeals | SupplyCommodity::FreshCarp => {
            prof.anim = SkuAnimClass::EatBowlChopsticks;
            prof.sfx = SkuSfxClass::HotSizzleSlurp;
            prof.vfx = SkuVfxClass::HotSteamCurl;
            prof.cgi_prop = SkuCgiPropClass::SteamingSoupBowl;
        }
    }
    (sku_id, prof)
}

/// Resolves any of the `48/48` [`SONG_MENU`] dishes onto `(ontology_sku_id, SkuFxProfile)`,
/// refining `vfx` by [`DishThermalProfile`] (`Hot`/`Neutral`/`Chilled`) and `anim`/`sfx`/`cgi_prop`
/// by [`CulinaryCategory`].
pub fn resolve_dish_sku_fx(dish_id: u8) -> (u8, SkuFxProfile) {
    let idx = (dish_id as usize) % SONG_DISH_COUNT;
    let spec = &SONG_MENU[idx];
    let sku_id = match (spec.category, spec.thermal) {
        (CulinaryCategory::TeaBeverage, DishThermalProfile::Chilled) => SKU_COOL_PERILLA_DRINK,
        (CulinaryCategory::TeaBeverage, DishThermalProfile::Hot) => SKU_GINGER_TEA,
        (CulinaryCategory::TeaBeverage, DishThermalProfile::Neutral) => SKU_LUAN_BRICK_TEA,
        (CulinaryCategory::FineLiquor, _) => 30, // sup.fanlou_amber_wine
        (CulinaryCategory::SignatureDish, _) => 15, // sup.steamed_taihu_carp
        (CulinaryCategory::NoodleStaple, _) => 16, // sup.mutton_soup_noodle
        (CulinaryCategory::StreetSnack, _) => 19, // sup.wuda_steamed_bun
        (CulinaryCategory::SongDessert, _) => 20, // sup.osmanthus_lotus_cake
    };
    let mut prof = sku_fx_profile(sku_id);
    match spec.category {
        CulinaryCategory::TeaBeverage => {
            prof.anim = SkuAnimClass::SipTeaWine;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.cgi_prop = SkuCgiPropClass::CeladonTeaBowlPour;
        }
        CulinaryCategory::FineLiquor => {
            prof.anim = SkuAnimClass::SipTeaWine;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.cgi_prop = SkuCgiPropClass::WineJugCup;
        }
        CulinaryCategory::SignatureDish | CulinaryCategory::NoodleStaple => {
            prof.anim = SkuAnimClass::EatBowlChopsticks;
            prof.sfx = SkuSfxClass::HotSizzleSlurp;
            prof.cgi_prop = SkuCgiPropClass::SteamingSoupBowl;
        }
        CulinaryCategory::StreetSnack | CulinaryCategory::SongDessert => {
            prof.anim = SkuAnimClass::BitePastrySnack;
            prof.sfx = SkuSfxClass::CrispPastryCrunch;
            prof.cgi_prop = SkuCgiPropClass::PastryPlatterBox;
        }
    }
    prof.vfx = match spec.thermal {
        DishThermalProfile::Hot => SkuVfxClass::HotSteamCurl,
        DishThermalProfile::Chilled => {
            prof.accent_rgb_u8 = [182, 210, 218]; // calibrated ice-mist pale cyan
            SkuVfxClass::ChilledFrostVapor
        }
        DishThermalProfile::Neutral => match spec.category {
            CulinaryCategory::TeaBeverage => SkuVfxClass::PaperLeafFlutter,
            CulinaryCategory::SongDessert => SkuVfxClass::SilkPetalShimmer,
            CulinaryCategory::FineLiquor => SkuVfxClass::WarmLampEmber,
            CulinaryCategory::StreetSnack => SkuVfxClass::FlourDustPuff,
            CulinaryCategory::SignatureDish | CulinaryCategory::NoodleStaple => {
                SkuVfxClass::HotSteamCurl
            }
        },
    };
    (sku_id, prof)
}

/// Resolves any of the `16/16` [`SectorBomRecipe`]s onto `(ontology_sku_id, output_commodity, SkuFxProfile)`.
pub const fn resolve_recipe_sku_fx(recipe: SectorBomRecipe) -> (u8, SupplyCommodity, SkuFxProfile) {
    let (out_comm, _) = recipe.output();
    let (sku_id, mut prof) = resolve_commodity_sku_fx(out_comm);
    match recipe {
        SectorBomRecipe::MillGrainToFlour => {
            prof.anim = SkuAnimClass::GrindBrewApothecary;
            prof.sfx = SkuSfxClass::StoneMillGrind;
            prof.vfx = SkuVfxClass::FlourDustPuff;
            prof.cgi_prop = SkuCgiPropClass::PastryPlatterBox;
        }
        SectorBomRecipe::CookFlourMeals | SectorBomRecipe::SteamCarpMeals => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::HotSizzleSlurp;
            prof.vfx = SkuVfxClass::HotSteamCurl;
            prof.cgi_prop = SkuCgiPropClass::SteamingSoupBowl;
        }
        SectorBomRecipe::SmeltWroughtSteel | SectorBomRecipe::ForgeMartialBlade => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::IronForgeRing;
            prof.vfx = SkuVfxClass::KilnForgeSparks;
            prof.cgi_prop = SkuCgiPropClass::CraftHammerAnvil;
        }
        SectorBomRecipe::BrewHealingElixir | SectorBomRecipe::BlendMugwortBathHerbs => {
            prof.anim = SkuAnimClass::GrindBrewApothecary;
            prof.sfx = SkuSfxClass::StoneMillGrind;
            prof.vfx = SkuVfxClass::HerbalJadeMist;
            prof.cgi_prop = SkuCgiPropClass::ApothecaryMortar;
        }
        SectorBomRecipe::WeaveSongCloth
        | SectorBomRecipe::TailorWinterCloak
        | SectorBomRecipe::WeaveSummerGauze
        | SectorBomRecipe::TailorWorkTunic => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::LoomShuttleClack;
            prof.vfx = SkuVfxClass::SilkPetalShimmer;
            prof.cgi_prop = SkuCgiPropClass::SilkGarmentSwatch;
        }
        SectorBomRecipe::RoastTeaCakes => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.vfx = SkuVfxClass::HotSteamCurl;
            prof.cgi_prop = SkuCgiPropClass::CeladonTeaBowlPour;
        }
        SectorBomRecipe::BrewAgedWine => {
            prof.anim = SkuAnimClass::SipTeaWine;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.vfx = SkuVfxClass::WarmLampEmber;
            prof.cgi_prop = SkuCgiPropClass::WineJugCup;
        }
        SectorBomRecipe::PressBambooPaper => {
            prof.anim = SkuAnimClass::CraftHammerLoom;
            prof.sfx = SkuSfxClass::BambooPaperRustle;
            prof.vfx = SkuVfxClass::PaperLeafFlutter;
            prof.cgi_prop = SkuCgiPropClass::BambooPaperRoll;
        }
        SectorBomRecipe::RollTempleIncense => {
            prof.anim = SkuAnimClass::OfferIncenseBow;
            prof.sfx = SkuSfxClass::IncenseSparkCrackle;
            prof.vfx = SkuVfxClass::IncenseSmokeRibbon;
            prof.cgi_prop = SkuCgiPropClass::LitIncenseSticks;
        }
        SectorBomRecipe::CraftMusicalLute => {
            prof.anim = SkuAnimClass::StrumPlayInstrument;
            prof.sfx = SkuSfxClass::PipaGuqinPluck;
            prof.vfx = SkuVfxClass::AcousticInkRipple;
            prof.cgi_prop = SkuCgiPropClass::PipaGuqinInstrument;
        }
    }
    (sku_id, out_comm, prof)
}

/// Single shared per-SKU FX resolver invoked identically by Protagonist (`sim.rs`),
/// 40 Qinghe residents (`life_sim.rs`), physical carriers (`npc_nav.rs`), and outer
/// 18-city citizens (`life_sim.rs`).
pub fn resolve_civic_sku_fx(
    action: CivicActionKind,
    outcome: Option<&CivicActionOutcome>,
    commodity_hint: Option<SupplyCommodity>,
    dish_hint: Option<u8>,
) -> (u8, Option<SupplyCommodity>, Option<u8>, SkuFxProfile) {
    let used_herbs = outcome.is_some_and(|o| o.used_herbs);
    let used_paper = outcome.is_some_and(|o| o.used_bamboo_paper);
    let out_comm = outcome.and_then(|o| o.commodity_used).or(commodity_hint);
    let out_dish = outcome.and_then(|o| o.dish_served).or(dish_hint);
    let out_recipe = outcome.and_then(|o| o.crafted_recipe);

    match action {
        CivicActionKind::EatMeal => {
            let did = out_dish.unwrap_or(0) % (SONG_DISH_COUNT as u8);
            let (sku_id, prof) = resolve_dish_sku_fx(did);
            (
                sku_id,
                out_comm.or(Some(SupplyCommodity::CookedMeals)),
                Some(did),
                prof,
            )
        }
        CivicActionKind::BatheInTub => {
            let comm = if used_herbs {
                SupplyCommodity::MugwortHerbs
            } else {
                SupplyCommodity::Soapberry
            };
            let mut prof = sku_fx_profile(SKU_MUGWORT_BATH_HERBS);
            prof.anim = SkuAnimClass::PourScoopBath;
            prof.sfx = SkuSfxClass::WarmWaterSplash;
            prof.vfx = if used_herbs {
                SkuVfxClass::HerbalJadeMist
            } else {
                SkuVfxClass::BathSteamCloud
            };
            prof.cgi_prop = SkuCgiPropClass::MugwortBathLadle;
            (SKU_MUGWORT_BATH_HERBS, Some(comm), None, prof)
        }
        CivicActionKind::UseLatrine => {
            let comm = if used_paper {
                SupplyCommodity::BambooPaper
            } else {
                SupplyCommodity::CleanWater
            };
            let mut prof = sku_fx_profile(SKU_BAMBOO_PAPER);
            prof.anim = SkuAnimClass::WashSanitize;
            prof.sfx = if used_paper {
                SkuSfxClass::BambooPaperRustle
            } else {
                SkuSfxClass::WarmWaterSplash
            };
            prof.vfx = if used_paper {
                SkuVfxClass::PaperLeafFlutter
            } else {
                SkuVfxClass::WaterSplashDroplets
            };
            prof.cgi_prop = SkuCgiPropClass::BambooPaperRoll;
            (SKU_BAMBOO_PAPER, Some(comm), None, prof)
        }
        CivicActionKind::WashAtWell => {
            let (sku_id, prof) = resolve_commodity_sku_fx(SupplyCommodity::CleanWater);
            (sku_id, Some(SupplyCommodity::CleanWater), None, prof)
        }
        CivicActionKind::WatchPerformance => {
            let mut prof = sku_fx_profile(36); // sup.rosewood_guzheng
            prof.anim = SkuAnimClass::StrumPlayInstrument;
            prof.sfx = SkuSfxClass::WoodenClapperOpera;
            prof.vfx = SkuVfxClass::AcousticInkRipple;
            prof.cgi_prop = SkuCgiPropClass::PipaGuqinInstrument;
            (36, Some(SupplyCommodity::MusicalLutes), None, prof)
        }
        CivicActionKind::BuyApparel => {
            let comm = out_comm.unwrap_or(SupplyCommodity::WinterCloaks);
            let sku_id = match comm {
                SupplyCommodity::SummerGauze => SKU_SUMMER_SILK_GAUZE,
                SupplyCommodity::WorkTunics => SKU_WORK_TUNIC,
                _ => commodity_ontology_sku_id(comm),
            };
            let mut prof = sku_fx_profile(sku_id);
            prof.anim = SkuAnimClass::DrapeEquipGarment;
            prof.sfx = SkuSfxClass::SilkClothRustle;
            prof.vfx = SkuVfxClass::SilkPetalShimmer;
            prof.cgi_prop = SkuCgiPropClass::SilkGarmentSwatch;
            (sku_id, Some(comm), None, prof)
        }
        CivicActionKind::ClinicTreatment => {
            let mut prof = sku_fx_profile(24); // sup.jinchuang_balm
            prof.anim = SkuAnimClass::GrindBrewApothecary;
            prof.sfx = SkuSfxClass::CeramicClinkPour;
            prof.vfx = SkuVfxClass::HerbalJadeMist;
            prof.cgi_prop = SkuCgiPropClass::ApothecaryMortar;
            (24, Some(SupplyCommodity::HealingElixirs), None, prof)
        }
        CivicActionKind::SleepOnBed => {
            let mut prof = sku_fx_profile(SKU_LAMP_OIL);
            prof.anim = SkuAnimClass::DrapeEquipGarment;
            prof.sfx = SkuSfxClass::SilkClothRustle;
            prof.vfx = SkuVfxClass::WarmLampEmber;
            prof.cgi_prop = SkuCgiPropClass::OilLampLanternGlow;
            (SKU_LAMP_OIL, Some(SupplyCommodity::LampOil), None, prof)
        }
        CivicActionKind::CraftAtStation => {
            if let Some(recipe) = out_recipe {
                let (sku_id, comm, prof) = resolve_recipe_sku_fx(recipe);
                (sku_id, Some(comm), None, prof)
            } else {
                let comm = out_comm.unwrap_or(SupplyCommodity::WroughtSteel);
                let (sku_id, prof) = resolve_commodity_sku_fx(comm);
                (sku_id, Some(comm), None, prof)
            }
        }
        CivicActionKind::TradeAtCounter => {
            let comm = out_comm.unwrap_or(SupplyCommodity::MilledFlour);
            let sku_id = commodity_ontology_sku_id(comm);
            let mut prof = sku_fx_profile(sku_id);
            prof.anim = SkuAnimClass::CoinParcelTrade;
            prof.sfx = SkuSfxClass::CopperCoinCascade;
            prof.vfx = SkuVfxClass::GoldCopperGlint;
            prof.cgi_prop = SkuCgiPropClass::CopperCoinPouchArc;
            (sku_id, Some(comm), None, prof)
        }
        CivicActionKind::HaulCargo => {
            let comm = out_comm.unwrap_or(SupplyCommodity::RawGrain);
            let (sku_id, mut prof) = resolve_commodity_sku_fx(comm);
            prof.anim = SkuAnimClass::CoinParcelTrade;
            prof.sfx = SkuSfxClass::CrateTimberThud;
            (sku_id, Some(comm), None, prof)
        }
        CivicActionKind::OfferIncense => {
            let mut prof = sku_fx_profile(SKU_TEMPLE_INCENSE);
            prof.anim = SkuAnimClass::OfferIncenseBow;
            prof.sfx = SkuSfxClass::IncenseSparkCrackle;
            prof.vfx = SkuVfxClass::IncenseSmokeRibbon;
            prof.cgi_prop = SkuCgiPropClass::LitIncenseSticks;
            (
                SKU_TEMPLE_INCENSE,
                Some(SupplyCommodity::TempleIncense),
                None,
                prof,
            )
        }
        CivicActionKind::BuyHouseholdSku => {
            let comm = out_comm.unwrap_or(SupplyCommodity::LampOil);
            let (sku_id, mut prof) = resolve_commodity_sku_fx(comm);
            if matches!(comm, SupplyCommodity::SpicesSalt) {
                return (SKU_ZIGONG_WELL_SALT, Some(comm), None, prof);
            }
            if matches!(comm, SupplyCommodity::CeladonWare) {
                return (SKU_JINGDE_CELADON_CUP, Some(comm), None, prof);
            }
            if matches!(comm, SupplyCommodity::StationeryScrolls) {
                return (SKU_HUZHOU_BRUSH_INK, Some(comm), None, prof);
            }
            prof.sfx = match comm {
                SupplyCommodity::LampOil | SupplyCommodity::CeladonWare => {
                    SkuSfxClass::CeramicClinkPour
                }
                SupplyCommodity::BambooPaper => SkuSfxClass::BambooPaperRustle,
                SupplyCommodity::TempleIncense => SkuSfxClass::IncenseSparkCrackle,
                SupplyCommodity::StationeryScrolls => SkuSfxClass::InkBrushScrollUnroll,
                SupplyCommodity::MusicalLutes => SkuSfxClass::PipaGuqinPluck,
                SupplyCommodity::SummerGauze
                | SupplyCommodity::WinterCloaks
                | SupplyCommodity::WorkTunics => SkuSfxClass::SilkClothRustle,
                _ => SkuSfxClass::CopperCoinCascade,
            };
            (sku_id, Some(comm), None, prof)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::supply_chain::SUPPLY_COMMODITY_COUNT;

    #[test]
    fn w10_sku_fx_resolver_covers_all_66_skus_28_commodities_48_dishes_16_recipes_and_13_civic_actions()
     {
        let mut anim_mask = 0u32;
        let mut sfx_mask = 0u32;
        let mut vfx_mask = 0u32;
        let mut cgi_mask = 0u32;

        // 1. All 66 finished ontology SKUs
        for id in 0..FINISHED_SUPPLY_COUNT as u8 {
            let (resolved, prof) = resolve_finished_sku_fx(id);
            assert_eq!(resolved, id);
            assert!((30..=96).contains(&prof.duration_ticks));
            assert!(prof.intensity_bps > 0 && prof.intensity_bps <= 10_000);
            anim_mask |= 1u32 << (prof.anim as u8);
            sfx_mask |= 1u32 << (prof.sfx as u8);
            vfx_mask |= 1u32 << (prof.vfx as u8);
            cgi_mask |= 1u32 << (prof.cgi_prop as u8);
        }
        assert_eq!(anim_mask, (1u32 << SkuAnimClass::COUNT) - 1);
        assert_eq!(sfx_mask, (1u32 << SkuSfxClass::COUNT) - 1);
        assert_eq!(vfx_mask, (1u32 << SkuVfxClass::COUNT) - 1);
        assert_eq!(cgi_mask, (1u32 << SkuCgiPropClass::COUNT) - 1);

        // 2. All 28 SupplyCommodities map cleanly to valid ontology SKUs (< 66)
        assert_eq!(SupplyCommodity::ALL.len(), SUPPLY_COMMODITY_COUNT);
        for &c in &SupplyCommodity::ALL {
            let (sku_id, prof) = resolve_commodity_sku_fx(c);
            assert!(usize::from(sku_id) < FINISHED_SUPPLY_COUNT);
            assert!(prof.duration_ticks >= 30);
        }

        // 3. All 48 SONG_MENU dishes refine VFX by DishThermalProfile & CGI prop by CulinaryCategory
        let mut saw_hot = false;
        let mut saw_chilled = false;
        let mut saw_neutral = false;
        for did in 0..SONG_DISH_COUNT as u8 {
            let (sku_id, prof) = resolve_dish_sku_fx(did);
            assert!(usize::from(sku_id) < FINISHED_SUPPLY_COUNT);
            let spec = &SONG_MENU[usize::from(did)];
            match spec.thermal {
                DishThermalProfile::Hot => {
                    assert_eq!(prof.vfx, SkuVfxClass::HotSteamCurl);
                    saw_hot = true;
                }
                DishThermalProfile::Chilled => {
                    assert_eq!(prof.vfx, SkuVfxClass::ChilledFrostVapor);
                    saw_chilled = true;
                }
                DishThermalProfile::Neutral => {
                    saw_neutral = true;
                }
            }
            match spec.category {
                CulinaryCategory::TeaBeverage => {
                    assert_eq!(prof.cgi_prop, SkuCgiPropClass::CeladonTeaBowlPour);
                }
                CulinaryCategory::FineLiquor => {
                    assert_eq!(prof.cgi_prop, SkuCgiPropClass::WineJugCup);
                }
                CulinaryCategory::SignatureDish | CulinaryCategory::NoodleStaple => {
                    assert_eq!(prof.cgi_prop, SkuCgiPropClass::SteamingSoupBowl);
                }
                CulinaryCategory::StreetSnack | CulinaryCategory::SongDessert => {
                    assert_eq!(prof.cgi_prop, SkuCgiPropClass::PastryPlatterBox);
                }
            }
        }
        assert!(saw_hot && saw_chilled && saw_neutral);

        // 4. All 16 SectorBomRecipes & all 13 CivicActionKinds resolve cleanly
        for &recipe in &SectorBomRecipe::ALL {
            let (sku_id, comm, prof) = resolve_recipe_sku_fx(recipe);
            assert!(usize::from(sku_id) < FINISHED_SUPPLY_COUNT);
            assert_eq!(comm, recipe.output().0);
            assert!(prof.duration_ticks >= 30);
        }
        for &act in &CivicActionKind::ALL {
            let (sku_id, _comm, _dish, prof) = resolve_civic_sku_fx(act, None, None, None);
            assert!(usize::from(sku_id) < FINISHED_SUPPLY_COUNT);
            assert!(prof.duration_ticks >= 30);
        }

        // 5. Monotonic ring buffer cursor & wrap-around (`SKU_FX_RING_CAP = 128`)
        let mut ring = SkuInteractionFxRing::new();
        assert_eq!(ring.latest_seq(), 0);
        assert_eq!(ring.events_since(0).count(), 0);
        let push_n = (SKU_FX_RING_CAP + 16) as u32;
        for i in 0..push_n {
            let (_, _, _, prof) = resolve_civic_sku_fx(
                CivicActionKind::ALL[(i as usize) % CivicActionKind::ALL.len()],
                None,
                None,
                Some((i % (SONG_DISH_COUNT as u32)) as u8),
            );
            let seq = ring.push(SkuInteractionFxEvent {
                seq: 0,
                tick: i,
                actor_kind: if i % 2 == 0 {
                    SkuFxActorKind::Protagonist
                } else {
                    SkuFxActorKind::QingheResident((i % 40) as u8)
                },
                actor_agent_idx: if i % 2 == 0 { None } else { Some(i as usize) },
                region: WorldRegionId::QingheTown,
                x_mm: 1_000,
                y_mm: 0,
                z_mm: 2_000,
                yaw_u16: 0,
                floor_level: 0,
                action: CivicActionKind::ALL[(i as usize) % CivicActionKind::ALL.len()],
                ontology_sku_id: (i % (FINISHED_SUPPLY_COUNT as u32)) as u8,
                commodity: Some(SupplyCommodity::ALL[(i as usize) % SUPPLY_COMMODITY_COUNT]),
                dish_id: None,
                profile: prof,
            });
            assert_eq!(seq, u64::from(i) + 1);
        }
        assert_eq!(ring.total_emitted, u64::from(push_n));
        assert_eq!(ring.protagonist_emitted, u64::from(push_n / 2));
        assert_eq!(ring.npc_emitted, u64::from(push_n / 2));
        assert_eq!(ring.latest_seq(), u64::from(push_n));
        let all_buffered: Vec<u64> = ring.events_since(0).map(|e| e.seq).collect();
        assert_eq!(all_buffered.len(), SKU_FX_RING_CAP);
        assert_eq!(all_buffered[0], 17);
        assert_eq!(*all_buffered.last().unwrap(), u64::from(push_n));
        let tail_start = u64::from(push_n) - 5;
        let tail: Vec<u64> = ring.events_since(tail_start).map(|e| e.seq).collect();
        assert_eq!(
            tail,
            ((tail_start + 1)..=u64::from(push_n)).collect::<Vec<u64>>()
        );
    }
}
