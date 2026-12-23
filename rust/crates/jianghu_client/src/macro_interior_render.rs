//! M102 Live 3D Cutaway Interior Renderer for ALL 18 Outer Macro Cities (`R14–R31`).
//!
//! Consumes `jianghu_world::build_macro_city_interior(region)` inside `macro_streaming.rs`
//! whenever an outer continent macro region enters GPU residency (`<= 3/3` LRU budget),
//! spawning walkable Northern Song *Yingzao Fashi* cutaway rooms, segmented timber-plaster
//! walls with exact doorway cutouts, lacquered doorway lintels/jambs, closed-soffit 4-rafter
//! north cutaway eaves, grounded sculpted props, and warm interior lantern pools under a single
//! `RegionEntityScope(region)` root so LRU eviction cleanly despawns 100% of entities.

use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_world::{
    CutawayDoorway, CutawayRoomRole, CutawayRoomSpec, DoorwayWallAxis, FLAGSHIP_PLINTH_MM,
    FloorStyle, InteriorPropPlacement, MacroAnnexKind, MacroAnnexProp, MacroCityInterior,
    MacroCivicAnnex, PropKind, WALL_THICKNESS_MM, WorldRegionId, build_macro_city_interior,
    build_macro_civic_annexes_for_region,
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

/// Marker on each spawned cutaway wall segment.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroCutawayWallVis {
    pub region: WorldRegionId,
    pub room_id: u8,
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
}

