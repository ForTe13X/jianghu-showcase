use super::*;
use image::Rgba;
use std::path::PathBuf;

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn jar() -> Manifest {
    let raw = std::fs::read(assets().join(DIRECTORY).join("wine_jar_rbd_manifest.json")).unwrap();
    serde_json::from_slice(&raw).unwrap()
}

#[test]
fn playback_samples_both_endpoints_and_holds_without_tick_precision_loss() {
    assert_eq!(playback(0, 63), (0.0, 0.0));
    assert_eq!(playback(31, 63), (31.0, 0.5));
    assert_eq!(playback(62, 63), (62.0, 1.0));
    assert_eq!(playback(u64::MAX, 63), (62.0, 1.0));
    assert_eq!(playback(u64::MAX, 1), (0.0, 0.0));
}

#[test]
fn png_reads_both_channels_from_the_declared_row_through_the_last_frame() {
    let mut m = jar();
    m.motion = None;
    m.piece_count = 1;
    m.tex_width = 4;
    m.tex_height = 6;
    m.pivot_row = 1;
    m.frame_row_start = 3;
    m.frame_count = 3;
    m.pos_min = [0.0; 3];
    m.pos_max = [1.0; 3];
    m.pivot_min = [0.0; 3];
    m.pivot_max = [1.0; 3];
    m.piece_pivots_xyz = Some(vec![[0.25, 0.5, 0.75]]);
    check_manifest(&m, "wine_jar").unwrap();
    let mut pos = RgbaImage::new(4, 6);
    let mut rot = RgbaImage::new(4, 6);
    pos.put_pixel(0, 1, Rgba([0, 255, 0, 255]));
    pos.put_pixel(0, 3, Rgba([1, 1, 1, 255]));
    pos.put_pixel(0, 4, Rgba([255, 0, 0, 255]));
    pos.put_pixel(0, 5, Rgba([0, 0, 255, 255]));
    rot.put_pixel(0, 3, Rgba([128, 128, 128, 255]));
    rot.put_pixel(0, 4, Rgba([255, 128, 128, 128]));
    rot.put_pixel(0, 5, Rgba([128, 255, 128, 128]));
    let (p, q) = decode_png(&m, &pos, &rot).unwrap();
    assert_eq!((p.len(), q.len()), (64, 48));
    assert_eq!(pixel(&p), Vec4::new(0.25, 0.5, 0.75, 1.0));
    assert_eq!(pixel(&p[16..]), Vec4::W);
    assert_eq!(pixel(&q), Vec4::W);
    assert_eq!(pixel(&p[32..]), Vec4::X + Vec4::W);
    assert!(pixel(&q[16..]).x > 0.999);
    assert_eq!(pixel(&p[48..]), Vec4::Z + Vec4::W);
    assert!(pixel(&q[32..]).y > 0.999);
    validate_and_bound(&m, &p, &q).unwrap();
    m.piece_pivots_xyz = None;
    let (p, _) = decode_png(&m, &pos, &rot).unwrap();
    assert_eq!(pixel(&p), Vec4::Y + Vec4::W);
    rot.put_pixel(0, 5, Rgba([128; 4]));
    assert!(decode_png(&m, &pos, &rot).is_err());
}

#[test]
fn a_longer_take_adds_rows_without_changing_the_piece_axis_or_the_short_format() {
    check_manifest(&jar(), "wine_jar").unwrap();
    assert_eq!(playback(63, 127), (63.0, 0.5));
    assert_eq!(playback(u64::MAX, 127), (126.0, 1.0));
    let mut short = jar();
    short.frame_count = 63;
    short.tex_height = 64;
    short.motion = None;
    check_manifest(&short, "wine_jar").unwrap();
    let mut pos = RgbaImage::new(64, 64);
    let rot = RgbaImage::from_pixel(64, 64, Rgba([128, 128, 128, 255]));
    pos.put_pixel(0, 63, Rgba([255, 255, 255, 255]));
    let (p, q) = decode_png(&short, &pos, &rot).unwrap();
    let stride = short.piece_count as usize * 16;
    assert_eq!((p.len(), q.len()), (64 * stride, 63 * stride));
    assert!(
        pixel(&p[63 * stride..])
            .truncate()
            .abs_diff_eq(Vec3::from(short.pos_max), 1e-5)
    );
    validate_and_bound(&short, &p, &q).unwrap();
    for (width, height, frames) in [(65, 128, 127), (64, 129, 127), (64, 128, 128), (64, 64, 64)] {
        let bad = Manifest {
            tex_width: width,
            tex_height: height,
            frame_count: frames,
            ..jar()
        };
        assert!(check_manifest(&bad, "wine_jar").is_err());
    }
}

#[test]
fn invalid_metadata_cannot_allocate_or_address_an_unrelated_path() {
    assert!(load(&assets(), "../wine_jar").is_err());
    assert!(check_manifest(&jar(), "other").is_err());
    for bad in [
        Manifest {
            piece_count: 0,
            ..jar()
        },
        Manifest {
            frame_count: u32::MAX,
            ..jar()
        },
        Manifest {
            frame_row_start: u32::MAX,
            ..jar()
        },
        Manifest {
            pivot_row: 1,
            ..jar()
        },
        Manifest {
            tex_height: 63,
            ..jar()
        },
        Manifest {
            tex_width: 1,
            ..jar()
        },
        Manifest {
            piece_pivots_xyz: Some(Vec::new()),
            ..jar()
        },
        Manifest {
            glb_rel_path: "../bad.glb".into(),
            ..jar()
        },
        Manifest {
            is_srgb: true,
            ..jar()
        },
        Manifest { fps: 24, ..jar() },
    ] {
        assert!(check_manifest(&bad, "wine_jar").is_err());
    }
}

