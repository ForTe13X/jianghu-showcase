//! The ordinary spawn and keyboard path through Long Street. No scene
//! director, repositioning, injected sale phase or chosen stock count.
use super::*;
use KeyCode::{KeyA, KeyD, KeyS, KeyV, KeyW};
use jianghu_sim::sim::confection::{GIVE_TICK, PASTRY, QUOTE_TICKS, Sale};
use jianghu_world::qinghe::{
    self as shop,
    layout::{Furnishing, PITCHES},
};

fn start() -> Client {
    let mut live = Client::new();
    // Match the causeway rig. Only the initial view is made cardinal.
    let offset = crate::CAMERA_OFFSET;
    let mut camera = live.world.resource_mut::<CameraRig>();
    camera.orbit_rad = -offset.x.atan2(offset.z);
    camera.target_orbit_rad = camera.orbit_rad;
    live
}

fn position(live: &Client) -> (i32, i32) {
    let p = &live.sim().player;
    (p.x_mm, p.z_mm)
}

// Held movement and a held V are a single rising edge. Retain the
// corresponding release, even on a frame that consumes no commands.
fn sample(live: &mut Client, ns: u64, keys: &[KeyCode]) {
    let mut input = live.world.resource_mut::<ButtonInput<KeyCode>>();
    input.clear();
    let lifted: Vec<_> = input
        .get_pressed()
        .copied()
        .filter(|k| !keys.contains(k))
        .collect();
    for key in lifted {
        input.release(key);
    }
    for &key in keys {
        input.press(key);
    }
    live.advance(ns);
}

fn walk(live: &mut Client, keys: &[KeyCode]) {
    let a = position(live);
    let tick = live.sim().tick;
    sample(live, TICK, keys);
    let b = position(live);
    assert_eq!(live.sim().tick, tick + 1);
    assert_eq!(live.sim().player.elevation_mm, 0);
    assert!(
        live.sim().scene.market_clear(a, b, 400, 0),
        "tick {tick}: {a:?} -> {b:?}"
    );
    let delta = (a.0.abs_diff(b.0), a.1.abs_diff(b.1));
    assert!(
        delta.0.pow(2) + delta.1.pow(2) <= 116 * 116,
        "tick {tick}: {a:?} -> {b:?}"
    );
}

fn until(live: &mut Client, key: KeyCode, n: usize, reached: impl Fn((i32, i32)) -> bool) {
    for _ in 0..n {
        if reached(position(live)) {
            return;
        }
        walk(live, &[key]);
    }
    assert!(
        reached(position(live)),
        "{key:?} stopped at {:?}",
        position(live)
    );
}

fn street() -> Client {
    let mut live = start();
    until(&mut live, KeyS, 36, |(_, z)| z >= shop::STREET_Z);
    live
}

fn seller() -> Client {
    let mut live = street();
    until(&mut live, KeyD, 320, |(x, _)| x >= shop::X - 850);
    until(&mut live, KeyW, 48, |(_, z)| z <= 6_425);
    walk(&mut live, &[]);
    assert!(live.sim().in_shop_front());
    live
}

// The film controller travels down the middle. Deliberately aim at the
// former blockers on the canal apron and keep pushing after arriving.
#[test]
fn qinghe_keyboard_stops_at_the_rack_and_dais_then_rejoins_the_street() {
    for piece in [Furnishing::KilnRack, Furnishing::Judges] {
        let stand = PITCHES
            .iter()
            .find(|p| p.piece == piece)
            .unwrap()
            .footprint();
        let mut live = street();
        let approach = stand.centre.1 - stand.half.1 - 400;
        until(&mut live, KeyD, 240, |(x, _)| x >= stand.centre.0 - 850);
        // Pause briefly on Long Street if a live W20-4 morning pedestrian is crossing
        // directly in front of KilnRack's west corner, then push flush against the stand!
        if piece == Furnishing::KilnRack {
            for _ in 0..16 {
                walk(&mut live, &[]);
            }
        }
        for _ in 0..56 {
            walk(&mut live, &[KeyS]);
            let (x, z) = position(&live);
            assert!(
                (x - stand.centre.0).abs() < stand.half.0,
                "{piece:?} missed at {x},{z}"
            );
            assert!(z <= approach, "{piece:?} at {x},{z}");
        }
        assert_eq!(position(&live).1, approach, "{piece:?} blocked too early");
        until(&mut live, KeyW, 54, |(_, z)| z <= shop::STREET_Z);
        // Walk east along Long Street toward the pastry shop, steering back onto
        // `STREET_Z` with `KeyS` if a passing pedestrian deflects us toward the north stalls.
        for _ in 0..240 {
            let (x, z) = position(&live);
            if x >= shop::X - 600 {
                break;
            }
            if z < shop::STREET_Z - 350 {
                walk(&mut live, &[KeyD, KeyS]);
            } else {
                walk(&mut live, &[KeyD]);
            }
        }
        assert!(
            position(&live).0 >= shop::X - 600,
            "KeyD stopped at {:?}",
            position(&live)
        );
        until(&mut live, KeyW, 48, |(_, z)| z <= 6_425);
        if position(&live).0 > shop::X + 350 {
            until(&mut live, KeyA, 40, |(x, _)| x <= shop::X + 250);
        }
        walk(&mut live, &[]);
        walk(&mut live, &[KeyV]);
        assert_eq!(live.sim().counter.phase, Sale::Quote);
        walk(&mut live, &[KeyS]);
        assert_eq!(live.sim().counter.phase, Sale::Ready);
        assert_eq!(live.sim().hero_build.pantry.lotus_receipts, 0);
    }
}

