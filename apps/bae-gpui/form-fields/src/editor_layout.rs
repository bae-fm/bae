use std::ops::Range;

use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiThemeColor};
use gpui::{
    fill, point, px, size, App, Bounds, ContentMask, Pixels, Point, ShapedLine, TextAlign, TextRun,
    Window,
};

use crate::{
    chip_lines::{self, Placed},
    chips::ChipValue,
    editor::CARET_WIDTH,
    field_line::{FieldLine, Places},
    letter_order::LetterOrder,
    pin_cells, row_breaks,
    text_buffer::{Affinity, Caret, InputKind, Selection},
    TextEditor,
};

mod read_out_runs;

pub(super) use read_out_runs::ReadOutRuns;

const CARET_RADIUS: Pixels = px(1.);
/// The least height of the lines of a field with chips, a point more than one line.
const CHIP_FIELD_MIN_HEIGHT: Pixels = px(17.);
const SECRET_DOT_SIZE: Pixels = px(6.);
const SECRET_DOT_STEP: Pixels = px(8.11);
const ELLIPSIS: &str = "\u{2026}";

pub(super) struct EditorLayout {
    /// The text that the rows show, or an empty field's text while they show its hint.
    text: String,
    bounds: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
    rows: Vec<Row>,
    height: Pixels,
    /// From one row's top to the next's.
    pitch: Pixels,
    scroll_x: Pixels,
    scroll_y: Pixels,
    pin: Option<PinBoxes>,
    wraps: bool,
}

#[derive(Clone, Copy)]
struct PinBoxes {
    cells: usize,
    /// How many of them are filled.
    filled: usize,
    /// The first box's left edge in the field.
    left: Pixels,
}

impl PinBoxes {
    /// The left edge in the field of the box at `index`.
    fn box_left(self, index: usize) -> Pixels {
        self.left + pin_cells::CELL_STEP * index
    }
}

struct Row {
    /// The row's left edge in the field, before the field scrolls.
    left: Pixels,
    start: usize,
    end: usize,
    /// The offset after the last letter the row shows, which is before `end` in a cut value.
    shown: usize,
    /// Where the words end in a row of typed text that reads from left to right, before the
    /// spaces that can hang past a wrapping field's edge. A row that reads from right to left
    /// starts at the left of its box, where its last spaces are, so none of them hang.
    words_end: Option<usize>,
    places: Places,
    content: RowContent,
}

enum RowContent {
    /// One shaped line of the text.
    Line(ShapedLine),
    /// The dots of a password.
    Secret,
    /// The hint of an empty field.
    Placeholder(ShapedLine),
    /// Typed text and chips in one line, which is `width` wide.
    Chips { placed: Vec<Placed>, width: Pixels },
}

impl Row {
    fn x_for(&self, offset: usize) -> Pixels {
        self.places.x_for(offset.min(self.shown))
    }

    fn index_at(&self, x: Pixels) -> usize {
        self.places.nearest(x).min(self.shown)
    }

    /// Where the row's words end, before the spaces that hang past a wrapping field's edge.
    fn words_width(&self) -> Pixels {
        self.words_end.map_or_else(|| self.width(), |end| self.x_for(end))
    }

    fn width(&self) -> Pixels {
        match &self.content {
            RowContent::Placeholder(line) => line.width(),
            RowContent::Chips { width, .. } => *width,
            _ => *self.places.edges.last().expect("a row has an edge"),
        }
    }

    fn paint(
        &self,
        origin: Point<Pixels>,
        height: Pixels,
        color: gpui::Rgba,
        window: &mut Window,
        cx: &mut App,
    ) {
        match &self.content {
            RowContent::Line(line) | RowContent::Placeholder(line) => line
                .paint(origin, height, TextAlign::Left, None, window, cx)
                .expect("the field's laid out text can paint"),
            RowContent::Secret => {
                let y = (height - SECRET_DOT_SIZE) * 0.5;
                for index in 0..self.places.order.letters().len() {
                    let x = SECRET_DOT_STEP * index + px(1.);
                    let bounds =
                        Bounds::new(origin + point(x, y), size(SECRET_DOT_SIZE, SECRET_DOT_SIZE));
                    window.paint_quad(fill(bounds, color).corner_radii(SECRET_DOT_SIZE * 0.5));
                }
            }
            RowContent::Chips { placed, .. } => {
                chip_lines::paint(placed, origin, height, window, cx)
            }
        }
    }
}

