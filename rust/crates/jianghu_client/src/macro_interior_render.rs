//! M102 Live 3D Cutaway Interior Renderer for ALL 18 Outer Macro Cities (`R14–R31`).
//!
//! Consumes `jianghu_world::build_macro_city_interior(region)` inside `macro_streaming.rs`
//! whenever an outer continent macro region enters GPU residency (`<= 3/3` LRU budget),
//! spawning walkable Northern Song *Yingzao Fashi* cutaway rooms, segmented timber-plaster
//! walls with exact doorway cutouts, lacquered doorway lintels/jambs, closed-soffit 4-rafter
//! north cutaway eaves, grounded sculpted props, and warm interior lantern pools under a single
//! `RegionEntityScope(region)` root so LRU eviction cleanly despawns 100% of entities.

use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};
use jianghu_world::{
    CourtyardPlanterBed, CutawayDoorway, CutawayRoomRole, CutawayRoomSpec, DoorwayWallAxis,
    FLAGSHIP_PLINTH_MM, FloorStyle, InteriorPropPlacement, MacroAnnexKind, MacroAnnexProp,
    MacroCityInterior, MacroCivicAnnex, PropKind, WALL_THICKNESS_MM, WorldRegionId,
    build_macro_city_interior, build_macro_civic_annexes_for_region,
};

use crate::{
    actors::{m, sim_yaw_quat},
    foliage_arch::{spawn_curved_song_roof, tiled_box_mesh},
    textures::ProceduralTextures,
    world_render::{
        CivicFixtureAssets, OverworldGroundSlab, RegionEntityScope, is_civic_fixture_prop,
        spawn_civic_fixture_prop,
        world_street_props::{
            StreetPropAssets, spawn_cargo_cask, spawn_oil_press_vat, spawn_water_cistern,
        },
    },
};

/// Top-level marker on a streamed outer-region cutaway flagship interior root (`R14–R31`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroCityInteriorRoot {
    pub region: WorldRegionId,
    pub room_count: usize,
    pub doorway_count: usize,
    pub prop_count: usize,
    pub lamp_count: usize,
}

/// Marker on each spawned cutaway room floor slab.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroCutawayRoomVis {
    pub region: WorldRegionId,
    pub room_id: u8,
    pub role: CutawayRoomRole,
}

/// Marker on each spawned cutaway wall segment (carries world-space AABB for live Horizon Chase
/// camera-to-hero sightline cutaway in `sync_macro_interior_cutaway`).
#[derive(Component, Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct MacroCutawayWallVis {
    pub region: WorldRegionId,
    pub room_id: u8,
    pub center: Vec3,
    pub half_extents: Vec3,
}

/// Marker on each spawned doorway frame assembly (`门框 / 门楣 / 门槛`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroCutawayDoorwayVis {
    pub region: WorldRegionId,
    pub doorway_id: u8,
}

/// Marker on each grounded interior prop spawned inside a cutaway room.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroCutawayPropVis {
    pub region: WorldRegionId,
    pub prop_id: u16,
    pub kind: PropKind,
}

/// Marker on each warm interior lantern/brazier light fixture.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroCutawayLampVis {
    pub region: WorldRegionId,
    pub room_id: u8,
}

/// Marker on each outer macro-city cutaway room's enclosed `ArchVizCeiling` soffit (`ODY-V13`).
#[derive(Component, Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct MacroCutawayCeilingVis {
    pub region: WorldRegionId,
    pub room_id: u8,
    pub center: Vec3,
    pub half_extents: Vec3,
}

/// Marker on Wave-11 architectural interior dressing (woven brocade rugs, *shanshui* wall scrolls,
/// corner tea-tables, celadon planters, folding screens) spawned cleanly inside M102 rooms without
/// disturbing `MacroCutawayPropVis` / `spec.props.len()` parity.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct MacroCutawayDecorVis {
    pub region: WorldRegionId,
    pub room_id: u8,
}

/// Marker on Wave-12 (`M120`) dressed-granite courtyard stone planters (`CourtyardPlanterBed`)
/// spawned across all 18 outer macro cities without disturbing `MacroCutawayPropVis` parity.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct MacroCutawayPlanterVis {
    pub region: WorldRegionId,
    pub planter_id: u8,
}

/// Marker on Wave-13 (`M121`) dressed-granite tree-well planters automatically seating bare-plaza
/// outer-city Botaniq trees, bamboo groves & shrubs (`tour_17.png`, `tour_13.png`) in recessed dark
/// loam soil without disturbing `MacroCutawayPropVis` or `MacroCutawayPlanterVis` parity.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct MacroTreeWellPlanterVis {
    pub region: WorldRegionId,
    pub well_idx: u16,
}

/// Dressed granite curb wall height (`0.42 m`), wall thickness (`0.16 m`), coping lip (`+0.04 m`),
/// recessed dark loam soil elevation (`+0.30 m`), and minimum flora inset (`0.28 m`) for W12 planters.
pub const PLANTER_CURB_HEIGHT_M: f32 = 0.42;
pub const PLANTER_CURB_THICKNESS_M: f32 = 0.16;
pub const PLANTER_COPING_LIP_HEIGHT_M: f32 = 0.04;
pub const PLANTER_SOIL_ELEVATION_M: f32 = 0.30;
pub const PLANTER_MIN_FLORA_INSET_M: f32 = 0.28;

/// Wave-13 (`M121`) flush-joint dressed-granite tree-well curb dimensions (`0.38 m` curb, `0.14 m`
/// wall thickness, `+0.035 m` coping lip with `0.000 m` 4-corner overlap, `+0.26 m` dark loam soil).
pub const TREE_WELL_CURB_HEIGHT_M: f32 = 0.38;
pub const TREE_WELL_CURB_THICKNESS_M: f32 = 0.14;
pub const TREE_WELL_COPING_HEIGHT_M: f32 = 0.035;
pub const TREE_WELL_COPING_OVERHANG_M: f32 = 0.04;
pub const TREE_WELL_SOIL_ELEVATION_M: f32 = 0.26;

/// Wave-13 (`M121`, `tour_13.png` D3): Vertical clearance separating the north cutaway timber
/// cornice beam top (`+Y`) by `+24 mm` (`>= 22 mm`) above the white plaster wall top (`+Y`) to
/// eliminate coplanar Z-fighting, while seating the curved Song roof bracket frieze bottom (`-Y`,
/// `base_y - 0.16` in `foliage_arch::spawn_curved_song_roof`) FLUSH onto the cornice top
/// (`max_roof_y + 0.024` -> `0 mm` floating air gap; opposite normals never Z-fight!).
pub const NORTH_CORNICE_CAP_OFFSET_M: f32 = 0.024;
pub const NORTH_ROOF_BASE_OFFSET_M: f32 = 0.16 + NORTH_CORNICE_CAP_OFFSET_M;

/// Returns `true` when `room_id` inside `spec` already owns a sculpted `PropKind::HangingLantern`
/// (`ODY-V1` guard preventing yellow fallback spheres from clipping sculpted hanging lanterns).
#[inline]
pub(crate) fn macro_room_has_hanging_lantern(spec: &MacroCityInterior, room_id: u8) -> bool {
    spec.props
        .iter()
        .any(|p| p.room_id == room_id && p.kind == PropKind::HangingLantern)
}

/// Marker on each streamed Wave-7 exterior civic annex pavilion (`净房井台`, `官仓货栈`, `茶歇戏坪`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct MacroCivicAnnexVis {
    pub region: WorldRegionId,
    pub kind: MacroAnnexKind,
}

/// Marker on each civic fixture prop spawned inside a `MacroCivicAnnex`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct MacroCivicAnnexPropVis {
    pub region: WorldRegionId,
    pub kind: PropKind,
}

/// Deterministic summary returned when spawning a macro city's 3 exterior `MacroCivicAnnex`es.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroCivicAnnexSpawnSummary {
    pub region: WorldRegionId,
    pub annexes_spawned: usize,
    pub props_spawned: usize,
    pub root_entities: Vec<Entity>,
}

/// Deterministic summary returned when spawning a macro-city 3D cutaway interior.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroInteriorSpawnSummary {
    pub region: WorldRegionId,
    pub root_entity: Entity,
    pub rooms_spawned: usize,
    pub walls_spawned: usize,
    pub doorways_spawned: usize,
    pub props_spawned: usize,
    pub lamps_spawned: usize,
}

/// Shared PBR material bundle for a streamed macro-city cutaway interior.
pub struct MacroInteriorMaterials {
    pub plinth_stone: Handle<StandardMaterial>,
    pub floor_wood: Handle<StandardMaterial>,
    pub floor_parquet: Handle<StandardMaterial>,
    pub floor_celadon: Handle<StandardMaterial>,
    pub floor_stone: Handle<StandardMaterial>,
    pub wall_plaster: Handle<StandardMaterial>,
    pub wall_wainscot: Handle<StandardMaterial>,
    pub timber_column: Handle<StandardMaterial>,
    pub door_frame: Handle<StandardMaterial>,
    pub roof_tile: Handle<StandardMaterial>,
    pub roof_ridge: Handle<StandardMaterial>,
    pub roof_finial: Handle<StandardMaterial>,
    pub lamp_glow: Handle<StandardMaterial>,
    pub screen_panel: Handle<StandardMaterial>,
    pub prop_wood: Handle<StandardMaterial>,
    pub prop_bronze: Handle<StandardMaterial>,
    pub prop_ceramic: Handle<StandardMaterial>,
    pub prop_stone: Handle<StandardMaterial>,
    pub decor_rug: Handle<StandardMaterial>,
    pub decor_foliage: Handle<StandardMaterial>,
    pub planter_soil: Handle<StandardMaterial>,
}

impl MacroInteriorMaterials {
    /// Builds full KTX2/fallback PBR materials from live `ProceduralTextures` via `SongMaterialFactory`
    /// (clean warm limewash plaster with zero exterior green mold bands + authentic *shanshui* silk).
    pub fn from_textures(
        tex: &ProceduralTextures,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let factory = crate::textures::SongMaterialFactory::from_textures(tex, materials);
        Self {
            plinth_stone: tex.cinema_flagstone.to_material(
                materials,
                Color::srgb(0.60, 0.62, 0.60),
                0.82,
                0.04,
            ),
            floor_wood: tex.oak_plank.to_material(
                materials,
                Color::srgb(0.68, 0.52, 0.36),
                0.68,
                0.02,
            ),
            floor_parquet: tex.inlaid_parquet.to_material(
                materials,
                Color::srgb(0.72, 0.56, 0.38),
                0.56,
                0.04,
            ),
            // Wave-11 (`P4.1`): Calm refined celadon-slate stone tile so Wuchang `品茗诗堂`
            // (`odyssey_17`) reads as warm Song stone architecture rather than a neon teal box!
            floor_celadon: tex.celadon_glaze.to_material(
                materials,
                Color::srgb(0.58, 0.64, 0.61),
                0.54,
                0.04,
            ),
            floor_stone: tex.quarry_tile.to_material(
                materials,
                Color::srgb(0.62, 0.60, 0.56),
                0.76,
                0.04,
            ),
            wall_plaster: factory.warm_interior_plaster.clone(),
            wall_wainscot: factory.dark_wainscoting.clone(),
            timber_column: factory.lacquer_wood.clone(),
            door_frame: tex.door_timber.to_material(
                materials,
                Color::srgb(0.36, 0.16, 0.11),
                0.50,
                0.06,
            ),
            roof_tile: tex.kawara_tile.to_material(
                materials,
                Color::srgb(0.34, 0.38, 0.42),
                0.66,
                0.08,
            ),
            roof_ridge: tex.roof_slate.to_material(
                materials,
                Color::srgb(0.28, 0.31, 0.35),
                0.60,
                0.10,
            ),
            roof_finial: factory.aged_bronze_iron.clone(),
            lamp_glow: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.84, 0.58),
                base_color_texture: Some(tex.lantern_paper.clone()),
                emissive: LinearRgba::new(1.85, 1.32, 0.58, 1.0),
                perceptual_roughness: 0.78,
                ..default()
            }),
            screen_panel: factory.shanshui_ink_silk.clone(),
            prop_wood: factory.timber.clone(),
            prop_bronze: factory.aged_bronze_iron.clone(),
            prop_ceramic: factory.celadon_ceramic.clone(),
            prop_stone: factory.granite_stone.clone(),
            decor_rug: factory.silk_brocade.clone(),
            decor_foliage: tex.oak_spray.to_material(
                materials,
                Color::srgb(0.34, 0.52, 0.30),
                0.78,
                0.0,
            ),
            planter_soil: tex.garden_mulch.to_material(
                materials,
                Color::srgb(0.24, 0.19, 0.14),
                0.94,
                0.0,
            ),
        }
    }

    /// Lightweight pure-CPU material bundle for headless ECS unit tests without asset loading.
    #[cfg(test)]
    pub fn headless_default(materials: &mut Assets<StandardMaterial>) -> Self {
        let lamp_glow = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.82, 0.50),
            emissive: LinearRgba::new(2.2, 1.35, 0.48, 1.0),
            ..default()
        });
        let mut solid = |r: f32, g: f32, b: f32, rough: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                ..default()
            })
        };
        Self {
            plinth_stone: solid(0.60, 0.62, 0.60, 0.82),
            floor_wood: solid(0.68, 0.52, 0.36, 0.68),
            floor_parquet: solid(0.72, 0.56, 0.38, 0.56),
            floor_celadon: solid(0.62, 0.72, 0.68, 0.48),
            floor_stone: solid(0.62, 0.60, 0.56, 0.76),
            wall_plaster: solid(0.84, 0.80, 0.72, 0.88),
            wall_wainscot: solid(0.38, 0.25, 0.17, 0.64),
            timber_column: solid(0.46, 0.17, 0.12, 0.52),
            door_frame: solid(0.36, 0.16, 0.11, 0.50),
            roof_tile: solid(0.34, 0.38, 0.42, 0.66),
            roof_ridge: solid(0.28, 0.31, 0.35, 0.60),
            roof_finial: solid(0.76, 0.58, 0.28, 0.36),
            lamp_glow,
            screen_panel: solid(0.88, 0.84, 0.74, 0.82),
            prop_wood: solid(0.46, 0.30, 0.19, 0.58),
            prop_bronze: solid(0.58, 0.48, 0.30, 0.38),
            prop_ceramic: solid(0.64, 0.74, 0.70, 0.34),
            prop_stone: solid(0.64, 0.63, 0.60, 0.80),
            decor_rug: solid(0.58, 0.48, 0.38, 0.72),
            decor_foliage: solid(0.32, 0.50, 0.28, 0.80),
            planter_soil: solid(0.24, 0.19, 0.14, 0.94),
        }
    }

    fn floor_for(&self, style: FloorStyle) -> Handle<StandardMaterial> {
        match style {
            FloorStyle::WarmPinePlank | FloorStyle::OakParlorPlank | FloorStyle::BridgeTimber => {
                self.floor_wood.clone()
            }
            FloorStyle::ImperialParquet => self.floor_parquet.clone(),
            FloorStyle::CeladonParlorTile | FloorStyle::JadeMarbleDais => {
                self.floor_celadon.clone()
            }
            _ => self.floor_stone.clone(),
        }
    }
}

