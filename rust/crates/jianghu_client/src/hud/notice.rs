use bevy::prelude::Resource;

/// Slot operations can finish behind a drawer. Start their display
/// clock only while the player can see the message. Keep successive
/// replies in order even when three fixed steps share one frame.
#[derive(Resource, Default)]
pub(crate) struct Feedback {
    lines: std::collections::VecDeque<(String, bool)>,
    remaining: u64,
    last_tick: Option<u64>,
}

impl Feedback {
    pub(crate) fn post(&mut self, line: (String, bool)) {
        if self.lines.len() >= 8 {
            self.lines.pop_front();
            self.remaining = 0;
        }
        self.lines.push_back(line);
    }
    pub(super) fn display(&mut self, tick: u64, visible: bool) -> Option<&(String, bool)> {
        if !visible || self.lines.is_empty() {
            self.last_tick = None;
            return None;
        }
        let elapsed = self
            .last_tick
            .replace(tick)
            .map_or(0, |t| tick.saturating_sub(t));
        if self.remaining == 0 {
            self.remaining = 216;
        } else {
            self.remaining = self.remaining.saturating_sub(elapsed);
            if self.remaining == 0 {
                self.lines.pop_front();
                if self.lines.is_empty() {
                    self.last_tick = None;
                    return None;
                }
                self.remaining = 216;
            }
        }
        self.lines.front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_save_results_survive_the_drawer_and_match_step_order() {
        let mut f = Feedback::default();
        f.post(("saved".into(), false));
        f.post(("rejected".into(), true));
        assert_eq!(f.display(1200, false), None);
        for t in [2100, 2100, 2199] {
            assert_eq!(f.display(t, true), Some(&("saved".to_string(), false)));
        }
        assert_eq!(f.display(2200, false), None);
        assert_eq!(f.display(3200, true), Some(&("saved".into(), false)));
        assert_eq!(f.display(3317, true), Some(&("rejected".into(), true)));
        assert_eq!(f.display(3533, true), None);
    }
}
