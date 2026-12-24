//! The lines of a field with chips. A line breaks before or after a chip, and in typed text
//! after a space. A word wider than the line breaks between its graphemes.

use bae_gpui_bae_kit::theme::{ThemeOpacity, ThemeRadius, ThemeSpace};
use gpui::{
    fill, point, px, size, App, Bounds, Pixels, Point, Rgba, ShapedLine, SharedString, TextAlign,
    TextRun, Window,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    chips::{chip_index, ChipValue},
    TextEditor,
};

/// The space between two lines of a field with chips.
pub(super) const LINE_GAP: Pixels = ThemeSpace::COMPACT;

/// One chip, or one stretch of typed text, at its place in a line.
pub(super) struct Placed {
    pub start: usize,
    pub end: usize,
    pub x: Pixels,
    pub width: Pixels,
    line: ShapedLine,
    /// The name a chip shows. None for typed text.
    chip: Option<SharedString>,
}

impl Placed {
    /// The place across the line of the caret before the byte at `offset`.
    fn x_for(&self, offset: usize) -> Pixels {
        match self.chip {
            Some(_) if offset <= self.start => self.x,
            Some(_) => self.x + self.width,
            None => self.x + self.line.x_for_index(offset.min(self.end) - self.start),
        }
    }

    pub(super) fn is_chip(&self) -> bool {
        self.chip.is_some()
    }
}

/// The caret's place across `placed` before the byte at `offset`.
pub(super) fn x_for(placed: &[Placed], offset: usize) -> Pixels {
    let index = placed.partition_point(|part| part.start <= offset);
    index.checked_sub(1).map_or(px(0.), |index| placed[index].x_for(offset))
}

/// The caret stop of the line `placed` nearest to `x`, or `start` in an empty line.
pub(super) fn index_at(placed: &[Placed], x: Pixels, start: usize) -> usize {
    let index = placed.partition_point(|part| part.x <= x);
    let Some(part) = placed.get(index.saturating_sub(1)) else {
        return start;
    };
    match part.chip {
        Some(_) if x < part.x + part.width * 0.5 => part.start,
        Some(_) => part.end,
        None => part.start + part.line.closest_index_for_x(x - part.x),
    }
}

/// Paints one line of chips and typed text at `origin`.
pub(super) fn paint(
    placed: &[Placed],
    origin: Point<Pixels>,
    height: Pixels,
    accent: Rgba,
    window: &mut Window,
    cx: &mut App,
) {
    for part in placed {
        let mut at = origin + point(part.x, px(0.));
        if let Some(name) = &part.chip {
            let bounds = Bounds::new(at, size(part.width, height));
            let tint = accent.opacity(ThemeOpacity::TINT);
            window.paint_quad(fill(bounds, tint).corner_radii(ThemeRadius::CHIP));
            // Records the chip's name where the chip is, for a shot of the field.
            bae_gpui_bae_kit_views::shot_elements::paint_element(
                chip_semantics(name),
                bounds,
                window,
                cx,
                |_, _| (),
            );
            at.x += ThemeSpace::RELATED;
        }
        part.line
            .paint(at, height, TextAlign::Left, None, window, cx)
            .expect("the field's laid out text can paint");
    }
}

fn chip_semantics(name: &SharedString) -> bae_gpui_bae_kit_views::shot_elements::Semantics {
    use bae_gpui_bae_kit_views::shot_elements::{Role, Semantics};

    let mut semantics = Semantics::new(Role::Text, "Text");
    semantics.label = Some(name.to_string());
    semantics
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
    fn shape(&self, text: &str, color: Rgba, window: &Window) -> ShapedLine {
        let runs = [TextRun {
            len: text.len(),
            font: self.editor.font(),
            color: color.into(),
            ..TextRun::default()
        }];
        window.text_system().shape_line(
            SharedString::from(text.to_owned()),
            self.editor.style.size,
            &runs,
            None,
        )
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
        let line = self.shape(&name, self.accent, window);
        let width = line.width() + ThemeSpace::RELATED * 2.;
        let advance = width + ThemeSpace::LINE * 2.;
        if !self.line.placed.is_empty() && self.x + advance > self.width {
            self.break_line(start);
        }
        let x = self.x + ThemeSpace::LINE;
        self.place(Placed { start, end, x, width, line, chip: Some(name) }, advance);
    }

    fn words(&mut self, start: usize, text: &str, width: Pixels, window: &Window) {
        let line = self.shape(text, self.ink, window);
        let advance = line.width();
        let end = start + text.len();
        self.place(Placed { start, end, x: self.x, width, line, chip: None }, advance);
    }

    /// The width of `text` without the spaces after its last word, which may hang past the
    /// line's end.
    fn inked_width(&self, text: &str, window: &Window) -> Pixels {
        self.shape(text.trim_end(), self.ink, window).width()
    }

    /// Places the typed text that starts at `start`, over as many lines as it takes.
    fn text(&mut self, mut start: usize, mut text: &str, window: &Window) {
        while !text.is_empty() {
            let room = self.width - self.x;
            let whole = self.inked_width(text, window);
            if whole <= room {
                self.words(start, text, whole, window);
                return;
            }
            let after_space = text
                .char_indices()
                .zip(text.chars().skip(1))
                .filter(|((_, space), next)| space.is_whitespace() && !next.is_whitespace())
                .map(|((at, space), _)| at + space.len_utf8())
                .collect::<Vec<_>>();
            let fits = after_space
                .into_iter()
                .rev()
                .find(|&at| self.inked_width(&text[..at], window) <= room);
            let cut = match fits {
                Some(cut) => cut,
                // The first word gets a line of its own before it is cut.
                None if !self.line.placed.is_empty() => {
                    self.break_line(start);
                    continue;
                }
                None => text
                    .grapheme_indices(true)
                    .map(|(at, grapheme)| at + grapheme.len())
                    .take_while(|&at| self.inked_width(&text[..at], window) <= room)
                    .last()
                    .or_else(|| text.graphemes(true).next().map(str::len))
                    .expect("the text is not empty"),
            };
            let (head, rest) = text.split_at(cut);
            let width = self.inked_width(head, window);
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
