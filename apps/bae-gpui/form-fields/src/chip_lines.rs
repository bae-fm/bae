//! The lines of a field with chips. A line breaks before or after a chip, and in typed text
//! where a row of text does (`row_breaks`).

use crate::{
    chips::{chip_index, ChipValue},
    field_line::{FieldLine, Places},
    letter_order::LetterOrder,
    row_breaks, GpuiToken, TextEditor,
};
use bae_gpui_bae_kit::{text_direction::TextDirection, theme::ThemeSpace};
use gpui::{point, px, size, App, Bounds, Pixels, Point, Rgba, TextAlign, Window};

/// The space between two lines of a field with chips.
pub(super) const LINE_GAP: Pixels = ThemeSpace::COMPACT;

/// One chip, or one stretch of typed text, at its place in a line.
pub(super) struct Placed {
    pub start: usize,
    pub end: usize,
    pub x: Pixels,
    pub width: Pixels,
    content: Content,
}

enum Content {
    Words(FieldLine),
    Chip(GpuiToken),
}

impl Placed {
    pub(super) fn is_chip(&self) -> bool {
        matches!(self.content, Content::Chip(_))
    }

    /// The token that draws a chip. None for typed text.
    pub(super) fn token(&self) -> Option<&GpuiToken> {
        match &self.content {
            Content::Chip(token) => Some(token),
            Content::Words(_) => None,
        }
    }
}

/// The places of the line `placed`, whose text `text` starts at `start`.
pub(super) fn places(placed: &[Placed], text: &str, start: usize) -> Places {
    let order = LetterOrder::chip_line(text, start);
    // The line reads from left to right, so each part's letters follow those of the part
    // before it.
    let mut letters = order.letters();
    let mut edges = Vec::with_capacity(letters.len() + 1);
    let mut right = px(0.);
    for part in placed {
        let count = letters.iter().take_while(|letter| letter.bytes.start < part.end).count();
        let (own, rest) = letters.split_at(count);
        match &part.content {
            Content::Chip(_) => {
                edges.push(part.x);
                right = part.x + part.width;
            }
            Content::Words(line) => {
                let mut of_line = line.edges(own, part.start);
                right = part.x + of_line.pop().expect("a line has an edge");
                edges.extend(of_line.into_iter().map(|x| part.x + x));
            }
        }
        letters = rest;
    }
    edges.push(right);
    Places { order, edges }
}

/// Paints one line of chips and typed text at `origin`.
pub(super) fn paint(
    placed: &[Placed],
    origin: Point<Pixels>,
    height: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    for part in placed {
        let at = origin + point(part.x, px(0.));
        match &part.content {
            Content::Chip(token) => {
                token.paint(Bounds::new(at, size(part.width, height)), window, cx);
            }
            Content::Words(line) => line
                .line
                .paint(at, height, TextAlign::Left, None, window, cx)
                .expect("the field's laid out text can paint"),
        }
    }
}

/// A line of the field: the bytes it shows and what is placed in it.
pub(super) struct ChipLine {
    pub start: usize,
    pub end: usize,
    pub placed: Vec<Placed>,
}

struct Wrap<'a> {
    editor: &'a TextEditor,
    values: &'a [ChipValue],
    ink: Rgba,
    accent: Rgba,
    width: Pixels,
    lines: Vec<ChipLine>,
    line: ChipLine,
    x: Pixels,
}

impl Wrap<'_> {
    fn shape(&self, text: &str, color: Rgba, window: &Window) -> FieldLine {
        let size = self.editor.style.size;
        let font = self.editor.font();
        FieldLine::shape(text, TextDirection::LeftToRight, font, size, color.into(), window)
    }

    fn break_line(&mut self, at: usize) {
        let next = ChipLine { start: at, end: at, placed: Vec::new() };
        let mut line = std::mem::replace(&mut self.line, next);
        line.end = at;
        self.lines.push(line);
        self.x = px(0.);
    }

    fn place(&mut self, part: Placed, advance: Pixels) {
        self.line.end = part.end;
        self.line.placed.push(part);
        self.x += advance;
    }

    fn chip(&mut self, start: usize, end: usize, index: usize, window: &Window) {
        let name = self.values[index].name.clone();
        let token = GpuiToken::new(name, self.editor.font(), self.accent, window);
        let width = token.width();
        let advance = width + GpuiToken::MARGIN * 2.;
        if !self.line.placed.is_empty() && self.x + advance > self.width {
            self.break_line(start);
        }
        let x = self.x + GpuiToken::MARGIN;
        self.place(Placed { start, end, x, width, content: Content::Chip(token) }, advance);
    }

    fn words(&mut self, start: usize, text: &str, width: Pixels, window: &Window) {
        let line = self.shape(text, self.ink, window);
        let advance = line.line.width();
        let end = start + text.len();
        let content = Content::Words(line);
        self.place(Placed { start, end, x: self.x, width, content }, advance);
    }

    /// Places the typed text that starts at `start`, over as many lines as it takes.
    fn text(&mut self, mut start: usize, mut text: &str, window: &Window) {
        while !text.is_empty() {
            let room = self.width - self.x;
            // The spaces after a line's last word hang past it.
            let width_of =
                |words: &str| self.shape(words.trim_end(), self.ink, window).line.width();
            let cut = match row_breaks::after_words(text, room, width_of) {
                Some(cut) => cut,
                // The first word gets a line of its own before it is cut.
                None if !self.line.placed.is_empty() => {
                    self.break_line(start);
                    continue;
                }
                None => row_breaks::inside_word(text, room, width_of),
            };
            let (head, rest) = text.split_at(cut);
            let width = width_of(head);
            self.words(start, head, width, window);
            start += cut;
            text = rest;
            if !text.is_empty() {
                self.break_line(start);
            }
        }
    }
}

/// The lines that the field's `source` takes in `width`.
pub(super) fn wrap(
    editor: &TextEditor,
    values: &[ChipValue],
    source: &str,
    width: Pixels,
    ink: Rgba,
    accent: Rgba,
    window: &Window,
) -> Vec<ChipLine> {
    let mut wrap = Wrap {
        editor,
        values,
        ink,
        accent,
        width,
        lines: Vec::new(),
        line: ChipLine { start: 0, end: 0, placed: Vec::new() },
        x: px(0.),
    };
    let mut typed_from = 0;
    for (at, character) in source.char_indices() {
        let Some(index) = chip_index(character) else { continue };
        wrap.text(typed_from, &source[typed_from..at], window);
        typed_from = at + character.len_utf8();
        wrap.chip(at, typed_from, index, window);
    }
    wrap.text(typed_from, &source[typed_from..], window);
    wrap.line.end = source.len();
    wrap.lines.push(wrap.line);
    wrap.lines
}
