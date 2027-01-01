#!/usr/bin/env python3
"""
Wave-19 (`M127`) Deterministic Tactile Anti-Rubber GLB PBR Compiler.

Upgrades non-character binary glTF 2.0 (`.glb`) landmarks, warhorse mount, market/dining
props, and botanical foliage packs in-place with physically calibrated `512x512` PoT PBR
maps derived from the shared `tools/art/bake_physical_materials.py` ontology:
  - Crisp `512x512` PoT embedded PNG textures (eliminating `192x192` non-PoT and `128^2` maps)
  - Procedural multi-scale tangent-space micro-normals (`|XY|_rms >= 0.14`, `hf_rms >= 0.08`)
  - True multi-scale cavity/seam ORM (`R=AO` `std >= 0.05` & `min <= 0.48`, `G=Roughness`
    calibrated per material with `std >= 0.045`, `B=Metallic = 0` on ALL dielectrics)
  - Explicitly wired `occlusionTexture` referencing the ORM texture (`strength = 0.88..0.96`)
  - `KHR_materials_specular` (`specularFactor = 0.28..0.44`) on matte dielectrics, stripping
    bogus `KHR_materials_clearcoat` car-paint coatings from horses, wood, cloth, and stone
  - Valid `TANGENT` (`VEC4` `FLOAT`) computed per primitive whenever `TEXCOORD_0` + `NORMAL`
    exist and `TANGENT` is missing
  - Zero geometry/skin/animation/UV/`COLOR_1` mutation; auto-refreshes derived `song_light/`
    twins via `tools/art/fit_song_light.py` and syncs non-character model manifests

Strict Path Safety:
  Hard-refuses to modify character/wearable assets (`m38_chars/*`, `song_citizen_72j_base.glb`,
  `m89_guqin_zither_prop.glb`, `linan_douli.glb`, `song_head.glb`, `song_hero_coat.glb`,
  `song_robe_male.glb`, `gourd_douli.glb`, `rig_humanoid_song.glb`), `linan_pier.glb`
  (owned by `fit_pier.py`), or Houdini CRC-locked `rbd_vat/*` fracture meshes.

Usage:
    python tools/art/upgrade_glb_pbr_tactile.py --write --sync-manifests
    python tools/art/upgrade_glb_pbr_tactile.py --check
    python tools/art/upgrade_glb_pbr_tactile.py --targets hongqiao_bridge.glb song_warhorse.glb --write
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import io
import json
import os
from pathlib import Path
import struct
import sys
import tempfile
import time
from typing import Any

import numpy as np
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools import advanced_static_audit as static_audit  # noqa: E402
from tools import upgrade_wave5_hero_glbs as wave5  # noqa: E402
from tools.art import bake_physical_materials as phys_mats  # noqa: E402
from tools.art import fit_song_light as song_light  # noqa: E402

MODELS_ROOT = REPO_ROOT / "rust" / "assets" / "models"
TEX_SIZE = 512
MAX_GLB_BYTES = 6 * 1024 * 1024  # 6.0 MiB strict compact budget

# Hard-coded deny-list: strictly zero overlap with character/wearable/pier/VAT writers
FORBIDDEN_PREFIXES: tuple[str, ...] = (
    "m38_chars/",
    "rbd_vat/",
    "song_light/",
)
FORBIDDEN_EXACT: frozenset[str] = frozenset(
    {
        "song_citizen_72j_base.glb",
        "m89_guqin_zither_prop.glb",
        "linan_douli.glb",
        "song_head.glb",
        "song_hero_coat.glb",
        "song_robe_male.glb",
        "gourd_douli.glb",
        "rig_humanoid_song.glb",
        "linan_pier.glb",
    }
)

# Curated Wave-19 Track [W19-2] non-character target GLBs (39 source GLBs + 15 song_light twins)
DEFAULT_TARGETS: tuple[str, ...] = (
    # Hero Landmarks & Mounts (#1120 / #1122 / #1126)
    "hongqiao_bridge.glb",
    "song_warhorse.glb",
    "horse_hitching_post.glb",
    "stone_guardian_lion.glb",
    "stone_paifang.glb",
    "taihu_rock.glb",
    # Market Stalls, Dining, Tea & Interior Props (#1120 / #1122 / #1126)
    "tea_table.glb",
    "wine_jar.glb",
    "wine_vat.glb",
    "amphora_barrel_cluster.glb",
    "carved_banquet_table.glb",
    "m82_song_festivals/m82_diancha_tea_contest_stall.glb",
    "m39_gastronomy/song_night_market_stall.glb",
    "m39_gastronomy/song_banquet_feast_set.glb",
    "m39_gastronomy/song_diancha_tea_set.glb",
    "m84_interactive_festivals/m84_diancha_whisk_table.glb",
    "market_parasol.glb",
    "scroll_bookshelf.glb",
    "storyteller_stage.glb",
    "apothecary_cabinet.glb",
    "bronze_ding.glb",
    "grain_barge.glb",
    "oxcart.glb",
    "promenade_lamp.glb",
    "sampan_boat.glb",
    "song_lantern.glb",
    "stone_lantern.glb",
    "war_drum.glb",
    "wild_boar.glb",
    # Botanical Foliage & Flora Packs (m120_botaniq + m73_botaniq)
    "m120_botaniq/camellia_tea_shrub.glb",
    "m120_botaniq/golden_ginkgo_tree.glb",
    "m120_botaniq/peach_blossom_tree.glb",
    "m120_botaniq/song_maple_tree.glb",
    "m120_botaniq/wildflower_sedge_cluster.glb",
    "m120_botaniq/woodland_fern_azalea.glb",
    "m73_botaniq/m73_botaniq_bamboo_grove.glb",
    "m73_botaniq/m73_botaniq_lingnan_banyan.glb",
    "m73_botaniq/m73_botaniq_lotus_reed_cluster.glb",
    "m73_botaniq/m73_botaniq_peony_shrub.glb",
    "m73_botaniq/m73_botaniq_taishan_pine.glb",
    "m73_botaniq/m73_botaniq_weeping_willow.glb",
)


# --------------------------------------------------------------------------------------
# Canonical Tactile Material Archetypes (backed by bake_physical_materials.py ontology)
# --------------------------------------------------------------------------------------


@dataclass(frozen=True)
class TactileArchetype:
    key: str
    canonical_spec: str
    rough_min: float
    rough_max: float
    metallic: float
    specular_factor: float | None
    occlusion_strength: float
    normal_rms_target: float
    hf_weight: float
    albedo_grain_amp: float
    is_dry_matte: bool  # True -> roughness mean must stay >= 0.72; False -> >= 0.54 (or metal)


def build_tactile_archetypes() -> dict[str, TactileArchetype]:
    """Derive tactile GLB archetypes directly from canonical `bake_physical_materials` specs."""
    canon = {spec["id"]: spec["optical_pbr"] for spec in phys_mats.build_physical_material_specs()}

    def _range(spec_id: str, floor_lo: float, floor_hi: float) -> tuple[float, float]:
        dry = float(canon[spec_id]["roughness_dry"])
        lo = max(floor_lo, min(floor_hi - 0.14, dry - 0.06))
        hi = max(lo + 0.16, min(0.96, max(floor_hi, dry + 0.12)))
        return round(lo, 3), round(hi, 3)

    def _spec(spec_id: str, lo: float, hi: float) -> float:
        refl = float(canon[spec_id]["reflectance"])
        return round(max(lo, min(hi, refl * 0.85)), 3)

    timber_lo, timber_hi = _range("song_aged_wood", 0.76, 0.94)
    lacq_lo, lacq_hi = _range("song_timber_lacquer", 0.57, 0.77)
    stone_lo, stone_hi = _range("song_weathered_limestone", 0.75, 0.95)
    slate_lo, slate_hi = _range("song_basalt_stone", 0.75, 0.94)
    ceramic_lo, ceramic_hi = _range("song_glazed_ceramic", 0.54, 0.74)
    bamboo_lo, bamboo_hi = _range("song_bamboo", 0.74, 0.92)
    cloth_lo, cloth_hi = _range("song_silk_linen", 0.77, 0.95)
    bronze_lo, bronze_hi = _range("song_bronze_steel", 0.33, 0.55)

    return {
        "weathered_timber": TactileArchetype(
            key="weathered_timber",
            canonical_spec="song_aged_wood",
            rough_min=timber_lo,
            rough_max=timber_hi,
            metallic=0.0,
            specular_factor=_spec("song_aged_wood", 0.30, 0.34),
            occlusion_strength=0.95,
            normal_rms_target=0.24,
            hf_weight=0.52,
            albedo_grain_amp=0.11,
            is_dry_matte=True,
        ),
        "aged_vermilion_lacquer": TactileArchetype(
            key="aged_vermilion_lacquer",
            canonical_spec="song_timber_lacquer",
            rough_min=lacq_lo,
            rough_max=lacq_hi,
            metallic=0.0,
            specular_factor=_spec("song_timber_lacquer", 0.38, 0.42),
            occlusion_strength=0.92,
            normal_rms_target=0.20,
            hf_weight=0.55,
            albedo_grain_amp=0.08,
            is_dry_matte=False,
        ),
        "rosewood_lacquer": TactileArchetype(
            key="rosewood_lacquer",
            canonical_spec="song_timber_lacquer",
            rough_min=max(0.58, lacq_lo),
            rough_max=max(0.76, lacq_hi),
            metallic=0.0,
            specular_factor=_spec("song_timber_lacquer", 0.38, 0.42),
            occlusion_strength=0.92,
            normal_rms_target=0.20,
            hf_weight=0.54,
            albedo_grain_amp=0.09,
            is_dry_matte=False,
        ),
        "carved_stone": TactileArchetype(
            key="carved_stone",
            canonical_spec="song_weathered_limestone",
            rough_min=stone_lo,
            rough_max=stone_hi,
            metallic=0.0,
            specular_factor=_spec("song_weathered_limestone", 0.28, 0.32),
            occlusion_strength=0.96,
            normal_rms_target=0.25,
            hf_weight=0.56,
            albedo_grain_amp=0.11,
            is_dry_matte=True,
        ),
        "slate_roof": TactileArchetype(
            key="slate_roof",
            canonical_spec="song_basalt_stone",
            rough_min=slate_lo,
            rough_max=slate_hi,
            metallic=0.0,
            specular_factor=_spec("song_basalt_stone", 0.30, 0.34),
            occlusion_strength=0.95,
            normal_rms_target=0.24,
            hf_weight=0.52,
            albedo_grain_amp=0.10,
            is_dry_matte=True,
        ),
        "stoneware_ceramic": TactileArchetype(
            key="stoneware_ceramic",
            canonical_spec="song_glazed_ceramic",
            rough_min=ceramic_lo,
            rough_max=ceramic_hi,
            metallic=0.0,
            specular_factor=_spec("song_glazed_ceramic", 0.42, 0.46),
            occlusion_strength=0.90,
            normal_rms_target=0.19,
            hf_weight=0.54,
            albedo_grain_amp=0.07,
            is_dry_matte=False,
        ),
        "horse_coat_hair": TactileArchetype(
            key="horse_coat_hair",
            canonical_spec="song_silk_linen",
            rough_min=0.75,
            rough_max=0.91,
            metallic=0.0,
            specular_factor=_spec("song_silk_linen", 0.30, 0.34),
            occlusion_strength=0.92,
            normal_rms_target=0.22,
            hf_weight=0.60,
            albedo_grain_amp=0.10,
            is_dry_matte=True,
        ),
        "pebbled_leather": TactileArchetype(
            key="pebbled_leather",
            canonical_spec="song_aged_wood",
            rough_min=0.72,
            rough_max=0.88,
            metallic=0.0,
            specular_factor=_spec("song_aged_wood", 0.34, 0.38),
            occlusion_strength=0.92,
            normal_rms_target=0.22,
            hf_weight=0.58,
            albedo_grain_amp=0.09,
            is_dry_matte=True,
        ),
        "woven_cloth_hemp": TactileArchetype(
            key="woven_cloth_hemp",
            canonical_spec="song_silk_linen",
            rough_min=cloth_lo,
            rough_max=cloth_hi,
            metallic=0.0,
            specular_factor=_spec("song_silk_linen", 0.26, 0.30),
            occlusion_strength=0.95,
            normal_rms_target=0.24,
            hf_weight=0.62,
            albedo_grain_amp=0.09,
            is_dry_matte=True,
        ),
        "bamboo_woven": TactileArchetype(
            key="bamboo_woven",
            canonical_spec="song_bamboo",
            rough_min=bamboo_lo,
            rough_max=bamboo_hi,
            metallic=0.0,
            specular_factor=_spec("song_bamboo", 0.32, 0.36),
            occlusion_strength=0.94,
            normal_rms_target=0.23,
            hf_weight=0.56,
            albedo_grain_amp=0.09,
            is_dry_matte=True,
        ),
        "bark_furrow": TactileArchetype(
            key="bark_furrow",
            canonical_spec="song_aged_wood",
            rough_min=0.80,
            rough_max=0.95,
            metallic=0.0,
            specular_factor=_spec("song_aged_wood", 0.28, 0.32),
            occlusion_strength=0.96,
            normal_rms_target=0.26,
            hf_weight=0.56,
            albedo_grain_amp=0.10,
            is_dry_matte=True,
        ),
        "veined_foliage": TactileArchetype(
            key="veined_foliage",
            canonical_spec="song_bamboo",
            rough_min=0.74,
            rough_max=0.90,
            metallic=0.0,
            specular_factor=_spec("song_bamboo", 0.32, 0.36),
            occlusion_strength=0.90,
            normal_rms_target=0.20,
            hf_weight=0.56,
            albedo_grain_amp=0.06,
            is_dry_matte=True,
        ),
        "lantern_paper": TactileArchetype(
            key="lantern_paper",
            canonical_spec="song_silk_linen",
            rough_min=0.74,
            rough_max=0.90,
            metallic=0.0,
            specular_factor=_spec("song_silk_linen", 0.30, 0.34),
            occlusion_strength=0.88,
            normal_rms_target=0.20,
            hf_weight=0.58,
            albedo_grain_amp=0.06,
            is_dry_matte=True,
        ),
        "organic_food_foam": TactileArchetype(
            key="organic_food_foam",
            canonical_spec="song_silk_linen",
            rough_min=0.66,
            rough_max=0.84,
            metallic=0.0,
            specular_factor=_spec("song_silk_linen", 0.36, 0.40),
            occlusion_strength=0.88,
            normal_rms_target=0.18,
            hf_weight=0.58,
            albedo_grain_amp=0.07,
            is_dry_matte=False,
        ),
        "aged_bronze_iron": TactileArchetype(
            key="aged_bronze_iron",
            canonical_spec="song_bronze_steel",
            rough_min=bronze_lo,
            rough_max=bronze_hi,
            metallic=1.0,
            specular_factor=None,
            occlusion_strength=0.92,
            normal_rms_target=0.19,
            hf_weight=0.56,
            albedo_grain_amp=0.08,
            is_dry_matte=False,
        ),
    }


ARCHETYPES: dict[str, TactileArchetype] = build_tactile_archetypes()

EXACT_MATERIAL_ARCHETYPE: dict[str, str] = {
    # Hongqiao Bridge
    "AbutmentGranite": "carved_stone",
    "HongqiaoArchTimber": "weathered_timber",
    "HongqiaoVermilion": "aged_vermilion_lacquer",
    "HongqiaoDeckPlank": "weathered_timber",
    "LotusFinial": "carved_stone",
    "LampRoofSlate": "slate_roof",
    # Song Warhorse
    "horse_coat": "horse_coat_hair",
    "horse_mane": "horse_coat_hair",
    "horse_hoof": "pebbled_leather",
    "horse_tack": "pebbled_leather",
    "horse_brocade": "woven_cloth_hemp",
    "horse_brass": "aged_bronze_iron",
    # Hitching Post
    "hitch_granite": "carved_stone",
    "hitch_ring": "aged_bronze_iron",
    "hitch_trough_wood": "weathered_timber",
    # Tea Table & Wine Jar / Vat
    "DarkRosewood": "rosewood_lacquer",
    "LacquerTop": "rosewood_lacquer",
    "BrassCorner": "aged_bronze_iron",
    "ClayGlaze": "stoneware_ceramic",
    "HempCord": "woven_cloth_hemp",
    "RedSealCloth": "woven_cloth_hemp",
    # Amphora Barrel Cluster & Banquet Table
    "OakStave": "weathered_timber",
    "WovenBasket": "bamboo_woven",
    "BasketFruit": "organic_food_foam",
    "BarrelHoop": "aged_bronze_iron",
    "WineEwerBronze": "aged_bronze_iron",
    "FeastLacquer": "rosewood_lacquer",
    "SongCeladon": "stoneware_ceramic",
    "DingWhite": "stoneware_ceramic",
    "AmphoraGlaze": "stoneware_ceramic",
    "CeladonJar": "stoneware_ceramic",
    "GlazedRoast": "organic_food_foam",
    # Stalls & Tea Ceremony
    "M82_TeaStallWood": "weathered_timber",
    "M82_TeaStallCanopy": "woven_cloth_hemp",
    "M82_JianzhanBowl": "stoneware_ceramic",
    "M82_DianchaFoam": "organic_food_foam",
    "M82_TeaBronzeEwer": "aged_bronze_iron",
    "M82_TeaLanternGlow": "lantern_paper",
    "StallTimber": "weathered_timber",
    "IndigoLinenAwning": "woven_cloth_hemp",
    "StallLacquer": "aged_vermilion_lacquer",
    "ClayStoveStone": "carved_stone",
    "BambooSteamer": "bamboo_woven",
    "StallLantern": "lantern_paper",
    "ChaxianBamboo": "bamboo_woven",
    "TangpingCopper": "aged_bronze_iron",
    "DianchaTeaFoam": "organic_food_foam",
    "JianzhanGlaze": "stoneware_ceramic",
    "ChabaixiRosewood": "rosewood_lacquer",
    # Feast & Diancha Tea Sets
    "GiltBronze": "aged_bronze_iron",
    "SongSilverEwer": "aged_bronze_iron",
    "SongLacquerRed": "aged_vermilion_lacquer",
    "BanquetRosewood": "rosewood_lacquer",
    "RuCeladon": "stoneware_ceramic",
    "LongquanCeladon": "stoneware_ceramic",
    "RuDessertPlate": "stoneware_ceramic",
    "JianHaresFur": "stoneware_ceramic",
    "TeaArtJade": "stoneware_ceramic",
    "IvoryChopsticks": "stoneware_ceramic",
    "BambooWhisk": "bamboo_woven",
    "SedgeTwine": "woven_cloth_hemp",
    "DongpoGlaze": "organic_food_foam",
    "FishBrothGold": "organic_food_foam",
    "CrabRoeGold": "organic_food_foam",
    "MandarinOrange": "organic_food_foam",
    "ScallionGreen": "organic_food_foam",
    "OsmanthusCream": "organic_food_foam",
    "LotusPastryGold": "organic_food_foam",
    "LotusPastryPink": "organic_food_foam",
    "OsmanthusBlossom": "organic_food_foam",
    "DianchaSnowFoam": "organic_food_foam",
    # Hero Market / City / Transit Props
    "OiledSilkCanopy": "woven_cloth_hemp",
    "BambooPole": "bamboo_woven",
    "StoneDrumBase": "carved_stone",
    "ParasolFinial": "aged_bronze_iron",
    "CarvedMossGranite": "carved_stone",
    "DarkCarvedGranite": "carved_stone",
    "StoneBellBronze": "aged_bronze_iron",
    "PaifangGranite": "carved_stone",
    "PaifangTrim": "carved_stone",
    "PaifangRoofTile": "slate_roof",
    "PaifangPlaque": "carved_stone",
    "TaihuLimestone": "carved_stone",
    "SongWalnut": "rosewood_lacquer",
    "CodexBlue": "woven_cloth_hemp",
    "CodexRed": "woven_cloth_hemp",
    "ScrollPaper": "woven_cloth_hemp",
    "CeladonVase": "stoneware_ceramic",
    "StageLacquer": "aged_vermilion_lacquer",
    "StagePlinth": "carved_stone",
    "StageDeck": "weathered_timber",
    "StageGilt": "aged_bronze_iron",
    "StageCurtain": "woven_cloth_hemp",
    "StageTile": "slate_roof",
    "ChestnutCabinet": "rosewood_lacquer",
    "DrawerWood": "rosewood_lacquer",
    "BrassPull": "aged_bronze_iron",
    "BronzeRim": "aged_bronze_iron",
    "PatinaBronze": "aged_bronze_iron",
    "BronzeGold": "aged_bronze_iron",
    "WheelRimIron": "aged_bronze_iron",
    "BargeCabin": "weathered_timber",
    "CargoCrate": "weathered_timber",
    "BargeDeck": "weathered_timber",
    "BargeHull": "weathered_timber",
    "CargoJar": "stoneware_ceramic",
    "BurlapSack": "woven_cloth_hemp",
    "WovenTarp": "woven_cloth_hemp",
    "CartTimber": "weathered_timber",
    "RopeBand": "woven_cloth_hemp",
    "LampCapSlate": "slate_roof",
    "PlinthGranite": "carved_stone",
    "LampShaftLacquer": "aged_vermilion_lacquer",
    "WovenBambooHood": "bamboo_woven",
    "DeckPlanks": "weathered_timber",
    "AgedBoatWood": "weathered_timber",
    "BambooRib": "bamboo_woven",
    "TasselRed": "woven_cloth_hemp",
    "WeatheredGranite": "carved_stone",
    "DrumHide": "pebbled_leather",
    "ImperialCrimson": "aged_vermilion_lacquer",
    "StandTimber": "weathered_timber",
    "WildBoarHide": "horse_coat_hair",
    "BoarIvoryTusk": "stoneware_ceramic",
}


def classify_material_archetype(glb_rel: str, mat_name: str, mat: dict[str, Any]) -> str:
    """Deterministically assign a canonical tactile archetype, enforcing zero dielectric metallic."""
    if mat_name in EXACT_MATERIAL_ARCHETYPE:
        cand = EXACT_MATERIAL_ARCHETYPE[mat_name]
        if cand == "aged_bronze_iron" and static_audit._is_dielectric_material_name(mat_name):
            return "carved_stone"
        return cand

    low = mat_name.lower()
    rel_low = glb_rel.lower()
    is_dielectric = static_audit._is_dielectric_material_name(mat_name)

    if any(k in rel_low for k in ("m120_botaniq/", "m73_botaniq/")):
        if any(k in low for k in ("bark", "trunk", "stem")):
            return "bark_furrow"
        if any(k in low for k in ("culm", "stalk")) and "bamboo" in low or "reedstalk" in low:
            return "bamboo_woven"
        return "veined_foliage"

    if not is_dielectric and any(
        k in low for k in ("brass", "bronze", "iron", "copper", "silver", "gilt", "hoop", "metal", "steel")
    ):
        return "aged_bronze_iron"

    if any(k in low for k in ("vermilion", "crimson", "lacquerred", "stalllacquer", "stagelacquer")):
        return "aged_vermilion_lacquer"
    if any(k in low for k in ("rosewood", "walnut", "chestnut", "lacquer")):
        return "rosewood_lacquer"
    if any(k in low for k in ("bamboo", "reed", "steamer", "whisk")):
        return "bamboo_woven"
    if any(k in low for k in ("bark", "trunk")):
        return "bark_furrow"
    if any(k in low for k in ("foliage", "leaf", "leaves", "frond", "needle", "fern", "lotus", "peony", "blossom")):
        return "veined_foliage"
    if any(k in low for k in ("slate", "tile", "roof")):
        return "slate_roof"
    if any(k in low for k in ("granite", "stone", "limestone", "rock", "plinth", "marble")):
        return "carved_stone"
    if any(k in low for k in ("glaze", "celadon", "ceramic", "porcelain", "jar", "vase", "amphora", "bowl", "plate", "jade", "ivory", "clay")):
        return "stoneware_ceramic"
    if any(k in low for k in ("horse_coat", "mane", "fur", "boarhide", "coat")):
        return "horse_coat_hair"
    if any(k in low for k in ("leather", "tack", "hoof", "hide", "saddle")):
        return "pebbled_leather"
    if any(k in low for k in ("cloth", "linen", "silk", "hemp", "rope", "cord", "burlap", "tarp", "awning", "canopy", "brocade", "curtain", "tassel", "paper", "codex", "twine", "sash")):
        return "woven_cloth_hemp"
    if any(k in low for k in ("lantern", "glow", "wick")):
        return "lantern_paper"
    if any(k in low for k in ("foam", "roast", "pastry", "cream", "broth", "orange", "scallion", "roe")):
        return "organic_food_foam"
    return "weathered_timber"


# --------------------------------------------------------------------------------------
# Seamless 512x512 Procedural Heightfield, Normal, Cavity AO, Roughness & Albedo Engine
# --------------------------------------------------------------------------------------


def _seed_u64(tag: str) -> int:
    return int.from_bytes(hashlib.sha256(tag.encode("utf-8")).digest()[:8], "little")


def _fft_band_noise(
    rng: np.random.Generator,
    size: int,
    f_lo: float,
    f_hi: float,
    aniso_x: float = 1.0,
    aniso_y: float = 1.0,
    slope: float = 1.2,
) -> np.ndarray:
    """Generate 100% seamlessly periodic 2D bandpass noise via rfft2."""
    white = rng.standard_normal((size, size)).astype(np.float32)
    spec = np.fft.rfft2(white)
    fy = np.fft.fftfreq(size, d=1.0 / size)[:, None] * aniso_y
    fx = np.fft.rfftfreq(size, d=1.0 / size)[None, :] * aniso_x
    freq = np.hypot(fx, fy).astype(np.float32)

    mask = np.zeros_like(freq, dtype=np.float32)
    valid = (freq >= max(0.5, f_lo * 0.5)) & (freq <= f_hi * 1.5)
    f_v = np.maximum(freq[valid], 1e-4)
    lo_ramp = np.clip((f_v - f_lo * 0.5) / max(0.5, f_lo * 0.5), 0.0, 1.0)
    hi_ramp = np.clip((f_hi * 1.5 - f_v) / max(1.0, f_hi * 0.5), 0.0, 1.0)
    mask[valid] = (lo_ramp * hi_ramp) * (f_v ** (-slope))
    mask[0, 0] = 0.0

    field = np.fft.irfft2(spec * mask, s=(size, size)).astype(np.float32)
    std = float(field.std())
    if std > 1e-6:
        field /= std
    return field


def _periodic_box_blur(img: np.ndarray, radius: int) -> np.ndarray:
    """Fast exact periodic 2D box blur via padded cumsum."""
    if radius <= 0:
        return img.copy()
    k = 2 * radius + 1
    # Horizontal pass
    p = np.pad(img, ((0, 0), (radius, radius)), mode="wrap")
    c = np.cumsum(np.pad(p, ((0, 0), (1, 0)), mode="constant"), axis=1, dtype=np.float64)
    h = (c[:, k:] - c[:, :-k]) / float(k)
    # Vertical pass
    p2 = np.pad(h, ((radius, radius), (0, 0)), mode="wrap")
    c2 = np.cumsum(np.pad(p2, ((1, 0), (0, 0)), mode="constant"), axis=0, dtype=np.float64)
    out = (c2[k:, :] - c2[:-k, :]) / float(k)
    return out.astype(np.float32)


def _norm01(arr: np.ndarray) -> np.ndarray:
    lo = float(np.percentile(arr, 1.0))
    hi = float(np.percentile(arr, 99.0))
    if hi - lo < 1e-6:
        return np.full_like(arr, 0.5, dtype=np.float32)
    return np.clip((arr - lo) / (hi - lo), 0.0, 1.0).astype(np.float32)


def _scharr_xy(h: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """Periodic Scharr spatial derivatives on a tileable scalar field."""
    hm1_m1 = np.roll(np.roll(h, 1, axis=0), 1, axis=1)
    hm1_0 = np.roll(h, 1, axis=0)
    hm1_p1 = np.roll(np.roll(h, 1, axis=0), -1, axis=1)
    h0_m1 = np.roll(h, 1, axis=1)
    h0_p1 = np.roll(h, -1, axis=1)
    hp1_m1 = np.roll(np.roll(h, -1, axis=0), 1, axis=1)
    hp1_0 = np.roll(h, -1, axis=0)
    hp1_p1 = np.roll(np.roll(h, -1, axis=0), -1, axis=1)

    gx = (3.0 * hm1_p1 + 10.0 * h0_p1 + 3.0 * hp1_p1 - 3.0 * hm1_m1 - 10.0 * h0_m1 - 3.0 * hp1_m1) / 32.0
    gy = (3.0 * hp1_m1 + 10.0 * hp1_0 + 3.0 * hp1_p1 - 3.0 * hm1_m1 - 10.0 * hm1_0 - 3.0 * hm1_p1) / 32.0
    return gx.astype(np.float32), gy.astype(np.float32)


def synthesize_height_and_crevice(
    archetype_key: str,
    seed: int,
    size: int = TEX_SIZE,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Return `(height_01, crevice_01, micro_grain_signed)` seamless `size x size` float32 maps."""
    rng = np.random.default_rng(seed)
    u = np.linspace(0.0, 1.0, size, endpoint=False, dtype=np.float32)[None, :]
    v = np.linspace(0.0, 1.0, size, endpoint=False, dtype=np.float32)[:, None]

    macro = _fft_band_noise(rng, size, 2.0, 9.0, slope=1.25)
    meso = _fft_band_noise(rng, size, 10.0, 32.0, slope=1.0)
    fine = _fft_band_noise(rng, size, 32.0, 108.0, slope=0.75)

    if archetype_key == "weathered_timber":
        fiber = _fft_band_noise(rng, size, 12.0, 100.0, aniso_x=0.16, aniso_y=1.0, slope=0.80)
        rings = np.sin(2.0 * np.pi * (v * 9.0 + 0.22 * macro + 0.06 * meso))
        # 6 horizontal plank seams + staggered vertical butt joints
        plank_phase = (v * 6.0) % 1.0
        seam_h = np.exp(-((np.minimum(plank_phase, 1.0 - plank_phase) / 0.032) ** 2))
        plank_row = np.floor(v * 6.0).astype(np.int32)
        joint_u = (u + 0.37 * (plank_row % 3)) % 1.0
        seam_v = np.exp(-((np.minimum(joint_u, 1.0 - joint_u) / 0.012) ** 2))
        crevice = np.clip(0.85 * seam_h + 0.55 * seam_v + 0.25 * np.clip(-fiber - 0.5, 0.0, 1.5), 0.0, 1.0)
        h_raw = 0.26 * rings + 0.42 * fiber + 0.34 * fine - 1.15 * crevice + 0.14 * macro
        micro = 0.65 * fine + 0.35 * fiber

    elif archetype_key == "aged_vermilion_lacquer":
        brush = _fft_band_noise(rng, size, 14.0, 108.0, aniso_x=0.22, aniso_y=1.0, slope=0.75)
        crazing_field = _fft_band_noise(rng, size, 7.0, 26.0, slope=0.8)
        crackle = np.exp(-((np.abs(crazing_field) / 0.14) ** 2))
        wear_pits = np.clip(-meso - 0.85, 0.0, 1.5)
        crevice = np.clip(0.75 * crackle + 0.45 * wear_pits, 0.0, 1.0)
        h_raw = 0.32 * brush + 0.42 * fine + 0.16 * macro - 0.95 * crevice
        micro = 0.55 * fine + 0.45 * brush

    elif archetype_key == "rosewood_lacquer":
        grain = _fft_band_noise(rng, size, 16.0, 108.0, aniso_x=0.20, aniso_y=1.0, slope=0.75)
        pore_lines = np.clip(-grain - 0.65, 0.0, 1.5)
        frame_u = np.minimum(u, 1.0 - u)
        frame_v = np.minimum(v, 1.0 - v)
        bevel = np.exp(-((np.minimum(frame_u, frame_v) / 0.025) ** 2))
        crevice = np.clip(0.65 * bevel + 0.55 * pore_lines, 0.0, 1.0)
        h_raw = 0.38 * grain + 0.38 * fine + 0.18 * np.sin(2.0 * np.pi * (v * 12.0 + 0.16 * macro)) - 0.85 * crevice
        micro = 0.55 * fine + 0.45 * grain

    elif archetype_key == "carved_stone":
        chisel = _fft_band_noise(rng, size, 16.0, 102.0, aniso_x=0.45, aniso_y=1.0, slope=0.75)
        cracks_a = np.exp(-((np.abs(_fft_band_noise(rng, size, 5.0, 20.0, slope=0.9)) / 0.13) ** 2))
        pits = np.clip(-meso - 0.6, 0.0, 1.6)
        crevice = np.clip(0.75 * cracks_a + 0.55 * pits, 0.0, 1.0)
        h_raw = 0.30 * macro + 0.36 * meso + 0.44 * fine + 0.28 * chisel - 1.10 * crevice
        micro = 0.65 * fine + 0.35 * chisel

    elif archetype_key == "slate_roof":
        course_v = (v * 8.0) % 1.0
        course_row = np.floor(v * 8.0).astype(np.int32)
        flute_u = (u * 10.0 + 0.5 * (course_row % 2)) % 1.0
        lip = np.exp(-((course_v / 0.06) ** 2))
        flute_valley = np.exp(-((np.minimum(flute_u, 1.0 - flute_u) / 0.065) ** 2))
        crevice = np.clip(0.85 * lip + 0.65 * flute_valley + 0.25 * np.clip(-meso - 0.7, 0.0, 1.0), 0.0, 1.0)
        h_raw = 0.45 * (1.0 - course_v) + 0.22 * np.cos(2.0 * np.pi * flute_u) + 0.42 * fine + 0.20 * meso - 1.05 * crevice
        micro = 0.70 * fine + 0.30 * meso

    elif archetype_key == "stoneware_ceramic":
        wheel_ribs = np.sin(2.0 * np.pi * (v * 22.0 + 0.04 * macro))
        kaipian = np.exp(-((np.abs(_fft_band_noise(rng, size, 8.0, 32.0, slope=0.75)) / 0.12) ** 2))
        ash_speck = _fft_band_noise(rng, size, 32.0, 112.0, slope=0.65)
        crevice = np.clip(0.78 * kaipian + 0.30 * np.clip(-wheel_ribs - 0.4, 0.0, 1.0), 0.0, 1.0)
        h_raw = 0.28 * wheel_ribs + 0.44 * ash_speck + 0.16 * meso - 0.90 * crevice
        micro = 0.75 * ash_speck + 0.25 * wheel_ribs

    elif archetype_key == "horse_coat_hair":
        strands = _fft_band_noise(rng, size, 20.0, 116.0, aniso_x=0.14, aniso_y=1.0, slope=0.65)
        clumps = _fft_band_noise(rng, size, 8.0, 42.0, aniso_x=0.28, aniso_y=1.0, slope=0.8)
        partings = np.clip(-clumps - 0.55, 0.0, 1.6)
        crevice = np.clip(0.70 * partings + 0.45 * np.clip(-strands - 0.65, 0.0, 1.4), 0.0, 1.0)
        h_raw = 0.48 * strands + 0.32 * clumps + 0.26 * fine + 0.18 * macro - 0.90 * crevice
        micro = 0.65 * strands + 0.35 * fine

    elif archetype_key == "pebbled_leather":
        cells = _fft_band_noise(rng, size, 20.0, 68.0, slope=0.5)
        pebble = 1.0 - np.power(np.clip(np.abs(cells), 0.0, 2.5) / 2.5, 0.75)
        creases = np.exp(-((np.abs(_fft_band_noise(rng, size, 5.0, 18.0, slope=0.9)) / 0.15) ** 2))
        crevice = np.clip(0.72 * (1.0 - pebble) + 0.55 * creases, 0.0, 1.0)
        h_raw = 0.55 * pebble + 0.40 * fine + 0.18 * macro - 0.85 * crevice
        micro = 0.60 * fine + 0.40 * (pebble - 0.5) * 2.0

    elif archetype_key == "woven_cloth_hemp":
        n_threads = 44.0
        warp = np.cos(2.0 * np.pi * (u * n_threads + 0.05 * macro))
        weft = np.cos(2.0 * np.pi * (v * n_threads + 0.05 * macro))
        checker = np.sign(np.sin(np.pi * u * n_threads) * np.sin(np.pi * v * n_threads))
        weave = 0.5 * (warp + weft) + 0.28 * checker * (warp - weft)
        slub = _fft_band_noise(rng, size, 12.0, 90.0, aniso_x=0.35, aniso_y=1.0, slope=0.6)
        crevice = np.clip(0.75 * np.clip(-weave - 0.15, 0.0, 1.4) + 0.30 * np.clip(-macro - 0.6, 0.0, 1.2), 0.0, 1.0)
        h_raw = 0.52 * weave + 0.30 * slub + 0.34 * fine + 0.18 * macro - 0.85 * crevice
        micro = 0.55 * fine + 0.45 * weave

    elif archetype_key == "bamboo_woven":
        fibers = _fft_band_noise(rng, size, 18.0, 108.0, aniso_x=0.16, aniso_y=1.0, slope=0.70)
        strip_v = np.cos(2.0 * np.pi * v * 14.0)
        node_u = np.exp(-((((u * 3.0) % 1.0 - 0.5) / 0.035) ** 2))
        groove = np.exp(-((np.abs(np.sin(np.pi * v * 14.0)) / 0.14) ** 2))
        crevice = np.clip(0.75 * groove + 0.35 * np.clip(-fibers - 0.6, 0.0, 1.4), 0.0, 1.0)
        h_raw = 0.35 * strip_v + 0.44 * fibers + 0.34 * fine + 0.24 * node_u - 0.95 * crevice
        micro = 0.55 * fibers + 0.45 * fine

    elif archetype_key == "bark_furrow":
        furrows = _fft_band_noise(rng, size, 8.0, 56.0, aniso_x=1.0, aniso_y=0.18, slope=0.7)
        deep_fissure = np.exp(-((np.abs(furrows + 0.35) / 0.22) ** 2))
        lenticels = _fft_band_noise(rng, size, 18.0, 96.0, aniso_x=0.25, aniso_y=1.0, slope=0.75)
        crevice = np.clip(0.85 * deep_fissure + 0.42 * np.clip(-furrows - 0.55, 0.0, 1.5), 0.0, 1.0)
        h_raw = 0.45 * furrows + 0.24 * lenticels + 0.42 * fine + 0.20 * macro - 1.15 * crevice
        micro = 0.60 * fine + 0.40 * lenticels

    elif archetype_key == "veined_foliage":
        # Periodic pinnate leaf venation + cellular lamina micro-dimples
        midrib = np.exp(-((((u * 4.0) % 1.0 - 0.5) / 0.045) ** 2))
        chevron = np.sin(2.0 * np.pi * (v * 14.0 + np.abs((u * 4.0) % 1.0 - 0.5) * 4.0 + 0.06 * macro))
        veins = np.exp(-((np.abs(chevron) / 0.18) ** 2))
        lamina = _fft_band_noise(rng, size, 28.0, 110.0, slope=0.70)
        crevice = np.clip(0.68 * veins + 0.35 * np.clip(-meso - 0.5, 0.0, 1.3) + 0.30 * midrib, 0.0, 1.0)
        h_raw = 0.26 * midrib + 0.28 * chevron + 0.44 * lamina + 0.22 * meso - 0.78 * crevice
        micro = 0.70 * lamina + 0.30 * chevron

    elif archetype_key == "lantern_paper":
        mulberry = _fft_band_noise(rng, size, 14.0, 102.0, aniso_x=0.35, aniso_y=1.0, slope=0.70)
        cross = _fft_band_noise(rng, size, 14.0, 102.0, aniso_x=1.0, aniso_y=0.35, slope=0.70)
        rib = np.exp(-((np.abs(np.sin(np.pi * v * 12.0)) / 0.10) ** 2))
        crevice = np.clip(0.65 * rib + 0.40 * np.clip(-(mulberry + cross) - 0.7, 0.0, 1.4), 0.0, 1.0)
        h_raw = 0.32 * mulberry + 0.28 * cross + 0.40 * fine - 0.80 * crevice
        micro = 0.55 * fine + 0.45 * mulberry

    elif archetype_key == "organic_food_foam":
        bubbles = _fft_band_noise(rng, size, 24.0, 110.0, slope=0.45)
        pores = np.clip(-bubbles - 0.45, 0.0, 1.6)
        crevice = np.clip(0.75 * pores + 0.30 * np.clip(-meso - 0.55, 0.0, 1.2), 0.0, 1.0)
        h_raw = 0.38 * bubbles + 0.42 * fine + 0.22 * meso - 0.85 * crevice
        micro = 0.65 * fine + 0.35 * bubbles

    else:  # aged_bronze_iron
        hammered = _fft_band_noise(rng, size, 10.0, 34.0, slope=0.75)
        brushed = _fft_band_noise(rng, size, 24.0, 112.0, aniso_x=0.22, aniso_y=1.0, slope=0.65)
        pitting = np.clip(-hammered - 0.7, 0.0, 1.5)
        crevice = np.clip(0.70 * pitting + 0.35 * np.clip(-brushed - 0.7, 0.0, 1.3), 0.0, 1.0)
        h_raw = 0.34 * hammered + 0.42 * brushed + 0.34 * fine - 0.85 * crevice
        micro = 0.55 * brushed + 0.45 * fine

    return _norm01(h_raw), np.clip(crevice, 0.0, 1.0).astype(np.float32), micro.astype(np.float32)


