//! North-up street plans derived from the same millimetre geometry as
//! movement. Ink the ground once. Only the crop and live markers move.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use jianghu_world::{FloorStyle, SettlementScene, linan, qinghe};

type Paint = [u8; 3];
const GROUND: Paint = [155, 143, 108];
const GREEN: Paint = [104, 124, 96];
const WATER: Paint = [39, 88, 91];
const BANK: Paint = [39, 59, 54];
const STREET: Paint = [202, 177, 128];
const EAVES: Paint = [75, 64, 54];
const HALL: Paint = [122, 96, 72];
const BRIDGE: Paint = [222, 185, 123];
const MM_PER_PIXEL: i32 = 500;

#[derive(Clone, Copy)]
struct Grid {
    centre: (i32, i32),
    side: i32,
}

const TOWN: Grid = Grid {
    centre: (0, 0),
    side: 1024,
};
const LAKE: Grid = Grid {
    centre: (linan::X, linan::Z),
    side: 576,
};

impl Grid {
    fn xy(self, (x, z): (i32, i32)) -> Vec2 {
        let (cx, cz) = self.centre;
        Vec2::new((x - cx) as f32, (z - cz) as f32) / MM_PER_PIXEL as f32
            + Vec2::splat(0.5 * self.side as f32)
    }
    fn window(self, at: (i32, i32), radius: i32) -> Option<Rect> {
        let p = self.xy(at);
        let half = Vec2::splat(radius as f32 / MM_PER_PIXEL as f32);
        let r = Rect {
            min: p - half,
            max: p + half,
        };
        (r.min.min_element() >= 0. && r.max.max_element() <= self.side as f32).then_some(r)
    }
}

// Bounded scanline painting. The foreground is kept in palette colours
// until the paper grain is applied on upload.
struct Plan {
    grid: Grid,
    paint: Vec<Paint>,
}

