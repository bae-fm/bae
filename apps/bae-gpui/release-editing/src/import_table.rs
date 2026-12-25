//! The release editor's track table, in the import pane and in the Edit release sheet alike: a
//! heading for each side or disc, then its runs, each a track row or a CUE sheet's caption over
//! the rows it carves.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::HeadingText,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
    BridgeSheetGroup, BridgeTrackTableRow, BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonSources};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiEyebrow};
use gpui::{
    div, px, AnyView, App, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, Subscription, Window,
};

use crate::{
    clipped_rows::ClippedRows,
    import_track_row::TRACK_ROW_HEIGHT,
    track_columns::{TrackColumns, TrackColumnsLine},
    GpuiImportSheetCaption, GpuiImportTrackRow, TrackTableSetup,
};

/// The line of the columns' headings, an eyebrow tall.
const HEADINGS_HEIGHT: Pixels = px(14.);

pub struct GpuiImportTable<S, H> {
    setup: TrackTableSetup<S, H>,
    sides: Vec<BridgeTrackTableSide>,
    /// Each track's row, by the track's id, so that an answer keeps the field a person is in.
    rows: HashMap<String, Entity<GpuiImportTrackRow<S, H>>>,
    /// Off while the release takes no change.
    enabled: bool,
    _observe: [Subscription; 2],
}

impl<S: PersonSources, H: ImageCore> GpuiImportTable<S, H> {
    pub fn new(
        setup: TrackTableSetup<S, H>,
        sides: Vec<BridgeTrackTableSide>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = [
            cx.observe(setup.theme(), |_, _, cx| cx.notify()),
            cx.observe(setup.strings(), |_, _, cx| cx.notify()),
        ];
        let mut table = Self {
            setup,
            sides: Vec::new(),
            rows: HashMap::new(),
            enabled: true,
            _observe: observe,
        };
        table.set_sides(sides, window, cx);
        table
    }

    /// Takes the sides of a new answer. A track keeps its row, which renders again only where
    /// the answer changes it. A row is its id and its audio together, as core finds it: the
    /// row of an id that now plays other audio leaves, and a new row takes its place.
    pub fn set_sides(
        &mut self,
        sides: Vec<BridgeTrackTableSide>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut left = std::mem::take(&mut self.rows);
        for row in tracks(&sides) {
            let id = row.track.id.clone();
            let same = left.get(&id).is_some_and(|kept| kept.read(cx).plays(&row.track, cx));
            let kept = match same.then(|| left.remove(&id)).flatten() {
                Some(kept) => {
                    kept.update(cx, |kept, cx| kept.set_row(row.clone(), window, cx));
                    kept
                }
                None => {
                    let (setup, row) = (self.setup.clone(), row.clone());
                    let enabled = self.enabled;
                    cx.new(|cx| {
                        let mut row = GpuiImportTrackRow::new(setup, row, window, cx);
                        row.set_enabled(enabled, window, cx);
                        row
                    })
                }
            };
            self.rows.insert(id, kept);
        }
        for gone in left.into_values() {
            gone.update(cx, |gone, cx| gone.leave(window, cx));
        }
        self.sides = sides;
        cx.notify();
    }

    /// Turns the rows' fields and buttons and the sheets' menus off while the release takes no
    /// change.
    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        for row in self.rows.values() {
            row.update(cx, |row, cx| row.set_enabled(enabled, window, cx));
        }
        cx.notify();
    }

    /// What the table shows, from its top.
    fn lines(&self, strings: &Strings) -> Vec<Line> {
        let mut lines = vec![Line::Headings];
        let mut headed = false;
        for side in &self.sides {
            let words = side.side.heading_text(strings);
            if !words.is_empty() {
                lines.push(Line::Side { words: words.into(), first: !headed });
                headed = true;
            }
            for run in &side.runs {
                let rows = match run {
                    BridgeTrackTableRun::Track { row } => std::slice::from_ref(row),
                    BridgeTrackTableRun::Sheet { sheet, rows } => {
                        lines.push(Line::Sheet(Box::new(sheet.clone())));
                        rows
                    }
                };
                lines.extend(rows.iter().map(|row| {
                    let view = self.rows[&row.track.id].clone();
                    Line::Track(view.into())
                }));
            }
        }
        lines
    }
}