#[test]
fn stale_mesh_damaged_data_and_truncation_are_rejected() {
    let m = jar();
    let spec = m.motion.unwrap();
    let mut mesh = std::fs::read(assets().join(m.glb_rel_path)).unwrap();
    let mut data = std::fs::read(assets().join(&spec.rel_path)).unwrap();
    let size = data.len();
    check_pair(&spec, &data, size, &mesh).unwrap();
    assert!(check_pair(&spec, &data[..size - 1], size, &mesh).is_err());
    mesh[24] ^= 1;
    assert!(check_pair(&spec, &data, size, &mesh).is_err());
    mesh[24] ^= 1;
    data[size - 1] ^= 1;
    assert!(check_pair(&spec, &data, size, &mesh).is_err());
}

#[test]
fn invalid_float_transforms_and_displaced_rest_poses_are_rejected() {
    let m = jar();
    let v = load(&assets(), "wine_jar").unwrap();
    let mut p = v.positions;
    let mut q = v.rotations;
    let first = v.pieces as usize * 16;
    p[first..first + 4].copy_from_slice(&0.01f32.to_le_bytes());
    assert!(validate_and_bound(&m, &p, &q).is_err());
    p[first..first + 4].fill(0);
    validate_and_bound(&m, &p, &q).unwrap();
    q[first..first + 16].fill(0);
    assert!(validate_and_bound(&m, &p, &q).is_err());
    q[first..first + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(validate_and_bound(&m, &p, &q).is_err());
    q[first..first + 4].copy_from_slice(&1f32.to_le_bytes());
    p[first * 2..first * 2 + 4].copy_from_slice(&f32::INFINITY.to_le_bytes());
    assert!(validate_and_bound(&m, &p, &q).is_err());
}

#[test]
fn swept_bounds_cover_an_interpolated_fragment_outside_the_rest_mesh() {
    let mut m = jar();
    m.piece_count = 1;
    m.frame_count = 2;
    m.piece_pivots_xyz = Some(vec![[0., 0.25, 0.]]);
    m.motion.as_mut().unwrap().piece_radii_m = vec![0.5];
    let bytes = |v: &[Vec4]| {
        v.iter()
            .flat_map(|x| x.to_array())
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<u8>>()
    };
    let p = bytes(&[
        Vec4::new(0., 0.25, 0., 1.),
        Vec4::W,
        Vec4::new(4., 1., 2., 1.),
    ]);
    let q = bytes(&[Vec4::W, Vec4::Z]);
    let (lo, hi) = validate_and_bound(&m, &p, &q).unwrap();
    assert!(lo.cmple(Vec3::new(-0.5, -0.25, -0.5)).all());
    assert!(hi.cmpge(Vec3::new(4.5, 1.75, 2.5)).all());
    for step in 0..=16 {
        let t = step as f32 / 16.;
        let center = Vec3::new(4., 1., 2.) * t + Vec3::Y * 0.25;
        let rotation = Vec4::W.lerp(Vec4::Z, t).normalize();
        let point = center + glam::Quat::from_array(rotation.to_array()) * (0.5 * Vec3::X);
        assert!(point.cmpge(lo).all() && point.cmple(hi).all());
    }
}

#[test]
fn shipped_pack_matches_compact_uploads_and_keeps_the_png_route_readable() {
    let base = assets();
    let dir = base.join(DIRECTORY);
    let bytes = std::fs::read(dir.join("rbd_vat_pack_manifest.json")).unwrap();
    let pack: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let props = pack["props"].as_array().unwrap();
    assert_eq!(props.len(), 11);
    let mut total = 0;
    let mut samples = 0;
    for prop in props {
        let stem = prop["prop_id"].as_str().unwrap();
        let clip = load(&base, stem).unwrap();
        assert_eq!(clip.source, Source::HoudiniF32);
        assert_eq!((clip.uv_width, clip.frames), (64, 127));
        assert_eq!(
            clip.upload_bytes(),
            prop["vram_rgba32f_bytes"].as_u64().unwrap()
        );
        let data = std::fs::read(base.join(prop["motion_rel_path"].as_str().unwrap())).unwrap();
        assert_eq!(clip.positions, data[..clip.positions.len()]);
        assert_eq!(clip.rotations, data[clip.positions.len()..]);
        assert!(prop["bullet_unpack_verify_err_mm"].as_f64().unwrap() < 1.0);
        samples += prop["bullet_unpack_point_samples"].as_u64().unwrap();
        total += clip.upload_bytes();
        let file = bounded(&dir.join(format!("{stem}_rbd_manifest.json")), 65536).unwrap();
        let mut m: Manifest = serde_json::from_slice(&file).unwrap();
        m.motion = None;
        let pos = read_png(&dir.join(format!("{stem}_rbd_pos.png")), &m).unwrap();
        let rot = read_png(&dir.join(format!("{stem}_rbd_rot.png")), &m).unwrap();
        let (p, q) = decode_png(&m, &pos, &rot).unwrap();
        validate_and_bound(&m, &p, &q).unwrap();
        assert_eq!((p.len() + q.len()) as u64, clip.upload_bytes());
    }
    assert_eq!(samples, 3_096_260);
    assert_eq!(total, pack["rbd_vat_rgba32f_bytes"].as_u64().unwrap());
    assert_eq!(total, 1_248_480);
    assert!(total as f64 / (1024.0 * 1024.0) <= 1.20);
}
