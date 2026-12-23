use std::ops::Range;

use bae_gpui_bae_kit::theme::GpuiThemeColor;
use gpui::{
    fill, point, px, size, App, Bounds, ContentMask, Pixels, Point, ShapedLine, TextAlign, TextRun,
    TruncateFrom, Window,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{pin_cells, text_buffer::InputKind, TextEditor};

const CARET_RADIUS: Pixels = px(1.);
const SECRET_DOT_SIZE: Pixels = px(6.);
const SECRET_DOT_STEP: Pixels = px(8.11);

pub(super) struct EditorLayout {
    bounds: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
    rows: Vec<Row>,
    height: Pixels,
    scroll_x: Pixels,
    scroll_y: Pixels,
    pin: Option<(usize, usize)>,
}

struct Row {
    start: usize,
    end: usize,
    line: ShapedLine,
    secret_offsets: Vec<usize>,
    placeholder: bool,
}

impl Row {
    fn x_for(&self, offset: usize) -> Pixels {
        if self.placeholder {
            return px(0.);
        }
        let local = offset.saturating_sub(self.start).min(self.end - self.start);
        if self.secret_offsets.is_empty() {
            self.line.x_for_index(local)
        } else {
            let index = self.secret_offsets.partition_point(|offset| *offset <= local);
            SECRET_DOT_STEP * index.saturating_sub(1)
        }
    }

    fn index_at(&self, x: Pixels) -> usize {
        if self.placeholder {
            return self.start;
        }
        let local = if self.secret_offsets.is_empty() {
            self.line.closest_index_for_x(x)
        } else {
            let index = ((x / SECRET_DOT_STEP).round() as usize).min(self.secret_offsets.len() - 1);
            self.secret_offsets[index]
        };
        self.start + local
    }

    fn width(&self) -> Pixels {
        if self.secret_offsets.is_empty() {
            self.line.width()
        } else {
            SECRET_DOT_STEP * (self.secret_offsets.len() - 1)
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
        if self.secret_offsets.is_empty() {
            self.line
                .paint(origin, height, TextAlign::Left, None, window, cx)
                .expect("the field's laid out text can paint");
        } else {
            let y = (height - SECRET_DOT_SIZE) * 0.5;
            for index in 0..self.secret_offsets.len() - 1 {
                let x = SECRET_DOT_STEP * index + px(1.);
                let bounds =
                    Bounds::new(origin + point(x, y), size(SECRET_DOT_SIZE, SECRET_DOT_SIZE));
                window.paint_quad(fill(bounds, color).corner_radii(SECRET_DOT_SIZE * 0.5));
            }
        }
    }
}

impl EditorLayout {
    pub(super) fn new(
        editor: &TextEditor,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
    ) -> Self {
        let theme = editor.theme(cx);
        let source = editor.display_text();
        let placeholder = source.is_empty();
        let height = editor.style.line_height.unwrap_or(px(20.));
        let text_system = window.text_system();
        let color = if placeholder {
            theme.color(GpuiThemeColor::TEXT_TERTIARY)
        } else {
            editor.ink(theme)
        };
        let multiline = matches!(editor.kind(), InputKind::Multiline | InputKind::GroupedCode);
        let mut start = 0;
        let mut rows = Vec::new();
        for text in source.split('\n') {
            let end = start + text.len();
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
            let mut line =
                text_system.shape_line(display.clone().into(), editor.style.size, &runs, None);
            if editor.cuts_long_value(window) && line.width() > bounds.size.width {
                let (cut, cut_runs) = window
                    .text_system()
                    .line_wrapper(editor.font(), editor.style.size)
                    .truncate_line(
                        display.into(),
                        bounds.size.width,
                        "\u{2026}",
                        &runs,
                        TruncateFrom::End,
                    );
                line = window.text_system().shape_line(cut, editor.style.size, &cut_runs, None);
            }
            if multiline && !placeholder && line.width() > bounds.size.width {
                let wrapped = text_system
                    .shape_text(
                        line.text.clone(),
                        editor.style.size,
                        &runs,
                        Some(bounds.size.width),
                        None,
                    )
                    .expect("the field shaped the same text as a single line");
                let wrapped = &wrapped[0];
                let mut cursor = line.cursor();
                let mut row_start = start;
                let mut edges = wrapped
                    .wrap_boundaries
                    .iter()
                    .map(|boundary| {
                        wrapped.unwrapped_layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix]
                            .index
                    })
                    .collect::<Vec<_>>();
                edges.sort_unstable();
                edges.dedup();
                for edge in edges
                    .into_iter()
                    .filter(|edge| *edge > 0 && *edge < text.len())
                    .chain(std::iter::once(text.len()))
                {
                    let row_end = start + edge;
                    rows.push(Row {
                        start: row_start,
                        end: row_end,
                        line: cursor.take_until(edge),
                        secret_offsets: Vec::new(),
                        placeholder: false,
                    });
                    row_start = row_end;
                }
            } else {
                rows.push(Row { start, end, line, secret_offsets, placeholder });
            }
            start = end + 1;
        }

        let viewport = bounds.intersect(&window.content_mask().bounds);
        let pin = editor.pin_cells().map(|cells| (cells, editor.text().len()));
        let mut layout =
            Self { bounds, viewport, rows, height, scroll_x: px(0.), scroll_y: px(0.), pin };
        if editor.is_focused(window) {
            let head = editor.selection().head;
            let (index, row) = layout.row_at(head);
            let cursor = row.x_for(head);
            let max_scroll = (row.width() + px(1.) - bounds.size.width).max(px(0.));
            let previous = editor.layout.as_ref().map_or(px(0.), |layout| layout.scroll_x);
            layout.scroll_x = previous
                .clamp((cursor + px(1.) - bounds.size.width).max(px(0.)), cursor.max(px(0.)))
                .min(max_scroll);

            let caret_top = height * index;
            let max_scroll = (height * layout.rows.len() - bounds.size.height).max(px(0.));
            let previous = editor.layout.as_ref().map_or(px(0.), |layout| layout.scroll_y);
            layout.scroll_y = previous
                .clamp((caret_top + height - bounds.size.height).max(px(0.)), caret_top)
                .min(max_scroll);
        }
        layout
    }

    fn row_at(&self, offset: usize) -> (usize, &Row) {
        let index = self.rows.partition_point(|row| row.start <= offset).saturating_sub(1);
        (index, &self.rows[index])
    }

    fn origin(&self, row: usize) -> Point<Pixels> {
        self.bounds.origin + point(-self.scroll_x, self.height * row - self.scroll_y)
    }

    fn caret_origin(&self, offset: usize) -> Point<Pixels> {
        let (index, row) = self.row_at(offset);
        self.origin(index) + point(row.x_for(offset), px(0.))
    }

    pub(super) fn index_at(&self, position: Point<Pixels>) -> usize {
        if let Some((_, length)) = self.pin {
            return (((position.x - self.bounds.left()) / pin_cells::CELL_STEP).round() as usize)
                .min(length);
        }
        let row = ((position.y - self.bounds.top() + self.scroll_y) / self.height) as usize;
        let row = row.min(self.rows.len() - 1);
        self.rows[row].index_at(position.x - self.origin(row).x)
    }

    pub(super) fn vertical_neighbor(&self, offset: usize, down: bool) -> usize {
        let (index, row) = self.row_at(offset);
        let next = if down { index + 1 } else { index.saturating_sub(1) };
        self.rows.get(next).map_or(offset, |next| next.index_at(row.x_for(offset)))
    }

    pub(super) fn range_bounds(&self, range: Range<usize>) -> Vec<Bounds<Pixels>> {
        if let Some((cells, _)) = self.pin {
            let index = range.start.min(cells - 1);
            let origin = self.bounds.origin + point(pin_cells::CELL_STEP * index, px(0.));
            return vec![Bounds::new(origin, size(pin_cells::CELL_WIDTH, pin_cells::CELL_HEIGHT))];
        }
        if range.is_empty() {
            let mut origin = self.caret_origin(range.start);
            origin.x = origin.x.clamp(self.viewport.left(), self.viewport.right());
            return vec![Bounds::new(origin, size(px(1.), self.height))];
        }
        let (first, _) = self.row_at(range.start);
        let (last, _) = self.row_at(range.end);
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
        let selection = editor.selection().range();
        let theme = editor.theme(cx);
        let text_color = editor.ink(theme);
        let accent = theme.accent();
        window.with_content_mask(Some(ContentMask { bounds: self.viewport }), |window| {
            if focused && !selection.is_empty() {
                let color = theme.text_selection();
                for bounds in self.range_bounds(selection.clone()) {
                    window.paint_quad(fill(bounds, color));
                }
            }
            for (index, row) in self.rows.iter().enumerate() {
                row.paint(self.origin(index), self.height, text_color, window, cx);
            }
            if let Some(marked) = editor.marked() {
                for mut bounds in self.range_bounds(marked) {
                    bounds.origin.y = bounds.bottom() - px(1.);
                    bounds.size.height = px(1.);
                    window.paint_quad(fill(bounds, accent));
                }
            }
        });
        if focused && selection.is_empty() && editor.shows_caret() {
            let origin = self.caret_origin(selection.start) - point(CARET_RADIUS, px(0.5));
            let bounds = Bounds::new(origin, size(CARET_RADIUS * 2., self.height));
            let mask = ContentMask { bounds: self.bounds.dilate(CARET_RADIUS) };
            window.with_content_mask(Some(mask), |window| {
                window.paint_quad(fill(bounds, accent).corner_radii(CARET_RADIUS));
            });
        }
    }
}
