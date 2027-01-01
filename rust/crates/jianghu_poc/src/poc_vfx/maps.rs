//! One loader for the live laboratory and the benchmark. Count decoded
//! bytes, including procedural replacements when a source is absent.
use super::*;

pub(super) struct Maps {
    pub(super) bytes: u64,
    pub(super) water_flow_tex: Handle<Image>,
    pub(super) water_caustics_tex: Handle<Image>,
    pub(super) fire_noise_tex: Handle<Image>,
    pub(super) pyro_flipbook_tex: Handle<Image>,
    pub(super) pyro_6way: PyroAtlas,
    pub(super) pom_height_tex: Handle<Image>,
    pub(super) pom_normal_tex: Handle<Image>,
    pub(super) wet_blood_tex: Handle<Image>,
}

pub(super) fn load(vfx_dir: &Path, images: &mut Assets<Image>) -> Maps {
    // SurfaceArcsPlugin owns this upload. Only its dimensions are shared.
    let mut vram_bytes = u64::from(ARC_NOISE_SIDE).pow(2) * 4;
    let water_flow_img = load_rgba_png_as_image(
        &vfx_dir.join("water_slash_flow.png"),
        false,
        ImageAddressMode::Repeat,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_water_flow);
    vram_bytes += image_decoded_vram_bytes(&water_flow_img);
    let water_flow_tex = images.add(water_flow_img);

    let water_caustics_img = load_rgba_png_as_image(
        &vfx_dir.join("water_caustics.png"),
        false,
        ImageAddressMode::Repeat,
        ImageAddressMode::Repeat,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_water_caustics);
    vram_bytes += image_decoded_vram_bytes(&water_caustics_img);
    let water_caustics_tex = images.add(water_caustics_img);

    let fire_noise_img = load_rgba_png_as_image(
        &vfx_dir.join("fire_arc_noise.png"),
        false,
        ImageAddressMode::Repeat,
        ImageAddressMode::Repeat,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_fire_noise);
    vram_bytes += image_decoded_vram_bytes(&fire_noise_img);
    let fire_noise_tex = images.add(fire_noise_img);

    // Compact 128x128 (64 KiB) procedural mist wisp replaces legacy 4 MiB R0 flipbook
    let pyro_flipbook_img = build_procedural_pyro_flipbook();
    vram_bytes += image_decoded_vram_bytes(&pyro_flipbook_img);
    let pyro_flipbook_tex = images.add(pyro_flipbook_img);

    let pyro_6way = PyroAtlas::load(&PyroCatalog::open(vfx_dir), Elemental6WayKind::Pyro, images)
        .unwrap_or_else(|| {
            PyroAtlas::procedural(
                images,
                8,
                DEFAULT_PYRO_6WAY_FLOW_CELL,
                build_procedural_pyro_6way_triplet(),
            )
        });
    vram_bytes += pyro_6way.upload_bytes();

    let pom_height_img = load_rgba_png_as_image(
        &vfx_dir.join("fissure_pom_height.png"),
        false,
        ImageAddressMode::ClampToEdge,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    );

    let pom_normal_img = load_rgba_png_as_image(
        &vfx_dir.join("fissure_pom_normal.png"),
        false,
        ImageAddressMode::ClampToEdge,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    );
    let (pom_height_img, pom_normal_img) = match (pom_height_img, pom_normal_img) {
        (Some(h), Some(n)) => (h, n),
        (h, n) => {
            let (fallback_h, fallback_n) = build_procedural_fissure_pom_pair();
            (h.unwrap_or(fallback_h), n.unwrap_or(fallback_n))
        }
    };
    vram_bytes += image_decoded_vram_bytes(&pom_height_img);
    let pom_height_tex = images.add(pom_height_img);
    vram_bytes += image_decoded_vram_bytes(&pom_normal_img);
    let pom_normal_tex = images.add(pom_normal_img);

    let wet_blood_img = load_rgba_png_as_image(
        &vfx_dir.join("wet_blood_decal.png"),
        false,
        ImageAddressMode::ClampToEdge,
        ImageAddressMode::ClampToEdge,
        ImageFilterMode::Linear,
    )
    .unwrap_or_else(build_procedural_wet_blood);
    vram_bytes += image_decoded_vram_bytes(&wet_blood_img);
    let wet_blood_tex = images.add(wet_blood_img);

    Maps {
        bytes: vram_bytes,
        water_flow_tex,
        water_caustics_tex,
        fire_noise_tex,
        pyro_flipbook_tex,
        pyro_6way,
        pom_height_tex,
        pom_normal_tex,
        wet_blood_tex,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes_for(dir: &Path) -> u64 {
        let mut images = Assets::<Image>::default();
        let maps = load(dir, &mut images);
        let actual = images
            .iter()
            .map(|(_, img)| image_decoded_vram_bytes(img))
            .sum::<u64>();
        assert_eq!(maps.bytes, actual + 64 * 64 * 4);
        maps.bytes
    }

    #[test]
    fn live_maps_agree_with_the_manifest_and_low_tier_buffer_layout() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let dir = root.join("pbr/vfx");
        let doc: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("vfx_manifest.json")).unwrap()).unwrap();
        let r4 = &doc["r4_vram_audit"];
        let actual = bytes_for(&dir) + compute_rbd_vat_total_bytes(&root);
        assert_eq!(r4["active_texture_bytes"].as_u64(), Some(actual));
        assert_eq!(
            r4["gpu_pbd_low64k_bytes"].as_u64(),
            Some(crate::gpu_pbd_compute::gpu_pbd_vram_bytes(
                jianghu_core::user_options::GpuPbdTier::Low64k
            ))
        );
    }

    #[test]
    fn missing_data_measures_the_fallback_images_instead_of_guessing_their_dimensions() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("absent-vfx-test");
        assert!(!dir.exists());
        assert!(bytes_for(&dir) > 64 * 64 * 4);
    }
}
