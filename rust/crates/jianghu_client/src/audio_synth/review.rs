//! A cut without the score or the environmental bed. The first hoof strike
//! checks silence, stereo orientation and the attack against a known tick.
//! Set JIANGHU_FOLEY_WAV to a **new** absolute WAV path for the full reel.
use super::*;
use crate::loco_sota::FootSide;

#[test]
fn first_hoof_lands_at_the_recorded_tick() {
    let mut rec = ShowcaseAudioRecorder::new();
    rec.record(0, []);
    rec.record(
        9,
        [SimAudioEvent {
            tick: 9,
            kind: SimAudioKind::HorseGallop,
            pan: -0.67,
            gain: 0.36,
        }],
    );
    let render = |rec: &ShowcaseAudioRecorder, ticks: usize| {
        let n = ticks * SAMPLES_PER_SIM_TICK;
        rec.cues.finish_mix(vec![0.0; n], vec![0.0; n])
    };
    let wav = render(&rec, 32);
    let (silence, rest) = wav[44..].split_at(9 * SAMPLES_PER_SIM_TICK * 4);
    assert!(silence.iter().all(|b| *b == 0));
    let energy = |ear: usize| {
        rest[..SAMPLES_PER_SIM_TICK * 4]
            .chunks_exact(4)
            .map(|x| {
                let a = f64::from(i16::from_le_bytes([x[ear], x[ear + 1]]));
                a * a
            })
            .sum::<f64>()
    };
    assert!(energy(0) > 2.0 * energy(2) && energy(2) > 1_000.0);
    let Some(destination) = std::env::var_os("JIANGHU_FOLEY_WAV") else {
        return;
    };
    let path = Path::new(&destination);
    assert!(path.is_absolute() && path.extension().is_some_and(|v| v == "wav"));
    stage(&mut rec);
    File::create_new(path)
        .unwrap()
        .write_all(&render(&rec, 1200))
        .unwrap();
}

#[test]
fn a_single_blow_does_not_replay_the_cut_and_bass_when_the_target_falls() {
    use BattleFoleyClipKind::*;
    use jianghu_sim::{CombatBeatKind, WeaponFamily};
    let route = |kind, hitstop_ticks| {
        BattleFoleyClipKind::for_battle_cue(BattleCueEvent {
            seq: 1,
            tick: 80,
            kind,
            weapon: WeaponFamily::Jian,
            beat: CombatBeatKind::Heavy,
            evade_dir: EvadeDirection::Backward,
            actor_id: 8,
            target_id: 3,
            x_mm: 1000,
            y_mm: 0,
            z_mm: 0,
            yaw_u16: 0,
            intensity_bps: 8000,
            hitstop_ticks,
        })
    };
    assert_eq!(
        route(BattleCueKind::BladeHitImpact, 0),
        (Some(HitImpactCut), None)
    );
    assert_eq!(
        route(BattleCueKind::BladeHitImpact, 3),
        (Some(HitImpactCut), Some(HitstopVacuumPunch))
    );
    assert_eq!(route(BattleCueKind::HitStagger, 3), (Some(Stagger), None));
    assert_eq!(route(BattleCueKind::CollapseFall, 3), (Some(Fall), None));
}

