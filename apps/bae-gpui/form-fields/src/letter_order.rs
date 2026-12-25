//! The letters of one row of a field in the order they show, and where the caret of each offset
//! is among them. A letter is what one step of the caret passes: a grapheme, a password's dot or
//! a chip. The order comes from the text and the direction of its line, by Unicode's
//! bidirectional algorithm, since GPUI's laid out line states no direction.

use std::ops::Range;

use bae_gpui_bae_kit::text_direction::TextDirection;
use unicode_bidi::{
    bidi_class, get_base_direction, BidiClass, BidiInfo, Direction, Level, LTR_LEVEL, RTL_LEVEL,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::chips::chip_index;

/// The direction the typed value of a field without chips reads in: that of its first strong
/// letter, and from left to right when it has none.
pub(crate) fn line_direction(line: &str) -> TextDirection {
    match get_base_direction(line) {
        Direction::Rtl => TextDirection::RightToLeft,
        Direction::Ltr | Direction::Mixed => TextDirection::LeftToRight,
    }
}

/// The level of a line that reads in `direction`.
fn line_level(direction: TextDirection) -> Level {
    match direction {
        TextDirection::LeftToRight => LTR_LEVEL,
        TextDirection::RightToLeft => RTL_LEVEL,
    }
}

/// Whether `class` is that of a mark that opens or closes an embedding, an override or an
/// isolate.
fn opens_or_closes_a_direction(class: BidiClass) -> bool {
    matches!(
        class,
        BidiClass::LRE
            | BidiClass::RLE
            | BidiClass::LRO
            | BidiClass::RLO
            | BidiClass::PDF
            | BidiClass::LRI
            | BidiClass::RLI
            | BidiClass::FSI
            | BidiClass::PDI
    )
}

fn shows_nothing(character: char) -> bool {
    let class = bidi_class(character);
    matches!(character, '\u{61C}' | '\u{200E}' | '\u{200F}')
        || class == BidiClass::BN
        || opens_or_closes_a_direction(class)
}

/// `line` as a field reads it inside the marks of one direction: a character that would take the
/// paragraph's level, or end that isolate or nest another in it, has a stand-in of the same
/// length in bytes. A separator shows as a space, and a mark that opens or closes an embedding,
/// an override or an isolate as a zero width space.
fn within_marks(line: &str) -> String {
    line.chars()
        .map(|character| match bidi_class(character) {
            BidiClass::B | BidiClass::S => match character.len_utf8() {
                1 => ' ',
                2 => '\u{A0}',
                _ => '\u{2002}',
            },
            class if opens_or_closes_a_direction(class) => '\u{200B}',
            _ => character,
        })
        .collect()
}

/// A line of text as a field has GPUI shape it, so that each platform lays it out in the
/// direction of the line.
pub(crate) struct DirectedText {
    pub(crate) text: String,
    /// The bytes of `text` before the line's own.
    pub(crate) skip: usize,
}

impl DirectedText {
    /// `line`, which reads in `direction`, as GPUI lays it out in that direction. GPUI reads a
    /// text in the direction of its first strong letter, so a line that reads in another, as a
    /// line with chips can, goes between the marks of its direction.
    pub(crate) fn new(line: &str, direction: TextDirection) -> Self {
        if !direction.is_rtl() && !BidiInfo::new(line, Some(LTR_LEVEL)).has_rtl() {
            return Self { text: line.to_owned(), skip: 0 };
        }
        let text = within_marks(line);
        if line_direction(&text) == direction {
            return Self { text, skip: 0 };
        }
        // The bytes of the opening mark that `TextDirection::line` puts before a text.
        let isolate = direction.line("").trim_end_matches('\u{2069}').len();
        let text = direction.line(&direction.ended(&text));
        Self { text, skip: isolate }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Letter {
    /// The letter's bytes in the field's text.
    pub(crate) bytes: Range<usize>,
    /// The bidi level it shows at. An odd level reads from right to left.
    pub(crate) level: u8,
    /// Whether it shows anything. A mark of direction, a zero width space and their like don't.
    pub(crate) visible: bool,
}

#[derive(Clone)]
pub(crate) struct LetterOrder {
    direction: TextDirection,
    /// The level of the line's own letters.
    level: u8,
    /// From left to right.
    letters: Vec<Letter>,
    /// Each caret stop in the order of the text, with the edge its caret is at. Edge `n` is the
    /// left of the letter `n` of `letters`, and the last edge is the right of the last letter.
    stops: Vec<(usize, usize)>,
}

/// Letters in the order of the text, before their caret stops are placed.
struct Stretch {
    logical: Vec<Letter>,
    /// Where each letter from left to right is in `logical`.
    visual: Vec<usize>,
}

impl Stretch {
    /// Typed text that starts at `start` of the field's text, in a line that reads in
    /// `direction`. Each of its letters is at the line's level or above it.
    fn typed(text: &str, start: usize, direction: TextDirection) -> Self {
        let line = within_marks(text);
        let info = BidiInfo::new(&line, Some(line_level(direction)));
        let mut levels = info.levels.clone();
        for paragraph in &info.paragraphs {
            let of_line = info.reordered_levels(paragraph, paragraph.range.clone());
            levels[paragraph.range.clone()].copy_from_slice(&of_line[paragraph.range.clone()]);
        }
        let (logical, shown): (Vec<_>, Vec<_>) = text
            .grapheme_indices(true)
            .map(|(at, grapheme)| {
                let bytes = start + at..start + at + grapheme.len();
                let visible = !grapheme.chars().all(shows_nothing);
                (Letter { bytes, level: levels[at].number(), visible }, levels[at])
            })
            .unzip();
        Self { logical, visual: BidiInfo::reorder_visual(&shown) }
    }

    /// Letters that are each at the level of a line that reads in `direction`.
    fn level_run(bytes: impl IntoIterator<Item = Range<usize>>, direction: TextDirection) -> Self {
        let level = line_level(direction).number();
        let logical = bytes
            .into_iter()
            .map(|bytes| Letter { bytes, level, visible: true })
            .collect::<Vec<_>>();
        let mut visual = (0..logical.len()).collect::<Vec<_>>();
        if direction.is_rtl() {
            visual.reverse();
        }
        Self { logical, visual }
    }

    /// Puts `next`, which follows in the text, where a line that reads in `direction` goes on:
    /// on the right, or on the left.
    fn push(&mut self, next: Self, direction: TextDirection) {
        let before = self.logical.len();
        self.logical.extend(next.logical);
        let at = if direction.is_rtl() { 0 } else { self.visual.len() };
        self.visual.splice(at..at, next.visual.into_iter().map(|index| before + index));
    }
}

impl LetterOrder {
    /// A line of typed text that starts at `start` of the field's text.
    pub(crate) fn line(text: &str, start: usize, direction: TextDirection) -> Self {
        let letters = Stretch::typed(text, start, direction);
        Self::place(letters, line_level(direction).number(), start, direction)
    }

    /// A line of a field with chips, which reads in `direction`, the translation's, as the
    /// field places its chips.
    pub(crate) fn chip_line(text: &str, start: usize, direction: TextDirection) -> Self {
        let mut letters = Stretch::level_run([], direction);
        let mut typed_from = 0;
        for (at, character) in text.char_indices() {
            if chip_index(character).is_none() {
                continue;
            }
            let typed = Stretch::typed(&text[typed_from..at], start + typed_from, direction);
            letters.push(typed, direction);
            typed_from = at + character.len_utf8();
            let chip = std::iter::once(start + at..start + typed_from);
            letters.push(Stretch::level_run(chip, direction), direction);
        }
        let typed = Stretch::typed(&text[typed_from..], start + typed_from, direction);
        letters.push(typed, direction);
        Self::place(letters, line_level(direction).number(), start, direction)
    }

    /// The dots of a password, which start where a line that reads in `direction` does.
    pub(crate) fn dots(text: &str, direction: TextDirection) -> Self {
        let letters = Stretch::level_run(
            text.grapheme_indices(true).map(|(at, grapheme)| at..at + grapheme.len()),
            direction,
        );
        Self::place(letters, line_level(direction).number(), 0, direction)
    }

    /// Puts the caret of each offset beside one of its two neighbours in the text: on the near
    /// side of the letter after it, unless the letter before it is nearer the line's own level,
    /// and then on the far side of that one. The row's start and end are neighbours at the
    /// line's own level, at the row's outer edges.
    fn place(letters: Stretch, level: u8, start: usize, direction: TextDirection) -> Self {
        let Stretch { logical, visual } = letters;
        let count = logical.len();
        let mut shown_at = vec![0; count];
        for (shown, &index) in visual.iter().enumerate() {
            shown_at[index] = shown;
        }
        let (start_edge, end_edge) = if direction.is_rtl() { (count, 0) } else { (0, count) };
        let rtl = |index: usize| logical[index].level % 2 == 1;
        let stops = (0..=count)
            .map(|next| {
                let previous = next.checked_sub(1);
                let level_at = |index: Option<usize>| {
                    index.and_then(|index| logical.get(index)).map_or(level, |letter| letter.level)
                };
                let edge = if level_at(previous) < level_at(Some(next)) {
                    previous.map_or(start_edge, |index| shown_at[index] + usize::from(!rtl(index)))
                } else if next == count {
                    end_edge
                } else {
                    shown_at[next] + usize::from(rtl(next))
                };
                let offset = match logical.get(next) {
                    Some(letter) => letter.bytes.start,
                    None => logical.last().map_or(start, |letter| letter.bytes.end),
                };
                (offset, edge)
            })
            .collect();
        let letters = visual.into_iter().map(|index| logical[index].clone()).collect();
        Self { direction, level, letters, stops }
    }

    pub(crate) fn direction(&self) -> TextDirection {
        self.direction
    }

    /// The level of the line's own letters.
    pub(crate) fn level(&self) -> u8 {
        self.level
    }

    /// The letters from left to right.
    pub(crate) fn letters(&self) -> &[Letter] {
        &self.letters
    }

    /// The edge of the caret at `offset`. An offset inside a letter is at the edge of the next
    /// caret stop.
    pub(crate) fn edge_of(&self, offset: usize) -> usize {
        let next = self.stops.partition_point(|(stop, _)| *stop < offset);
        self.stops[next.min(self.stops.len() - 1)].1
    }

    /// The offset whose caret is at the next edge on the right of that of `offset`, or on its
    /// left. None past the row's last edge on that side.
    pub(crate) fn beside(&self, offset: usize, right: bool) -> Option<usize> {
        let from = self.edge_of(offset);
        let stops = self.stops.iter();
        let nearest = if right {
            stops.filter(|(_, edge)| *edge > from).min_by_key(|(_, edge)| *edge)
        } else {
            stops.filter(|(_, edge)| *edge < from).max_by_key(|(_, edge)| *edge)
        };
        nearest.map(|(offset, _)| *offset)
    }

    /// The offset whose edge `distance` finds nearest.
    pub(crate) fn nearest<D: PartialOrd>(&self, distance: impl Fn(usize) -> D) -> usize {
        let mut stops = self.stops.iter();
        let mut nearest = stops.next().expect("a row has a caret stop");
        for stop in stops {
            if distance(stop.1) < distance(nearest.1) {
                nearest = stop;
            }
        }
        nearest.0
    }
}

#[cfg(test)]
#[path = "letter_order_tests.rs"]
mod tests;