#[test]
fn qinghe_held_walk_both_ways_matches_three_steps_and_zero_step_frames() {
    let mut steady = street();
    let mut delayed = street();
    let turn = |live: &mut Client, key: KeyCode| {
        sample(live, 0, &[key]);
        sample(live, 50_000_000, &[key]);
    };
    let start = position(&steady);
    for (key, goal) in [(KeyD, shop::X + 360), (KeyA, start.0)] {
        for _ in 0..94 {
            for _ in 0..3 {
                walk(&mut steady, &[key]);
            }
            turn(&mut delayed, key);
            assert_eq!(position(&steady), position(&delayed));
            let x = position(&steady).0;
            if (key == KeyD && x >= goal) || (key == KeyA && x <= goal) {
                break;
            }
        }
        assert!(
            position(&steady).0.abs_diff(goal) < 345,
            "{key:?} stopped at {:?}",
            position(&steady)
        );
        steady.same_as(&delayed);
    }
}

#[test]
fn qinghe_held_offer_expires_unpaid_but_a_new_edge_can_buy_on_the_last_tick() {
    // Use two ordinary clients with the same seed. Neighbours also buy food
    // while the price is up, so isolate this one order by its marginal cost.
    let mut buy = seller();
    let mut wait = seller();
    let purse = buy.sim().hero_build.copper_wen;
    for live in [&mut buy, &mut wait] {
        for _ in 0..QUOTE_TICKS {
            walk(live, &[KeyV]);
        }
        let c = live.sim().counter;
        assert_eq!((c.phase, c.elapsed), (Sale::Quote, QUOTE_TICKS - 1));
        let report = live.sim().counter_report().unwrap();
        assert!(report.can_confirm && report.remaining > 0);
        assert_eq!(
            (report.price_wen, report.purse_wen, report.receipts),
            (38, purse, 0)
        );
    }
    buy.same_as(&wait);
    // Only buy releases V. Re-press it between ticks, then hold it through
    // the handoff. The other client continues holding the original press.
    sample(&mut buy, 0, &[]);
    sample(&mut buy, 0, &[KeyV]);
    buy.same_as(&wait);
    for live in [&mut buy, &mut wait] {
        sample(live, 50_000_000, &[KeyV]);
        assert_eq!(live.sim().hero_build.copper_wen, purse);
    }
    assert_eq!(buy.sim().counter.phase, Sale::Align);
    assert_eq!(wait.sim().counter.phase, Sale::Ready);
    for _ in 0..=90 + GIVE_TICK {
        if buy.sim().counter.phase == Sale::Handover && buy.sim().counter.elapsed == GIVE_TICK - 1 {
            break;
        }
        walk(&mut buy, &[KeyV]);
        walk(&mut wait, &[KeyV]);
    }
    assert_eq!(buy.sim().counter.elapsed, GIVE_TICK - 1);
    assert_eq!(buy.sim().counter.phase, Sale::Handover);
    let accounts = |live: &Client| {
        let s = live.sim();
        (
            s.hero_build.copper_wen,
            s.gastronomy.dish_stock[usize::from(PASTRY)],
            s.gastronomy.guild_kitchen_copper,
            s.life_sim.yamen_tax_treasury_wen,
            s.gastronomy.dishes_served_total,
            s.hero_build.pantry.lotus_receipts,
        )
    };
    assert_eq!(accounts(&buy), accounts(&wait));
    for live in [&mut buy, &mut wait] {
        sample(live, 50_000_000, &[KeyV]);
    }
    let (coins, stock, guild, tax, meals, stamps) = accounts(&wait);
    assert_eq!((coins, stamps), (purse, 0));
    assert_eq!(
        accounts(&buy),
        (coins - 38, stock - 1, guild + 37, tax + 1, meals + 1, 1)
    );
    assert_eq!(buy.sim().counter.phase, Sale::Thanks);
    assert!(!buy.sim().pastry_plated());
    assert!(wait.sim().pastry_plated());
    walk(&mut buy, &[KeyS]);
    assert_eq!(buy.sim().counter.phase, Sale::Ready);
    assert_eq!(buy.sim().hero_build.pantry.lotus_receipts, 1);
    walk(&mut buy, &[]);
    walk(&mut buy, &[KeyV]);
    let again = buy.sim().counter_report().unwrap();
    assert_eq!(again.phase, Sale::Quote);
    assert_eq!(again.spoken_zh, Some("还照上回的？"));
    assert_eq!(again.purse_wen, purse - 38);
}
