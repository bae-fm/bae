//! A line of a field's text as GPUI lays it out, and the places of its letters.

use std::ops::Range;

use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::shaped_line;
use gpui::{px, Font, Hsla, Pixels, ShapedLine, SharedString, Window};

use crate::letter_order::{DirectedText, Letter, LetterOrder};

/// A line of text that GPUI shaped in the direction the line reads in.
pub(crate) struct FieldLine {
    pub(crate) line: ShapedLine,
    /// The bytes of the shaped text before the line's own.
    pub(crate) skip: usize,
}

impl FieldLine {
    pub(crate) fn shape(
        text: &str,
        direction: TextDirection,
        font: Font,
        size: Pixels,
        color: Hsla,
        window: &Window,
    ) -> Self {
        let directed = DirectedText::new(text, direction);
        let line = shaped_line(SharedString::from(directed.text), font, size, color, window);
        Self { line, skip: directed.skip }
    }

    /// The left edge of each of `letters`, which are from left to right, and the right edge of
    /// the last one. The line's text starts at `start` of the offsets of `letters`.
    ///
    /// A letter that shows nothing takes no width, wherever its glyph is: in a word that reads
    /// from right to left, the Linux shaper can put such a glyph at another letter's place.
    pub(crate) fn edges(&self, letters: &[Letter], start: usize) -> Vec<Pixels> {
        let visible = letters.iter().filter(|letter| letter.visible).collect::<Vec<_>>();
        let of_visible = self.glyph_edges(&visible, start);
        // Each edge is where the first visible letter on its right starts.
        let mut before = 0;
        letters
            .iter()
            .map(|letter| {
                let edge = of_visible[before];
                before += usize::from(letter.visible);
                edge
            })
            .chain([self.line.width()])
            .collect()
    }

    /// The edges of `letters`, each of which has a box in the line, as its glyphs give them.
    fn glyph_edges(&self, letters: &[&Letter], start: usize) -> Vec<Pixels> {
        let mut in_text = (0..letters.len()).collect::<Vec<_>>();
        in_text.sort_unstable_by_key(|&shown| letters[shown].bytes.start);
        // Where each letter's own glyphs start.
        let mut own: Vec<Option<Pixels>> = vec![None; letters.len()];
        for glyph in self.line.runs.iter().flat_map(|run| &run.glyphs) {
            let Some(at) = glyph.index.checked_sub(self.skip).map(|at| start + at) else {
                continue;
            };
            let next = in_text.partition_point(|&shown| letters[shown].bytes.end <= at);
            let Some(&shown) = in_text.get(next) else { continue };
            if letters[shown].bytes.contains(&at) {
                let x = glyph.position.x;
                own[shown] = Some(own[shown].map_or(x, |least| least.min(x)));
            }
        }
        // A letter with no glyph shares the box of the letter before it in the text that has
        // one, as the second letter of a ligature does.
        let mut covered_by = vec![None; letters.len()];
        let mut last = in_text.iter().copied().find(|&shown| own[shown].is_some());
        for &shown in &in_text {
            if own[shown].is_some() {
                last = Some(shown);
            }
            covered_by[shown] = last;
        }
        let glyph_x =
            |shown: usize| covered_by[shown].and_then(|glyph: usize| own[glyph]).unwrap_or(px(0.));
        let mut edges = Vec::with_capacity(letters.len() + 1);
        let mut first = 0;
        while first < letters.len() {
            let sharing =
                covered_by[first..].iter().take_while(|&&glyph| glyph == covered_by[first]).count();
            let next = first + sharing;
            let left = glyph_x(first);
            let right = if next < letters.len() { glyph_x(next) } else { self.line.width() };
            let share = (right - left) / sharing as f32;
            edges.extend((0..sharing).map(|part| left + share * part));
            first = next;
        }
        edges.push(self.line.width());
        edges
    }
}

/// The letters of one row in the order of the text, each with its left and right edge.
pub(crate) struct LettersInText<'a>(Vec<(&'a Letter, Pixels, Pixels)>);

impl<'a> LettersInText<'a> {
    /// The letter that covers the byte at `offset` of the text, and its edges. None past the
    /// last letter.
    pub(crate) fn covering(&self, offset: usize) -> Option<(&'a Letter, Pixels, Pixels)> {
        let next = self.0.partition_point(|(letter, ..)| letter.bytes.end <= offset);
        self.0.get(next).copied()
    }
}

/// The letters of one row from left to right, and where their edges are across it.
pub(crate) struct Places {
    pub(crate) order: LetterOrder,
    /// The left edge of each letter, and the right edge of the last one.
    pub(crate) edges: Vec<Pixels>,
}

impl Places {
    /// The places of the letters of `order`, which `line` shows from `start` of the text.
    pub(crate) fn of_line(order: LetterOrder, line: &FieldLine, start: usize) -> Self {
        let edges = line.edges(order.letters(), start);
        Self { order, edges }
    }

    /// The place across the row of the caret at `offset`.
    pub(crate) fn x_for(&self, offset: usize) -> Pixels {
        self.edges[self.order.edge_of(offset)]
    }

    /// The offset whose caret is nearest to `x`.
    pub(crate) fn nearest(&self, x: Pixels) -> usize {
        self.order.nearest(|edge| (self.edges[edge] - x).abs())
    }

    /// Each letter and its edges, to find them by their place in the text.
    pub(crate) fn in_text_order(&self) -> LettersInText<'_> {
        let mut letters = self
            .order
            .letters()
            .iter()
            .enumerate()
            .map(|(shown, letter)| (letter, self.edges[shown], self.edges[shown + 1]))
            .collect::<Vec<_>>();
        letters.sort_unstable_by_key(|(letter, ..)| letter.bytes.start);
        LettersInText(letters)
    }

    /// The left and right edge of each unbroken stretch of the letters in `range`, from left to
    /// right.
    pub(crate) fn stretches(&self, range: Range<usize>) -> Vec<(Pixels, Pixels)> {
        let selected =
            |letter: &Letter| range.start < letter.bytes.end && letter.bytes.start < range.end;
        let mut stretches: Vec<(Pixels, Pixels)> = Vec::new();
        let mut unbroken = false;
        for (shown, letter) in self.order.letters().iter().enumerate() {
            let (left, right) = (self.edges[shown], self.edges[shown + 1]);
            match stretches.last_mut() {
                Some(stretch) if unbroken && selected(letter) => stretch.1 = right,
                _ if selected(letter) => stretches.push((left, right)),
                _ => {}
            }
            unbroken = selected(letter);
        }
        stretches
    }
}
