use super::*;

fn placed(x: i32, z: i32) -> SimWorld {
    let mut w = SimWorld::new(42, 1_200, 96, &ContentRegistry::default());
    w.player.x_mm = x;
    w.player.z_mm = z;
    w.player.active_building = w.scene.building_containing(x, z).map(|b| b.id);
    w
}
fn press(w: &mut SimWorld) {
    w.step(PlayerIntent {
        interact_pressed: true,
        ..Default::default()
    });
}
fn convoy(w: &mut SimWorld) {
    let (x, z) = (w.player.x_mm, w.player.z_mm);
    let c = &mut w.empire_transit.convoys[0];
    c.anchor_region = w.scene.region_at(x, z);
    c.lane_start_mm = (x - 1_000, z);
    c.lane_end_mm = (x + 1_000, z);
    c.local_x_mm = x;
    c.local_z_mm = z;
}
fn move_chest(w: &mut SimWorld, i: usize, distance: i32) {
    let chest = &mut w.scene.chests[i];
    chest.x_mm = w.player.x_mm + distance;
    chest.z_mm = w.player.z_mm;
    chest.is_imperial = false;
    w.chest_opened[i] = false;
}

#[test]
fn hud_each_press_opens_the_chest_it_announced() {
    let mut w = placed(0, 100_000);
    move_chest(&mut w, 0, 3_600);
    move_chest(&mut w, 1, 300);
    w.scene.chests[0].label_zh = "远匣";
    w.scene.chests[1].label_zh = "近匣";
    assert_eq!(w.nearby_chest_prompt(), Some((false, "近匣")));
    assert!(w.nearby_interact_prompt().unwrap().1.contains("近匣"));
    press(&mut w);
    assert!(w.chest_opened[1] && !w.chest_opened[0]);
    assert_eq!(w.nearby_chest_prompt(), Some((false, "远匣")));
    press(&mut w);
    assert!(w.chest_opened[0]);
}

#[test]
fn hud_one_press_cannot_also_claim_a_convoy_reward() {
    let mut w = placed(0, 100_000);
    convoy(&mut w);
    move_chest(&mut w, 0, 900);
    press(&mut w);
    assert!(w.chest_opened[0]);
    assert_eq!(w.empire_transit.escorts_completed, 0);
    assert_eq!(w.empire_transit.arbitrage_trades_completed, 0);
    assert!(
        w.nearby_interact_prompt()
            .unwrap()
            .1
            .contains(w.empire_transit.convoys[0].name_zh)
    );
    press(&mut w);
    assert_eq!(w.empire_transit.escorts_completed, 1);
    assert_eq!(w.empire_transit.arbitrage_trades_completed, 1);
}

#[test]
fn hud_distant_and_upstairs_chests_stay_out_of_reach() {
    let mut w = placed(0, 100_000);
    move_chest(&mut w, 0, 3_601);
    assert_eq!(w.nearby_chest_prompt(), None);
    press(&mut w);
    assert!(!w.chest_opened[0]);
    move_chest(&mut w, 0, 900);
    w.player.floor_level = 1;
    assert_eq!(w.nearby_chest_prompt(), None);
    press(&mut w);
    assert!(!w.chest_opened[0]);
}

#[test]
fn hud_region_transfer_owns_the_press() {
    let mut w = placed(0, 100_000);
    move_chest(&mut w, 0, 900);
    w.step(PlayerIntent {
        interact_pressed: true,
        travel_region: Some(WorldRegionId::LinanWestLake as u8),
        ..Default::default()
    });
    assert_eq!(w.active_region, WorldRegionId::LinanWestLake);
    assert!(!w.chest_opened[0]);
}

#[test]
fn hud_cannot_buy_tea_on_credit_or_silently_join_a_caravan() {
    let mut w = placed(12_400, 78_600);
    w.scene.resource_nodes.clear();
    convoy(&mut w);
    w.hero_build.copper_wen = 11;
    w.open_road.survival.waterskin_charges = 1;
    press(&mut w);
    assert_eq!(w.hero_build.copper_wen, 11);
    assert_eq!(w.open_road.survival.rumors_heard, 0);
    assert_eq!(w.open_road.survival.tea_vigor_ticks, 0);
    assert_eq!(w.open_road.survival.waterskin_charges, 1);
    assert!(!w.open_road.tea_shed_visited);
    assert_eq!(w.empire_transit.escorts_completed, 0);
    let (warn, prompt) = w.nearby_interact_prompt().unwrap();
    assert!(
        warn && prompt.contains("12文") && prompt.contains("1文"),
        "{prompt}"
    );
    w.hero_build.copper_wen = 12;
    let (warn, prompt) = w.nearby_interact_prompt().unwrap();
    assert!(!warn && prompt.contains("12文"));
    press(&mut w);
    assert_eq!(w.hero_build.copper_wen, 0);
    assert_eq!(w.open_road.survival.rumors_heard, 1);
    assert_eq!(w.open_road.survival.tea_stops_taken, 1);
    assert_eq!(w.empire_transit.escorts_completed, 0);
    assert_eq!(w.open_road.survival.waterskin_charges, 4);
    assert!(w.open_road.tea_shed_visited);
}

#[test]
fn hud_cannot_reach_across_an_exterior_wall() {
    let mut w = placed(0, 100_000);
    let b = w
        .scene
        .buildings
        .iter()
        .find(|b| !b.is_background_shell)
        .unwrap();
    let (x, z) = (b.min_x - 1_000, (b.min_z + b.max_z) / 2);
    assert!(w.scene.building_containing(x, z).is_none());
    assert!(w.scene.building_containing(x + 2_000, z).is_some());
    (w.player.x_mm, w.player.z_mm) = (x, z);
    move_chest(&mut w, 0, 2_000);
    assert_eq!(w.nearby_chest_prompt(), None);
    press(&mut w);
    assert!(!w.chest_opened[0]);
}

