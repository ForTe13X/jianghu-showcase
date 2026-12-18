//! Vitals stay on the road. The full deck follows intent, so a quiet
//! approach does not cost four permanent rows of controller shortcuts.
use super::labels;
use super::{
    AMBER, CREAM, HudHpEaseState, LOTUS, MIST, Palette, Panel, Presentation, QuickBar, SimRes,
    WuxiaIconAtlas, set_text_if_changed,
};
use crate::FrameSimDelta;
use bevy::prelude::*;
use jianghu_sim::{
    RAGE_MAX_BPS, SimWorld,
    deck::{OFFERINGS_PER_PAGE, PAGE_TITLES},
};

const CARMINE: Color = Color::srgb(0.858, 0.276, 0.181);
const JADE: Color = Color::srgb(0.286, 0.769, 0.658);
const GOLD: Color = Color::srgb(0.970, 0.714, 0.360);
const ICONS: [[usize; OFFERINGS_PER_PAGE]; 3] = [[1, 4, 5], [2, 6, 7], [3, 0, 5]];

#[derive(Component, Copy, Clone)]
pub(super) enum Line {
    Hp,
    Qi,
    Coins,
    School,
    Stack,
    Page,
    Rage,
    Tools,
    Art,
    Name(usize),
    Key(usize),
}
#[derive(Component, Copy, Clone)]
pub(super) enum Fill {
    Hp,
    Qi,
    Trail,
    Rage,
    Charge,
    Cooldown(usize),
}
#[derive(Component)]
pub(super) struct Card(usize);
#[derive(Component)]
pub(super) struct Emblem(usize);

fn strip(p: &mut ChildSpawnerCommands, kind: Fill, color: Color, height: f32) {
    p.spawn((
        Node {
            width: percent(100),
            height: px(height),
            ..default()
        },
        BackgroundColor(Color::srgba(0.12, 0.10, 0.09, 0.87)),
    ))
    .with_children(|r| {
        let bar = Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            height: percent(100),
            ..default()
        };
        if matches!(kind, Fill::Hp) {
            r.spawn((
                Fill::Trail,
                bar.clone(),
                BackgroundColor(Color::srgb(1., 0.726, 0.425)),
            ));
        }
        r.spawn((kind, bar, BackgroundColor(color)));
    });
}

pub(super) fn spawn(root: &mut ChildSpawnerCommands, paint: &Palette, icons: &WuxiaIconAtlas) {
    root.spawn((
        Panel::Vitals,
        Node {
            position_type: PositionType::Absolute,
            left: px(30),
            bottom: px(27),
            width: px(252),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        },
    ))
    .with_children(|vitals| {
        paint.wash(vitals, false, 387., 123.);
        vitals.spawn((Panel::Deck, Line::School, paint.label(13., CREAM)));
        vitals.spawn((Panel::Deck, Line::Stack, paint.label(13., AMBER)));
        vitals
            .spawn(Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|read| {
                read.spawn((Line::Hp, paint.label(14., CREAM)));
                read.spawn((Line::Qi, paint.label(14., MIST)));
                read.spawn((Line::Coins, paint.label(14., AMBER)));
            });
        strip(vitals, Fill::Hp, CARMINE, 5.);
        strip(vitals, Fill::Qi, JADE, 3.);
    });

    root.spawn((
        Panel::Deck,
        Node {
            position_type: PositionType::Absolute,
            right: px(26),
            bottom: px(22),
            width: px(337),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        },
    ))
    .with_children(|tray| {
        let mut wash = ImageNode::new(paint.ink.wash.clone()).with_mode(NodeImageMode::Stretch);
        wash.flip_x = true;
        tray.spawn((
            wash,
            Node {
                position_type: PositionType::Absolute,
                top: percent(-24),
                height: percent(148),
                width: px(530),
                right: px(-34),
                ..default()
            },
        ));
        tray.spawn((Panel::QuickTools, Line::Tools, paint.label(13., MIST)));
        tray.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            width: percent(100),
            ..default()
        })
        .with_children(|row| {
            row.spawn((Line::Page, paint.label(14., CREAM)));
            row.spawn((Line::Rage, paint.label(14., AMBER)));
        });
        strip(tray, Fill::Rage, GOLD, 2.);
        tray.spawn(Node {
            column_gap: px(7),
            ..default()
        })
        .with_children(|row| {
            for i in 0..OFFERINGS_PER_PAGE {
                row.spawn((
                    Card(i),
                    Node {
                        width: px(107.5),
                        min_height: px(51),
                        column_gap: px(5),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::bottom(px(2)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(Color::NONE),
                ))
                .with_children(|slot| {
                    slot.spawn((
                        Emblem(i),
                        ImageNode::new(icons.skills[i].clone()),
                        Node {
                            width: px(29),
                            height: px(29),
                            flex_shrink: 0.,
                            ..default()
                        },
                    ));
                    slot.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        max_width: px(71),
                        ..default()
                    })
                    .with_children(|word| {
                        word.spawn((Line::Name(i), paint.label(13., CREAM)));
                        word.spawn((Line::Key(i), paint.label(12., AMBER)));
                    });
                    slot.spawn((
                        Fill::Cooldown(i),
                        BackgroundColor(Color::srgba(0.03, 0.06, 0.10, 0.69)),
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(9),
                            left: px(3),
                            width: px(30),
                            ..default()
                        },
                    ));
                });
            }
        });
        strip(tray, Fill::Charge, GOLD, 3.);
        tray.spawn((Line::Art, paint.label(13., CREAM)));
    });
}