/// The rows of a field with chips of `values`, in `width`.
fn chip_rows(
    editor: &TextEditor,
    values: &[ChipValue],
    width: Pixels,
    window: &mut Window,
    cx: &App,
) -> Vec<Row> {
    let theme = editor.theme(cx);
    let source = editor.display_text();
    let ink = editor.ink(theme);
    let direction = editor.direction(cx);
    chip_lines::wrap(editor, values, source, width, ink, theme.accent(), direction, window)
        .into_iter()
        .map(|line| {
            let text = &source[line.start..line.end];
            let places = chip_lines::places(&line.placed, text, line.start, direction);
            Row {
                left: px(0.),
                start: line.start,
                end: line.end,
                shown: line.end,
                words_end: None,
                places,
                content: RowContent::Chips { placed: line.placed, width: line.width },
            }
        })
        .collect()
}

/// The rows of a field's text, or of its hint while it has none, in `width`.
fn text_rows(editor: &TextEditor, width: Pixels, window: &mut Window, cx: &App) -> Vec<Row> {
    let theme = editor.theme(cx);
    let source = editor.display_text();
    let placeholder = source.is_empty();
    let color =
        if placeholder { theme.color(GpuiThemeColor::TEXT_TERTIARY) } else { editor.ink(theme) };
    let shape = |text: &str, direction: TextDirection, window: &Window| {
        let size = editor.style.size;
        FieldLine::shape(text, direction, editor.font(), size, color.into(), window)
    };
    let translation = editor.direction(cx);
    if placeholder {
        let hint = editor.placeholder(window).to_owned();
        // The app wrote the hint, so a right-to-left translation's reads from right to left
        // whatever its first letter is.
        let direction =
            if translation.is_rtl() { translation } else { TextDirection::of_line(&hint) };
        let line = shape(&hint, direction, window);
        let order = LetterOrder::line("", 0, direction);
        // The caret of an empty field is where the translation's text starts.
        let caret = if translation.is_rtl() { line.line.width() } else { px(0.) };
        let places = Places { order, edges: vec![caret] };
        let content = RowContent::Placeholder(line.line);
        let left = px(0.);
        return vec![Row { left, start: 0, end: 0, shown: 0, words_end: None, places, content }];
    }
    let end = source.len();
    if editor.kind() == InputKind::Secret {
        let order = LetterOrder::dots(source, translation);
        let edges = (0..=order.letters().len()).map(|dot| SECRET_DOT_STEP * dot).collect();
        let places = Places { order, edges };
        let content = RowContent::Secret;
        let left = px(0.);
        return vec![Row { left, start: 0, end, shown: end, words_end: None, places, content }];
    }
    // A row that shows `text`, which starts at `start`, as `line`.
    let row = |start: usize, text: &str, direction, line: FieldLine| {
        let order = LetterOrder::line(text, start, direction);
        let places = Places::of_line(order, &line, start);
        let end = start + text.len();
        let words_end = (!direction.is_rtl()).then(|| start + text.trim_end().len());
        let content = RowContent::Line(line.line);
        Row { left: px(0.), start, end, shown: end, words_end, places, content }
    };
    let direction = TextDirection::of_line(source);
    let line = shape(source, direction, window);
    let room = editor.words_room(width, window);
    // Layout sizes a box in whole device pixels, so a value that gave the box its width
    // fits it at any scale.
    let scale = window.scale_factor();
    let overflows = line.line.width().as_f32() * scale > (room.as_f32() * scale).round();
    if editor.cuts_long_value(window) && overflows {
        let runs =
            [TextRun { len: end, font: editor.font(), color: color.into(), ..TextRun::default() }];
        let (cut, _) = window
            .text_system()
            .line_wrapper(editor.font(), editor.style.size)
            .truncate_shaped_lines(
                window.text_system(),
                source.to_owned().into(),
                room,
                None,
                ELLIPSIS,
                &runs,
            );
        let line = shape(&cut, direction, window);
        let mut cut_row = row(0, &cut, direction, line);
        cut_row.end = end;
        cut_row.shown = if cut.as_ref() == source { end } else { cut.len() - ELLIPSIS.len() };
        return vec![cut_row];
    }
    if editor.kind() != InputKind::GroupedCode || line.line.width() <= width {
        return vec![row(0, source, direction, line)];
    }
    // A space after a row's last word hangs past the end of a row that reads from left to right.
    // A row that reads from right to left starts at the left of its box, where the space is, so
    // the space takes room in it.
    let width_of = |words: &str| {
        let words = if direction.is_rtl() { words } else { words.trim_end() };
        shape(words, direction, window).line.width()
    };
    let mut rows = Vec::new();
    let mut start = 0;
    while start < end {
        let rest = &source[start..];
        let cut = row_breaks::after_words(rest, width, width_of)
            .unwrap_or_else(|| row_breaks::inside_word(rest, width, width_of));
        let text = &rest[..cut];
        rows.push(row(start, text, direction, shape(text, direction, window)));
        start += cut;
    }
    rows
}