/// Computes non-overlapping wall segments along `[span_min_mm, span_max_mm]` after subtracting
/// every doorway opening `[cut_min_mm, cut_max_mm]`. Returns `(seg_min_mm, seg_max_mm)` slices.
pub(crate) fn segment_wall_around_openings(
    span_min_mm: i32,
    span_max_mm: i32,
    openings: &[(i32, i32)],
) -> Vec<(i32, i32)> {
    let mut cuts: Vec<(i32, i32)> = openings
        .iter()
        .filter_map(|&(a, b)| {
            let lo = a.max(span_min_mm);
            let hi = b.min(span_max_mm);
            (hi > lo).then_some((lo, hi))
        })
        .collect();
    cuts.sort_unstable_by_key(|&(lo, _)| lo);
    let mut merged: Vec<(i32, i32)> = Vec::with_capacity(cuts.len());
    for (lo, hi) in cuts {
        if let Some(last) = merged.last_mut()
            && lo <= last.1
        {
            last.1 = last.1.max(hi);
            continue;
        }
        merged.push((lo, hi));
    }
    let mut segs = Vec::with_capacity(merged.len() + 1);
    let mut cursor = span_min_mm;
    for (lo, hi) in merged {
        if lo - cursor >= 180 {
            segs.push((cursor, lo));
        }
        cursor = cursor.max(hi);
    }
    if span_max_mm - cursor >= 180 {
        segs.push((cursor, span_max_mm));
    }
    segs
}

/// Returns how many warm ceiling lanterns a room needs (`>= 2` per room, and `>= 2` per `100 m²`).
pub(crate) fn room_lamp_positions(room: &CutawayRoomSpec) -> Vec<Vec3> {
    let min_x = m(room.min_x_mm);
    let max_x = m(room.max_x_mm);
    let min_z = m(room.min_z_mm);
    let max_z = m(room.max_z_mm);
    let span_x = (max_x - min_x).max(1.0);
    let span_z = (max_z - min_z).max(1.0);
    let lamp_y = m(room.floor_y_mm + room.ceiling_mm) - 0.34;
    let cx = (min_x + max_x) * 0.5;
    let cz = (min_z + max_z) * 0.5;
    let area_m2 = span_x * span_z;

    if span_x >= 9.0 || area_m2 >= 75.0 {
        vec![
            Vec3::new(cx - span_x * 0.28, lamp_y, cz - span_z * 0.14),
            Vec3::new(cx, lamp_y, cz + span_z * 0.08),
            Vec3::new(cx + span_x * 0.28, lamp_y, cz - span_z * 0.14),
        ]
    } else if span_x >= span_z {
        vec![
            Vec3::new(cx - span_x * 0.24, lamp_y, cz),
            Vec3::new(cx + span_x * 0.24, lamp_y, cz),
        ]
    } else {
        vec![
            Vec3::new(cx, lamp_y, cz - span_z * 0.22),
            Vec3::new(cx, lamp_y, cz + span_z * 0.22),
        ]
    }
}

/// Returns a sculpted GLB handle from `ProceduralTextures` matching `PropKind` when available.
fn prop_glb_for(tex: &ProceduralTextures, kind: PropKind) -> Option<(Handle<WorldAsset>, f32)> {
    let pair = match kind {
        PropKind::TeaTable => (tex.glb_tea_table.clone(), 1.0),
        PropKind::BanquetTable => (tex.glb_banquet_table.clone(), 0.96),
        PropKind::ScrollBookshelf => (tex.glb_scroll_bookshelf.clone(), 1.0),
        PropKind::GuqinStand => (tex.glb_guqin_stand.clone(), 1.0),
        PropKind::BronzeBrazier => (tex.glb_m87_palace_floor_brazier.clone(), 0.94),
        PropKind::IncenseCenser => (tex.glb_m87_bronze_incense_censer.clone(), 1.0),
        PropKind::ApothecaryCabinet => (tex.glb_apothecary_cabinet.clone(), 0.96),
        PropKind::WineJar => (tex.glb_wine_jar.clone(), 1.0),
        PropKind::WineVat => (tex.glb_wine_vat.clone(), 0.96),
        PropKind::AlchemyFurnace => (tex.glb_alchemy_furnace.clone(), 0.94),
        PropKind::ImperialThrone => (tex.glb_imperial_throne.clone(), 0.92),
        PropKind::BronzeBellStand => (tex.glb_hanging_bell.clone(), 0.96),
        PropKind::WarDrum => (tex.glb_war_drum.clone(), 0.96),
        PropKind::JadeDisplayPedestal => (tex.glb_jade_display_pedestal.clone(), 1.0),
        PropKind::SilkLoom => (tex.glb_m48_silk_loom.clone(), 0.92),
        PropKind::TeaKettleStove => (tex.glb_tea_kettle_stove.clone(), 1.0),
        PropKind::StoneStupaBrazier => (tex.glb_stone_stupa_brazier.clone(), 0.94),
        PropKind::StoneLantern => (tex.glb_stone_lantern.clone(), 0.92),
        PropKind::StoneWell => (tex.glb_stone_well.clone(), 0.85),
        PropKind::HangingLantern | PropKind::StreetLantern => (tex.glb_song_lantern.clone(), 1.0),
        PropKind::TimberCrate => (tex.prop_market_crates.clone(), 0.96),
        PropKind::HerbDryingRack => (tex.glb_herb_drying_rack.clone(), 0.94),
        PropKind::AmphoraCluster => (tex.glb_amphora_cluster.clone(), 1.0),
        PropKind::MarketParasol => (tex.glb_market_parasol.clone(), 0.92),
        PropKind::StorytellerStage => (tex.glb_storyteller_stage.clone(), 0.90),
        _ => return None,
    };
    Some(pair)
}

/// Spawns a live 3D cutaway interior AND all 3 Wave-7 exterior `MacroCivicAnnex` pavilions
/// (`净房井台`, `官仓货栈`, `茶歇戏坪`) for any of the 18 outer macro cities (`R14–R31`).
/// All roots carry `RegionEntityScope(region)` so `<= 3/3` LRU eviction cleans up 100% of entities.
/// Returns `None` for core hubs (`R01–R13`).
pub fn spawn_macro_city_interior(
    region: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) -> Option<MacroInteriorSpawnSummary> {
    let spec = build_macro_city_interior(region)?;
    let mats = MacroInteriorMaterials::from_textures(tex, materials);
    let street_props = StreetPropAssets::build(meshes, materials, tex);
    let civic_fixtures = CivicFixtureAssets::build(meshes, materials, tex);
    let summary = spawn_macro_city_interior_spec_with_props(
        &spec,
        commands,
        meshes,
        &mats,
        Some(tex),
        Some(&street_props),
        Some(&civic_fixtures),
    );
    let annexes = build_macro_civic_annexes_for_region(region);
    if !annexes.is_empty() {
        let annex_sum = spawn_macro_civic_annexes_spec(
            region,
            &annexes,
            commands,
            meshes,
            &mats,
            Some(tex),
            Some(&street_props),
            Some(&civic_fixtures),
        );
        println!(
            "[macro_civic_annex] SPAWN {:?} | annexes={} props={} roots={}",
            annex_sum.region,
            annex_sum.annexes_spawned,
            annex_sum.props_spawned,
            annex_sum.root_entities.len(),
        );
    }
    Some(summary)
}

/// Core deterministic spawner usable in both live GPU play (with `Some(tex)`) and headless ECS
/// unit tests (`None`). All entities live under a single `RegionEntityScope(spec.region)` root
/// so `macro_streaming.rs` LRU eviction cleanly despawns 100% of the cutaway interior.
#[allow(dead_code)]
pub fn spawn_macro_city_interior_spec(
    spec: &MacroCityInterior,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &MacroInteriorMaterials,
    tex: Option<&ProceduralTextures>,
) -> MacroInteriorSpawnSummary {
    spawn_macro_city_interior_spec_with_props(spec, commands, meshes, mats, tex, None, None)
}

