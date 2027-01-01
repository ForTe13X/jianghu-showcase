//! Ground marks have two different owners. The simulation stores the current
//! floors and reacting pools. Only the renderer remembers recent impact events.
//! GPU slots are rebuilt from those sources, never used to infer what is alive.
use super::{MAX_POM_DECALS, PomDecalRecord, m, pack_pom_decals_bytes};
use crate::vfx::GroundArea;
use bevy::render::storage::ShaderBuffer;
use jianghu_sim::{DecalKind, FloorDecal, SimSubstancePool, SimWorld, SubstancePoolKind};
use std::{collections::VecDeque, f32::consts::TAU};

const IMPACT_TICKS: u64 = 12 * 60;

pub(super) struct DecalBatch {
    records: Vec<PomDecalRecord>,
    impacts: VecDeque<(u64, PomDecalRecord)>,
    tick: u64,
    len: usize,
    dirty: bool,
}

impl DecalBatch {
    pub fn new() -> Self {
        Self {
            records: vec![PomDecalRecord::default(); MAX_POM_DECALS],
            impacts: VecDeque::with_capacity(MAX_POM_DECALS),
            tick: 0,
            len: 0,
            dirty: false,
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        pack_pom_decals_bytes(&self.records)
    }

    pub fn active(&self) -> u32 {
        self.len as u32
    }

    pub fn clear_impacts(&mut self) {
        self.impacts.clear();
    }

    pub fn begin(&mut self, tick: u64) {
        if tick < self.tick {
            self.impacts.clear();
        }
        self.tick = tick;
        while self
            .impacts
            .front()
            .is_some_and(|(born, _)| tick - born >= IMPACT_TICKS)
        {
            self.impacts.pop_front();
        }
    }

    pub fn impact(&mut self, record: PomDecalRecord) {
        if self.impacts.len() == MAX_POM_DECALS {
            self.impacts.pop_front();
        }
        self.impacts.push_back((self.tick, record));
    }

    pub fn project(&mut self, sim: &SimWorld) {
        // Active hazards always fit. Under pressure share the remaining space
        // between the newest persistent marks and the newest impact events.
        // Draw pools last so the shader's per-slot depth bias puts them on top.
        let pools = sim
            .substance_pools
            .iter()
            .filter(|_| sim.combat_physics_v2_enabled)
            .filter_map(|p| pool_mark(p, sim.player.is_indoors))
            .take(MAX_POM_DECALS);
        let budget = MAX_POM_DECALS - pools.clone().count();
        let impacts = self
            .impacts
            .len()
            .min((budget / 2).max(budget.saturating_sub(sim.decals.len())));
        let floor = sim
            .decals
            .iter()
            .skip(sim.decals.len().saturating_sub(budget - impacts));
        let recent =
            self.impacts
                .iter()
                .skip(self.impacts.len() - impacts)
                .map(|&(born, mut record)| {
                    let age = self.tick - born;
                    if matches!(record.kind, 2 | 3) {
                        record.age_sec = age as f32 / 60.;
                    }
                    record.intensity *= ((IMPACT_TICKS - age) as f32 / 60.).min(1.);
                    record
                });

        let mut len = 0;
        for next in floor
            .map(|d| floor_mark(d, sim.player.is_indoors))
            .chain(recent)
            .chain(pools)
        {
            if self.records[len] != next {
                self.records[len] = next;
                self.dirty = true;
            }
            len += 1;
        }
        if len < self.len {
            self.records[len..self.len].fill(PomDecalRecord::default());
            self.dirty = true;
        }
        self.len = len;
    }

    pub fn needs_upload(&self) -> bool {
        self.dirty
    }

    pub fn upload(&mut self, buffer: &mut ShaderBuffer) {
        if let Some(bytes) = buffer.cast_slice_mut::<u8>()
            && bytes.len() == MAX_POM_DECALS * 48
        {
            for (dst, record) in bytes.chunks_exact_mut(48).zip(&self.records) {
                dst.copy_from_slice(&record.to_bytes());
            }
        } else {
            buffer.clear();
            buffer.extend_from_slice(&self.bytes());
        }
        self.dirty = false;
    }
}

fn floor_mark(dec: &FloorDecal, is_indoors: bool) -> PomDecalRecord {
    let (kind, glow_color) = match dec.kind {
        DecalKind::ThunderSeal => (0, [0.42, 0.88, 2.15, 1.0]),
        DecalKind::ScorchMark => (1, [1.28, 0.44, 0.15, 0.82]),
        DecalKind::WineSpill => (3, [0.10, 0.08, 0.06, 0.45]),
        DecalKind::FrostCrust => (4, [0.28, 0.68, 1.18, 0.90]),
        DecalKind::InkSlash | DecalKind::SnareWeb | DecalKind::WoodDust => {
            (5, [0.24, 0.26, 0.30, 0.78])
        }
    };
    PomDecalRecord {
        world_pos: [m(dec.x_mm), m(dec.y_mm), m(dec.z_mm)],
        yaw: -(f32::from(dec.yaw_u16) / 65_536.) * TAU,
        radius_m: if is_indoors {
            m(dec.radius_mm).clamp(0.42, 1.18)
        } else {
            m(dec.radius_mm).clamp(0.45, 1.90)
        },
        age_sec: 0.,
        kind,
        intensity: if kind == 3 { 0.42 } else { 0.94 },
        glow_color,
    }
}

fn pool_mark(pool: &SimSubstancePool, is_indoors: bool) -> Option<PomDecalRecord> {
    use SubstancePoolKind::*;
    let area = GroundArea::pool(pool)?;
    let (kind, glow_color) = match pool.kind {
        FireSea | CharcoalEmbers => (1, [1.22, 0.42, 0.14, 0.78]),
        IceSheet => (4, [0.28, 0.70, 1.22, 0.88]),
        ElectrifiedWater => (0, [0.42, 0.88, 2.15, 0.95]),
        Alcohol | Water | LampOil => (3, [0.10, 0.08, 0.06, 0.45]),
        HerbalMist | SteamCloud => return None,
    };
    Some(PomDecalRecord {
        world_pos: area.center.to_array(),
        yaw: (pool.id as f32) * 1.17,
        // This is a decorative contact mark. The live fire mesh and cinders
        // use the full simulated area even after this detail reaches its cap.
        radius_m: if is_indoors {
            area.radius.clamp(0.58, 1.12)
        } else {
            area.radius.clamp(0.65, 1.30)
        },
        age_sec: if kind == 3 {
            f32::from(area.age) / 60.
        } else {
            0.
        },
        kind,
        intensity: if kind == 3 { 0.42 } else { 0.82 },
        glow_color,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::RenderAssetUsages;
    use jianghu_core::{ContentRegistry, ElemAxis};

    fn world() -> SimWorld {
        let mut sim = SimWorld::new(42, 128, 16, &ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.decals.clear();
        sim.substance_pools.clear();
        sim
    }

    fn floor(id: u32, x_mm: i32) -> FloorDecal {
        FloorDecal {
            id,
            x_mm,
            y_mm: 0,
            z_mm: 0,
            yaw_u16: 0,
            radius_mm: 800,
            kind: DecalKind::InkSlash,
        }
    }

    #[test]
    fn pool_merge_ignition_and_steam_keep_the_simulated_scorch_only() {
        let mut sim = world();
        let mut batch = DecalBatch::new();
        let mut buf = ShaderBuffer::new(batch.bytes(), RenderAssetUsages::MAIN_WORLD);
        sim.spawn_substance_pool(SubstancePoolKind::LampOil, -700, -5000, 600, 850, 60);
        let id = sim.substance_pools[0].id;
        sim.substance_pools[0].age_ticks = 30;
        batch.begin(sim.tick);
        batch.project(&sim);
        assert_eq!(batch.active(), 1);
        assert_eq!(batch.records[0].age_sec, 0.5);
        assert_eq!(batch.records[0].radius_m, m(850));
        assert_eq!(batch.records[0].world_pos[1], -5.);
        assert!(batch.needs_upload());
        batch.upload(&mut buf);
        batch.project(&sim);
        assert!(!batch.needs_upload());
        sim.spawn_substance_pool(SubstancePoolKind::LampOil, -700, -5000, 600, 1220, 240);
        batch.project(&sim);
        assert_eq!(batch.active(), 1);
        assert_eq!(batch.records[0].radius_m, m(1220));
        assert_eq!(batch.records[0].age_sec, 0.);
        assert_eq!(batch.records[0].kind, 3);
        sim.spawn_substance_pool(SubstancePoolKind::LampOil, -700, -5000, 600, 2700, 240);
        batch.project(&sim);
        let full = GroundArea::pool(&sim.substance_pools[0]).unwrap();
        assert_eq!(full.radius, m(2700));
        assert!(batch.records[0].radius_m < full.radius);
        assert!(batch.records[0].radius_m > m(1220));
        sim.react_substance_pools(-700, 600, 1000, ElemAxis::Fire, true);
        assert_eq!(sim.substance_pools[0].id, id);
        batch.project(&sim);
        assert_eq!(batch.active(), 2);
        assert_eq!(batch.records[1].kind, 1);
        assert_eq!(batch.records[1].world_pos[1], -5.);
        batch.upload(&mut buf);
        sim.react_substance_pools(-700, 600, 1000, ElemAxis::Ice, false);
        assert_eq!(sim.substance_pools[0].kind, SubstancePoolKind::SteamCloud);
        let hash = sim.state_hash();
        batch.project(&sim);
        assert_eq!(batch.active(), 1);
        assert_eq!(
            batch.records[0],
            floor_mark(&sim.decals[0], sim.player.is_indoors)
        );
        assert!(batch.needs_upload());
        batch.upload(&mut buf);
        assert_eq!(
            buf.cast_slice_mut::<u8>().unwrap(),
            batch.bytes().as_slice()
        );
        assert!(batch.bytes()[48..].iter().all(|v| *v == 0));
        assert_eq!(hash, sim.state_hash());
    }

    #[test]
    fn full_batch_preserves_live_hazards_and_recovers_every_floor_slot() {
        let mut sim = world();
        sim.spawn_substance_pool(SubstancePoolKind::Water, 0, -3500, 0, 1000, 120);
        let mut batch = DecalBatch::new();
        batch.begin(100);
        // Previously the high bit was used as a synthetic pool namespace.
        let collision = sim.substance_pools[0].id | 0x8000_0000;
        for i in 0..MAX_POM_DECALS {
            sim.decals.push_back(floor(i as u32, i as i32));
        }
        sim.decals.back_mut().unwrap().id = collision;
        for i in 0..MAX_POM_DECALS * 3 {
            batch.impact(PomDecalRecord {
                kind: 2,
                radius_m: 1.,
                intensity: 1.,
                world_pos: [i as f32, 0., 0.],
                ..Default::default()
            });
        }
        batch.project(&sim);
        assert_eq!(batch.active() as usize, MAX_POM_DECALS);
        assert_eq!(batch.impacts.len(), MAX_POM_DECALS);
        assert_eq!(batch.records.last().unwrap().kind, 3);
        assert!(batch.records.contains(&floor_mark(
            sim.decals.back().unwrap(),
            sim.player.is_indoors
        )));
        assert_eq!(
            batch.records[MAX_POM_DECALS - 2].world_pos[0],
            (MAX_POM_DECALS * 3 - 1) as f32
        );
        batch.begin(100 + IMPACT_TICKS);
        sim.substance_pools[0].age_ticks = 120;
        batch.project(&sim);
        assert!(batch.impacts.is_empty());
        assert!(
            batch.records.iter().copied().eq(sim
                .decals
                .iter()
                .map(|d| floor_mark(d, sim.player.is_indoors)))
        );
        sim.decals.clear();
        sim.substance_pools[0].age_ticks = 0;
        sim.set_combat_physics_v2_enabled(false);
        batch.project(&sim);
        assert_eq!(batch.active(), 0);
        assert!(batch.bytes().iter().all(|v| *v == 0));
    }

    #[test]
    fn world_replacement_at_the_same_tick_invalidates_the_uploaded_marks() {
        let sim = world();
        let mut batch = DecalBatch::new();
        batch.begin(42);
        batch.impact(PomDecalRecord {
            kind: 2,
            radius_m: 1.,
            intensity: 1.,
            ..Default::default()
        });
        batch.project(&sim);
        assert_eq!(batch.active(), 1);
        let mut buffer = ShaderBuffer::new(batch.bytes(), RenderAssetUsages::MAIN_WORLD);
        batch.upload(&mut buffer);
        assert!(!batch.needs_upload());
        batch.clear_impacts();
        batch.begin(42);
        batch.project(&sim);
        assert!(batch.needs_upload());
        assert_eq!(batch.active(), 0);
        assert!(batch.bytes().iter().all(|b| *b == 0));
    }

    #[test]
    fn impact_age_uses_simulation_ticks_and_clears_on_rewind() {
        let sim = world();
        let mut batch = DecalBatch::new();
        batch.begin(150);
        batch.impact(PomDecalRecord {
            kind: 2,
            radius_m: 1.,
            intensity: 1.,
            ..Default::default()
        });
        batch.begin(210);
        batch.project(&sim);
        let once = batch.bytes();
        assert_eq!(batch.records[0].age_sec, 1.);
        batch.begin(210);
        batch.project(&sim);
        assert_eq!(batch.bytes(), once);
        batch.begin(149);
        batch.project(&sim);
        assert_eq!(batch.active(), 0);
    }
}
