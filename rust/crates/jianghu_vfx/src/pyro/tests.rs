use super::*;
use serde_json::json;

fn catalog() -> Catalog {
    Catalog::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pbr/vfx")).unwrap()
}

#[test]
fn all_published_velocity_ranges_are_in_cell_space() {
    let book = catalog();
    let mut total = 0;
    for (i, kind) in Element::ALL.into_iter().enumerate() {
        assert_eq!(kind as usize, i);
        let atlas = book.load(kind).unwrap();
        assert_eq!(atlas.grid(), [8, 4, 4, 4][i]);
        assert_eq!(atlas.flow_scale_cell(), [0.10, 0.14, 0.16, 0.14][i]);
        assert_eq!(
            atlas.upload_bytes(),
            u64::from(atlas.grid() * 64).pow(2) * 12
        );
        total += atlas.upload_bytes();
    }
    assert_eq!(total, 5_505_024);
}

#[test]
fn a_damaged_sibling_or_flat_legacy_hint_cannot_change_the_fire_layout() {
    let mut book = catalog();
    let meta = &mut book.pack.archetypes;
    meta.insert("flow_scale_cell".into(), json!(0.97));
    meta.insert("water_mist".into(), json!({"grid": [4,4]}));
    assert!(book.layout(Element::WaterMist).is_err());
    assert_eq!(book.layout(Element::Pyro).unwrap().flow_scale_cell, 0.10);
}

#[test]
fn malformed_grid_units_and_cross_atlas_paths_fail_before_decode() {
    let mut book = catalog();
    let key = Element::Pyro.key();
    let good = book.pack.archetypes[key].clone();
    for (field, value) in [
        ("grid", json!([8, 4])),
        ("grid", json!([u32::MAX, u32::MAX])),
        ("cell_size", json!(u32::MAX)),
        ("cell_size", json!(32)),
        ("frame_count", json!(63)),
        ("atlas_size", json!(511)),
        ("flow_scale_cell", json!(0.0125)),
        ("flow_scale_cell", json!(-0.1)),
        ("flow_scale_atlas", json!(0.1)),
        ("prefix", json!("water_mist_6way")),
        ("prefix", json!("../pyro_6way")),
    ] {
        let mut changed = good.clone();
        changed[field] = value;
        book.pack.archetypes.insert(key.into(), changed);
        assert!(book.layout(Element::Pyro).is_err(), "{field}");
    }
}

#[test]
fn manifest_flow_is_applied_to_its_own_triplet_without_a_per_kind_override() {
    let mut book = catalog();
    let layout = book.pack.archetypes.get_mut("ink_dust").unwrap();
    layout["flow_scale_cell"] = json!(0.20);
    layout["flow_scale_atlas"] = json!(0.05);
    assert_eq!(book.load(Element::InkDust).unwrap().flow_scale_cell(), 0.20);
}

#[test]
fn complete_decode_is_required_before_a_triplet_can_be_used() {
    let mut book = catalog();
    book.pack.archetypes.get_mut("frost_vapor").unwrap()["disk_bytes"] = json!(1);
    assert!(book.load(Element::FrostVapor).is_err());
    let layout = book.pack.archetypes.get_mut("pyro").unwrap();
    layout["cell_size"] = json!(32);
    layout["atlas_size"] = json!(256);
    assert!(book.load(Element::Pyro).is_err());
}