pub(crate) fn spawn_macro_city_interior_spec_with_props(
    spec: &MacroCityInterior,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &MacroInteriorMaterials,
    tex: Option<&ProceduralTextures>,
    street_props: Option<&StreetPropAssets>,
    civic_fixtures: Option<&CivicFixtureAssets>,
) -> MacroInteriorSpawnSummary {
    let region = spec.region;
    let cube_m = meshes.add(Cuboid::from_length(1.0));
    let cyl_m = meshes.add(Cylinder::new(0.5, 1.0));
    let lantern_m = meshes.add(Sphere::new(0.22).mesh().ico(2).unwrap());

    let wall_t = m(WALL_THICKNESS_MM);
    let plinth_h = m(FLAGSHIP_PLINTH_MM).max(0.14);
    let base_y = m(spec.base_elev_mm);

    let fp_min_x = m(spec.footprint_min_x_mm);
    let fp_max_x = m(spec.footprint_max_x_mm);
    let fp_min_z = m(spec.footprint_min_z_mm);
    let fp_max_z = m(spec.footprint_max_z_mm);
    let fp_w = (fp_max_x - fp_min_x).max(4.0);
    let fp_d = (fp_max_z - fp_min_z).max(4.0);
    let fp_cx = (fp_min_x + fp_max_x) * 0.5;
    let fp_cz = (fp_min_z + fp_max_z) * 0.5;

    let mut rooms_spawned = 0usize;
    let mut walls_spawned = 0usize;
    let mut doorways_spawned = 0usize;
    let mut props_spawned = 0usize;
    let mut lamps_spawned = 0usize;

    // Pre-compute wall-openings lookup per room side, and detect shared partition walls so we
    // never double-spawn overlapping geometry between adjacent cutaway rooms.
    let shared_wall_owned_by_other = |room: &CutawayRoomSpec, side: u8| -> bool {
        spec.rooms.iter().any(|other| {
            if other.room_id >= room.room_id {
                return false;
            }
            match side {
                // North wall of `room` touches South wall of `other`
                0 => {
                    (room.min_z_mm - other.max_z_mm).abs() <= WALL_THICKNESS_MM + 40
                        && room.min_x_mm < other.max_x_mm
                        && room.max_x_mm > other.min_x_mm
                }
                // South wall of `room` touches North wall of `other`
                1 => {
                    (other.min_z_mm - room.max_z_mm).abs() <= WALL_THICKNESS_MM + 40
                        && room.min_x_mm < other.max_x_mm
                        && room.max_x_mm > other.min_x_mm
                }
                // West wall of `room` touches East wall of `other`
                2 => {
                    (room.min_x_mm - other.max_x_mm).abs() <= WALL_THICKNESS_MM + 40
                        && room.min_z_mm < other.max_z_mm
                        && room.max_z_mm > other.min_z_mm
                }
                // East wall of `room` touches West wall of `other`
                _ => {
                    (other.min_x_mm - room.max_x_mm).abs() <= WALL_THICKNESS_MM + 40
                        && room.min_z_mm < other.max_z_mm
                        && room.max_z_mm > other.min_z_mm
                }
            }
        })
    };

    let root_entity = commands
        .spawn((
            OverworldGroundSlab,
            RegionEntityScope(region),
            MacroCityInteriorRoot {
                region,
                room_count: spec.rooms.len(),
                doorway_count: spec.doorways.len(),
                prop_count: spec.props.len(),
                lamp_count: spec
                    .rooms
                    .iter()
                    .map(|r| room_lamp_positions(r).len())
                    .sum(),
            },
            Transform::IDENTITY,
            Visibility::Visible,
        ))
        .with_children(|root| {
            // 1. Raised Northern Song stone terrace plinth beneath the entire cutaway flagship.
            let plinth_mesh = meshes.add(tiled_box_mesh(fp_w + 0.72, plinth_h, fp_d + 0.72, 1.8));
            root.spawn((
                Mesh3d(plinth_mesh),
                MeshMaterial3d(mats.plinth_stone.clone()),
                Transform::from_xyz(fp_cx, base_y + plinth_h * 0.5, fp_cz),
            ));

            // 2. Cutaway rooms: walkable floors, segmented timber-plaster walls, corner pillars,
            //    overhead tie-beams, and warm Song silk lanterns.
            let mut max_roof_y = base_y + plinth_h + 3.4;
            for room in &spec.rooms {
                rooms_spawned += 1;
                let rx0 = m(room.min_x_mm);
                let rx1 = m(room.max_x_mm);
                let rz0 = m(room.min_z_mm);
                let rz1 = m(room.max_z_mm);
                let rw = (rx1 - rx0).max(1.0);
                let rd = (rz1 - rz0).max(1.0);
                let rcx = (rx0 + rx1) * 0.5;
                let rcz = (rz0 + rz1) * 0.5;
                let floor_y = m(room.floor_y_mm);
                let ceil_h = m(room.ceiling_mm).max(3.2);
                max_roof_y = max_roof_y.max(floor_y + ceil_h);

                // Walkable room floor slab flush with `floor_y_mm`
                let floor_mesh = meshes.add(tiled_box_mesh(rw + 0.04, 0.08, rd + 0.04, 1.6));
                root.spawn((
                    MacroCutawayRoomVis {
                        region,
                        room_id: room.room_id,
                        role: room.role,
                    },
                    Mesh3d(floor_mesh),
                    MeshMaterial3d(mats.floor_for(room.floor_style)),
                    Transform::from_xyz(rcx, floor_y - 0.036, rcz),
                ));

                // Helper to collect doorway openings intersecting a given wall plane
                let ew_openings = |wall_z_mm: i32| -> Vec<(i32, i32, i32)> {
                    spec.doorways
                        .iter()
                        .filter(|d| {
                            d.axis == DoorwayWallAxis::EastWestWall
                                && (d.center_z_mm - wall_z_mm).abs() <= WALL_THICKNESS_MM
                                && d.center_x_mm >= room.min_x_mm
                                && d.center_x_mm <= room.max_x_mm
                        })
                        .map(|d| {
                            let hw = d.width_mm / 2;
                            (d.center_x_mm - hw, d.center_x_mm + hw, d.height_mm)
                        })
                        .collect()
                };
                let ns_openings = |wall_x_mm: i32| -> Vec<(i32, i32, i32)> {
                    spec.doorways
                        .iter()
                        .filter(|d| {
                            d.axis == DoorwayWallAxis::NorthSouthWall
                                && (d.center_x_mm - wall_x_mm).abs() <= WALL_THICKNESS_MM
                                && d.center_z_mm >= room.min_z_mm
                                && d.center_z_mm <= room.max_z_mm
                        })
                        .map(|d| {
                            let hw = d.width_mm / 2;
                            (d.center_z_mm - hw, d.center_z_mm + hw, d.height_mm)
                        })
                        .collect()
                };

                // North wall (always full height; cutaway keeps North/West/East enclosing backdrop)
                if !shared_wall_owned_by_other(room, 0) {
                    let opens = ew_openings(room.min_z_mm);
                    let spans: Vec<(i32, i32)> = opens.iter().map(|&(a, b, _)| (a, b)).collect();
                    let wall_z = rz0 - wall_t * 0.5;
                    for (s0, s1) in
                        segment_wall_around_openings(room.min_x_mm, room.max_x_mm, &spans)
                    {
                        let sw = m(s1 - s0);
                        let scx = m(s0 + s1) * 0.5;
                        spawn_wall_segment(
                            root,
                            meshes,
                            mats,
                            region,
                            room.room_id,
                            Vec3::new(scx, floor_y, wall_z),
                            sw,
                            ceil_h,
                            wall_t,
                            true,
                        );
                        walls_spawned += 1;
                    }
                    // Over-door transom spandrel above interior doorways
                    for &(o0, o1, oh) in &opens {
                        let transom_h = ceil_h - m(oh);
                        if transom_h > 0.12 {
                            let tw = m(o1 - o0);
                            let tcx = m(o0 + o1) * 0.5;
                            let tm = meshes.add(tiled_box_mesh(tw, transom_h, wall_t, 1.8));
                            let t_center =
                                Vec3::new(tcx, floor_y + m(oh) + transom_h * 0.5, wall_z);
                            root.spawn((
                                MacroCutawayWallVis {
                                    region,
                                    room_id: room.room_id,
                                    center: t_center,
                                    half_extents: Vec3::new(
                                        tw * 0.5,
                                        transom_h * 0.5,
                                        wall_t * 0.5,
                                    ),
                                },
                                Mesh3d(tm),
                                MeshMaterial3d(mats.wall_plaster.clone()),
                                Transform::from_translation(t_center),
                            ));
                            walls_spawned += 1;
                        }
                    }
                }

                // South wall: low 0.42 m cutaway curb when `cutaway_south_wall` so isometric view
                // looks cleanly into the furnished room without blocking sightlines.
                if !shared_wall_owned_by_other(room, 1) {
                    let opens = ew_openings(room.max_z_mm);
                    let spans: Vec<(i32, i32)> = opens.iter().map(|&(a, b, _)| (a, b)).collect();
                    let wall_z = rz1 + wall_t * 0.5;
                    let south_h = if room.cutaway_south_wall {
                        0.42
                    } else {
                        ceil_h
                    };
                    for (s0, s1) in
                        segment_wall_around_openings(room.min_x_mm, room.max_x_mm, &spans)
                    {
                        let sw = m(s1 - s0);
                        let scx = m(s0 + s1) * 0.5;
                        spawn_wall_segment(
                            root,
                            meshes,
                            mats,
                            region,
                            room.room_id,
                            Vec3::new(scx, floor_y, wall_z),
                            sw,
                            south_h,
                            wall_t,
                            !room.cutaway_south_wall,
                        );
                        walls_spawned += 1;
                    }
                    if !room.cutaway_south_wall {
                        for &(o0, o1, oh) in &opens {
                            let transom_h = ceil_h - m(oh);
                            if transom_h > 0.12 {
                                let tw = m(o1 - o0);
                                let tcx = m(o0 + o1) * 0.5;
                                let tm = meshes.add(tiled_box_mesh(tw, transom_h, wall_t, 1.8));
                                let t_center =
                                    Vec3::new(tcx, floor_y + m(oh) + transom_h * 0.5, wall_z);
                                root.spawn((
                                    MacroCutawayWallVis {
                                        region,
                                        room_id: room.room_id,
                                        center: t_center,
                                        half_extents: Vec3::new(
                                            tw * 0.5,
                                            transom_h * 0.5,
                                            wall_t * 0.5,
                                        ),
                                    },
                                    Mesh3d(tm),
                                    MeshMaterial3d(mats.wall_plaster.clone()),
                                    Transform::from_translation(t_center),
                                ));
                                walls_spawned += 1;
                            }
                        }
                    }
                }

                // West wall
                if !shared_wall_owned_by_other(room, 2) {
                    let opens = ns_openings(room.min_x_mm);
                    let spans: Vec<(i32, i32)> = opens.iter().map(|&(a, b, _)| (a, b)).collect();
                    let wall_x = rx0 - wall_t * 0.5;
                    for (s0, s1) in
                        segment_wall_around_openings(room.min_z_mm, room.max_z_mm, &spans)
                    {
                        let sd = m(s1 - s0);
                        let scz = m(s0 + s1) * 0.5;
                        spawn_wall_segment(
                            root,
                            meshes,
                            mats,
                            region,
                            room.room_id,
                            Vec3::new(wall_x, floor_y, scz),
                            wall_t,
                            ceil_h,
                            sd,
                            true,
                        );
                        walls_spawned += 1;
                    }
                    for &(o0, o1, oh) in &opens {
                        let transom_h = ceil_h - m(oh);
                        if transom_h > 0.12 {
                            let td = m(o1 - o0);
                            let tcz = m(o0 + o1) * 0.5;
                            let tm = meshes.add(tiled_box_mesh(wall_t, transom_h, td, 1.8));
                            let t_center =
                                Vec3::new(wall_x, floor_y + m(oh) + transom_h * 0.5, tcz);
                            root.spawn((
                                MacroCutawayWallVis {
                                    region,
                                    room_id: room.room_id,
                                    center: t_center,
                                    half_extents: Vec3::new(
                                        wall_t * 0.5,
                                        transom_h * 0.5,
                                        td * 0.5,
                                    ),
                                },
                                Mesh3d(tm),
                                MeshMaterial3d(mats.wall_plaster.clone()),
                                Transform::from_translation(t_center),
                            ));
                            walls_spawned += 1;
                        }
                    }
                }

                // East wall
                if !shared_wall_owned_by_other(room, 3) {
                    let opens = ns_openings(room.max_x_mm);
                    let spans: Vec<(i32, i32)> = opens.iter().map(|&(a, b, _)| (a, b)).collect();
                    let wall_x = rx1 + wall_t * 0.5;
                    for (s0, s1) in
                        segment_wall_around_openings(room.min_z_mm, room.max_z_mm, &spans)
                    {
                        let sd = m(s1 - s0);
                        let scz = m(s0 + s1) * 0.5;
                        spawn_wall_segment(
                            root,
                            meshes,
                            mats,
                            region,
                            room.room_id,
                            Vec3::new(wall_x, floor_y, scz),
                            wall_t,
                            ceil_h,
                            sd,
                            true,
                        );
                        walls_spawned += 1;
                    }
                    for &(o0, o1, oh) in &opens {
                        let transom_h = ceil_h - m(oh);
                        if transom_h > 0.12 {
                            let td = m(o1 - o0);
                            let tcz = m(o0 + o1) * 0.5;
                            let tm = meshes.add(tiled_box_mesh(wall_t, transom_h, td, 1.8));
                            let t_center =
                                Vec3::new(wall_x, floor_y + m(oh) + transom_h * 0.5, tcz);
                            root.spawn((
                                MacroCutawayWallVis {
                                    region,
                                    room_id: room.room_id,
                                    center: t_center,
                                    half_extents: Vec3::new(
                                        wall_t * 0.5,
                                        transom_h * 0.5,
                                        td * 0.5,
                                    ),
                                },
                                Mesh3d(tm),
                                MeshMaterial3d(mats.wall_plaster.clone()),
                                Transform::from_translation(t_center),
                            ));
                            walls_spawned += 1;
                        }
                    }
                }

                // Lacquered corner timber columns (`金柱`) & top cornice beams (`梁栿`)
                for &(px, pz) in &[
                    (rx0 - 0.04, rz0 - 0.04),
                    (rx1 + 0.04, rz0 - 0.04),
                    (rx0 - 0.04, rz1 + 0.04),
                    (rx1 + 0.04, rz1 + 0.04),
                ] {
                    let col_h = if room.cutaway_south_wall && pz > rcz {
                        0.68
                    } else {
                        ceil_h
                    };
                    root.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.timber_column.clone()),
                        Transform::from_xyz(px, floor_y + col_h * 0.5, pz)
                            .with_scale(Vec3::new(0.26, col_h, 0.26)),
                    ));
                }
                // North cornice beam (`+24 mm` cap offset above plaster wall top prevents coplanar Z-fight)
                root.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(mats.timber_column.clone()),
                    Transform::from_xyz(
                        rcx,
                        floor_y + ceil_h - 0.11 + NORTH_CORNICE_CAP_OFFSET_M,
                        rz0 - wall_t * 0.5,
                    )
                    .with_scale(Vec3::new(
                        rw + wall_t * 2.0,
                        0.22,
                        wall_t + 0.08,
                    )),
                ));

                // Warm interior hanging silk lanterns + warm PointLight pools (`>= 2` per room).
                // ODY-V1: Skip yellow fallback sphere bulbs whenever the room already owns sculpted
                // `PropKind::HangingLantern`s, and prefer sculpted `glb_song_lantern` when `tex` is live!
                let room_has_lantern_prop = macro_room_has_hanging_lantern(spec, room.room_id);
                for lamp_pos in room_lamp_positions(room) {
                    lamps_spawned += 1;
                    root.spawn((
                        MacroCutawayLampVis {
                            region,
                            room_id: room.room_id,
                        },
                        Transform::from_translation(lamp_pos),
                        Visibility::Inherited,
                    ))
                    .with_children(|lamp| {
                        if !room_has_lantern_prop {
                            // Suspension cord to roof tie-beam
                            lamp.spawn((
                                Mesh3d(cyl_m.clone()),
                                MeshMaterial3d(mats.door_frame.clone()),
                                Transform::from_xyz(0.0, 0.30, 0.0)
                                    .with_scale(Vec3::new(0.025, 0.56, 0.025)),
                            ));
                            if let Some(t) = tex {
                                lamp.spawn((
                                    WorldAssetRoot(t.glb_song_lantern.clone()),
                                    Transform::from_xyz(0.0, -0.06, 0.0)
                                        .with_scale(Vec3::splat(0.76)),
                                ));
                            } else {
                                // Headless-only fallback lantern globe when GLB textures are absent
                                lamp.spawn((
                                    Mesh3d(lantern_m.clone()),
                                    MeshMaterial3d(mats.lamp_glow.clone()),
                                    NotShadowCaster,
                                    Transform::from_scale(Vec3::new(1.0, 1.24, 1.0)),
                                ));
                            }
                        }
                        // Wave-11 (`RC-3`): Balanced warm beeswax candle pool (zero magenta/orange cast)
                        lamp.spawn((
                            PointLight {
                                color: Color::srgb(1.0, 0.82, 0.58),
                                intensity: 24_000.0,
                                range: 14.5,
                                shadow_maps_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.0, -0.18, 0.0),
                        ));
                    });
                }

                // Wave-11 (`P4.1`): Rich architectural Song interior dressing per M102 room
                // (woven Song brocade floor rug, North-wall framed *shanshui* hanging scroll,
                // corner scholar tea-table + celadon vase, celadon bamboo planter & flank screen)
                // so rooms like Wuchang `品茗诗堂` (`odyssey_17`) read as richly furnished Song halls!
                spawn_macro_room_dressing(
                    root,
                    &cube_m,
                    &cyl_m,
                    mats,
                    region,
                    room.room_id,
                    rx0,
                    rx1,
                    rz0,
                    rz1,
                    floor_y,
                    ceil_h,
                );

                // ODY-V13: Enclosed limewash plaster & dark-timber soffit ceiling slab over each
                // outer macro-city room, tagged `ArchVizCeiling` so Horizon Chase (`ArchVizPerspective`)
                // shows an authentic Song timber ceiling instead of a bright sky slit overhead
                // while `IsometricOrtho` keeps cutaway visibility hidden!
                let ceil_y = floor_y + ceil_h - 0.08;
                let ceil_w = rw + wall_t * 1.4;
                let ceil_d = rd + wall_t * 1.4;
                let ceil_slab = meshes.add(tiled_box_mesh(ceil_w, 0.14, ceil_d, 2.4));
                root.spawn((
                    crate::world_render::ArchVizCeiling,
                    MacroCutawayCeilingVis {
                        region,
                        room_id: room.room_id,
                        center: Vec3::new(rcx, ceil_y, rcz),
                        half_extents: Vec3::new(ceil_w * 0.5, 0.22, ceil_d * 0.5),
                    },
                    Transform::from_xyz(rcx, ceil_y, rcz),
                    Visibility::Hidden,
                ))
                .with_children(|cp| {
                    cp.spawn((
                        Mesh3d(ceil_slab),
                        MeshMaterial3d(mats.wall_plaster.clone()),
                        Transform::IDENTITY,
                    ));
                    let beam_count = ((rw / 2.6).floor() as i32).clamp(2, 5);
                    for bi in 0..beam_count {
                        let frac = (bi as f32 + 0.5) / beam_count as f32 - 0.5;
                        let bx = frac * (rw - 0.6).max(1.2);
                        cp.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.timber_column.clone()),
                            Transform::from_xyz(bx, -0.14, 0.0).with_scale(Vec3::new(
                                0.16,
                                0.20,
                                rd + 0.10,
                            )),
                        ));
                    }
                    for pz_s in [-rd * 0.26, rd * 0.26] {
                        cp.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.door_frame.clone()),
                            Transform::from_xyz(0.0, -0.22, pz_s).with_scale(Vec3::new(
                                rw + 0.10,
                                0.12,
                                0.14,
                            )),
                        ));
                    }
                });
            }

            // 3. Framed cutaway doorways (`门框 / 门楣 / 门槛`) honoring exact `width_mm` & `height_mm`.
            for dw in &spec.doorways {
                doorways_spawned += 1;
                spawn_doorway_frame(root, &cube_m, mats, region, dw);
            }

            // 4. North cutaway closed-soffit 4-rafter Northern Song eaves collar (uses `foliage_arch::tiles`!)
            //    Covers only the rear North strip so isometric camera maintains unobstructed cutaway sightlines.
            //    Wave-13 (`D3` / `tour_13.png`): Lift roof `base_y` by `NORTH_ROOF_BASE_OFFSET_M` so the
            //    bracket frieze clears the north wall cornice beam by `>= 22 mm` (zero coplanar Z-fight!).
            let eave_depth = (fp_d * 0.34).clamp(2.8, 4.4);
            let eave_cz = fp_min_z + eave_depth * 0.42;
            root.spawn((
                Transform::from_xyz(fp_cx, 0.0, eave_cz),
                Visibility::Inherited,
            ))
            .with_children(|roof_parent| {
                spawn_curved_song_roof(
                    roof_parent,
                    meshes,
                    &cube_m,
                    mats.roof_tile.clone(),
                    mats.timber_column.clone(),
                    mats.wall_wainscot.clone(),
                    mats.roof_ridge.clone(),
                    mats.roof_finial.clone(),
                    fp_w + 1.4,
                    eave_depth + 1.2,
                    max_roof_y + NORTH_ROOF_BASE_OFFSET_M,
                    1.55,
                    true,
                );
            });

            // 5. Grounded interior props (`InteriorPropPlacement`) using sculpted `world_street_props`
            //    for WaterCistern/OilPressVat/CargoBale, sculpted `CivicFixtureAssets` for PropKind 48..55,
            //    sculpted GLBs when live, or Song joinery fallback.
            for prop in &spec.props {
                props_spawned += 1;
                spawn_interior_prop(
                    root,
                    &cube_m,
                    &cyl_m,
                    mats,
                    tex,
                    street_props,
                    civic_fixtures,
                    region,
                    prop,
                );
            }

            // 6. Wave-12 (`M120`): Dressed granite courtyard stone planters (`CourtyardPlanterBed`)
            //    with 0.42 m granite curbs (t=0.16 m), +0.04 m coping lip, recessed dark loam soil bed
            //    (`base + 0.30 m`), and planted bamboo/camellia/sedge strictly inside `>= 0.28 m` inset.
            for planter in &spec.courtyard_planters {
                spawn_courtyard_planter_bed(
                    root, meshes, &cube_m, &cyl_m, mats, tex, region, planter,
                );
            }

            // 7. Wave-13 (`M121`): Flush-joint dressed-granite tree-well planters (`0.38 m` curb,
            //    recessed dark loam soil, `NotShadowCaster`) automatically seating ALL bare-plaza
            //    outer-city Botaniq trees, bamboo groves & shrubs (`tour_17.png`, `tour_13.png`)!
            for (well_idx, well) in crate::botaniq_flora::outer_macro_plaza_tree_wells(region)
                .into_iter()
                .enumerate()
            {
                let overlaps_existing_planter = spec.courtyard_planters.iter().any(|p| {
                    let dx = well.x - m(p.x_mm);
                    let dz = well.z - m(p.z_mm);
                    dx * dx + dz * dz < 1.44
                });
                if overlaps_existing_planter {
                    continue;
                }
                spawn_granite_tree_well_curb_child(
                    root,
                    meshes,
                    mats.plinth_stone.clone(),
                    mats.prop_stone.clone(),
                    mats.planter_soil.clone(),
                    region,
                    well_idx as u16,
                    Vec3::new(well.x, well.y, well.z),
                    well.half_w,
                    well.half_d,
                );
            }
        })
        .id();

    MacroInteriorSpawnSummary {
        region,
        root_entity,
        rooms_spawned,
        walls_spawned,
        doorways_spawned,
        props_spawned,
        lamps_spawned,
    }
}