fn tools(w: &SimWorld, input: &QuickBar, ui: Presentation) -> String {
    let known = input.offered_recipe();
    let spell = input.offered_skill();
    let b = &w.hero_build;
    let (skill, weapon, stance, recipe) = if ui.english {
        (
            labels::art(spell),
            labels::weapon(b.weapon_class),
            labels::stance(b.stance),
            labels::dish(known),
        )
    } else {
        (
            spell.name_zh(),
            b.weapon_class.short_zh(),
            b.stance.short_zh(),
            known.name_zh(),
        )
    };
    let need = !w.hero_build.pantry.can_cook(known);
    let cue = match (input.pouch_held, ui.english, need) {
        (true, true, true) => "Need supplies",
        (true, false, true) => "缺料",
        (true, true, false) => "Cook",
        (true, false, false) => "烹制",
        (false, true, _) => "Next",
        (false, false, _) => "轮换",
    };
    let use_skill = match (input.pouch_held, ui.english) {
        (true, true) => "Cast",
        (true, false) => "施展",
        (false, true) => "Next + cast",
        (false, false) => "换招施展",
    };
    format!("↑ {use_skill}  {skill}      ↓ {cue}  {recipe}\n← {stance}     → {weapon}")
}

fn command(w: &SimWorld, ui: Presentation) -> &'static str {
    let pick = |zh, en| if ui.english { en } else { zh };
    match (w.deck.charging, w.deck.charge_stage()) {
        (true, 2) => pick(
            "蓄势已满   ·   松开出招",
            "Full charge   ·   Release to cast",
        ),
        (true, 1) => pick("劲至一重   ·   松开出招", "Primed   ·   Release to cast"),
        (true, _) => pick("凝气蓄锋", "Charging"),
        _ if w.player.dc_flash_ticks > 0 => {
            pick("断招衔诀   ·   怒气激增", "Cancel   ·   Rage gained")
        }
        _ if w.player.in_dc_window() => pick("可换招   ·   断招衔诀", "Switch to cancel"),
        _ if ui.pad => pick(
            "RT 蓄放    LT 格挡    A 跳    L3 闪避    R3 锁定",
            "RT cast    LT guard    A jump    L3 dash    R3 lock",
        ),
        _ => pick(
            "左键蓄放    右键格挡    空格跳    Shift 闪避",
            "LMB cast    RMB guard    Space jump    Shift dash",
        ),
    }
}

fn deck_page(w: &SimWorld, input: &QuickBar, ui: Presentation) -> (usize, String) {
    // A shoulder held with a face button selects from a particular page.
    // Preview that page while the modifier is held.
    let (page, button) = match (input.shoulder_mod, ui.pad) {
        (2, true) => (1, "RB +"),
        (1, true) => (2, "LB +"),
        (_, true) => (w.deck.active_page, "LB   RB"),
        _ => (w.deck.active_page, "Q   E"),
    };
    let (zh, en) = PAGE_TITLES[page];
    let title = if ui.english { en } else { zh };
    (page, format!("{button}    {title}"))
}

fn skill_key(slot: usize, cd: u16, pad: bool) -> String {
    let label = (if pad {
        ["X", "Y", "B"]
    } else {
        ["1", "2", "3"]
    })[slot];
    if cd == 0 {
        label.to_owned()
    } else {
        let tenth = cd.div_ceil(6);
        format!("{label}  {}.{}s", tenth / 10, tenth % 10)
    }
}

