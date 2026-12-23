//! Northern Song *Pingjiang Tu* (`平江图`) ink-scroll cartographic minimap covering all `31/31`
//! playable regions (`R01–R31`) plus subterranean tomb/crypt stele-rubbing mode.
//!
//! Renders north-up procedural Song ink-wash cartography (`Image` textures derived deterministically
//! from `SettlementScene`, `linan`, `RegionRegistry`, `build_macro_city_interior`, `continent_pcg`,
//! and `outer_bosses_crypts`) framed inside an antique-gilt double-rule scroll cartouche with a
//! localized region title, carved vermilion `北` north seal, live directional arrow, and clean
//! cartographic POI markers.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use jianghu_core::{Faction, UiLocale};
use jianghu_sim::{AI_DEAD, SimWorld, festivals::eval_lantern_boat_deck_mm};
use jianghu_world::{
    CivicVenueKind, CulturalArchetype, FloorStyle, GEO_OASIS_CX_M, GEO_OASIS_CZ_M,
    RegionPackDescriptor, RegionRegistry, RegionalClimate, SettlementScene, VenueArchetype,
    WorldRegionId, build_macro_city_interior, linan, outer_boss_spec_for_region, qinghe,
    river_center_z, river_half_width, sample_continent_ground_height_m, sample_imperial_road,
    secret_crypt_entrance_for_region,
};

use super::{
    ActiveUiLocale, CREAM, Panel, Presentation, font_px, ink::ramp, ink_shadow, set_text_if_changed,
};

// ── Layout Constants (strictly inside TOP_RIGHT_RESERVED_PX = 164 px, above HudViewModeBtn 156 px) ─

pub(crate) const MINIMAP_TOP_PX: f32 = 6.0;
pub(crate) const MINIMAP_RIGHT_PX: f32 = 16.0;
pub(crate) const MINIMAP_WIDTH_PX: f32 = 148.0;
pub(crate) const MINIMAP_HEIGHT_PX: f32 = 142.0;

const HEADER_H_PX: f32 = 20.0;
const VIEW_INSET_X_PX: f32 = 6.0;
const VIEW_TOP_PX: f32 = 24.0;
const VIEW_W_PX: f32 = MINIMAP_WIDTH_PX - VIEW_INSET_X_PX * 2.0; // 136.0
const VIEW_H_PX: f32 = MINIMAP_HEIGHT_PX - VIEW_TOP_PX - 6.0; // 112.0
const VIEW_ASPECT: f32 = VIEW_W_PX / VIEW_H_PX;

const ARROW_SIZE_PX: f32 = 20.0;
const MARKER_CAP: usize = 22;
const CIVIC_PIN_CAP: usize = 12;
const CIVIC_PIN_SIZE_PX: f32 = 13.0;

const CORE_SIDE: i32 = 1024;
const CORE_MM_PER_PX: i32 = 500; // 512 m x 512 m (±256 m covering all R01–R13)
const LAKE_SIDE: i32 = 384;
const LAKE_MM_PER_PX: i32 = 500; // 192 m x 192 m (linan::SITE = ±96 m)
const OUTER_SIDE: i32 = 256;
const OUTER_MM_PER_PX: i32 = 860; // 220 m x 220 m (±110 m around region anchor)
const TOMB_SIDE: i32 = 256;
const TOMB_MM_PER_PX: i32 = 420; // ~107 m x 107 m subterranean vault

// ── Northern Song Mineral Pigment Palette (Pingjiang Tu × Qinglü Shanshui) ──────────────────────

type Rgb = [u8; 3];

const PAPER_WARM: Rgb = [224, 212, 184];
const PAPER_COOL: Rgb = [211, 204, 184];
const PAPER_ARID: Rgb = [222, 200, 162];
const PAPER_MIST: Rgb = [208, 210, 194];
const MEADOW_SAGE: Rgb = [174, 186, 152];
const FARMLAND_OCHRE: Rgb = [204, 186, 144];
const HILL_WASH: Rgb = [138, 160, 144];
const HILL_HIGH: Rgb = [114, 134, 128];
const HILL_CONTOUR: Rgb = [74, 92, 86];
const WATER_DEEP: Rgb = [84, 132, 132];
const WATER_SHALLOW: Rgb = [126, 168, 164];
const WATER_SHORE_INK: Rgb = [52, 76, 74];
const WATER_WAVELET: Rgb = [170, 202, 196];
const ROAD_FLAGSTONE: Rgb = [214, 196, 156];
const ROAD_EDGE_INK: Rgb = [114, 96, 74];
const BRIDGE_DECK: Rgb = [238, 214, 166];
const BRIDGE_RAIL: Rgb = [178, 70, 50];
const PIER_TIMBER: Rgb = [184, 148, 102];
const ROOF_SLATE: Rgb = [82, 96, 104];
const ROOF_EAVES_INK: Rgb = [40, 48, 56];
const ROOF_RIDGE: Rgb = [166, 160, 146];
const ROOF_SHADOW: Rgb = [148, 138, 114];
const PAVILION_GILT: Rgb = [188, 142, 74];
const FOLIAGE_JADE: Rgb = [92, 122, 94];
const FOLIAGE_PEACH: Rgb = [196, 132, 130];
const CRYPT_SEAL: Rgb = [162, 54, 46];
const TOMB_SLATE: Rgb = [38, 46, 52];
const TOMB_CHAMBER: Rgb = [72, 82, 90];
const TOMB_WALL_INK: Rgb = [156, 146, 126];

// ── Spatial Grid Mapping ────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug)]
struct ChartGrid {
    centre: (i32, i32),
    side: i32,
    mm_per_px: i32,
}

impl ChartGrid {
    const fn core_hub() -> Self {
        Self {
            centre: (0, 0),
            side: CORE_SIDE,
            mm_per_px: CORE_MM_PER_PX,
        }
    }

    const fn west_lake() -> Self {
        Self {
            centre: (linan::X, linan::Z),
            side: LAKE_SIDE,
            mm_per_px: LAKE_MM_PER_PX,
        }
    }

    const fn outer_region(anchor_mm: (i32, i32)) -> Self {
        Self {
            centre: anchor_mm,
            side: OUTER_SIDE,
            mm_per_px: OUTER_MM_PER_PX,
        }
    }

    const fn tomb() -> Self {
        Self {
            centre: (0, 0),
            side: TOMB_SIDE,
            mm_per_px: TOMB_MM_PER_PX,
        }
    }

    #[inline]
    fn world_to_px(self, (x_mm, z_mm): (i32, i32)) -> Vec2 {
        let half = self.side as f32 * 0.5;
        Vec2::new(
            (x_mm - self.centre.0) as f32 / self.mm_per_px as f32 + half,
            (z_mm - self.centre.1) as f32 / self.mm_per_px as f32 + half,
        )
    }

    #[inline]
    fn px_to_world(self, px: Vec2) -> (i32, i32) {
        let half = self.side as f32 * 0.5;
        let x = self.centre.0 + ((px.x - half) * self.mm_per_px as f32).round() as i32;
        let z = self.centre.1 + ((px.y - half) * self.mm_per_px as f32).round() as i32;
        (x, z)
    }

    /// Computes a clamped north-up crop matching the `VIEW_W_PX × VIEW_H_PX` aspect ratio
    /// and returns `(crop_rect, actual_crop_center_mm, half_x_mm, half_z_mm)`.
    fn clamped_window(self, focus_mm: (i32, i32), half_z_mm: f32) -> (Rect, (i32, i32), f32, f32) {
        let half_x_mm = half_z_mm * VIEW_ASPECT;
        let half_px_x = (half_x_mm / self.mm_per_px as f32).min(self.side as f32 * 0.49);
        let half_px_y = (half_z_mm / self.mm_per_px as f32).min(self.side as f32 * 0.49);
        let p = self.world_to_px(focus_mm);
        let side = self.side as f32;
        let cx = p.x.clamp(half_px_x, side - half_px_x);
        let cy = p.y.clamp(half_px_y, side - half_px_y);
        let rect = Rect {
            min: Vec2::new(cx - half_px_x, cy - half_px_y),
            max: Vec2::new(cx + half_px_x, cy + half_px_y),
        };
        let actual_center_mm = self.px_to_world(Vec2::new(cx, cy));
        (
            rect,
            actual_center_mm,
            half_px_x * self.mm_per_px as f32,
            half_px_y * self.mm_per_px as f32,
        )
    }
}

// ── CPU Northern Song Ink-Scroll Cartographic Canvas ────────────────────────────────────────────

#[derive(Clone, Debug)]
pub(crate) struct CartographicCanvas {
    grid: ChartGrid,
    pixels: Vec<Rgb>,
    /// Semantic layer tag (`0` land, `1` water, `2` road, `3` bridge, `4` building, `5` pier).
    tags: Vec<u8>,
}

impl CartographicCanvas {
    fn new(grid: ChartGrid, paper: Rgb) -> Self {
        let n = (grid.side * grid.side) as usize;
        Self {
            grid,
            pixels: vec![paper; n],
            tags: vec![0; n],
        }
    }