/// Spawns the 4 flush-joint dressed-granite tree-well curb walls, beveled coping strips
/// (`0.000 m` 4-corner overlap — zero coplanar Z-fight!), and recessed dark loam soil bed
/// (`base + 0.26 m`, `NotShadowCaster`) as children of `parent`.
fn spawn_granite_tree_well_parts(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    curb_mat: Handle<StandardMaterial>,
    coping_mat: Handle<StandardMaterial>,
    soil_mat: Handle<StandardMaterial>,
    half_w: f32,
    half_d: f32,
) {
    let hw = half_w.max(0.68);
    let hd = half_d.max(0.68);
    let curb_h = TREE_WELL_CURB_HEIGHT_M;
    let wall_t = TREE_WELL_CURB_THICKNESS_M;
    let coping_h = TREE_WELL_COPING_HEIGHT_M;
    let overhang = TREE_WELL_COPING_OVERHANG_M;
    let soil_y = TREE_WELL_SOIL_ELEVATION_M;
    let inner_hw = (hw - wall_t).max(0.32);
    let inner_hd = (hd - wall_t).max(0.32);

    let ns_wall_m = meshes.add(tiled_box_mesh(hw * 2.0, curb_h, wall_t, 1.2));
    let ew_wall_m = meshes.add(tiled_box_mesh(
        wall_t,
        curb_h,
        (hd * 2.0 - wall_t * 2.0).max(0.24),
        1.2,
    ));
    let ns_cope_m = meshes.add(tiled_box_mesh(
        hw * 2.0 + overhang,
        coping_h,
        wall_t + overhang,
        1.2,
    ));
    let ew_cope_m = meshes.add(tiled_box_mesh(
        wall_t + overhang,
        coping_h,
        (hd * 2.0 - wall_t * 2.0 - overhang).max(0.20),
        1.2,
    ));
    let soil_m = meshes.add(tiled_box_mesh(inner_hw * 2.0, soil_y, inner_hd * 2.0, 1.4));

    for side in [-1.0f32, 1.0] {
        let cz = side * (hd - wall_t * 0.5);
        parent.spawn((
            Mesh3d(ns_wall_m.clone()),
            MeshMaterial3d(curb_mat.clone()),
            Transform::from_xyz(0.0, curb_h * 0.5, cz),
            NotShadowCaster,
        ));
        parent.spawn((
            Mesh3d(ns_cope_m.clone()),
            MeshMaterial3d(coping_mat.clone()),
            Transform::from_xyz(0.0, curb_h + coping_h * 0.5, cz),
            NotShadowCaster,
        ));
        let cx = side * (hw - wall_t * 0.5);
        parent.spawn((
            Mesh3d(ew_wall_m.clone()),
            MeshMaterial3d(curb_mat.clone()),
            Transform::from_xyz(cx, curb_h * 0.5, 0.0),
            NotShadowCaster,
        ));
        parent.spawn((
            Mesh3d(ew_cope_m.clone()),
            MeshMaterial3d(coping_mat.clone()),
            Transform::from_xyz(cx, curb_h + coping_h * 0.5, 0.0),
            NotShadowCaster,
        ));
    }
    parent.spawn((
        Mesh3d(soil_m),
        MeshMaterial3d(soil_mat),
        Transform::from_xyz(0.0, soil_y * 0.5, 0.0),
        NotShadowCaster,
    ));
}

/// Wave-13 (`M121`): Spawns a child dressed-granite tree-well planter under an M102 region root.
#[allow(clippy::too_many_arguments)]
fn spawn_granite_tree_well_curb_child(
    root: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    curb_mat: Handle<StandardMaterial>,
    coping_mat: Handle<StandardMaterial>,
    soil_mat: Handle<StandardMaterial>,
    region: WorldRegionId,
    well_idx: u16,
    pos: Vec3,
    half_w: f32,
    half_d: f32,
) {
    root.spawn((
        MacroTreeWellPlanterVis { region, well_idx },
        Transform::from_translation(pos),
        Visibility::Inherited,
    ))
    .with_children(|p| {
        spawn_granite_tree_well_parts(p, meshes, curb_mat, coping_mat, soil_mat, half_w, half_d);
    });
}

/// Wave-13 (`M121`): Spawns a standalone dressed-granite tree-well planter curb for bare-plaza
/// trees & bamboo groves in `wave1_render.rs`, `wave2_render.rs`, `wave3_render.rs`, and
/// `world_render.rs` (tagged `OverworldGroundSlab` + optional `RegionEntityScope`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_standalone_granite_tree_well(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    curb_mat: Handle<StandardMaterial>,
    coping_mat: Handle<StandardMaterial>,
    soil_mat: Handle<StandardMaterial>,
    scope: Option<WorldRegionId>,
    pos: Vec3,
    half_w: f32,
    half_d: f32,
) {
    let mut ent = commands.spawn((
        OverworldGroundSlab,
        Transform::from_translation(pos),
        Visibility::Visible,
    ));
    if let Some(reg) = scope {
        ent.insert(RegionEntityScope(reg));
    }
    ent.with_children(|p| {
        spawn_granite_tree_well_parts(p, meshes, curb_mat, coping_mat, soil_mat, half_w, half_d);
    });
}

