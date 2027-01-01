//! Six directional light channels plus a velocity field per flipbook.
//! Houdini encodes velocity in cell UVs. The shader divides by the grid
//! only when it converts the warped local coordinate to atlas UVs.
use super::{bounded, require, rgba8_png};
use image::RgbaImage;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

#[cfg(feature = "render")]
pub mod render;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Element {
    Pyro,
    InkDust,
    WaterMist,
    FrostVapor,
}

impl Element {
    pub const ALL: [Self; 4] = [Self::Pyro, Self::InkDust, Self::WaterMist, Self::FrostVapor];

    fn key(self) -> &'static str {
        match self {
            Self::Pyro => "pyro",
            Self::InkDust => "ink_dust",
            Self::WaterMist => "water_mist",
            Self::FrostVapor => "frost_vapor",
        }
    }
}

#[derive(Deserialize)]
struct Manifest {
    schema_version: u32,
    pyro_6way: Pack,
}

#[derive(Deserialize)]
struct Pack {
    // Parse the individual layouts on demand. A malformed sibling should not
    // disable a valid effect, especially in the lab which uses only fire.
    archetypes: BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct Layout {
    prefix: String,
    grid: [u32; 2],
    cell_size: u32,
    atlas_size: u32,
    frame_count: u32,
    flow_scale_cell: f32,
    flow_scale_atlas: f32,
    disk_bytes: usize,
}

impl Layout {
    fn validate(&self, element: Element) -> io::Result<()> {
        let n = self.grid[0];
        require(
            self.prefix == format!("{}_6way", element.key()),
            "unexpected plume file prefix",
        )?;
        require(
            self.grid == [n, n]
                && (1..=8).contains(&n)
                && self.frame_count == n * n
                && (2..=512).contains(&self.cell_size)
                && self.atlas_size <= 512
                && self.atlas_size == self.cell_size * n,
            "inconsistent six-way grid",
        )?;
        require(
            self.flow_scale_cell > 0.
                && self.flow_scale_cell <= 1.
                && self.flow_scale_atlas > 0.
                && (self.flow_scale_cell / n as f32 - self.flow_scale_atlas).abs() <= 1e-6,
            "inconsistent six-way velocity units",
        )
    }
}

pub struct Catalog {
    folder: PathBuf,
    pack: Pack,
}

/// All three linear RGBA8 textures share the same square grid and dimensions.
pub struct Atlas {
    grid: u32,
    flow_scale_cell: f32,
    textures: [RgbaImage; 3],
}

impl Atlas {
    pub fn grid(&self) -> u32 {
        self.grid
    }
    pub fn flow_scale_cell(&self) -> f32 {
        self.flow_scale_cell
    }
    pub fn upload_bytes(&self) -> u64 {
        self.textures
            .iter()
            .map(|img| img.as_raw().len() as u64)
            .sum()
    }
}

impl Catalog {
    /// Open once at startup. The published manifest also carries unrelated effects.
    pub fn open(folder: &Path) -> io::Result<Self> {
        let raw = bounded(&folder.join("vfx_manifest.json"), 512 * 1024)?;
        let m: Manifest = serde_json::from_slice(&raw)?;
        require(m.schema_version == 1, "unknown VFX catalog version")?;
        Ok(Self {
            folder: folder.to_owned(),
            pack: m.pyro_6way,
        })
    }

    fn layout(&self, element: Element) -> io::Result<Layout> {
        let value =
            self.pack.archetypes.get(element.key()).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "missing six-way atlas")
            })?;
        let layout = Layout::deserialize(value)?;
        layout.validate(element)?;
        Ok(layout)
    }

    /// Decode a whole set before publishing any image handles. The asset test
    /// verifies the original SHA-256 records. At load time also check lengths,
    /// grid and channel count before allocating image buffers.
    pub fn load(&self, element: Element) -> io::Result<Atlas> {
        let layout = self.layout(element)?;
        let mut total = 0;
        let mut image = |channel: &str| {
            let name = format!("{}_{channel}.png", layout.prefix);
            let bytes = bounded(&self.folder.join(name), 2 * 1024 * 1024)?;
            total += bytes.len();
            rgba8_png(bytes, layout.atlas_size, layout.atlas_size)
        };
        let textures = [image("pos")?, image("neg")?, image("flow")?];
        require(
            total == layout.disk_bytes,
            "six-way texture lengths differ from bake",
        )?;
        Ok(Atlas {
            grid: layout.grid[0],
            flow_scale_cell: layout.flow_scale_cell,
            textures,
        })
    }
}

#[cfg(test)]
mod tests;