    #[inline]
    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x >= 0 && x < self.grid.side && y >= 0 && y < self.grid.side {
            Some((y * self.grid.side + x) as usize)
        } else {
            None
        }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, color: Rgb, alpha: f32) {
        let Some(i) = self.idx(x, y) else {
            return;
        };
        let a = alpha.clamp(0.0, 1.0);
        if a <= 0.001 {
            return;
        }
        let dst = self.pixels[i];
        let inv = 1.0 - a;
        self.pixels[i] = [
            (f32::from(dst[0]) * inv + f32::from(color[0]) * a).round() as u8,
            (f32::from(dst[1]) * inv + f32::from(color[1]) * a).round() as u8,
            (f32::from(dst[2]) * inv + f32::from(color[2]) * a).round() as u8,
        ];
    }

    #[inline]
    fn set_px_tagged(&mut self, x: i32, y: i32, color: Rgb, alpha: f32, tag: u8) {
        let Some(i) = self.idx(x, y) else {
            return;
        };
        self.blend_px(x, y, color, alpha);
        if alpha >= 0.55 {
            self.tags[i] = tag;
        }
    }

    fn world_rect_px(&self, x0: i32, x1: i32, z0: i32, z1: i32) -> Option<(i32, i32, i32, i32)> {
        if x1 <= x0 || z1 <= z0 {
            return None;
        }
        let a = self.grid.world_to_px((x0, z0));
        let b = self.grid.world_to_px((x1, z1));
        let lo_x = (a.x.floor() as i32).max(0);
        let hi_x = (b.x.ceil() as i32).min(self.grid.side);
        let lo_y = (a.y.floor() as i32).max(0);
        let hi_y = (b.y.ceil() as i32).min(self.grid.side);
        (lo_x < hi_x && lo_y < hi_y).then_some((lo_x, hi_x, lo_y, hi_y))
    }

    fn fill_rect_mm(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, color: Rgb, alpha: f32) {
        let Some((lo_x, hi_x, lo_y, hi_y)) = self.world_rect_px(x0, x1, z0, z1) else {
            return;
        };
        for y in lo_y..hi_y {
            for x in lo_x..hi_x {
                self.blend_px(x, y, color, alpha);
            }
        }
    }

    /// Paints a layered *qinglü shanshui* waterway/lake rectangle with celadon shoreline gradient,
    /// feathered sumi bank outline, and subtle Song water wavelets (`水波纹`).
    fn draw_water_rect_mm(&mut self, x0: i32, x1: i32, z0: i32, z1: i32) {
        let Some((lo_x, hi_x, lo_y, hi_y)) = self.world_rect_px(x0, x1, z0, z1) else {
            return;
        };
        // Soft ink shoreline halo 1 px outside water edge
        for y in (lo_y - 1).max(0)..(hi_y + 1).min(self.grid.side) {
            for x in (lo_x - 1).max(0)..(hi_x + 1).min(self.grid.side) {
                let on_edge = x == lo_x - 1 || x == hi_x || y == lo_y - 1 || y == hi_y;
                if on_edge {
                    self.blend_px(x, y, WATER_SHORE_INK, 0.58);
                }
            }
        }
        for y in lo_y..hi_y {
            for x in lo_x..hi_x {
                let d_edge = (x - lo_x).min(hi_x - 1 - x).min(y - lo_y).min(hi_y - 1 - y);
                let depth_t = (d_edge as f32 / 8.0).clamp(0.0, 1.0);
                let mut col = lerp_rgb(WATER_SHALLOW, WATER_DEEP, depth_t);
                // Delicate hand-drawn horizontal wavelets
                let wave_phase = ((x as f32 * 0.42 + (y as f32 * 0.7).sin() * 1.6).sin()).abs();
                if d_edge >= 2 && (y % 5 == 0) && wave_phase > 0.84 {
                    col = lerp_rgb(col, WATER_WAVELET, 0.42);
                } else if d_edge == 0 {
                    col = lerp_rgb(col, WATER_SHORE_INK, 0.45);
                }
                self.set_px_tagged(x, y, col, 0.96, 1);
            }
        }
    }

    /// Paints a smooth meandering waterway or lake cove along a polyline of world mm points.
    fn draw_water_ribbon_mm(&mut self, pts: &[(i32, i32)], half_w_mm: i32) {
        if pts.len() < 2 {
            return;
        }
        let r_px = (half_w_mm as f32 / self.grid.mm_per_px as f32).max(1.5);
        for seg in pts.windows(2) {
            let a = self.grid.world_to_px(seg[0]);
            let b = self.grid.world_to_px(seg[1]);
            let min_x = ((a.x.min(b.x) - r_px - 2.0).floor() as i32).max(0);
            let max_x = ((a.x.max(b.x) + r_px + 2.0).ceil() as i32).min(self.grid.side - 1);
            let min_y = ((a.y.min(b.y) - r_px - 2.0).floor() as i32).max(0);
            let max_y = ((a.y.max(b.y) + r_px + 2.0).ceil() as i32).min(self.grid.side - 1);
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let dist = dist_point_seg(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), a, b);
                    if dist <= r_px + 1.4 {
                        if dist > r_px - 0.5 {
                            let bank_a = 1.0 - ((dist - (r_px - 0.5)) / 1.9).clamp(0.0, 1.0);
                            self.blend_px(x, y, WATER_SHORE_INK, bank_a * 0.62);
                        } else {
                            let depth_t = ((r_px - dist) / (r_px * 0.65).max(2.0)).clamp(0.0, 1.0);
                            let mut col = lerp_rgb(WATER_SHALLOW, WATER_DEEP, depth_t);
                            if (y % 5 == 0) && ((x as f32 * 0.45).sin().abs() > 0.85) {
                                col = lerp_rgb(col, WATER_WAVELET, 0.36);
                            }
                            self.set_px_tagged(x, y, col, 0.96, 1);
                        }
                    }
                }
            }
        }
    }

    /// Paints a warm-sandstone thoroughfare with delicate sepia ink edge borders.
    fn draw_road_rect_mm(&mut self, x0: i32, x1: i32, z0: i32, z1: i32) {
        let Some((lo_x, hi_x, lo_y, hi_y)) = self.world_rect_px(x0, x1, z0, z1) else {
            return;
        };
        for y in lo_y..hi_y {
            for x in lo_x..hi_x {
                let border = x == lo_x || x == hi_x - 1 || y == lo_y || y == hi_y - 1;
                if border {
                    self.blend_px(x, y, ROAD_EDGE_INK, 0.42);
                } else {
                    self.set_px_tagged(x, y, ROAD_FLAGSTONE, 0.88, 2);
                }
            }
        }
    }

    fn draw_road_segment_mm(&mut self, a_mm: (i32, i32), b_mm: (i32, i32), half_w_mm: i32) {
        let a = self.grid.world_to_px(a_mm);
        let b = self.grid.world_to_px(b_mm);
        let r_px = (half_w_mm as f32 / self.grid.mm_per_px as f32).max(1.2);
        let min_x = ((a.x.min(b.x) - r_px - 1.5).floor() as i32).max(0);
        let max_x = ((a.x.max(b.x) + r_px + 1.5).ceil() as i32).min(self.grid.side - 1);
        let min_y = ((a.y.min(b.y) - r_px - 1.5).floor() as i32).max(0);
        let max_y = ((a.y.max(b.y) + r_px + 1.5).ceil() as i32).min(self.grid.side - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let d = dist_point_seg(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), a, b);
                if d <= r_px + 0.9 {
                    if d > r_px - 0.5 {
                        self.blend_px(x, y, ROAD_EDGE_INK, 0.42);
                    } else {
                        self.set_px_tagged(x, y, ROAD_FLAGSTONE, 0.88, 2);
                    }
                }
            }
        }
    }

    /// Paints an unmistakable Northern Song arched bridge (`拱桥`) over water: soft drop shadow,
    /// warm sandstone deck, and twin vermilion-lacquer balustrades along the flanking sides.
    fn draw_arched_bridge_mm(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, span_ns: bool) {
        let Some((lo_x, hi_x, lo_y, hi_y)) = self.world_rect_px(x0, x1, z0, z1) else {
            return;
        };
        // Soft water drop shadow cast slightly SE
        for y in (lo_y + 1)..(hi_y + 2).min(self.grid.side) {
            for x in (lo_x + 1)..(hi_x + 2).min(self.grid.side) {
                self.blend_px(x, y, WATER_SHORE_INK, 0.34);
            }
        }
        let mid_x = (lo_x + hi_x) / 2;
        let mid_y = (lo_y + hi_y) / 2;
        for y in lo_y..hi_y {
            for x in lo_x..hi_x {
                let is_rail = if span_ns {
                    x == lo_x || x == hi_x - 1
                } else {
                    y == lo_y || y == hi_y - 1
                };
                let is_crown = if span_ns {
                    (y - mid_y).abs() <= 1
                } else {
                    (x - mid_x).abs() <= 1
                };
                let col = if is_rail {
                    BRIDGE_RAIL
                } else if is_crown {
                    lerp_rgb(BRIDGE_DECK, [252, 236, 198], 0.50)
                } else {
                    BRIDGE_DECK
                };
                self.set_px_tagged(x, y, col, 1.0, 3);
            }
        }
    }

    /// Paints a timber pier landing with subtle transverse decking lines and dark ink border.
    fn draw_pier_mm(&mut self, x0: i32, x1: i32, z0: i32, z1: i32) {
        let Some((lo_x, hi_x, lo_y, hi_y)) = self.world_rect_px(x0, x1, z0, z1) else {
            return;
        };
        for y in lo_y..hi_y {
            for x in lo_x..hi_x {
                let border = x == lo_x || x == hi_x - 1 || y == lo_y || y == hi_y - 1;
                let col = if border {
                    ROOF_EAVES_INK
                } else if y % 3 == 0 {
                    lerp_rgb(PIER_TIMBER, ROAD_EDGE_INK, 0.25)
                } else {
                    PIER_TIMBER
                };
                self.set_px_tagged(x, y, col, 0.96, 5);
            }
        }
    }

    /// Paints an authentic Northern Song *Pingjiang Tu* (`平江图`) pitched-roof building footprint:
    /// SE cast shadow, crisp ink eaves perimeter, slate/gilded roof slopes, and centered ridge beam.
    fn draw_song_building_mm(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, gilded: bool) {
        let Some((lo_x, hi_x, lo_y, hi_y)) = self.world_rect_px(x0, x1, z0, z1) else {
            return;
        };
        // Soft SE drop shadow
        for y in (lo_y + 2)..(hi_y + 2).min(self.grid.side) {
            for x in (lo_x + 2)..(hi_x + 2).min(self.grid.side) {
                self.blend_px(x, y, ROOF_SHADOW, 0.36);
            }
        }
        let w = (hi_x - lo_x).max(1);
        let h = (hi_y - lo_y).max(1);
        let horiz_ridge = w >= h;
        let mid_x = (lo_x + hi_x) / 2;
        let mid_y = (lo_y + hi_y) / 2;
        let roof_base = if gilded { PAVILION_GILT } else { ROOF_SLATE };
        let roof_shade = lerp_rgb(roof_base, ROOF_EAVES_INK, 0.22);
        let ridge_col = if gilded { [240, 212, 146] } else { ROOF_RIDGE };
        for y in lo_y..hi_y {
            for x in lo_x..hi_x {
                let border = x == lo_x || x == hi_x - 1 || y == lo_y || y == hi_y - 1;
                let on_ridge = if horiz_ridge {
                    h >= 5 && y == mid_y && x > lo_x + 1 && x < hi_x - 2
                } else {
                    w >= 5 && x == mid_x && y > lo_y + 1 && y < hi_y - 2
                };
                let lit_slope = if horiz_ridge { y < mid_y } else { x < mid_x };
                let col = if border {
                    ROOF_EAVES_INK
                } else if on_ridge {
                    ridge_col
                } else if lit_slope {
                    roof_base
                } else {
                    roof_shade
                };
                self.set_px_tagged(x, y, col, 0.96, 4);
            }
        }
    }

    /// Paints an octagonal Song pagoda or lakeside pavilion plan with concentric eaves and finial.
    fn draw_pagoda_mm(&mut self, cx_mm: i32, cz_mm: i32, radius_mm: i32) {
        let c = self.grid.world_to_px((cx_mm, cz_mm));
        let r = (radius_mm as f32 / self.grid.mm_per_px as f32).max(3.0);
        let min_x = ((c.x - r - 2.0).floor() as i32).max(0);
        let max_x = ((c.x + r + 3.0).ceil() as i32).min(self.grid.side - 1);
        let min_y = ((c.y - r - 2.0).floor() as i32).max(0);
        let max_y = ((c.y + r + 3.0).ceil() as i32).min(self.grid.side - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - c.x;
                let dy = y as f32 + 0.5 - c.y;
                // Octagonal metric
                let oct = dx
                    .abs()
                    .max(dy.abs())
                    .max((dx.abs() + dy.abs()) * std::f32::consts::FRAC_1_SQRT_2);
                if oct <= r {
                    let col = if oct > r - 1.1 {
                        ROOF_EAVES_INK
                    } else if oct < 1.3 {
                        [244, 212, 134]
                    } else if (oct / (r * 0.45)).fract() > 0.75 {
                        ROOF_EAVES_INK
                    } else {
                        PAVILION_GILT
                    };
                    self.set_px_tagged(x, y, col, 0.98, 4);
                } else if oct <= r + 1.8 && dx > 0.0 && dy > 0.0 {
                    self.blend_px(x, y, ROOF_SHADOW, 0.32);
                }
            }
        }
    }

    /// Paints an organic mineral-jade or peach-blossom foliage ink stipple cluster.
    fn draw_foliage_cluster_mm(&mut self, cx_mm: i32, cz_mm: i32, radius_mm: i32, peach: bool) {
        let c = self.grid.world_to_px((cx_mm, cz_mm));
        let r = (radius_mm as f32 / self.grid.mm_per_px as f32).clamp(1.6, 5.5);
        let min_x = ((c.x - r - 1.0).floor() as i32).max(0);
        let max_x = ((c.x + r + 1.0).ceil() as i32).min(self.grid.side - 1);
        let min_y = ((c.y - r - 1.0).floor() as i32).max(0);
        let max_y = ((c.y + r + 1.0).ceil() as i32).min(self.grid.side - 1);
        let base = if peach { FOLIAGE_PEACH } else { FOLIAGE_JADE };
        let dark = lerp_rgb(base, WATER_SHORE_INK, 0.45);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                // Never overwrite bridges or buildings with tree canopy blobs
                if let Some(i) = self.idx(x, y)
                    && matches!(self.tags[i], 3 | 4)
                {
                    continue;
                }
                let dx = x as f32 + 0.5 - c.x;
                let dy = y as f32 + 0.5 - c.y;
                let d = dx.hypot(dy);
                if d <= r {
                    let shade = if dx + dy > r * 0.45 { dark } else { base };
                    let a = (1.0 - (d / r).powi(2)) * 0.78 + 0.14;
                    self.blend_px(x, y, shade, a);
                }
            }
        }
    }

    /// Paints a subtle cinnabar diamond cartographic stamp for M106 outer crypts / citadel gates.
    fn draw_crypt_seal_mm(&mut self, cx_mm: i32, cz_mm: i32) {
        let c = self.grid.world_to_px((cx_mm, cz_mm)).round().as_ivec2();
        for dy in -4_i32..=4 {
            for dx in -4_i32..=4 {
                let man = dx.abs() + dy.abs();
                if man == 4 {
                    self.blend_px(c.x + dx, c.y + dy, CRYPT_SEAL, 0.90);
                } else if man <= 2 {
                    self.blend_px(c.x + dx, c.y + dy, [236, 198, 132], 0.85);
                } else if man == 3 {
                    self.blend_px(c.x + dx, c.y + dy, ROOF_EAVES_INK, 0.65);
                }
            }
        }
    }

    /// Paints subtle shanshui topographic contour bands from an elevation sampler (meters).
    fn paint_elevation_contours(
        &mut self,
        contour_step_m: f32,
        base_elev_m: f32,
        sample_m: impl Fn(f32, f32) -> f32,
    ) {
        let side = self.grid.side;
        let mut h_grid = vec![0.0f32; (side * side) as usize];
        for y in 0..side {
            for x in 0..side {
                let (wx_mm, wz_mm) = self
                    .grid
                    .px_to_world(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                h_grid[(y * side + x) as usize] =
                    sample_m(wx_mm as f32 * 0.001, wz_mm as f32 * 0.001);
            }
        }
        let inv_step = 1.0 / contour_step_m.max(0.5);
        for y in 0..side {
            for x in 0..side {
                let i = (y * side + x) as usize;
                let h = h_grid[i];
                let rel = (h - base_elev_m).max(0.0);
                if rel > 0.6 {
                    let t = (rel / (contour_step_m * 6.5)).clamp(0.0, 1.0);
                    let wash = lerp_rgb(HILL_WASH, HILL_HIGH, t);
                    self.blend_px(x, y, wash, 0.14 + t * 0.34);
                }
                if x + 1 < side && y + 1 < side {
                    let b0 = (h * inv_step).floor() as i32;
                    let bx = (h_grid[i + 1] * inv_step).floor() as i32;
                    let by = (h_grid[i + side as usize] * inv_step).floor() as i32;
                    if b0 != bx || b0 != by {
                        self.blend_px(x, y, HILL_CONTOUR, 0.34);
                    }
                }
            }
        }
    }

    /// Applies aged Xuan-paper horizontal fiber texture + faint Song survey grid lines and converts
    /// into a GPU-ready `Rgba8UnormSrgb` `Image`.
    fn into_image(self, dark_rubbing: bool) -> Image {
        let side = self.grid.side as u32;
        let mut data = Vec::with_capacity(self.pixels.len() * 4);
        for (idx, c) in self.pixels.into_iter().enumerate() {
            let x = idx as u32 % side;
            let y = idx as u32 / side;
            // Subtle horizontal mulberry-paper fiber grain
            let fiber = (((x * 13 + y * 59 + (x ^ y) * 7) % 13) as i32 - 6)
                + if y.is_multiple_of(3) { 1 } else { 0 };
            let grid_line = if x.is_multiple_of(32) || y.is_multiple_of(32) {
                if dark_rubbing { 5 } else { -5 }
            } else {
                0
            };
            let delta = (fiber / 2) + grid_line;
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

    /// Deterministic FNV-1a digest of the rendered cartographic pixel buffer (for unit tests).
    #[cfg(test)]
    pub(crate) fn content_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for px in &self.pixels {
            for &b in px {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
        }
        h
    }

    #[cfg(test)]
    pub(crate) fn sample_tag_mm(&self, pos_mm: (i32, i32)) -> u8 {
        let p = self.grid.world_to_px(pos_mm).floor().as_ivec2();
        self.idx(p.x, p.y).map_or(0, |i| self.tags[i])
    }

    #[cfg(test)]
    pub(crate) fn sample_rgb_mm(&self, pos_mm: (i32, i32)) -> Rgb {
        let p = self.grid.world_to_px(pos_mm).floor().as_ivec2();
        self.idx(p.x, p.y).map_or([0, 0, 0], |i| self.pixels[i])
    }

    #[cfg(test)]
    pub(crate) fn unique_color_count_in_crop(&self, focus_mm: (i32, i32), half_z_mm: f32) -> usize {
        use std::collections::HashSet;
        let (rect, _, _, _) = self.grid.clamped_window(focus_mm, half_z_mm);
        let x0 = (rect.min.x.floor() as i32).max(0);
        let x1 = (rect.max.x.ceil() as i32).min(self.grid.side);
        let y0 = (rect.min.y.floor() as i32).max(0);
        let y1 = (rect.max.y.ceil() as i32).min(self.grid.side);
        let mut seen = HashSet::new();
        for y in y0..y1 {
            for x in x0..x1 {
                if let Some(i) = self.idx(x, y) {
                    let c = self.pixels[i];
                    seen.insert((c[0] >> 3, c[1] >> 3, c[2] >> 3));
                }
            }
        }
        seen.len()
    }

    #[cfg(test)]
    pub(crate) fn crop_hash(&self, focus_mm: (i32, i32), half_z_mm: f32) -> u64 {
        let (rect, _, _, _) = self.grid.clamped_window(focus_mm, half_z_mm);
        let x0 = (rect.min.x.floor() as i32).max(0);
        let x1 = (rect.max.x.ceil() as i32).min(self.grid.side);
        let y0 = (rect.min.y.floor() as i32).max(0);
        let y1 = (rect.max.y.ceil() as i32).min(self.grid.side);
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for y in y0..y1 {
            for x in x0..x1 {
                if let Some(i) = self.idx(x, y) {
                    for &b in &self.pixels[i] {
                        h ^= u64::from(b);
                        h = h.wrapping_mul(0x0100_0000_01b3);
                    }
                }
            }
        }
        h
    }
}

#[inline]
fn lerp_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    [
        (f32::from(a[0]) * inv + f32::from(b[0]) * t).round() as u8,
        (f32::from(a[1]) * inv + f32::from(b[1]) * t).round() as u8,
        (f32::from(a[2]) * inv + f32::from(b[2]) * t).round() as u8,
    ]
}

#[inline]
fn dist_point_seg(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq <= 1e-5 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

// ── 31/31 Region Cartographic Builders ──────────────────────────────────────────────────────────

/// Renders the `1024×1024` Northern Song ink-scroll master chart covering all `13` Core Hub regions
/// (`R01–R13`: Qinghe Town, Herb Valley, South Fishery, Northern Frontier, Wudang, Bianjing,
/// Windcliff Citadel, Qilian Desert & Snow Peak, Suzhou Peach Terrace, Huashan, Emei, Quanzhou,
/// Songshan Shaolin).
pub(crate) fn build_core_hub_canvas(scene: &SettlementScene) -> CartographicCanvas {
    let mut c = CartographicCanvas::new(ChartGrid::core_hub(), PAPER_WARM);

    // 1. Subtle topographic elevation contours from `geo_field` (Qilian desert/alpine peak)
    //    plus mound & mountain terrace elevation reliefs across Wudang/Huashan/Emei/Shaolin/Windcliff
    c.paint_elevation_contours(2.2, 0.2, |wx_m, wz_m| {
        let h_geo = scene
            .geo_field
            .sample_height_mm((wx_m * 1000.0) as i32, (wz_m * 1000.0) as i32)
            .map_or(0.0, |mm| mm as f32 * 0.001);
        h_geo.max(0.0)
    });

    // 2. Ground floors (streets, lawns, farmland, paths)
    for f in &scene.floors {
        if f.floor_level != 0 || f.building_id.is_some() {
            continue;
        }
        match f.style {
            FloorStyle::FlagstoneStreet | FloorStyle::ClaySettsLane | FloorStyle::RiverApron => {
                c.draw_road_rect_mm(f.min_x, f.max_x, f.min_z, f.max_z);
            }
            FloorStyle::DirtTrail => {
                c.fill_rect_mm(f.min_x, f.max_x, f.min_z, f.max_z, [202, 186, 148], 0.72);
            }
            FloorStyle::FarmlandSoil => {
                c.fill_rect_mm(f.min_x, f.max_x, f.min_z, f.max_z, FARMLAND_OCHRE, 0.78);
            }
            FloorStyle::WoodlandFloor | FloorStyle::ManicuredLawn => {
                c.fill_rect_mm(f.min_x, f.max_x, f.min_z, f.max_z, MEADOW_SAGE, 0.72);
            }
            _ => {
                c.fill_rect_mm(f.min_x, f.max_x, f.min_z, f.max_z, [212, 198, 162], 0.65);
            }
        }
    }

    // 3. Elevated mountain terraces & hill mounds (Wudang, Windcliff, Huashan, Emei, Shaolin)
    for m in &scene.mounds {
        let rx = m.rx_mm.max(2_000);
        let rz = m.rz_mm.max(2_000);
        let p0 = c.grid.world_to_px((m.x_mm - rx, m.z_mm - rz));
        let p1 = c.grid.world_to_px((m.x_mm + rx, m.z_mm + rz));
        let cx = (p0.x + p1.x) * 0.5;
        let cy = (p0.y + p1.y) * 0.5;
        let rad_x = ((p1.x - p0.x) * 0.5).max(1.5);
        let rad_y = ((p1.y - p0.y) * 0.5).max(1.5);
        for y in (p0.y.floor() as i32).max(0)..(p1.y.ceil() as i32).min(c.grid.side) {
            for x in (p0.x.floor() as i32).max(0)..(p1.x.ceil() as i32).min(c.grid.side) {
                let d = ((x as f32 - cx) / rad_x).hypot((y as f32 - cy) / rad_y);
                if d <= 1.0 {
                    c.blend_px(x, y, HILL_WASH, (1.0 - d) * 0.42);
                    if (d - 0.85).abs() < 0.08 || (d - 0.50).abs() < 0.08 {
                        c.blend_px(x, y, HILL_CONTOUR, 0.42);
                    }
                }
            }
        }
    }
    for plat in &scene.terrain_platforms {
        c.fill_rect_mm(
            plat.min_x, plat.max_x, plat.min_z, plat.max_z, HILL_WASH, 0.36,
        );
        if let Some((lx, hx, ly, hy)) =
            c.world_rect_px(plat.min_x, plat.max_x, plat.min_z, plat.max_z)
        {
            for x in lx..hx {
                c.blend_px(x, ly, HILL_CONTOUR, 0.52);
                c.blend_px(x, hy - 1, HILL_CONTOUR, 0.52);
            }
            for y in ly..hy {
                c.blend_px(lx, y, HILL_CONTOUR, 0.52);
                c.blend_px(hx - 1, y, HILL_CONTOUR, 0.52);
            }
        }
    }

    // 4. Curved paths & regional roads
    for seg in &scene.curved_paths {
        let yaw = f32::from(seg.yaw_u16) * (std::f32::consts::TAU / 65_536.0);
        let half_l = seg.length_mm as f32 * 0.5;
        let dx = (yaw.cos() * half_l).round() as i32;
        let dz = (yaw.sin() * half_l).round() as i32;
        c.draw_road_segment_mm(
            (seg.cx_mm - dx, seg.cz_mm - dz),
            (seg.cx_mm + dx, seg.cz_mm + dz),
            (seg.width_mm / 2).max(900),
        );
    }

    // 5. Waterways: Qinghe main canal, Scholar Lotus Pond, Woodland Creeks, Qilian river & oasis,
    //    and Quanzhou harbor bay
    let canal = SettlementScene::CANAL_HALF_LENGTH_MM;
    c.draw_water_rect_mm(-canal, canal, scene.canal_min_z, scene.canal_max_z);
    c.draw_water_rect_mm(
        scene.pond.min_x,
        scene.pond.max_x,
        scene.pond.min_z,
        scene.pond.max_z,
    );
    for ck in &scene.woodland_creeks {
        c.draw_water_rect_mm(ck.min_x, ck.max_x, ck.min_z, ck.max_z);
        c.draw_arched_bridge_mm(
            ck.bridge_min_x,
            ck.bridge_max_x,
            ck.min_z - 500,
            ck.max_z + 500,
            true,
        );
    }
    // Qilian meandering glacier river & Crescent Oasis (`月牙泉`)
    let qilian_river: Vec<(i32, i32)> = (0..=18)
        .map(|i| {
            let x_m = 122.0 + i as f32 * 6.5;
            let z_m = river_center_z(x_m);
            ((x_m * 1000.0) as i32, (z_m * 1000.0) as i32)
        })
        .collect();
    let avg_half_w = (river_half_width(168.0) * 1000.0) as i32;
    c.draw_water_ribbon_mm(&qilian_river, avg_half_w);
    let ox = (GEO_OASIS_CX_M * 1000.0) as i32;
    let oz = (GEO_OASIS_CZ_M * 1000.0) as i32;
    c.draw_water_ribbon_mm(
        &[
            (ox - 5_500, oz - 1_200),
            (ox, oz + 1_600),
            (ox + 5_500, oz - 1_000),
        ],
        3_600,
    );
    // Quanzhou harbor water apron north of the jetties (`R12`, around x=54m, z=-188..-166m)
    c.draw_water_rect_mm(12_000, 102_000, -214_000, -172_000);

    // 6. Arched bridges & timber piers over water (drawn strictly AFTER water!)
    for b in &scene.bridges {
        let span_ns = (scene.canal_max_z - scene.canal_min_z) >= (b.max_x - b.min_x) / 2;
        c.draw_arched_bridge_mm(
            b.min_x,
            b.max_x,
            scene.canal_min_z - 700,
            scene.canal_max_z + 700,
            span_ns,
        );
    }
    for p in &scene.piers {
        c.draw_pier_mm(p.min_x, p.max_x, p.min_z, p.max_z);
    }

    // 7. Architectural footprints in *Pingjiang Tu* pitched-roof ink style
    for b in &scene.buildings {
        let gilded = b.name_zh.contains("樊楼")
            || b.name_zh.contains("紫霄")
            || b.name_zh.contains("大雄")
            || b.name_zh.contains("金顶")
            || b.name_zh.contains("醉仙")
            || b.name_zh.contains("市舶");
        c.draw_song_building_mm(b.min_x, b.max_x, b.min_z, b.max_z, gilded);
    }
    for st in &scene.stalls {
        c.draw_song_building_mm(
            st.x_mm - st.half_w_mm,
            st.x_mm + st.half_w_mm,
            st.z_mm - st.half_d_mm,
            st.z_mm + st.half_d_mm,
            false,
        );
    }
    for fh in &scene.rural_farmhouses {
        let hw = fh.width_mm / 2;
        let hd = fh.depth_mm / 2;
        c.draw_song_building_mm(
            fh.x_mm - hw,
            fh.x_mm + hw,
            fh.z_mm - hd,
            fh.z_mm + hd,
            false,
        );
    }
    for ts in &scene.tea_sheds {
        let hw = ts.width_mm / 2;
        let hd = ts.depth_mm / 2;
        c.draw_song_building_mm(
            ts.x_mm - hw,
            ts.x_mm + hw,
            ts.z_mm - hd,
            ts.z_mm + hd,
            false,
        );
    }
    for gz in &scene.gazebos {
        c.draw_pagoda_mm(gz.x_mm, gz.z_mm, gz.radius_mm.max(2_200));
    }
    for wt in &scene.watchtowers {
        let hs = wt.half_span_mm.max(1_800);
        c.draw_song_building_mm(wt.x_mm - hs, wt.x_mm + hs, wt.z_mm - hs, wt.z_mm + hs, true);
    }
    for pitch in qinghe::layout::PITCHES {
        let fp = pitch.footprint();
        c.draw_song_building_mm(
            fp.centre.0 - fp.half.0,
            fp.centre.0 + fp.half.0,
            fp.centre.1 - fp.half.1,
            fp.centre.1 + fp.half.1,
            false,
        );
    }
    for fp in qinghe::layout::ARCH_FEET
        .into_iter()
        .chain([qinghe::TABLE, qinghe::SHELF])
    {
        c.fill_rect_mm(
            fp.centre.0 - fp.half.0,
            fp.centre.0 + fp.half.0,
            fp.centre.1 - fp.half.1,
            fp.centre.1 + fp.half.1,
            BRIDGE_RAIL,
            0.85,
        );
    }

    // 8. Organic foliage ink-stipple trees (peach accent in Suzhou Peach Terrace)
    for t in &scene.trees {
        let is_peach = t.z_mm > 125_000 && t.x_mm.abs() < 48_000;
        c.draw_foliage_cluster_mm(t.x_mm, t.z_mm, 1_450, is_peach);
    }

    // 9. Raid / citadel seals
    for rs in &scene.raid_sites {
        c.draw_crypt_seal_mm(rs.altar_x_mm, rs.altar_z_mm);
    }

    c
}

/// Renders the dedicated `384×384` Lin'an West Lake (`R14`, `临安西湖`) Song ink-scroll chart,
/// explicitly rendering the shoreline contour, lakeside pavilions, Leifeng Pagoda, timber pier,
/// Su Causeway, and the **20.9 m arched bridge (`linan::ARCH`)** over celadon water.
pub(crate) fn build_west_lake_canvas() -> CartographicCanvas {
    let mut c = CartographicCanvas::new(ChartGrid::west_lake(), PAPER_WARM);

    // 1. Lush lakeside hillsides & subtle ink contours on outer banks
    for b in linan::BANKS {
        let r = b.rect;
        c.fill_rect_mm(r.left, r.right, r.north, r.south, MEADOW_SAGE, 0.78);
    }
    c.paint_elevation_contours(2.5, 0.6, |wx_m, wz_m| {
        let dx = wx_m - linan::X as f32 * 0.001;
        let dz = wz_m - linan::Z as f32 * 0.001;
        // Rolling West Lake hills rising gently beyond the shoreline (`±54 m`)
        let radial = (dx / 56.0).hypot((dz + 9.0) / 40.0);
        if radial <= 0.96 {
            0.0
        } else {
            let rim = radial - 0.96;
            (rim * 9.5 + (dx * 0.06).sin() * 1.4 + (dz * 0.05).cos() * 1.2).max(0.0)
        }
    });

    // 2. Broad West Lake celadon water basin (`linan::WATER`)
    c.draw_water_rect_mm(
        linan::WATER.left,
        linan::WATER.right,
        linan::WATER.north,
        linan::WATER.south,
    );

    // 3. Walkable stone causeway, Leifeng Forecourt, Longjing Tea Terrace, and Timber Pier
    c.draw_road_rect_mm(
        linan::CAUSEWAY.rect.left,
        linan::CAUSEWAY.rect.right,
        linan::CAUSEWAY.rect.north,
        linan::CAUSEWAY.rect.south,
    );
    c.draw_road_rect_mm(
        linan::FORECOURT.rect.left,
        linan::FORECOURT.rect.right,
        linan::FORECOURT.rect.north,
        linan::FORECOURT.rect.south,
    );
    c.draw_road_rect_mm(
        linan::TERRACE.rect.left,
        linan::TERRACE.rect.right,
        linan::TERRACE.rect.north,
        linan::TERRACE.rect.south,
    );
    for curb in linan::CURBS {
        c.fill_rect_mm(
            curb.left,
            curb.right,
            curb.north,
            curb.south,
            ROAD_EDGE_INK,
            0.75,
        );
    }
    c.draw_pier_mm(
        linan::PIER.rect.left,
        linan::PIER.rect.right,
        linan::PIER.rect.north,
        linan::PIER.rect.south,
    );

    // 4. The **20.9 m Su Causeway Arched Bridge** (`linan::ARCH`: z = -13_000..+7_900, x = ±2_400)
    //    drawn prominently AFTER water with vermilion balustrades + arched sandstone deck!
    c.draw_arched_bridge_mm(
        linan::ARCH.left,
        linan::ARCH.right,
        linan::ARCH.north,
        linan::ARCH.south,
        true,
    );

    // 5. Leifeng Pagoda octagonal roof plan, Longjing Tea Pavilion, and moored painted skiffs
    c.draw_pagoda_mm(linan::X, linan::PAGODA_Z, 5_600);
    c.draw_song_building_mm(
        linan::TERRACE.rect.left + 2_200,
        linan::TERRACE.rect.right - 2_200,
        linan::CAUSEWAY.rect.south + 400,
        linan::TERRACE.rect.south - 800,
        true,
    );
    // Berthed passenger pleasure boat at West Pier & two anchored houseboats
    c.draw_song_building_mm(
        linan::PIER_X - 1_200,
        linan::PIER_X + 1_200,
        linan::BERTH_Z - 2_600,
        linan::BERTH_Z + 2_600,
        true,
    );
    for (hx, hz) in linan::HOUSEBOATS {
        c.draw_song_building_mm(hx - 2_400, hx + 2_400, hz - 1_100, hz + 1_100, false);
    }

    // 6. All 40 authored lakeside willows & peach trees (`linan::grove::BANK`)
    for planting in linan::grove::BANK {
        let is_peach = matches!(planting.growth, linan::grove::Growth::Peach);
        c.draw_foliage_cluster_mm(
            planting.centre.0,
            planting.centre.1,
            planting.radius.clamp(1_200, 2_300),
            is_peach,
        );
    }

    c
}

/// Renders a deterministic, region-accurate `256×256` Northern Song ink-scroll chart for any of the
/// 17 outer continent macro regions (`R15–R31`), fusing real continent elevation contours,
/// region-specific waterways/bridges/harbors/walls/mountain stairs, M102 cutaway city interiors,
/// M68 regional venue footprints, and M106 outer crypt seals.
pub(crate) fn build_outer_region_canvas(region: WorldRegionId) -> CartographicCanvas {
    let desc = descriptor_for_region(region);
    let anchor = desc.anchor_mm;
    let paper = match desc.climate {
        RegionalClimate::HexiArid => PAPER_ARID,
        RegionalClimate::AlpineHighland => PAPER_COOL,
        RegionalClimate::ShuBasinMist | RegionalClimate::JiangnanHumid => PAPER_MIST,
        _ => PAPER_WARM,
    };
    let mut c = CartographicCanvas::new(ChartGrid::outer_region(anchor), paper);

    // 1. Real continent terrain elevation contours + regional relief signature
    let seed = 42u64;
    let ax_m = anchor.0 as f32 * 0.001;
    let az_m = anchor.1 as f32 * 0.001;
    let base_h = sample_continent_ground_height_m(seed, ax_m, az_m);
    let relief_amp = match desc.climate {
        RegionalClimate::AlpineHighland => 12.0,
        RegionalClimate::HexiArid => 6.5,
        RegionalClimate::SteppeFrontier => 7.5,
        _ => 4.5,
    };
    let reg_phase = (region as u8) as f32 * 1.17;
    c.paint_elevation_contours(2.4, base_h - 0.5, |wx_m, wz_m| {
        let dx = wx_m - ax_m;
        let dz = wz_m - az_m;
        let cont = sample_continent_ground_height_m(seed, wx_m, wz_m);
        let radial = (dx.hypot(dz) / 88.0).clamp(0.0, 1.4);
        let ridge = ((dx * 0.035 + reg_phase).sin() * (dz * 0.031 - reg_phase).cos() + 1.0)
            * 0.5
            * relief_amp
            * radial;
        cont + ridge
    });

    // 2. Imperial highway (`官道`) if passing nearby + region-authentic main avenues
    for py in 0..c.grid.side {
        for px in 0..c.grid.side {
            let (wx, wz) = c
                .grid
                .px_to_world(Vec2::new(px as f32 + 0.5, py as f32 + 0.5));
            let (d_ns, d_ew) = sample_imperial_road(wx as f32 * 0.001, wz as f32 * 0.001);
            if d_ns < 4.0 || d_ew < 4.0 {
                c.set_px_tagged(px, py, ROAD_FLAGSTONE, 0.72, 2);
            }
        }
    }
    // Cross-axial Song town thoroughfares centered on region anchor
    c.draw_road_rect_mm(
        anchor.0 - 52_000,
        anchor.0 + 52_000,
        anchor.1 - 3_400,
        anchor.1 + 3_400,
    );
    c.draw_road_rect_mm(
        anchor.0 - 3_400,
        anchor.0 + 3_400,
        anchor.1 - 52_000,
        anchor.1 + 52_000,
    );

    // 3. Signature regional geography: waterways, harbors, gorges, bridges, city walls, & stairs
    paint_outer_region_signature(&mut c, region, anchor, desc.cultural_archetype);

    // 4. REAL M102 cutaway flagship city interior buildings (`build_macro_city_interior`)
    if let Some(interior) = build_macro_city_interior(region) {
        // Connect flagship courtyard to central avenue
        let fx = interior.anchor_x_mm;
        let fz = interior.anchor_z_mm;
        c.draw_road_segment_mm(anchor, (fx, fz), 2_600);
        for room in &interior.rooms {
            let gilded = matches!(
                room.role,
                jianghu_world::CutawayRoomRole::FrontHall
                    | jianghu_world::CutawayRoomRole::RitualSanctuary
                    | jianghu_world::CutawayRoomRole::GuildExchange
                    | jianghu_world::CutawayRoomRole::LectureHall
            );
            c.draw_song_building_mm(
                room.min_x_mm,
                room.max_x_mm,
                room.min_z_mm,
                room.max_z_mm,
                gilded,
            );
        }
    }

    // 5. REAL M68 regional venue footprints (`RegionRegistry::venues_for_region`)
    let venues = RegionRegistry::venues_for_region(region);
    for (idx, v) in venues.iter().enumerate() {
        c.draw_road_segment_mm(anchor, (v.x_mm, v.z_mm), 1_900);
        let (hw, hd, gilded) = match v.archetype {
            VenueArchetype::HarborPier => {
                c.draw_pier_mm(
                    v.x_mm - 5_500,
                    v.x_mm + 5_500,
                    v.z_mm - 3_200,
                    v.z_mm + 3_200,
                );
                continue;
            }
            VenueArchetype::BridgeGate => {
                c.draw_arched_bridge_mm(
                    v.x_mm - 4_800,
                    v.x_mm + 4_800,
                    v.z_mm - 2_600,
                    v.z_mm + 2_600,
                    false,
                );
                continue;
            }
            VenueArchetype::MonasticHall
            | VenueArchetype::Academy
            | VenueArchetype::ExchangeBank => (5_800, 4_600, true),
            VenueArchetype::GuardPost => (4_200, 4_200, true),
            _ => (4_800 + (idx as i32 % 2) * 900, 3_600, false),
        };
        c.draw_song_building_mm(v.x_mm - hw, v.x_mm + hw, v.z_mm - hd, v.z_mm + hd, gilded);
    }

    // 6. REAL M106 secret crypt entrance seal & outer boss arena contour ring
    if let Some(crypt) = secret_crypt_entrance_for_region(region) {
        c.draw_road_segment_mm(anchor, (crypt.entrance_x_mm, crypt.entrance_z_mm), 1_500);
        c.draw_crypt_seal_mm(crypt.entrance_x_mm, crypt.entrance_z_mm);
    }
    if let Some(boss) = outer_boss_spec_for_region(region) {
        let p = c
            .grid
            .world_to_px((boss.arena_center_x_mm, boss.arena_center_z_mm));
        let r = (jianghu_world::MIN_BOSS_ARENA_RADIUS_MM as f32 / c.grid.mm_per_px as f32)
            .clamp(4.0, 14.0);
        let min_x = ((p.x - r - 1.0).floor() as i32).max(0);
        let max_x = ((p.x + r + 1.0).ceil() as i32).min(c.grid.side - 1);
        let min_y = ((p.y - r - 1.0).floor() as i32).max(0);
        let max_y = ((p.y + r + 1.0).ceil() as i32).min(c.grid.side - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let d = (x as f32 + 0.5 - p.x).hypot(y as f32 + 0.5 - p.y);
                if (d - r).abs() <= 0.85 {
                    c.blend_px(x, y, CRYPT_SEAL, 0.55);
                }
            }
        }
    }

    // 7. Deterministic biome foliage groves framing the settlement outskirts
    let grove_count = if desc.climate == RegionalClimate::HexiArid {
        10
    } else {
        26
    };
    for i in 0..grove_count {
        let h = jianghu_core::rng::mix_u64(
            ((region as u64 + 1) * 0x9E37_79B9) ^ (i as u64 * 0x517C_C1B7),
        );
        let ang = ((h & 0xFFFF) as f32 / 65_536.0) * std::f32::consts::TAU;
        let dist_mm = 32_000.0 + (((h >> 16) & 0xFFFF) as f32 / 65_536.0) * 58_000.0;
        let gx = anchor.0 + (ang.cos() * dist_mm) as i32;
        let gz = anchor.1 + (ang.sin() * dist_mm) as i32;
        let peach = matches!(
            region,
            WorldRegionId::YangzhouCanal | WorldRegionId::WuchangYellowCrane
        ) && i % 5 == 0;
        c.draw_foliage_cluster_mm(gx, gz, 2_600, peach);
    }

    c
}

/// Paints each outer city's authentic Song geographical landmark (rivers, canals, harbors, gorges,
/// fortified walls, mountain stairs, pagodas, kilns, salt wells, oasis).
fn paint_outer_region_signature(
    c: &mut CartographicCanvas,
    region: WorldRegionId,
    (ax, az): (i32, i32),
    archetype: CulturalArchetype,
) {
    match region {
        WorldRegionId::ChengduBrocade => {
            // Winding Brocade River (`濯锦江`) + arched stone bridge + lush bamboo banks
            let pts = [
                (ax - 95_000, az + 46_000),
                (ax - 35_000, az + 24_000),
                (ax + 24_000, az + 18_000),
                (ax + 95_000, az - 18_000),
            ];
            c.draw_water_ribbon_mm(&pts, 7_500);
            c.draw_arched_bridge_mm(ax - 5_500, ax + 5_500, az + 10_000, az + 32_000, true);
        }
        WorldRegionId::DunhuangMogao => {
            // Western Mogao sandstone cliff rampart + Eastern Crescent Oasis (`月牙泉`)
            c.fill_rect_mm(
                ax - 95_000,
                ax - 36_000,
                az - 85_000,
                az + 85_000,
                HILL_HIGH,
                0.45,
            );
            c.draw_song_building_mm(ax - 44_000, ax - 30_000, az - 14_000, az + 14_000, true);
            c.draw_water_ribbon_mm(
                &[
                    (ax + 16_000, az - 12_000),
                    (ax + 28_000, az + 2_000),
                    (ax + 40_000, az - 10_000),
                ],
                6_400,
            );
        }
        WorldRegionId::LuoyangLongmen => {
            // Yi River (`伊水`) N–S channel + arched stone bridge + southern imperial peony garden
            c.draw_water_ribbon_mm(
                &[
                    (ax - 28_000, az - 95_000),
                    (ax - 22_000, az),
                    (ax - 26_000, az + 95_000),
                ],
                9_000,
            );
            c.draw_arched_bridge_mm(ax - 36_000, ax - 10_000, az - 4_500, az + 4_500, false);
            c.fill_rect_mm(
                ax + 8_000,
                ax + 48_000,
                az + 10_000,
                az + 44_000,
                MEADOW_SAGE,
                0.72,
            );
            c.draw_pagoda_mm(ax + 28_000, az + 26_000, 4_800);
        }
        WorldRegionId::YangzhouCanal => {
            // Grand Canal E–W waterway + arched white-jade Twenty-Four Bridge (`二十四桥`)
            c.draw_water_rect_mm(ax - 96_000, ax + 96_000, az - 24_000, az - 6_000);
            c.draw_arched_bridge_mm(ax - 5_500, ax + 5_500, az - 26_000, az - 4_000, true);
            c.draw_pier_mm(ax + 18_000, ax + 34_000, az - 8_000, az + 2_000);
        }
        WorldRegionId::YanyunPass => {
            // Fortified northern stone wall (`居庸雄关`) with crenelated bastions & beacon tower
            c.draw_song_building_mm(ax - 84_000, ax + 84_000, az - 28_000, az - 20_000, false);
            c.draw_song_building_mm(ax - 12_000, ax + 12_000, az - 32_000, az - 16_000, true);
            c.draw_pagoda_mm(ax + 44_000, az - 24_000, 5_200);
        }
        WorldRegionId::GuangzhouFanfang => {
            // Pearl River deep harbor bay to the south + trade jetties + circular Huaisheng Minaret
            c.draw_water_rect_mm(ax - 98_000, ax + 98_000, az + 20_000, az + 96_000);
            c.draw_pier_mm(ax - 28_000, ax - 16_000, az + 14_000, az + 36_000);
            c.draw_pier_mm(ax + 14_000, ax + 26_000, az + 14_000, az + 36_000);
            c.draw_pagoda_mm(ax - 18_000, az - 16_000, 5_800);
        }
        WorldRegionId::TaishanAscent => {
            // Eighteen-Bend stone stairway (`十八盘`) climbing north to Southern Gate of Heaven
            c.draw_road_rect_mm(ax - 5_500, ax + 5_500, az - 72_000, az + 68_000);
            c.draw_song_building_mm(ax - 14_000, ax + 14_000, az - 38_000, az - 26_000, true);
            c.draw_pagoda_mm(ax, az - 62_000, 6_400);
        }
        WorldRegionId::HengshanYuelu => {
            // Xiang mountain creek + arched bridge + Yuelu Academy walled scholar courtyard
            c.draw_water_ribbon_mm(
                &[
                    (ax - 88_000, az + 36_000),
                    (ax, az + 24_000),
                    (ax + 88_000, az + 30_000),
                ],
                5_500,
            );
            c.draw_arched_bridge_mm(ax - 4_800, ax + 4_800, az + 16_000, az + 32_000, true);
            c.fill_rect_mm(
                ax - 26_000,
                ax + 26_000,
                az - 32_000,
                az + 8_000,
                MEADOW_SAGE,
                0.60,
            );
        }
        WorldRegionId::JianmenPass => {
            // Twin sheer Shu cliff walls framing the fortified gorge pass + plank road
            c.fill_rect_mm(
                ax - 95_000,
                ax - 18_000,
                az - 90_000,
                az + 90_000,
                HILL_HIGH,
                0.52,
            );
            c.fill_rect_mm(
                ax + 18_000,
                ax + 95_000,
                az - 90_000,
                az + 90_000,
                HILL_HIGH,
                0.52,
            );
            c.draw_song_building_mm(ax - 22_000, ax + 22_000, az - 24_000, az - 14_000, true);
        }
        WorldRegionId::BaidiThreeGorges => {
            // Dramatic Qutang Yangtze river gorge to the south + hilltop Baidi walled citadel
            c.draw_water_ribbon_mm(
                &[
                    (ax - 98_000, az + 34_000),
                    (ax - 10_000, az + 26_000),
                    (ax + 98_000, az + 42_000),
                ],
                15_000,
            );
            c.draw_pier_mm(ax - 8_000, ax + 8_000, az + 8_000, az + 20_000);
            c.draw_song_building_mm(ax - 22_000, ax + 22_000, az - 30_000, az - 16_000, true);
        }
        WorldRegionId::JingdezhenKiln => {
            // Chang River along eastern edge + porcelain wharf + climbing hillside dragon kiln (`龙窑`)
            c.draw_water_ribbon_mm(
                &[
                    (ax + 34_000, az - 94_000),
                    (ax + 28_000, az),
                    (ax + 38_000, az + 94_000),
                ],
                9_000,
            );
            c.draw_arched_bridge_mm(ax + 16_000, ax + 42_000, az - 4_500, az + 4_500, false);
            c.draw_song_building_mm(ax - 36_000, ax - 12_000, az - 22_000, az - 12_000, true);
        }
        WorldRegionId::WuchangYellowCrane => {
            // Broad Yangtze–Han confluence to the west + octagonal Yellow Crane Tower (`黄鹤楼`)
            c.draw_water_rect_mm(ax - 98_000, ax - 24_000, az - 96_000, az + 96_000);
            c.draw_pier_mm(ax - 30_000, ax - 16_000, az - 6_000, az + 10_000);
            c.draw_pagoda_mm(ax + 10_000, az - 14_000, 6_600);
        }
        WorldRegionId::LushanWhiteDeer => {
            // Mountain cascade stream + arched scholar bridge + White Deer Academy pines
            c.draw_water_ribbon_mm(
                &[
                    (ax - 68_000, az - 74_000),
                    (ax - 12_000, az - 14_000),
                    (ax + 44_000, az + 76_000),
                ],
                5_200,
            );
            c.draw_arched_bridge_mm(ax - 18_000, ax - 6_000, az - 20_000, az - 8_000, true);
            c.draw_pagoda_mm(ax + 18_000, az - 22_000, 4_800);
        }
        WorldRegionId::BianheCanalLock => {
            // Bianhe Grand Canal + twin pound-lock sluice basin + arched haulage bridge
            c.draw_water_rect_mm(ax - 96_000, ax + 96_000, az - 20_000, az - 4_000);
            c.draw_song_building_mm(ax - 18_000, ax - 12_000, az - 22_000, az - 2_000, false);
            c.draw_song_building_mm(ax + 12_000, ax + 18_000, az - 22_000, az - 2_000, false);
            c.draw_arched_bridge_mm(ax - 5_000, ax + 5_000, az - 22_000, az - 2_000, true);
        }
        WorldRegionId::CangzhouSaltGranary => {
            // Grand Canal N–S riverfront + Changlu salt evaporation pans + salt granary wharf
            c.draw_water_rect_mm(ax + 22_000, ax + 46_000, az - 96_000, az + 96_000);
            c.draw_arched_bridge_mm(ax + 18_000, ax + 50_000, az - 4_500, az + 4_500, false);
            for sy in [-28_000, -10_000, 12_000] {
                c.draw_water_rect_mm(ax - 54_000, ax - 24_000, az + sy, az + sy + 12_000);
            }
        }
        WorldRegionId::LuzhouTeaPost => {
            // Huainan canal creek + arched bridge + imperial post crossroads courtyard
            c.draw_water_ribbon_mm(
                &[
                    (ax - 92_000, az - 36_000),
                    (ax, az - 22_000),
                    (ax + 92_000, az - 32_000),
                ],
                6_200,
            );
            c.draw_arched_bridge_mm(ax - 5_200, ax + 5_200, az - 30_000, az - 14_000, true);
            c.draw_pagoda_mm(ax - 22_000, az + 18_000, 4_600);
        }
        WorldRegionId::ZigongSaltWell => {
            // Fuxi stream + arched bridge + clustered bamboo Zhuotong salt-well derricks
            c.draw_water_ribbon_mm(
                &[
                    (ax - 92_000, az + 32_000),
                    (ax + 6_000, az + 20_000),
                    (ax + 92_000, az + 38_000),
                ],
                6_000,
            );
            c.draw_arched_bridge_mm(ax - 4_500, ax + 4_500, az + 12_000, az + 28_000, true);
            for &(wx, wz) in &[(-22_000, -18_000), (0, -24_000), (22_000, -16_000)] {
                c.draw_pagoda_mm(ax + wx, az + wz, 4_000);
            }
        }
        _ => {
            // Defensive fallback if any future region is added
            if matches!(
                archetype,
                CulturalArchetype::MaritimeCosmopolis | CulturalArchetype::ScholarGarden
            ) {
                c.draw_water_rect_mm(ax - 80_000, ax + 80_000, az + 22_000, az + 46_000);
                c.draw_arched_bridge_mm(ax - 4_800, ax + 4_800, az + 20_000, az + 48_000, true);
            }
        }
    }
}

/// Renders a dark Song stele-rubbing (`碑拓`) vault chart for subterranean tomb/crypt exploration.
pub(crate) fn build_tomb_rubbing_canvas() -> CartographicCanvas {
    let mut c = CartographicCanvas::new(ChartGrid::tomb(), TOMB_SLATE);
    let chambers = [
        (-12_000, 12_000, -10_000, 10_000),
        (-10_000, 10_000, -34_000, -16_000),
        (-10_000, 10_000, 16_000, 34_000),
        (-34_000, -18_000, -8_000, 8_000),
        (18_000, 34_000, -8_000, 8_000),
    ];
    // Corridors
    c.fill_rect_mm(-3_000, 3_000, -34_000, 34_000, TOMB_CHAMBER, 0.90);
    c.fill_rect_mm(-34_000, 34_000, -3_000, 3_000, TOMB_CHAMBER, 0.90);
    for (x0, x1, z0, z1) in chambers {
        c.fill_rect_mm(x0, x1, z0, z1, TOMB_CHAMBER, 0.95);
        if let Some((lx, hx, ly, hy)) = c.world_rect_px(x0, x1, z0, z1) {
            for x in lx..hx {
                c.blend_px(x, ly, TOMB_WALL_INK, 0.85);
                c.blend_px(x, hy - 1, TOMB_WALL_INK, 0.85);
            }
            for y in ly..hy {
                c.blend_px(lx, y, TOMB_WALL_INK, 0.85);
                c.blend_px(hx - 1, y, TOMB_WALL_INK, 0.85);
            }
        }
        c.draw_crypt_seal_mm((x0 + x1) / 2, (z0 + z1) / 2);
    }
    c
}

/// Builds the region-accurate cartographic canvas for ANY of the `31/31` playable regions.
#[cfg(test)]
pub(crate) fn build_region_canvas_for_test(
    region: WorldRegionId,
    scene: &SettlementScene,
) -> CartographicCanvas {
    if region == WorldRegionId::LinanWestLake {
        build_west_lake_canvas()
    } else if region.is_continent_macro() {
        build_outer_region_canvas(region)
    } else {
        build_core_hub_canvas(scene)
    }
}

pub(crate) fn descriptor_for_region(region: WorldRegionId) -> RegionPackDescriptor {
    let reg = RegionRegistry::canonical();
    reg.descriptors
        .into_iter()
        .find(|d| d.world_region == Some(region))
        .unwrap_or(jianghu_world::CORE_HUB_DESCRIPTORS[0])
}

/// Localized, player-facing minimap region title (`UiLocale::Zh` / `En` / `Bilingual`) with zero
/// dev tags (`M91`, `PBR`, `SRTM`, `Wave`, etc.).
pub(crate) fn minimap_region_title(
    region: WorldRegionId,
    inside_tomb: bool,
    locale: UiLocale,
) -> String {
    match locale {
        UiLocale::Zh => {
            if inside_tomb {
                format!("{} · 地宫", region.name_zh())
            } else {
                region.name_zh().to_owned()
            }
        }
        UiLocale::En => {
            if inside_tomb {
                format!("{} · Crypt", region.name_en())
            } else {
                region.name_en().to_owned()
            }
        }
        UiLocale::Bilingual => {
            if inside_tomb {
                format!("{} · 地宫", region.name_zh())
            } else {
                format!("{} · {}", region.name_zh(), short_en(region))
            }
        }
    }
}

fn short_en(region: WorldRegionId) -> &'static str {
    region.name_en().split_whitespace().next().unwrap_or("Song")
}

