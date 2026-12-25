use std::ops::Range;

use gpui::{Pixels, Styled};
use icu_locale::{Direction, LanguageIdentifier, LocaleDirectionality};
use unicode_bidi::BidiInfo;

use crate::strings::Strings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextDirection {
    LeftToRight,
    RightToLeft,
}

impl TextDirection {
    pub fn translated(strings: &Strings) -> Self {
        let language: LanguageIdentifier = strings
            .locales()
            .translation()
            .parse()
            .expect("shipped translation has a language identifier");
        match LocaleDirectionality::new_extended().get(&language) {
            Some(Direction::RightToLeft) => Self::RightToLeft,
            _ => Self::LeftToRight,
        }
    }

    pub fn is_rtl(self) -> bool {
        self == Self::RightToLeft
    }

    /// Pads the side the text starts at by `leading` and the side it ends at by
    /// `trailing`.
    pub fn pad<E: Styled>(self, view: E, leading: Pixels, trailing: Pixels) -> E {
        match self {
            Self::LeftToRight => view.pl(leading).pr(trailing),
            Self::RightToLeft => view.pr(leading).pl(trailing),
        }
    }

    /// `text` before a strong mark of this direction, which keeps a space or a comma at its
    /// end on the side where the line ends.
    pub fn ended(self, text: &str) -> String {
        let strong = match self {
            Self::LeftToRight => '\u{200E}',
            Self::RightToLeft => '\u{200F}',
        };
        format!("{text}{strong}")
    }

    pub fn line(self, text: &str) -> String {
        let isolate = match self {
            Self::LeftToRight => '\u{2066}',
            Self::RightToLeft => '\u{2067}',
        };
        format!("{isolate}{text}\u{2069}")
    }

    /// The `runs` of a sentence, each its words and whether they are a name, as one text, with the
    /// bytes of each name in it. In a right to left translation, or when the words have a right to
    /// left letter, each name keeps its own direction and the sentence takes this one. Another
    /// sentence stays as it is, since the marks can change a line's font and baseline.
    pub fn sentence(self, runs: &[(&str, bool)]) -> (String, Vec<Range<usize>>) {
        // Each isolate mark has this many bytes.
        const MARK: usize = '\u{2068}'.len_utf8();
        let marked =
            self.is_rtl() || runs.iter().any(|(words, _)| BidiInfo::new(words, None).has_rtl());
        let mut text = String::new();
        let mut names = Vec::new();
        for &(words, is_name) in runs {
            if !is_name {
                text.push_str(words);
                continue;
            }
            // The line's mark goes before the sentence, and the name's before the name.
            let start = text.len() + if marked { 2 * MARK } else { 0 };
            names.push(start..start + words.len());
            if marked {
                text.push_str(&Self::interpolated(words));
            } else {
                text.push_str(words);
            }
        }
        (if marked { self.line(&text) } else { text }, names)
    }

    pub fn interpolated(text: &str) -> String {
        format!("\u{2068}{text}\u{2069}")
    }

    /// `text` without the marks that [`Self::line`] and [`Self::interpolated`] add.
    pub fn without_isolates(text: &str) -> String {
        text.chars().filter(|mark| !matches!(mark, '\u{2066}'..='\u{2069}')).collect()
    }

    pub fn forward_symbol(self) -> &'static str {
        match self {
            Self::LeftToRight => "chevron_right.svg",
            Self::RightToLeft => "chevron_left.svg",
        }
    }

    pub fn back_symbol(self) -> &'static str {
        match self {
            Self::LeftToRight => "chevron_left.svg",
            Self::RightToLeft => "chevron_right.svg",
        }
    }
}
