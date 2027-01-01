//! Mesh and facade sharing lasts for one settlement build. Each entity still
//! owns its transform, cutaway box and visibility.
use super::{
    ProceduralTextures, SongWeatheredFacadeMaterial, WeatheredFacadeHandles, tiled_box_mesh,
};
use bevy::prelude::*;
use jianghu_world::BuildingDef;
use rustc_hash::FxHashMap;

#[derive(Default)]
pub(super) struct WallAssets {
    panels: FxHashMap<[u32; 4], Handle<Mesh>>,
    frames: FxHashMap<[u32; 6], Handle<Mesh>>,
    finishes: FxHashMap<Finish, Handle<SongWeatheredFacadeMaterial>>,
}

pub(super) const WINDOW_WIDTH: f32 = 1.52;
pub(super) const WINDOW_HEIGHT: f32 = 1.32;
pub(super) const WINDOW_CENTER: f32 = 1.78;

/// Lattice offsets use the complete wall span, even where the lining stops
/// short at both corners. A partition has no windows.
#[derive(Clone, Copy)]
pub(super) struct Lattice {
    span: f32,
    count: u32,
}

impl Lattice {
    pub(super) fn new(span: f32, enabled: bool) -> Self {
        let count = if enabled {
            (span / 3.4).floor().min(3.) as u32
        } else {
            0
        };
        Self { span, count }
    }

    pub(super) fn offsets(self) -> impl Iterator<Item = f32> {
        (0..self.count)
            .map(move |k| ((k as f32 + 0.5) / self.count as f32 - 0.5) * (self.span - 1.4))
    }
}

const POST: f32 = 0.115;
const SILL: f32 = WINDOW_CENTER - WINDOW_HEIGHT * 0.5 - 1.05;
const HEAD: f32 = WINDOW_CENTER + WINDOW_HEIGHT * 0.5 - 1.05;

/// Build a single timber part around the recessed limewash. The origin is
/// the centre of the original dado. Keep both faces inside its thickness.
fn framing(dado: Vec3, height: f32, windows: Lattice) -> Mesh {
    let horizontal = dado.x >= dado.z;
    let length = dado.x.max(dado.z);
    let depth = dado.x.min(dado.z);
    let section = |along, y, across| {
        if horizontal {
            Vec3::new(along, y, across)
        } else {
            Vec3::new(across, y, along)
        }
    };
    let member = |size: Vec3, at| tiled_box_mesh(size.x, size.y, size.z, 1.8).translated_by(at);
    let mut wood = member(dado + Vec3::Y * SILL, Vec3::Y * (SILL * 0.5));
    let mut join = |size, at| {
        wood.merge(&member(size, at))
            .expect("uniform tiled box attributes");
    };
    let bays = (length / 2.75).ceil().max(1.) as u32;
    let bottom = dado.y * 0.5;
    for i in 0..=bays {
        let x = (i as f32 / bays as f32 - 0.5) * (length - POST);
        if windows
            .offsets()
            .any(|w| (w - x).abs() < (WINDOW_WIDTH + POST) * 0.5 + 0.10)
        {
            continue;
        }
        join(
            section(POST, height - SILL, depth),
            section(x, bottom + (height + SILL) * 0.5, 0.),
        );
    }
    // Set the rail back 3 mm from the posts to avoid coplanar faces.
    if height >= HEAD + POST {
        join(
            section(length - POST, POST, depth - 0.006),
            Vec3::Y * (bottom + HEAD + POST * 0.5),
        );
    }
    wood
}

impl WallAssets {
    pub(super) fn interior(
        &mut self,
        meshes: &mut Assets<Mesh>,
        dado: Vec3,
        plaster_h: f32,
        windows: Lattice,
    ) -> (Handle<Mesh>, Handle<Mesh>) {
        // A narrow return may not fit two posts or a recessed core.
        if dado.x.max(dado.z) <= 2. * POST || dado.x.min(dado.z) <= 0.012 || plaster_h <= SILL {
            return (
                self.panel(meshes, dado.x, dado.y, dado.z, 1.8),
                self.panel(meshes, dado.x, plaster_h, dado.z, 2.2),
            );
        }
        let key = [
            dado.x.to_bits(),
            dado.y.to_bits(),
            dado.z.to_bits(),
            plaster_h.to_bits(),
            windows.span.to_bits(),
            windows.count,
        ];
        let wood = self
            .frames
            .entry(key)
            .or_insert_with(|| meshes.add(framing(dado, plaster_h, windows)))
            .clone();
        // Bury the two plaster ends inside the posts. Even a 28 mm liner
        // keeps a 16 mm plaster core, recessed by 6 mm on each face.
        let (dx, dz) = if dado.x >= dado.z {
            (POST, 0.012)
        } else {
            (0.012, POST)
        };
        let plaster = self.panel(meshes, dado.x - dx, plaster_h, dado.z - dz, 2.2);
        (wood, plaster)
    }

