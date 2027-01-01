//! The opening view has a place, a bearing and vitals. The centre
//! line is reserved for a single nearby action. Important feedback
//! survives a drawer, incidental chatter does not cover a transaction.
use super::{
    AMBER, ActiveUiLocale, CREAM, Feedback, HudDebugState, HudViewModeBtn, LOTUS, MIST, Palette,
    Panel, Presentation, SimRes, font_px, region, set_text_if_changed,
};
use crate::{actors::ActorMaterials, world_render::CameraMode};
use bevy::prelude::*;
use jianghu_core::UiLocale;
use jianghu_sim::{SimWorld, festivals::WestPier, sim::StreetCue};
use jianghu_world::{WorldRegionId, linan};

#[derive(Component, Copy, Clone)]
pub(super) enum Field {
    Place,
    Region,
    Almanac,
    Danger,
    Travel,
    Details,
    View,
    Guide,
    Controls,
    Slots,
    Lock,
    Aside,
    Notice,
    Key,
    Action,
}
#[derive(Component, Copy, Clone)]
pub(super) enum Area {
    Call,
    Aside,
    Notes,
}
#[derive(Component)]
pub(super) struct Diagnostic;

pub(super) fn spawn(root: &mut ChildSpawnerCommands, paint: &Palette) {
    root.spawn(Node {
        position_type: PositionType::Absolute,
        top: px(21),
        left: px(30),
        column_gap: px(12),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|heading| {
        paint.wash(heading, false, 525., 115.);
        paint.seal(heading, "宋", 43., ());
        heading
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(1),
                max_width: px(370),
                ..default()
            })
            .with_children(|stamp| {
                stamp
                    .spawn(Node {
                        align_items: AlignItems::Baseline,
                        column_gap: px(13),
                        ..default()
                    })
                    .with_children(|titles| {
                        titles.spawn((Field::Place, paint.serif("", 23., CREAM)));
                        titles.spawn((Field::Region, paint.serif("", 14., AMBER)));
                    });
                stamp.spawn((Field::Almanac, paint.label(13., MIST)));
            });
    });

    root.spawn((
        Area::Notes,
        Node {
            position_type: PositionType::Absolute,
            top: px(91),
            left: px(30),
            width: px(360),
            padding: UiRect::vertical(px(6)),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            ..default()
        },
    ))
    .with_children(|notes| {
        // Let the ink backing grow with a warning or an extra line.
        notes.spawn((
            ImageNode::new(paint.ink.wash.clone()).with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(-39),
                top: percent(-25),
                width: px(526),
                height: percent(150),
                ..default()
            },
        ));
        notes.spawn((Field::Danger, paint.label(15., LOTUS)));
        notes.spawn((Field::Travel, paint.label(14., AMBER)));
        notes.spawn((Field::Details, Panel::Journal, paint.label(14., MIST)));
        notes.spawn((Field::Controls, Panel::Journal, paint.label(13., CREAM)));
        notes.spawn((Field::Slots, Panel::Journal, paint.label(13., CREAM)));
    });

    // A single letter on the bronze rim marks the corner. Moving
    // toward it expands the map into exactly the same footprint as
    // at arrival, including the camera and settings hit targets.
    root.spawn((
        Panel::Pocket,
        Node {
            position_type: PositionType::Absolute,
            top: px(22),
            right: px(31),
            width: px(38),
            height: px(38),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgba(0.052, 0.093, 0.102, 0.53)),
        ImageNode::new(paint.ink.rim.clone()),
    ))
    .with_children(|h| {
        h.spawn(paint.serif("H", 17., CREAM));
    });

    root.spawn((
        HudViewModeBtn,
        Panel::ViewButton,
        Node {
            position_type: PositionType::Absolute,
            right: px(23),
            top: px(156),
            width: px(138),
            height: px(26),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    ))
    .with_children(|control| {
        paint.wash(control, true, 200., 43.);
        control.spawn((Field::View, paint.label(13., CREAM)));
    });

    root.spawn((
        Panel::Shortcuts,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(30),
            right: px(32),
            align_items: AlignItems::Center,
            ..default()
        },
    ))
    .with_children(|corner| {
        paint.wash(corner, true, 346., 68.);
        corner.spawn((Field::Guide, paint.label(14., CREAM)));
    });

    // The message stack and the action key share the same baseline.
    // Its width is independent of the length of translated words.
    root.spawn((
        Panel::Centre,
        Node {
            position_type: PositionType::Absolute,
            left: percent(50.),
            bottom: px(29),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..default()
        },
    ))
    .with_children(|centre| {
        centre.spawn((Field::Lock, paint.label(14., AMBER)));
        centre
            .spawn((
                Area::Aside,
                Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(12), px(8)),
                    row_gap: px(3),
                    ..default()
                },
            ))
            .with_children(|aside| {
                stroke(aside, paint);
                aside.spawn((
                    Field::Notice,
                    paint.label(15., AMBER),
                    TextLayout::justify(Justify::Center),
                ));
                aside.spawn((
                    Field::Aside,
                    paint.label(14., CREAM),
                    TextLayout::justify(Justify::Center),
                ));
            });
        centre
            .spawn((
                Area::Call,
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(12),
                    min_width: px(294),
                    max_width: percent(100),
                    padding: UiRect::axes(px(18), px(10)),
                    ..default()
                },
            ))
            .with_children(|call| {
                stroke(call, paint);
                call.spawn((
                    Field::Key,
                    Text::new("V"),
                    font_px(&paint.ui, 15.),
                    TextColor(Color::srgb(0.075, 0.127, 0.128)),
                    BackgroundColor(AMBER),
                    Node {
                        border_radius: BorderRadius::all(px(3)),
                        padding: UiRect::axes(px(8), px(1)),
                        flex_shrink: 0.,
                        ..default()
                    },
                ));
                call.spawn((Field::Action, paint.serif("", 18.5, CREAM)));
            });
    });

    root.spawn((
        Diagnostic,
        paint.label(13., MIST),
        Visibility::Hidden,
        GlobalZIndex(70),
        Node {
            position_type: PositionType::Absolute,
            top: percent(34),
            left: px(18),
            padding: UiRect::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.86)),
    ));
}

