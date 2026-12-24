//! The Automatic section: the run's band of identifiers with what it matched beneath.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::{FolderCheckWords, LocalizedFailure, NeedsYouWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCandidateCards, BridgeCandidateRuntimeSnapshot, BridgeError, BridgeIdentifyState,
    BridgeLookupStep, BridgeNeedsYouReason, BridgeShownIdentifyState,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonAction,
    ButtonKind, ButtonSize, GpuiButton, GpuiDivider, GpuiErrorLine, WindowAction,
};
use bae_gpui_services::{candidate_pane_state::CandidatePaneState, identify_state::IdentifyFacts};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, ScrollHandle, SharedString, StatefulInteractiveElement,
    Styled, Window,
};

use crate::{
    find_online_empty_zone::FindOnlineEmptyZone, find_online_error_notice::FindOnlineErrorNotice,
    find_online_failure_lines::FindOnlineFailureLines,
    find_online_result_area::FindOnlineResultArea, find_online_search_results::ShownPick,
    GpuiAnswerAction, GpuiIdentifierBand, GpuiNarrowedOut, GpuiPressingNote, GpuiPressingTable,
    GpuiReleaseCard, GpuiReleaseGroup, IdentifierBandActions, IdentifierBandWindow,
    PressingActions, PressingColumns, SearchManuallyButton,
};

/// What the section shows, from the reads of the candidate and what else the pane knows of it.
#[derive(Debug, Clone, Default)]
pub(crate) struct ShownAutomatic {
    /// None until the read of what identification is doing has answered.
    pub runtime: Option<Result<BridgeCandidateRuntimeSnapshot, BridgeError>>,
    pub cards: Option<Result<BridgeCandidateCards, BridgeError>>,
    pub needs_you: Option<BridgeNeedsYouReason>,
    pub pick: ShownPick,
    pub importing: bool,
    /// Off for the pane of a candidate the person has left.
    pub enabled: bool,
    /// Whether any catalog can be asked.
    pub has_source: bool,
}

impl ShownAutomatic {
    pub(crate) fn state(&self) -> Option<&BridgeShownIdentifyState> {
        self.runtime.as_ref()?.as_ref().ok().map(|runtime| &runtime.identify_state)
    }

    pub(crate) fn has_groups(&self) -> bool {
        matches!(&self.runtime, Some(Ok(runtime)) if runtime.has_groups)
    }

    pub(crate) fn area(&self) -> FindOnlineResultArea {
        FindOnlineResultArea::of(self.state(), self.has_groups())
    }

    fn facts(&self) -> Option<&BridgeIdentifyState> {
        match self.state()? {
            BridgeShownIdentifyState::State { state } => Some(state),
            BridgeShownIdentifyState::Queued => None,
        }
    }
}

/// What the section's controls ask of the pane's host.
#[derive(Clone)]
pub(crate) struct AutomaticActions {
    pub band: IdentifierBandActions,
    pub search_manually: WindowAction,
    pub cancel_identification: Option<WindowAction>,
    pub keep_own_draft: Option<WindowAction>,
    pub link_shared_album: Option<WindowAction>,
    pub open_settings: WindowAction,
    pub pressings: PressingActions,
}

#[derive(Clone)]
struct Focus {
    search_manually: FocusHandle,
    open_settings: FocusHandle,
    cancel: FocusHandle,
    keep: FocusHandle,
    link: FocusHandle,
    narrowed: FocusHandle,
    retry: FocusHandle,
    details: FocusHandle,
}

pub(crate) struct FindOnlineAutomaticSection<H: ImageCore> {
    shown: ShownAutomatic,
    actions: AutomaticActions,
    window: IdentifierBandWindow,
    images: ImageStore<H>,
    band: Option<Entity<GpuiIdentifierBand>>,
    /// The candidate's pane, which keeps whether the set aside rows show.
    pane: Entity<CandidatePaneState>,
    focus: Focus,
    scroll: ScrollHandle,
}

