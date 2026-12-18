//! The line belongs to the speaker. The small line below it belongs to
//! the player. Only the simulation can enable confirmation or issue a seal.
use super::{AMBER, CREAM, LOTUS, MIST, Palette, Panel, Presentation, SimRes, set_text_if_changed};
use bevy::prelude::*;
use jianghu_sim::sim::confection::{CounterReport, Sale};

#[derive(Component)]
pub(super) struct Card;
#[derive(Component, Clone, Copy)]
pub(super) enum Part {
    Seal,
    By,
    Voice,
    Key,
    Terms,
    Ledger,
}

pub(super) fn spawn(commands: &mut Commands, paint: &Palette) {
    commands
        .spawn((
            Panel::Conversation,
            Card,
            GlobalZIndex(94),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(0),
                height: px(88),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|card| {
            card.spawn((
                ImageNode::new(paint.ink.stroke.clone()).with_mode(NodeImageMode::Stretch),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(884),
                    height: px(122),
                    top: px(-17),
                    ..default()
                },
            ));
            card.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            })
            .with_children(|line| {
                paint.seal(line, "张", 30., Part::Seal);
                line.spawn((Part::By, paint.serif("", 16., AMBER)));
                line.spawn((Part::Voice, paint.serif("", 22., CREAM)));
            });
            paint.rule(card, 480.);
            card.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(10),
                // Anchor the price to the left of a fixed ledger column.
                // Adding a key prompt never moves the purse.
                width: px(780),
                height: px(24),
                ..default()
            })
            .with_children(|row| {
                row.spawn(Node {
                    width: px(294),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::FlexEnd,
                    column_gap: px(10),
                    ..default()
                })
                .with_children(|terms| {
                    terms.spawn((
                        Part::Key,
                        Text::new(""),
                        super::font_px(&paint.ui, 13.),
                        TextColor(Color::srgb(0.093, 0.156, 0.15)),
                        Node {
                            padding: UiRect::axes(px(7), px(1)),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(AMBER),
                    ));
                    terms.spawn((Part::Terms, paint.label(15., AMBER)));
                });
                row.spawn((Part::Ledger, paint.label(14., MIST)));
            });
        });
}

#[derive(Debug, PartialEq, Eq)]
struct Lines {
    stamp: &'static str,
    by: &'static str,
    voice: &'static str,
    key: &'static str,
    terms: String,
    ledger: String,
    warn: bool,
}

fn lines(r: CounterReport, ui: Presentation) -> Lines {
    use Sale::*;
    let pick = |zh, en| if ui.english { en } else { zh };
    let confirmed = r.phase == Thanks;
    let warn = matches!(r.phase, SoldOut | ShortOfCash | Unable);
    let price = r.price_wen;
    let money = r.purse_wen;
    let stock = r.remaining;
    let stamps = r.receipts;
    let hunger = r.hunger_bps / 100;
    let voice = match r.phase {
        ShortOfCash => pick("盘缠不足", "Not enough copper"),
        Align => pick("上前接酥", "Stepping up to the counter"),
        Thanks if r.tasted => pick("荷花酥入口", "You taste the lotus pastry"),
        Thanks => pick("接过荷花酥", "Lotus pastry received"),
        _ if !ui.english => r.spoken_zh.unwrap_or_default(),
        Quote if stamps > 0 => "The same again?",
        Quote => "Fresh from the pan. Smell that?",
        Replate => "Let me pick one for you.",
        Handover => "Careful, the crust is thin.",
        SoldOut => "All gone. Try the next batch.",
        Unable => "The ledger is full. One moment.",
        Ready => "",
    };
    let key = if r.can_confirm { ui.key() } else { "" };
    let stamp = if confirmed { "讫" } else { "张" };
    let by = if confirmed {
        pick("铺印", "Receipt")
    } else if r.spoken_zh.is_some() {
        pick("张掌柜", "Master Zhang")
    } else {
        pick("清河茶果铺", "Tea shop")
    };
    let terms = match r.phase {
        Thanks if ui.english => format!("Paid {price} wen   ·   Seal {stamps}"),
        Thanks => format!("已付 {price} 文    第 {stamps} 枚铺印"),
        Unable | SoldOut => pick("改日再来", "Come back later").into(),
        _ if ui.english => {
            let item = if r.can_confirm {
                "Buy lotus pastry"
            } else {
                "Lotus pastry"
            };
            format!("{item}   {price} wen")
        }
        _ => {
            let verb = if r.can_confirm { "买" } else { "" };
            format!("{verb}荷花酥  {price} 文")
        }
    };
    let mut ledger = if ui.english {
        format!("·    {stock} left    ·    Purse {money}")
    } else {
        format!("·    余 {stock} 枚    ·    盘缠 {money} 文")
    };
    if confirmed {
        if ui.english {
            ledger += &format!("    ·    Fullness {hunger}%");
        } else {
            ledger += &format!("    ·    饱食 {hunger}%");
        }
    } else if !warn {
        ledger += pick("    ·    移步取消", "    ·    Step away to cancel");
        if r.phase == Quote && !ui.cinema && !ui.pad && !ui.compact {
            ledger += pick("    ·    F9 近景", "    ·    F9 detail");
        }
    }
    Lines {
        stamp,
        by,
        voice,
        key,
        terms,
        ledger,
        warn,
    }
}

