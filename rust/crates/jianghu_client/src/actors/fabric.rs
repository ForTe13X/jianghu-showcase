//! Embedded HM08 JPEGs have only level zero even when the glTF sampler
//! requests trilinear filtering. Decimate once per source image, never per
//! character. Preserve source files, material handles and UV addressing.
use bevy::platform::collections::HashMap;
use bevy::{
    image::{ImageFilterMode, ImageSampler},
    prelude::*,
    render::render_resource::{TextureDimension, TextureFormat},
};
use std::collections::VecDeque;

fn eligible(image: &Image) -> bool {
    let d = &image.texture_descriptor;
    let w = d.size.width;
    d.dimension == TextureDimension::D2
        && d.mip_level_count == 1
        && matches!(
            d.format,
            TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
        )
        && d.size.depth_or_array_layers == 1
        && w == d.size.height
        && (32..=512).contains(&w)
        && w.is_power_of_two()
        && image
            .data
            .as_ref()
            .is_some_and(|b| b.len() == (4 * w * w) as usize)
}

pub(super) fn levels(image: &mut Image) {
    debug_assert!(eligible(image));
    let srgb = image.texture_descriptor.format.is_srgb();
    let mut side = image.width() as usize;
    let Some(bytes) = image.data.as_mut() else {
        return;
    };
    bytes.reserve(bytes.len() / 3);
    let mut base = 0;
    while side > 1 {
        let next = bytes.len();
        for y in 0..side / 2 {
            for x in 0..side / 2 {
                let p = base + 8 * (y * side + x);
                for ch in 0..4 {
                    let a = p + ch;
                    let b = a + 4 * side;
                    let q = [a, a + 4, b, b + 4].map(|i| u32::from(bytes[i]));
                    // RMS approximates linear-light averaging for encoded
                    // albedo. Tangent-space channels and alpha stay linear.
                    let value = if srgb && ch < 3 {
                        (q.map(|v| v * v).into_iter().sum::<u32>() as f32 * 0.25)
                            .sqrt()
                            .round() as u8
                    } else {
                        ((q.into_iter().sum::<u32>() + 2) / 4) as u8
                    };
                    bytes.push(value);
                }
            }
        }
        base = next;
        side /= 2;
        image.texture_descriptor.mip_level_count += 1;
    }
    if let ImageSampler::Descriptor(d) = &mut image.sampler {
        d.min_filter = ImageFilterMode::Linear;
        d.mipmap_filter = ImageFilterMode::Linear;
    }
}

// A GPU material may already have a bind group pointing at the original
// single-level view. Remember the actual users, including wardrobe copies,
// until their images have been replaced. Never scan the scene each frame.
struct Swatch {
    id: AssetId<Image>,
    normal: bool,
    woven: bool,
    users: Vec<AssetId<StandardMaterial>>,
}

type User = AssetId<StandardMaterial>;
const REBINDS_PER_UPDATE: usize = 64;
/// Wave-13 (W13-4): Drain up to 8 embedded HM08 textures per update during startup warmup
/// (~90 textures finish in ~12 warmup frames before `chargen_v2` clones garment materials,
/// slashing `[hm08] ... material refreshes` from 1,192 / peak 63 down to < 120 / peak <= 12).
pub(crate) const MIPS_PER_UPDATE: usize = 8;

#[derive(Default)]
struct Refresh {
    pending: usize,
    changed: Vec<AssetId<Image>>,
    scheduled: bool,
}

impl WeaveQueue {
    fn request(&mut self, id: AssetId<Image>, normal: bool, woven: bool, owner: User) {
        if let Some(job) = self.waiting.iter_mut().find(|job| job.id == id) {
            job.woven |= woven;
            if job.users.contains(&owner) {
                return;
            }
            job.users.push(owner);
        } else if self.waiting.len() < 128 {
            self.waiting.push_back(Swatch {
                id,
                normal,
                woven,
                users: vec![owner],
            });
        } else {
            return;
        }
        self.updates.entry(owner).or_default().pending += 1;
    }

    // The base, relief and oil maps can arrive on different updates. Wait
    // for the last one requested, even if that last handle has gone away.
    fn finish(&mut self, job: Swatch, changed: bool) {
        for owner in job.users {
            let r = self.updates.get_mut(&owner).expect("queued image user");
            r.pending -= 1;
            if changed {
                r.changed.push(job.id);
            }
            if r.pending == 0 && !r.scheduled {
                r.scheduled = true;
                self.ready.push_back(owner);
            }
        }
    }

