use std::ops::Range;

use gpui::{Bounds, LayoutDirection, Pixels, Styled, TextAlign};
use icu_locale::{Direction, LanguageIdentifier, LocaleDirectionality};
use unicode_bidi::get_base_direction;
use unicode_bidi::BidiInfo;

use crate::strings::Strings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextDirection {
    LeftToRight,
    RightToLeft,
}

impl TextDirection {
    pub fn translated(strings: &Strings) -> Self {
        strings.direction()
    }

    /// The direction that the language of the shipped translation `tag` reads in.
    pub(crate) fn of_language(tag: &str) -> Self {
        let language: LanguageIdentifier =
            tag.parse().expect("shipped translation has a language identifier");
        match LocaleDirectionality::new_extended().get(&language) {
            Some(Direction::LeftToRight) => Self::LeftToRight,
            Some(Direction::RightToLeft) => Self::RightToLeft,
            direction => panic!("the shipped translation {tag} reads in {direction:?}"),
        }
    }

    /// The direction of the first strong letter of `line` outside isolates, and left to right
    /// when it has none.
    pub fn of_line(line: &str) -> Self {
        match get_base_direction(line) {
            unicode_bidi::Direction::Rtl => Self::RightToLeft,
            unicode_bidi::Direction::Ltr | unicode_bidi::Direction::Mixed => Self::LeftToRight,
        }
    }

    pub fn is_rtl(self) -> bool {
        self == Self::RightToLeft
    }

    /// The side that rows, columns and grids start at in this direction.
    pub fn layout_direction(self) -> LayoutDirection {
        match self {
            Self::LeftToRight => LayoutDirection::LeftToRight,
            Self::RightToLeft => LayoutDirection::RightToLeft,
        }
    }

    /// The alignment at the side where the text starts.
    pub fn text_start(self) -> TextAlign {
        self.layout_direction().text_start()
    }

    /// The alignment at the side where the text ends.
    pub fn text_end(self) -> TextAlign {
        match self {
            Self::LeftToRight => TextAlign::Right,
            Self::RightToLeft => TextAlign::Left,
        }
    }

    /// Pads the side the text starts at by `leading` and the side it ends at by
    /// `trailing`.
    #[expect(
        clippy::disallowed_methods,
        reason = "this method turns the reading direction into a side of the screen"
    )]
    pub fn pad<E: Styled>(self, view: E, leading: Pixels, trailing: Pixels) -> E {
        match self {
            Self::LeftToRight => view.pl(leading).pr(trailing),
            Self::RightToLeft => view.pr(leading).pl(trailing),
        }
    }

    /// Gives `view` a margin of `leading` on the side the text starts at and one of `trailing`
    /// on the side it ends at.
    #[expect(
        clippy::disallowed_methods,
        reason = "this method turns the reading direction into a side of the screen"
    )]
    pub fn margin<E: Styled>(self, view: E, leading: Pixels, trailing: Pixels) -> E {
        match self {
            Self::LeftToRight => view.ml(leading).mr(trailing),
            Self::RightToLeft => view.mr(leading).ml(trailing),
        }
    }

    /// Gives the side the text starts at a margin that takes the free room of the row.
    #[expect(
        clippy::disallowed_methods,
        reason = "this method turns the reading direction into a side of the screen"
    )]
    pub fn margin_leading_auto<E: Styled>(self, view: E) -> E {
        match self {
            Self::LeftToRight => view.ml_auto(),
            Self::RightToLeft => view.mr_auto(),
        }
    }

    /// Gives the side the text starts at a border 1 px wide.
    #[expect(
        clippy::disallowed_methods,
        reason = "this method turns the reading direction into a side of the screen"
    )]
    pub fn border_leading<E: Styled>(self, view: E) -> E {
        match self {
            Self::LeftToRight => view.border_l_1(),
            Self::RightToLeft => view.border_r_1(),
        }
    }

    /// Places `view`, which has an absolute position, `inset` in from the side the text starts at.
    #[expect(
        clippy::disallowed_methods,
        reason = "this method turns the reading direction into a side of the screen"
    )]
    pub fn inset_leading<E: Styled>(self, view: E, inset: Pixels) -> E {
        match self {
            Self::LeftToRight => view.left(inset),
            Self::RightToLeft => view.right(inset),
        }
    }

    /// Places `view`, which has an absolute position, `inset` in from the side the text ends at.
    #[expect(
        clippy::disallowed_methods,
        reason = "this method turns the reading direction into a side of the screen"
    )]
    pub fn inset_trailing<E: Styled>(self, view: E, inset: Pixels) -> E {
        match self {
            Self::LeftToRight => view.right(inset),
            Self::RightToLeft => view.left(inset),
        }
    }

    /// The left edge of a part `wide` that starts `leading` in from the side the text starts
    /// at, in a space `space` wide, for a part whose place a view computes.
    pub fn left_edge(self, leading: Pixels, wide: Pixels, space: Pixels) -> Pixels {
        match self {
            Self::LeftToRight => leading,
            Self::RightToLeft => space - leading - wide,
        }
    }

    /// The left edge of a box `width` wide that ends `inset` inside the side of `within` where
    /// the text ends.
    pub fn left_from_trailing(
        self,
        within: Bounds<Pixels>,
        inset: Pixels,
        width: Pixels,
    ) -> Pixels {
        match self {
            Self::LeftToRight => within.right() - inset - width,
            Self::RightToLeft => within.left() + inset,
        }
    }

    /// How far inside the side of `within` where the text ends `part` ends.
    pub fn trailing_inset(self, part: Bounds<Pixels>, within: Bounds<Pixels>) -> Pixels {
        match self {
            Self::LeftToRight => within.right() - part.right(),
            Self::RightToLeft => part.left() - within.left(),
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