fn stroke(p: &mut ChildSpawnerCommands, paint: &Palette) {
    p.spawn((
        ImageNode::new(paint.ink.stroke.clone()).with_mode(NodeImageMode::Stretch),
        Node {
            position_type: PositionType::Absolute,
            top: percent(-25),
            left: percent(-10),
            width: percent(120),
            height: percent(150),
            ..default()
        },
    ));
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Cue {
    key: &'static str,
    line: String,
    warn: bool,
}

fn cue(hint: Option<StreetCue>, ui: Presentation) -> Cue {
    use StreetCue::*;
    let input = ui.key();
    let english = ui.english;
    let Some(hint) = hint else {
        return Cue::default();
    };
    let mut out = Cue {
        key: input,
        ..default()
    };
    out.line = match hint {
        Press(line) => line,
        Light(line) => {
            if english {
                format!("{line}   /   fire")
            } else {
                format!("{line}   /   火雷")
            }
        }
        Refused(line) => {
            out.warn = true;
            out.key = "";
            line
        }
        Notice(line) => {
            out.key = "";
            line
        }
        Counter { again } => match (english, again) {
            (true, true) => "Master Zhang   ·   Another pastry?",
            (true, false) => "Master Zhang   ·   Ask about lotus pastry",
            (false, true) => "张掌柜  ·  又来买酥？",
            (false, false) => "张掌柜  ·  问荷花酥",
        }
        .into(),
        Crossing(state) => {
            use WestPier::*;
            let (key, zh, en) = match state {
                Ashore => (input, "西湖画舫  ·  登船", "Board at the west pier"),
                Approach => (input, "取消登船  ·  返回苏堤", "Turn back to Su Causeway"),
                Sailing {
                    return_requested: true,
                    ..
                } => (
                    "",
                    "已约返渡  ·  靠岸后下船",
                    "Return requested   ·   Leaving at the pier",
                ),
                Sailing {
                    elapsed: linan::PASSAGE_TICKS,
                    ..
                } => (input, "苏堤西码头  ·  下船", "Leave at the west pier"),
                Sailing { .. } => (
                    input,
                    "预约返渡  ·  游罢下船",
                    "Request a return to the pier",
                ),
                Leave { .. } => ("", "正沿栈桥返回苏堤", "Returning to Su Causeway"),
            };
            out.key = key;
            if english { en } else { zh }.into()
        }
    };
    out
}

// The calendar is cached by the actual printed values. Temperature
// and the season can change without crossing into another district.
#[derive(Clone, Copy, PartialEq)]
struct Almanac {
    place: &'static str,
    region: &'static str,
    english: &'static str,
    day: u16,
    tier: Option<u16>,
    floor: Option<u8>,
    hour: &'static str,
    clock: (u8, u8),
    season: &'static str,
    weather: &'static str,
    celsius: i16,
    locale: UiLocale,
    compact: bool,
}

impl Almanac {
    fn read(w: &SimWorld, locale: UiLocale, compact: bool) -> Self {
        let p = &w.player;
        let en = locale == UiLocale::En;
        let region = w.active_region;
        let district = w.scene.district_at(p.x_mm, p.z_mm);
        let tier = district
            .id
            .starts_with("district.raid.")
            .then_some(w.raid_tier);
        let lake = region == WorldRegionId::LinanWestLake && !w.active_tomb.active_inside;
        let (place, english) = if lake && matches!(w.festivals.west_pier, WestPier::Sailing { .. })
        {
            ("苏堤画舫", "West Lake   ·   Pleasure boat")
        } else if lake && let Some(s) = linan::support(p.x_mm, p.z_mm) {
            use linan::Surface::*;
            (
                s.surface.label(),
                match s.surface {
                    Bank => "West Lake",
                    Causeway => "Su Causeway",
                    Crossing => "Crossing the Rainbow",
                    Forecourt => "Leifeng Terrace",
                    Pier => "West Pier",
                    Terrace => "Longjing Tea House",
                },
            )
        } else if tier.is_some() {
            (district.name_zh, region.name_en())
        } else {
            (p.room_name_zh, region.name_en())
        };
        Self {
            place,
            english,
            locale,
            compact,
            day: w.day_count,
            tier,
            region: region.name_zh(),
            floor: p.active_building.map(|_| p.floor_level.saturating_add(1)),
            hour: w.solar_shichen_zh(),
            clock: jianghu_sim::society::SongSocietyState::clock_from_solar(w.solar_hour_bps),
            celsius: w.weather.ambient_temp_c_tenths / 10,
            season: if en {
                w.weather.season.name_en()
            } else {
                w.weather.season.name_zh()
            },
            weather: if en {
                w.weather.regime.name_en()
            } else {
                w.weather.regime.name_zh()
            },
        }
    }
    fn text(self) -> (String, String, &'static str) {
        use std::fmt::Write;
        let en = self.locale == UiLocale::En;
        let mut title = if en {
            self.english
        } else if self.place.is_empty() {
            self.region
        } else {
            self.place
        }
        .to_owned();
        if let Some(n) = self.tier {
            if en {
                let _ = write!(title, "   ·   Tier {n}");
            } else {
                let _ = write!(title, "  ·  第{n}重");
            }
        } else if let Some(n) = self.floor {
            if en {
                let _ = write!(title, "   ·   Floor {n}");
            } else {
                let _ = write!(title, "  ·  {n}层");
            }
        }
        let hour = self.hour;
        let (h, m) = self.clock;
        let sub = if en {
            let time = match hour {
                "卯时" => "Dawn",
                "辰时" => "Morning",
                "巳时" => "Late morning",
                "午时" => "Noon",
                "未时" => "Early afternoon",
                "申时" => "Afternoon",
                "酉时" => "Dusk",
                "戌时" => "Evening",
                "亥时" => "Night",
                "子时" => "Midnight",
                "丑时" => "Late night",
                "寅时" => "Before dawn",
                _ => hour,
            };
            format!(
                "Day {}  {time}  {h:02}:{m:02}   ·   {}  {}  {}°C",
                self.day, self.season, self.weather, self.celsius
            )
        } else {
            format!(
                "第{}日   {hour}  {h:02}:{m:02}    ·   {}  {}  {}°C",
                self.day, self.season, self.weather, self.celsius
            )
        };
        let subtitle = if self.locale == UiLocale::Bilingual
            && !self.compact
            && title.chars().count() <= 8
            && self.english.len() <= 21
        {
            self.english
        } else {
            ""
        };
        (title, sub, subtitle)
    }
}

#[derive(Default)]
pub(super) struct DateLine {
    key: Option<Almanac>,
    text: (String, String, &'static str),
}

fn danger(w: &SimWorld, english: bool) -> String {
    use std::fmt::Write;
    let s = &w.open_road.survival;
    let stars = w.wanted_stars();
    let mut line = String::new();
    if stars > 0 {
        let level = if english { "Wanted" } else { "缉令" };
        let _ = write!(line, "{level}  {}   ", "◆".repeat(usize::from(stars)));
    }
    for (value, zh, en) in [
        (s.hunger_bps, "饱食", "Fullness"),
        (s.thirst_bps, "水分", "Hydration"),
        (10_000u16.saturating_sub(s.fatigue_bps), "精力", "Energy"),
        (s.morale_bps, "心神", "Spirits"),
    ] {
        if value < 2_500 {
            let _ = write!(
                line,
                "{} {}%   ",
                if english { en } else { zh },
                value / 100
            );
        }
    }
    line
}

fn travel(w: &SimWorld, english: bool) -> String {
    let road = &w.open_road;
    let s = &road.survival;
    let r = &w.player;
    if english {
        format!(
            "Fullness {}%   Water {}%   Energy {}%   Morale {}%\nFlask {}/4   Rations {}   Found {}/{}   Rumours {}\n{}     {} m, {} m",
            s.hunger_bps / 100,
            s.thirst_bps / 100,
            (10_000u16.saturating_sub(s.fatigue_bps)) / 100,
            s.morale_bps / 100,
            s.waterskin_charges,
            s.dry_rations,
            road.discovered_count(),
            road.pois.len(),
            s.rumors_heard,
            w.active_region.name_en(),
            r.x_mm / 1000,
            r.z_mm / 1000
        )
    } else {
        format!(
            "饱食 {}%   水分 {}%   精力 {}%   心神 {}%\n水囊 {}/4   干粮 {}   探索 {}/{}   传闻 {}\n{}     {} m, {} m",
            s.hunger_bps / 100,
            s.thirst_bps / 100,
            (10_000u16.saturating_sub(s.fatigue_bps)) / 100,
            s.morale_bps / 100,
            s.waterskin_charges,
            s.dry_rations,
            road.discovered_count(),
            road.pois.len(),
            s.rumors_heard,
            w.active_region.circuit_zh(),
            r.x_mm / 1000,
            r.z_mm / 1000
        )
    }
}

fn controls(ui: Presentation) -> &'static str {
    if ui.pad {
        return if ui.english {
            "SELECT  Interact      START  Character\nTap LB/RB  Page      LB/RB + X, Y or B  Pick\nY + ↑   Cast art       Y + ↓   Cook\nLT   Guard and bag      LB + RB   Ultimate"
        } else {
            "SELECT  交谈拾取    START  行卷\n轻按 LB / RB 翻页    按住配 X Y B 取招\nY + ↑  施展门派招    Y + ↓  烹制\nLT  格挡兼开袋      LB + RB  绝学"
        };
    }
    if ui.english {
        "V  Interact      R  Ride      F8  Scout      N  Travel\nM  Map      C  Character      Tab  Lock      I  Weapon\nF9  Cinema   F10  View   F11  Language    O  Options"
    } else {
        "V  交谈拾取       R  骑乘       F8  望气       N  换境\nM  舆图       C  行卷       Tab  锁定       I  换兵\nF9  观景      F10  视角      F11  语言     O  设置"
    }
}

fn shortcut(ui: Presentation) -> &'static str {
    match (ui.english, ui.pad) {
        (true, false) => "M   Map    ·    C   Character    ·    Hold H",
        (false, false) => "M  舆图     ·     C  行卷     ·     长按 H",
        (true, true) => "START   Character    ·    LT   Guard",
        (false, true) => "START  行卷     ·     LT  格挡",
    }
}