#[test]
fn consecutive_live_batches_reach_the_mixer_once_and_leave_room_for_danger() {
    use jianghu_core::ContentRegistry;
    let mut world = World::new();
    world.insert_resource(crate::SimRes(SimWorld::new(
        42,
        128,
        16,
        &ContentRegistry::default(),
    )));
    world.init_resource::<crate::world_render::TimeOfDay>();
    world.init_resource::<LiveAudioCursor>();
    let mut schedule = Schedule::default();
    schedule.add_systems(crate::live_audio());
    let event = |tick, kind, gain| SimAudioEvent {
        tick,
        kind,
        pan: 0.,
        gain,
    };
    let push = |w: &mut World, tick, count| {
        let mut sim = w.resource_mut::<crate::SimRes>();
        sim.0.tick = tick;
        let cue = event(tick, SimAudioKind::PropBreak(PropMaterial::Ceramic), 0.04);
        sim.0.audio_queue.extend(std::iter::repeat_n(cue, count));
    };
    // The driver still retires events when the audio plugin is disabled.
    push(&mut world, 10, 2);
    schedule.run(&mut world);
    assert!(world.resource::<crate::SimRes>().0.audio_queue.is_empty());
    let mut sources = Assets::<AudioSource>::default();
    world.insert_resource(LiveAudioBank::ready_for_test(&mut sources));
    world.insert_resource(sources);
    for tick in [11, 12] {
        push(&mut world, tick, 2);
        schedule.run(&mut world);
        assert!(world.resource::<crate::SimRes>().0.audio_queue.is_empty());
        assert_eq!(
            world.resource::<LiveAudioCursor>().total_dispatched(),
            (tick - 10) * 2
        );
    }
    let spawned: Vec<_> = world
        .query::<&PlaybackSettings>()
        .iter(&world)
        .filter(|s| s.spatial)
        .map(|s| s.volume.to_linear())
        .collect();
    assert_eq!(spawned.len(), 4);
    assert!(
        spawned
            .iter()
            .all(|v| (v * 2.0f32.sqrt() - 0.04).abs() < 1e-6)
    );
    push(&mut world, 13, 10);
    world
        .resource_mut::<crate::SimRes>()
        .0
        .audio_queue
        .push(event(13, SimAudioKind::PerilousWarningGong, 0.87));
    schedule.run(&mut world);
    assert_eq!(world.resource::<LiveAudioCursor>().total_dispatched(), 12);
    assert!(
        world
            .resource::<LiveAudioBank>()
            .bgm_ducking
            .perilous_active
    );
    let gong = world.resource::<LiveAudioBank>().clips
        [&SfxCut::primary(SimAudioKind::PerilousWarningGong).key()]
        .id();
    schedule.run(&mut world);
    assert_eq!(world.resource::<LiveAudioCursor>().total_dispatched(), 12);
    assert_eq!(
        world
            .query::<&AudioPlayer>()
            .iter(&world)
            .filter(|v| v.0.id() == gong)
            .count(),
        1
    );
}

