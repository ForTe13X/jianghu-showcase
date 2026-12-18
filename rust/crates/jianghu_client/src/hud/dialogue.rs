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
    Lens,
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
        .with_children(|root| {
            // The text determines the width. Leave the foothills and
            // dry edges outside it and clear the hands above the matte.
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                min_width: px(516),
                max_width: percent(96),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                height: px(88),
                ..default()
            })
            .with_children(|card| {
                card.spawn((
                    ImageNode::new(paint.ink.dialogue.clone()).with_mode(NodeImageMode::Stretch),
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(132),
                        left: percent(-16),
                        height: px(114),
                        top: px(-13),
                        ..default()
                    },
                ));
                let centre = |h| Node {
                    height: px(h),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.,
                    column_gap: px(9.),
                    ..default()
                };
                card.spawn(centre(24.)).with_children(|by| {
                    paint.rule(by, 103.);
                    paint.seal(by, "张", 22., Part::Seal);
                    by.spawn((Part::By, paint.serif("", 17., AMBER)));
                    paint.rule(by, 103.);
                });
                card.spawn(centre(32.)).with_children(|row| {
                    row.spawn((Part::Voice, paint.serif("", 23., CREAM)));
                });
                card.spawn(centre(25.)).with_children(|row| {
                    row.spawn((
                        Part::Key,
                        Text::new(""),
                        super::font_px(&paint.ui, 17.),
                        TextColor(Color::srgb(0.052, 0.113, 0.127)),
                        Node {
                            padding: UiRect::axes(px(7), px(0)),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.57, 0.89, 0.81)),
                    ));
                    row.spawn((Part::Terms, paint.label(18., AMBER)));
                    row.spawn((Part::Ledger, paint.label(17., MIST)));
                });
                card.spawn((
                    Part::Lens,
                    paint.label(17., MIST),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(0),
                        top: px(5),
                        ..default()
                    },
                ));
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
    lens: &'static str,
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
    let offer = r.phase == Quote && r.can_confirm;
    let key = if offer { ui.key() } else { "" };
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
        Thanks => format!("已付 {price} 文   ·   第 {stamps} 枚铺印"),
        Unable | SoldOut => pick("改日再来", "Come back later").into(),
        _ if ui.english => format!("Lotus pastry   {price} wen"),
        _ => format!("荷花酥  {price} 文"),
    };
    let cancel = pick("移步取消", "Step away to cancel");
    let ledger = match r.phase {
        Ready | SoldOut | Unable => String::new(),
        Thanks if ui.english => format!("·   Fullness {hunger}%"),
        Thanks => format!("·   饱食 {hunger}%"),
        Quote if ui.english => format!("·   {stock} left   ·   Purse {money}   ·   {cancel}"),
        Quote => format!("·   余 {stock} 枚   ·   盘缠 {money} 文   ·   {cancel}"),
        ShortOfCash if ui.english => format!("·   Purse {money}"),
        ShortOfCash => format!("·   盘缠 {money} 文"),
        Align | Replate | Handover => format!("·   {cancel}"),
    };
    let lens = if r.phase == Quote && !ui.cinema && !ui.pad && !ui.compact {
        pick("F9  近景", "F9  Closer")
    } else {
        ""
    };
    Lines {
        stamp,
        by,
        voice,
        key,
        terms,
        ledger,
        lens,
        warn,
    }
}

fn caption_state(mut r: CounterReport) -> CounterReport {
    // The amount paid and the seal belong to this sale. The street
    // owns live totals again once a receipt is on screen.
    if r.phase != Sale::Quote {
        r.remaining = 0;
        if r.phase != Sale::ShortOfCash {
            r.purse_wen = 0;
        }
    }
    r.hunger_bps = if r.phase == Sale::Thanks {
        r.hunger_bps / 100 * 100
    } else {
        0
    };
    r
}

type Cache = Option<(CounterReport, Presentation)>;