#[inline]
pub(crate) const fn north_seal_glyph(locale: UiLocale) -> &'static str {
    match locale {
        UiLocale::En => "N",
        UiLocale::Zh | UiLocale::Bilingual => "北",
    }
}

// ── Procedural High-DPI Scroll Frame, Inner Vignette & Directional Arrow Textures ───────────────

fn build_scroll_frame_image(images: &mut Assets<Image>) -> Handle<Image> {
    let w = 296u32;
    let h = 284u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for j in 0..h {
        for i in 0..w {
            let x = i as f32 + 0.5;
            let y = j as f32 + 0.5;
            let d_edge = x.min(w as f32 - x).min(y).min(h as f32 - y);
            let corner_d = (x.min(w as f32 - x)).max(y.min(h as f32 - y));
            // Outer antique-brass double rule + Song corner bracket fretwork
            let outer_gold = ramp(2.4, 1.0, (d_edge - 1.6).abs());
            let inner_gold = ramp(1.4, 0.4, (d_edge - 6.2).abs());
            let corner_bracket = if (4.0..=12.0).contains(&d_edge) && corner_d <= 22.0 {
                ramp(1.4, 0.4, (d_edge - 9.5).abs()) * 0.72
            } else {
                0.0
            };
            // Fine divider rule under the 20px header (`y = 44 px` in 2x coords)
            let header_rule = if (10.0..=(w as f32 - 10.0)).contains(&x) {
                ramp(1.4, 0.3, (y - 45.0).abs()) * 0.65
            } else {
                0.0
            };
            let gilt = outer_gold
                .max(inner_gold * 0.68)
                .max(corner_bracket)
                .max(header_rule);
            let px = if gilt > 0.02 {
                [214, 178, 114, (gilt * 238.0).round() as u8]
            } else {
                [0, 0, 0, 0]
            };
            data.extend_from_slice(&px);
        }
    }
    images.add(Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ))
}