fn gear(w: &SimWorld, english: bool) -> String {
    if english {
        return labels::gear(w);
    }
    let b = &w.hero_build;
    let mut line = format!(
        "{}   ·   {}   ·   {}   ·   {}",
        b.menpai.name_zh(),
        b.weapon_class.short_zh(),
        b.uniform.name_zh(),
        b.suit_summary_zh()
    );
    if let Some(i) = w.player.mounted_horse_idx
        && let Some(h) = w.horse_mounts.get(usize::from(i))
    {
        line += "   ·   ";
        line += h.name_zh;
    }
    line
}

fn combo(w: &SimWorld, ui: Presentation) -> String {
    let count = w.player.fury_ramp_stacks;
    let mut line = String::new();
    if w.deck.empowered {
        line += if ui.english {
            "Empowered    "
        } else {
            "聚势    "
        }
    }
    if count > 0 {
        let fury = if ui.english { "Fury" } else { "怒火" };
        line += &format!("{fury}  ×{count}");
    }
    line
}

fn ultimate(pct: f32, ui: Presentation) -> String {
    let button = if ui.pad { "LB+RB" } else { "F" };
    let label = if ui.english { "Ultimate" } else { "绝学" };
    if pct >= 100. {
        format!("{button}   {label}")
    } else {
        format!("{label}  {:.0}%", pct.floor())
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    sim: Res<SimRes>,
    input: Res<QuickBar>,
    ui: Res<Presentation>,
    dt: Res<FrameSimDelta>,
    icons: Res<WuxiaIconAtlas>,
    mut ease: ResMut<HudHpEaseState>,
    mut bars: Query<(&Fill, &mut Node, &mut BackgroundColor), Without<Card>>,
    mut labels: Query<(&Line, &mut Text, &mut TextColor, &mut Node), Without<Fill>>,
    mut cards: Query<(&Card, &mut BorderColor, &mut BackgroundColor), Without<Fill>>,
    mut images: Query<(&Emblem, &mut ImageNode)>,
) {
    let w = &sim.0;
    let h = &w.player;
    let hp = 100. * (h.hp as f32 / h.max_hp.max(1) as f32).clamp(0., 1.);
    let qi = 100. * (h.qi_x10 as f32 / h.max_qi_x10.max(1) as f32).clamp(0., 1.);
    ease.player.advance(hp, dt.seconds.clamp(0., 0.1));
    if !ui.show(Panel::Vitals) {
        return;
    }

    let rage = (100. * f32::from(h.rage_bps) / f32::from(RAGE_MAX_BPS)).clamp(0., 100.);
    let deck = &w.deck;
    let (page, heading) = if ui.deck {
        deck_page(w, &input, *ui)
    } else {
        (deck.active_page, String::new())
    };
    let base = page * OFFERINGS_PER_PAGE;
    let selected = |slot| page == deck.active_page && slot == deck.active_slot;
    for (&kind, mut node, mut bg) in &mut bars {
        let (amount, pigment) = match kind {
            Fill::Hp => (hp, CARMINE),
            Fill::Qi => (qi, JADE),
            Fill::Trail => (ease.player.value, bg.0),
            _ if !ui.deck => continue,
            Fill::Rage => (rage, GOLD),
            Fill::Charge => (
                deck.charge_ratio() * 100.,
                match deck.charge_stage() {
                    2 => GOLD,
                    1 => JADE,
                    _ => CREAM,
                },
            ),
            Fill::Cooldown(i) => {
                let ratio = f32::from(deck.cooldowns[base + i])
                    / f32::from(deck.skills[base + i].cooldown_ticks.max(1));
                let height = px(29. * ratio.clamp(0., 1.));
                if node.height != height {
                    node.height = height;
                }
                continue;
            }
        };
        if node.width != percent(amount) {
            node.width = percent(amount);
        }
        bg.set_if_neq(BackgroundColor(pigment));
    }
    if ui.deck {
        for (&Card(i), mut line, mut bg) in &mut cards {
            let skill = &deck.skills[base + i];
            let [r, g, b] = skill.color_rgb;
            let (edge, paper) = if selected(i) {
                (
                    if deck.empowered {
                        AMBER
                    } else {
                        Color::srgb(r, g, b)
                    },
                    Color::srgba(0.115, 0.233, 0.21, 0.95),
                )
            } else {
                let swap = h.in_dc_window() && deck.cooldowns[base + i] == 0;
                (
                    if swap {
                        JADE
                    } else {
                        Color::srgba(r, g, b, 0.54)
                    },
                    Color::srgba(0.045, 0.085, 0.09, 0.72),
                )
            };
            line.set_if_neq(BorderColor::all(edge));
            bg.set_if_neq(BackgroundColor(paper));
        }
        for (&Emblem(i), mut node) in &mut images {
            let icon = &icons.skills[ICONS[page][i]];
            if &node.image != icon {
                node.image = icon.clone();
            }
        }
    }

    for (&label, mut txt, mut color, mut node) in &mut labels {
        use Line::*;
        let owned;
        let pick = |zh, en| if ui.english { en } else { zh };
        let (value, tone): (&str, Color) = match label {
            Hp => {
                owned = format!("{}  {}", pick("气血", "HP"), h.hp.max(0));
                (&owned, if hp < 30. { LOTUS } else { CREAM })
            }
            Qi => {
                owned = format!("{}  {}", pick("真气", "Qi"), (h.qi_x10 / 10).max(0));
                (&owned, MIST)
            }
            Coins => {
                owned = format!("{} {}", w.hero_build.copper_wen, pick("文", "wen"));
                (&owned, AMBER)
            }
            _ if !ui.deck => continue,
            School => {
                owned = gear(w, ui.english);
                (&owned, CREAM)
            }
            Stack => {
                owned = combo(w, *ui);
                let display = if owned.is_empty() {
                    Display::None
                } else {
                    Display::Flex
                };
                if node.display != display {
                    node.display = display
                }
                (&owned, AMBER)
            }
            Page => (&heading, CREAM),
            Rage => {
                owned = ultimate(rage, *ui);
                (&owned, if rage >= 100. { AMBER } else { MIST })
            }
            Tools if ui.tools => {
                owned = tools(w, &input, *ui);
                (&owned, MIST)
            }
            Tools => continue,
            Name(i) => {
                let skill = &deck.skills[base + i];
                (
                    if ui.english {
                        skill.subtitle_en
                    } else {
                        skill.display_name.as_str()
                    },
                    CREAM,
                )
            }
            Key(i) => {
                let cd = deck.cooldowns[base + i];
                owned = skill_key(i, cd, ui.pad);
                (
                    &owned,
                    if cd > 0 {
                        LOTUS
                    } else if selected(i) {
                        AMBER
                    } else {
                        MIST
                    },
                )
            }
            Art => (command(w, *ui), if deck.charging { AMBER } else { CREAM }),
        };
        set_text_if_changed(&mut txt, value);
        if color.0 != tone {
            color.0 = tone;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{ContentRegistry, MenpaiSkillId, RecipeId};

    #[test]
    fn hud_pad_tools_and_commands_describe_the_same_next_action() {
        let mut w = SimWorld::new(42, 512, 24, &ContentRegistry::default());
        let mut bar = QuickBar::default();
        let ui = Presentation {
            pad: true,
            english: true,
            ..default()
        };
        let text = command(&w, ui);
        assert!(text.contains("L3") && text.contains("R3"));
        for slot in 0..12u8 {
            bar.active_menpai_slot = slot % 6;
            bar.active_recipe_slot = slot % 4;
            for hold in [true, false] {
                bar.pouch_held = hold;
                let step = slot + u8::from(!hold);
                let target = MenpaiSkillId::from_u8(step % 6);
                let meal = RecipeId::ALL[usize::from(step % 4)];
                assert_eq!(bar.offered_skill(), target);
                assert_eq!(bar.offered_recipe(), meal);
                let en = tools(&w, &bar, ui);
                assert!(en.contains(labels::art(target)) && en.contains(labels::dish(meal)));
                let zh = tools(
                    &w,
                    &bar,
                    Presentation {
                        english: false,
                        ..ui
                    },
                );
                assert!(zh.contains(target.name_zh()) && zh.contains(meal.name_zh()));
                assert!(en.chars().all(|c| c.is_ascii() || "↑←→↓".contains(c)));
            }
        }
        w.player.mounted_horse_idx = Some(0);
        let worn = gear(&w, true);
        assert!(
            worn.contains("Jade Lion") && worn.chars().all(|c| c.is_ascii() || "·×".contains(c))
        );
        assert!(gear(&w, false).contains(w.horse_mounts[0].name_zh));
    }
}