/// Wave-12 (`M120`): Spawns a dressed granite Song courtyard planter bed (`CourtyardPlanterBed`)
/// with `0.42 m` granite curbs (`t = 0.16 m`), `+0.04 m` beveled coping lip, recessed dark loam
/// soil (`base + 0.30 m`), and planted bamboo/camellia/sedge strictly inside `>= 0.28 m` inset.
#[allow(clippy::too_many_arguments)]
fn spawn_courtyard_planter_bed(
    root: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    cube_m: &Handle<Mesh>,
    cyl_m: &Handle<Mesh>,
    mats: &MacroInteriorMaterials,
    tex: Option<&ProceduralTextures>,
    region: WorldRegionId,
    planter: &CourtyardPlanterBed,
) {
    let px = m(planter.x_mm);
    let py = m(planter.y_mm);
    let pz = m(planter.z_mm);
    let curb_hw = m(planter.curb_half_w_mm).max(0.55);
    let curb_hd = m(planter.curb_half_d_mm).max(0.55);
    let curb_h = m(planter.curb_height_mm).max(PLANTER_CURB_HEIGHT_M);
    let wall_t = PLANTER_CURB_THICKNESS_M;
    let coping_h = PLANTER_COPING_LIP_HEIGHT_M;
    let soil_y = PLANTER_SOIL_ELEVATION_M.min(curb_h - 0.10);
    // Enforce >= 0.28 m clearance between outer curb edge and planted flora footprint
    let inner_hw = (curb_hw - wall_t).min(m(planter.soil_half_w_mm)).max(0.24);
    let inner_hd = (curb_hd - wall_t).min(m(planter.soil_half_d_mm)).max(0.24);
    let flora_inset = (curb_hw.min(curb_hd) - PLANTER_MIN_FLORA_INSET_M).max(0.18);
    let yaw = sim_yaw_quat(planter.yaw_u16);

    let ns_wall_m = meshes.add(tiled_box_mesh(curb_hw * 2.0, curb_h, wall_t, 1.2));
    let ew_wall_m = meshes.add(tiled_box_mesh(
        wall_t,
        curb_h,
        (curb_hd * 2.0 - wall_t * 2.0).max(0.32),
        1.2,
    ));
    let ns_cope_m = meshes.add(tiled_box_mesh(
        curb_hw * 2.0 + 0.06,
        coping_h,
        wall_t + 0.05,
        1.2,
    ));
    let ew_cope_m = meshes.add(tiled_box_mesh(
        wall_t + 0.05,
        coping_h,
        (curb_hd * 2.0 - wall_t * 2.0 - 0.05).max(0.24),
        1.2,
    ));
    let soil_m = meshes.add(tiled_box_mesh(inner_hw * 2.0, soil_y, inner_hd * 2.0, 1.4));

    root.spawn((
        MacroCutawayPlanterVis {
            region,
            planter_id: planter.planter_id,
        },
        Transform::from_xyz(px, py, pz).with_rotation(yaw),
        Visibility::Inherited,
    ))
    .with_children(|p| {
        // 4 dressed granite perimeter curb walls + beveled top coping lips
        for side in [-1.0f32, 1.0] {
            let cz = side * (curb_hd - wall_t * 0.5);
            p.spawn((
                Mesh3d(ns_wall_m.clone()),
                MeshMaterial3d(mats.plinth_stone.clone()),
                Transform::from_xyz(0.0, curb_h * 0.5, cz),
            ));
            p.spawn((
                Mesh3d(ns_cope_m.clone()),
                MeshMaterial3d(mats.prop_stone.clone()),
                Transform::from_xyz(0.0, curb_h + coping_h * 0.5, cz),
            ));
            let cx = side * (curb_hw - wall_t * 0.5);
            p.spawn((
                Mesh3d(ew_wall_m.clone()),
                MeshMaterial3d(mats.plinth_stone.clone()),
                Transform::from_xyz(cx, curb_h * 0.5, 0.0),
            ));
            p.spawn((
                Mesh3d(ew_cope_m.clone()),
                MeshMaterial3d(mats.prop_stone.clone()),
                Transform::from_xyz(cx, curb_h + coping_h * 0.5, 0.0),
            ));
        }

        // Recessed dark loam soil bed (`base + 0.30 m`)
        p.spawn((
            Mesh3d(soil_m),
            MeshMaterial3d(mats.planter_soil.clone()),
            Transform::from_xyz(0.0, soil_y * 0.5, 0.0),
            NotShadowCaster,
        ));

        // Planted courtyard botanical specimen strictly inset >= 0.28 m from outer curb edges
        let plant_scale = (flora_inset / 0.72).clamp(0.42, 0.86);
        let shrub_vis = VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: 180.0..240.0,
            use_aabb: true,
        };
        if let Some(t) = tex {
            let glb = match (planter.flora_kind, planter.planter_id % 3) {
                (PropKind::BambooClump, _) => t.glb_m73_botaniq_bamboo_grove.clone(),
                (_, 0) => t.glb_m120_camellia_shrub.clone(),
                (_, 1) => t.glb_m120_wildflower_sedge.clone(),
                _ => t.glb_m73_botaniq_peony_shrub.clone(),
            };
            p.spawn((
                WorldAssetRoot(glb),
                Transform::from_xyz(0.0, soil_y - 0.02, 0.0).with_scale(Vec3::splat(plant_scale)),
                NotShadowCaster,
                shrub_vis,
            ));
        } else {
            // Headless unit-test fallback botanical bamboo/shrub cluster strictly inside soil inset
            for (i, &(ox, oz, h_mul)) in [
                (0.0f32, 0.0f32, 1.0f32),
                (0.16, -0.14, 0.82),
                (-0.15, 0.14, 0.76),
            ]
            .iter()
            .enumerate()
            {
                let clamped_x = ox.clamp(-flora_inset * 0.45, flora_inset * 0.45);
                let clamped_z = oz.clamp(-flora_inset * 0.45, flora_inset * 0.45);
                p.spawn((
                    Mesh3d(if i == 0 {
                        cyl_m.clone()
                    } else {
                        cube_m.clone()
                    }),
                    MeshMaterial3d(mats.decor_foliage.clone()),
                    Transform::from_xyz(clamped_x, soil_y + 0.36 * h_mul, clamped_z).with_scale(
                        Vec3::new(0.26 * plant_scale, 0.72 * h_mul, 0.26 * plant_scale),
                    ),
                    NotShadowCaster,
                ));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn spawn_wall_segment(
    root: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    mats: &MacroInteriorMaterials,
    region: WorldRegionId,
    room_id: u8,
    base_center: Vec3,
    sx: f32,
    sy: f32,
    sz: f32,
    with_wainscot: bool,
) {
    if with_wainscot && sy > 1.1 {
        let wainscot_h = 1.05f32;
        let upper_h = sy - wainscot_h;
        let w_center = Vec3::new(
            base_center.x,
            base_center.y + wainscot_h * 0.5,
            base_center.z,
        );
        let wm = meshes.add(tiled_box_mesh(sx, wainscot_h, sz, 1.6));
        root.spawn((
            MacroCutawayWallVis {
                region,
                room_id,
                center: w_center,
                half_extents: Vec3::new(sx * 0.5, wainscot_h * 0.5, sz * 0.5),
            },
            Mesh3d(wm),
            MeshMaterial3d(mats.wall_wainscot.clone()),
            Transform::from_translation(w_center),
        ));
        let u_center = Vec3::new(
            base_center.x,
            base_center.y + wainscot_h + upper_h * 0.5,
            base_center.z,
        );
        let um = meshes.add(tiled_box_mesh(sx, upper_h, sz, 2.0));
        root.spawn((
            MacroCutawayWallVis {
                region,
                room_id,
                center: u_center,
                half_extents: Vec3::new(sx * 0.5, upper_h * 0.5, sz * 0.5),
            },
            Mesh3d(um),
            MeshMaterial3d(mats.wall_plaster.clone()),
            Transform::from_translation(u_center),
        ));
    } else {
        let w_center = Vec3::new(base_center.x, base_center.y + sy * 0.5, base_center.z);
        let wm = meshes.add(tiled_box_mesh(sx, sy, sz, 1.6));
        root.spawn((
            MacroCutawayWallVis {
                region,
                room_id,
                center: w_center,
                half_extents: Vec3::new(sx * 0.5, sy * 0.5, sz * 0.5),
            },
            Mesh3d(wm),
            MeshMaterial3d(mats.wall_wainscot.clone()),
            Transform::from_translation(w_center),
        ));
    }
}

/// Wave-11 (`P4.1`): Spawns rich Song interior architectural dressing inside an M102 cutaway room
/// (brocade floor rug, North-wall framed *shanshui* hanging scroll, corner scholar table + celadon
/// vase, glazed ceramic bamboo planter, and quiet-flank folding screen — strictly clear of doorway
/// centerlines so walkways remain 100% unobstructed!).
#[allow(clippy::too_many_arguments)]
fn spawn_macro_room_dressing(
    root: &mut ChildSpawnerCommands,
    cube_m: &Handle<Mesh>,
    cyl_m: &Handle<Mesh>,
    mats: &MacroInteriorMaterials,
    region: WorldRegionId,
    room_id: u8,
    rx0: f32,
    rx1: f32,
    rz0: f32,
    rz1: f32,
    floor_y: f32,
    ceil_h: f32,
) {
    let rw = rx1 - rx0;
    let rd = rz1 - rz0;
    if rw < 3.6 || rd < 3.0 {
        return;
    }
    let rcx = (rx0 + rx1) * 0.5;
    let rcz = (rz0 + rz1) * 0.5;
    let decor = MacroCutawayDecorVis { region, room_id };

    // 1. Woven Song brocade carpet runner grounded flush on the room floor (breaks flat floor slabs)
    let rug_w = (rw * 0.56).clamp(2.2, 5.4);
    let rug_d = (rd * 0.52).clamp(1.8, 4.2);
    root.spawn((
        decor,
        Mesh3d(cube_m.clone()),
        MeshMaterial3d(mats.decor_rug.clone()),
        NotShadowCaster,
        Transform::from_xyz(rcx, floor_y + 0.010, rcz).with_scale(Vec3::new(rug_w, 0.016, rug_d)),
    ));
    root.spawn((
        decor,
        Mesh3d(cube_m.clone()),
        MeshMaterial3d(mats.wall_wainscot.clone()),
        NotShadowCaster,
        Transform::from_xyz(rcx, floor_y + 0.006, rcz).with_scale(Vec3::new(
            rug_w + 0.16,
            0.012,
            rug_d + 0.16,
        )),
    ));

    // 2. Framed *shanshui* landscape wall scroll (`山水挂轴`) mounted high on North backdrop wall
    if ceil_h >= 2.8 {
        let scroll_w = (rw * 0.28).clamp(1.35, 2.30);
        let scroll_y = floor_y + (ceil_h * 0.56).clamp(1.75, 2.25);
        let scroll_z = rz0 + 0.055;
        root.spawn((
            decor,
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(mats.screen_panel.clone()),
            NotShadowCaster,
            Transform::from_xyz(rcx, scroll_y, scroll_z)
                .with_scale(Vec3::new(scroll_w, 1.18, 0.045)),
        ));
        for &ry in &[-0.61f32, 0.61] {
            root.spawn((
                decor,
                Mesh3d(cyl_m.clone()),
                MeshMaterial3d(mats.door_frame.clone()),
                NotShadowCaster,
                Transform::from_xyz(rcx, scroll_y + ry, scroll_z + 0.02)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.045, scroll_w + 0.14, 0.045)),
            ));
        }
    }

    // 3. NW corner glazed celadon ceramic planter with sculpted bamboo stalks & foliage canopy
    let px = rx0 + 0.72;
    let pz = rz0 + 0.72;
    root.spawn((
        decor,
        Mesh3d(cyl_m.clone()),
        MeshMaterial3d(mats.prop_ceramic.clone()),
        NotShadowCaster,
        Transform::from_xyz(px, floor_y + 0.26, pz).with_scale(Vec3::new(0.46, 0.52, 0.46)),
    ));
    for &(ox, oz, h) in &[(-0.06f32, -0.04f32, 1.32f32), (0.07, 0.05, 1.54)] {
        root.spawn((
            decor,
            Mesh3d(cyl_m.clone()),
            MeshMaterial3d(mats.decor_foliage.clone()),
            NotShadowCaster,
            Transform::from_xyz(px + ox, floor_y + 0.45 + h * 0.5, pz + oz)
                .with_scale(Vec3::new(0.045, h, 0.045)),
        ));
        root.spawn((
            decor,
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(mats.decor_foliage.clone()),
            NotShadowCaster,
            Transform::from_xyz(px + ox * 1.4, floor_y + 0.45 + h * 0.88, pz + oz * 1.4)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.25, ox * 9.0, 0.18))
                .with_scale(Vec3::new(0.46, 0.28, 0.42)),
        ));
    }

    // 4. NE corner scholar side-table (`几案`) with celadon tea vase & bronze incense burner
    let tx = rx1 - 0.82;
    let tz = rz0 + 0.76;
    root.spawn((
        decor,
        Mesh3d(cube_m.clone()),
        MeshMaterial3d(mats.prop_wood.clone()),
        NotShadowCaster,
        Transform::from_xyz(tx, floor_y + 0.74, tz).with_scale(Vec3::new(0.92, 0.07, 0.52)),
    ));
    for &(lx, lz) in &[
        (-0.38f32, -0.18f32),
        (0.38, -0.18),
        (-0.38, 0.18),
        (0.38, 0.18),
    ] {
        root.spawn((
            decor,
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(mats.door_frame.clone()),
            NotShadowCaster,
            Transform::from_xyz(tx + lx, floor_y + 0.37, tz + lz)
                .with_scale(Vec3::new(0.06, 0.74, 0.06)),
        ));
    }
    root.spawn((
        decor,
        Mesh3d(cyl_m.clone()),
        MeshMaterial3d(mats.prop_ceramic.clone()),
        NotShadowCaster,
        Transform::from_xyz(tx - 0.20, floor_y + 0.94, tz).with_scale(Vec3::new(0.18, 0.34, 0.18)),
    ));
    root.spawn((
        decor,
        Mesh3d(cyl_m.clone()),
        MeshMaterial3d(mats.prop_bronze.clone()),
        NotShadowCaster,
        Transform::from_xyz(tx + 0.22, floor_y + 0.87, tz).with_scale(Vec3::new(0.20, 0.18, 0.20)),
    ));

    // 5. Quiet-flank folded *shanshui* standing screen (`围屏`) for larger rooms (`rw >= 5.6 m`)
    if rw >= 5.6 {
        let sx = rx0 + 1.55;
        let sz = rz0 + 0.54;
        for (i, &ang) in [-0.20f32, 0.0, 0.20].iter().enumerate() {
            let ox = (i as f32 - 1.0) * 0.54;
            root.spawn((
                decor,
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mats.screen_panel.clone()),
                NotShadowCaster,
                Transform::from_xyz(sx + ox, floor_y + 0.94, sz + ang.abs() * 0.18)
                    .with_rotation(Quat::from_rotation_y(ang))
                    .with_scale(Vec3::new(0.52, 1.72, 0.065)),
            ));
        }
    }
}

/// Pure camera-to-hero sightline & near-lens cutaway predicate for outer M102 cutaway rooms.
#[inline]
#[must_use]
pub(crate) fn should_hide_macro_cutaway_wall(
    cam_pos: Vec3,
    hero_pos: Vec3,
    wall_center: Vec3,
    wall_half: Vec3,
) -> bool {
    crate::world_render::should_hide_archviz_cutaway_box(cam_pos, hero_pos, wall_center, wall_half)
}

