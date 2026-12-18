//! M41 Internationalization & Dual-Tier Typography Locale (`jianghu_core::i18n`).
//!
//! Balances historical Northern Song literary authenticity (Songti display calligraphy) with
//! modern readability and international accessibility (`ZH` / `Bilingual` / `EN`, toggleable live
//! via `F11` or the Art-Scroll menu).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum UiLocale {
    /// Default In-Game Display Locale: idiomatic Northern Song Chinese (`中文`).
    #[default]
    Zh = 0,
    /// Bilingual mode (`EN · 中`), toggleable live via `[F11]` or `[O]`.
    Bilingual = 1,
    /// English-only mode (`EN`), toggleable live via `[F11]` or `[O]`.
    En = 2,
}

impl UiLocale {
    pub const fn next(self) -> Self {
        match self {
            Self::Bilingual => Self::En,
            Self::En => Self::Zh,
            Self::Zh => Self::Bilingual,
        }
    }

    pub const fn badge(self) -> &'static str {
        match self {
            Self::Zh => "中",
            Self::Bilingual => "EN/中",
            Self::En => "EN",
        }
    }

    #[inline]
    pub fn pick(self, zh: &str, en: &str) -> String {
        match self {
            Self::Zh => zh.to_owned(),
            Self::En => en.to_owned(),
            Self::Bilingual => format!("{en} · {zh}"),
        }
    }

    #[inline]
    pub const fn pick_static(self, zh: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Zh => zh,
            Self::En | Self::Bilingual => en,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_cycles_cleanly_between_zh_bilingual_and_en() {
        assert_eq!(UiLocale::default(), UiLocale::Zh);
        assert_eq!(UiLocale::Zh.next(), UiLocale::Bilingual);
        assert_eq!(UiLocale::Bilingual.next(), UiLocale::En);
        assert_eq!(UiLocale::En.next(), UiLocale::Zh);
        assert_eq!(UiLocale::Zh.pick("味圣行纪", "Culinary Legend"), "味圣行纪");
        assert_eq!(
            UiLocale::Bilingual.pick("味圣行纪", "Culinary Legend"),
            "Culinary Legend · 味圣行纪"
        );
        assert_eq!(
            UiLocale::En.pick("味圣行纪", "Culinary Legend"),
            "Culinary Legend"
        );
        assert_eq!(
            UiLocale::Zh.pick_static("驿马速达", "Fast Travel"),
            "驿马速达"
        );
        assert_eq!(
            UiLocale::Bilingual.pick_static("驿马速达", "Fast Travel"),
            "Fast Travel"
        );
    }
}
