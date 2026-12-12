//! M40 Real Satellite SRTM / ETOPO Elevation DEM & Pit-Filled D8 Hydrology Sampler
//! (`jianghu_world::survey_dem`).
//!
//! Loads the offline-consolidated `256×256` binary raster (`song_china_dem_256.bin`, `393,248 B`)
//! stitched from 30 real AWS Mapzen Terrarium SRTM/ETOPO z=6 tiles over Northern Song China
//! (`98.0°E–123.0°E, 21.5°N–41.5°N`) and exposes deterministic O(1) lookups for:
//! - Real-world empire elevation, slope, D8 major river channels, snowline & coastal landmask;
//! - Continuous real-DEM macro topography guidance blended into the `24 km × 24 km` compressed
//!   playable continent (while strictly preserving the `±248 m` flat Qinghe Hero Hub!).

use std::sync::OnceLock;

const EMBEDDED_DEM_BIN: &[u8] = include_bytes!("../../../assets/surveys/song_china_dem_256.bin");
const DEM_MAGIC: &[u8; 8] = b"JHDEM40\0";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DemSample {
    pub elev_m: f32,
    pub slope_deg: u8,
    pub flow_rank: u8,
    pub biome_id: u8,
    pub is_land: bool,
    pub is_major_river: bool,
    pub is_snow: bool,
}

#[derive(Clone, Copy, Debug)]
struct DemCell {
    elev_m: i16,
    slope_deg: u8,
    flow_rank: u8,
    biome_id: u8,
    flags: u8,
}

pub struct SongChinaDem {
    pub width: usize,
    pub height: usize,
    pub lon_min: f32,
    pub lon_max: f32,
    pub lat_min: f32,
    pub lat_max: f32,
    cells: Vec<DemCell>,
}

static CANONICAL_DEM: OnceLock<SongChinaDem> = OnceLock::new();

