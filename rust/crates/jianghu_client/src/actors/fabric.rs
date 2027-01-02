//! Embedded character textures have only level zero even when the glTF sampler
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
        && (32..=2048).contains(&w)
        && w.is_power_of_two()
        && image
            .data
            .as_ref()
            .is_some_and(|b| b.len() == (4 * w * w) as usize)
}

pub(crate) fn levels(image: &mut Image) {
    debug_assert!(eligible(image));
    let srgb = image.texture_descriptor.format.is_srgb();
    let mut side = image.width() as usize;
    let Some(bytes) = image.data.as_mut() else {
        return;
    };
    // Each smaller square is exactly a quarter of its parent. Reserve
    // the final size once instead of doubling the decoded texture.
    bytes.reserve_exact((bytes.len() - 4) / 3);
    let mut base = 0;
    while side > 1 {
        let next = bytes.len();
        bytes.resize(next + side * side, 0);
        let (input, output) = bytes.split_at_mut(next);
        let src = input[base..].as_chunks::<4>().0;
        let dst = output.as_chunks_mut::<4>().0;
        for y in 0..side / 2 {
            for x in 0..side / 2 {
                let a = 2 * (y * side + x);
                let b = a + side;
                let out = &mut dst[y * (side / 2) + x];
                for (c, channel) in out.iter_mut().enumerate() {
                    let u = u32::from(src[a][c]);
                    let v = u32::from(src[a + 1][c]);
                    let s = u32::from(src[b][c]);
                    let t = u32::from(src[b + 1][c]);
                    // RMS approximates linear light on the encoded
                    // albedo. Alpha and tangent-space data stay linear.
                    *channel = if srgb && c < 3 {
                        ((u * u + v * v + s * s + t * t) as f32 * 0.25)
                            .sqrt()
                            .round() as u8
                    } else {
                        ((u + v + s + t + 2) / 4) as u8
                    };
                }
            }
        }
        base = next;
        side /= 2;
    }
    set_mips(image, image.width().ilog2() + 1);
}

