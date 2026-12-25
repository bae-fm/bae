use std::ops::Range;

use bae_gpui_bae_kit::theme::GpuiThemeColor;
use gpui::{
    fill, point, px, size, App, Bounds, ContentMask, Pixels, Point, ShapedLine, TextAlign, TextRun,
    Window,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    chip_lines::{self, Placed},
    chips::ChipValue,
    editor::CARET_WIDTH,
    pin_cells,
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

pub(super) struct EditorLayout {
    bounds: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
    rows: Vec<Row>,
    height: Pixels,
    /// From one row's top to the next's.
    pitch: Pixels,
    scroll_x: Pixels,
    scroll_y: Pixels,
    pin: Option<(usize, usize)>,
    wraps: bool,
}

struct Row {
    start: usize,
    end: usize,
    content: RowContent,
}

enum RowContent {
    /// One shaped line of the text.
    Line(ShapedLine),
    /// The dots of a password, whose graphemes start at these places, and its end.
    Secret(Vec<usize>),
    /// The hint of an empty field.
    Placeholder(ShapedLine),
    /// Typed text and chips in one line.
    Chips(Vec<Placed>),
}

impl Row {
    fn x_for(&self, offset: usize) -> Pixels {
        let local = offset.saturating_sub(self.start).min(self.end - self.start);
        match &self.content {
            RowContent::Placeholder(_) => px(0.),
            RowContent::Line(line) => line.x_for_index(local),
            RowContent::Secret(offsets) => {
                let index = offsets.partition_point(|offset| *offset <= local);
                SECRET_DOT_STEP * index.saturating_sub(1)
            }
            RowContent::Chips(placed) => chip_lines::x_for(placed, offset),
        }
    }

    fn index_at(&self, x: Pixels) -> usize {
        match &self.content {
            RowContent::Placeholder(_) => self.start,
            RowContent::Line(line) => self.start + line.closest_index_for_x(x),
            RowContent::Secret(offsets) => {
                let index = ((x / SECRET_DOT_STEP).round() as usize).min(offsets.len() - 1);
                self.start + offsets[index]
            }
            RowContent::Chips(placed) => chip_lines::index_at(placed, x, self.start),
        }
    }

    /// Where the row's words end, before the spaces that hang past a wrapping field's edge.
    fn words_width(&self) -> Pixels {
        match &self.content {
            RowContent::Line(line) => line.x_for_index(line.text.trim_end().len()),
            _ => self.width(),
        }
    }

    fn width(&self) -> Pixels {
        match &self.content {
            RowContent::Line(line) | RowContent::Placeholder(line) => line.width(),
            RowContent::Secret(offsets) => SECRET_DOT_STEP * (offsets.len() - 1),
            RowContent::Chips(placed) => placed.last().map_or(px(0.), |part| part.x + part.width),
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
            RowContent::Secret(offsets) => {
                let y = (height - SECRET_DOT_SIZE) * 0.5;
                for index in 0..offsets.len() - 1 {
                    let x = SECRET_DOT_STEP * index + px(1.);
                    let bounds =
                        Bounds::new(origin + point(x, y), size(SECRET_DOT_SIZE, SECRET_DOT_SIZE));
                    window.paint_quad(fill(bounds, color).corner_radii(SECRET_DOT_SIZE * 0.5));
                }
            }
            RowContent::Chips(placed) => chip_lines::paint(placed, origin, height, window, cx),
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
    chip_lines::wrap(editor, values, source, width, ink, theme.accent(), window)
        .into_iter()
        .map(|line| Row {
            start: line.start,
            end: line.end,
            content: RowContent::Chips(line.placed),
        })
        .collect()
}

/// The rows of a field's text, or of its hint while it has none, in `width`.
fn text_rows(editor: &TextEditor, width: Pixels, window: &mut Window, cx: &App) -> Vec<Row> {
    let theme = editor.theme(cx);
    let text = editor.display_text();
    let placeholder = text.is_empty();
    let text_system = window.text_system();
    let color =
        if placeholder { theme.color(GpuiThemeColor::TEXT_TERTIARY) } else { editor.ink(theme) };
    let mut secret_offsets = Vec::new();
    let display = if placeholder {
        editor.placeholder(window).to_owned()
    } else if editor.kind() == InputKind::Secret {
        secret_offsets.extend(text.grapheme_indices(true).map(|(offset, _)| offset));
        secret_offsets.push(text.len());
        String::new()
    } else {
        text.to_owned()
    };
    let runs = [TextRun {
        len: display.len(),
        font: editor.font(),
        color: color.into(),
        ..TextRun::default()
    }];
    let mut line = text_system.shape_line(display.clone().into(), editor.style.size, &runs, None);
    let room = editor.words_room(width, window);
    // Layout sizes a box in whole device pixels, so a value that gave the box its width
    // fits it at any scale.
    let scale = window.scale_factor();
    let overflows = line.width().as_f32() * scale > (room.as_f32() * scale).round();
    if editor.cuts_long_value(window) && overflows {
        let (cut, cut_runs) = window
            .text_system()
            .line_wrapper(editor.font(), editor.style.size)
            .truncate_shaped_lines(
                window.text_system(),
                display.into(),
                room,
                None,
                "\u{2026}",
                &runs,
            );
        line = window.text_system().shape_line(cut, editor.style.size, &cut_runs, None);
    }
    if editor.kind() == InputKind::GroupedCode && !placeholder && line.width() > width {
        let wrapped = text_system
            .shape_text(line.text.clone(), editor.style.size, &runs, Some(width), None)
            .expect("the field shaped the same text as a single line");
        let wrapped = &wrapped[0];
        let mut cursor = line.cursor();
        let mut start = 0;
        let mut edges = wrapped
            .wrap_boundaries
            .iter()
            .map(|boundary| {
                wrapped.unwrapped_layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix].index
            })
            .collect::<Vec<_>>();
        edges.sort_unstable();
        edges.dedup();
        edges
            .into_iter()
            .filter(|edge| *edge > 0 && *edge < text.len())
            .chain(std::iter::once(text.len()))
            .map(|end| {
                let content = RowContent::Line(cursor.take_until(end));
                let row = Row { start, end, content };
                start = end;
                row
            })
            .collect()
    } else {
        let content = if placeholder {
            RowContent::Placeholder(line)
        } else if editor.kind() == InputKind::Secret {
            RowContent::Secret(secret_offsets)
        } else {
            RowContent::Line(line)
        };
        vec![Row { start: 0, end: text.len(), content }]
    }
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
        let (rows, pitch) = match editor.chip_values() {
            Some(values) => (
                chip_rows(editor, values, bounds.size.width, window, cx),
                height + chip_lines::LINE_GAP,
            ),
            None => (text_rows(editor, bounds.size.width, window, cx), height),
        };

        let viewport = bounds.intersect(&window.content_mask().bounds);
        let pin = editor.pin_cells().map(|cells| (cells, editor.text().len()));
        let mut layout = Self {
            bounds,
            viewport,
            rows,
            height,
            pitch,
            scroll_x: px(0.),
            scroll_y: px(0.),
            pin,
            wraps: editor.wraps(),
        };
        if editor.is_focused(window) {
            let head = editor.selection().head;
            let (index, row) = layout.row_at(head);
            let cursor = layout.caret_x(row, head.offset);
            let max_scroll = (row.width() + CARET_WIDTH - bounds.size.width).max(px(0.));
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

    /// The caret's place across `row` before the byte at `offset`. In a field that wraps, a
    /// caret among the spaces that hang past the edge stays at the edge.
    fn caret_x(&self, row: &Row, offset: usize) -> Pixels {
        let x = row.x_for(offset);
        if !self.wraps {
            return x;
        }
        // A chip wider than the field passes the edge too, and the field scrolls to show it.
        x.min((self.bounds.size.width - CARET_WIDTH).max(row.words_width()))
    }

    fn origin(&self, row: usize) -> Point<Pixels> {
        self.bounds.origin + point(-self.scroll_x, self.pitch * row - self.scroll_y)
    }

    fn caret_origin(&self, caret: Caret) -> Point<Pixels> {
        let (index, row) = self.row_at(caret);
        self.origin(index) + point(self.caret_x(row, caret.offset), px(0.))
    }

    /// The caret nearest to `position`.
    pub(super) fn caret_at(&self, position: Point<Pixels>) -> Caret {
        if let Some((_, length)) = self.pin {
            let cell = ((position.x - self.bounds.left()) / pin_cells::CELL_STEP).round() as usize;
            return Caret::downstream(cell.min(length));
        }
        let row = ((position.y - self.bounds.top() + self.scroll_y) / self.pitch) as usize;
        let row = row.min(self.rows.len() - 1);
        self.caret_on(row, self.rows[row].index_at(position.x - self.origin(row).x))
    }

    /// Where the chip under `position` starts in the text.
    pub(super) fn chip_at(&self, position: Point<Pixels>) -> Option<usize> {
        let row = ((position.y - self.bounds.top() + self.scroll_y) / self.pitch) as usize;
        let RowContent::Chips(placed) = &self.rows.get(row)?.content else {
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
            self.caret_on(next, found.index_at(self.caret_x(row, caret.offset)))
        })
    }

    /// The boxes of `range`, or of the caret at it while it is empty, which `selection` places.
    pub(super) fn range_bounds(
        &self,
        range: Range<usize>,
        selection: Selection,
    ) -> Vec<Bounds<Pixels>> {
        if let Some((cells, _)) = self.pin {
            let index = range.start.min(cells - 1);
            let origin = self.bounds.origin + point(pin_cells::CELL_STEP * index, px(0.));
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
            .filter_map(|index| {
                let row = &self.rows[index];
                let start = range.start.max(row.start);
                let end = range.end.min(row.end);
                if start >= end {
                    return None;
                }
                let a = row.x_for(start);
                let b = row.x_for(end);
                let origin = self.origin(index);
                let selected =
                    Bounds::new(origin + point(a.min(b), px(0.)), size((b - a).abs(), self.height));
                Some(selected.intersect(&self.viewport))
            })
            .collect()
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