impl EditorLayout {
    /// The height that a field with chips takes in `width`.
    pub(super) fn chips_height(
        editor: &TextEditor,
        values: &[ChipValue],
        width: Pixels,
        window: &mut Window,
        cx: &App,
    ) -> Pixels {
        let rows = chip_rows(editor, values, width, window, cx).len();
        let line = editor.line_height();
        ((line + chip_lines::LINE_GAP) * rows - chip_lines::LINE_GAP).max(CHIP_FIELD_MIN_HEIGHT)
    }

    pub(super) fn new(
        editor: &TextEditor,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) -> Self {
        let height = editor.line_height();
        let (mut rows, pitch) = match editor.chip_values() {
            Some(values) => (
                chip_rows(editor, values, bounds.size.width, window, cx),
                height + chip_lines::LINE_GAP,
            ),
            None => (text_rows(editor, bounds.size.width, window, cx), height),
        };

        // In a right-to-left translation each row that has room is at the field's right edge.
        // A wider one keeps the left edge, and the field scrolls to show it.
        let direction = editor.direction(cx);
        let at_right = direction.is_rtl();
        let wraps = editor.wraps();
        if at_right {
            for row in &mut rows {
                // The spaces at the end of a wrapped row hang past the field's edge.
                let words = if wraps { row.words_width() } else { row.width() };
                row.left = (bounds.size.width - words).max(px(0.));
            }
        }

        let viewport = bounds.intersect(&window.content_mask().bounds);
        let pin = editor.pin_cells().map(|cells| {
            let group = pin_cells::CELL_STEP * (cells - 1) + pin_cells::CELL_WIDTH;
            let left = direction.left_edge(px(0.), group, bounds.size.width);
            PinBoxes { cells, filled: editor.text().len(), left }
        });
        let mut layout = Self {
            text: editor.display_text().to_owned(),
            bounds,
            viewport,
            rows,
            height,
            pitch,
            scroll_x: px(0.),
            scroll_y: px(0.),
            pin,
            wraps,
        };
        if editor.is_focused(window) {
            let head = editor.selection().head;
            let (index, row) = layout.row_at(head);
            let cursor = layout.caret_x(row, head.offset);
            // A row that the translation moved to the right has room, so nothing scrolls.
            let max_scroll = if row.left > px(0.) {
                px(0.)
            } else {
                (row.width() + CARET_WIDTH - bounds.size.width).max(px(0.))
            };
            let previous = editor.layout.as_ref().map_or(px(0.), |layout| layout.scroll_x);
            layout.scroll_x = previous
                .clamp((cursor + CARET_WIDTH - bounds.size.width).max(px(0.)), cursor.max(px(0.)))
                .min(max_scroll);

            let caret_top = pitch * index;
            let all = pitch * layout.rows.len() - (pitch - height);
            let max_scroll = (all - bounds.size.height).max(px(0.));
            let previous = editor.layout.as_ref().map_or(px(0.), |layout| layout.scroll_y);
            layout.scroll_y = previous
                .clamp((caret_top + height - bounds.size.height).max(px(0.)), caret_top)
                .min(max_scroll);
        } else if let [row] = layout.rows.as_slice() {
            // A value that reads from right to left rests where it starts, at its right edge.
            if row.places.order.direction().is_rtl() {
                layout.scroll_x = (row.width() - bounds.size.width).max(px(0.));
            }
        }
        layout
    }