/// The rows of every side, in the table's order.
fn tracks(sides: &[BridgeTrackTableSide]) -> impl Iterator<Item = &BridgeTrackTableRow> {
    sides.iter().flat_map(|side| &side.runs).flat_map(|run| match run {
        BridgeTrackTableRun::Track { row } => std::slice::from_ref(row),
        BridgeTrackTableRun::Sheet { rows, .. } => rows,
    })
}

enum Line {
    Headings,
    /// A side's or disc's heading.
    Side {
        words: SharedString,
        first: bool,
    },
    /// The caption over the rows a CUE sheet carves.
    Sheet(Box<BridgeSheetGroup>),
    Track(AnyView),
}

impl Line {
    /// Lines of one kind are as tall as one another.
    fn kind(&self) -> usize {
        match self {
            Self::Headings => 0,
            Self::Side { first: true, .. } => 1,
            Self::Side { first: false, .. } => 2,
            Self::Sheet(_) => 3,
            Self::Track(_) => 4,
        }
    }
}

/// The names that head the five columns.
#[derive(IntoElement)]
struct Headings {
    strings: Entity<Strings>,
    theme: GpuiTheme,
    direction: TextDirection,
}

impl RenderOnce for Headings {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let words = [
            text!(strings, Localizable, "Source").into_owned(),
            text!(strings, Localizable, "Track").into_owned(),
            text!(strings, Core, "ui.import.mapping.column.title").into_owned(),
            text!(strings, Core, "ui.import.mapping.column.artist").into_owned(),
            text!(strings, Core, "ui.import.slots.column.length").into_owned(),
        ];
        let cells = words.map(|words| {
            GpuiEyebrow(words.into())
                .element(self.theme, cx)
                .min_w_0()
                .truncate()
                .into_any_element()
        });
        div().w_full().pb(ThemeSpace::COMPACT).child(TrackColumnsLine::new(
            HEADINGS_HEIGHT,
            self.direction,
            cells,
        ))
    }
}

#[derive(IntoElement)]
struct SideHeading {
    words: SharedString,
    first: bool,
    theme: GpuiTheme,
    direction: TextDirection,
}

impl RenderOnce for SideHeading {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = GpuiEyebrow(self.words).element(self.theme, cx);
        self.direction
            .row(div())
            .w_full()
            .pt(if self.first { ThemeSpace::LINE } else { ThemeSpace::EDGE })
            .pb(ThemeSpace::COMPACT)
            .child(words)
    }
}

impl<S: PersonSources, H: ImageCore> Render for GpuiImportTable<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.setup.theme().read(cx).theme();
        let strings = self.setup.strings().clone();
        let stack = self.setup.stack().clone();
        let direction = stack.read(cx).direction(cx);
        let lines = Rc::new(self.lines(strings.read(cx)));
        let actions = self.setup.actions().clone();
        let enabled = self.enabled;
        let kinds = lines.clone();
        let rows = ClippedRows::new(
            "import-table-rows",
            lines.len(),
            move |line| kinds[line].kind(),
            move |line| match &lines[line] {
                Line::Headings => {
                    Headings { strings: strings.clone(), theme, direction }.into_any_element()
                }
                Line::Side { words, first } => {
                    SideHeading { words: words.clone(), first: *first, theme, direction }
                        .into_any_element()
                }
                Line::Sheet(sheet) => GpuiImportSheetCaption {
                    sheet: (**sheet).clone(),
                    actions: actions.sheet_caption.clone(),
                    stack: stack.clone(),
                    strings: strings.clone(),
                    theme,
                    enabled,
                }
                .into_any_element(),
                Line::Track(row) => {
                    let size = StyleRefinement::default().w_full().h(TRACK_ROW_HEIGHT);
                    row.clone().cached(size).into_any_element()
                }
            },
        );
        // The table fills the width its host leaves it. Narrower than its columns, it scrolls
        // sideways, and a scroll up or down stays the host's.
        let columns =
            div().w_full().min_w(TrackColumns::minimum_table_width()).flex().flex_col().child(rows);
        div()
            .id("import-table")
            .role(Role::Group)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .items_start()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .child(columns)
    }
}