type Cache = Option<(CounterReport, Presentation)>;

pub(super) fn update(
    sim: Res<SimRes>,
    ui: Res<Presentation>,
    mut last: Local<Cache>,
    mut card: Query<(&mut Node, &mut Visibility), With<Card>>,
    mut parts: Query<(&Part, &mut Text, &mut TextColor, &mut Node), Without<Card>>,
) {
    if !ui.show(Panel::Conversation) {
        return;
    }
    let Ok((mut node, mut vis)) = card.single_mut() else {
        return;
    };
    let Some(report) = sim.0.counter_report() else {
        vis.set_if_neq(Visibility::Hidden);
        *last = None;
        return;
    };
    // Fullness is printed as a whole percentage. A hunger tick need
    // not recompose every line.
    let cache = Some((
        CounterReport {
            hunger_bps: report.hunger_bps / 100,
            ..report
        },
        *ui,
    ));
    if *last == cache {
        return;
    }
    *last = cache;
    let line = lines(report, *ui);
    vis.set_if_neq(Visibility::Inherited);
    node.bottom = if ui.cinema { px(0) } else { percent(4.0) };
    for (&part, mut text, mut color, mut layout) in &mut parts {
        let label = match part {
            Part::Seal => line.stamp,
            Part::By => line.by,
            Part::Voice => {
                let next = if line.warn { LOTUS } else { CREAM };
                if color.0 != next {
                    color.0 = next;
                }
                line.voice
            }
            Part::Key => {
                layout.display = if line.key.is_empty() {
                    Display::None
                } else {
                    Display::Flex
                };
                line.key
            }
            Part::Terms => &line.terms,
            Part::Ledger => &line.ledger,
        };
        set_text_if_changed(&mut text, label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_never_offers_a_purchase_twice_for_a_receipt() {
        let mut r = CounterReport {
            phase: Sale::Quote,
            spoken_zh: Some("还照上回的？"),
            can_confirm: false,
            tasted: false,
            price_wen: 38,
            purse_wen: 76,
            remaining: 1,
            receipts: 1,
            hunger_bps: 8123,
        };
        let mut ui = Presentation::default();
        assert_eq!(lines(r, ui).key, "");
        r.can_confirm = true;
        let l = lines(r, ui);
        assert_eq!(l.key, "V");
        assert!(l.ledger.contains("76") && l.ledger.contains("取消") && l.terms.contains("38"));
        ui.pad = true;
        ui.english = true;
        assert_eq!(lines(r, ui).key, "SELECT");
        r.phase = Sale::Thanks;
        r.can_confirm = false;
        r.remaining = 0;
        r.purse_wen = 38;
        r.receipts = 2;
        let paid = lines(r, ui);
        assert_eq!(paid.key, "");
        assert_eq!(paid.stamp, "讫");
        assert!(paid.terms.contains("Seal 2"));
        assert!(!paid.ledger.contains("cancel"));
        assert!(paid.ledger.contains("81%"));
        assert!(!paid.warn);
    }
}