#[test]
fn hud_hidden_mirror_and_seal_report_the_next_action() {
    let mut w = placed(0, 100_000);
    assert!(w.enter_tomb_site(TombSiteId::QingheCrypt));
    let mir = w.active_tomb.layout.light_puzzle.mirrors[0];
    (w.player.x_mm, w.player.z_mm) = (mir.x_mm, mir.z_mm);
    let p = w.nearby_interact_prompt();
    assert!(p.as_ref().is_some_and(|(_, m)| m.contains("镜")), "{p:?}");
    press(&mut w);
    let l = &mut w.active_tomb.layout.light_puzzle;
    assert_ne!(mir.yaw_octant, l.mirrors[0].yaw_octant);
    l.seal_unlocked = true;
    (w.player.x_mm, w.player.z_mm) = (l.seal_x_mm, l.seal_z_mm);
    let p = w.nearby_interact_prompt();
    assert!(p.as_ref().is_some_and(|(_, m)| m.contains("秘藏")), "{p:?}");
    press(&mut w);
    assert!(w.active_tomb.layout.light_puzzle.relic_vault_claimed);
}

#[test]
fn hud_outdoor_lever_beacon_clue_and_harvest_match_their_action_boundary() {
    let mut w = placed(0, 100_000);
    let (x, z) = (w.player.x_mm, w.player.z_mm);
    let lever = &mut w.scene.maze_levers[0];
    lever.building_id = 250;
    (lever.x_mm, lever.z_mm, lever.y_mm) = (x + 3_201, z, 0);
    let switch = 1 << lever.id;
    let lamp = &mut w.scene.signal_beacons[0];
    (lamp.x_mm, lamp.z_mm, lamp.y_mm) = (x + 3_600, z, 2_601);
    let fire = 1 << (lamp.id & 7);
    let clue = &mut w.scene.clue_nodes[0];
    (clue.x_mm, clue.z_mm, clue.floor_level) = (x + 3_401, z, 0);
    let trace = 1 << clue.id;
    let n = &mut w.scene.resource_nodes[0];
    (n.x_mm, n.z_mm) = (x + 3_401, z);
    let before = w.nearby_interact_prompt();
    assert!(before.is_none(), "{before:?}");
    w.scene.maze_levers[0].x_mm -= 1;
    assert!(
        w.nearby_interact_prompt()
            .unwrap()
            .1
            .contains(w.scene.maze_levers[0].label_zh)
    );
    press(&mut w);
    assert_ne!(w.maze_levers_pulled & switch, 0);
    w.scene.signal_beacons[0].y_mm = w.player.elevation_mm + 2_600;
    assert!(
        w.nearby_interact_prompt()
            .unwrap()
            .1
            .contains(w.scene.signal_beacons[0].label_zh)
    );
    press(&mut w);
    assert_ne!(w.signal_beacons_lit & fire, 0);
    w.scene.clue_nodes[0].x_mm -= 1;
    w.scene.resource_nodes[0].x_mm -= 1;
    assert!(
        w.nearby_interact_prompt()
            .unwrap()
            .1
            .contains(w.scene.clue_nodes[0].title_zh)
    );
    press(&mut w);
    assert_ne!(w.hero_build.pantry.clues_found & trace, 0);
    assert!(!w.node_harvested[0]);
    assert!(w.nearby_interact_prompt().unwrap().1.contains("采集"));
    press(&mut w);
    assert!(w.node_harvested[0]);
}

#[test]
fn hud_ring_does_not_claim_a_chest_behind_the_bell() {
    let mut w = placed(0, 100_000);
    let b = &mut w.scene.signal_beacons[0];
    (b.x_mm, b.z_mm, b.y_mm, b.is_bell) = (2_500, 100_000, 0, true);
    let bit = 1 << (b.id & 7);
    move_chest(&mut w, 0, 4_000);
    assert_eq!(w.nearby_chest_prompt(), None);
    assert!(w.nearby_interact_prompt().unwrap().1.contains("古钟"));
    press(&mut w);
    assert_ne!(w.signal_beacons_lit & bit, 0);
    assert!(!w.chest_opened[0]);
}

#[test]
fn hud_a_roof_and_a_thin_partition_both_separate_the_same_two_points() {
    let mut w = placed(0, 100_000);
    move_chest(&mut w, 0, 2_000);
    assert!(w.nearby_chest_prompt().is_some());
    w.player.on_rooftop = true;
    assert_eq!(w.nearby_chest_prompt(), None);
    w.player.on_rooftop = false;
    w.player.vel_y_mm = -25;
    assert_eq!(w.nearby_chest_prompt(), None);
    w.player.vel_y_mm = 0;
    let mut wall = w.scene.walls[0].clone();
    (wall.floor_level, wall.base_y_mm, wall.height_mm) = (0, 0, 2200);
    (wall.min_x, wall.max_x, wall.min_z, wall.max_z) = (997, 998, 99_900, 100_100);
    wall.is_partition = true;
    w.scene.walls.push(wall);
    assert_eq!(w.nearby_chest_prompt(), None);
    press(&mut w);
    assert!(!w.chest_opened[0]);
    w.scene.chests[0].z_mm += 1_000;
    assert!(w.nearby_chest_prompt().is_some());
}
