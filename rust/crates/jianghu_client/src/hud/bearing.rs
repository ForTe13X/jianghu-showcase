//! The printed strip and the four moving labels share one centre. World north
//! is -Z. Use the camera already placed this frame, including a director cut.
use super::{
    GUOMAN_COMPASS_HEIGHT_PX as HEIGHT, GUOMAN_COMPASS_TOP_PX as TOP,
    GUOMAN_COMPASS_WIDTH_PX as WIDTH, HudBossWrap, Palette, Presentation, ink, set_text_if_changed,
};
use crate::{
    LaunchConfig, PlayCamera, SimRes,
    guoman_style::{ActiveArtStyle, GuomanArtStyleLibrary},
    options_menu::UserOptionsState,
    showcase::ShowcaseDirector,
    world_map::{WorldMapState, region_horizon_anchor_mm},
};
use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};
use jianghu_core::user_options::ArtStyleOption;
use jianghu_world::WorldRegionId;

#[derive(Component)]
pub(super) struct Strip;

#[derive(Component)]
pub(super) struct Mark(usize);

#[derive(Component)]
pub(super) struct HorizonChevron;

#[derive(Component)]
pub(super) struct HorizonReadout;

#[derive(Component)]
pub(super) struct HorizonReadoutText;

pub(super) fn width(virtual_width: f32) -> f32 {
    // Reserve the full title, seal and gap and the feathered wash.
    (virtual_width - 2. * 470.).clamp(0., WIDTH)
}

fn stroke(u: f32, v: f32) -> [u8; 4] {
    let x = (u - 0.5).abs();
    let ramp = ink::ramp;
    // A single brass lozenge, over a thin rule. Stationary throughout a turn.
    let point = (x / 0.013 + (v - 0.765).abs() / 0.128).min(1.);
    if point < 0.95 {
        return [255, 209, 129, 255];
    }
    let tail = 1. - ramp(0.24, 0.493, x);
    let bristle = (75. * v + 5. * u).sin() * (180. * v - 6. * u).cos();
    if (v - 0.754).abs() < 0.014 {
        return [225, 192, 134, (206. * tail) as u8];
    }
    // Translucent dark-ink scrim band directly behind the sliding cardinal glyphs (`v = 0.06..0.72`)
    // for crisp contrast over sunlit water and whitewashed plaster, with feathered transparent ends.
    let glyph_scrim = ramp(0.02, 0.16, v) * (1. - ramp(0.68, 0.96, v));
    let scrim_x = 1. - ramp(0.32, 0.492, x);
    let a = (tail * glyph_scrim * (198. + 14. * bristle))
        .max(scrim_x * glyph_scrim * 204.)
        .clamp(0., 224.);
    [10, 21, 25, a as u8]
}

pub(super) fn spawn(
    parent: &mut ChildSpawnerCommands,
    palette: &Palette,
    images: &mut Assets<Image>,
) {
    let brush = ink::paint(images, 672, 72, stroke);
    parent
        .spawn((
            Strip,
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: px(TOP),
                height: px(HEIGHT),
                display: Display::None,
                ..default()
            },
            ImageNode::new(brush).with_mode(NodeImageMode::Stretch),
        ))
        .with_children(|strip| {
            for i in 0..4 {
                strip.spawn((
                    Mark(i),
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50),
                        margin: UiRect::left(px(-14)),
                        top: px(1),
                        width: px(28),
                        ..default()
                    },
                    Text::new(""),
                    super::font_px(&palette.title, 15.),
                    TextLayout::justify(Justify::Center),
                    TextColor(Color::NONE),
                    super::ink_shadow(),
                ));
            }
            strip.spawn((
                HorizonChevron,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    margin: UiRect::left(px(-10)),
                    top: px(HEIGHT - 12.),
                    width: px(20),
                    display: Display::None,
                    ..default()
                },
                Text::new("◆"),
                super::font_px(&palette.title, 13.),
                TextLayout::justify(Justify::Center),
                TextColor(Color::srgba(1.0, 0.78, 0.28, 0.98)),
                super::ink_shadow(),
            ));
            strip
                .spawn((
                    HorizonReadout,
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50),
                        margin: UiRect::left(px(-98)),
                        top: px(HEIGHT + 2.),
                        width: px(196),
                        padding: UiRect::axes(px(7), px(2)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(9)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.08, 0.10, 0.84)),
                    BorderColor::all(Color::srgba(0.94, 0.74, 0.34, 0.78)),
                ))
                .with_children(|pill| {
                    pill.spawn((
                        HorizonReadoutText,
                        Text::new(""),
                        super::font_px(&palette.ui, 12.),
                        TextLayout::justify(Justify::Center),
                        TextColor(Color::srgba(1.0, 0.91, 0.66, 0.98)),
                        super::ink_shadow(),
                    ));
                });
        });
}