impl Plan {
    fn new(grid: Grid, field: Paint) -> Self {
        Self {
            grid,
            paint: vec![field; (grid.side * grid.side) as usize],
        }
    }
    fn span(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, color: Paint) {
        let n = self.grid.side;
        let (cx, cz) = self.grid.centre;
        let a = (x0 - cx).div_euclid(MM_PER_PIXEL) + n / 2;
        let b = (x1 - cx - 1).div_euclid(MM_PER_PIXEL) + n / 2 + 1;
        let top = (z0 - cz).div_euclid(MM_PER_PIXEL) + n / 2;
        let bottom = (z1 - cz - 1).div_euclid(MM_PER_PIXEL) + n / 2 + 1;
        let lo = a.max(0);
        let hi = b.min(n);
        if lo >= hi || x1 <= x0 || z1 <= z0 {
            return;
        }
        for j in top.max(0)..bottom.min(n) {
            self.paint[(j * n + lo) as usize..(j * n + hi) as usize].fill(color);
        }
    }
    fn outline(&mut self, rect: linan::Rect, fill: Paint) {
        let linan::Rect {
            left: x0,
            right: x1,
            north: z0,
            south: z1,
        } = rect;
        self.span(x0, x1, z0, z1, BANK);
        self.span(x0 + 600, x1 - 600, z0 + 600, z1 - 600, fill);
    }
    fn spot(&mut self, at: (i32, i32), color: Paint) {
        let p = self.grid.xy(at).floor().as_ivec2();
        let n = self.grid.side;
        for j in -2i32..=2 {
            for i in -2i32..=2 {
                let (x, z) = (p.x + i, p.y + j);
                if i * i + j * j <= 5 && (0..n).contains(&x) && (0..n).contains(&z) {
                    self.paint[(z * n + x) as usize] = if i - j > 1 { BANK } else { color };
                }
            }
        }
    }
    fn fixture(&mut self, rect: qinghe::Footprint) {
        let (x, z) = rect.centre;
        let (hx, hz) = rect.half;
        self.span(x - hx, x + hx, z - hz, z + hz, [125, 67, 46]);
    }
    fn town(scene: &SettlementScene) -> Self {
        let mut p = Self::new(TOWN, GROUND);
        for f in &scene.floors {
            if f.floor_level != 0 || f.building_id.is_some() {
                continue;
            }
            let wash = match f.style {
                FloorStyle::FarmlandSoil => [145, 118, 83],
                FloorStyle::WoodlandFloor | FloorStyle::ManicuredLawn => GREEN,
                FloorStyle::DirtTrail => [172, 151, 108],
                FloorStyle::FlagstoneStreet
                | FloorStyle::ClaySettsLane
                | FloorStyle::RiverApron => STREET,
                _ => [178, 155, 110],
            };
            p.span(f.min_x, f.max_x, f.min_z, f.max_z, wash);
        }
        for t in &scene.trees {
            p.spot((t.x_mm, t.z_mm), [64, 93, 71]);
        }
        let (n, s) = (scene.canal_min_z, scene.canal_max_z);
        let canal = SettlementScene::CANAL_HALF_LENGTH_MM;
        p.span(-canal, canal, n - 550, s + 550, BANK);
        p.span(-canal, canal, n, s, WATER);
        let pond = &scene.pond;
        p.span(pond.min_x, pond.max_x, pond.min_z, pond.max_z, WATER);
        for b in &scene.bridges {
            p.span(b.min_x, b.max_x, n - 500, s + 500, EAVES);
            p.span(b.min_x + 600, b.max_x - 600, n - 500, s + 500, BRIDGE);
        }
        for b in &scene.piers {
            p.span(b.min_x, b.max_x, b.min_z, b.max_z, BRIDGE);
        }
        for b in &scene.buildings {
            let (x, r, z, d) = (b.min_x, b.max_x, b.min_z, b.max_z);
            p.span(x, r, z, d, EAVES);
            p.span(x + 600, r - 600, z + 600, d - 900, HALL);
            p.span(
                x + 900,
                r - 900,
                (z + d) / 2 - 360,
                (z + d) / 2 + 180,
                [163, 137, 88],
            );
        }
        for b in &scene.stalls {
            let (x, z, a, d) = (b.x_mm, b.z_mm, b.half_w_mm, b.half_d_mm);
            p.span(x - a, x + a, z - d, z + d, HALL);
        }
        for b in qinghe::layout::PITCHES {
            p.fixture(b.footprint());
        }
        for b in qinghe::layout::ARCH_FEET
            .into_iter()
            .chain([qinghe::TABLE, qinghe::SHELF])
        {
            p.fixture(b);
        }
        p
    }
    fn lake() -> Self {
        let mut p = Self::new(LAKE, GROUND);
        for b in linan::BANKS {
            let r = b.rect;
            p.span(r.left, r.right, r.north, r.south, GREEN);
        }
        p.outline(linan::WATER, WATER);
        for m in linan::LANDINGS {
            p.outline(m.rect, STREET);
        }
        p.outline(linan::ARCH, BRIDGE);
        p
    }
    fn into_image(self) -> Image {
        let side = self.grid.side as u32;
        let mut data = Vec::with_capacity(self.paint.len() * 4);
        for (i, c) in self.paint.into_iter().enumerate() {
            let x = i as u32 % side;
            let y = i as u32 / side;
            // Fine cross-grain and short, horizontal ripples in the water.
            let mut delta = ((x * 37 + y * 19 + x * y * 3) % 15) as i32 - 7;
            if c == WATER && (x / 7 + 3 * y).is_multiple_of(11) {
                delta += 20;
            }
            if c == HALL && x.is_multiple_of(4) {
                delta -= 8;
            }
            data.extend(c.map(|v| (i32::from(v) + delta).clamp(0, 255) as u8));
            data.push(255);
        }
        Image::new(
            Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

pub(super) type At = (i32, i32);

#[derive(Resource)]
pub(super) struct Charts {
    town: Handle<Image>,
    lake: Handle<Image>,
    compass: Handle<Image>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum District {
    Town,
    Lake,
    Elsewhere,
}

#[derive(Clone, Copy)]
pub(super) struct View {
    pub centre: At,
    pub district: District,
    pub crop: Option<Rect>,
    radius: f32,
}

impl View {
    pub fn of(centre: At, inside_tomb: bool) -> Self {
        let (district, crop, radius) =
            if !inside_tomb && let Some(rect) = TOWN.window(centre, 28_000) {
                (District::Town, Some(rect), 28_000.)
            } else if !inside_tomb && let Some(rect) = LAKE.window(centre, 38_000) {
                (District::Lake, Some(rect), 38_000.)
            } else {
                (District::Elsewhere, None, 44_000.)
            };
        Self {
            centre,
            district,
            crop,
            radius,
        }
    }

    /// Relative to the centre, in radii. Never pin distant markers to a
    /// false location on the rim.
    pub fn project(self, (x, z): At) -> Vec2 {
        Vec2::new((x - self.centre.0) as f32, (z - self.centre.1) as f32) / self.radius
    }
}

impl Charts {
    pub fn new(images: &mut Assets<Image>, scene: &SettlementScene) -> Self {
        let town = images.add(Plan::town(scene).into_image());
        let lake = images.add(Plan::lake().into_image());
        let compass = super::ink::paint(images, 64, 64, |u, v| {
            let radius = (u - 0.5).hypot(v - 0.5) * 2.;
            let tint = if (radius * 3.).fract() < 0.07 { 16 } else { 0 };
            [28 + tint, 52 + tint, 48 + tint, 247]
        });
        Self {
            town,
            lake,
            compass,
        }
    }

    pub fn select(&self, d: District) -> &Handle<Image> {
        match d {
            District::Town => &self.town,
            District::Lake => &self.lake,
            District::Elsewhere => &self.compass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_compass_uses_the_same_mapping_for_ink_and_live_pins() {
        for (centre, location, expected, grid) in [
            (
                qinghe::layout::WAYPOST,
                qinghe::CUSTOMER,
                District::Town,
                TOWN,
            ),
            (
                (linan::X, linan::ARCH.north),
                (linan::PIER_X, linan::PIER.rect.north),
                District::Lake,
                LAKE,
            ),
        ] {
            let view = View::of(centre, false);
            let crop = view.crop.unwrap();
            assert_eq!(view.district, expected);
            assert_eq!(view.project(centre), Vec2::ZERO);
            assert_eq!(crop.center(), grid.xy(centre));
            let mark = crop.center() + view.project(location) * crop.half_size();
            assert!(mark.distance(grid.xy(location)) < 0.001);
            assert!(view.project(location).length() < 1.);
            assert!(view.project((centre.0, centre.1 - 1_000)).y < 0.);
        }
        assert!(View::of((0, 0), true).crop.is_none());
        assert!(View::of((2_104_200, 673_000), false).crop.is_none());
    }

    #[test]
    fn hud_the_water_does_not_erase_the_arch_or_the_pier() {
        let lake = Plan::lake();
        let color = |x, z| {
            let p = LAKE.xy((x, z)).floor().as_ivec2();
            lake.paint[(p.y * LAKE.side + p.x) as usize]
        };
        let mid = (linan::ARCH.north + linan::ARCH.south) / 2;
        assert_eq!(color(linan::X, mid), BRIDGE);
        assert_eq!(color(linan::ARCH.right + 1_000, mid), WATER);
        assert_eq!(color(linan::PIER_X, linan::PIER.rect.north + 1_000), STREET);
        assert_eq!(color(linan::PIER_X, linan::PIER.rect.north - 1_000), WATER);
    }
}