fn build_viewport_vignette_image(images: &mut Assets<Image>) -> Handle<Image> {
    let w = 272u32;
    let h = 224u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for j in 0..h {
        let v = (j as f32 + 0.5) / h as f32;
        for i in 0..w {
            let u = (i as f32 + 0.5) / w as f32;
            let dx = (u - 0.5).abs() * 2.0;
            let dy = (v - 0.5).abs() * 2.0;
            let rim = dx.max(dy);
            let vig = ramp(0.76, 1.0, rim) * 0.58;
            let frame_line = ramp(0.975, 0.995, rim) * 0.55;
            let a = (vig + frame_line).clamp(0.0, 0.78);
            data.extend_from_slice(&[22, 32, 30, (a * 255.0).round() as u8]);
        }
    }
    images.add(Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ))
}

// ── Bevy Resource, Components, Spawner & Update System ──────────────────────────────────────────

#[derive(Resource)]
pub(crate) struct MinimapCharts {
    core_hub: Handle<Image>,
    west_lake: Handle<Image>,
    tomb_rubbing: Handle<Image>,
    outer_cache: HashMap<WorldRegionId, (Handle<Image>, ChartGrid)>,
    scroll_frame: Handle<Image>,
    viewport_vignette: Handle<Image>,
}

impl MinimapCharts {
    pub(crate) fn new(images: &mut Assets<Image>, scene: &SettlementScene) -> Self {
        let core_hub = images.add(build_core_hub_canvas(scene).into_image(false));
        let west_lake = images.add(build_west_lake_canvas().into_image(false));
        let tomb_rubbing = images.add(build_tomb_rubbing_canvas().into_image(true));
        let scroll_frame = build_scroll_frame_image(images);
        let viewport_vignette = build_viewport_vignette_image(images);
        Self {
            core_hub,
            west_lake,
            tomb_rubbing,
            outer_cache: HashMap::new(),
            scroll_frame,
            viewport_vignette,
        }
    }