def _quantize_step(arr_u8: np.ndarray, step: int, *, keep_alpha: bool = False) -> np.ndarray:
    """Zero-bias uniform step quantization to improve lossless PNG Sub/Paeth compressibility."""
    if step <= 1:
        return arr_u8
    out = arr_u8.copy()
    ch = 3 if (keep_alpha and out.ndim == 3 and out.shape[-1] == 4) else out.shape[-1]
    q = ((out[..., :ch].astype(np.int32) + (step // 2)) // step) * step
    out[..., :ch] = np.clip(q, 0, 255).astype(np.uint8)
    return out


def _encode_png(arr_u8: np.ndarray, mode: str, *, quant_step: int = 1) -> bytes:
    arr = _quantize_step(arr_u8, quant_step, keep_alpha=(mode == "RGBA"))
    img = Image.fromarray(arr, mode=mode)
    buf = io.BytesIO()
    img.save(buf, format="PNG", compress_level=6)
    return buf.getvalue()


def _rnm_blend(n_base: np.ndarray, n_detail: np.ndarray) -> np.ndarray:
    """Reoriented Normal Mapping blend of two tangent-space unit normal maps `(H, W, 3)`."""
    t = n_base.copy()
    t[..., 2] += 1.0
    u = n_detail.copy()
    u[..., 0] = -u[..., 0]
    u[..., 1] = -u[..., 1]
    dot = np.sum(t * u, axis=-1, keepdims=True)
    denom = np.maximum(t[..., 2:3], 1e-4)
    r = t * (dot / denom) - u
    norm = np.maximum(np.linalg.norm(r, axis=-1, keepdims=True), 1e-5)
    r /= norm
    r[..., 2] = np.clip(r[..., 2], 0.15, 1.0)
    r /= np.maximum(np.linalg.norm(r, axis=-1, keepdims=True), 1e-5)
    return r


def _lin_to_srgb(x: np.ndarray) -> np.ndarray:
    x = np.clip(x, 0.0, 1.0)
    return np.where(x <= 0.0031308, 12.92 * x, 1.055 * np.power(x, 1.0 / 2.4) - 0.055)


def build_pbr_maps(
    arch: TactileArchetype,
    seed: int,
    *,
    existing_albedo: Image.Image | None,
    existing_normal: Image.Image | None,
    base_color_factor: list[float] | None,
    size: int = TEX_SIZE,
) -> tuple[bytes, bytes, bytes, bool]:
    """
    Build deterministic `(albedo_png, orm_png, normal_png, consumed_bcf)` at `size x size`.
    `consumed_bcf=True` means `baseColorFactor` was baked into a newly synthesized albedo
    and the material should reset `baseColorFactor` to `[1, 1, 1, alpha]`.
    """
    h, crevice, micro = synthesize_height_and_crevice(arch.key, seed, size=size)

    # 1. Multi-scale Cavity AO (`ORM.R`)
    h_fine_blur = _periodic_box_blur(h, radius=3)
    h_med_blur = _periodic_box_blur(h, radius=11)
    concavity = np.clip((h_fine_blur - h) * 3.0 + (h_med_blur - h) * 1.8, 0.0, 1.0)
    occ_raw = np.clip(0.55 * crevice + 0.45 * concavity, 0.0, 1.0)
    # Stretch to guarantee true deep crevices (min <= 0.42) & healthy variance (std >= 0.065)
    p98 = max(float(np.percentile(occ_raw, 98.5)), 0.15)
    occ_norm = np.clip(occ_raw / p98, 0.0, 1.0)
    ao = np.clip(0.97 - 0.61 * np.power(occ_norm, 0.85), 0.34, 0.99).astype(np.float32)

    # 2. Calibrated Roughness (`ORM.G`) coupled to AO + height + micro-speckle
    rng_r = np.random.default_rng(seed ^ 0x9E3779B97F4A7C15)
    r_noise = _fft_band_noise(rng_r, size, 12.0, 110.0, slope=0.7)
    r_driver = 0.50 * (1.0 - ao) / 0.65 + 0.32 * (1.0 - h) + 0.28 * np.clip(r_noise * 0.35 + 0.5, 0.0, 1.0)
    r_driver = _norm01(r_driver)
    # Expand contrast so std reliably clears >= 0.055 inside [rough_min, rough_max]
    r_centered = np.clip(0.5 + (r_driver - 0.5) * 1.48, 0.0, 1.0)
    rough = (arch.rough_min + (arch.rough_max - arch.rough_min) * r_centered).astype(np.float32)

    # 3. Metallic (`ORM.B`) — STRICTLY ZERO on all dielectrics!
    if arch.metallic > 0.5:
        metal = np.clip(0.80 + 0.17 * ao + 0.03 * np.clip(micro * 0.25, -1.0, 1.0), 0.75, 0.98).astype(np.float32)
    else:
        metal = np.zeros((size, size), dtype=np.float32)

    orm_u8 = np.stack(
        [
            np.round(np.clip(ao, 0.0, 1.0) * 255.0).astype(np.uint8),
            np.round(np.clip(rough, 0.0, 1.0) * 255.0).astype(np.uint8),
            np.round(np.clip(metal, 0.0, 1.0) * 255.0).astype(np.uint8),
        ],
        axis=-1,
    )

    # 4. Crisp Multi-Scale Tangent-Space Normal Map (`|XY|_rms >= 0.17`, `hf_rms >= 0.10`)
    # Blend meso height + crisp high-frequency grain before Scharr so micro-grain pops at 4x zoom
    h_for_n = h + arch.hf_weight * 0.22 * np.clip(micro, -2.5, 2.5)
    gx, gy = _scharr_xy(h_for_n)
    g_rms = float(np.sqrt(np.mean(gx * gx + gy * gy)))
    scale = arch.normal_rms_target / max(g_rms, 1e-5)
    nx = np.clip(-gx * scale, -0.78, 0.78)
    ny = np.clip(-gy * scale, -0.78, 0.78)
    nz = np.sqrt(np.maximum(0.08, 1.0 - nx * nx - ny * ny))
    n_proc = np.stack([nx, ny, nz], axis=-1).astype(np.float32)
    n_proc /= np.maximum(np.linalg.norm(n_proc, axis=-1, keepdims=True), 1e-5)

    # If original GLB had a genuine sculpted normal map (N_rms >= 0.12), RNM-fuse it with our crisp micro-normal
    n_final = n_proc
    if existing_normal is not None:
        old_im = existing_normal.convert("RGB")
        old_arr = np.asarray(old_im, dtype=np.float32) / 255.0
        old_xy = old_arr[..., :2] * 2.0 - 1.0
        old_rms = float(np.sqrt(np.mean(old_xy[..., 0] ** 2 + old_xy[..., 1] ** 2)))
        if old_rms >= 0.12:
            if old_im.size != (size, size):
                old_im = old_im.resize((size, size), Image.Resampling.LANCZOS)
                old_arr = np.asarray(old_im, dtype=np.float32) / 255.0
            o_nx = (old_arr[..., 0] * 2.0 - 1.0) * 0.52
            o_ny = (old_arr[..., 1] * 2.0 - 1.0) * 0.52
            o_nz = np.sqrt(np.maximum(0.15, 1.0 - np.clip(o_nx * o_nx + o_ny * o_ny, 0.0, 0.85)))
            n_old = np.stack([o_nx, o_ny, o_nz], axis=-1).astype(np.float32)
            n_final = _rnm_blend(n_old, n_proc)

    norm_u8 = np.stack(
        [
            np.round(np.clip(n_final[..., 0] * 0.5 + 0.5, 0.0, 1.0) * 255.0).astype(np.uint8),
            np.round(np.clip(n_final[..., 1] * 0.5 + 0.5, 0.0, 1.0) * 255.0).astype(np.uint8),
            np.round(np.clip(n_final[..., 2] * 0.5 + 0.5, 0.0, 1.0) * 255.0).astype(np.uint8),
        ],
        axis=-1,
    )

    # 5. Crisp `512x512` Albedo (preserves painted motifs & alpha cutouts!)
    cavity_tint = 0.86 + 0.14 * ((ao - 0.34) / 0.65)
    micro_mod = 1.0 + arch.albedo_grain_amp * np.clip(micro * 0.45 + (h - 0.5) * 0.7, -1.2, 1.2)
    consumed_bcf = False

    if existing_albedo is not None:
        has_alpha = existing_albedo.mode in ("RGBA", "LA") or ("transparency" in existing_albedo.info)
        orig_w, orig_h = existing_albedo.size
        src = existing_albedo.convert("RGBA" if has_alpha else "RGB")
        if src.size != (size, size):
            src = src.resize((size, size), Image.Resampling.LANCZOS)
        arr = np.asarray(src, dtype=np.float32) / 255.0
        # Gentler micro-blend on already-512 painted maps; crisper grain boost on upscaled <=256 maps
        strength = 0.45 if (orig_w >= size and orig_h >= size) else 0.90
        mod = (1.0 - strength) + strength * (cavity_tint * micro_mod)
        rgb = np.clip(arr[..., :3] * mod[..., None], 0.0, 1.0)
        if has_alpha:
            out_a = np.asarray(src, dtype=np.uint8)[..., 3:4]
            alb_u8 = np.concatenate([np.round(rgb * 255.0).astype(np.uint8), out_a], axis=-1)
            albedo_png = _encode_png(alb_u8, "RGBA", quant_step=8)
        else:
            albedo_png = _encode_png(np.round(rgb * 255.0).astype(np.uint8), "RGB", quant_step=8)
    else:
        consumed_bcf = True
        bcf = base_color_factor if (base_color_factor and len(base_color_factor) >= 3) else [0.62, 0.58, 0.52, 1.0]
        base_srgb = _lin_to_srgb(np.array(bcf[:3], dtype=np.float32))
        rng_c = np.random.default_rng(seed ^ 0x517CC1B727220A95)
        warmth = _fft_band_noise(rng_c, size, 3.0, 16.0, slope=1.1)
        hue_shift = np.stack([warmth * 0.025, warmth * 0.008, -warmth * 0.022], axis=-1)
        rgb = np.clip(base_srgb[None, None, :] * (cavity_tint * micro_mod)[..., None] + hue_shift, 0.01, 0.98)
        albedo_png = _encode_png(np.round(rgb * 255.0).astype(np.uint8), "RGB", quant_step=8)

    # Zero-bias step quantization keeps pure 24-bit RGB PNGs crisp while cutting GLB sizes ~50%
    orm_png = _encode_png(orm_u8, "RGB", quant_step=8)
    normal_png = _encode_png(norm_u8, "RGB", quant_step=8)
    return albedo_png, orm_png, normal_png, consumed_bcf


# --------------------------------------------------------------------------------------
# Binary GLB 2.0 Unpack / Tangent Computation / Clean Repack
# --------------------------------------------------------------------------------------


def unpack_glb(raw: bytes) -> tuple[dict[str, Any], bytes]:
    if len(raw) < 28 or raw[:4] != b"glTF":
        raise ValueError("Invalid GLB header")
    magic, ver, total_len = struct.unpack_from("<4sII", raw, 0)
    if ver != 2:
        raise ValueError(f"Unsupported glTF version {ver}")
    off = 12
    gltf: dict[str, Any] | None = None
    bin_chunk = b""
    while off + 8 <= min(total_len, len(raw)):
        clen, ctype = struct.unpack_from("<II", raw, off)
        off += 8
        chunk = raw[off : off + clen]
        off += clen
        if ctype == 0x4E4F534A:
            gltf = json.loads(chunk.decode("utf-8"))
        elif ctype == 0x004E4942:
            bin_chunk = chunk
    if gltf is None:
        raise ValueError("Missing JSON chunk")
    return gltf, bin_chunk


def pack_glb(gltf: dict[str, Any], bin_data: bytes) -> bytes:
    bin_pad = (-len(bin_data)) % 4
    bin_aligned = bin_data + (b"\x00" * bin_pad)
    if gltf.get("buffers"):
        gltf["buffers"][0]["byteLength"] = len(bin_aligned)
    json_bytes = json.dumps(gltf, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode("utf-8")
    json_pad = (-len(json_bytes)) % 4
    json_aligned = json_bytes + (b" " * json_pad)
    total = 12 + 8 + len(json_aligned) + 8 + len(bin_aligned)
    return (
        struct.pack("<4sII", b"glTF", 2, total)
        + struct.pack("<II", len(json_aligned), 0x4E4F534A)
        + json_aligned
        + struct.pack("<II", len(bin_aligned), 0x004E4942)
        + bin_aligned
    )


_COMP_FMT: dict[int, tuple[str, int]] = {
    5120: ("b", 1),
    5121: ("B", 1),
    5122: ("h", 2),
    5123: ("H", 2),
    5125: ("I", 4),
    5126: ("f", 4),
}
_TYPE_COUNT: dict[str, int] = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def _read_accessor_np(gltf: dict[str, Any], bin_chunk: bytes, acc_idx: int) -> np.ndarray:
    acc = gltf["accessors"][acc_idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    ctype = acc["componentType"]
    dt_code, elem_sz = _COMP_FMT[ctype]
    ncomp = _TYPE_COUNT[acc["type"]]
    count = int(acc["count"])
    base = int(bv.get("byteOffset", 0)) + int(acc.get("byteOffset", 0))
    stride = int(bv.get("byteStride", elem_sz * ncomp))
    dtype = np.dtype("<" + dt_code)
    arr = np.ndarray(
        shape=(count, ncomp) if ncomp > 1 else (count,),
        dtype=dtype,
        buffer=bin_chunk,
        offset=base,
        strides=(stride, elem_sz) if ncomp > 1 else (stride,),
    ).copy()
    if acc.get("normalized"):
        max_val = float((1 << (8 * elem_sz)) - 1) if dt_code.isupper() else float((1 << (8 * elem_sz - 1)) - 1)
        arr = np.clip(arr.astype(np.float32) / max_val, -1.0, 1.0)
    return arr


def _compute_tangents_vec4(
    pos: np.ndarray,
    nrm: np.ndarray,
    uv: np.ndarray,
    indices: np.ndarray | None,
) -> np.ndarray:
    """Compute Lengyel area-weighted orthogonalized `VEC4` tangents with handedness `w = +-1`."""
    pos = pos.astype(np.float64)
    nrm = nrm.astype(np.float64)
    uv = uv.astype(np.float64)
    n_verts = len(pos)
    if indices is None:
        idx = np.arange(n_verts, dtype=np.int64)
    else:
        idx = indices.astype(np.int64).reshape(-1)
    n_tri = len(idx) // 3
    tris = idx[: n_tri * 3].reshape(-1, 3)

    tan1 = np.zeros((n_verts, 3), dtype=np.float64)
    tan2 = np.zeros((n_verts, 3), dtype=np.float64)

    if n_tri > 0:
        i0, i1, i2 = tris[:, 0], tris[:, 1], tris[:, 2]
        e1 = pos[i1] - pos[i0]
        e2 = pos[i2] - pos[i0]
        du1 = uv[i1, 0] - uv[i0, 0]
        dv1 = uv[i1, 1] - uv[i0, 1]
        du2 = uv[i2, 0] - uv[i0, 0]
        dv2 = uv[i2, 1] - uv[i0, 1]
        det = du1 * dv2 - du2 * dv1
        # Use sign(det) area weighting to prevent UV-degenerate spikes
        sgn = np.where(np.abs(det) > 1e-12, np.sign(det), 0.0)[:, None]
        sdir = (e1 * dv2[:, None] - e2 * dv1[:, None]) * sgn
        tdir = (e2 * du1[:, None] - e1 * du2[:, None]) * sgn
        np.add.at(tan1, i0, sdir)
        np.add.at(tan1, i1, sdir)
        np.add.at(tan1, i2, sdir)
        np.add.at(tan2, i0, tdir)
        np.add.at(tan2, i1, tdir)
        np.add.at(tan2, i2, tdir)

    n_len = np.linalg.norm(nrm, axis=1, keepdims=True)
    n_unit = np.where(n_len > 1e-8, nrm / np.maximum(n_len, 1e-8), np.array([[0.0, 1.0, 0.0]]))

    # Gram-Schmidt orthogonalize
    dot_nt = np.sum(n_unit * tan1, axis=1, keepdims=True)
    t_orth = tan1 - n_unit * dot_nt
    t_len = np.linalg.norm(t_orth, axis=1, keepdims=True)

    # Deterministic orthonormal fallback for UV-collapsed vertices
    up = np.where(np.abs(n_unit[:, 1:2]) < 0.95, np.array([[0.0, 1.0, 0.0]]), np.array([[1.0, 0.0, 0.0]]))
    fallback = np.cross(up, n_unit)
    fb_len = np.maximum(np.linalg.norm(fallback, axis=1, keepdims=True), 1e-8)
    fallback /= fb_len

    t_unit = np.where(t_len > 1e-8, t_orth / np.maximum(t_len, 1e-8), fallback)
    w = np.where(np.sum(np.cross(n_unit, t_unit) * tan2, axis=1) < 0.0, -1.0, 1.0)
    out = np.concatenate([t_unit, w[:, None]], axis=1).astype(np.float32)
    return out


def _decode_glb_image(gltf: dict[str, Any], bin_chunk: bytes, tex_idx: int | None) -> Image.Image | None:
    if tex_idx is None:
        return None
    texs = gltf.get("textures", [])
    if not (0 <= tex_idx < len(texs)):
        return None
    src = texs[tex_idx].get("source")
    if src is None:
        return None
    images = gltf.get("images", [])
    if not (0 <= int(src) < len(images)):
        return None
    bv_idx = images[int(src)].get("bufferView")
    if bv_idx is None:
        return None
    bv = gltf["bufferViews"][int(bv_idx)]
    bo = int(bv.get("byteOffset", 0))
    bl = int(bv["byteLength"])
    with Image.open(io.BytesIO(bin_chunk[bo : bo + bl])) as im:
        im.load()
        return im.copy()


def _material_has_uv_primitives(gltf: dict[str, Any], mat_idx: int) -> bool:
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            if prim.get("material") == mat_idx:
                attrs = prim.get("attributes", {})
                if "TEXCOORD_0" in attrs and "NORMAL" in attrs:
                    return True
    return False


def _is_pure_emissive_untextured_bulb(gltf: dict[str, Any], mat_idx: int, mat: dict[str, Any]) -> bool:
    em = mat.get("emissiveFactor")
    has_em = bool(em and any(float(c) > 0.01 for c in em))
    if not has_em:
        return False
    pbr = mat.get("pbrMetallicRoughness", {})
    has_bc_tex = pbr.get("baseColorTexture") is not None
    # Keep untextured glowing lamp bulbs/coals clean; still upgrade textured paper lanterns & foam!
    low = str(mat.get("name", "")).lower()
    if not has_bc_tex and any(k in low for k in ("glow", "coal", "lantern", "wick", "crimsonsilk")):
        return True
    if not _material_has_uv_primitives(gltf, mat_idx):
        return True
    return False


def assert_allowed_target(rel_posix: str) -> None:
    norm = rel_posix.replace("\\", "/").lstrip("./")
    if norm in FORBIDDEN_EXACT or any(norm.startswith(p) for p in FORBIDDEN_PREFIXES):
        raise ValueError(f"Refusing to modify forbidden path: {norm}")


# --------------------------------------------------------------------------------------
# Inspection & Audit Metrics
# --------------------------------------------------------------------------------------


def inspect_glb_channels(glb_path: Path) -> dict[str, Any]:
    raw = glb_path.read_bytes()
    gltf, bin_chunk = unpack_glb(raw)
    exts = list(gltf.get("extensionsUsed", []))
    meshes = gltf.get("meshes", [])
    n_prims = 0
    uv_prims = 0
    tan_prims = 0
    for mesh in meshes:
        for pr in mesh.get("primitives", []):
            attrs = pr.get("attributes", {})
            n_prims += 1
            if "TEXCOORD_0" in attrs and "NORMAL" in attrs:
                uv_prims += 1
                if "TANGENT" in attrs:
                    tan_prims += 1

    mat_reports: list[dict[str, Any]] = []
    for mi, mat in enumerate(gltf.get("materials", [])):
        name = str(mat.get("name") or f"mat_{mi}")
        pbr = mat.get("pbrMetallicRoughness", {})
        bc_im = _decode_glb_image(gltf, bin_chunk, pbr.get("baseColorTexture", {}).get("index"))
        mr_idx = pbr.get("metallicRoughnessTexture", {}).get("index")
        mr_im = _decode_glb_image(gltf, bin_chunk, mr_idx)
        nm_im = _decode_glb_image(gltf, bin_chunk, mat.get("normalTexture", {}).get("index"))
        occ = mat.get("occlusionTexture")
        occ_idx = occ.get("index") if isinstance(occ, dict) else None
        occ_strength = float(occ.get("strength", 1.0)) if isinstance(occ, dict) else 0.0
        spec_ext = mat.get("extensions", {}).get("KHR_materials_specular")
        spec_factor = float(spec_ext.get("specularFactor", 1.0)) if isinstance(spec_ext, dict) else None
        has_clearcoat = "KHR_materials_clearcoat" in mat.get("extensions", {})
        em = mat.get("emissiveFactor")
        is_em_bulb = _is_pure_emissive_untextured_bulb(gltf, mi, mat)

        rec: dict[str, Any] = {
            "index": mi,
            "name": name,
            "emissive_bulb": is_em_bulb,
            "has_uv_prim": _material_has_uv_primitives(gltf, mi),
            "metallic_factor": round(float(pbr.get("metallicFactor", 1.0 if mr_idx is not None else 0.0)), 4),
            "roughness_factor": round(float(pbr.get("roughnessFactor", 1.0)), 4),
            "occ_wired": occ_idx is not None and (mr_idx is None or occ_idx == mr_idx),
            "occ_strength": round(occ_strength, 3),
            "specular_factor": round(spec_factor, 3) if spec_factor is not None else None,
            "has_clearcoat": has_clearcoat,
            "bc_size": list(bc_im.size) if bc_im else None,
            "mr_size": list(mr_im.size) if mr_im else None,
            "nm_size": list(nm_im.size) if nm_im else None,
            "ao_mean": None,
            "ao_std": None,
            "ao_min": None,
            "r_mean": None,
            "r_std": None,
            "m_mean": None,
            "m_max": None,
            "n_rms": None,
            "n_hf_rms": None,
        }
        if mr_im is not None:
            arr = np.asarray(mr_im.convert("RGB"), dtype=np.float32) / 255.0
            rec["ao_mean"] = round(float(arr[..., 0].mean()), 4)
            rec["ao_std"] = round(float(arr[..., 0].std()), 4)
            rec["ao_min"] = round(float(arr[..., 0].min()), 4)
            rec["r_mean"] = round(float(arr[..., 1].mean()), 4)
            rec["r_std"] = round(float(arr[..., 1].std()), 4)
            rec["m_mean"] = round(float(arr[..., 2].mean()), 4)
            rec["m_max"] = int(np.asarray(mr_im.convert("RGB"))[..., 2].max())
        if nm_im is not None:
            arr = np.asarray(nm_im.convert("RGB"), dtype=np.float32) / 255.0
            nx = arr[..., 0] * 2.0 - 1.0
            ny = arr[..., 1] * 2.0 - 1.0
            rec["n_rms"] = round(float(np.sqrt(np.mean(nx * nx + ny * ny))), 4)
            hf_x = nx - _periodic_box_blur(nx, radius=2)
            hf_y = ny - _periodic_box_blur(ny, radius=2)
            rec["n_hf_rms"] = round(float(np.sqrt(np.mean(hf_x * hf_x + hf_y * hf_y))), 4)
        mat_reports.append(rec)

    return {
        "file": glb_path.relative_to(MODELS_ROOT).as_posix() if glb_path.is_relative_to(MODELS_ROOT) else str(glb_path),
        "bytes": len(raw),
        "size_kib": round(len(raw) / 1024.0, 1),
        "prims": n_prims,
        "uv_prims": uv_prims,
        "tan_prims": tan_prims,
        "extensions_used": exts,
        "images": len(gltf.get("images", [])),
        "materials": mat_reports,
    }


def validate_upgraded_report(rel_posix: str, report: dict[str, Any]) -> list[str]:
    """Check all Wave-19 tactile PBR thresholds against an inspected GLB report."""
    errs: list[str] = []
    if report["bytes"] > MAX_GLB_BYTES:
        errs.append(f"size {report['bytes']} > {MAX_GLB_BYTES} (6 MiB)")
    if report["uv_prims"] > 0 and report["tan_prims"] < report["uv_prims"]:
        errs.append(f"tangents {report['tan_prims']}/{report['uv_prims']}")
    if "KHR_materials_clearcoat" in report["extensions_used"]:
        errs.append("stale KHR_materials_clearcoat in extensionsUsed")

    any_dielectric_upgraded = False
    for m in report["materials"]:
        name = m["name"]
        if m["emissive_bulb"] or not m["has_uv_prim"]:
            if m["metallic_factor"] > 0.01:
                errs.append(f"{name}: emissive metallic_factor={m['metallic_factor']}")
            continue
        arch_key = classify_material_archetype(rel_posix, name, {})
        arch = ARCHETYPES[arch_key]
        is_metal = arch.metallic > 0.5
        if not is_metal:
            any_dielectric_upgraded = True

        for ch, sz in (("bc", m["bc_size"]), ("mr", m["mr_size"]), ("nm", m["nm_size"])):
            if sz != [TEX_SIZE, TEX_SIZE]:
                errs.append(f"{name}: {ch}_size={sz} != [{TEX_SIZE}, {TEX_SIZE}]")
        if not m["occ_wired"] or m["occ_strength"] < 0.85:
            errs.append(f"{name}: occ_wired={m['occ_wired']} strength={m['occ_strength']}")
        if m["ao_std"] is None or m["ao_std"] < 0.05:
            errs.append(f"{name}: ao_std={m['ao_std']} < 0.05")
        if m["ao_min"] is None or m["ao_min"] > 0.48:
            errs.append(f"{name}: ao_min={m['ao_min']} > 0.48")
        if m["n_rms"] is None or m["n_rms"] < 0.14:
            errs.append(f"{name}: n_rms={m['n_rms']} < 0.14")
        if m["n_hf_rms"] is None or m["n_hf_rms"] < 0.08:
            errs.append(f"{name}: n_hf_rms={m['n_hf_rms']} < 0.08")
        if m["r_std"] is None or m["r_std"] < 0.045:
            errs.append(f"{name}: r_std={m['r_std']} < 0.045")
        if abs(m["roughness_factor"] - 1.0) > 1e-3:
            errs.append(f"{name}: roughnessFactor={m['roughness_factor']} != 1.0")
        if m["has_clearcoat"]:
            errs.append(f"{name}: bogus KHR_materials_clearcoat present")
        if is_metal:
            if m["metallic_factor"] < 0.8:
                errs.append(f"{name}: metal metallicFactor={m['metallic_factor']} < 0.8")
        else:
            min_r = 0.72 if arch.is_dry_matte else 0.54
            if m["r_mean"] is None or m["r_mean"] < min_r:
                errs.append(f"{name}: r_mean={m['r_mean']} < {min_r}")
            if m["metallic_factor"] > 0.001 or (m["m_max"] or 0) > 0:
                errs.append(f"{name}: dielectric metallic mf={m['metallic_factor']} m_max={m['m_max']}")
            if m["specular_factor"] is None or not (0.24 <= m["specular_factor"] <= 0.50):
                errs.append(f"{name}: specularFactor={m['specular_factor']} out of [0.24, 0.50]")

    if any_dielectric_upgraded and "KHR_materials_specular" not in report["extensions_used"]:
        errs.append("missing KHR_materials_specular in extensionsUsed")
    return errs


# --------------------------------------------------------------------------------------
# Main GLB Upgrade Transform
# --------------------------------------------------------------------------------------


def upgrade_glb_bytes(glb_rel: str, raw: bytes) -> tuple[bytes, dict[str, str]]:
    """Upgrade a single GLB in memory, returning `(new_glb_bytes, mat_archetype_map)`."""
    assert_allowed_target(glb_rel)
    gltf, bin_chunk = unpack_glb(raw)

    old_bvs = gltf.get("bufferViews", [])
    old_images = gltf.get("images", [])
    old_accessors = gltf.get("accessors", [])

    # Preserve EVERY bufferView referenced by accessors (geometry, indices, skins, anims, COLOR_1)
    accessor_bvs: set[int] = set()
    for acc in old_accessors:
        if "bufferView" in acc:
            accessor_bvs.add(int(acc["bufferView"]))
        sp = acc.get("sparse")
        if isinstance(sp, dict):
            if "indices" in sp and "bufferView" in sp["indices"]:
                accessor_bvs.add(int(sp["indices"]["bufferView"]))
            if "values" in sp and "bufferView" in sp["values"]:
                accessor_bvs.add(int(sp["values"]["bufferView"]))

    old_image_bvs: set[int] = {
        int(im["bufferView"]) for im in old_images if isinstance(im, dict) and "bufferView" in im
    }

    # Decode existing images before repacking BIN
    mats = gltf.get("materials", [])
    existing_albedos: list[Image.Image | None] = []
    existing_normals: list[Image.Image | None] = []
    for mat in mats:
        pbr = mat.get("pbrMetallicRoughness", {})
        existing_albedos.append(_decode_glb_image(gltf, bin_chunk, pbr.get("baseColorTexture", {}).get("index")))
        existing_normals.append(_decode_glb_image(gltf, bin_chunk, mat.get("normalTexture", {}).get("index")))

    # Rebuild BIN buffer cleanly: keep all non-image-only bufferViews intact and 4-byte aligned
    new_bin = bytearray()
    new_bvs: list[dict[str, Any]] = []
    bv_remap: dict[int, int] = {}

    for old_idx, bv in enumerate(old_bvs):
        if old_idx in old_image_bvs and old_idx not in accessor_bvs:
            continue  # Drop orphaned old PNG bytes cleanly
        bo = int(bv.get("byteOffset", 0))
        bl = int(bv["byteLength"])
        pad = (-len(new_bin)) % 4
        if pad:
            new_bin.extend(b"\x00" * pad)
        new_bo = len(new_bin)
        new_bin.extend(bin_chunk[bo : bo + bl])
        nbv = dict(bv)
        nbv["buffer"] = 0
        nbv["byteOffset"] = new_bo
        nbv["byteLength"] = bl
        bv_remap[old_idx] = len(new_bvs)
        new_bvs.append(nbv)

    for acc in old_accessors:
        if "bufferView" in acc:
            acc["bufferView"] = bv_remap[int(acc["bufferView"])]
        sp = acc.get("sparse")
        if isinstance(sp, dict):
            if "indices" in sp and "bufferView" in sp["indices"]:
                sp["indices"]["bufferView"] = bv_remap[int(sp["indices"]["bufferView"])]
            if "values" in sp and "bufferView" in sp["values"]:
                sp["values"]["bufferView"] = bv_remap[int(sp["values"]["bufferView"])]

    # Compute missing TANGENT VEC4 on every primitive with POSITION + NORMAL + TEXCOORD_0
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "POSITION" in attrs and "NORMAL" in attrs and "TEXCOORD_0" in attrs and "TANGENT" not in attrs:
                pos = _read_accessor_np({"accessors": old_accessors, "bufferViews": new_bvs}, bytes(new_bin), attrs["POSITION"])
                nrm = _read_accessor_np({"accessors": old_accessors, "bufferViews": new_bvs}, bytes(new_bin), attrs["NORMAL"])
                uv = _read_accessor_np({"accessors": old_accessors, "bufferViews": new_bvs}, bytes(new_bin), attrs["TEXCOORD_0"])
                idx_acc = prim.get("indices")
                indices = (
                    _read_accessor_np({"accessors": old_accessors, "bufferViews": new_bvs}, bytes(new_bin), idx_acc)
                    if idx_acc is not None
                    else None
                )
                tangents = _compute_tangents_vec4(pos, nrm, uv, indices)
                t_bytes = tangents.tobytes()
                pad = (-len(new_bin)) % 4
                if pad:
                    new_bin.extend(b"\x00" * pad)
                t_off = len(new_bin)
                new_bin.extend(t_bytes)
                t_bv_idx = len(new_bvs)
                new_bvs.append(
                    {
                        "buffer": 0,
                        "byteOffset": t_off,
                        "byteLength": len(t_bytes),
                        "target": 34962,
                    }
                )
                t_acc_idx = len(old_accessors)
                old_accessors.append(
                    {
                        "bufferView": t_bv_idx,
                        "componentType": 5126,
                        "count": int(len(tangents)),
                        "type": "VEC4",
                    }
                )
                attrs["TANGENT"] = t_acc_idx

    # Ensure a clean linear+mipmap repeat sampler exists
    samplers = list(gltf.get("samplers", []))
    if not samplers:
        samplers.append(
            {
                "magFilter": 9729,  # LINEAR
                "minFilter": 9987,  # LINEAR_MIPMAP_LINEAR
                "wrapS": 10497,  # REPEAT
                "wrapT": 10497,  # REPEAT
            }
        )
    sampler_idx = 0

    # Rebuild images + textures cleanly with content-hash deduplication
    new_images: list[dict[str, Any]] = []
    new_textures: list[dict[str, Any]] = []
    png_hash_to_tex: dict[str, int] = {}

    def add_png_texture(png_bytes: bytes, tex_name: str) -> int:
        hkey = hashlib.sha256(png_bytes).hexdigest()
        if hkey in png_hash_to_tex:
            return png_hash_to_tex[hkey]
        pad = (-len(new_bin)) % 4
        if pad:
            new_bin.extend(b"\x00" * pad)
        bo = len(new_bin)
        new_bin.extend(png_bytes)
        bv_idx = len(new_bvs)
        new_bvs.append({"buffer": 0, "byteOffset": bo, "byteLength": len(png_bytes)})
        img_idx = len(new_images)
        new_images.append({"bufferView": bv_idx, "mimeType": "image/png", "name": tex_name})
        tex_idx = len(new_textures)
        new_textures.append({"sampler": sampler_idx, "source": img_idx})
        png_hash_to_tex[hkey] = tex_idx
        return tex_idx

    # Share procedural ORM/Normal per archetype inside dense (>7 material) feast/tea packs to stay well <= 6 MiB
    upgradable_count = sum(
        1
        for mi, m in enumerate(mats)
        if _material_has_uv_primitives(gltf, mi) and not _is_pure_emissive_untextured_bulb(gltf, mi, m)
    )
    share_orm_norm_by_arch = upgradable_count >= 8
    shared_arch_maps: dict[str, tuple[int, int]] = {}

    mat_arch_map: dict[str, str] = {}
    any_specular_added = False
    any_clearcoat_kept = False

    for mi, mat in enumerate(mats):
        mname = str(mat.get("name") or f"mat_{mi}")
        pbr = mat.setdefault("pbrMetallicRoughness", {})

        # Preserve pure untextured emissive bulbs / non-UV primitives cleanly
        if _is_pure_emissive_untextured_bulb(gltf, mi, mat) or not _material_has_uv_primitives(gltf, mi):
            mat_arch_map[mname] = "emissive_preserved"
            pbr["metallicFactor"] = 0.0
            if "roughnessFactor" in pbr:
                pbr["roughnessFactor"] = max(0.45, float(pbr["roughnessFactor"]))
            if "extensions" in mat and "KHR_materials_clearcoat" in mat["extensions"]:
                mat["extensions"].pop("KHR_materials_clearcoat", None)
                if not mat["extensions"]:
                    mat.pop("extensions", None)
            continue

        arch_key = classify_material_archetype(glb_rel, mname, mat)
        arch = ARCHETYPES[arch_key]
        mat_arch_map[mname] = arch_key

        seed_tag = f"w19:{glb_rel}:{arch_key}" if share_orm_norm_by_arch else f"w19:{glb_rel}:{mname}:{arch_key}"
        seed = _seed_u64(seed_tag)

        albedo_png, orm_png, normal_png, consumed_bcf = build_pbr_maps(
            arch,
            seed,
            existing_albedo=existing_albedos[mi],
            existing_normal=existing_normals[mi] if not share_orm_norm_by_arch else None,
            base_color_factor=pbr.get("baseColorFactor"),
            size=TEX_SIZE,
        )

        bc_tex_idx = add_png_texture(albedo_png, f"{mname}_albedo")
        if share_orm_norm_by_arch and arch_key in shared_arch_maps:
            orm_tex_idx, nm_tex_idx = shared_arch_maps[arch_key]
        else:
            orm_tex_idx = add_png_texture(orm_png, f"{mname}_orm")
            nm_tex_idx = add_png_texture(normal_png, f"{mname}_normal")
            if share_orm_norm_by_arch:
                shared_arch_maps[arch_key] = (orm_tex_idx, nm_tex_idx)

        pbr["baseColorTexture"] = {"index": bc_tex_idx}
        if consumed_bcf:
            old_bcf = pbr.get("baseColorFactor")
            alpha = float(old_bcf[3]) if (isinstance(old_bcf, list) and len(old_bcf) >= 4) else 1.0
            if abs(alpha - 1.0) > 1e-4:
                pbr["baseColorFactor"] = [1.0, 1.0, 1.0, alpha]
            else:
                pbr.pop("baseColorFactor", None)

        pbr["metallicRoughnessTexture"] = {"index": orm_tex_idx}
        pbr["roughnessFactor"] = 1.0
        pbr["metallicFactor"] = 1.0 if arch.metallic > 0.5 else 0.0

        mat["normalTexture"] = {"index": nm_tex_idx, "scale": 1.0}
        mat["occlusionTexture"] = {"index": orm_tex_idx, "strength": arch.occlusion_strength}

        # Strip bogus KHR_materials_clearcoat and apply calibrated KHR_materials_specular on dielectrics
        exts = dict(mat.get("extensions", {}))
        exts.pop("KHR_materials_clearcoat", None)
        if arch.specular_factor is not None:
            exts["KHR_materials_specular"] = {"specularFactor": arch.specular_factor}
            any_specular_added = True
        else:
            exts.pop("KHR_materials_specular", None)
        if exts:
            mat["extensions"] = exts
        else:
            mat.pop("extensions", None)

    # Update glTF top-level arrays & extensionsUsed cleanly
    gltf["bufferViews"] = new_bvs
    gltf["accessors"] = old_accessors
    gltf["samplers"] = samplers
    if new_images:
        gltf["images"] = new_images
        gltf["textures"] = new_textures
    else:
        gltf.pop("images", None)
        gltf.pop("textures", None)

    # Preserve non-clearcoat extensions (e.g., KHR_materials_emissive_strength) and declare KHR_materials_specular
    ext_used = [e for e in gltf.get("extensionsUsed", []) if e != "KHR_materials_clearcoat" or any_clearcoat_kept]
    if any_specular_added and "KHR_materials_specular" not in ext_used:
        ext_used.append("KHR_materials_specular")
    if ext_used:
        gltf["extensionsUsed"] = ext_used
    else:
        gltf.pop("extensionsUsed", None)

    if "extensionsRequired" in gltf:
        req = [e for e in gltf["extensionsRequired"] if e != "KHR_materials_clearcoat"]
        if req:
            gltf["extensionsRequired"] = req
        else:
            gltf.pop("extensionsRequired", None)

    return pack_glb(gltf, bytes(new_bin)), mat_arch_map


def _atomic_write(path: Path, payload: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, prefix=path.name + ".", delete=False) as tf:
        tmp = Path(tf.name)
        tf.write(payload)
        tf.flush()
        os.fsync(tf.fileno())
    tmp.replace(path)


# --------------------------------------------------------------------------------------
# Non-Character Manifest Sync (Zero Drift with test_asset_pipeline_hygiene.py)
# --------------------------------------------------------------------------------------


def sync_non_character_manifests(upgraded_paths: set[Path]) -> list[str]:
    """Update size/image/tangent/sha256 fields in non-character model manifests for upgraded GLBs."""
    updated_manifests: list[str] = []
    upgraded_resolved = {p.resolve() for p in upgraded_paths}
    manifests = sorted(
        set(list(MODELS_ROOT.rglob("manifest*.json")) + list(MODELS_ROOT.rglob("*_manifest*.json")))
    )

    for mpath in manifests:
        rel_m = mpath.relative_to(MODELS_ROOT).as_posix()
        if rel_m.startswith("m38_chars/") or rel_m.startswith("rbd_vat/"):
            continue
        raw_text = mpath.read_text(encoding="utf-8")
        doc = json.loads(raw_text)
        raw_assets = doc if isinstance(doc, list) else doc.get("assets", [])
        pairs = (
            list(raw_assets.items())
            if isinstance(raw_assets, dict)
            else [(str(i), v) for i, v in enumerate(raw_assets)]
        )

        pack_dir: Path | None = None
        if isinstance(doc, dict):
            for pk in ("pack", "pack_name"):
                if pk in doc and (MODELS_ROOT / str(doc[pk])).is_dir():
                    pack_dir = MODELS_ROOT / str(doc[pk])
                    break
        if pack_dir is None:
            stem = mpath.name.replace("_manifest.json", "")
            for cand_dir in sorted(MODELS_ROOT.iterdir()):
                if cand_dir.is_dir() and (
                    cand_dir.name == stem or cand_dir.name.startswith(stem.split("_")[0] + "_")
                ):
                    pack_dir = cand_dir
                    break

        changed = False
        for key_label, item in pairs:
            if not isinstance(item, dict):
                continue
            raw_p: str | None = None
            for k in ("file", "glb", "path", "rel_path", "output", "filename", "glb_path"):
                v = item.get(k)
                if isinstance(v, str) and v.endswith(".glb"):
                    raw_p = v
                    break
            if not raw_p and isinstance(item.get("stem"), str):
                raw_p = item["stem"] + ".glb"
            if not raw_p and isinstance(key_label, str) and not key_label.isdigit():
                raw_p = key_label if key_label.endswith(".glb") else f"{key_label}.glb"
            if not raw_p:
                continue

            resolved: Path | None = None
            for base in (REPO_ROOT, mpath.parent, pack_dir, MODELS_ROOT, REPO_ROOT / "rust" / "assets"):
                if base is None:
                    continue
                cand = base / raw_p
                if cand.is_file():
                    resolved = cand.resolve()
                    break
            if resolved is None or resolved not in upgraded_resolved:
                continue

            sz = resolved.stat().st_size
            info = wave5.inspect_glb(resolved)
            sha16 = hashlib.sha256(resolved.read_bytes()).hexdigest()[:16]

            for k, v in list(item.items()):
                kl = k.lower()
                if kl in ("bytes", "file_bytes", "size_bytes", "glb_bytes", "file_size", "size") and isinstance(v, (int, float)) and not isinstance(v, bool):
                    if int(v) != sz:
                        item[k] = sz
                        changed = True
                elif kl in ("size_kb", "kb", "glb_kb", "file_kb", "size_kib", "kib") and isinstance(v, (int, float)) and not isinstance(v, bool):
                    new_kb = round(sz / 1024.0, 1)
                    if abs(float(v) - new_kb) > 0.05:
                        item[k] = new_kb
                        changed = True
                elif kl in ("packed_images", "images", "image_count") and isinstance(v, int) and not isinstance(v, bool):
                    if v != info["images"]:
                        item[k] = info["images"]
                        changed = True
                elif kl in ("has_tangents", "tangents") and isinstance(v, bool):
                    if v != info["has_tangents"]:
                        item[k] = info["has_tangents"]
                        changed = True
                elif kl == "sha256_16" and isinstance(v, str):
                    if v != sha16:
                        item[k] = sha16
                        changed = True

        if changed:
            trailing_nl = "\n" if raw_text.endswith("\n") else ""
            mpath.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + trailing_nl, encoding="utf-8")
            updated_manifests.append(rel_m)

    return updated_manifests


# --------------------------------------------------------------------------------------
# CLI Entrypoint
# --------------------------------------------------------------------------------------


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--targets",
        nargs="*",
        default=None,
        help="Relative paths under rust/assets/models/ to process (defaults to curated Wave-19 pack).",
    )
    parser.add_argument("--write", action="store_true", help="Upgrade target GLBs in place and refresh song_light twins.")
    parser.add_argument("--sync-manifests", action="store_true", help="Sync non-character manifest metrics after --write.")
    parser.add_argument("--check", action="store_true", help="Validate all target GLBs & song_light twins against Wave-19 gates.")
    parser.add_argument("--report-json", type=Path, default=None, help="Optional JSON path to dump before/after stats.")
    args = parser.parse_args(argv)

    if not args.write and not args.check:
        args.check = True

    targets = [t.replace("\\", "/") for t in (args.targets if args.targets else DEFAULT_TARGETS)]
    for rel in targets:
        assert_allowed_target(rel)

    t0 = time.perf_counter()
    before_reports: dict[str, dict[str, Any]] = {}
    after_reports: dict[str, dict[str, Any]] = {}
    archetype_assignments: dict[str, dict[str, str]] = {}
    upgraded_paths: set[Path] = set()
    refreshed_song_light: list[str] = []

    if args.write:
        for rel in targets:
            glb_path = MODELS_ROOT / rel
            if not glb_path.is_file():
                print(f"[ERROR] Missing target GLB: {rel}", file=sys.stderr)
                return 2
            before_reports[rel] = inspect_glb_channels(glb_path)
            new_bytes, arch_map = upgrade_glb_bytes(rel, glb_path.read_bytes())
            _atomic_write(glb_path, new_bytes)
            upgraded_paths.add(glb_path)
            archetype_assignments[rel] = arch_map
            after_reports[rel] = inspect_glb_channels(glb_path)

            # Auto-refresh derived song_light/<stem>.glb when source is in fit_song_light.NAMES
            if "/" not in rel and glb_path.stem in song_light.NAMES:
                sl_path = MODELS_ROOT / "song_light" / glb_path.name
                sl_bytes = song_light.recover(new_bytes)
                _atomic_write(sl_path, sl_bytes)
                refreshed_song_light.append(f"song_light/{glb_path.name}")

        if args.sync_manifests:
            synced = sync_non_character_manifests(upgraded_paths)
            print(f"[sync-manifests] Updated {len(synced)} manifests: {synced}")

    # Validate all targets + derived song_light twins
    failures: list[str] = []
    for rel in targets:
        glb_path = MODELS_ROOT / rel
        rep = after_reports.get(rel) or inspect_glb_channels(glb_path)
        after_reports[rel] = rep
        errs = validate_upgraded_report(rel, rep)
        for e in errs:
            failures.append(f"{rel}: {e}")

        if "/" not in rel and glb_path.stem in song_light.NAMES:
            sl_path = MODELS_ROOT / "song_light" / glb_path.name
            expected_sl = song_light.recover(glb_path.read_bytes())
            if not sl_path.is_file() or sl_path.read_bytes() != expected_sl:
                failures.append(f"song_light/{glb_path.name}: out of sync with fit_song_light.recover()")

    elapsed_s = time.perf_counter() - t0
    if args.report_json is not None:
        args.report_json.parent.mkdir(parents=True, exist_ok=True)
        args.report_json.write_text(
            json.dumps(
                {
                    "elapsed_s": round(elapsed_s, 2),
                    "target_count": len(targets),
                    "song_light_refreshed": refreshed_song_light,
                    "archetypes": archetype_assignments,
                    "before": before_reports,
                    "after": after_reports,
                    "failures": failures,
                },
                indent=2,
            ),
            encoding="utf-8",
        )

    total_mats = sum(len(r["materials"]) for r in after_reports.values())
    max_kib = max((r["size_kib"] for r in after_reports.values()), default=0.0)
    status = "PASS" if not failures else "FAIL"
    print(
        f"[upgrade_glb_pbr_tactile] {status} | {len(targets)} source GLBs + {len(refreshed_song_light)} song_light twins "
        f"| {total_mats} materials | max_size={max_kib:.1f} KiB (budget <= 6144 KiB) | {elapsed_s:.2f}s"
    )
    if failures:
        for f in failures[:40]:
            print(f"  [FAIL] {f}", file=sys.stderr)
        if len(failures) > 40:
            print(f"  ... and {len(failures) - 40} more failures", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
