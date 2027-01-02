//! Resolve one active screen before sampling gameplay. Only the fixed step
//! consumes commands. Presentation shortcuts never get a path to a slot file.

use super::{CharacterDrawerState, DrawerTab, PendingUiIntent, QuickBar};
use bevy::prelude::{ButtonInput, Gamepad, GamepadButton, KeyCode};
use jianghu_core::SaveSnapshot;
use jianghu_sim::{PlayerIntent, SimWorld};
use std::{collections::VecDeque, path::Path};

#[cfg(test)]
#[path = "live_input_tests.rs"]
mod tests;

#[cfg_attr(test, derive(Debug))]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Context {
    Play,
    Drawer,
    Map,
    Blocked,
}

impl Context {
    pub(super) fn resolve(focused: bool, map: bool, was_open: bool, open: bool) -> Self {
        if !focused {
            Self::Blocked
        } else if map {
            Self::Map
        } else if was_open != open {
            // The opening/closing press belongs to the UI for this entire frame.
            Self::Blocked
        } else if open {
            Self::Drawer
        } else {
            Self::Play
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(super) struct Sample {
    pub intent: PlayerIntent,
    pub trigger_pressed: bool,
    pub guard_pressed: bool,
    // Relative actions resolve against the state at consumption. Even two fast
    // presses before a single tick must advance twice.
    next_order: bool,
    next_region: bool,
    next_activity: bool,
    board_convoy: bool,
    salvage_target: Option<(usize, u64)>,
    slot: Option<Slot>,
}

impl Sample {
    fn resolve(self, sim: &SimWorld) -> PlayerIntent {
        let mut intent = self.intent;
        if self.next_order {
            intent.companion_action = Some(10 + (sim.companion_squad.order as u8 + 1) % 4);
        }
        if self.next_region {
            intent.travel_region = Some(sim.active_region.next() as u8);
        }
        if self.next_activity {
            intent.trigger_activity = Some(sim.player.active_activity as u8 % 13 + 1);
        }
        if self.board_convoy {
            let (px, pz) = (sim.player.x_mm, sim.player.z_mm);
            if let Some(id) = sim.empire_transit.nearest_convoy_in_region(
                sim.scene.region_at(px, pz),
                px,
                pz,
                12_000,
            ) {
                intent.convoy_action = Some((id, 1));
            }
        }
        if let Some(i) = intent.salvage_stash_idx {
            let stash = &sim.hero_build.stash_gear;
            // An earlier queued equip or salvage can move a different item under the cursor.
            if stash.get(usize::from(i)).map(|g| (stash.len(), g.dna.0)) != self.salvage_target {
                intent.salvage_stash_idx = None;
            }
        }
        intent
    }
}

fn alt(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
}

fn ctrl(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
}

pub(super) fn unmodified(keys: &ButtonInput<KeyCode>) -> bool {
    !alt(keys) && !ctrl(keys) && !keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight])
}

pub(crate) fn unmodified_no_shift(keys: &ButtonInput<KeyCode>) -> bool {
    unmodified(keys) && !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
}

pub(crate) fn ctrl_only(keys: &ButtonInput<KeyCode>) -> bool {
    ctrl(keys)
        && !alt(keys)
        && !keys.any_pressed([
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
            KeyCode::ShiftLeft,
            KeyCode::ShiftRight,
        ])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FunctionSix {
    SelectSlot,
    TogglePlayback,
    NextPreset,
}

// Both consumers ask the same question. Holding Shift while running
// cannot select a different slot or move the player to a review scene.
pub(super) fn function_six(keys: &ButtonInput<KeyCode>) -> Option<FunctionSix> {
    use KeyCode::*;
    if !keys.just_pressed(F6) || alt(keys) || keys.any_pressed([SuperLeft, SuperRight]) {
        return None;
    }
    match (ctrl(keys), keys.any_pressed([ShiftLeft, ShiftRight])) {
        (false, false) => Some(FunctionSix::SelectSlot),
        (true, false) => Some(FunctionSix::TogglePlayback),
        (true, true) => Some(FunctionSix::NextPreset),
        _ => None,
    }
}

pub(super) fn keyboard(
    keys: &ButtonInput<KeyCode>,
    context: Context,
    drawer: &mut CharacterDrawerState,
    ui: PendingUiIntent,
    anatomy_open: bool,
    stash: &[jianghu_core::CraftedItem],
) -> Sample {
    use KeyCode::*;
    let mut sample = Sample::default();
    let intent = &mut sample.intent;
    match context {
        Context::Blocked => return sample,
        Context::Map => {
            intent.travel_region = ui.travel_region;
            return sample;
        }
        Context::Play | Context::Drawer => {}
    }
    let is_drawer = context == Context::Drawer;
    let pressed = |key| keys.just_pressed(key);
    let plain = unmodified(keys);
    let control = ctrl(keys) && !alt(keys) && !keys.any_pressed([SuperLeft, SuperRight]);
    let load = (control && pressed(KeyL)) || (is_drawer && ui.load_snapshot);
    let save = (plain || load) && pressed(F5) || is_drawer && ui.save_snapshot;
    let cycle = function_six(keys) == Some(FunctionSix::SelectSlot)
        || load && pressed(F6)
        || is_drawer && ui.cycle_save_slot;
    let slot = drawer.save_slot.clamp(1, 3);
    sample.slot = match (save, load, cycle) {
        (false, false, false) => None,
        (true, false, false) => Some(Slot::Save(slot)),
        (false, true, false) => Some(Slot::Load(slot)),
        (false, false, true) => {
            drawer.save_slot = slot % 3 + 1;
            Some(Slot::Selected(drawer.save_slot))
        }
        _ => Some(Slot::Conflict),
    };
    if is_drawer {
        if sample.slot.is_some() {
            return sample;
        }
        let equipped = drawer.tab == DrawerTab::Equipped;
        let selected = u8::try_from(drawer.selected_slot).ok();
        let hotkey = |key| plain && pressed(key);
        *intent = PlayerIntent {
            cycle_uniform: ui.cycle_uniform || hotkey(KeyU),
            cycle_meridian: ui.cycle_meridian || hotkey(KeyB),
            cycle_menpai: ui.cycle_menpai || hotkey(KeyP),
            reforge_slot: ui
                .reforge_slot
                .or(selected.filter(|_| equipped && hotkey(KeyG))),
            ore_forge_slot: ui
                .ore_forge_slot
                .or(selected.filter(|_| equipped && hotkey(KeyO))),
            swap_inlay: ui.swap_inlay,
            fuse_jades: ui.fuse_jades || drawer.tab == DrawerTab::Gems && hotkey(KeyH),
            equip_stash_idx: ui.equip_stash_idx,
            reset_raids: ui.reset_raids,
            travel_region: ui.travel_region,
            cook_recipe: ui.cook_recipe,
            sell_material: ui.sell_material,
            cook_song_dish: ui.cook_song_dish,
            biopic_action: ui.biopic_action,
            ..Default::default()
        };
        if drawer.tab == DrawerTab::Stash
            && (ui.salvage_focused_stash || hotkey(KeyX))
            && ui.equip_stash_idx.is_none()
            && let Some((i, gear)) = stash
                .iter()
                .enumerate()
                .rev()
                .nth(drawer.hovered_row.unwrap_or(drawer.focused_row))
        {
            intent.salvage_stash_idx = u8::try_from(i).ok();
            sample.salvage_target = Some((stash.len(), gear.dna.0));
        }
        return sample;
    }

    let first = |codes: &[KeyCode]| codes.iter().position(|&k| pressed(k)).map(|i| i as u8);
    if control {
        intent.companion_action = first(&[Digit1, Digit2, Digit3]).map(|i| 20 + i);
        intent.banquet_action = pressed(KeyB).then_some(20);
        intent.bounty_action = pressed(KeyJ).then_some(40);
        sample.board_convoy = pressed(KeyV);
        let bare_ctrl_tap = (pressed(ControlLeft) || pressed(ControlRight))
            && keys
                .get_just_pressed()
                .all(|&k| matches!(k, ControlLeft | ControlRight));
        if bare_ctrl_tap {
            intent.climb_drop_pressed = true;
        }
    } else if alt(keys) && !ctrl(keys) && !keys.any_pressed([SuperLeft, SuperRight]) {
        intent.trigger_activity = first(&[
            Digit1,
            Digit2,
            Digit3,
            Digit4,
            Digit5,
            Digit6,
            Digit7,
            Digit8,
            Digit9,
            Digit0,
            Minus,
            Equal,
            BracketLeft,
        ])
        .filter(|&i| i != 12 || !anatomy_open)
        .map(|i| i + 1);
    } else if plain {
        sample.next_order = pressed(KeyG);
        sample.next_region = pressed(KeyN);
        sample.next_activity = pressed(KeyY);
        *intent = PlayerIntent {
            page_delta: i8::from(pressed(KeyE)) - i8::from(pressed(KeyQ)),
            select_slot: first(&[Digit1, Digit2, Digit3, KeyJ, KeyK, KeyL]).map(|i| i % 3),
            cast_menpai_skill: first(&[
                Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, F1, F2, Minus, Equal, Digit0,
            ])
            .or(pressed(KeyZ).then_some(0)),
            jump_pressed: pressed(Space),
            jump_held: keys.pressed(Space),
            climb_drop_pressed: pressed(KeyX),
            dash_pressed: !pressed(F6) && (pressed(ShiftLeft) || pressed(ShiftRight)),
            trigger_ultimate: pressed(KeyF),
            toggle_mount: pressed(KeyR),
            interact_pressed: pressed(KeyV),
            cycle_weapon: pressed(KeyI),
            cycle_uniform: pressed(KeyU),
            cycle_menpai: pressed(KeyP),
            scout_pressed: pressed(F8),
            cycle_weather: pressed(F4),
            cycle_festival: pressed(Backquote),
            culinary_action: pressed(KeyB).then_some(20),
            ..Default::default()
        };
    }
    sample
}

#[derive(Clone, Copy)]
enum Slot {
    Save(u8),
    Load(u8),
    Selected(u8),
    Conflict,
}

impl Slot {
    /// Returns true only after a successful import. Errors leave the live world in place.
    fn apply(self, repo: &Path, sim: &mut SimWorld) -> Result<bool, String> {
        let path = |slot| repo.join(format!("rust/saves/slot_{slot}.json"));
        let gold = [0.96, 0.84, 0.44];
        match self {
            Self::Conflict => return Err("档位操作冲突，请分别操作".to_owned()),
            Self::Selected(n) => sim.push_log(format!("【存档】当前档位 {n}"), gold),
            Self::Save(n) => {
                let dest = path(n);
                if dest.try_exists().map_err(|e| e.to_string())? {
                    // An unreadable or foreign slot may be someone's only copy.
                    let existing = SaveSnapshot::read_from_path(&dest)?;
                    sim.validate_save_snapshot(&existing)?;
                }
                sim.export_world_save_v2().write_to_path(&dest)?;
                sim.push_log(
                    format!(
                        "【已存角色与世界 · 档{n}】{} · 第{}日 {}",
                        sim.active_region.name_zh(),
                        sim.day_count,
                        sim.solar_shichen_zh()
                    ),
                    gold,
                );
            }
            Self::Load(n) => {
                let source = path(n);
                if !source.try_exists().map_err(|e| e.to_string())? {
                    return Err(format!("档{n} 为空，请先按 F5 存盘"));
                }
                let snapshot = SaveSnapshot::read_from_path(&source)?;
                sim.apply_save_snapshot(&snapshot)?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[derive(Default)]
enum NorthPress {
    #[default]
    Free,
    Waiting,
    Pouch,
}

#[derive(Default)]
pub(super) struct InputBuffer {
    y: NorthPress,
    page_tap: i8,
    pending: VecDeque<Sample>,
    pub(super) reply: Option<(String, bool)>,
    held: PlayerIntent,
    captured: bool,
    cancel: bool,
    suppress_trigger: bool,
    suppress_guard: bool,
}

impl InputBuffer {
    // Beyond eight distinct input transitions a stalled client must not accumulate
    // a delayed sequence of attacks or file operations.
    const CAPACITY: usize = 8;

    pub(super) fn has_route_request(&self) -> bool {
        self.pending.iter().any(|sample| {
            sample.intent.interact_pressed
                || sample.intent.cycle_festival
                || sample.intent.travel_region.is_some()
                || sample.next_region
                || sample.board_convoy
        })
    }

    /// A tap selects a slot or turns a page. A chord consumes the tap.
    /// Resolve the two ambiguous releases here, before the fixed-step queue,
    /// so a late modifier never undoes an already-applied action.
    pub(super) fn deck_buttons(
        &mut self,
        pad: Option<&Gamepad>,
        bar: &mut QuickBar,
        intent: &mut PlayerIntent,
        lt: bool,
    ) {
        use GamepadButton::{
            DPadDown, DPadUp, East, LeftTrigger as Lb, North, RightTrigger as Rb, West,
        };
        bar.pouch_held = false;
        bar.shoulder_mod = 0;
        let Some(gp) = pad else {
            self.y = NorthPress::Free;
            self.page_tap = 0;
            return;
        };
        let edge = |b| gp.just_pressed(b);
        let held = |b| gp.pressed(b) || edge(b);
        let (lb, rb) = (held(Lb), held(Rb));
        if edge(North) {
            self.y = NorthPress::Waiting;
        }
        let chord = matches!(self.y, NorthPress::Waiting | NorthPress::Pouch);
        let using_pouch = chord && (edge(DPadUp) || edge(DPadDown));
        if using_pouch {
            self.y = NorthPress::Pouch;
        }
        let release = gp.just_released(North);
        let choose =
            matches!(self.y, NorthPress::Waiting) && (release || lb || rb || intent.trigger_held);
        let slot = if edge(West) {
            Some(0)
        } else if choose {
            Some(1)
        } else if edge(East) {
            Some(2)
        } else {
            None
        };
        if slot.is_some() || lb && rb {
            self.y = NorthPress::Free;
        }
        bar.pouch_held = lt || using_pouch || !release && !matches!(self.y, NorthPress::Free);
        if release {
            self.y = NorthPress::Free;
        }

        if lb && rb {
            intent.trigger_ultimate |= edge(Lb) || edge(Rb);
            self.page_tap = 0;
            return;
        }
        bar.shoulder_mod = if lb {
            1
        } else if rb {
            2
        } else {
            0
        };
        if let Some(i) = slot {
            if lb || rb {
                intent.select_page_and_slot = Some((if lb { 2 } else { 1 }, i));
            } else {
                intent.select_slot = Some(i);
            }
            self.page_tap = 0;
            return;
        }
        if edge(Lb) || edge(Rb) {
            self.page_tap = if lb { -1 } else { 1 };
        }
        if self.page_tap != 0 && gp.just_released(if self.page_tap < 0 { Lb } else { Rb }) {
            intent.page_delta += std::mem::take(&mut self.page_tap);
            bar.shoulder_mod = 0;
        }
    }

    pub(super) fn sample(&mut self, mut input: Sample, context: Context, hud_click: bool) -> bool {
        let captured = context != Context::Play;
        if captured && !self.captured {
            // A UI takeover cancels unsent gameplay, including a pending trigger release.
            // Keep explicit slot requests sampled on a prior zero-tick frame.
            self.pending.retain_mut(|pending| {
                let slot = pending.slot;
                *pending = Sample {
                    slot,
                    ..Sample::default()
                };
                slot.is_some()
            });
            self.cancel = true;
        }
        self.captured = captured;
        let intent = &mut input.intent;
        self.suppress_trigger =
            intent.trigger_held && (captured || hud_click || self.suppress_trigger);
        self.suppress_guard = intent.guard_held && (captured || self.suppress_guard);
        intent.trigger_held &= !self.suppress_trigger;
        intent.guard_held &= !self.suppress_guard;
        let held = intent.held_only();
        let transition = self.held.trigger_held != held.trigger_held
            || self.held.guard_held != held.guard_held
            || self.held.jump_held != held.jump_held;
        self.held = held;
        // Bevy can deliver both edges during one render update. Preserve a tap for
        // exactly one tick without extending it into the remaining catch-up ticks.
        if !captured {
            intent.trigger_held |= input.trigger_pressed && !self.suppress_trigger && !hud_click;
            intent.guard_held |= input.guard_pressed && !self.suppress_guard;
        }
        if *intent != held
            || transition
            || input.next_order
            || input.next_region
            || input.next_activity
            || input.board_convoy
            || input.slot.is_some()
        {
            if self.pending.len() == Self::CAPACITY {
                return false;
            }
            self.pending.push_back(input);
        }
        true
    }

    pub(super) fn step(&mut self, sim: &mut SimWorld, repo: &Path) {
        let cancel_charge = std::mem::take(&mut self.cancel);
        let mut intent = self.held;
        if let Some(front) = self.pending.front() {
            intent = front.resolve(sim);
            if sim.hitstop_ticks > 0 && !intent.breaks_hitstop() {
                // A frozen tick cannot acknowledge this edge. A cancel still takes effect.
                sim.step(PlayerIntent {
                    cancel_charge,
                    ..Default::default()
                });
                return;
            }
            if let Some(slot) = self.pending.pop_front().and_then(|s| s.slot) {
                let outcome = slot.apply(repo, sim);
                let failed = outcome.is_err();
                match outcome {
                    Ok(true) => {
                        self.pending.clear();
                        self.held = PlayerIntent::default();
                        intent = PlayerIntent {
                            cancel_charge: true,
                            ..Default::default()
                        };
                    }
                    Ok(false) => {}
                    Err(err) => sim.push_log(format!("【存档未更改】{err}"), [0.98, 0.44, 0.34]),
                }
                // All slot paths log their result before the next fixed step.
                self.reply = sim.log.back().map(|e| (e.text.clone(), failed));
            }
        }
        intent.cancel_charge |= cancel_charge;
        sim.step(intent);
    }
}