    /// The row that shows `caret`.
    fn row_at(&self, caret: Caret) -> (usize, &Row) {
        let Caret { offset, affinity } = caret;
        let mut index = self.rows.partition_point(|row| row.start <= offset).saturating_sub(1);
        if affinity == Affinity::Upstream && index > 0 && self.wraps_at(index - 1, offset) {
            index -= 1;
        }
        (index, &self.rows[index])
    }

    /// Whether the row at `row` wraps onto the next one at `offset`.
    fn wraps_at(&self, row: usize, offset: usize) -> bool {
        self.rows[row].end == offset
            && self.rows.get(row + 1).is_some_and(|next| next.start == offset)
    }

    /// The caret before the byte at `offset` that the row at `row` shows.
    fn caret_on(&self, row: usize, offset: usize) -> Caret {
        let affinity =
            if self.wraps_at(row, offset) { Affinity::Upstream } else { Affinity::Downstream };
        Caret { offset, affinity }
    }

    /// The start or the end of the row that shows `caret`.
    pub(super) fn line_end(&self, caret: Caret, end: bool) -> Caret {
        let (index, row) = self.row_at(caret);
        self.caret_on(index, if end { row.end } else { row.start })
    }

    /// The caret's place across `row` before the byte at `offset`, from the row's left edge. In
    /// a field that wraps, a caret among the spaces that hang past an edge of the field stays at
    /// that edge.
    fn caret_x(&self, row: &Row, offset: usize) -> Pixels {
        let x = row.x_for(offset);
        if !self.wraps {
            return x;
        }
        let in_field = row.left + x;
        // Spaces hang past the edge where the row's reading ends.
        let kept = if row.places.order.direction().is_rtl() {
            in_field.max(px(0.))
        } else {
            // A chip wider than the field passes the edge too, and the field scrolls to show it.
            let edge = self.bounds.size.width - CARET_WIDTH;
            in_field.min(edge.max(row.left + row.words_width()))
        };
        kept - row.left
    }

    fn origin(&self, row: usize) -> Point<Pixels> {
        let x = self.rows[row].left - self.scroll_x;
        self.bounds.origin + point(x, self.pitch * row - self.scroll_y)
    }

    fn caret_origin(&self, caret: Caret) -> Point<Pixels> {
        let (index, row) = self.row_at(caret);
        self.origin(index) + point(self.caret_x(row, caret.offset), px(0.))
    }

    /// The caret nearest to `position`.
    pub(super) fn caret_at(&self, position: Point<Pixels>) -> Caret {
        if let Some(pin) = self.pin {
            let x = position.x - self.bounds.left() - pin.left;
            let cell = (x / pin_cells::CELL_STEP).round() as usize;
            return Caret::downstream(cell.min(pin.filled));
        }
        let row = ((position.y - self.bounds.top() + self.scroll_y) / self.pitch) as usize;
        let row = row.min(self.rows.len() - 1);
        self.caret_on(row, self.rows[row].index_at(position.x - self.origin(row).x))
    }

    /// Where the chip under `position` starts in the text.
    pub(super) fn chip_at(&self, position: Point<Pixels>) -> Option<usize> {
        let row = ((position.y - self.bounds.top() + self.scroll_y) / self.pitch) as usize;
        let RowContent::Chips { placed, .. } = &self.rows.get(row)?.content else {
            return None;
        };
        let x = position.x - self.origin(row).x;
        placed
            .iter()
            .find(|part| part.is_chip() && x >= part.x && x < part.x + part.width)
            .map(|part| part.start)
    }