/// Wave-11 (`P1.1`): Live Horizon Chase camera-to-hero sightline cutaway across ALL 18 outer M102
/// cutaway interiors (`MacroCutawayWallVis` & `MacroCutawayCeilingVis`). Hides only walls/ceilings
/// blocking the camera-to-hero sightline or crowding the camera lens while preserving back & side
/// architectural walls!
#[allow(dead_code)] // Wired into main.rs in W11-5
#[allow(clippy::type_complexity)]
pub(crate) fn sync_macro_interior_cutaway(
    sim_res: Res<crate::SimRes>,
    cam_mode: Res<crate::world_render::CameraMode>,
    cam_q: Query<
        &GlobalTransform,
        (
            With<Camera3d>,
            Without<MacroCutawayWallVis>,
            Without<MacroCutawayCeilingVis>,
        ),
    >,
    mut wall_q: Query<(&MacroCutawayWallVis, &mut Visibility), Without<MacroCutawayCeilingVis>>,
    mut ceil_q: Query<(&MacroCutawayCeilingVis, &mut Visibility), Without<MacroCutawayWallVis>>,
) {
    let sim = &sim_res.0;
    let active_region = sim.active_region;
    let is_archviz = *cam_mode == crate::world_render::CameraMode::ArchVizPerspective;
    let cam_pos = cam_q.iter().next().map(|gt| gt.translation());
    let hero_pos = Vec3::new(
        m(sim.player.x_mm),
        m(sim.player.elevation_mm) + 1.15,
        m(sim.player.z_mm),
    );

    for (wall, mut vis) in &mut wall_q {
        if !is_archviz || wall.region != active_region {
            *vis = Visibility::Inherited;
            continue;
        }
        let hide = cam_pos.is_some_and(|cp| {
            should_hide_macro_cutaway_wall(cp, hero_pos, wall.center, wall.half_extents)
        });
        *vis = if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }

    let in_tomb = crate::tomb_render::is_subterranean_active(sim);
    for (ceil, mut vis) in &mut ceil_q {
        if !is_archviz || in_tomb || ceil.region != active_region {
            *vis = Visibility::Hidden;
            continue;
        }
        let cam_clips_ceiling = cam_pos.is_some_and(|cp| {
            let dx = (cp.x - ceil.center.x).abs();
            let dz = (cp.z - ceil.center.z).abs();
            let inside_xz = dx <= ceil.half_extents.x + 0.65 && dz <= ceil.half_extents.z + 0.65;
            inside_xz && cp.y >= ceil.center.y - 0.55
        });
        *vis = if cam_clips_ceiling {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

fn spawn_doorway_frame(
    root: &mut ChildSpawnerCommands,
    cube_m: &Handle<Mesh>,
    mats: &MacroInteriorMaterials,
    region: WorldRegionId,
    dw: &CutawayDoorway,
) {
    let cx = m(dw.center_x_mm);
    let cz = m(dw.center_z_mm);
    let fy = m(dw.floor_y_mm);
    let w = m(dw.width_mm).max(1.6);
    let h = m(dw.height_mm).max(2.4);
    let jamb_w = 0.14f32;
    let depth = m(WALL_THICKNESS_MM) + 0.10;
    let yaw = match dw.axis {
        DoorwayWallAxis::EastWestWall => 0.0,
        DoorwayWallAxis::NorthSouthWall => std::f32::consts::FRAC_PI_2,
    };

    root.spawn((
        MacroCutawayDoorwayVis {
            region,
            doorway_id: dw.doorway_id,
        },
        Transform::from_xyz(cx, fy, cz).with_rotation(Quat::from_rotation_y(yaw)),
        Visibility::Inherited,
    ))
    .with_children(|frame| {
        // Left & right lacquered door jambs strictly outside the clear `width_mm` opening
        for sign in [-1.0f32, 1.0] {
            frame.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mats.door_frame.clone()),
                Transform::from_xyz(sign * (w * 0.5 + jamb_w * 0.5), h * 0.5, 0.0)
                    .with_scale(Vec3::new(jamb_w, h, depth)),
            ));
        }
        // Heavy carved lintel beam above `height_mm`
        frame.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(mats.door_frame.clone()),
            Transform::from_xyz(0.0, h + 0.11, 0.0).with_scale(Vec3::new(
                w + jamb_w * 2.4,
                0.22,
                depth + 0.06,
            )),
        ));
        // Low flush threshold sill (`门槛`)
        frame.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(mats.plinth_stone.clone()),
            Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(w, 0.04, depth * 0.85)),
        ));
    });
}

/// Computes the world-Z coordinate of a `MacroCivicAnnex`'s hanging eave lantern so it stays
/// physically beneath the canopy beam (`LeisureTeaStage` has a half-depth stage canopy!).
#[inline]
fn annex_lantern_z_m(kind: MacroAnnexKind, cz: f32, col_z: f32) -> f32 {
    match kind {
        MacroAnnexKind::LeisureTeaStage => cz + 0.18,
        _ => cz + col_z * 0.45,
    }
}

