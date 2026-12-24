//! A typed search's results under its form.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, LookupFailureWords, SourceNamed},
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeLookupCatalog, BridgeReleaseGroup, BridgeSearchStatus, BridgeSourceSearch,
    BridgeSourceSearchEntry, BridgeTypedSearchHead,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    shot_elements::shot_text, splice_changed, view_work_counter::ViewWorkCounter, WindowAction,
};
use bae_gpui_services::candidate_picks::{LoadingPick, ReleaseSelectionFailure};
use gpui::{
    div, list, px, AnyElement, App, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ListAlignment, ListState, ParentElement, Render, SharedString, Styled, Window,
};

use crate::{
    release_group::{section_heading, GroupLine},
    GpuiPressingRow, GpuiReleaseCard, GpuiReleaseGroup, GpuiSearchSourceLine, PressingActions,
    PressingColumns, SearchSourceStatus,
};

/// How far past the visible lines the list lays out more of them.
const OVERDRAW: gpui::Pixels = px(200.);

/// What a typed search has answered.
#[derive(Debug, Clone)]
pub(crate) struct ShownSearch {
    pub head: BridgeTypedSearchHead,
    pub sources: Vec<BridgeSourceSearchEntry>,
    pub groups: Vec<BridgeReleaseGroup>,
}

/// What a pick of one of the rows is doing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShownPick {
    /// The release the person's pick is read for, with the step core is at.
    pub loading: Option<(
        bae_gpui_bae_kit::BridgeLookupRef,
        Option<bae_gpui_bae_kit::BridgeCatalogApplyStep>,
    )>,
    pub failure: Option<ReleaseSelectionFailure>,
}

impl ShownPick {
    pub(crate) fn loading(&self) -> Option<LoadingPick<'_>> {
        self.loading.as_ref().map(|(release, step)| LoadingPick { release, step: step.as_ref() })
    }
}

/// One line of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// Why the barcode asked for names no product.
    Unusable,
    /// One line of a group, counted as the group lists them.
    Group { group: usize, line: usize },
    /// No catalog named a release.
    NoMatches,
    /// A catalog still searching, or failed.
    Source(usize),
}

/// The results as one list of variable height, which lays out the lines in view. Each pressing
/// has a key of its own, so a catalog's results arriving keep what stands.
pub(crate) struct FindOnlineSearchResults<H: ImageCore> {
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    actions: PressingActions,
    retry: WindowAction,
    search: ShownSearch,
    pick: ShownPick,
    importing: bool,
    lines: Vec<Line>,
    keys: Vec<SharedString>,
    /// Measured from the groups at the first draw that shows them.
    columns: Option<Rc<PressingColumns>>,
    retry_focus: Vec<(BridgeLookupCatalog, FocusHandle)>,
    list: ListState,
}

