"""Song world material settings. Each family is a separate input to incremental cooking."""
from typing import Any


# 20 canonical Northern Song world KTX2 material families targeting every #1120/#1122 rubber defect
M63_FLAGSHIP_STEMS: tuple[str, ...] = (
    "song-cinema-flagstone",
    "song-cinema-courtyard",
    "song-cinema-ashlar-wall",
    "song-cinema-cliff-granite",
    "song-cinema-glazed-tile",
    "song-cinema-harbor-timber",
)

RUBBER_WORLD_RECIPES: dict[str, dict[str, Any]] = {
    # 6 M63 Cinematic Flagships (tracked manifest in m63_cinematic_pbr_manifest.json)
    "song-cinema-glazed-tile": {
        "archetype": "clay_roof_tile",
        "title": "Northern Song Matte Barrel Clay Roof Tiles",
        "variant": "song_barrel_slate",
        "seed": 6341,
    },
    "song-cinema-ashlar-wall": {
        "archetype": "lime_plaster",
        "title": "Weathered Song Lime-Plaster & Qing-zhuan Brick Wall",
        "variant": "spalled_plaster_brick",
        "seed": 6321,
    },
    "song-cinema-flagstone": {
        "archetype": "bluestone_cobble",
        "title": "Song Chiseled Qing-shiban Flagstone",
        "variant": "qing_flagstone",
        "seed": 6301,
    },
    "song-cinema-harbor-timber": {
        "archetype": "weathered_timber",
        "title": "Salt-Weathered Fujian Camphorwood Pier Planks",
        "variant": "harbor_camphor",
        "seed": 6351,
    },
    "song-cinema-courtyard": {
        "archetype": "bluestone_cobble",
        "title": "Song Dressed Granite Courtyard Pavers",
        "variant": "dressed_granite",
        "seed": 6311,
    },
    "song-cinema-cliff-granite": {
        "archetype": "bluestone_cobble",
        "title": "Fractured Alpine Granite & Gneiss Cliff",
        "variant": "cliff_granite",
        "seed": 6331,
    },
    # 14 Qinghe 256^2 -> 512^2 matte street/roof/brick/plaster/timber/dirt families
    "roof_tiles": {
        "archetype": "clay_roof_tile",
        "title": "Qinghe Matte Kiln-Fired Clay Roof Tiles",
        "variant": "qinghe_pan_barrel",
        "seed": 7101,
    },
    "roof_slates_02": {
        "archetype": "clay_roof_tile",
        "title": "Qinghe Weathered Grey-Blue Roof Slates",
        "variant": "split_slate",
        "seed": 7102,
    },
    "song_kawara_tile": {
        "archetype": "clay_roof_tile",
        "title": "Song Dynasty Ribbed Charcoal Kawara Roof Tile",
        "variant": "kawara_charcoal",
        "seed": 7103,
    },
    "red_brick_03": {
        "archetype": "kiln_brick",
        "title": "Dry Kiln Clay Alley Brick with Sandy Lime Mortar",
        "variant": "alley_red_brick",
        "seed": 7201,
    },
    "corner-clay-setts": {
        "archetype": "bluestone_cobble",
        "title": "Qinghe Market Cobblestone & Clay Setts",
        "variant": "market_setts",
        "seed": 7301,
    },
    "auditorium-plaster": {
        "archetype": "lime_plaster",
        "title": "Hand-Troweled Song Warm Lime Plaster Wall",
        "variant": "troweled_warm_plaster",
        "seed": 7401,
    },
    "song_weathered_plaster": {
        "archetype": "lime_plaster",
        "title": "Weathered Song Whitewash over Exposed Brick Grit",
        "variant": "weathered_whitewash",
        "seed": 7402,
    },
    "curb-gutter-dirt-01": {
        "archetype": "packed_earth",
        "title": "Compacted Qinghe Road Earth with Fine Grit",
        "variant": "packed_road_dirt",
        "seed": 7501,
    },
    "curb-gutter-dirt-02": {
        "archetype": "packed_earth",
        "title": "Dusty Curb Gravel & Dry Sand Gutter",
        "variant": "curb_gravel_dirt",
        "seed": 7502,
    },
    "field-loam": {
        "archetype": "packed_earth",
        "title": "Warm Tilled Jiangnan Agricultural Field Loam",
        "variant": "tilled_field_loam",
        "seed": 7503,
    },
    "natural-dry-loam": {
        "archetype": "packed_earth",
        "title": "Dry Sun-Baked Country Path Loam",
        "variant": "dry_path_loam",
        "seed": 7504,
    },
    "door-timber": {
        "archetype": "weathered_timber",
        "title": "Seasoned Elm & Cedar Joinery Door Timber",
        "variant": "door_elm_timber",
        "seed": 7601,
    },
    "wood_floor": {
        "archetype": "weathered_timber",
        "title": "Matte Hand-Planed Interior Tavern Floorboards",
        "variant": "tavern_floorboards",
        "seed": 7602,
    },
    "song_lacquer_timber": {
        "archetype": "vermilion_lacquer",
        "title": "Aged Hand-Brushed Song Vermilion Lacquer Timber",
        "variant": "aged_vermilion_lacquer",
        "seed": 7701,
    },
}
