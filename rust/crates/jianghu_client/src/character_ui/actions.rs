//! A button's text and its pending request come from the same action.

use super::PendingUiIntent;
use bevy::prelude::Component;
use jianghu_core::UiLocale;

pub(crate) fn slot_shortcuts(locale: UiLocale) -> &'static str {
    match locale {
        UiLocale::Zh => "F5 保存世界 · F6 换档 · Ctrl+L 读档",
        UiLocale::Bilingual => "F5 存世界 Save · F6 档 Slot · Ctrl+L 读 Load",
        UiLocale::En => "F5 Save world · F6 Slot · Ctrl+L Load",
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerActionBtn {
    Locale,
    Slot,
    Save,
    Load,
    ResetRaids,
    Uniform,
    Meridian,
    Reforge,
    Fuse,
    Forge,
    School,
}

impl DrawerActionBtn {
    pub(super) const HEADER: [Self; 5] = [
        Self::Locale,
        Self::Slot,
        Self::Save,
        Self::Load,
        Self::ResetRaids,
    ];
    pub(super) const EQUIPMENT: [Self; 6] = [
        Self::Uniform,
        Self::Meridian,
        Self::Reforge,
        Self::Fuse,
        Self::Forge,
        Self::School,
    ];

    pub(super) fn request(self, pending: &mut PendingUiIntent, selected: usize) {
        match self {
            Self::Locale => pending.cycle_locale = true,
            Self::Slot => pending.cycle_save_slot = true,
            Self::Save => pending.save_snapshot = true,
            Self::Load => pending.load_snapshot = true,
            Self::ResetRaids => pending.reset_raids = true,
            Self::Uniform => pending.cycle_uniform = true,
            Self::Meridian => pending.cycle_meridian = true,
            Self::Reforge => pending.reforge_slot = u8::try_from(selected).ok(),
            Self::Fuse => pending.fuse_jades = true,
            Self::Forge => pending.ore_forge_slot = u8::try_from(selected).ok(),
            Self::School => pending.cycle_menpai = true,
        }
    }

    fn caption(self, locale: UiLocale, slot: u8) -> &'static str {
        let (zh, en) = match self {
            Self::Locale => return locale.badge(),
            Self::Slot => match slot {
                2 => ("档二", "Slot 2"),
                3 => ("档三", "Slot 3"),
                _ => ("档一", "Slot 1"),
            },
            Self::Save => ("保存", "Save"),
            Self::Load => ("读档", "Load"),
            Self::ResetRaids => ("重置秘境", "Reset raids"),
            Self::Uniform => ("U · 易装换袍", "U · Outfit"),
            Self::Meridian => ("B · 经脉调息", "B · Meridian"),
            Self::Reforge => ("装备 G · 重铸", "G · Reforge"),
            Self::Fuse => ("灵玉 H · 合玉", "H · Fuse"),
            Self::Forge => ("装备 O · 锻兵", "O · Forge"),
            Self::School => ("P · 切换门派", "P · School"),
        };
        if locale == UiLocale::En { en } else { zh }
    }
}

#[derive(Component, Clone, Copy)]
pub enum DrawerLabel {
    Title,
    Shortcuts,
    Action(DrawerActionBtn),
}

impl DrawerLabel {
    pub(super) fn text(self, locale: UiLocale, slot: u8) -> &'static str {
        match self {
            Self::Title => match locale {
                UiLocale::Zh => "侠客行卷 · 人物与秘藏",
                UiLocale::Bilingual => "侠客行卷 · Hero & Codex Scroll",
                UiLocale::En => "Jianghu Art-Scroll · Hero & Codex",
            },
            Self::Shortcuts => slot_shortcuts(locale),
            Self::Action(action) => action.caption(locale, slot),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_explains_world_saves_and_distinguishes_slots_from_raid_reset() {
        use DrawerActionBtn::*;
        for locale in [UiLocale::Zh, UiLocale::Bilingual, UiLocale::En] {
            let line = DrawerLabel::Shortcuts.text(locale, 1);
            for key in ["F5", "F6", "Ctrl+L"] {
                assert_eq!(line.matches(key).count(), 1);
            }
            assert!(line.contains(if locale == UiLocale::En {
                "world"
            } else {
                "世界"
            }));
            let captions = DrawerActionBtn::HEADER.map(|action| action.caption(locale, 1));
            for (i, caption) in captions.iter().enumerate() {
                assert!(!caption.is_empty() && !captions[..i].contains(caption));
            }
            assert_ne!(Slot.caption(locale, 1), Slot.caption(locale, 2));
            assert_ne!(Slot.caption(locale, 2), Slot.caption(locale, 3));
        }
        assert_eq!(Save.caption(UiLocale::En, 1), "Save");
        assert_eq!(Load.caption(UiLocale::En, 1), "Load");
        assert_eq!(ResetRaids.caption(UiLocale::En, 1), "Reset raids");
    }
}