impl<H: ImageCore> FindOnlineSearchResults<H> {
    pub(crate) fn new(
        search: ShownSearch,
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        actions: PressingActions,
        retry: WindowAction,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&strings, |results, _, cx| results.measure_again(cx)).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let mut results = Self {
            images,
            strings,
            theme,
            actions,
            retry,
            search,
            pick: ShownPick::default(),
            importing: false,
            lines: Vec::new(),
            keys: Vec::new(),
            columns: None,
            retry_focus: Vec::new(),
            list: ListState::new(0, ListAlignment::Top, OVERDRAW),
        };
        results.follow_lines(cx);
        results
    }

    /// Draw what the search has answered.
    pub(crate) fn show(&mut self, search: ShownSearch, cx: &mut Context<Self>) {
        self.columns = None;
        self.search = search;
        self.follow_lines(cx);
        cx.notify();
    }

    /// Draw what the picks are doing, and whether an import has taken the folder.
    pub(crate) fn show_pick(&mut self, pick: ShownPick, importing: bool, cx: &mut Context<Self>) {
        if pick == self.pick && importing == self.importing {
            return;
        }
        self.pick = pick;
        self.importing = importing;
        self.list.remeasure();
        cx.notify();
    }

    fn retry_focus(&self, source: BridgeLookupCatalog) -> Option<&FocusHandle> {
        self.retry_focus.iter().find(|(of, _)| *of == source).map(|(_, focus)| focus)
    }

    fn measure_again(&mut self, cx: &mut Context<Self>) {
        self.columns = None;
        self.list.remeasure();
        cx.notify();
    }

    fn follow_lines(&mut self, cx: &mut Context<Self>) {
        let mut lines = Vec::new();
        let mut keys: Vec<SharedString> = Vec::new();
        if self.search.head.unusable_barcode.is_some() {
            lines.push(Line::Unusable);
            keys.push("unusable".into());
        }
        for (group, found) in self.search.groups.iter().enumerate() {
            for (line, drawn) in GpuiReleaseGroup::lines(found, false).into_iter().enumerate() {
                lines.push(Line::Group { group, line });
                keys.push(line_key(found, drawn).into());
            }
        }
        if self.search.head.status == BridgeSearchStatus::NoMatches {
            lines.push(Line::NoMatches);
            keys.push("no-matches".into());
        }
        for (source, entry) in self.search.sources.iter().enumerate() {
            match entry.state {
                BridgeSourceSearch::Searching
                | BridgeSourceSearch::Failed { .. }
                | BridgeSourceSearch::Error { .. } => {
                    lines.push(Line::Source(source));
                    keys.push(format!("source:{:?}", entry.source).into());
                    if self.retry_focus(entry.source).is_none() {
                        self.retry_focus.push((entry.source, cx.focus_handle()));
                    }
                }
                BridgeSourceSearch::Done { .. }
                | BridgeSourceSearch::NotConfigured
                | BridgeSourceSearch::Off => {}
            }
        }
        splice_changed(&self.list, 0, &self.keys, &keys);
        // A line that stays can have changed, as a source line that failed has.
        self.list.remeasure();
        self.keys = keys;
        self.lines = lines;
    }

    fn line(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let columns = self.columns.clone().expect("the columns are measured before the lines");
        let Some(line) = self.lines.get(index).copied() else {
            return div().into_any_element();
        };
        let mut space = ThemeSpace::LINE;
        let content = match line {
            Line::Unusable => {
                let strings = self.strings.read(cx);
                let reason = self.search.head.unusable_barcode.expect("the line states a reason");
                space = ThemeSpace::GROUP;
                detail_line(reason.text(strings), theme, cx)
            }
            Line::Group { group, line } => {
                let found = &self.search.groups[group];
                let loading = self.pick.loading();
                let drawn = GpuiReleaseGroup::lines(found, false)[line];
                if let GroupLine::Card = drawn {
                    space = ThemeSpace::SECTION;
                }
                let strings = self.strings.clone();
                strings.update(cx, |strings, cx| match drawn {
                    GroupLine::Card => {
                        let cover = GpuiReleaseCard::cover(
                            SharedString::from(format!("search-cover:{}", found.id)),
                            found.cover_art.as_ref(),
                            &self.images,
                            theme,
                            strings,
                            window,
                            cx,
                        );
                        GpuiReleaseGroup::card(found, cover, &columns, theme, strings, window, cx)
                    }
                    GroupLine::Heading(album) => {
                        section_heading(found, album, &self.actions, theme, strings, window, cx)
                    }
                    GroupLine::Pressing(pressing) => GpuiPressingRow {
                        pressing,
                        importing: self.importing,
                        loading: loading.as_ref(),
                        failure: self.pick.failure.as_ref(),
                        actions: &self.actions,
                        theme,
                    }
                    .element(&columns, strings, window, cx),
                })
            }
            Line::NoMatches => {
                let words =
                    text!(self.strings.read(cx), Localizable, "No matches. Try different terms.")
                        .into_owned();
                space = ThemeSpace::SECTION;
                detail_line(words, theme, cx)
            }
            Line::Source(source) => {
                let entry = &self.search.sources[source];
                let strings = self.strings.read(cx);
                let catalog = entry.source.name(strings);
                let focus = self.retry_focus(entry.source).expect("a failed source has a focus");
                let status = match &entry.state {
                    BridgeSourceSearch::Searching => SearchSourceStatus::Searching,
                    BridgeSourceSearch::Failed { failure } => SearchSourceStatus::Failed {
                        reason: failure.badge_line(strings).into(),
                        retry_focus: focus,
                    },
                    BridgeSourceSearch::Error { failure } => SearchSourceStatus::Failed {
                        reason: failure.detail.clone().into(),
                        retry_focus: focus,
                    },
                    BridgeSourceSearch::Done { .. }
                    | BridgeSourceSearch::NotConfigured
                    | BridgeSourceSearch::Off => unreachable!("only these sources have a line"),
                };
                let retry = self.retry.clone();
                space = ThemeSpace::INLINE;
                GpuiSearchSourceLine {
                    id: SharedString::from(format!("search-source:{:?}", entry.source)).into(),
                    catalog: catalog.into_owned().into(),
                    status,
                }
                .element(theme, strings, move |window, cx| retry(window, cx), cx)
            }
        };
        let space = if index == 0 { ThemeSpace::COMPACT } else { space };
        div().w_full().px(ThemeSpace::GROUP).pt(space).child(content).into_any_element()
    }
}

impl<H: ImageCore> Render for FindOnlineSearchResults<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        if self.columns.is_none() {
            let strings = self.strings.read(cx);
            let pressings = self
                .search
                .groups
                .iter()
                .flat_map(|group| GpuiReleaseGroup::shown(group, false))
                .flat_map(|(_, rows)| rows);
            self.columns = Some(Rc::new(PressingColumns::measure(&[], pressings, strings, window)));
        }
        let lines = list(
            self.list.clone(),
            cx.processor(|results, index, window, cx| results.line(index, window, cx)),
        );
        div()
            .debug_selector(|| "find-online-search-results".into())
            .size_full()
            .child(lines.size_full())
    }
}

/// A key that names one line of a group for as long as the line shows.
fn line_key(group: &BridgeReleaseGroup, line: GroupLine) -> String {
    match line {
        GroupLine::Card => format!("card:{}", group.id),
        GroupLine::Heading(album) => format!("heading:{}:{}", group.id, album.title),
        GroupLine::Pressing(pressing) => {
            let record = &pressing.pick.record;
            format!("row:{}:{:?}:{}", group.id, record.catalog, record.key)
        }
    }
}

fn detail_line(words: String, theme: bae_gpui_bae_kit::theme::GpuiTheme, cx: &App) -> AnyElement {
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .child(shot_text(words, cx))
        .into_any_element()
}