pub(super) fn stage(rec: &mut ShowcaseAudioRecorder) {
    use BattleFoleyClipKind::*;
    use FootSurface::*;
    use SimAudioKind::*;
    use StepEventKind::*;

    // Cross the causeway, dismount, and meet the second fighter at the ford.
    for (tick, kind, pan, gain) in [
        (24, HorseHind, -0.49, 0.44),
        (30, HorseHind, -0.44, 0.48),
        (37, HorseGallop, -0.30, 0.48),
        (42, HorseGallop, -0.21, 0.52),
        (57, HorseHind, -0.05, 0.45),
        (64, HorseHind, 0.01, 0.49),
        (70, HorseGallop, 0.18, 0.47),
        (71, HorseNeigh, 0.38, 0.37),
        (75, HorseGallop, 0.26, 0.50),
        (93, HorseHind, 0.39, 0.34),
        (100, HorseHind, 0.42, 0.38),
        (107, HorseGallop, 0.49, 0.28),
        (112, HorseGallop, 0.55, 0.30),
        (161, Dash, -0.23, 0.46),
        (275, ForgeChime, 0.31, 0.55),
        (398, Dash, 0.48, 0.52),
        (477, PropBreak(PropMaterial::Bamboo), 0.22, 0.44),
        (631, Deflect, -0.42, 0.52),
        (702, SubstanceSplash, -0.45, 0.46),
        (748, KnifeFan, 0.33, 0.35),
        (837, WindowSmash, 0.28, 0.31),
        (881, OilIgnite, 0.21, 0.48),
        (924, PropBreak(PropMaterial::Ceramic), 0.31, 0.41),
        (1037, PorcelainSlide, -0.29, 0.67),
        (1094, CoinClink, 0.11, 0.47),
    ] {
        rec.record(
            tick,
            [SimAudioEvent {
                tick,
                kind,
                pan,
                gain,
            }],
        );
    }
    // Through the market and back to the river.
    use jianghu_core::sku_fx::SkuSfxClass::*;
    rec.cues.sku_events.extend([
        (975, LoomShuttleClack, -0.47, 0.30),
        (997, HotSizzleSlurp, 0.34, 0.44),
        (1063, CeramicClinkPour, 0.15, 0.28),
    ]);
    rec.record_wildlife_cues(
        1111,
        [M78WildlifeCue {
            kind: M78AmbientCueKind::CraneCall,
            pan: -0.16,
            gain: 0.49,
        }],
    );
    for (i, (tick, surface, kind, pan)) in [
        (133, Timber, HeelStrike, -0.36),
        (154, Timber, HeelStrike, -0.22),
        (177, Stone, HeelStrike, -0.09),
        (198, Stone, HeelStrike, 0.06),
        (211, Stone, ToeOff, 0.12),
        (221, Water, HeelStrike, 0.16),
        (239, Water, ToeOff, 0.23),
        (257, Grass, HeelStrike, 0.29),
        (327, Dirt, PivotScuff, 0.35),
        (390, Stone, PivotScuff, 0.34),
        (427, Timber, HeelStrike, -0.32),
        (510, Timber, PivotScuff, -0.42),
        (535, Timber, HeelStrike, -0.32),
        (607, Stone, HeelStrike, -0.05),
        (681, Water, HeelStrike, -0.27),
        (729, Water, ToeOff, 0.24),
        (771, Dirt, HeelStrike, -0.19),
        (817, Stone, HeelStrike, 0.16),
    ]
    .into_iter()
    .enumerate()
    {
        let step = LocomotionStepEvent {
            tick,
            kind,
            surface,
            foot: if i % 2 == 0 {
                FootSide::Left
            } else {
                FootSide::Right
            },
            world_pos: Vec3::ZERO,
            impact_speed_mps: 4.6,
            on_stairs: false,
        };
        rec.record_locomotion_step(tick, step, pan, 0.82, surface == Stone, surface == Timber);
    }

    // The two edges catch and slide apart. The moving bind has a new
    // source number per fixed step, as in the contact router.
    use jianghu_sim::sim::SimAcousticEventKind::{BladeBindRing, BladeSlideScrape, WallClank};
    for (tick, kind, pan) in [
        (364, BladeBindRing, -1_400),
        (365, BladeBindRing, -1_000),
        (366, BladeBindRing, -750),
        (370, BladeSlideScrape, -400),
        (375, WallClank, 2_600),
        (554, BladeSlideScrape, 600),
        (775, BladeBindRing, 700),
        (782, BladeSlideScrape, 1_600),
    ] {
        let mut contact = contact::bind(tick);
        contact.kind = kind;
        contact.source_id = tick as u16;
        contact.pos_mm[0] = pan / 5;
        contact.pan_bps = pan as i16;
        contact.wall_hits = 0;
        contact.direct_lpf_hz = 15_000;
        contact.listener_indoors = tick < 400;
        rec.record_contact(contact);
    }
    // Pass, bind, retreat, close. Only committed contacts carry hitstop.
    for (tick, clip, pan, level) in [
        (298, JianWhoosh, 0.25, 1.0),
        (329, EvadeWindCloth, 0.43, 0.98),
        (355, JianWhoosh, -0.29, 1.05),
        (364, ParrySteelClang, -0.14, 1.1),
        (365, HitstopVacuumPunch, -0.14, 0.82),
        (413, TiegonRush, 0.34, 1.04),
        (426, UnarmedPalm, -0.31, 1.02),
        (453, DadaoCleave, -0.28, 1.12),
        (469, HitImpactCut, 0.17, 1.18),
        (469, HitstopVacuumPunch, 0.17, 1.14),
        (469, Stagger, 0.17, 0.75),
        (493, EvadeWindCloth, 0.46, 0.94),
        (544, QiangThrust, 0.23, 1.12),
        (554, ParrySteelClang, 0.06, 0.98),
        (579, TieshanSnap, -0.28, 1.13),
        (602, ShuangbiZip, -0.22, 1.14),
        (617, JianWhoosh, 0.11, 1.18),
        (651, EvadeWindCloth, -0.23, 1.08),
        (688, TiegonRush, 0.27, 1.02),
        (747, TieshanSnap, 0.32, 1.1),
        (767, ShuangbiZip, 0.24, 1.04),
        (775, ParrySteelClang, 0.07, 0.93),
        (799, DadaoCleave, -0.18, 1.16),
        (818, JianWhoosh, -0.28, 1.24),
        (826, HitImpactCut, 0.13, 1.19),
        (826, HitstopVacuumPunch, 0.13, 1.21),
        (831, Fall, 0.19, 0.97),
        (869, ParrySteelClang, -0.11, 1.1),
    ] {
        let dir = if pan < 0.0 {
            EvadeDirection::Left
        } else {
            EvadeDirection::Right
        };
        rec.record_battle_foley(
            tick,
            tick,
            clip,
            pan,
            0.84,
            level,
            dir,
            (400..540).contains(&tick),
        );
    }
}