/// Deterministic spawner for Wave-7 outer macro-city exterior `MacroCivicAnnex` pavilions
/// (`净房井台`, `官仓货栈`, `茶歇戏坪`). Every annex root carries `RegionEntityScope(region)` and
/// `OverworldGroundSlab` so `macro_streaming.rs` LRU eviction cleans up 100% of entities.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_macro_civic_annexes_spec(
    region: WorldRegionId,
    annexes: &[MacroCivicAnnex],
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &MacroInteriorMaterials,
    tex: Option<&ProceduralTextures>,
    street_props: Option<&StreetPropAssets>,
    civic_fixtures: Option<&CivicFixtureAssets>,
) -> MacroCivicAnnexSpawnSummary {
    let cube_m = meshes.add(Cuboid::from_length(1.0));
    let cyl_m = meshes.add(Cylinder::new(0.5, 1.0));
    let lantern_m = meshes.add(Sphere::new(0.18).mesh().ico(2).unwrap());

    let mut annexes_spawned = 0usize;
    let mut props_spawned = 0usize;
    let mut root_entities = Vec::with_capacity(annexes.len());

    for annex in annexes {
        annexes_spawned += 1;
        let cx = m(annex.center_x_mm);
        let cz = m(annex.center_z_mm);
        let base_y = m(annex.base_elev_mm);
        let w = (m(annex.half_w_mm) * 2.0).max(4.0);
        let d = (m(annex.half_d_mm) * 2.0).max(3.6);
        let wall_t = 0.20f32;
        let eave_h = match annex.kind {
            MacroAnnexKind::SanitationWellPavilion => 2.75f32,
            MacroAnnexKind::SupplyGranaryDepot => 3.05,
            MacroAnnexKind::LeisureTeaStage => 3.15,
        };
        let plinth_h = match annex.kind {
            MacroAnnexKind::SupplyGranaryDepot => 0.16f32,
            _ => 0.12,
        };

        let root_id = commands
            .spawn((
                OverworldGroundSlab,
                RegionEntityScope(region),
                MacroCivicAnnexVis {
                    region,
                    kind: annex.kind,
                },
                Transform::IDENTITY,
                Visibility::Visible,
            ))
            .with_children(|root| {
                // 1. Grounded stone pavilion terrace strictly inside `footprint_box_mm()`
                let pad_mesh = meshes.add(tiled_box_mesh(w, plinth_h, d, 1.8));
                root.spawn((
                    Mesh3d(pad_mesh),
                    MeshMaterial3d(mats.plinth_stone.clone()),
                    Transform::from_xyz(cx, base_y + plinth_h * 0.5, cz),
                ));

                // 2. Pavilion timber structure & curved *Yingzao Fashi* tiled roof tailored to annex archetype
                let floor_y = base_y + plinth_h;
                let col_x = w * 0.5 - 0.24;
                let col_z = d * 0.5 - 0.24;
                match annex.kind {
                    MacroAnnexKind::SanitationWellPavilion => {
                        // Privacy enclosing back/side walls (`2.55 m`) with open south entry around `影壁`
                        let back_m = meshes.add(tiled_box_mesh(w - 0.24, 2.55, wall_t, 1.8));
                        root.spawn((
                            Mesh3d(back_m),
                            MeshMaterial3d(mats.wall_plaster.clone()),
                            Transform::from_xyz(cx, floor_y + 1.275, cz - col_z),
                        ));
                        for side in [-1.0f32, 1.0] {
                            let side_m = meshes.add(tiled_box_mesh(wall_t, 2.40, d * 0.62, 1.8));
                            root.spawn((
                                Mesh3d(side_m),
                                MeshMaterial3d(mats.wall_plaster.clone()),
                                Transform::from_xyz(
                                    cx + side * col_x,
                                    floor_y + 1.20,
                                    cz - d * 0.16,
                                ),
                            ));
                        }
                        for &(px, pz) in &[
                            (-col_x, -col_z),
                            (col_x, -col_z),
                            (-col_x, col_z),
                            (col_x, col_z),
                        ] {
                            root.spawn((
                                Mesh3d(cyl_m.clone()),
                                MeshMaterial3d(mats.timber_column.clone()),
                                Transform::from_xyz(cx + px, floor_y + eave_h * 0.5, cz + pz)
                                    .with_scale(Vec3::new(0.20, eave_h, 0.20)),
                            ));
                        }
                        root.spawn((Transform::from_xyz(cx, 0.0, cz), Visibility::Inherited))
                            .with_children(|rp| {
                                spawn_curved_song_roof(
                                    rp,
                                    meshes,
                                    &cube_m,
                                    mats.roof_tile.clone(),
                                    mats.timber_column.clone(),
                                    mats.wall_wainscot.clone(),
                                    mats.roof_ridge.clone(),
                                    mats.roof_finial.clone(),
                                    w + 0.72,
                                    d + 0.68,
                                    floor_y + eave_h,
                                    1.25,
                                    true,
                                );
                            });
                    }
                    MacroAnnexKind::SupplyGranaryDepot => {
                        // Open-air covered granary loading shed: sheltered masonry back wall + 4 columns + tie-beams
                        let back_m = meshes.add(tiled_box_mesh(w - 0.24, 2.25, wall_t, 1.8));
                        root.spawn((
                            Mesh3d(back_m),
                            MeshMaterial3d(mats.wall_wainscot.clone()),
                            Transform::from_xyz(cx, floor_y + 1.125, cz - col_z),
                        ));
                        for &(px, pz) in &[
                            (-col_x, -col_z),
                            (col_x, -col_z),
                            (-col_x, col_z),
                            (col_x, col_z),
                        ] {
                            root.spawn((
                                Mesh3d(cyl_m.clone()),
                                MeshMaterial3d(mats.timber_column.clone()),
                                Transform::from_xyz(cx + px, floor_y + eave_h * 0.5, cz + pz)
                                    .with_scale(Vec3::new(0.22, eave_h, 0.22)),
                            ));
                        }
                        root.spawn((Transform::from_xyz(cx, 0.0, cz), Visibility::Inherited))
                            .with_children(|rp| {
                                spawn_curved_song_roof(
                                    rp,
                                    meshes,
                                    &cube_m,
                                    mats.roof_tile.clone(),
                                    mats.timber_column.clone(),
                                    mats.wall_wainscot.clone(),
                                    mats.roof_ridge.clone(),
                                    mats.roof_finial.clone(),
                                    w + 0.80,
                                    d + 0.76,
                                    floor_y + eave_h,
                                    1.35,
                                    true,
                                );
                            });
                    }
                    MacroAnnexKind::LeisureTeaStage => {
                        // Open-front *Goulan* stage canopy sheltering rear half (`StorytellerStage`) while
                        // keeping front opera bench seating sunlit and unobstructed.
                        let backdrop_m = meshes.add(tiled_box_mesh(w * 0.76, 2.65, 0.16, 1.8));
                        root.spawn((
                            Mesh3d(backdrop_m),
                            MeshMaterial3d(mats.screen_panel.clone()),
                            Transform::from_xyz(cx, floor_y + 1.325, cz - col_z),
                        ));
                        for &(px, pz) in &[
                            (-col_x, -col_z),
                            (col_x, -col_z),
                            (-col_x, 0.10),
                            (col_x, 0.10),
                        ] {
                            root.spawn((
                                Mesh3d(cyl_m.clone()),
                                MeshMaterial3d(mats.timber_column.clone()),
                                Transform::from_xyz(cx + px, floor_y + eave_h * 0.5, cz + pz)
                                    .with_scale(Vec3::new(0.22, eave_h, 0.22)),
                            ));
                        }
                        let roof_d = d * 0.56;
                        let roof_cz = cz - d * 0.22;
                        root.spawn((Transform::from_xyz(cx, 0.0, roof_cz), Visibility::Inherited))
                            .with_children(|rp| {
                                spawn_curved_song_roof(
                                    rp,
                                    meshes,
                                    &cube_m,
                                    mats.roof_tile.clone(),
                                    mats.timber_column.clone(),
                                    mats.wall_wainscot.clone(),
                                    mats.roof_ridge.clone(),
                                    mats.roof_finial.clone(),
                                    w + 0.76,
                                    roof_d + 0.72,
                                    floor_y + eave_h,
                                    1.30,
                                    true,
                                );
                            });
                    }
                }

                // 3. Warm eave silk lantern + suspension cord hanging physically under the canopy beam
                let lantern_z = annex_lantern_z_m(annex.kind, cz, col_z);
                root.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(mats.door_frame.clone()),
                    Transform::from_xyz(cx, floor_y + eave_h - 0.19, lantern_z)
                        .with_scale(Vec3::new(0.024, 0.38, 0.024)),
                ));
                if let Some(t) = tex {
                    root.spawn((
                        WorldAssetRoot(t.glb_song_lantern.clone()),
                        Transform::from_xyz(cx, floor_y + eave_h - 0.42, lantern_z)
                            .with_scale(Vec3::splat(0.72)),
                    ));
                } else {
                    root.spawn((
                        Mesh3d(lantern_m.clone()),
                        MeshMaterial3d(mats.lamp_glow.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(cx, floor_y + eave_h - 0.38, lantern_z)
                            .with_scale(Vec3::new(1.0, 1.22, 1.0)),
                    ));
                }

                // 4. All curated exterior civic annex fixtures (`MacroAnnexProp`)
                for prop in &annex.props {
                    props_spawned += 1;
                    spawn_annex_prop(
                        root,
                        &cube_m,
                        &cyl_m,
                        mats,
                        tex,
                        street_props,
                        civic_fixtures,
                        region,
                        prop,
                        plinth_h,
                    );
                }
            })
            .id();
        root_entities.push(root_id);
    }

    MacroCivicAnnexSpawnSummary {
        region,
        annexes_spawned,
        props_spawned,
        root_entities,
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_annex_prop(
    root: &mut ChildSpawnerCommands,
    cube_m: &Handle<Mesh>,
    cyl_m: &Handle<Mesh>,
    mats: &MacroInteriorMaterials,
    tex: Option<&ProceduralTextures>,
    street_props: Option<&StreetPropAssets>,
    civic_fixtures: Option<&CivicFixtureAssets>,
    region: WorldRegionId,
    prop: &MacroAnnexProp,
    plinth_h: f32,
) {
    let px = m(prop.x_mm);
    let py = m(prop.y_mm) + plinth_h;
    let pz = m(prop.z_mm);
    let rot = sim_yaw_quat(prop.yaw_u16);

    if let Some(cf) = civic_fixtures
        && is_civic_fixture_prop(prop.kind)
    {
        root.spawn((
            MacroCivicAnnexPropVis {
                region,
                kind: prop.kind,
            },
            Transform::from_xyz(px, py, pz).with_rotation(rot),
            Visibility::Inherited,
        ))
        .with_children(|p| {
            let _ = spawn_civic_fixture_prop(p, prop.kind, cf);
        });
        return;
    }

    if let Some(sp) = street_props
        && crate::tomb_render::uses_sculpted_street_prop(prop.kind)
    {
        root.spawn((
            MacroCivicAnnexPropVis {
                region,
                kind: prop.kind,
            },
            Transform::from_xyz(px, py, pz).with_rotation(rot),
            Visibility::Inherited,
        ))
        .with_children(|p| match prop.kind {
            PropKind::WaterCistern => spawn_water_cistern(p, sp),
            PropKind::OilPressVat => spawn_oil_press_vat(p, sp),
            PropKind::CargoBale => spawn_cargo_cask(p, sp),
            _ => {}
        });
        return;
    }

    if let Some(t) = tex
        && let Some((glb, sc)) = prop_glb_for(t, prop.kind)
    {
        root.spawn((
            MacroCivicAnnexPropVis {
                region,
                kind: prop.kind,
            },
            WorldAssetRoot(glb),
            Transform::from_xyz(px, py, pz)
                .with_rotation(rot)
                .with_scale(Vec3::splat(sc)),
            Visibility::Inherited,
        ));
        return;
    }

    let r = (m(prop.kind.radius_mm()) * 1.4).max(0.55);
    root.spawn((
        MacroCivicAnnexPropVis {
            region,
            kind: prop.kind,
        },
        Transform::from_xyz(px, py, pz).with_rotation(rot),
        Visibility::Inherited,
    ))
    .with_children(|p| {
        spawn_fallback_prop_mesh(p, cube_m, cyl_m, mats, prop.kind, r, r);
    });
}

#[allow(clippy::too_many_arguments)]
fn spawn_interior_prop(
    root: &mut ChildSpawnerCommands,
    cube_m: &Handle<Mesh>,
    cyl_m: &Handle<Mesh>,
    mats: &MacroInteriorMaterials,
    tex: Option<&ProceduralTextures>,
    street_props: Option<&StreetPropAssets>,
    civic_fixtures: Option<&CivicFixtureAssets>,
    region: WorldRegionId,
    prop: &InteriorPropPlacement,
) {
    let px = m(prop.x_mm);
    let py = m(prop.y_mm);
    let pz = m(prop.z_mm);
    let rot = sim_yaw_quat(prop.yaw_u16);
    let w = (m(prop.half_w_mm) * 2.0).max(0.32);
    let d = (m(prop.half_d_mm) * 2.0).max(0.32);

    // Wave-7: Route all 8 living-world civic fixtures (`PropKind 48..55`) to sculpted PBR assemblies!
    if let Some(cf) = civic_fixtures
        && is_civic_fixture_prop(prop.kind)
    {
        root.spawn((
            MacroCutawayPropVis {
                region,
                prop_id: prop.prop_id,
                kind: prop.kind,
            },
            Transform::from_xyz(px, py, pz).with_rotation(rot),
            Visibility::Inherited,
        ))
        .with_children(|p| {
            let _ = spawn_civic_fixture_prop(p, prop.kind, cf);
        });
        return;
    }

    // A3: Route cistern/oil-vat/cargo-bale to sculpted multi-part `world_street_props` assemblies!
    if let Some(sp) = street_props
        && crate::tomb_render::uses_sculpted_street_prop(prop.kind)
    {
        root.spawn((
            MacroCutawayPropVis {
                region,
                prop_id: prop.prop_id,
                kind: prop.kind,
            },
            Transform::from_xyz(px, py, pz).with_rotation(rot),
            Visibility::Inherited,
        ))
        .with_children(|p| match prop.kind {
            PropKind::WaterCistern => spawn_water_cistern(p, sp),
            PropKind::OilPressVat => spawn_oil_press_vat(p, sp),
            PropKind::CargoBale => spawn_cargo_cask(p, sp),
            _ => {}
        });
        return;
    }

    if let Some(t) = tex
        && let Some((glb, sc)) = prop_glb_for(t, prop.kind)
    {
        root.spawn((
            MacroCutawayPropVis {
                region,
                prop_id: prop.prop_id,
                kind: prop.kind,
            },
            WorldAssetRoot(glb),
            Transform::from_xyz(px, py, pz)
                .with_rotation(rot)
                .with_scale(Vec3::splat(sc)),
            Visibility::Inherited,
        ));
        return;
    }

    // Crafted Song joinery multi-part fallback sized exactly to `(2 * half_w_mm, h, 2 * half_d_mm)`.
    root.spawn((
        MacroCutawayPropVis {
            region,
            prop_id: prop.prop_id,
            kind: prop.kind,
        },
        Transform::from_xyz(px, py, pz).with_rotation(rot),
        Visibility::Inherited,
    ))
    .with_children(|p| {
        spawn_fallback_prop_mesh(p, cube_m, cyl_m, mats, prop.kind, w, d);
    });
}

fn spawn_fallback_prop_mesh(
    p: &mut ChildSpawnerCommands,
    cube_m: &Handle<Mesh>,
    cyl_m: &Handle<Mesh>,
    mats: &MacroInteriorMaterials,
    kind: PropKind,
    w: f32,
    d: f32,
) {
    match kind {
        PropKind::InkScreen => {
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mats.door_frame.clone()),
                Transform::from_xyz(0.0, 0.96, 0.0).with_scale(Vec3::new(w, 1.92, d.min(0.14))),
            ));
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mats.screen_panel.clone()),
                Transform::from_xyz(0.0, 1.00, 0.0).with_scale(Vec3::new(
                    (w - 0.14).max(0.24),
                    1.62,
                    d.min(0.16) + 0.02,
                )),
            ));
        }
        PropKind::ServingCounter
        | PropKind::StallTable
        | PropKind::TeaTable
        | PropKind::BanquetTable => {
            let h = if matches!(kind, PropKind::ServingCounter) {
                0.96
            } else {
                0.78
            };
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mats.prop_wood.clone()),
                Transform::from_xyz(0.0, h - 0.05, 0.0).with_scale(Vec3::new(w, 0.10, d)),
            ));
            for &(sx, sz) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                p.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(mats.wall_wainscot.clone()),
                    Transform::from_xyz(sx * (w * 0.42), (h - 0.10) * 0.5, sz * (d * 0.42))
                        .with_scale(Vec3::new(0.09, h - 0.10, 0.09)),
                ));
            }
        }
        PropKind::BronzeBrazier
        | PropKind::IncenseCenser
        | PropKind::AlchemyFurnace
        | PropKind::WashBasinStand => {
            p.spawn((
                Mesh3d(cyl_m.clone()),
                MeshMaterial3d(mats.prop_bronze.clone()),
                Transform::from_xyz(0.0, 0.48, 0.0).with_scale(Vec3::new(w * 0.85, 0.96, d * 0.85)),
            ));
        }
        PropKind::WineJar | PropKind::WineVat | PropKind::AmphoraCluster => {
            p.spawn((
                Mesh3d(cyl_m.clone()),
                MeshMaterial3d(mats.prop_ceramic.clone()),
                Transform::from_xyz(0.0, 0.46, 0.0).with_scale(Vec3::new(w * 0.80, 0.92, d * 0.80)),
            ));
        }
        PropKind::JadeDisplayPedestal
        | PropKind::StoneStupaBrazier
        | PropKind::StoneLantern
        | PropKind::StoneWell
        | PropKind::WatermillStone => {
            p.spawn((
                Mesh3d(cyl_m.clone()),
                MeshMaterial3d(mats.prop_stone.clone()),
                Transform::from_xyz(0.0, 0.46, 0.0).with_scale(Vec3::new(w * 0.86, 0.92, d * 0.86)),
            ));
        }
        _ => {
            let h = match kind {
                PropKind::ScrollBookshelf
                | PropKind::ApothecaryCabinet
                | PropKind::WeaponRack
                | PropKind::TimberLatrineStall => 1.85,
                PropKind::ClothBoltRack => 1.56,
                PropKind::WoodBench | PropKind::TheaterBenchRow => 0.52,
                PropKind::InnBed => 0.64,
                PropKind::BathSteamTub => 0.82,
                PropKind::GranarySackStack => 0.98,
                PropKind::NightsoilWaterYoke => 0.78,
                _ => 0.92,
            };
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mats.prop_wood.clone()),
                Transform::from_xyz(0.0, h * 0.5, 0.0).with_scale(Vec3::new(w, h, d)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a3_cutaway_interiors_route_cistern_vat_and_cask_to_sculpted_street_props() {
        assert!(crate::tomb_render::uses_sculpted_street_prop(
            PropKind::WaterCistern
        ));
        assert!(crate::tomb_render::uses_sculpted_street_prop(
            PropKind::OilPressVat
        ));
        assert!(crate::tomb_render::uses_sculpted_street_prop(
            PropKind::CargoBale
        ));

        // Verify all 18 outer macro cities spawn cleanly and cover every cutaway room/prop
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            MacroInteriorMaterials::headless_default(&mut materials)
        };
        let mut cities = 0usize;
        let mut total_props = 0usize;
        for region in WorldRegionId::ALL {
            let Some(spec) = build_macro_city_interior(region) else {
                continue;
            };
            cities += 1;
            let sum = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let s = {
                    let mut commands = Commands::new(&mut q, world);
                    spawn_macro_city_interior_spec(&spec, &mut commands, &mut meshes, &mats, None)
                };
                q.apply(world);
                s
            });
            assert_eq!(sum.props_spawned, spec.props.len());
            total_props += sum.props_spawned;
            world.despawn(sum.root_entity);
        }
        assert_eq!(cities, 18);
        assert!(total_props >= 200);
    }

    #[test]
    fn w7_macro_civic_annexes_spawn_and_evict_cleanly_across_all_18_outer_cities() {
        use crate::macro_streaming::{MAX_RESIDENT_MACROS, MacroRegionLruCache};

        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let (mats, civic_fixtures) =
            world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
                (
                    MacroInteriorMaterials::headless_default(&mut materials),
                    CivicFixtureAssets::headless_default(&mut meshes, &mut materials),
                )
            });

        let mut lru = MacroRegionLruCache::default();
        let mut cities_rendered = 0usize;
        let mut total_annexes = 0usize;
        let mut total_props = 0usize;

        for region in WorldRegionId::ALL {
            let annexes = build_macro_civic_annexes_for_region(region);
            if !region.is_continent_macro() {
                assert!(
                    annexes.is_empty(),
                    "core hub {region:?} must not emit outer macro civic annexes"
                );
                continue;
            }
            assert_eq!(
                annexes.len(),
                3,
                "{region:?} must emit all 3 civic annexes (Sanitation, Granary, Theater)"
            );
            cities_rendered += 1;

            let (to_spawn, to_evict) = lru.ensure_region(region);
            assert_eq!(to_spawn, Some(region));
            if let Some(evicted) = to_evict {
                let to_despawn: Vec<Entity> = world
                    .query::<(Entity, &RegionEntityScope)>()
                    .iter(&world)
                    .filter_map(|(e, sc)| (sc.0 == evicted).then_some(e))
                    .collect();
                assert_eq!(
                    to_despawn.len(),
                    3,
                    "evicting {evicted:?} must match exactly its 3 RegionEntityScope annex roots"
                );
                for ent in to_despawn {
                    world.despawn(ent);
                }
            }

            let sum = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let s = {
                    let mut commands = Commands::new(&mut q, world);
                    spawn_macro_civic_annexes_spec(
                        region,
                        &annexes,
                        &mut commands,
                        &mut meshes,
                        &mats,
                        None,
                        None,
                        Some(&civic_fixtures),
                    )
                };
                q.apply(world);
                s
            });
            assert_eq!(sum.region, region);
            assert_eq!(sum.annexes_spawned, 3);
            assert_eq!(sum.root_entities.len(), 3);
            for annex in &annexes {
                if annex.kind == MacroAnnexKind::LeisureTeaStage {
                    let cz = m(annex.center_z_mm);
                    let d = (m(annex.half_d_mm) * 2.0).max(3.6);
                    let col_z = d * 0.5 - 0.24;
                    let roof_front_edge_z = cz - d * 0.22 + (d * 0.56 + 0.72) * 0.5;
                    let lantern_z = annex_lantern_z_m(annex.kind, cz, col_z);
                    assert!(
                        lantern_z <= roof_front_edge_z - 0.25,
                        "LeisureTeaStage lantern (z={lantern_z:.2}) must hang physically under canopy front edge ({roof_front_edge_z:.2})"
                    );
                }
            }
            let expected_props: usize = annexes.iter().map(|a| a.props.len()).sum();
            assert_eq!(sum.props_spawned, expected_props);
            total_annexes += sum.annexes_spawned;
            total_props += sum.props_spawned;

            // Live resident annex roots strictly obey `<= MAX_RESIDENT_MACROS * 3` (`<= 9`)!
            let live_annexes = world.query::<&MacroCivicAnnexVis>().iter(&world).count();
            assert_eq!(
                live_annexes,
                lru.resident_count() * 3,
                "live civic annexes must strictly match resident LRU count ({} * 3)",
                lru.resident_count()
            );
            assert!(live_annexes <= MAX_RESIDENT_MACROS * 3);

            // Verify all civic fixture props in this city spawned as sculpted multi-part assemblies
            let region_props: Vec<PropKind> = world
                .query::<&MacroCivicAnnexPropVis>()
                .iter(&world)
                .filter_map(|p| (p.region == region).then_some(p.kind))
                .collect();
            assert_eq!(region_props.len(), expected_props);
            assert!(region_props.contains(&PropKind::TimberLatrineStall));
            assert!(region_props.contains(&PropKind::WashBasinStand));
            assert!(region_props.contains(&PropKind::NightsoilWaterYoke));
            assert!(region_props.contains(&PropKind::GranarySackStack));
            assert!(region_props.contains(&PropKind::TheaterBenchRow));
        }

        assert_eq!(cities_rendered, 18);
        assert_eq!(total_annexes, 54);
        assert_eq!(total_props, 18 * (6 + 5 + 5));

        // Final full cleanup leaves 0 leaked annex or prop entities
        let remaining: Vec<Entity> = world
            .query::<(Entity, &RegionEntityScope)>()
            .iter(&world)
            .map(|(e, _)| e)
            .collect();
        for ent in remaining {
            world.despawn(ent);
        }
        assert_eq!(world.query::<&MacroCivicAnnexVis>().iter(&world).count(), 0);
        assert_eq!(
            world
                .query::<&MacroCivicAnnexPropVis>()
                .iter(&world)
                .count(),
            0
        );
    }

    #[test]
    fn w8_ody_v1_v13_macro_interiors_spawn_archviz_ceilings_and_skip_duplicate_lantern_spheres() {
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            MacroInteriorMaterials::headless_default(&mut materials)
        };

        // 1. All 18 outer macro cities spawn one `ArchVizCeiling` soffit per cutaway room (`ODY-V13`)
        //    starting `Visibility::Hidden` so IsometricOrtho stays open while Horizon Chase seals sky slits.
        let interiors = jianghu_world::build_all_macro_city_interiors();
        assert_eq!(interiors.len(), 18);
        for spec in &interiors {
            let summary = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let s = {
                    let mut commands = Commands::new(&mut q, world);
                    spawn_macro_city_interior_spec(spec, &mut commands, &mut meshes, &mats, None)
                };
                q.apply(world);
                s
            });
            let ceil_vis: Vec<(u8, Visibility)> = world
                .query::<(
                    &crate::world_render::ArchVizCeiling,
                    &MacroCutawayCeilingVis,
                    &Visibility,
                )>()
                .iter(&world)
                .filter(|(_, c, _)| c.region == spec.region)
                .map(|(_, c, &v)| (c.room_id, v))
                .collect();
            assert_eq!(
                ceil_vis.len(),
                spec.rooms.len(),
                "{:?} must spawn an ArchVizCeiling slab for every cutaway room",
                spec.region
            );
            assert!(
                ceil_vis.iter().all(|(_, v)| *v == Visibility::Hidden),
                "{:?} ArchVizCeiling slabs must start Hidden for IsometricOrtho cutaway",
                spec.region
            );
            world.despawn(summary.root_entity);
        }

        // 2. ODY-V1: When a macro room already has a sculpted `PropKind::HangingLantern` prop,
        //    `MacroCutawayLampVis` keeps its warm `PointLight` but skips the fallback yellow sphere mesh!
        let mut spec = interiors[0].clone();
        let target_room = spec.rooms[0].room_id;
        spec.props.push(InteriorPropPlacement {
            prop_id: 999,
            room_id: target_room,
            kind: PropKind::HangingLantern,
            x_mm: (spec.rooms[0].min_x_mm + spec.rooms[0].max_x_mm) / 2,
            y_mm: spec.rooms[0].floor_y_mm + 2_600,
            z_mm: (spec.rooms[0].min_z_mm + spec.rooms[0].max_z_mm) / 2,
            half_w_mm: 240,
            half_d_mm: 240,
            yaw_u16: 0,
            is_solid: false,
            label_zh: "悬丝灯笼".to_string(),
            label_en: "Sculpted Hanging Lantern".to_string(),
        });
        assert!(macro_room_has_hanging_lantern(&spec, target_room));
        let summary = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let mut q = bevy::ecs::world::CommandQueue::default();
            let s = {
                let mut commands = Commands::new(&mut q, world);
                spawn_macro_city_interior_spec(&spec, &mut commands, &mut meshes, &mats, None)
            };
            q.apply(world);
            s
        });
        let lamp_entities: Vec<Entity> = world
            .query::<(Entity, &MacroCutawayLampVis)>()
            .iter(&world)
            .filter(|(_, l)| l.room_id == target_room)
            .map(|(e, _)| e)
            .collect();
        assert!(!lamp_entities.is_empty());
        for lamp_ent in lamp_entities {
            let kids: Vec<Entity> = world
                .get::<Children>(lamp_ent)
                .expect("lamp children")
                .iter()
                .collect();
            let mesh_children = kids
                .iter()
                .filter(|&&c| world.get::<Mesh3d>(c).is_some())
                .count();
            let light_children = kids
                .iter()
                .filter(|&&c| world.get::<PointLight>(c).is_some())
                .count();
            assert_eq!(
                mesh_children, 0,
                "room with HangingLantern prop must spawn 0 fallback yellow sphere meshes"
            );
            assert_eq!(
                light_children, 1,
                "room with HangingLantern prop must retain its warm interior PointLight pool"
            );
        }
        world.despawn(summary.root_entity);
    }

    #[test]
    fn w12_all_18_outer_cities_spawn_granite_courtyard_planters_preserving_prop_parity() {
        assert!((PLANTER_CURB_HEIGHT_M - 0.42).abs() < 1e-4);
        assert!((PLANTER_CURB_THICKNESS_M - 0.16).abs() < 1e-4);
        assert!((PLANTER_COPING_LIP_HEIGHT_M - 0.04).abs() < 1e-4);
        assert!((PLANTER_SOIL_ELEVATION_M - 0.30).abs() < 1e-4);
        const {
            assert!(PLANTER_MIN_FLORA_INSET_M >= 0.28 - 1e-4);
        }
        // Verify EW coping butts flush against NS coping inner face (0.000 m overlap, zero 4-corner Z-fight!)
        let sample_hd = 0.90f32;
        let ns_inner_z = sample_hd - PLANTER_CURB_THICKNESS_M - 0.025;
        let ew_half_z = (sample_hd * 2.0 - PLANTER_CURB_THICKNESS_M * 2.0 - 0.05) * 0.5;
        assert!(
            (ew_half_z - ns_inner_z).abs() < 1e-5,
            "EW coping half-Z ({ew_half_z:.4}) must butt flush with NS coping inner face ({ns_inner_z:.4})"
        );

        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mats = MacroInteriorMaterials::headless_default(&mut materials);

        let mut total_planters = 0usize;
        for desc in &jianghu_world::EXPANSION_MACRO_DESCRIPTORS {
            let reg = desc.world_region.expect("outer macro region");
            let spec = build_macro_city_interior(reg).expect("M102 interior");
            assert!(
                !spec.courtyard_planters.is_empty(),
                "{reg:?} must export W12-B CourtyardPlanterBed entries"
            );
            let mut q = bevy::ecs::world::CommandQueue::default();
            let summary = {
                let mut commands = Commands::new(&mut q, &world);
                spawn_macro_city_interior_spec(&spec, &mut commands, &mut meshes, &mats, None)
            };
            q.apply(&mut world);
            assert_eq!(
                summary.props_spawned,
                spec.props.len(),
                "{reg:?} planters must NOT disturb M102 props_spawned == spec.props.len() parity"
            );
            let spawned_planters = world
                .query::<&MacroCutawayPlanterVis>()
                .iter(&world)
                .filter(|p| p.region == reg)
                .count();
            assert_eq!(
                spawned_planters,
                spec.courtyard_planters.len(),
                "{reg:?} must spawn every CourtyardPlanterBed"
            );
            total_planters += spawned_planters;
            world.despawn(summary.root_entity);
        }
        assert!(
            total_planters >= 36,
            "all 18 outer macro cities must spawn dressed granite courtyard planters (total={total_planters})"
        );
    }

    #[test]
    fn w13_north_roof_frieze_clears_wall_cap_and_tree_wells_have_flush_coping() {
        // 1. North cornice beam top (+Y) sits >= 22 mm above white plaster wall top (+Y), while
        //    the curved Song roof bracket frieze bottom (-Y = base_y - 0.16) seats FLUSH atop the
        //    cornice beam (`0.000 m` floating daylight slit, zero `+Y/+Y` coplanar Z-fight!).
        const {
            assert!(NORTH_CORNICE_CAP_OFFSET_M >= 0.022);
        }
        let frieze_bottom_offset = NORTH_ROOF_BASE_OFFSET_M - 0.16;
        assert!(
            frieze_bottom_offset >= 0.022,
            "roof bracket frieze bottom ({frieze_bottom_offset:.4} m) must clear plaster wall top by >= 22 mm"
        );
        assert!(
            (frieze_bottom_offset - NORTH_CORNICE_CAP_OFFSET_M).abs() < 1e-5,
            "roof bracket frieze bottom ({frieze_bottom_offset:.4} m) must seat flush onto cornice top ({:.4} m) with 0 mm floating gap",
            NORTH_CORNICE_CAP_OFFSET_M
        );

        // 2. Tree-well EW coping butts flush against NS coping inner face (`0.000 m` 4-corner overlap!).
        let sample_hd = 1.28f32;
        let ns_inner_z = sample_hd - TREE_WELL_CURB_THICKNESS_M - TREE_WELL_COPING_OVERHANG_M * 0.5;
        let ew_half_z =
            (sample_hd * 2.0 - TREE_WELL_CURB_THICKNESS_M * 2.0 - TREE_WELL_COPING_OVERHANG_M)
                * 0.5;
        assert!(
            (ew_half_z - ns_inner_z).abs() < 1e-5,
            "tree-well EW coping half-Z ({ew_half_z:.5}) must butt flush with NS inner face ({ns_inner_z:.5})"
        );

        // 3. Headless spawn of Jingdezhen M102 interior verifies:
        //    - `MacroTreeWellPlanterVis` spawned at `(-28, 8)` -> `(3572.0, 4.6, 2408.0)`
        //    - All tree-well mesh children carry `NotShadowCaster`
        //    - `props_spawned == spec.props.len()` and `MacroCutawayPlanterVis == spec.courtyard_planters.len()`
        //    - ZERO direct children of `summary.root_entity` use `Visibility::Visible`!
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mats = MacroInteriorMaterials::headless_default(&mut materials);

        let reg = WorldRegionId::JingdezhenKiln;
        let spec = build_macro_city_interior(reg).expect("Jingdezhen M102 interior");
        let mut q = bevy::ecs::world::CommandQueue::default();
        let summary = {
            let mut commands = Commands::new(&mut q, &world);
            spawn_macro_city_interior_spec(&spec, &mut commands, &mut meshes, &mats, None)
        };
        q.apply(&mut world);

        assert_eq!(summary.props_spawned, spec.props.len());
        let courtyard_planters = world
            .query::<&MacroCutawayPlanterVis>()
            .iter(&world)
            .filter(|p| p.region == reg)
            .count();
        assert_eq!(courtyard_planters, spec.courtyard_planters.len());

        let tree_wells: Vec<(Entity, Vec3)> = world
            .query::<(Entity, &MacroTreeWellPlanterVis, &Transform)>()
            .iter(&world)
            .filter(|(_, w, _)| w.region == reg)
            .map(|(e, _, tf)| (e, tf.translation))
            .collect();
        assert!(
            tree_wells
                .iter()
                .any(|(_, p)| (p.x - 3_572.0).abs() < 1e-3 && (p.z - 2_408.0).abs() < 1e-3),
            "Jingdezhen (-28, 8) bamboo grove must have a spawned MacroTreeWellPlanterVis"
        );
        for &(well_ent, _) in &tree_wells {
            let kids: Vec<Entity> = world
                .get::<Children>(well_ent)
                .expect("tree-well mesh children")
                .iter()
                .collect();
            assert_eq!(
                kids.len(),
                9,
                "4 walls + 4 flush copings + 1 soil bed = 9 parts"
            );
            for kid in kids {
                assert!(
                    world.entity(kid).contains::<NotShadowCaster>(),
                    "tree-well part must carry NotShadowCaster"
                );
            }
        }

        let root_children: Vec<Entity> = world
            .get::<Children>(summary.root_entity)
            .expect("M102 root children")
            .iter()
            .collect();
        for child in root_children {
            if let Some(vis) = world.get::<Visibility>(child) {
                assert_ne!(
                    *vis,
                    Visibility::Visible,
                    "M102 child entity must use Visibility::Inherited (or Hidden), never Visibility::Visible!"
                );
            }
        }
        world.despawn(summary.root_entity);
    }
}