fn message<'a>(
    w: &'a SimWorld,
    ui: Presentation,
    reply: Option<&'a (String, bool)>,
) -> (&'a str, &'a str, Color) {
    if let Some((text, failed)) = reply {
        return (text, "", if *failed { LOTUS } else { MIST });
    }
    let road = &w.open_road;
    if road.banner_ticks > 0
        && let Some(text) = road.active_banner_zh
        && !ui.ferry
    {
        return (text, road.active_sub_zh.unwrap_or(""), AMBER);
    }
    if ui.ferry || ui.cinema && !ui.guide {
        return ("", "", CREAM);
    }
    let mut history = w
        .log
        .iter()
        .rev()
        .filter(|entry| ui.guide || !entry.journal_only);
    if let Some(last) = history.next() {
        let age = w.tick.saturating_sub(last.tick);
        if ui.guide || age < 190 {
            let previous = if ui.guide {
                history.next().map_or("", |e| e.text.as_str())
            } else {
                ""
            };
            return (
                last.text.as_str(),
                previous,
                Color::srgb(
                    last.accent_rgb[0] * 0.4 + 0.60,
                    last.accent_rgb[1] * 0.38 + 0.56,
                    last.accent_rgb[2] * 0.34 + 0.54,
                ),
            );
        }
    }
    ("", "", CREAM)
}