impl<H: ImageCore> FindOnlineAutomaticSection<H> {
    pub(crate) fn new(
        shown: ShownAutomatic,
        actions: AutomaticActions,
        band_window: IdentifierBandWindow,
        images: ImageStore<H>,
        pane: Entity<CandidatePaneState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&pane, |_, _, cx| cx.notify()).detach();
        cx.observe(&band_window.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&band_window.theme, |_, _, cx| cx.notify()).detach();
        let focus = Focus {
            search_manually: cx.focus_handle(),
            open_settings: cx.focus_handle(),
            cancel: cx.focus_handle(),
            keep: cx.focus_handle(),
            link: cx.focus_handle(),
            narrowed: cx.focus_handle(),
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
        };
        let mut section = Self {
            shown: ShownAutomatic::default(),
            actions,
            window: band_window,
            images,
            band: None,
            pane,
            focus,
            scroll: ScrollHandle::new(),
        };
        section.show(shown, window, cx);
        section
    }

    pub(crate) fn show(
        &mut self,
        shown: ShownAutomatic,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.shown = shown;
        let run = self.shown.facts().and_then(IdentifyFacts::run).cloned();
        let enabled = self.shown.enabled;
        match (run, &self.band) {
            (Some(run), Some(band)) => band.update(cx, |band, cx| {
                band.show(run, window, cx);
                band.set_enabled(enabled, window, cx);
            }),
            (Some(run), None) => {
                let actions = self.actions.band.clone();
                let band_window = self.window.clone();
                let band = cx.new(|cx| {
                    let mut band = GpuiIdentifierBand::new(run, actions, band_window, window, cx);
                    band.set_enabled(enabled, window, cx);
                    band
                });
                self.band = Some(band);
            }
            (None, _) => self.band = None,
        }
        cx.notify();
    }

    /// The sentence heading a page whose folder waits on the person, where the page lists what
    /// was found or found nothing.
    fn sentence(&self, strings: &Strings) -> Option<SharedString> {
        match self.shown.area() {
            FindOnlineResultArea::Matches
            | FindOnlineResultArea::AwaitingCatalogNumber
            | FindOnlineResultArea::NoMatch => {
                Some(self.shown.needs_you?.sentence(strings).into_owned().into())
            }
            FindOnlineResultArea::Identifying
            | FindOnlineResultArea::Failures
            | FindOnlineResultArea::NotStarted
            | FindOnlineResultArea::Queued
            | FindOnlineResultArea::NoClues
            | FindOnlineResultArea::Error
            | FindOnlineResultArea::NotRead => None,
        }
    }

    fn search_manually(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let press = self.actions.search_manually.clone();
        SearchManuallyButton { focus: &self.focus.search_manually }.element(
            theme,
            strings,
            move |window, cx| press(window, cx),
            cx,
        )
    }

    /// The way to answer a folder waiting on the person with its own draft, worded for whether
    /// the page offered releases to pick from.
    fn keep_own_draft(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Option<AnyElement> {
        let needs_you = self.shown.needs_you?;
        let keep = self.actions.keep_own_draft.clone()?;
        let (title, subtitle) = if needs_you.offered_releases() {
            (
                text!(strings, Localizable, "None of these"),
                text!(strings, Localizable, "Keep my info; it is not in the catalogs"),
            )
        } else {
            (
                text!(strings, Localizable, "Keep my info"),
                text!(strings, Localizable, "It is not in the catalogs"),
            )
        };
        let action = GpuiAnswerAction {
            id: "find-online-keep-own-draft".into(),
            title: title.into_owned().into(),
            subtitle: subtitle.into_owned().into(),
            off: self.shown.importing || !self.shown.enabled,
            focus: &self.focus.keep,
        };
        Some(action.element(theme, move |window, cx| keep(window, cx), cx))
    }

    /// The way to answer a folder whose copy is one of several pressings of one album, without
    /// saying which.
    fn link_shared_album(
        &self,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Option<AnyElement> {
        let offered = self.shown.facts().is_some_and(IdentifyFacts::offers_shared_album);
        let link = self.actions.link_shared_album.clone().filter(|_| offered)?;
        let action = GpuiAnswerAction {
            id: "find-online-link-shared-album".into(),
            title: text!(strings, Localizable, "Not sure").into_owned().into(),
            subtitle: text!(
                strings,
                Localizable,
                "Use what these releases share; leave the rest as is"
            )
            .into_owned()
            .into(),
            off: self.shown.importing || !self.shown.enabled,
            focus: &self.focus.link,
        };
        Some(action.element(theme, move |window, cx| link(window, cx), cx))
    }

    fn narrowed_out(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Option<AnyElement> {
        let count = self.shown.facts().map_or(0, IdentifyFacts::narrowed_out_count);
        if count == 0 {
            return None;
        }
        let pane = self.pane.clone();
        let line = GpuiNarrowedOut {
            count,
            expanded: self.pane.read(cx).shows_set_aside(),
            focus: self.focus.narrowed.clone(),
            theme,
        };
        Some(line.element(
            "find-online-narrowed-out",
            strings,
            move |expanded, _, cx| {
                pane.update(cx, |pane, cx| pane.show_set_aside(expanded, cx));
            },
            cx,
        ))
    }

    /// The matches as the pressing table, or a failed read of them.
    fn matches(
        &self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let groups = match self.shown.cards.as_ref()? {
            Ok(cards) => &cards.groups,
            Err(error) => {
                let line = error.localized_line(strings)?;
                return Some(
                    GpuiErrorLine::element("find-online-cards-error", line, theme, cx)
                        .into_any_element(),
                );
            }
        };
        let kinds = self
            .shown
            .facts()
            .and_then(IdentifyFacts::run)
            .map_or_else(Vec::new, |run| run.found_kinds.clone());
        let shows_narrowed_out = self.pane.read(cx).shows_set_aside();
        let columns = PressingColumns::measure(
            &kinds,
            groups
                .iter()
                .flat_map(|group| GpuiReleaseGroup::shown(group, shows_narrowed_out))
                .flat_map(|(_, rows)| rows),
            strings,
            window,
        );
        let loading = self.shown.pick.loading();
        let mut actions = self.actions.pressings.clone();
        if !self.shown.enabled {
            actions.pick = Rc::new(|_, _, _| {});
        }
        let mut albums = Vec::new();
        for group in groups {
            let cover = GpuiReleaseCard::cover(
                SharedString::from(format!("find-online-cover:{}", group.id)),
                group.cover_art.as_ref(),
                &self.images,
                theme,
                strings,
                window,
                cx,
            );
            let album = GpuiReleaseGroup {
                group,
                cover,
                shows_narrowed_out,
                importing: self.shown.importing || !self.shown.enabled,
                loading: loading.as_ref(),
                failure: self.shown.pick.failure.as_ref(),
                actions: &actions,
                theme,
            };
            albums.extend(album.element(&columns, strings, window, cx));
        }
        Some(GpuiPressingTable { columns: &columns, theme }.element(albums, strings, cx))
    }

    /// What goes under the band, or under the sentence where there is no band.
    fn below_band(
        &self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let retry = self.actions.band.retry_failed.clone();
        let failure_lines = match self.shown.facts() {
            Some(BridgeIdentifyState::Failed { failure_lines, .. }) => failure_lines.as_ref(),
            _ => None,
        };
        // Each part under the matches stands a group apart from the one above it.
        let padded = |content: AnyElement| {
            div()
                .w_full()
                .px(ThemeSpace::GROUP)
                .pt(ThemeSpace::GROUP)
                .child(content)
                .into_any_element()
        };
        let direction = TextDirection::translated(strings);
        let note = |text: SharedString, warning: bool, cx: &App| {
            GpuiPressingNote { text, warning }.element(theme, direction, cx).into_any_element()
        };
        let mut lines = Vec::new();
        match self.shown.area() {
            FindOnlineResultArea::Identifying => {
                if self.shown.has_groups() {
                    lines.extend(self.matches(theme, strings, window, cx).map(padded));
                    lines.extend(self.narrowed_out(theme, strings, cx).map(padded));
                }
                lines.push(div().h(ThemeSpace::GROUP).into_any_element());
            }
            FindOnlineResultArea::Matches => {
                lines.extend(self.matches(theme, strings, window, cx).map(padded));
                // The run picked a release and could not apply it, and the band has no failed
                // cell to offer the retry.
                if let Some(failures) = failure_lines.and_then(|lines| lines.pick_failures.as_ref())
                {
                    let retry = retry.clone();
                    let failures = FindOnlineFailureLines {
                        failures,
                        follows_band: true,
                        retry_focus: &self.focus.retry,
                    };
                    lines.push(failures.element(
                        theme,
                        strings,
                        move |window, cx| retry(window, cx),
                        cx,
                    ));
                }
                if self.shown.needs_you.is_none() {
                    let check = self.shown.facts().and_then(IdentifyFacts::folder_check);
                    if let Some(words) = check.and_then(|check| check.line(strings)) {
                        lines.push(padded(note(words.into(), true, cx)));
                    }
                }
                lines.extend(self.link_shared_album(theme, strings, cx).map(padded));
                lines.extend(self.narrowed_out(theme, strings, cx).map(padded));
                for missing in failure_lines.iter().flat_map(|lines| &lines.missing_searches) {
                    let source = bridge_catalog_name(missing.source);
                    let words = text!(
                        strings,
                        Localizable,
                        "%@ %@ results are missing from this list.",
                        source.as_str(),
                        step_label(missing.step, strings).as_ref()
                    );
                    lines.push(padded(note(words.into_owned().into(), false, cx)));
                }
                lines.extend(self.keep_own_draft(theme, strings, cx).map(padded));
                lines.push(div().h(ThemeSpace::GROUP).into_any_element());
            }
            FindOnlineResultArea::NoMatch => {
                let words = text!(strings, Localizable, "No results").into_owned();
                let mut zone = vec![secondary(words, theme, cx)];
                zone.push(self.search_manually(theme, strings, cx));
                zone.extend(self.keep_own_draft(theme, strings, cx));
                lines.push(FindOnlineEmptyZone::element(zone));
            }
            FindOnlineResultArea::Failures => match failure_lines {
                Some(found) => {
                    let failures = FindOnlineFailureLines {
                        failures: &found.all,
                        follows_band: self.band.is_some(),
                        retry_focus: &self.focus.retry,
                    };
                    lines.push(failures.element(
                        theme,
                        strings,
                        move |window, cx| retry(window, cx),
                        cx,
                    ));
                }
                None => lines.push(div().h(ThemeSpace::GROUP).into_any_element()),
            },
            FindOnlineResultArea::AwaitingCatalogNumber => {
                let zone = self.keep_own_draft(theme, strings, cx);
                lines.push(FindOnlineEmptyZone::element(zone));
            }
            FindOnlineResultArea::NotStarted
            | FindOnlineResultArea::Queued
            | FindOnlineResultArea::NoClues
            | FindOnlineResultArea::Error
            | FindOnlineResultArea::NotRead => {}
        }
        lines
    }

    /// A section with no band and no matches to list, which has no scrolling area.
    fn zone(
        &self,
        area: FindOnlineResultArea,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Option<AnyElement> {
        match area {
            FindOnlineResultArea::NotStarted => {
                let zone = if self.shown.has_source {
                    vec![self.search_manually(theme, strings, cx)]
                } else {
                    let words = text!(strings, Localizable, "No source to search").into_owned();
                    let label = text!(strings, Localizable, "Open settings").into_owned();
                    let open = self.actions.open_settings.clone();
                    let button = GpuiButton {
                        kind: ButtonKind::Primary,
                        size: ButtonSize::Small,
                        ..Default::default()
                    }
                    .element(
                        Control::new("find-online-open-settings", label, &self.focus.open_settings),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| open(window, cx),
                        cx,
                    );
                    vec![secondary(words, theme, cx), button.into_any_element()]
                };
                Some(FindOnlineEmptyZone::element(zone))
            }
            FindOnlineResultArea::Queued => {
                let words = text!(strings, Localizable, "Queued to be identified").into_owned();
                let mut zone = vec![secondary(words, theme, cx)];
                if let Some(cancel) = self.actions.cancel_identification.clone() {
                    let label = text!(strings, Localizable, "Cancel").into_owned();
                    let button = GpuiButton { size: ButtonSize::Small, ..Default::default() }
                        .element(
                            Control::new("find-online-cancel", label, &self.focus.cancel)
                                .enabled(self.shown.enabled),
                            theme,
                            ButtonAction::Press,
                            move |window, cx| cancel(window, cx),
                            cx,
                        );
                    zone.push(button.into_any_element());
                }
                Some(FindOnlineEmptyZone::element(zone))
            }
            FindOnlineResultArea::NoClues => {
                let mut zone = vec![match self.shown.needs_you {
                    Some(needs_you) => FindOnlineEmptyZone::words(shot_text(
                        needs_you.sentence(strings).into_owned(),
                        cx,
                    )),
                    None => {
                        let words = text!(
                            strings,
                            Localizable,
                            "No Disc ID, barcode, or catalog number found"
                        )
                        .into_owned();
                        secondary(words, theme, cx)
                    }
                }];
                zone.push(self.search_manually(theme, strings, cx));
                zone.extend(self.keep_own_draft(theme, strings, cx));
                Some(FindOnlineEmptyZone::element(zone))
            }
            FindOnlineResultArea::Identifying
            | FindOnlineResultArea::Matches
            | FindOnlineResultArea::NoMatch
            | FindOnlineResultArea::AwaitingCatalogNumber
            | FindOnlineResultArea::Failures
            | FindOnlineResultArea::Error
            | FindOnlineResultArea::NotRead => None,
        }
    }
}

impl<H: ImageCore> Render for FindOnlineAutomaticSection<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.window.theme.read(cx).theme();
        let strings = self.window.strings.clone();
        strings.update(cx, |strings, cx| self.body(theme, strings, window, cx))
    }
}

impl<H: ImageCore> FindOnlineAutomaticSection<H> {
    fn body(
        &self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        if let Some(Err(error)) = &self.shown.runtime {
            let line = error.localized_line(strings);
            return div()
                .size_full()
                .p(ThemeSpace::GROUP)
                .children(line.map(|line| {
                    GpuiErrorLine::element("find-online-runtime-error", line, theme, cx)
                }))
                .into_any_element();
        }
        let area = self.shown.area();
        if let Some(zone) = self.zone(area, theme, strings, cx) {
            return div().size_full().child(zone).into_any_element();
        }
        match area {
            FindOnlineResultArea::NotRead => div().size_full().into_any_element(),
            FindOnlineResultArea::Error => {
                let Some(BridgeIdentifyState::Error { failure }) = self.shown.facts() else {
                    return div().into_any_element();
                };
                let retry = self.actions.band.retry_failed.clone();
                let notice = FindOnlineErrorNotice {
                    failure,
                    details_focus: &self.focus.details,
                    retry_focus: &self.focus.retry,
                    stack: &self.window.stack,
                };
                notice.element(
                    strings,
                    &self.window.strings,
                    theme,
                    move |window, cx| retry(window, cx),
                    cx,
                )
            }
            _ => {
                let mut content = Vec::new();
                let sentence = self.sentence(strings);
                if let Some(sentence) = sentence.clone() {
                    content.push(
                        GpuiThemeTextStyle::BODY
                            .styled_div(true)
                            .w_full()
                            .px(ThemeSpace::GROUP)
                            .pt(ThemeSpace::INLINE)
                            .pb(ThemeSpace::GROUP)
                            .child(shot_text(sentence, cx))
                            .into_any_element(),
                    );
                    content.push(inset_rule(theme, window));
                }
                if let Some(band) = &self.band {
                    let top =
                        if sentence.is_none() { ThemeSpace::INLINE } else { ThemeSpace::GROUP };
                    content.push(
                        div()
                            .w_full()
                            .px(ThemeSpace::GROUP)
                            .pt(top)
                            .pb(ThemeSpace::GROUP)
                            .child(band.clone())
                            .into_any_element(),
                    );
                    content.push(inset_rule(theme, window));
                }
                content.extend(self.below_band(theme, strings, window, cx));
                div()
                    .id("find-online-automatic-scroll")
                    .debug_selector(|| "find-online-automatic-scroll".into())
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .children(content)
                    .into_any_element()
            }
        }
    }
}

fn inset_rule(theme: GpuiTheme, window: &Window) -> AnyElement {
    div()
        .w_full()
        .px(ThemeSpace::GROUP)
        .child(GpuiDivider::horizontal().element(theme, window))
        .into_any_element()
}

fn secondary(words: String, theme: GpuiTheme, cx: &App) -> AnyElement {
    div()
        .text_center()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .child(shot_text(words, cx))
        .into_any_element()
}

/// What a step of identification is called inside a sentence.
fn step_label(step: BridgeLookupStep, strings: &Strings) -> SharedString {
    let words = match step {
        BridgeLookupStep::DiscId => text!(strings, Localizable, "Disc ID"),
        BridgeLookupStep::Barcode => text!(strings, Localizable, "barcode"),
        BridgeLookupStep::Catalog => text!(strings, Localizable, "catalog number"),
        BridgeLookupStep::Isrc => text!(strings, Localizable, "ISRC"),
        BridgeLookupStep::TitleSearch => text!(strings, Localizable, "title search"),
        BridgeLookupStep::Pressing => text!(strings, Localizable, "pressing lookup"),
    };
    words.into_owned().into()
}