    fn resolve(
        &mut self,
        images: &mut Assets<Image>,
        region: WorldRegionId,
        inside_tomb: bool,
    ) -> (Handle<Image>, ChartGrid, f32) {
        if inside_tomb {
            return (self.tomb_rubbing.clone(), ChartGrid::tomb(), 26_000.0);
        }
        if region == WorldRegionId::LinanWestLake {
            return (self.west_lake.clone(), ChartGrid::west_lake(), 34_000.0);
        }
        if region.is_continent_macro() {
            let entry = self.outer_cache.entry(region).or_insert_with(|| {
                let desc = descriptor_for_region(region);
                let grid = ChartGrid::outer_region(desc.anchor_mm);
                let img = images.add(build_outer_region_canvas(region).into_image(false));
                (img, grid)
            });
            return (entry.0.clone(), entry.1, 44_000.0);
        }
        (self.core_hub.clone(), ChartGrid::core_hub(), 26_500.0)
    }
}

#[derive(Component)]
pub(super) struct MinimapPaper;

#[derive(Component)]
pub(super) struct MinimapTitle;

#[derive(Component)]
pub(super) struct MinimapNorthGlyph;

#[derive(Component)]
pub(super) struct MinimapArrow;

#[derive(Component)]
pub(super) struct MinimapPin(usize);

