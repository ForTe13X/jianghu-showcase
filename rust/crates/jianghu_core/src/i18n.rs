//! M41 Internationalization & Dual-Tier Typography Locale (`jianghu_core::i18n`).
//!
//! Balances historical Northern Song literary authenticity (Songti display calligraphy) with
//! modern readability and international accessibility (`ZH` / `Bilingual` / `EN`, toggleable live
//! via `F11` or the Art-Scroll menu).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum UiLocale {
    #[default]
    Zh = 0,
    Bilingual = 1,
    En = 2,
}

impl UiLocale {
    pub const fn next(self) -> Self {
        match self {
            Self::Zh => Self::Bilingual,
            Self::Bilingual => Self::En,
            Self::En => Self::Zh,
        }
    }

    pub const fn badge(self) -> &'static str {
        match self {
            Self::Zh => "中",
            Self::Bilingual => "中/EN",
            Self::En => "EN",
        }
    }

    #[inline]
    pub fn pick(self, zh: &str, en: &str) -> String {
        match self {
            Self::Zh => zh.to_owned(),
            Self::En => en.to_owned(),
            Self::Bilingual => format!("{zh} · {en}"),
        }
    }

    #[inline]
    pub const fn pick_static(self, zh: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Zh | Self::Bilingual => zh,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_cycles_cleanly_between_zh_bilingual_and_en() {
        assert_eq!(UiLocale::Zh.next(), UiLocale::Bilingual);
        assert_eq!(UiLocale::Bilingual.next(), UiLocale::En);
        assert_eq!(UiLocale::En.next(), UiLocale::Zh);
        assert_eq!(
            UiLocale::Bilingual.pick("味圣行纪", "Culinary Legend"),
            "味圣行纪 · Culinary Legend"
        );
    }
}