fn visible(ui: &Presentation, options: bool, boss: bool, directed: bool, show_hud: bool) -> bool {
    ui.street() && !options && !boss && (!directed || show_hud)
}

pub(crate) fn heading(camera: &Transform) -> Option<f32> {
    let f = camera.forward().xz().try_normalize()?;
    Some(f.x.atan2(-f.y) / std::f32::consts::FRAC_PI_2)
}

fn project(cardinal: usize, bearing: f32, width: f32) -> (f32, f32, f32) {
    let delta = (cardinal as f32 - bearing + 2.).rem_euclid(4.) - 2.;
    let alpha = 1. - ink::ramp(1.08, 1.78, delta.abs());
    let centre = 1. - ink::ramp(0., 0.84, delta.abs());
    (0.25 * width * delta, alpha, centre)
}

pub(crate) fn directions(compass: &crate::guoman_style::CompassConfig, english: bool) -> [&str; 4] {
    if english {
        return ["N", "E", "S", "W"];
    }
    let zh = &compass.cardinals_zh;
    [
        zh.get(1).map_or("北", String::as_str),
        zh.get(2).map_or("东", String::as_str),
        zh.get(3).map_or("南", String::as_str),
        zh.first().map_or("西", String::as_str),
    ]
}

/// Computes world-space bearing (in quarter-turns matching `heading`, where `-Z` North = `0.0`,
/// `+X` East = `1.0`, `+Z` South = `2.0`) and Euclidean horizontal distance (`m`) to a landmark.
#[inline]
pub(crate) fn landmark_bearing_and_dist_m(
    from_mm: (i32, i32),
    target_mm: (i32, i32),
) -> (f32, f32) {
    let dx_m = (target_mm.0 - from_mm.0) as f32 * 0.001;
    let dz_m = (target_mm.1 - from_mm.1) as f32 * 0.001;
    let dist_m = dx_m.hypot(dz_m);
    if dist_m <= 1e-3 {
        return (0.0, 0.0);
    }
    let bearing = (dx_m.atan2(-dz_m) / std::f32::consts::FRAC_PI_2).rem_euclid(4.0);
    (bearing, dist_m)
}

/// Projects a pinned horizon landmark's bearing onto the sliding compass strip of width `span`,
/// returning `(chevron_x_px, pill_x_px, clamped_to_rim)`.
#[inline]
pub(crate) fn project_horizon_chevron(
    target_bearing: f32,
    camera_yaw: f32,
    span: f32,
) -> (f32, f32, bool) {
    let delta = (target_bearing - camera_yaw + 2.).rem_euclid(4.) - 2.;
    let raw_x = 0.25 * span * delta;
    let max_chev = (0.42 * span).max(12.0);
    let max_pill = (0.5 * span - 98.0).max(0.0);
    let chev_x = raw_x.clamp(-max_chev, max_chev);
    let pill_x = raw_x.clamp(-max_pill, max_pill);
    let clamped = (raw_x - chev_x).abs() > 0.5;
    (chev_x, pill_x, clamped)
}

