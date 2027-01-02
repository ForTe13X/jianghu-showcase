//! Checked motion textures for the game and the laboratory. Bevy is optional.
use image::{ColorType, ImageDecoder, ImageFormat, ImageReader, RgbaImage};
use std::{
    fs::File,
    io::{self, Cursor, Read},
    path::Path,
};

pub mod battle_catalog;
pub mod pyro;
pub mod rbd;
pub mod ribbon_spline;
pub mod surface;

#[cfg(test)]
mod shader_sources;

fn require(ok: bool, reason: &'static str) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, reason))
    }
}

fn bounded(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    require(size > 0 && size <= limit as u64, "invalid VFX file length")?;
    let mut bytes = Vec::with_capacity(size as usize);
    file.take(size + 1).read_to_end(&mut bytes)?;
    require(bytes.len() as u64 == size, "VFX file changed during load")?;
    Ok(bytes)
}

fn rgba8_png(bytes: Vec<u8>, width: u32, height: u32) -> io::Result<RgbaImage> {
    let decoder = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png)
        .into_decoder()
        .map_err(io::Error::other)?;
    require(
        decoder.dimensions() == (width, height) && decoder.color_type() == ColorType::Rgba8,
        "incompatible PNG dimensions or channels",
    )?;
    let mut image = RgbaImage::new(width, height);
    decoder.read_image(&mut image).map_err(io::Error::other)?;
    Ok(image)
}

#[cfg(feature = "render")]
use bevy::{
    camera::visibility::VisibleEntities,
    prelude::{Camera, Entity, Mesh3d},
};

#[cfg(feature = "render")]
/// Bevy sorts the CPU-cull list for each view in CheckVisibility. The aggregate
/// ViewVisibility also counts shadows and other cameras, and cannot identify a playing view.
pub fn in_view(camera: &Camera, visible: &VisibleEntities, entity: Entity) -> bool {
    camera.is_active
        && visible
            .get(std::any::TypeId::of::<Mesh3d>())
            .binary_search(&entity)
            .is_ok()
}