    pub(super) fn vertical_neighbor(&self, caret: Caret, down: bool) -> Caret {
        let (index, row) = self.row_at(caret);
        let next = if down { index + 1 } else { index.saturating_sub(1) };
        self.rows.get(next).map_or(caret, |found| {
            // The two rows can have different left edges.
            let x = row.left + self.caret_x(row, caret.offset) - found.left;
            self.caret_on(next, found.index_at(x))
        })
    }

    /// The boxes of `range`, or of the caret at it while it is empty, which `selection` places.
    pub(super) fn range_bounds(
        &self,
        range: Range<usize>,
        selection: Selection,
    ) -> Vec<Bounds<Pixels>> {
        if let Some(pin) = self.pin {
            let index = range.start.min(pin.cells - 1);
            let origin = self.bounds.origin + point(pin.box_left(index), px(0.));
            return vec![Bounds::new(origin, size(pin_cells::CELL_WIDTH, pin_cells::CELL_HEIGHT))];
        }
        if range.is_empty() {
            let mut origin = self.caret_origin(selection.caret_before(range.start));
            origin.x = origin.x.clamp(self.viewport.left(), self.viewport.right());
            return vec![Bounds::new(origin, size(CARET_WIDTH, self.height))];
        }
        let (first, _) = self.row_at(Caret::downstream(range.start));
        let (last, _) = self.row_at(Caret::downstream(range.end));
        (first..=last)
            .flat_map(|index| {
                let row = &self.rows[index];
                let start = range.start.max(row.start);
                let end = range.end.min(row.shown);
                let stretches =
                    if start < end { row.places.stretches(start..end) } else { Vec::new() };
                let origin = self.origin(index);
                stretches.into_iter().map(move |(left, right)| {
                    let selected =
                        Bounds::new(origin + point(left, px(0.)), size(right - left, self.height));
                    selected.intersect(&self.viewport)
                })
            })
            .collect()
    }

    /// The bytes and the letters of the row that shows `caret`, when the field has drawn `text`
    /// and the row is not cut.
    pub(super) fn row_order(
        &self,
        text: &str,
        caret: Caret,
    ) -> Option<(Range<usize>, &LetterOrder)> {
        if self.text != text {
            return None;
        }
        let (_, row) = self.row_at(caret);
        // A cut row's letters are those of the cut text, so their offsets are not the text's.
        (row.shown == row.end).then_some((row.start..row.end, &row.places.order))
    }

    pub(super) fn paint(&self, editor: &TextEditor, window: &mut Window, cx: &mut App) {
        if self.pin.is_some() {
            return;
        }
        let focused = editor.is_focused(window);
        let selection = editor.selection();
        let selected = selection.range();
        let theme = editor.theme(cx);
        let text_color = editor.ink(theme);
        let accent = theme.accent();
        window.with_content_mask(Some(ContentMask { bounds: self.viewport }), |window| {
            if focused && !selected.is_empty() {
                let color = theme.text_selection();
                for bounds in self.range_bounds(selected.clone(), selection) {
                    window.paint_quad(fill(bounds, color));
                }
            }
            for (index, row) in self.rows.iter().enumerate() {
                row.paint(self.origin(index), self.height, text_color, window, cx);
            }
            if let Some(marked) = editor.marked() {
                for mut bounds in self.range_bounds(marked, selection) {
                    bounds.origin.y = bounds.bottom() - px(1.);
                    bounds.size.height = px(1.);
                    window.paint_quad(fill(bounds, accent));
                }
            }
        });
        // A dragged chip shows where it lands in place of the caret.
        let caret = match editor.drop_offset() {
            Some(offset) => Some(Caret::downstream(offset)),
            None => {
                (focused && selected.is_empty() && editor.shows_caret()).then_some(selection.head)
            }
        };
        if let Some(caret) = caret {
            let origin = self.caret_origin(caret) - point(CARET_RADIUS, px(0.5));
            let bounds = Bounds::new(origin, size(CARET_RADIUS * 2., self.height));
            let mask = ContentMask { bounds: self.bounds.dilate(CARET_RADIUS) };
            window.with_content_mask(Some(mask), |window| {
                window.paint_quad(fill(bounds, accent).corner_radii(CARET_RADIUS));
            });
        }
    }
}