pub(super) fn update(
    sim: Res<SimRes>,
    ui: Res<Presentation>,
    mut last: Local<Cache>,
    mut card: Query<(&mut Node, &mut Visibility), With<Card>>,
    mut parts: Query<(&Part, &mut Text, &mut TextColor, &mut Node, &mut Visibility), Without<Card>>,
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
    let cache = Some((caption_state(report), *ui));
    if *last == cache {
        return;
    }
    *last = cache;
    let line = lines(report, *ui);
    vis.set_if_neq(Visibility::Inherited);
    node.bottom = if ui.cinema { px(1) } else { percent(3.2) };
    let prompt = format!("{}  {}", ui.key(), if ui.english { "Buy" } else { "买下" });
    for (&part, mut text, mut color, mut layout, mut visible) in &mut parts {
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
                // Shape the key and its verb once per control mode.
                // Hiding it before confirmation leaves the price in place.
                layout.display = if report.phase == Sale::Quote {
                    Display::Flex
                } else {
                    Display::None
                };
                visible.set_if_neq(if line.key.is_empty() {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
                &prompt
            }
            Part::Terms => &line.terms,
            Part::Ledger => {
                layout.display = if line.ledger.is_empty() {
                    Display::None
                } else {
                    Display::Flex
                };
                &line.ledger
            }
            Part::Lens => line.lens,
        };
        set_text_if_changed(&mut text, label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counter_cancel_and_denial_do_not_compete_with_the_receipt() {
        use Sale::*;
        let mut r = CounterReport {
            phase: Quote,
            spoken_zh: Some("刚出锅的，闻闻。"),
            can_confirm: true,
            tasted: false,
            price_wen: 38,
            purse_wen: 924,
            remaining: 4,
            receipts: 3,
            hunger_bps: 4500,
        };
        for english in [false, true] {
            for pad in [false, true] {
                let ui = Presentation {
                    english,
                    pad,
                    ..default()
                };
                let cancel = if english { "cancel" } else { "取消" };
                for phase in [
                    Quote,
                    Align,
                    Replate,
                    Handover,
                    SoldOut,
                    ShortOfCash,
                    Unable,
                    Thanks,
                ] {
                    r.phase = phase;
                    let caption = lines(r, ui);
                    assert_eq!(caption, lines(caption_state(r), ui));
                    assert_eq!(!caption.key.is_empty(), phase == Quote);
                    assert_eq!(
                        caption.ledger.contains("924"),
                        matches!(phase, Quote | ShortOfCash)
                    );
                    assert_eq!(
                        caption.ledger.contains(cancel),
                        matches!(phase, Quote | Align | Replate | Handover)
                    );
                    assert_eq!(caption.stamp == "讫", phase == Thanks);
                    if phase == Thanks {
                        assert!(
                            caption.terms.contains("38")
                                && caption.terms.contains(if english {
                                    "Seal 3"
                                } else {
                                    "第 3 枚"
                                })
                        );
                        assert!(caption.ledger.contains("45%"));
                    }
                }
            }
        }
    }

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
        let initial = lines(r, ui);
        assert!(initial.key.is_empty());
        r.can_confirm = true;
        let l = lines(r, ui);
        assert_eq!(l.key, "V");
        assert_eq!((&initial.terms, &initial.ledger), (&l.terms, &l.ledger));
        assert!(l.lens.contains("F9"));
        assert!(!l.ledger.contains("F9"));
        assert!(l.ledger.contains("76") && l.ledger.contains("取消") && l.terms.contains("38"));
        ui.pad = true;
        ui.english = true;
        assert_eq!(lines(r, ui).key, "SELECT");
        assert_eq!(lines(r, ui).lens, "");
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
        let receipt = caption_state(r);
        r.purse_wen = 924;
        r.remaining = 14;
        r.hunger_bps = 8151;
        assert_eq!(receipt, caption_state(r));
        assert_eq!(paid, lines(r, ui));
        r.tasted = true;
        assert_ne!(receipt, caption_state(r));
        assert!(lines(r, ui).voice.contains("taste"));
        assert!(!paid.warn);

        // A stale input edge can never dress a receipt or refusal as
        // another invitation. Keep the same action under a pad switch.
        for english in [false, true] {
            for pad in [false, true] {
                for phase in [Sale::SoldOut, Sale::Unable, Sale::ShortOfCash, Sale::Thanks] {
                    let ui = Presentation {
                        pad,
                        english,
                        ..default()
                    };
                    let output = lines(
                        CounterReport {
                            phase,
                            can_confirm: true,
                            ..r
                        },
                        ui,
                    );
                    assert_eq!(output.key, "");
                    assert!(!output.terms.contains("买") && !output.terms.contains("Buy"));
                    assert_eq!(output.lens, "");
                    assert_eq!(output.warn, phase != Sale::Thanks);
                }
            }
        }
    }
}