/// Wave-7 (`W5`): Crisp Song cartographic single-glyph civic venue stamp (`宿`/`厕`/`浴`/`戏`/`磨`/`布`/`医`/`仓`)
/// driven directly from `SettlementScene::civic_venues`.
#[derive(Component)]
pub(super) struct MinimapCivicPin(usize);

#[derive(Component)]
pub(super) struct MinimapCivicGlyph(usize);

fn civic_pin_priority_and_color(kind: CivicVenueKind) -> (u8, Color) {
    match kind {
        CivicVenueKind::HousingDwelling => (0, Color::srgba(0.68, 0.44, 0.22, 0.94)), // 宿
        CivicVenueKind::PublicLatrine | CivicVenueKind::MacroSanitationAnnex => {
            (1, Color::srgba(0.24, 0.54, 0.50, 0.94)) // 厕
        }
        CivicVenueKind::PublicBathhouse => (2, Color::srgba(0.20, 0.50, 0.64, 0.94)), // 浴
        CivicVenueKind::OperaTheater | CivicVenueKind::MacroLeisureStageAnnex => {
            (3, Color::srgba(0.74, 0.24, 0.20, 0.94)) // 戏
        }
        CivicVenueKind::WatermillGranary | CivicVenueKind::MacroSupplyDepotAnnex => {
            (4, Color::srgba(0.64, 0.48, 0.20, 0.94)) // 磨 / 仓
        }
        CivicVenueKind::TextileWorkshop => (5, Color::srgba(0.32, 0.42, 0.68, 0.94)), // 布
        CivicVenueKind::ApothecaryClinic => (6, Color::srgba(0.24, 0.56, 0.36, 0.94)), // 医
        CivicVenueKind::TavernInn => (7, Color::srgba(0.76, 0.42, 0.18, 0.94)),       // 酒
        CivicVenueKind::BlacksmithSmithy => (8, Color::srgba(0.46, 0.36, 0.32, 0.92)), // 铁
        CivicVenueKind::SixDoorsYamen => (9, Color::srgba(0.26, 0.44, 0.64, 0.92)),   // 衙
        CivicVenueKind::ScholarAcademy => (10, Color::srgba(0.34, 0.50, 0.42, 0.92)), // 书
        CivicVenueKind::CanalWharf => (11, Color::srgba(0.28, 0.54, 0.60, 0.92)),     // 渡
        CivicVenueKind::WashWell => (12, Color::srgba(0.24, 0.58, 0.58, 0.92)),       // 井
        CivicVenueKind::MacroCutawayHall => (13, Color::srgba(0.70, 0.52, 0.22, 0.92)), // 阁
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct CivicPinEntry {
    pub(super) kind: CivicVenueKind,
    pub(super) glyph_zh: &'static str,
    pub(super) prio: u8,
    pub(super) offset_px: Vec2,
    pub(super) dist_sq: f32,
}

#[derive(Default)]
pub(super) struct MinimapCivicPinSet(pub(super) Vec<CivicPinEntry>);

impl MinimapCivicPinSet {
    pub(super) fn collect_from_scene(
        &mut self,
        scene: &SettlementScene,
        active_region: WorldRegionId,
        inside_tomb: bool,
        center_mm: (i32, i32),
        half_x_mm: f32,
        half_z_mm: f32,
    ) {
        self.0.clear();
        if inside_tomb {
            return;
        }
        let half_w = VIEW_W_PX * 0.5 - 7.5;
        let half_h = VIEW_H_PX * 0.5 - 7.5;
        let mut cands: Vec<CivicPinEntry> = Vec::new();
        for v in &scene.civic_venues {
            let region_ok = if active_region.is_continent_macro() {
                v.region == active_region
            } else {
                !v.region.is_continent_macro()
            };
            if !region_ok {
                continue;
            }
            let offset_px = Vec2::new(
                (v.anchor_x_mm - center_mm.0) as f32 / half_x_mm.max(1.0) * (VIEW_W_PX * 0.5),
                (v.anchor_z_mm - center_mm.1) as f32 / half_z_mm.max(1.0) * (VIEW_H_PX * 0.5),
            );
            if offset_px.x.abs() > half_w || offset_px.y.abs() > half_h {
                continue;
            }
            let (prio, _) = civic_pin_priority_and_color(v.kind);
            cands.push(CivicPinEntry {
                kind: v.kind,
                glyph_zh: v.kind.minimap_glyph_zh(),
                prio,
                offset_px,
                dist_sq: offset_px.length_squared(),
            });
        }
        cands.sort_by(|a, b| {
            a.prio
                .cmp(&b.prio)
                .then_with(|| a.dist_sq.total_cmp(&b.dist_sq))
        });
        for c in cands {
            if self.0.len() >= CIVIC_PIN_CAP {
                break;
            }
            if self
                .0
                .iter()
                .any(|e| e.offset_px.distance_squared(c.offset_px) < 169.0)
            {
                continue;
            }
            self.0.push(c);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PinKind {
    PierBoat,
    Post,
    Shop,
    Boss,
    Crypt,
    Hostile,
    Clue,
    Convoy,
    Coach,
    Horse,
    Officer,
    Boat,
    Gather,
    Walker,
}

impl PinKind {
    fn style(self) -> (Color, Vec2, bool) {
        match self {
            Self::PierBoat => (Color::srgb(0.98, 0.89, 0.56), Vec2::new(9.0, 5.5), true),
            Self::Post => (Color::srgb(0.98, 0.88, 0.54), Vec2::splat(6.5), false),
            Self::Shop => (Color::srgb(0.94, 0.52, 0.24), Vec2::splat(6.5), true),
            Self::Boss => (Color::srgb(0.84, 0.20, 0.14), Vec2::splat(7.5), true),
            Self::Crypt => (Color::srgb(0.76, 0.28, 0.24), Vec2::splat(6.0), false),
            Self::Hostile => (Color::srgb(0.92, 0.34, 0.22), Vec2::splat(5.0), true),
            Self::Clue => (Color::srgb(0.98, 0.80, 0.20), Vec2::splat(5.0), false),
            Self::Convoy => (Color::srgb(0.96, 0.78, 0.34), Vec2::new(7.0, 4.5), false),
            Self::Coach => (Color::srgb(0.86, 0.62, 0.30), Vec2::new(6.0, 4.0), false),
            Self::Horse => (Color::srgb(0.78, 0.46, 0.26), Vec2::splat(4.5), true),
            Self::Officer => (Color::srgb(0.32, 0.68, 0.90), Vec2::splat(4.5), true),
            Self::Boat => (Color::srgb(0.94, 0.86, 0.70), Vec2::new(6.5, 4.0), true),
            Self::Gather => (Color::srgb(0.40, 0.82, 0.58), Vec2::splat(4.5), true),
            Self::Walker => (Color::srgb(0.74, 0.82, 0.78), Vec2::splat(3.2), true),
        }
    }
}

#[derive(Clone, Copy)]
struct PinEntry {
    kind: PinKind,
    offset_px: Vec2,
    dist_sq: f32,
}

#[derive(Default)]
pub(super) struct MinimapPinSet(Vec<PinEntry>);

impl MinimapPinSet {
    fn push(&mut self, offset_px: Vec2, kind: PinKind) {
        let half_w = VIEW_W_PX * 0.5 - 6.0;
        let half_h = VIEW_H_PX * 0.5 - 6.0;
        if offset_px.x.abs() > half_w || offset_px.y.abs() > half_h {
            return;
        }
        let dist_sq = offset_px.length_squared();
        if dist_sq < 49.0 {
            return;
        }
        let idx = self
            .0
            .partition_point(|m| m.kind < kind || (m.kind == kind && m.dist_sq <= dist_sq));
        if idx >= MARKER_CAP
            || self.0[..idx]
                .iter()
                .any(|m| m.offset_px.distance_squared(offset_px) < 25.0)
        {
            return;
        }
        self.0
            .retain(|m| m.offset_px.distance_squared(offset_px) >= 25.0);
        self.0.insert(
            idx,
            PinEntry {
                kind,
                offset_px,
                dist_sq,
            },
        );
        self.0.truncate(MARKER_CAP);
    }

    fn collect(
        &mut self,
        sim: &SimWorld,
        center_mm: (i32, i32),
        half_x_mm: f32,
        half_z_mm: f32,
        show_walkers: bool,
    ) {
        self.0.clear();
        let proj = |(x, z): (i32, i32)| {
            Vec2::new(
                (x - center_mm.0) as f32 / half_x_mm.max(1.0) * (VIEW_W_PX * 0.5),
                (z - center_mm.1) as f32 / half_z_mm.max(1.0) * (VIEW_H_PX * 0.5),
            )
        };
        if !crate::tomb_render::is_subterranean_active(sim) {
            if sim.active_region == WorldRegionId::QingheTown {
                self.push(proj(qinghe::CUSTOMER), PinKind::Shop);
            }
            for p in &sim.scene.wayposts {
                self.push(proj((p.x_mm, p.z_mm)), PinKind::Post);
            }
            for v in RegionRegistry::venues_for_region(sim.active_region) {
                let kind = match v.archetype {
                    VenueArchetype::HarborPier => PinKind::Post,
                    VenueArchetype::Winehouse
                    | VenueArchetype::TeaHouse
                    | VenueArchetype::MorningMarket
                    | VenueArchetype::ExchangeBank => PinKind::Shop,
                    _ => PinKind::Post,
                };
                self.push(proj((v.x_mm, v.z_mm)), kind);
            }
            if let Some(crypt) = secret_crypt_entrance_for_region(sim.active_region) {
                self.push(
                    proj((crypt.entrance_x_mm, crypt.entrance_z_mm)),
                    PinKind::Crypt,
                );
            }
            if let Some(boss) = outer_boss_spec_for_region(sim.active_region) {
                self.push(
                    proj((boss.arena_center_x_mm, boss.arena_center_z_mm)),
                    PinKind::Boss,
                );
            }
            for b in &sim.festivals.lantern_boats {
                let (x, _, z) = eval_lantern_boat_deck_mm(b);
                self.push(
                    proj((x, z)),
                    if b.route_idx == 0 {
                        PinKind::PierBoat
                    } else {
                        PinKind::Boat
                    },
                );
            }
            for b in &sim.cruising_boats {
                self.push(proj((b.x_mm, b.z_mm)), PinKind::Boat);
            }
            // T5: Cartographic pins for ridable warhorses, open-road trade coaches & imperial convoys
            for (hi, h) in sim.horse_mounts.iter().enumerate() {
                if sim.player.mounted_horse_idx != Some(hi as u8) {
                    self.push(proj((h.x_mm, h.z_mm)), PinKind::Horse);
                }
            }
            for c in &sim.open_road.coaches {
                self.push(proj((c.x_mm, c.z_mm)), PinKind::Coach);
            }
            for conv in &sim.empire_transit.convoys {
                if conv.anchor_region == sim.active_region {
                    self.push(proj((conv.local_x_mm, conv.local_z_mm)), PinKind::Convoy);
                }
            }
            for cl in &sim.scene.clue_nodes {
                if cl.floor_level == sim.player.floor_level
                    && sim.hero_build.pantry.clues_found & (1 << cl.id) == 0
                {
                    self.push(proj((cl.x_mm, cl.z_mm)), PinKind::Clue);
                }
            }
            if sim.player.floor_level == 0 {
                for (i, p) in sim.scene.resource_nodes.iter().enumerate() {
                    if sim.node_harvested.get(i) == Some(&false) {
                        self.push(proj((p.x_mm, p.z_mm)), PinKind::Gather);
                    }
                }
            }
        }
        let a = &sim.agents;
        for i in 0..a.tier0_count {
            if a.ai_state[i] == AI_DEAD {
                continue;
            }
            let kind = match Faction::from_u8(a.faction[i]) {
                Faction::BlackwindBandit if a.cold.get(&(i as u32)).is_some_and(|v| v.is_boss) => {
                    PinKind::Boss
                }
                Faction::BlackwindBandit => PinKind::Hostile,
                Faction::SixDoorsConstable => PinKind::Officer,
                other if show_walkers && !other.is_wildling() => PinKind::Walker,
                _ => continue,
            };
            self.push(proj((a.rel_x_mm[i], a.rel_z_mm[i])), kind);
        }
    }
}

pub(super) fn spawn(
    parent: &mut ChildSpawnerCommands,
    title_font: &Handle<Font>,
    ui_font: &Handle<Font>,
    needle: &Handle<Image>,
    charts: &MinimapCharts,
) {
    parent
        .spawn((
            Panel::Compass,
            Node {
                position_type: PositionType::Absolute,
                top: px(MINIMAP_TOP_PX),
                right: px(MINIMAP_RIGHT_PX),
                width: px(MINIMAP_WIDTH_PX),
                height: px(MINIMAP_HEIGHT_PX),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.052, 0.068, 0.066, 0.90)),
        ))
        .with_children(|card| {
            // Compact top scroll header: localized region name + carved vermilion `北` seal
            card.spawn((Node {
                position_type: PositionType::Absolute,
                top: px(3),
                left: px(7),
                right: px(6),
                height: px(HEADER_H_PX),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(4),
                ..default()
            },))
                .with_children(|hdr| {
                    hdr.spawn((
                        MinimapTitle,
                        Text::new(WorldRegionId::QingheTown.name_zh()),
                        font_px(ui_font, 10.5),
                        TextColor(CREAM),
                        ink_shadow(),
                        Node {
                            max_width: px(114),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ));
                    // Carved cinnabar-red `北` north seal
                    hdr.spawn((
                        Node {
                            width: px(15),
                            height: px(15),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(2)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.70, 0.20, 0.14, 0.94)),
                        BorderColor::all(Color::srgba(0.94, 0.80, 0.52, 0.92)),
                    ))
                    .with_children(|seal| {
                        seal.spawn((
                            MinimapNorthGlyph,
                            Text::new("北"),
                            font_px(title_font, 9.5),
                            TextColor(CREAM),
                        ));
                    });
                });

            // Clipped north-up cartographic map viewport
            card.spawn((Node {
                position_type: PositionType::Absolute,
                top: px(VIEW_TOP_PX),
                left: px(VIEW_INSET_X_PX),
                width: px(VIEW_W_PX),
                height: px(VIEW_H_PX),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },))
                .with_children(|vp| {
                    // Live procedural Song ink-scroll cartographic image
                    vp.spawn((
                        MinimapPaper,
                        ImageNode::new(charts.core_hub.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            top: px(0),
                            width: px(VIEW_W_PX),
                            height: px(VIEW_H_PX),
                            ..default()
                        },
                    ));
                    // Soft inner ink vignette framing the map paper
                    vp.spawn((
                        ImageNode::new(charts.viewport_vignette.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            top: px(0),
                            width: px(VIEW_W_PX),
                            height: px(VIEW_H_PX),
                            ..default()
                        },
                    ));
                    // Prioritized cartographic POI markers
                    for i in (0..MARKER_CAP).rev() {
                        vp.spawn((
                            MinimapPin(i),
                            Node {
                                position_type: PositionType::Absolute,
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BorderColor::all(Color::srgba(0.08, 0.11, 0.10, 0.86)),
                            BackgroundColor(Color::NONE),
                            Visibility::Hidden,
                        ));
                    }
                    // Wave-7 (`W5`): Crisp Song cartographic single-glyph civic venue stamps
                    for i in (0..CIVIC_PIN_CAP).rev() {
                        vp.spawn((
                            MinimapCivicPin(i),
                            Node {
                                position_type: PositionType::Absolute,
                                width: px(CIVIC_PIN_SIZE_PX),
                                height: px(CIVIC_PIN_SIZE_PX),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(2.5)),
                                ..default()
                            },
                            BorderColor::all(Color::srgba(0.06, 0.08, 0.08, 0.92)),
                            BackgroundColor(Color::NONE),
                            Visibility::Hidden,
                        ))
                        .with_children(|pin| {
                            pin.spawn((
                                MinimapCivicGlyph(i),
                                Text::new(""),
                                font_px(title_font, 8.2),
                                TextColor(CREAM),
                            ));
                        });
                    }
                    // Live rotating player directional chevron
                    vp.spawn((
                        MinimapArrow,
                        ImageNode::new(needle.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px((VIEW_W_PX - ARROW_SIZE_PX) * 0.5),
                            top: px((VIEW_H_PX - ARROW_SIZE_PX) * 0.5),
                            width: px(ARROW_SIZE_PX),
                            height: px(ARROW_SIZE_PX),
                            ..default()
                        },
                    ));
                });

            // Double-rule gilt/ink scroll border overlay
            card.spawn((
                ImageNode::new(charts.scroll_frame.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(MINIMAP_WIDTH_PX),
                    height: px(MINIMAP_HEIGHT_PX),
                    ..default()
                },
            ));
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    sim: Res<crate::SimRes>,
    ui: Res<Presentation>,
    locale: Res<ActiveUiLocale>,
    mut images: ResMut<Assets<Image>>,
    mut charts: ResMut<MinimapCharts>,
    mut paper: Query<&mut ImageNode, With<MinimapPaper>>,
    mut title: Query<
        &mut Text,
        (
            With<MinimapTitle>,
            Without<MinimapNorthGlyph>,
            Without<MinimapCivicGlyph>,
        ),
    >,
    mut north: Query<
        &mut Text,
        (
            With<MinimapNorthGlyph>,
            Without<MinimapTitle>,
            Without<MinimapCivicGlyph>,
        ),
    >,
    mut arrow: Query<
        (&mut Node, &mut UiTransform),
        (
            With<MinimapArrow>,
            Without<MinimapPin>,
            Without<MinimapCivicPin>,
        ),
    >,
    mut marks: Query<
        (
            &MinimapPin,
            &mut Visibility,
            &mut Node,
            &mut BackgroundColor,
        ),
        (Without<MinimapArrow>, Without<MinimapCivicPin>),
    >,
    mut civic_pins: Query<
        (
            &MinimapCivicPin,
            &mut Visibility,
            &mut Node,
            &mut BackgroundColor,
        ),
        (Without<MinimapArrow>, Without<MinimapPin>),
    >,
    mut civic_glyphs: Query<
        (&MinimapCivicGlyph, &mut Text),
        (Without<MinimapTitle>, Without<MinimapNorthGlyph>),
    >,
    mut pins: Local<MinimapPinSet>,
    mut civic_set: Local<MinimapCivicPinSet>,
) {
    if !ui.compass() {
        return;
    }
    let w = &sim.0;
    let p = &w.player;
    let inside_tomb = crate::tomb_render::is_subterranean_active(w);
    let region = w.active_region;

    let (handle, grid, half_z_mm) = charts.resolve(&mut images, region, inside_tomb);
    let focus = if inside_tomb {
        (0, 0)
    } else {
        (p.x_mm, p.z_mm)
    };
    let (crop, center_mm, half_x_mm, actual_half_z_mm) = grid.clamped_window(focus, half_z_mm);

    if let Ok(mut img) = paper.single_mut() {
        if img.image != handle {
            img.image = handle;
        }
        if img.rect != Some(crop) {
            img.rect = Some(crop);
        }
    }

    let title_str = minimap_region_title(region, inside_tomb, locale.0);
    for mut t in &mut title {
        set_text_if_changed(&mut t, &title_str);
    }
    let north_str = north_seal_glyph(locale.0);
    for mut n in &mut north {
        set_text_if_changed(&mut n, north_str);
    }

    if let Ok((mut node, mut tf)) = arrow.single_mut() {
        let off_x = if inside_tomb {
            0.0
        } else {
            ((p.x_mm - center_mm.0) as f32 / half_x_mm.max(1.0) * (VIEW_W_PX * 0.5))
                .clamp(-(VIEW_W_PX * 0.5 - 10.0), VIEW_W_PX * 0.5 - 10.0)
        };
        let off_y = if inside_tomb {
            0.0
        } else {
            ((p.z_mm - center_mm.1) as f32 / actual_half_z_mm.max(1.0) * (VIEW_H_PX * 0.5))
                .clamp(-(VIEW_H_PX * 0.5 - 10.0), VIEW_H_PX * 0.5 - 10.0)
        };
        let left = px(VIEW_W_PX * 0.5 + off_x - ARROW_SIZE_PX * 0.5);
        let top = px(VIEW_H_PX * 0.5 + off_y - ARROW_SIZE_PX * 0.5);
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        let yaw = f32::from(p.yaw_u16) * (std::f32::consts::TAU / 65_536.0);
        tf.set_if_neq(UiTransform::from_rotation(Rot2::radians(yaw)));
    }

    pins.collect(w, center_mm, half_x_mm, actual_half_z_mm, ui.guide);
    for (id, mut vis, mut node, mut bg) in &mut marks {
        let Some(m) = pins.0.get(id.0) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        let (color, size, round) = m.kind.style();
        let x = px(VIEW_W_PX * 0.5 + m.offset_px.x - size.x * 0.5);
        let y = px(VIEW_H_PX * 0.5 + m.offset_px.y - size.y * 0.5);
        let radius = if round {
            BorderRadius::MAX
        } else {
            BorderRadius::all(px(1.5))
        };
        bg.set_if_neq(BackgroundColor(color));
        if node.left != x
            || node.top != y
            || node.width != px(size.x)
            || node.height != px(size.y)
            || node.border_radius != radius
        {
            node.left = x;
            node.top = y;
            node.width = px(size.x);
            node.height = px(size.y);
            node.border_radius = radius;
        }
    }

    civic_set.collect_from_scene(
        &w.scene,
        region,
        inside_tomb,
        center_mm,
        half_x_mm,
        actual_half_z_mm,
    );
    for (id, mut vis, mut node, mut bg) in &mut civic_pins {
        let Some(c) = civic_set.0.get(id.0) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        let (_, color) = civic_pin_priority_and_color(c.kind);
        let x = px(VIEW_W_PX * 0.5 + c.offset_px.x - CIVIC_PIN_SIZE_PX * 0.5);
        let y = px(VIEW_H_PX * 0.5 + c.offset_px.y - CIVIC_PIN_SIZE_PX * 0.5);
        bg.set_if_neq(BackgroundColor(color));
        if node.left != x || node.top != y {
            node.left = x;
            node.top = y;
        }
    }
    for (id, mut txt) in &mut civic_glyphs {
        if let Some(c) = civic_set.0.get(id.0) {
            set_text_if_changed(&mut txt, c.glyph_zh);
        }
    }
}

// ── Unit Tests (31/31 Regions, West Lake 20.9m Bridge, Qinghe Canal/Bridge, 5 Resolutions) ──────

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::hud::{
        GUOMAN_COMPASS_WIDTH_PX, HUD_OPTIONS_BTN_TOP_PX, bearing, presentation::design_scale,
    };
    use jianghu_core::rng::RngService;

    #[test]
    fn vis22_all_31_regions_produce_non_blank_distinct_song_cartographic_minimaps() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let core_canvas = build_core_hub_canvas(&scene);
        let lake_canvas = build_west_lake_canvas();

        let mut region_hashes = HashSet::new();
        for region in WorldRegionId::ALL {
            let desc = descriptor_for_region(region);
            let (unique_colors, hash) = if region == WorldRegionId::LinanWestLake {
                (
                    lake_canvas.unique_color_count_in_crop((linan::X, linan::Z), 34_000.0),
                    lake_canvas.content_hash(),
                )
            } else if region.is_continent_macro() {
                let outer = build_outer_region_canvas(region);
                (
                    outer.unique_color_count_in_crop(desc.anchor_mm, 44_000.0),
                    outer.content_hash(),
                )
            } else {
                (
                    core_canvas.unique_color_count_in_crop(desc.anchor_mm, 26_500.0),
                    core_canvas.crop_hash(desc.anchor_mm, 26_500.0),
                )
            };

            assert!(
                unique_colors >= 6,
                "region {region:?} ({}) minimap is too flat/blank (only {unique_colors} color buckets)",
                region.name_zh()
            );
            assert!(
                region_hashes.insert(hash),
                "region {region:?} ({}) collided with another region's minimap hash",
                region.name_zh()
            );

            // Verify zero dev-tag leaks in localized titles
            for locale in [UiLocale::Zh, UiLocale::En, UiLocale::Bilingual] {
                let title = minimap_region_title(region, false, locale);
                assert!(!title.is_empty());
                for banned in ["M91", "M94", "M96", "PBR", "SRTM", "Wave", "AFTERLIGHT"] {
                    assert!(
                        !title.contains(banned),
                        "minimap title `{title}` leaked dev tag `{banned}`"
                    );
                }
            }
        }
        assert_eq!(region_hashes.len(), 31);

        // Subterranean tomb stele-rubbing chart must also be rich and non-blank
        let tomb = build_tomb_rubbing_canvas();
        assert!(tomb.unique_color_count_in_crop((0, 0), 26_000.0) >= 4);
    }

    #[test]
    fn vis22_west_lake_minimap_renders_20_9m_arched_bridge_causeway_and_pier_over_water() {
        let lake = build_west_lake_canvas();
        // Verify exact 20.9 m arched bridge (`linan::ARCH`: z = -13_000..+7_900)
        assert_eq!(linan::ARCH.south - linan::ARCH.north, 20_900);
        for frac in [0.15_f32, 0.35, 0.50, 0.65, 0.85] {
            let z = linan::ARCH.north
                + ((linan::ARCH.south - linan::ARCH.north) as f32 * frac).round() as i32;
            // Center of bridge deck is tagged as Bridge (`3`) with warm sandstone deck color
            assert_eq!(
                lake.sample_tag_mm((linan::X, z)),
                3,
                "West Lake 20.9m bridge missing deck pixel at z={z}"
            );
            // Water flanking both sides of the arched bridge is tagged as Water (`1`)
            assert_eq!(
                lake.sample_tag_mm((linan::ARCH.left - 2_000, z)),
                1,
                "West Lake water missing west of arched bridge at z={z}"
            );
            assert_eq!(
                lake.sample_tag_mm((linan::ARCH.right + 2_000, z)),
                1,
                "West Lake water missing east of arched bridge at z={z}"
            );
        }
        // Vermilion balustrade rail pixel along bridge edge has strong warm red channel
        let mid_z = (linan::ARCH.north + linan::ARCH.south) / 2;
        let rail_rgb = lake.sample_rgb_mm((linan::ARCH.left + 100, mid_z));
        assert!(
            rail_rgb[0] > 140 && rail_rgb[0] > rail_rgb[2] + 60,
            "expected vermilion balustrade along West Lake arched bridge, got {rail_rgb:?}"
        );
        // Su Causeway road (`2`), West Pier (`5`), and Leifeng Pagoda (`4`) are all present
        assert_eq!(
            lake.sample_tag_mm((
                linan::X + 18_000,
                (linan::CAUSEWAY.rect.north + linan::CAUSEWAY.rect.south) / 2
            )),
            2
        );
        assert_eq!(
            lake.sample_tag_mm((
                linan::PIER_X,
                (linan::PIER.rect.north + linan::PIER.rect.south) / 2
            )),
            5
        );
        assert_eq!(lake.sample_tag_mm((linan::X, linan::PAGODA_Z)), 4);
    }

    #[test]
    fn vis22_qinghe_minimap_renders_canal_bridges_streets_and_building_roof_plans() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let core = build_core_hub_canvas(&scene);

        let canal_mid_z = (scene.canal_min_z + scene.canal_max_z) / 2;
        // Main canal water west of Rainbow Bridge
        assert_eq!(core.sample_tag_mm((-24_000, canal_mid_z)), 1);
        // Rainbow Bridge spans across the canal cleanly
        let bridge = scene.bridges.first().expect("Qinghe must have a bridge");
        let b_cx = (bridge.min_x + bridge.max_x) / 2;
        assert_eq!(
            core.sample_tag_mm((b_cx, canal_mid_z)),
            3,
            "Qinghe Rainbow Bridge missing on minimap"
        );
        // Major building footprints rendered as roof plans (`4`)
        let bldg = scene.buildings.first().expect("Qinghe must have buildings");
        assert_eq!(
            core.sample_tag_mm(((bldg.min_x + bldg.max_x) / 2, (bldg.min_z + bldg.max_z) / 2)),
            4
        );
        // Verify canvas helper covers all 31 regions cleanly
        let sample_outer = build_region_canvas_for_test(WorldRegionId::YangzhouCanal, &scene);
        assert!(
            sample_outer.unique_color_count_in_crop(
                descriptor_for_region(WorldRegionId::YangzhouCanal).anchor_mm,
                44_000.0
            ) >= 6
        );
    }

    #[test]
    fn vis22_minimap_bounds_never_collide_with_compass_or_pills_across_5_resolutions() {
        const VIEW_BTN_TOP_PX: f32 = 156.0;
        const {
            assert!(MINIMAP_TOP_PX >= 4.0);
            assert!(MINIMAP_TOP_PX + MINIMAP_HEIGHT_PX <= VIEW_BTN_TOP_PX - 6.0);
            assert!(HUD_OPTIONS_BTN_TOP_PX >= VIEW_BTN_TOP_PX + 30.0);
            assert!(MINIMAP_RIGHT_PX + MINIMAP_WIDTH_PX <= 164.0);
        }

        for (w, h) in [
            (1280.0_f32, 720.0_f32),
            (1280.0, 800.0),
            (1920.0, 1200.0),
            (1920.0, 1080.0),
            (3840.0, 2160.0),
        ] {
            let scale = design_scale(w, h);
            let vw = w / scale;
            let vh = h / scale;
            let compass_w = bearing::width(vw).min(GUOMAN_COMPASS_WIDTH_PX);
            let compass_right = vw * 0.5 + compass_w * 0.5;
            let minimap_left = vw - (MINIMAP_RIGHT_PX + MINIMAP_WIDTH_PX);
            assert!(
                compass_right <= minimap_left,
                "top compass ({compass_right:.1}) collides with minimap ({minimap_left:.1}) at {w}x{h}"
            );
            assert!(
                MINIMAP_TOP_PX + MINIMAP_HEIGHT_PX < vh * 0.35,
                "minimap too tall at {w}x{h}"
            );
        }
    }

    #[test]
    fn t2_t5_minimap_handles_m106_crypt_stele_mode_and_vehicle_pins() {
        use jianghu_core::ContentRegistry;

        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());

        // 1. T2: M106 outer crypt switches minimap into subterranean stele-rubbing mode
        sim.active_region = WorldRegionId::JingdezhenKiln;
        sim.outer_bosses_crypts.active_crypt_idx = Some(3);
        assert!(crate::tomb_render::is_subterranean_active(&sim));
        let zh_title = minimap_region_title(sim.active_region, true, UiLocale::Zh);
        let en_title = minimap_region_title(sim.active_region, true, UiLocale::En);
        assert!(zh_title.contains("地宫"), "expected 地宫 in {zh_title}");
        assert!(en_title.contains("Crypt"), "expected Crypt in {en_title}");

        // 2. T5: Overworld vehicle pins collect warhorses, open-road coaches & active-region convoys
        sim.outer_bosses_crypts.active_crypt_idx = None;
        sim.active_region = WorldRegionId::QingheTown;
        let mut pins = MinimapPinSet::default();
        if let Some(horse) = sim.horse_mounts.first_mut() {
            horse.x_mm = 10_000;
            horse.z_mm = 10_000;
        }
        if let Some(coach) = sim.open_road.coaches.first_mut() {
            coach.x_mm = -12_000;
            coach.z_mm = 10_000;
        }
        if let Some(convoy) = sim.empire_transit.convoys.first_mut() {
            convoy.anchor_region = WorldRegionId::QingheTown;
            convoy.local_x_mm = 18_000;
            convoy.local_z_mm = -16_000;
        }
        pins.collect(&sim, (0, 0), 32_000.0, 26_500.0, false);
        assert!(
            pins.0.iter().any(|p| p.kind == PinKind::Horse),
            "unmounted horse must appear on minimap"
        );
        assert!(
            pins.0.iter().any(|p| p.kind == PinKind::Coach),
            "open-road trade coach must appear on minimap"
        );
        assert!(
            pins.0.iter().any(|p| p.kind == PinKind::Convoy),
            "active-region imperial convoy must appear on minimap"
        );

        // Mounting horse 0 suppresses its own Horse pin beneath the player arrow
        sim.player.mounted_horse_idx = Some(0);
        for (i, h) in sim.horse_mounts.iter_mut().enumerate() {
            if i > 0 {
                h.x_mm = 900_000;
                h.z_mm = 900_000;
            }
        }
        pins.collect(&sim, (0, 0), 32_000.0, 26_500.0, false);
        assert!(
            !pins.0.iter().any(|p| p.kind == PinKind::Horse),
            "currently mounted horse should not duplicate a Horse pin under the player"
        );
    }

    #[test]
    fn w7_minimap_civic_venue_pins_render_song_glyphs_from_scene_with_zero_overlaps() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        assert!(
            !scene.civic_venues.is_empty(),
            "SettlementScene::civic_venues must be populated"
        );

        let mut observed_glyphs = HashSet::new();
        // Sample across Qinghe north residential, Artisan Lane, south watermill/bathhouse, south theater/latrine, and Wuchang outer city
        let probes = [
            (
                WorldRegionId::QingheTown,
                (-8_000, -24_000),
                32_000.0,
                26_500.0,
            ),
            (
                WorldRegionId::QingheTown,
                (36_000, -8_000),
                32_000.0,
                26_500.0,
            ),
            (
                WorldRegionId::QingheTown,
                (-20_000, 32_000),
                32_000.0,
                26_500.0,
            ),
            (
                WorldRegionId::QingheTown,
                (46_000, 36_000),
                32_000.0,
                26_500.0,
            ),
            (
                WorldRegionId::WuchangYellowCrane,
                descriptor_for_region(WorldRegionId::WuchangYellowCrane).anchor_mm,
                54_000.0,
                44_000.0,
            ),
        ];
        let mut civic = MinimapCivicPinSet::default();
        for (region, center, hx, hz) in probes {
            civic.collect_from_scene(&scene, region, false, center, hx, hz);
            assert!(
                !civic.0.is_empty(),
                "expected civic venue pins for {region:?} around {center:?}"
            );
            assert!(civic.0.len() <= CIVIC_PIN_CAP);
            for (i, pin) in civic.0.iter().enumerate() {
                assert_eq!(pin.glyph_zh, pin.kind.minimap_glyph_zh());
                observed_glyphs.insert(pin.glyph_zh);
                for other in &civic.0[(i + 1)..] {
                    assert!(
                        pin.offset_px.distance_squared(other.offset_px) >= 168.9,
                        "minimap civic pins must not overlap: {:?} vs {:?}",
                        pin,
                        other
                    );
                }
            }
        }
        for required in ["宿", "厕", "浴", "戏", "磨", "布", "医", "仓"] {
            assert!(
                observed_glyphs.contains(required),
                "expected Song cartographic civic glyph `{required}` across Qinghe + outer city probes, got {observed_glyphs:?}"
            );
        }

        // Subterranean tomb mode must hide surface civic venue pins cleanly
        civic.collect_from_scene(
            &scene,
            WorldRegionId::QingheTown,
            true,
            (0, 0),
            32_000.0,
            26_500.0,
        );
        assert!(civic.0.is_empty());

        // Verify ECS Schedule::initialize zero-B0001 query conflict on `minimap::update`
        let mut world = World::new();
        let sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let mut images = Assets::<Image>::default();
        let charts = MinimapCharts::new(&mut images, &sim.scene);
        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(Presentation::default());
        world.insert_resource(ActiveUiLocale::default());
        world.insert_resource(images);
        world.insert_resource(charts);

        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule
            .initialize(&mut world)
            .expect("minimap::update must initialize with 0 B0001 query conflicts");
    }
}