/// Formats the live Horizon Landmark compass readout (`◆ 武昌黄鹤楼 · 1.78 km` -> `860 m` -> `抵达`).
pub(crate) fn format_horizon_readout(region: WorldRegionId, dist_m: f32, english: bool) -> String {
    let title = if english {
        region.name_en()
    } else {
        region.name_zh()
    };
    if dist_m <= 105.0 {
        if english {
            format!("◆ Arrived · {title}")
        } else {
            format!("◆ 抵达 · {title}")
        }
    } else if dist_m >= 1_000.0 {
        format!("◆ {title} · {:.2} km", dist_m * 0.001)
    } else {
        format!("◆ {title} · {:.0} m", dist_m.max(1.0))
    }
}

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub(super) struct HorizonCompassParams<'w, 's> {
    sim_res: Option<Res<'w, SimRes>>,
    world_map: Option<Res<'w, WorldMapState>>,
    chev_q: Query<
        'w,
        's,
        (
            &'static mut Node,
            &'static mut Text,
            &'static mut UiTransform,
        ),
        (
            With<HorizonChevron>,
            Without<Strip>,
            Without<Mark>,
            Without<HorizonReadout>,
            Without<HorizonReadoutText>,
        ),
    >,
    pill_q: Query<
        'w,
        's,
        (&'static mut Node, &'static mut UiTransform),
        (
            With<HorizonReadout>,
            Without<Strip>,
            Without<Mark>,
            Without<HorizonChevron>,
            Without<HorizonReadoutText>,
        ),
    >,
    pill_txt_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<HorizonReadoutText>,
            Without<Strip>,
            Without<Mark>,
            Without<HorizonChevron>,
            Without<HorizonReadout>,
        ),
    >,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    active: Res<ActiveArtStyle>,
    library: Res<GuomanArtStyleLibrary>,
    ui: Res<Presentation>,
    options: Res<UserOptionsState>,
    director: Option<Res<ShowcaseDirector>>,
    mut horizon: HorizonCompassParams,
    cfg: Res<LaunchConfig>,
    scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<&Transform, PlayCamera>,
    bosses: Query<&Visibility, With<HudBossWrap>>,
    mut strips: Query<
        &mut Node,
        (
            With<Strip>,
            Without<Mark>,
            Without<HorizonChevron>,
            Without<HorizonReadout>,
            Without<HorizonReadoutText>,
        ),
    >,
    mut labels: Query<
        (
            &Mark,
            &mut Text,
            &mut UiTransform,
            &mut TextColor,
            &mut TextShadow,
        ),
        (
            Without<Strip>,
            Without<HorizonChevron>,
            Without<HorizonReadout>,
            Without<HorizonReadoutText>,
        ),
    >,
) {
    let Ok(mut strip) = strips.single_mut() else {
        return;
    };
    let boss = bosses.iter().any(|v| !matches!(v, Visibility::Hidden));
    let span = width(windows.single().map_or(cfg.width as f32, Window::width) / scale.0);
    let pinned_region = horizon.world_map.as_deref().and_then(|m| m.pinned_landmark);
    let yaw = cameras.single().ok().and_then(heading).filter(|_| {
        (active.style == ArtStyleOption::GuomanHuijuan || pinned_region.is_some())
            && span >= 108.
            && visible(&ui, options.open, boss, director.is_some(), cfg.show_hud)
    });
    let display = if yaw.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if strip.display != display {
        strip.display = display;
    }
    let Some(yaw) = yaw else { return };
    if strip.width != px(span) {
        strip.width = px(span);
        strip.margin = UiRect::left(px(-0.5 * span));
    }
    let words = directions(library.compass(), ui.english);
    let tint = library.guoman().ui_theme.compass_accent_rgba;
    for (label, mut text, mut xy, mut ink, mut shadow) in &mut labels {
        let (x, alpha, focus) = project(label.0, yaw, span);
        set_text_if_changed(&mut text, words[label.0]);
        let channel = |i: usize, light: f32| {
            let base = f32::from(tint[i]) / 255.;
            base + (light - base) * focus
        };
        let colour = Color::srgba(channel(0, 1.), channel(1, 0.89), channel(2, 0.64), alpha);
        let shade = Color::srgba(0., 0., 0., 0.95 * alpha);
        if ink.0 != colour {
            ink.0 = colour;
        }
        if shadow.color != shade {
            shadow.color = shade;
        }
        if xy.translation.x != px(x) {
            xy.translation.x = px(x);
        }
    }

    if let (Some(target_reg), Some(sim)) = (pinned_region, horizon.sim_res.as_deref()) {
        let target_mm = region_horizon_anchor_mm(target_reg);
        let (target_bearing, dist_m) =
            landmark_bearing_and_dist_m((sim.0.player.x_mm, sim.0.player.z_mm), target_mm);
        let (chev_x, pill_x, clamped) = project_horizon_chevron(target_bearing, yaw, span);
        if let Ok((mut cnode, mut ctxt, mut cxy)) = horizon.chev_q.single_mut() {
            if cnode.display != Display::Flex {
                cnode.display = Display::Flex;
            }
            let glyph = if clamped && chev_x < 0.0 {
                "◂◆"
            } else if clamped && chev_x > 0.0 {
                "◆▸"
            } else {
                "◆"
            };
            set_text_if_changed(&mut ctxt, glyph);
            if cxy.translation.x != px(chev_x) {
                cxy.translation.x = px(chev_x);
            }
        }
        if let Ok((mut pnode, mut pxy)) = horizon.pill_q.single_mut() {
            if pnode.display != Display::Flex {
                pnode.display = Display::Flex;
            }
            if pxy.translation.x != px(pill_x) {
                pxy.translation.x = px(pill_x);
            }
        }
        if let Ok(mut ptxt) = horizon.pill_txt_q.single_mut() {
            let line = format_horizon_readout(target_reg, dist_m, ui.english);
            set_text_if_changed(&mut ptxt, &line);
        }
    } else {
        if let Ok((mut cnode, _, _)) = horizon.chev_q.single_mut()
            && cnode.display != Display::None
        {
            cnode.display = Display::None;
        }
        if let Ok((mut pnode, _)) = horizon.pill_q.single_mut()
            && pnode.display != Display::None
        {
            pnode.display = Display::None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_heading_has_a_single_fixed_index_and_transparent_ends() {
        for v in 0..72 {
            let y = (v as f32 + 0.5) / 72.;
            assert_eq!(stroke(0., y)[3], 0);
            assert_eq!(stroke(1., y)[3], 0);
        }
        let is_gold = |i: i32| stroke(i as f32 / 672., 0.765)[0] == 255;
        let tips: Vec<_> = (1..672)
            .filter(|&j| is_gold(j) && !is_gold(j - 1))
            .collect();
        assert_eq!(tips.len(), 1);
        assert!(is_gold(336) && is_gold(672 - tips[0]) && !is_gold(673 - tips[0]));
        assert_eq!(width(944.), 4.);
        // Verify dark-ink scrim behind cardinal glyphs (`v = 0.20..0.60`, center) maintains high readability!
        let center_scrim = stroke(0.5, 0.38);
        assert!(
            center_scrim[3] >= 190 && center_scrim[0] <= 24,
            "bearing compass ink scrim too faint over bright water/plaster: {center_scrim:?}"
        );
    }

    #[test]
    fn hud_bearing_crosses_north_without_a_jump_or_a_second_index() {
        for k in 0..4 {
            let angle = k as f32 * std::f32::consts::FRAC_PI_2;
            let camera = Transform::from_rotation(Quat::from_rotation_y(-angle));
            let yaw = heading(&camera).unwrap();
            assert!(project(k, yaw, WIDTH).0.abs() < 0.001);
            assert_eq!(project((k + 2) % 4, yaw, WIDTH).1, 0.);
        }
        let mut previous: [Option<f32>; 4] = [None; 4];
        for step in -3600..=3600 {
            let angle = (step as f32 * 0.1).to_radians();
            let camera = Transform::from_rotation(
                Quat::from_rotation_y(angle) * Quat::from_rotation_x(-0.82),
            );
            let yaw = heading(&camera).unwrap();
            let mut lit = 0;
            for (idx, prev) in previous.iter_mut().enumerate() {
                let (x, alpha, _) = project(idx, yaw, WIDTH);
                if alpha > 0. {
                    if let Some(last) = *prev {
                        assert!((x - last).abs() < 0.11);
                    }
                    *prev = Some(x);
                    lit += 1;
                } else {
                    *prev = None;
                }
            }
            assert!(lit >= 3);
        }
    }

    #[test]
    fn hud_bearing_follows_the_street_through_hidden_and_review_views() {
        let mut ui = Presentation {
            quiet: true,
            ..default()
        };
        assert!(visible(&ui, false, false, false, false));
        assert!(!visible(&ui, false, false, true, false));
        assert!(visible(&ui, false, false, true, true));
        ui.guide = true;
        assert!(visible(&ui, false, false, true, true));
        assert!(!visible(&ui, true, false, true, true));
        assert!(!visible(&ui, false, true, true, true));
        ui.hidden = true;
        assert!(!visible(&ui, false, false, true, true));
        ui.hidden = false;
        ui.serving = true;
        assert!(!visible(&ui, false, false, true, true));
    }

    #[test]
    fn w6_horizon_landmark_chevron_slides_continuously_and_formats_km_m_arrival() {
        let hongqiao = (-4_400, 15_700);
        let wuchang = region_horizon_anchor_mm(WorldRegionId::WuchangYellowCrane);
        assert_eq!(wuchang, (-400_000, 1_750_000));

        let (bearing, dist_m) = landmark_bearing_and_dist_m(hongqiao, wuchang);
        // Wuchang lies SSW of Qinghe Hongqiao (~1.78 km, bearing slightly > 2.0 south)
        assert!(
            (dist_m - 1_778.8).abs() < 2.0,
            "expected ~1778.8 m to Wuchang, got {dist_m:.2}"
        );
        assert!(
            (2.0..2.3).contains(&bearing),
            "expected SSW bearing in (2.0..2.3), got {bearing:.3}"
        );
        assert_eq!(
            format_horizon_readout(WorldRegionId::WuchangYellowCrane, dist_m, false),
            "◆ 武昌黄鹤楼 · 1.78 km"
        );
        assert_eq!(
            format_horizon_readout(WorldRegionId::WuchangYellowCrane, 860.0, false),
            "◆ 武昌黄鹤楼 · 860 m"
        );
        assert_eq!(
            format_horizon_readout(WorldRegionId::WuchangYellowCrane, 42.0, false),
            "◆ 抵达 · 武昌黄鹤楼"
        );
        assert_eq!(
            format_horizon_readout(WorldRegionId::WuchangYellowCrane, 42.0, true),
            "◆ Arrived · Yellow Crane Tower"
        );

        // Facing dead-on target centers chevron at x = 0 and never overflows compass span
        let (cx0, px0, clamped0) = project_horizon_chevron(bearing, bearing, WIDTH);
        assert!(cx0.abs() < 1e-4 && px0.abs() < 1e-4 && !clamped0);

        // Sweeping camera smoothly around the horizon produces bounded, jump-free motion
        let mut prev_x: Option<f32> = None;
        for deg in -90..=90 {
            let cam_yaw = bearing + (deg as f32).to_radians() / std::f32::consts::FRAC_PI_2;
            let (cx, px_off, _) = project_horizon_chevron(bearing, cam_yaw, WIDTH);
            assert!(cx.abs() <= 0.42 * WIDTH + 1e-3);
            assert!(px_off.abs() + 98.0 <= 0.5 * WIDTH + 1e-3);
            if let Some(last) = prev_x {
                assert!(
                    (cx - last).abs() <= 3.5,
                    "chevron jumped across 1 deg step: {last} -> {cx}"
                );
            }
            prev_x = Some(cx);
        }
    }

    #[test]
    fn w6_bearing_update_system_initializes_without_b0001_query_conflict() {
        let mut world = World::new();
        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule
            .initialize(&mut world)
            .expect("hud::bearing::update must have strictly disjoint ECS queries");
    }
}