    pub(super) fn panel(
        &mut self,
        meshes: &mut Assets<Mesh>,
        x: f32,
        y: f32,
        z: f32,
        tile: f32,
    ) -> Handle<Mesh> {
        // Physical dimensions and repeat distance fully determine UVs and tangents.
        // Keep exact values so similar lengths or rotated sections never alias.
        self.panels
            .entry([x, y, z, tile].map(f32::to_bits))
            .or_insert_with(|| meshes.add(tiled_box_mesh(x, y, z, tile)))
            .clone()
    }

    pub(super) fn facade(
        &mut self,
        finish: Finish,
        tracked: &mut Vec<Handle<SongWeatheredFacadeMaterial>>,
        make: impl FnOnce() -> Handle<SongWeatheredFacadeMaterial>,
    ) -> Handle<SongWeatheredFacadeMaterial> {
        self.finishes
            .entry(finish)
            .or_insert_with(|| {
                let handle = make();
                tracked.push(handle.clone());
                handle
            })
            .clone()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Style {
    Town,
    Fortress,
    Suzhou,
}

/// The whole settlement shares its texture set. In this pass only the
/// district construction and the unrounded plaster colour can differ.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Finish {
    style: Style,
    tint: [u32; 3],
}

impl Finish {
    pub(super) fn of(building: Option<&BuildingDef>) -> Self {
        let style = match building.map(|b| b.district_zh) {
            Some("听风悬城") => Style::Fortress,
            Some("姑苏桃花坞") => Style::Suzhou,
            _ => Style::Town,
        };
        let tint = building.map_or([0.88, 0.84, 0.75], |b| b.plaster_tint);
        Self {
            style,
            tint: tint.map(f32::to_bits),
        }
    }

    pub(super) fn tile(self) -> f32 {
        if self.style == Style::Fortress {
            1.75
        } else {
            2.8
        }
    }

    pub(super) fn make(
        self,
        tex: &ProceduralTextures,
        facade_materials: &mut Assets<SongWeatheredFacadeMaterial>,
    ) -> Handle<SongWeatheredFacadeMaterial> {
        let tint = self.tint.map(f32::from_bits);
        if self.style == Style::Fortress {
            tex.running_bond_stone.to_weathered_facade_material(
                facade_materials,
                Color::srgb(tint[0] * 0.78, tint[1] * 0.76, tint[2] * 0.72),
                0.86,
                0.0,
                1.10,
                0.95,
                1.05,
                0.85,
                0.68,
                1.65,
                0.70,
            )
        } else if self.style == Style::Suzhou {
            tex.cinema_ashlar_wall.to_weathered_facade_material(
                facade_materials,
                Color::srgb(tint[0] * 1.00, tint[1] * 0.98, tint[2] * 0.94),
                0.84,
                0.0,
                0.95,
                0.85,
                0.95,
                1.00,
                0.76,
                1.45,
                0.50,
            )
        } else {
            // M64: World-space aged Song limewash over Qing-zhuan brick masonry (plinth damp,
            // rainwater drip streaks, eave soot & macro mineral patina eliminating sterile walls!)
            tex.cinema_ashlar_wall.to_weathered_facade_material(
                facade_materials,
                Color::srgb(tint[0] * 0.98, tint[1] * 0.96, tint[2] * 0.92),
                0.86,
                0.0,
                1.00,
                0.78,
                1.00,
                1.00,
                0.78,
                1.45,
                0.45,
            )
        }
    }
}

impl WeatheredFacadeHandles {
    // Bevy queues a Modified event on mutable dereference. Compare first,
    // including after a late load or material replacement on a held frame.
    pub(super) fn set_wetness(
        &self,
        materials: &mut Assets<SongWeatheredFacadeMaterial>,
        wetness: f32,
    ) {
        for h in &self.0 {
            if let Some(mut mat) = materials.get_mut(h)
                && mat.extension.facade_cfg.weather_params.x != wetness
            {
                mat.extension.facade_cfg.weather_params.x = wetness;
            }
        }
    }

    pub(crate) fn set_bounce(
        &self,
        materials: &mut Assets<SongWeatheredFacadeMaterial>,
        bounce: Vec4,
    ) {
        for h in &self.0 {
            if let Some(mut mat) = materials.get_mut(h)
                && mat.extension.facade_cfg.gi_bounce_params != bounce
            {
                mat.extension.facade_cfg.gi_bounce_params = bounce;
            }
        }
    }
}

#[cfg(test)]
mod tests;