impl MacroInteriorMaterials {
    /// Builds full KTX2/fallback PBR materials from live `ProceduralTextures`.
    pub fn from_textures(
        tex: &ProceduralTextures,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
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
            floor_celadon: tex.celadon_glaze.to_material(
                materials,
                Color::srgb(0.62, 0.72, 0.68),
                0.48,
                0.06,
            ),
            floor_stone: tex.quarry_tile.to_material(
                materials,
                Color::srgb(0.62, 0.60, 0.56),
                0.76,
                0.04,
            ),
            wall_plaster: tex.weathered_plaster.to_material(
                materials,
                Color::srgb(0.84, 0.80, 0.72),
                0.88,
                0.02,
            ),
            wall_wainscot: tex.aged_wood.to_material(
                materials,
                Color::srgb(0.38, 0.25, 0.17),
                0.64,
                0.04,
            ),
            timber_column: tex.oak_timber.to_material(
                materials,
                Color::srgb(0.46, 0.17, 0.12),
                0.52,
                0.05,
            ),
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
            roof_finial: tex.brass.to_material(
                materials,
                Color::srgb(0.76, 0.58, 0.28),
                0.36,
                0.68,
            ),
            lamp_glow: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.82, 0.50),
                base_color_texture: Some(tex.lantern_paper.clone()),
                emissive: LinearRgba::new(2.2, 1.35, 0.48, 1.0),
                perceptual_roughness: 0.78,
                ..default()
            }),
            screen_panel: materials.add(StandardMaterial {
                base_color: Color::srgb(0.90, 0.86, 0.76),
                base_color_texture: Some(tex.ink_screen.clone()),
                perceptual_roughness: 0.82,
                ..default()
            }),
            prop_wood: tex.oak_timber.to_material(
                materials,
                Color::srgb(0.46, 0.30, 0.19),
                0.58,
                0.04,
            ),
            prop_bronze: tex.brass.to_material(
                materials,
                Color::srgb(0.58, 0.48, 0.30),
                0.38,
                0.72,
            ),
            prop_ceramic: tex.celadon_glaze.to_material(
                materials,
                Color::srgb(0.64, 0.74, 0.70),
                0.34,
                0.06,
            ),
            prop_stone: tex.limestone.to_material(
                materials,
                Color::srgb(0.64, 0.63, 0.60),
                0.80,
                0.04,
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
    let lamp_y = m(room.floor_y_mm + room.ceiling_mm) - 0.58;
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
                            root.spawn((
                                MacroCutawayWallVis {
                                    region,
                                    room_id: room.room_id,
                                },
                                Mesh3d(tm),
                                MeshMaterial3d(mats.wall_plaster.clone()),
                                Transform::from_xyz(tcx, floor_y + m(oh) + transom_h * 0.5, wall_z),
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
                                root.spawn((
                                    MacroCutawayWallVis {
                                        region,
                                        room_id: room.room_id,
                                    },
                                    Mesh3d(tm),
                                    MeshMaterial3d(mats.wall_plaster.clone()),
                                    Transform::from_xyz(
                                        tcx,
                                        floor_y + m(oh) + transom_h * 0.5,
                                        wall_z,
                                    ),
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
                            root.spawn((
                                MacroCutawayWallVis {
                                    region,
                                    room_id: room.room_id,
                                },
                                Mesh3d(tm),
                                MeshMaterial3d(mats.wall_plaster.clone()),
                                Transform::from_xyz(wall_x, floor_y + m(oh) + transom_h * 0.5, tcz),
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
                            root.spawn((
                                MacroCutawayWallVis {
                                    region,
                                    room_id: room.room_id,
                                },
                                Mesh3d(tm),
                                MeshMaterial3d(mats.wall_plaster.clone()),
                                Transform::from_xyz(wall_x, floor_y + m(oh) + transom_h * 0.5, tcz),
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
                // North cornice beam
                root.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(mats.timber_column.clone()),
                    Transform::from_xyz(rcx, floor_y + ceil_h - 0.12, rz0 - wall_t * 0.5)
                        .with_scale(Vec3::new(rw + wall_t * 2.0, 0.24, wall_t + 0.08)),
                ));

                // Warm interior hanging silk lanterns + warm PointLight pools (`>= 2` per room)
                for lamp_pos in room_lamp_positions(room) {
                    lamps_spawned += 1;
                    root.spawn((
                        MacroCutawayLampVis {
                            region,
                            room_id: room.room_id,
                        },
                        Transform::from_translation(lamp_pos),
                        Visibility::Visible,
                    ))
                    .with_children(|lamp| {
                        // Suspension cord to roof tie-beam
                        lamp.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.door_frame.clone()),
                            Transform::from_xyz(0.0, 0.30, 0.0)
                                .with_scale(Vec3::new(0.025, 0.56, 0.025)),
                        ));
                        // Warm paper lantern globe
                        lamp.spawn((
                            Mesh3d(lantern_m.clone()),
                            MeshMaterial3d(mats.lamp_glow.clone()),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::new(1.0, 1.24, 1.0)),
                        ));
                        // Warm amber interior pool lighting walls & props richly
                        lamp.spawn((
                            PointLight {
                                color: Color::srgb(1.0, 0.74, 0.40),
                                intensity: 32_000.0,
                                range: 13.5,
                                shadow_maps_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.0, -0.18, 0.0),
                        ));
                    });
                }
            }

            // 3. Framed cutaway doorways (`门框 / 门楣 / 门槛`) honoring exact `width_mm` & `height_mm`.
            for dw in &spec.doorways {
                doorways_spawned += 1;
                spawn_doorway_frame(root, &cube_m, mats, region, dw);
            }

            // 4. North cutaway closed-soffit 4-rafter Northern Song eaves collar (uses `foliage_arch::tiles`!)
            //    Covers only the rear North strip so isometric camera maintains unobstructed cutaway sightlines.
            let eave_depth = (fp_d * 0.34).clamp(2.8, 4.4);
            let eave_cz = fp_min_z + eave_depth * 0.42;
            root.spawn((
                Transform::from_xyz(fp_cx, 0.0, eave_cz),
                Visibility::Visible,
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
                    max_roof_y,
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
        let wainscot_h = 0.88f32;
        let upper_h = sy - wainscot_h;
        let wm = meshes.add(tiled_box_mesh(sx, wainscot_h, sz, 1.6));
        root.spawn((
            MacroCutawayWallVis { region, room_id },
            Mesh3d(wm),
            MeshMaterial3d(mats.wall_wainscot.clone()),
            Transform::from_xyz(
                base_center.x,
                base_center.y + wainscot_h * 0.5,
                base_center.z,
            ),
        ));
        let um = meshes.add(tiled_box_mesh(sx, upper_h, sz, 2.0));
        root.spawn((
            Mesh3d(um),
            MeshMaterial3d(mats.wall_plaster.clone()),
            Transform::from_xyz(
                base_center.x,
                base_center.y + wainscot_h + upper_h * 0.5,
                base_center.z,
            ),
        ));
    } else {
        let wm = meshes.add(tiled_box_mesh(sx, sy, sz, 1.6));
        root.spawn((
            MacroCutawayWallVis { region, room_id },
            Mesh3d(wm),
            MeshMaterial3d(mats.wall_wainscot.clone()),
            Transform::from_xyz(base_center.x, base_center.y + sy * 0.5, base_center.z),
        ));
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
        Visibility::Visible,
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
                        root.spawn((Transform::from_xyz(cx, 0.0, cz), Visibility::Visible))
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
                        root.spawn((Transform::from_xyz(cx, 0.0, cz), Visibility::Visible))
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
                        root.spawn((Transform::from_xyz(cx, 0.0, roof_cz), Visibility::Visible))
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
                root.spawn((
                    Mesh3d(lantern_m.clone()),
                    MeshMaterial3d(mats.lamp_glow.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(cx, floor_y + eave_h - 0.38, lantern_z)
                        .with_scale(Vec3::new(1.0, 1.22, 1.0)),
                ));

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
            Visibility::Visible,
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
            Visibility::Visible,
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
            Visibility::Visible,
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
        Visibility::Visible,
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
            Visibility::Visible,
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
            Visibility::Visible,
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
            Visibility::Visible,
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
        Visibility::Visible,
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
}