/// Keep the last few characters of a short news item with their
/// clause. The original line and any authored line breaks stay intact
/// in the journal. Never cut a name to approximate a fit.
fn news_line(text: &str, narrow: bool) -> std::borrow::Cow<'_, str> {
    if narrow && !text.contains('\n') && text.chars().count() >= 24 {
        for (i, mark) in text.match_indices(['，', '。', '！', '？']) {
            let (before, after) = text.split_at(i + mark.len());
            // At the narrow setting, 368 design pixels after padding
            // hold about 24 full-width glyphs. Leave room for leading
            // and punctuation or let the font engine wrap the line.
            if (9..=22).contains(&before.chars().count())
                && (5..=22).contains(&after.chars().count())
            {
                return format!("{before}\n{after}").into();
            }
        }
    }
    text.into()
}

fn toggle(n: &mut Mut<Node>, active: bool) {
    let display = if active { Display::Flex } else { Display::None };
    if n.display != display {
        n.display = display;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    sim: Res<SimRes>,
    ui: Res<Presentation>,
    locale: Res<ActiveUiLocale>,
    camera: Res<CameraMode>,
    mut feedback: ResMut<Feedback>,
    mut date: Local<DateLine>,
    mut fields: Query<(&Field, &mut Text, &mut Node, &mut TextColor), Without<Area>>,
    mut areas: Query<(&Area, &mut Node), Without<Field>>,
) {
    let w = &sim.0;
    let reply = feedback.display(w.tick, ui.street());
    if !ui.street() {
        return;
    }
    let input = cue(w.street_cue(), *ui);
    let tip = region::note(w, ui.guide);
    let danger = danger(w, ui.english);
    let details = if ui.guide {
        travel(w, ui.english)
    } else {
        String::new()
    };
    let reading = Almanac::read(w, locale.0, ui.compact);
    if date.key != Some(reading) {
        date.text = reading.text();
        date.key = Some(reading);
    }
    let has_call = !input.line.is_empty();
    let (first, second, color) = message(w, *ui, reply);
    let first = news_line(first, ui.narrow_news);
    let second = news_line(second, ui.narrow_news);
    let notes = ui.guide || tip.is_some() || !danger.is_empty();
    for (&area, mut n) in &mut areas {
        toggle(
            &mut n,
            match area {
                Area::Call => has_call,
                Area::Aside => !first.is_empty(),
                Area::Notes => notes,
            },
        );
    }
    for (&field, mut t, mut n, mut c) in &mut fields {
        use Field::*;
        let (line, tint): (&str, Color) = match field {
            Place => (&date.text.0, CREAM),
            Region => (date.text.2, AMBER),
            Almanac if ui.quiet => ("", MIST),
            Almanac => (&date.text.1, MIST),
            Danger => (&danger, LOTUS),
            Travel => tip
                .as_ref()
                .map_or(("", MIST), |(label, tint)| (label.as_str(), *tint)),
            Details => (&details, MIST),
            Controls => (if ui.guide { controls(*ui) } else { "" }, CREAM),
            Slots => (
                if ui.guide && !ui.pad {
                    crate::character_ui::slot_shortcuts(locale.0)
                } else {
                    ""
                },
                CREAM,
            ),
            View => (camera.switch_label(locale.0), CREAM),
            Guide => (shortcut(*ui), CREAM),
            Lock => (
                match (ui.locked, ui.english) {
                    (true, true) => "Locked on",
                    (true, false) => "已锁定",
                    _ => "",
                },
                AMBER,
            ),
            Notice => (&first, color),
            Aside => (&second, CREAM),
            Key => (input.key, c.0),
            Action => (&input.line, if input.warn { LOTUS } else { CREAM }),
        };
        toggle(&mut n, !line.is_empty());
        set_text_if_changed(&mut t, line);
        if c.0 != tint {
            c.0 = tint
        }
    }
}

pub(super) fn debug(
    sim: Res<SimRes>,
    enabled: Res<HudDebugState>,
    actors: Res<ActorMaterials>,
    fps: Res<crate::PerfCounter>,
    mut debug: Query<(&mut Visibility, &mut Text), With<Diagnostic>>,
) {
    let Ok((mut vis, mut text)) = debug.single_mut() else {
        return;
    };
    vis.set_if_neq(if enabled.visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if enabled.visible {
        let w = &sim.0;
        let m = w.metrics();
        text.0 = format!(
            "{} 人  L0 {}   L1 {}   L2 {}   {} μs   {:.0} FPS   #{}",
            m.total_agents,
            actors.lod_counts[0],
            actors.lod_counts[1],
            actors.lod_counts[2],
            m.last_step_us,
            fps.fps,
            w.state_hash().short_hex()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_west_actions_advertise_a_press_only_when_it_can_change_the_trip() {
        use StreetCue::Crossing;
        use WestPier::*;
        for pad in [true, false] {
            let ui = Presentation { pad, ..default() };
            for state in [
                Ashore,
                Approach,
                Sailing {
                    elapsed: 12,
                    return_requested: false,
                },
                Sailing {
                    elapsed: linan::PASSAGE_TICKS,
                    return_requested: false,
                },
            ] {
                let msg = cue(Some(Crossing(state)), ui);
                assert_eq!(msg.key, if pad { "SELECT" } else { "V" });
                assert!(!msg.line.contains('V'));
            }
            for state in [
                Sailing {
                    elapsed: 11,
                    return_requested: true,
                },
                Leave { sailed: true },
                Leave { sailed: false },
            ] {
                let msg = cue(Some(Crossing(state)), ui);
                assert!(msg.key.is_empty());
                assert!(!msg.line.is_empty());
            }
        }
    }
    #[test]
    fn hud_refusals_and_messages_never_look_pressable() {
        for hint in [
            StreetCue::Refused("12文".into()),
            StreetCue::Notice("等候".into()),
        ] {
            let msg = cue(Some(hint), Presentation::default());
            assert_eq!(msg.key, "");
            assert!(!msg.line.is_empty());
        }
    }

    #[test]
    fn hud_guide_wraps_long_reports_at_clause_boundaries() {
        let note = "【告急】黑风宵小现身清河长街 (2, 5)，六扇门已遣捕快合围";
        let even = news_line(note, true);
        assert!(even.ends_with("，\n六扇门已遣捕快合围"));
        assert_eq!(even.replace('\n', ""), note);
        assert_eq!(news_line(note, false), note);
        assert_eq!(news_line(&even, true), even);
        let longer = "【民生 · 书院讲学】顾山长在明伦书堂评点柳书生策论，讲析农桑漕运民生实务";
        assert_eq!(news_line(longer, true), longer);
        assert!(
            controls(Presentation {
                english: true,
                pad: true,
                ..default()
            })
            .contains("Y + ↓")
        );
    }

    #[test]
    fn hud_town_news_stays_available_without_displacing_a_player_result() {
        let mut w = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        let mut ui = Presentation::default();
        assert_eq!(message(&w, ui, None).0, "");
        ui.guide = true;
        assert!(!message(&w, ui, None).0.is_empty());
        ui.guide = false;
        for _ in 0..89 {
            w.step(Default::default());
        }
        w.push_log("A new receipt", [0.98, 0.83, 0.4]);
        w.step(Default::default());
        assert!(w.log.back().unwrap().journal_only);
        assert_eq!(message(&w, ui, None).0, "A new receipt");
        let refused = ("Save failed".to_owned(), true);
        assert_eq!(message(&w, ui, Some(&refused)).0, "Save failed");
        ui.guide = true;
        assert_eq!(message(&w, ui, None).0, w.log.back().unwrap().text);
    }

    #[test]
    fn hud_almanac_labels_weather_once_and_keeps_region_separate() {
        let mut w = SimWorld::new(42, 1200, 96, &jianghu_core::ContentRegistry::default());
        w.solar_hour_bps = 2_000;
        let read = |loc, small| Almanac::read(&w, loc, small).text();
        let (_, sub, region) = read(UiLocale::Bilingual, false);
        assert!(!sub.contains("晴昼"));
        assert!(sub.contains("巳时") && sub.contains("09:48"));
        assert_eq!(region, "Qinghe Town");
        assert_eq!(read(UiLocale::Bilingual, true).2, "");
        let (title, sub, region) = read(UiLocale::En, false);
        assert_eq!(title, "Qinghe Town");
        assert!(sub.contains("Late morning") && sub.contains("09:48"));
        assert!(!sub.contains("巳时"));
        assert!(region.is_empty());

        w.solar_hour_bps = 1_500;
        let morning = Almanac::read(&w, UiLocale::En, false).text().1;
        assert!(morning.contains("Morning") && morning.contains("08:36"));
        assert!(
            Almanac::read(&w, UiLocale::Zh, false)
                .text()
                .1
                .contains("辰时")
        );

        let mut times = std::collections::HashSet::new();
        for i in 0..12 {
            w.solar_hour_bps = (10_000u32 * i).div_ceil(12) as u16;
            let line = Almanac::read(&w, UiLocale::En, false).text().1;
            assert!(!line.contains('时'));
            assert!(times.insert(line));
        }
    }
}