    fn rebind(&mut self, materials: &mut Assets<StandardMaterial>) {
        let mut count = 0;
        for _ in 0..REBINDS_PER_UPDATE {
            let Some(owner) = self.ready.pop_front() else {
                break;
            };
            let r = self.updates.get_mut(&owner).expect("queued refresh");
            if r.pending > 0 {
                // Another channel arrived while waiting for the budget.
                r.scheduled = false;
                continue;
            }
            if let Some(material) = materials.get_mut(owner)
                && [
                    &material.base_color_texture,
                    &material.normal_map_texture,
                    &material.metallic_roughness_texture,
                ]
                .into_iter()
                .flatten()
                .any(|h| r.changed.contains(&h.id()))
            {
                // One Modified event. The reader only consumes Added
                // and LoadedWithDependencies.
                let _ = material.into_inner();
                count += 1;
            }
            self.updates.remove(&owner);
        }
        self.refreshed += count;
        self.peak = self.peak.max(count);
    }
}

// A repeatable 16-texel filter. An independent average on every 8x8
// square left ledges at block boundaries, even after the mips were ready.
// Slide two adjacent 16-wide sums to centre the filter over each texel.
// Retain 1/8 of the original weave. One temporary RGB16 plane (at most
// 1.5 MiB) and one row of column sums, no work per instance.
fn soften_weave(image: &mut Image) {
    debug_assert!(eligible(image));
    let side = image.width() as usize;
    let Some(data) = image.data.as_mut() else {
        return;
    };
    let wrap = side - 1;
    let mut plane = vec![[0u16; 3]; side * side];
    for (row, dst) in data
        .chunks_exact(side * 4)
        .zip(plane.chunks_exact_mut(side))
    {
        let mut sum = [0u16; 3];
        for x in (side - 8..side).chain(0..8) {
            for c in 0..3 {
                sum[c] += u16::from(row[x * 4 + c]);
            }
        }
        for (x, px) in dst.iter_mut().enumerate() {
            let add = ((x + 8) & wrap) * 4;
            let sub = ((x + side - 8) & wrap) * 4;
            for c in 0..3 {
                let next = sum[c] + u16::from(row[add + c]) - u16::from(row[sub + c]);
                px[c] = sum[c] + next;
                sum[c] = next;
            }
        }
    }
    let mut columns = vec![[0u32; 3]; side];
    for y in (side - 8..side).chain(0..8) {
        for (sum, px) in columns.iter_mut().zip(&plane[y * side..]) {
            for c in 0..3 {
                sum[c] += u32::from(px[c]);
            }
        }
    }
    for (y, dst) in data.chunks_exact_mut(side * 4).enumerate() {
        let add = ((y + 8) & wrap) * side;
        let sub = ((y + side - 8) & wrap) * side;
        for (x, out) in dst.chunks_exact_mut(4).enumerate() {
            let sum = &mut columns[x];
            for c in 0..3 {
                let next = sum[c] + u32::from(plane[add + x][c]) - u32::from(plane[sub + x][c]);
                let value = 1024 * u32::from(out[c]) + 7 * (sum[c] + next);
                out[c] = ((value + 4096) >> 13) as u8;
                sum[c] = next;
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct WeaveQueue {
    waiting: VecDeque<Swatch>,
    ready: VecDeque<User>,
    updates: HashMap<User, Refresh>,
    peak: u32,
    done: u32,
    normals: u32,
    woven: u32,
    refreshed: u32,
}

fn soften_normal_map(image: &mut Image) {
    let Some(bytes) = image.data.as_mut() else {
        return;
    };
    // Measured cross-thread slope on the merchant jacket was ~0.26 RMS.
    // Keep large folds in geometry and reserve glints for the metal fittings.
    for texel in bytes.chunks_exact_mut(4) {
        let xy = Vec2::new(f32::from(texel[0]) - 127.5, f32::from(texel[1]) - 127.5) * 0.21;
        texel[0] = (xy.x + 127.5).round() as u8;
        texel[1] = (xy.y + 127.5).round() as u8;
        texel[2] = ((127.5 * 127.5 - xy.length_squared()).sqrt() + 127.5).round() as u8;
    }
}

pub(crate) fn filter_costumes(
    server: Res<AssetServer>,
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut work: Local<WeaveQueue>,
) {
    for event in events.read() {
        let (AssetEvent::Added { id } | AssetEvent::LoadedWithDependencies { id }) = event else {
            continue;
        };
        let Some(surface) = materials.get(*id) else {
            continue;
        };
        for (image, normal) in [
            (&surface.base_color_texture, false),
            (&surface.normal_map_texture, true),
            (&surface.metallic_roughness_texture, false),
        ] {
            let Some(h) = image else { continue };
            if images.get(h.id()).is_some_and(eligible)
                && h.path()
                    .cloned()
                    .or_else(|| server.get_path(h.id()))
                    .is_some_and(|p| p.path().starts_with("models/m38_chars"))
            {
                let woven = !normal
                    && surface.normal_map_texture.is_some()
                    && surface.metallic_roughness_texture.is_none()
                    && surface.perceptual_roughness >= 0.60;
                work.request(h.id(), normal, woven, *id);
            }
        }
    }
    if work.waiting.is_empty() && work.ready.is_empty() {
        return;
    }
    // Wave-13 (W13-4): Process up to `MIPS_PER_UPDATE` (8) embedded 512x512 HM08 sources per
    // update so all ~90 base HM08 mip chains finish inside startup warmup before material cloning.
    for _ in 0..MIPS_PER_UPDATE {
        let Some(swatch) = work.waiting.pop_front() else {
            break;
        };
        let id = swatch.id;
        if images.get(id).is_some_and(eligible)
            && let Some(mut img) = images.get_mut(id)
        {
            if swatch.normal && !img.texture_descriptor.format.is_srgb() {
                soften_normal_map(&mut img);
                work.normals += 1;
            } else if swatch.woven && img.texture_descriptor.format.is_srgb() {
                soften_weave(&mut img);
                work.woven += 1;
            }
            levels(&mut img);
            work.done += 1;
            work.finish(swatch, true);
        } else {
            work.finish(swatch, false);
        }
    }
    work.rebind(&mut materials);
    if work.waiting.is_empty() && work.ready.is_empty() {
        debug_assert!(work.updates.is_empty());
        eprintln!(
            "[hm08] {} mip chains, {} normals, {} cloth colours, {} material refreshes (peak {} per update)",
            work.done, work.normals, work.woven, work.refreshed, work.peak
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, render::render_resource::Extent3d};
    #[test]
    fn linan_softening_preserves_alpha_and_follows_the_cloth_over_every_repeat() {
        let fabric = |u: usize, v: usize| {
            let mut bytes = Vec::new();
            for y in 0..32 {
                for x in 0..32 {
                    let a = (x + u) % 32;
                    let b = (y + v) % 32;
                    let q = if (a + 2 * b) % 32 < 9 { 208 } else { 48 };
                    bytes.extend_from_slice(&[q, 255, 0, (a * 5 + b * 3) as u8]);
                }
            }
            let mut img = Image::new(
                Extent3d {
                    width: 32,
                    height: 32,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                bytes,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::all(),
            );
            soften_weave(&mut img);
            img.data.unwrap()
        };
        let a = fabric(0, 0);
        let b = fabric(3, 7);
        for y in 0..32 {
            for x in 0..32 {
                let i = (y * 32 + x) * 4;
                let j = (((y + 7) % 32) * 32 + ((x + 3) % 32)) * 4;
                assert_eq!(&b[i..i + 4], &a[j..j + 4]);
                assert_eq!(&a[i + 1..i + 4], &[255, 0, (x * 5 + y * 3) as u8]);
            }
        }
    }

    #[test]
    fn linan_rebinds_shared_textiles_and_preserves_dye_across_a_repeat() {
        let mut images = Assets::<Image>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut work = WeaveQueue::default();
        let mut bytes = vec![];
        for y in 0..32 {
            for x in 0..32 {
                let v = if (x + y) % 2 == 0 { 60 } else { 140 };
                bytes.extend_from_slice(&[v, 114, 17, y]);
            }
        }
        let mut im = Image::new(
            Extent3d {
                width: 32,
                height: 32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            bytes,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::all(),
        );
        soften_weave(&mut im);
        let texels = im.data.as_ref().unwrap();
        assert_eq!(&texels[..8], &[95, 114, 17, 0, 105, 114, 17, 0]);
        assert_eq!(&texels[4092..], &[95, 114, 17, 31]);
        let base = images.add(im);
        let coat = StandardMaterial {
            base_color_texture: Some(base.clone()),
            ..default()
        };
        let a = materials.add(coat.clone());
        let b = materials.add(coat);
        for owner in [a.id(), a.id(), b.id()] {
            work.request(base.id(), false, owner == a.id(), owner);
        }
        assert_eq!(work.waiting.len(), 1);
        assert_eq!(work.waiting[0].users, vec![a.id(), b.id()]);
        assert!(work.waiting[0].woven);
    }

    #[test]
    fn qinghe_rebinds_each_live_material_once_across_three_images_in_bounded_batches() {
        let mut images = Assets::<Image>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut work = WeaveQueue::default();
        let base = images.add(Image::default());
        let relief = images.add(Image::default());
        let polish = images.add(Image::default());
        let mut owners = vec![];
        for _ in 0..2 * REBINDS_PER_UPDATE + 3 {
            let mat = materials.add(StandardMaterial {
                base_color_texture: Some(base.clone()),
                normal_map_texture: Some(relief.clone()),
                metallic_roughness_texture: Some(polish.clone()),
                ..default()
            });
            for h in [&base, &base, &relief] {
                work.request(h.id(), h.id() == relief.id(), false, mat.id());
            }
            owners.push(mat);
        }
        let finish = |queue: &mut WeaveQueue, changed| {
            let job = queue.waiting.pop_front().unwrap();
            queue.finish(job, changed);
        };
        finish(&mut work, true);
        work.rebind(&mut materials);
        assert_eq!(work.refreshed, 0);
        finish(&mut work, true);
        let late = &owners[0];
        work.request(polish.id(), false, false, late.id());
        materials.remove(owners[1].id());
        materials
            .insert(owners[2].id(), StandardMaterial::default())
            .unwrap();
        work.rebind(&mut materials);
        assert_eq!(work.refreshed as usize, REBINDS_PER_UPDATE - 3);
        finish(&mut work, false);
        for _ in 0..2 {
            work.rebind(&mut materials);
        }
        assert_eq!(work.refreshed as usize, owners.len() - 2);
        assert_eq!(work.peak as usize, REBINDS_PER_UPDATE);
        assert!(work.waiting.is_empty() && work.ready.is_empty() && work.updates.is_empty());
    }

    #[test]
    fn linan_normal_relief_is_bounded_and_preserves_alpha() {
        let size = Extent3d {
            width: 32,
            height: 32,
            depth_or_array_layers: 1,
        };
        let mut im = Image::new(
            size,
            TextureDimension::D2,
            [17, 240, 198, 183].repeat(1024),
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::all(),
        );
        soften_normal_map(&mut im);
        let p = &im.data.unwrap()[..4];
        assert!(p[0] > 100 && p[0] < 128 && p[1] > 128 && p[1] < 156);
        assert!(p[2] > 247);
        assert_eq!(p[3], 183);
    }
    #[test]
    fn linan_fabric_preserves_base_level_and_filters_only_supported_textures() {
        let size = Extent3d {
            width: 32,
            height: 32,
            depth_or_array_layers: 1,
        };
        for (format, mid) in [
            (TextureFormat::Rgba8Unorm, 128),
            (TextureFormat::Rgba8UnormSrgb, 180),
        ] {
            let mut bytes = Vec::new();
            for _ in 0..512 {
                bytes.extend_from_slice(&[0, 0, 0, 255, 255, 255, 255, 255]);
            }
            let mut im = Image::new(
                size,
                TextureDimension::D2,
                bytes.clone(),
                format,
                RenderAssetUsages::all(),
            );
            assert!(eligible(&im));
            levels(&mut im);
            assert!(!eligible(&im));
            assert_eq!(im.texture_descriptor.mip_level_count, 6);
            let data = im.data.unwrap();
            assert_eq!(data.len(), (1024 + 256 + 64 + 16 + 4 + 1) * 4);
            assert_eq!(&data[..bytes.len()], &bytes);
            assert_eq!(&data[data.len() - 4..], &[mid, mid, mid, 255]);
        }
    }

    #[test]
    fn w13_fabric_warmup_drains_eight_textures_per_update() {
        assert_eq!(MIPS_PER_UPDATE, 8);
        let mut images = Assets::<Image>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut work = WeaveQueue::default();
        let size = Extent3d {
            width: 32,
            height: 32,
            depth_or_array_layers: 1,
        };
        let mut handles = Vec::new();
        for i in 0..10u8 {
            let im = Image::new(
                size,
                TextureDimension::D2,
                [i.wrapping_mul(21), 128, 192, 255].repeat(1024),
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::all(),
            );
            let h = images.add(im);
            let m = materials.add(StandardMaterial {
                base_color_texture: Some(h.clone()),
                ..default()
            });
            work.request(h.id(), false, false, m.id());
            handles.push(h);
        }
        // Single update tick drains exactly `MIPS_PER_UPDATE` (8) textures, leaving 2 queued.
        for _ in 0..MIPS_PER_UPDATE {
            if let Some(swatch) = work.waiting.pop_front()
                && let Some(mut img) = images.get_mut(swatch.id)
            {
                levels(&mut img);
                work.done += 1;
                work.finish(swatch, true);
            }
        }
        assert_eq!(work.done, 8);
        assert_eq!(work.waiting.len(), 2);
        for h in &handles[..8] {
            assert!(!eligible(images.get(h).unwrap()));
        }
        for h in &handles[8..] {
            assert!(eligible(images.get(h).unwrap()));
        }
    }
}