impl SongChinaDem {
    /// Returns the zero-I/O singleton real satellite SRTM/ETOPO DEM of Northern Song China.
    pub fn canonical() -> &'static Self {
        CANONICAL_DEM.get_or_init(|| {
            Self::from_bytes(EMBEDDED_DEM_BIN)
                .expect("embedded song_china_dem_256.bin must be valid")
        })
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 32 || &bytes[0..8] != DEM_MAGIC {
            return Err("invalid JHDEM40 binary header");
        }
        let width = u16::from_le_bytes([bytes[8], bytes[9]]) as usize;
        let height = u16::from_le_bytes([bytes[10], bytes[11]]) as usize;
        let lon_min = f32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        let lon_max = f32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let lat_min = f32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        let lat_max = f32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);

        let expected = 32 + width * height * 6;
        if bytes.len() != expected {
            return Err("unexpected JHDEM40 payload byte length");
        }
        let mut cells = Vec::with_capacity(width * height);
        for chunk in bytes[32..].chunks_exact(6) {
            cells.push(DemCell {
                elev_m: i16::from_le_bytes([chunk[0], chunk[1]]),
                slope_deg: chunk[2],
                flow_rank: chunk[3],
                biome_id: chunk[4],
                flags: chunk[5],
            });
        }
        Ok(Self {
            width,
            height,
            lon_min,
            lon_max,
            lat_min,
            lat_max,
            cells,
        })
    }

    /// Bilinear O(1) lookup by normalized `[0..1] × [0..1]` UV (u=west→east, v=north→south).
    pub fn sample_uv(&self, u: f32, v: f32) -> DemSample {
        let fx = u.clamp(0.0, 1.0) * (self.width - 1) as f32;
        let fy = v.clamp(0.0, 1.0) * (self.height - 1) as f32;
        let x0 = (fx.floor() as usize).min(self.width - 1);
        let y0 = (fy.floor() as usize).min(self.height - 1);
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;

        let c00 = self.cells[y0 * self.width + x0];
        let c10 = self.cells[y0 * self.width + x1];
        let c01 = self.cells[y1 * self.width + x0];
        let c11 = self.cells[y1 * self.width + x1];

        let e0 = f32::from(c00.elev_m) * (1.0 - tx) + f32::from(c10.elev_m) * tx;
        let e1 = f32::from(c01.elev_m) * (1.0 - tx) + f32::from(c11.elev_m) * tx;
        let elev_m = e0 * (1.0 - ty) + e1 * ty;

        let near = self.cells[fy.round() as usize * self.width + fx.round() as usize];
        DemSample {
            elev_m,
            slope_deg: near.slope_deg,
            flow_rank: near.flow_rank,
            biome_id: near.biome_id,
            is_land: (near.flags & 1) != 0,
            is_major_river: (near.flags & 2) != 0,
            is_snow: (near.flags & 4) != 0,
        }
    }

    /// Samples exact real-world SRTM elevation & hydrology at WGS-84 `(lon_deg, lat_deg)`.
    #[inline]
    pub fn sample_lonlat(&self, lon_deg: f32, lat_deg: f32) -> DemSample {
        let u = (lon_deg - self.lon_min) / (self.lon_max - self.lon_min);
        let v = (self.lat_max - lat_deg) / (self.lat_max - self.lat_min);
        self.sample_uv(u, v)
    }

    /// Samples the real SRTM China DEM at `SongRegionAtlas` `[0..1680] km` coordinates.
    #[inline]
    pub fn sample_empire_km(&self, km_x: f32, km_y: f32) -> DemSample {
        self.sample_uv(km_x / 1_680.0, km_y / 1_680.0)
    }

    /// Samples a compressed real-China SRTM macro-relief modulation (`meters`) centered on the
    /// Kaifeng–Qinghe corridor (`114.8°E, 34.8°N`) across our `24 km × 24 km` playable world:
    /// - Moving west (`-x`) crosses real Loess Plateau → Qinling → Sichuan/Qilian alpine relief;
    /// - Moving north (`-z`) crosses real Taihang / Hedong uplands;
    /// - Moving south (`+z`) descends across the real Huai & Jiangnan alluvial plain!
    pub fn sample_compressed_continent_relief_m(&self, x_m: f64, z_m: f64) -> (f64, DemSample) {
        // Compress ±12,000 m onto ±11.5° lon / ±9.0° lat centered on Kaifeng/Qinghe (114.6°E, 34.8°N)
        let lon = (114.6 + (x_m / 12_000.0) * 11.5)
            .clamp(f64::from(self.lon_min), f64::from(self.lon_max)) as f32;
        let lat = (34.8 - (z_m / 12_000.0) * 9.0)
            .clamp(f64::from(self.lat_min), f64::from(self.lat_max)) as f32;
        let sample = self.sample_lonlat(lon, lat);
        // Compress 0..5,530 m Himalayan/China relief cleanly onto a 0..240 m macro envelope
        let macro_m = (f64::from(sample.elev_m.max(0.0)) * 0.048).clamp(0.0, 260.0);
        (macro_m, sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_srtm_china_dem_samples_authentic_elevations_and_rivers() {
        let dem = SongChinaDem::canonical();
        assert_eq!(dem.width, 256);
        assert_eq!(dem.height, 256);

        let kaifeng = dem.sample_lonlat(114.31, 34.79);
        assert!(kaifeng.is_land);
        assert!(
            (55.0..=105.0).contains(&kaifeng.elev_m),
            "Kaifeng real SRTM elev expected ~74 m, got {:.1}",
            kaifeng.elev_m
        );

        let taiyuan = dem.sample_lonlat(112.55, 37.87);
        assert!(
            taiyuan.elev_m > 700.0 && taiyuan.elev_m < 1_050.0,
            "Taiyuan Shanxi plateau expected ~792 m, got {:.1}",
            taiyuan.elev_m
        );

        let hangzhou = dem.sample_lonlat(120.15, 30.27);
        assert!(
            hangzhou.elev_m < 90.0,
            "Hangzhou coastal plain expected low elev, got {:.1}",
            hangzhou.elev_m
        );

        let tibet_edge = dem.sample_lonlat(99.5, 31.5);
        assert!(
            tibet_edge.elev_m > 3_200.0 && tibet_edge.is_snow,
            "Hengduan/Tibetan eastern rim must exceed 3,200 m snowline, got {:.1}",
            tibet_edge.elev_m
        );

        // East China Sea off Zhejiang coast must register as ocean (not land)
        let east_sea = dem.sample_lonlat(122.6, 28.0);
        assert!(!east_sea.is_land, "East China Sea must be water");
    }
}