fn set_mips(image: &mut Image, count: u32) {
    image.texture_descriptor.mip_level_count = count;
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
/// Limit CPU mip generation to a small batch per update. Residents
/// can share a source before all of its maps have finished loading.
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

#[derive(Resource, Default)]
pub(crate) struct WeaveQueue {
    waiting: VecDeque<Swatch>,
    ready: VecDeque<User>,
    updates: HashMap<User, Refresh>,
    peak: u32,
    done: u32,
    reused: u32,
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

// In the source HM08 materials brocade starts at 0.52 roughness,
// leather tops out at 0.48. Residents share the same images. A seasonal
// dye can change the roughness of one copy, never the source image.
fn woven(surface: &StandardMaterial, imported: bool) -> bool {
    imported
        && surface.normal_map_texture.is_some()
        && surface.metallic_roughness_texture.is_none()
        && surface.perceptual_roughness >= 0.50
}

// Upgraded Houdini 22 Copernicus PBR materials carry an authored ORM map
// (`metallic_roughness_texture.is_some()`): preserve their baked Vellum cloth-fold,
// Groom hair-comb, leather, and facial micro-pore normals at full 100% strength instead
// of applying legacy `0.21x` procedural-weave softening!
pub(crate) fn should_soften_normal_map(surface: &StandardMaterial) -> bool {
    surface.metallic_roughness_texture.is_none()
}

pub(crate) fn filter_costumes(
    server: Res<AssetServer>,
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut work: ResMut<WeaveQueue>,
) {
    for event in events.read() {
        let (AssetEvent::Added { id } | AssetEvent::LoadedWithDependencies { id }) = event else {
            continue;
        };
        let Some(surface) = materials.get(*id) else {
            continue;
        };
        let soften_normals = should_soften_normal_map(surface);
        for (image, normal) in [
            (&surface.base_color_texture, false),
            (&surface.normal_map_texture, true),
            (&surface.metallic_roughness_texture, false),
        ] {
            let Some(h) = image else { continue };
            if !images.get(h.id()).is_some_and(eligible) {
                continue;
            }
            let Some(path) = h.path().cloned().or_else(|| server.get_path(h.id())) else {
                continue;
            };
            if path.path().starts_with("models/m38_chars") {
                let soften = !normal && woven(surface, server.get_path(*id).is_some());
                work.request(h.id(), normal && soften_normals, soften, *id);
            } else if path.path()
                == std::path::Path::new(crate::chargen_v2::SONG_CITIZEN_72J_RIG_REL_PATH)
            {
                // The citizen generator already sets the weave strength.
                // Preserve its base pixels and share the filtered levels
                // across every dye and face drawn from this source.
                work.request(h.id(), false, false, *id);
            }
        }
    }
    work.finish_batch(&mut images, &mut materials);
}

impl WeaveQueue {
    /// A freshly dyed copy only needs the image in its final form.
    /// Its source may still be waiting for a GPU material refresh.
    pub(crate) fn preparing(&self, mut users: impl Iterator<Item = User>) -> bool {
        !self.waiting.is_empty()
            && users.any(|id| self.updates.get(&id).is_some_and(|r| r.pending != 0))
    }

    fn finish_batch(
        &mut self,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        if self.waiting.is_empty() && self.ready.is_empty() {
            return;
        }
        let mut budget = MIPS_PER_UPDATE;
        while budget > 0 {
            let Some(swatch) = self.waiting.pop_front() else {
                break;
            };
            budget -= 1;
            let id = swatch.id;
            let Some(source) = images.get(id).filter(|img| eligible(img)) else {
                self.finish(swatch, false);
                continue;
            };
            // Different glTFs can embed the same leather or cotton. Match
            // decoded pixels, colour space and treatment while both originals
            // are still live. Keep every handle and its own wrap modes.
            let same: Vec<usize> = self
                .waiting
                .iter()
                .enumerate()
                .filter_map(|(i, job)| {
                    (job.normal == swatch.normal
                        && job.woven == swatch.woven
                        && images.get(job.id).is_some_and(|other| {
                            eligible(other)
                                && source.texture_descriptor.format
                                    == other.texture_descriptor.format
                                && source.data == other.data
                        }))
                    .then_some(i)
                })
                .take(budget)
                .collect();
            let count = 1 + same.len() as u32;
            let mut img = images.get_mut(id).expect("queued fabric");
            if swatch.normal && !img.texture_descriptor.format.is_srgb() {
                soften_normal_map(&mut img);
                self.normals += count;
            } else if swatch.woven && img.texture_descriptor.format.is_srgb() {
                soften_weave(&mut img);
                self.woven += count;
            }
            levels(&mut img);
            self.done += count;
            self.finish(swatch, true);
            if !same.is_empty() {
                // Allocate one buffer per destination. Never retain pixels
                // between updates or when the actor leaves the scene.
                let mips = img.texture_descriptor.mip_level_count;
                let mut pixels = img.data.clone();
                drop(img);
                self.reused += same.len() as u32;
                budget -= same.len();
                for (n, i) in same.into_iter().enumerate().rev() {
                    let job = self.waiting.remove(i).expect("paired fabric");
                    let mut copy = images.get_mut(job.id).expect("queued copy");
                    copy.data = if n == 0 {
                        pixels.take()
                    } else {
                        pixels.clone()
                    };
                    set_mips(&mut copy, mips);
                    self.finish(job, true);
                }
            }
        }
        self.rebind(materials);
        if self.waiting.is_empty() && self.ready.is_empty() {
            debug_assert!(self.updates.is_empty());
            eprintln!(
                "[hm08] {} mip chains, {} normals, {} cloth colours, {} material refreshes (peak {} per update), {} exact copies",
                self.done, self.normals, self.woven, self.refreshed, self.peak, self.reused
            );
        }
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
        let mut coat = StandardMaterial {
            base_color_texture: Some(base.clone()),
            normal_map_texture: Some(Handle::default()),
            perceptual_roughness: 0.48,
            ..default()
        };
        assert!(!woven(&coat, true)); // leather
        coat.perceptual_roughness = 0.52;
        assert!(woven(&coat, true)); // silk trim
        let a = materials.add(coat.clone());
        coat.perceptual_roughness = 0.86;
        assert!(!woven(&coat, false)); // dyed copy
        let b = materials.add(coat);
        for owner in [a.id(), a.id(), b.id()] {
            let cloth = woven(materials.get(owner).unwrap(), owner == a.id());
            work.request(base.id(), false, cloth, owner);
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
        let mut dyes = Vec::new();
        for i in 0..10u8 {
            let im = Image::new(
                size,
                TextureDimension::D2,
                [if i < 6 { 0 } else { i.wrapping_mul(21) }, 128, 192, 255].repeat(1024),
                if i == 2 {
                    TextureFormat::Rgba8Unorm
                } else {
                    TextureFormat::Rgba8UnormSrgb
                },
                RenderAssetUsages::all(),
            );
            let h = images.add(im);
            let m = materials.add(StandardMaterial {
                base_color_texture: Some(h.clone()),
                ..default()
            });
            work.request(h.id(), i == 1, i == 3, m.id());
            dyes.push(m);
            handles.push(h);
        }
        use crate::chargen_v2::{
            CharGenGarmentSlot, CharGenV2Telemetry, ResidentDnaComponent,
            derive_dna_for_regional_citizen, sync_chargen_v2_residents,
        };
        let sim = jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let hash = sim.state_hash();
        let mut app = App::new();
        app.insert_resource(crate::SimRes(sim))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<CharGenV2Telemetry>()
            .insert_resource(images)
            .insert_resource(materials)
            .insert_resource(work)
            .add_systems(
                Update,
                (
                    |mut weave: ResMut<WeaveQueue>,
                     mut images: ResMut<Assets<Image>>,
                     mut materials: ResMut<Assets<StandardMaterial>>| {
                        weave.finish_batch(&mut images, &mut materials);
                    },
                    sync_chargen_v2_residents,
                )
                    .chain(),
            );
        let dna = derive_dna_for_regional_citizen(
            42,
            3,
            0,
            1,
            jianghu_sim::LiveActivityGoal::WorkingCraft,
        );
        let resident = ResidentDnaComponent::from_dna(dna, Vec3::ONE);
        let world = app.world_mut();
        let waiting = world.spawn((resident, Transform::IDENTITY)).id();
        let ready = world.spawn((resident, Transform::IDENTITY)).id();
        let mut piece = |parent, i: usize| {
            world
                .spawn((ChildOf(parent), MeshMaterial3d(dyes[i].clone())))
                .id()
        };
        let robe = piece(waiting, 0);
        let cuff = piece(waiting, 9);
        let coat = piece(ready, 0);

        app.update();
        let world = app.world();
        let work = world.resource::<WeaveQueue>();
        let images = world.resource::<Assets<Image>>();
        assert_eq!(work.done, 8);
        // Only 0, 4 and 5 agree in all of colour space, target,
        // textile treatment and pixels.
        assert_eq!(work.reused, 2);
        assert_eq!(work.woven, 1);
        for i in [4, 5] {
            let first = images.get(&handles[0]).unwrap();
            let copy = images.get(&handles[i]).unwrap();
            assert_eq!(copy.texture_descriptor.mip_level_count, 6);
            assert_eq!(copy.data, first.data);
        }
        assert_eq!(work.waiting.len(), 2);
        for (i, h) in handles.iter().enumerate() {
            assert_eq!(eligible(images.get(h).unwrap()), i >= 8);
        }
        assert!(world.get::<CharGenGarmentSlot>(coat).is_some());
        for e in [robe, cuff] {
            assert!(world.get::<CharGenGarmentSlot>(e).is_none());
        }
        let original = world
            .get::<MeshMaterial3d<StandardMaterial>>(coat)
            .unwrap()
            .id();
        app.update();
        let world = app.world();
        let work = world.resource::<WeaveQueue>();
        assert_eq!(work.done, 10);
        assert_eq!(work.refreshed, 10);
        let a = world.get::<CharGenGarmentSlot>(robe).unwrap();
        let b = world.get::<CharGenGarmentSlot>(cuff).unwrap();
        assert_ne!(a.is_trim, b.is_trim);
        assert_eq!(a.base_mat.id(), dyes[0].id());
        assert_eq!(b.base_mat.id(), dyes[9].id());
        assert_eq!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(coat)
                .unwrap()
                .id(),
            original
        );
        assert_eq!(world.resource::<crate::SimRes>().0.state_hash(), hash);
    }

    #[test]
    fn w23_houdini22_orm_materials_preserve_full_normal_relief_and_accept_2k_mips() {
        let legacy_no_orm = StandardMaterial {
            normal_map_texture: Some(Handle::default()),
            perceptual_roughness: 0.54,
            ..default()
        };
        assert!(should_soften_normal_map(&legacy_no_orm));
        assert!(woven(&legacy_no_orm, true));

        let houdini_orm = StandardMaterial {
            normal_map_texture: Some(Handle::default()),
            metallic_roughness_texture: Some(Handle::default()),
            perceptual_roughness: 1.0,
            metallic: 0.85,
            ..default()
        };
        assert!(
            !should_soften_normal_map(&houdini_orm),
            "Houdini 22 ORM materials must NOT crush baked Vellum/Groom/face normal maps by 0.21x"
        );
        assert!(!woven(&houdini_orm, true));

        let im_1k = Image::new(
            Extent3d {
                width: 1024,
                height: 1024,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![128u8; 1024 * 1024 * 4],
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::all(),
        );
        assert!(
            eligible(&im_1k),
            "1024x1024 Houdini 22 PBR maps must be eligible for trilinear mip generation"
        );
    }
}
