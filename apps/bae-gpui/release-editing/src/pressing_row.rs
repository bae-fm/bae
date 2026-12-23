//! One pressing under an album's card.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, LookupFailureWords, Stated, StatedValue, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        AppearanceColor, GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle,
        ThemeOpacity, ThemeRadius, ThemeSpace,
    },
    BridgeCatalogApplyStep, BridgeLookupRef, BridgePressing,
};
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    error_details_alert,
    shot_elements::{labelled_image, shot_text},
    GpuiErrorDetailsText, GpuiNotice, NoticeAction, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening, StatusGlyph, WindowAction,
};
use bae_gpui_components::{GpuiProgress, GpuiProgressTrack, ProgressFill, ProgressStep};
use bae_gpui_services::candidate_picks::{LoadingPick, ReleaseSelectionFailure};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ElementId, Entity, FocusHandle,
    FontStyle, IntoElement, ParentElement, Pixels, Role, SharedString, Styled, Window,
};

use crate::{
    pressing_columns::{PressingCells, PressingFacts, DOT, INSET},
    pressing_words::PressingWords,
    GpuiSourcedValue, IdentifierColumn, PickReading, PressingActions, PressingColumns,
};

const IN_LIBRARY_OPACITY: f32 = 0.55;
/// The chevron's glyph box.
const CHEVRON: Pixels = px(11.);

/// A row of the pressing table: each fact in a column of its own and a dot in the column of
/// each identifier kind that names the pressing. A press anywhere on the cells picks it.
pub struct GpuiPressingRow<'a> {
    pub pressing: &'a BridgePressing,
    /// An import runs, so no row can be picked.
    pub importing: bool,
    /// The pick the person made that core is reading, on whichever row.
    pub loading: Option<&'a LoadingPick<'a>>,
    /// The pick of the folder that failed, on whichever row.
    pub failure: Option<&'a ReleaseSelectionFailure>,
    pub actions: &'a PressingActions,
    pub theme: GpuiTheme,
}

/// The key that keeps a row's state while the rows around it come and go.
fn row_id(release: &BridgeLookupRef) -> ElementId {
    ElementId::from(SharedString::from(format!("pressing:{:?}:{}", release.catalog, release.key)))
}

/// The focus of each button a row can show. A row keeps all of them while it shows, so a
/// button that leaves with its notice takes no handle with it.
#[derive(Clone)]
struct RowFocus {
    pick: FocusHandle,
    retry: FocusHandle,
    details: FocusHandle,
}

/// The bar of one step, which lives as long as the row names that step.
fn step_track(
    id: &ElementId,
    label: &SharedString,
    fill: ProgressFill,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiProgressTrack> {
    let key = ElementId::NamedChild(Arc::new(id.clone()), label.clone());
    let shown = label.clone();
    let track = window.use_keyed_state(key, cx, |_, cx| {
        let mut track = GpuiProgressTrack::new("pressing-step-track", theme, cx);
        track.show(shown, fill, FastValueArrival::Current, cx);
        track
    });
    track.update(cx, |track, cx| track.set_theme(theme, cx));
    track
}

impl GpuiPressingRow<'_> {
    pub fn element(
        self,
        columns: &PressingColumns,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { pressing, importing, loading, failure, actions, theme } = self;
        let id = row_id(&pressing.pick.record);
        let focus = window
            .use_keyed_state(id.clone(), cx, |_, cx| RowFocus {
                pick: cx.focus_handle(),
                retry: cx.focus_handle(),
                details: cx.focus_handle(),
            })
            .read(cx)
            .clone();
        let reading = PickReading::of(pressing, loading);
        let pickable = !importing && !matches!(reading, Some(PickReading::Followed(_)));
        let direction = TextDirection::translated(strings);
        let failed = row_failure(pressing, failure, actions, strings);
        let highlighted = pressing.chosen || failed.is_some();

        let words = PressingWords::new(pressing, strings);
        let name = accessible_name(pressing, &words, columns, strings);
        let cells = self::cells(pressing, words, columns, strings, theme, cx);
        let line = columns
            .line(cells, direction)
            .py(ThemeSpace::COMPACT)
            .when(pressing.in_library, |line| line.opacity(IN_LIBRARY_OPACITY));
        let control = Control::new(id.clone(), name, &focus.pick).enabled(pickable);
        let view = control.element(line, Role::Button, theme);
        let (pick, link) = (actions.pick.clone(), pressing.pick.clone());
        let cells = control.action(view, true, move |window, cx| pick(link.clone(), window, cx));

        let step = match reading {
            Some(PickReading::Followed(Some(step))) => {
                Some(step_line(&id, step, strings, theme, window, cx))
            }
            Some(PickReading::Followed(None) | PickReading::Unattended) | None => None,
        };
        let unattended = matches!(reading, Some(PickReading::Unattended)).then(|| {
            under_line(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(
                        text!(strings, Localizable, "Reading the release in full…").into_owned(),
                        cx,
                    ))
                    .into_any_element(),
            )
        });
        let notice = failed.map(|failed| {
            let row = NoticeRow { id: &id, focus: &focus, pickable };
            failure_notice(row, failed, actions, theme, strings, cx)
        });

        let background =
            div().absolute().top_0().left_0().size_full().rounded(ThemeRadius::CONTROL).when(
                highlighted,
                |background| {
                    background
                        .bg(theme.accent().opacity(ThemeOpacity::TINT))
                        .border_1()
                        .border_color(theme.accent().opacity(ThemeOpacity::TINT_STRONG))
                },
            );
        div()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .child(background)
            .child(cells)
            .children(step)
            .children(unattended)
            .children(notice)
            .into_any_element()
    }
}

/// A line under the cells, which starts into their bottom padding.
fn under_line(content: AnyElement) -> Div {
    div()
        .mt(-(ThemeSpace::COMPACT + ThemeSpace::LINE))
        .pb(ThemeSpace::RELATED + ThemeSpace::COMPACT)
        .px(INSET)
        .child(content)
}

fn step_line(
    id: &ElementId,
    step: &BridgeCatalogApplyStep,
    strings: &Strings,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let step = ProgressStep::catalog(*step);
    let label: SharedString = strings.message(&step.message).into();
    let track = step_track(id, &label, step.fill, theme, window, cx);
    under_line(GpuiProgress::labelled(label, track, theme, cx).into_any_element())
}

/// What a row's failure says and what its Retry does, where there is anything to repeat.
struct RowFailure {
    error: DisplayError,
    retry: Option<WindowAction>,
}

/// The row a notice is under, with what its buttons need of it.
struct NoticeRow<'a> {
    id: &'a ElementId,
    focus: &'a RowFocus,
    pickable: bool,
}

/// The row's failure and what its Retry does: picking it again when loading the pick failed,
/// or identifying again when a document could not be read.
fn row_failure(
    pressing: &BridgePressing,
    failure: Option<&ReleaseSelectionFailure>,
    actions: &PressingActions,
    strings: &Strings,
) -> Option<RowFailure> {
    if let Some(failure) = failure.filter(|failure| failure.release == pressing.pick.record) {
        let (pick, link) = (actions.pick.clone(), pressing.pick.clone());
        return Some(RowFailure {
            error: failure.error.clone(),
            retry: Some(Rc::new(move |window, cx| pick(link.clone(), window, cx))),
        });
    }
    let unread = pressing.document_failure.as_ref()?;
    Some(RowFailure {
        error: DisplayError::new(unread.unread_document_line(strings)),
        retry: actions.retry_unread.clone(),
    })
}

fn failure_notice(
    row: NoticeRow,
    RowFailure { error, retry }: RowFailure,
    actions: &PressingActions,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> Div {
    let part = |part: &'static str| ElementId::NamedChild(Arc::new(row.id.clone()), part.into());
    let line: SharedString = error.line.clone().into();
    let mut notice = GpuiNotice::new(
        part("failure"),
        NoticeHeading::Line(line.clone()),
        StatusTone::Danger,
        NoticeLook::Filled(Default::default()),
    );
    notice.action = retry.filter(|_| error.offers_retry).map(|retry| {
        let label = text!(strings, Localizable, "Retry").into_owned();
        NoticeAction::new(
            Control::new(part("retry-button"), label, &row.focus.retry).enabled(row.pickable),
            move |window, cx| retry(window, cx),
        )
    });
    // A failure with no causes says all it has in its line.
    notice.details = GpuiErrorDetailsText::from_failure(&error, &line).map(|causes| {
        let (stack, strings) = (actions.stack.clone(), actions.strings.clone());
        NoticeDetails {
            opening: NoticeOpening::Button,
            focus: row.focus.details.clone(),
            tab_stop: true,
            open: Rc::new(move |window, cx| {
                let request =
                    error_details_alert(causes.clone(), line.clone(), None, strings.read(cx));
                stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
            }),
        }
    });
    div().px(INSET).pb(ThemeSpace::RELATED).child(notice.element(theme, strings, cx))
}

/// What a screen reader hears of the row: its facts in the order the columns show them.
fn accessible_name(
    pressing: &BridgePressing,
    words: &PressingWords,
    columns: &PressingColumns,
    strings: &Strings,
) -> String {
    let mut facts: Vec<String> = [
        words.year.text(),
        &words.label,
        words.catalog.text(),
        words.country.text(),
        words.format.text(),
    ]
    .into_iter()
    .map(ToString::to_string)
    .collect();
    facts.extend(pressing.details.iter().map(|detail| detail.text(strings)));
    if let Some(agreements) = &pressing.agreements {
        facts.extend(notes(pressing, strings).map(|notes| notes.text().to_string()));
        facts.extend(
            columns
                .kinds
                .iter()
                .filter(|(kind, _)| kind.names(agreements))
                .map(|(kind, _)| kind.title(strings)),
        );
    }
    if pressing.in_library {
        facts.push(text!(strings, Localizable, "In library").into_owned());
    }
    facts.retain(|fact| !fact.is_empty());
    facts.join(&text!(strings, Core, "core.label.list_separator"))
}

/// The note of each record the folder's text names the pressing by.
fn notes(pressing: &BridgePressing, strings: &Strings) -> Option<GpuiSourcedValue> {
    let notes = pressing.agreements.as_ref()?.notes.as_ref()?;
    let values: Vec<StatedValue> = notes.iter().map(|note| note.stated(strings)).collect();
    Some(GpuiSourcedValue::new(&values, strings))
}

fn cells(
    pressing: &BridgePressing,
    words: PressingWords,
    columns: &PressingColumns,
    strings: &Strings,
    theme: GpuiTheme,
    cx: &App,
) -> PressingCells {
    let body = |color: AppearanceColor| {
        GpuiThemeTextStyle::BODY.styled_div(true).text_color(theme.color(color))
    };
    let tertiary = |value: GpuiSourcedValue| {
        body(GpuiThemeColor::TEXT_TERTIARY).child(value.element(theme, cx)).into_any_element()
    };
    let strong = GpuiThemeTextStyle::STRONG;
    let year = strong
        .styled_div(true)
        .font(strong.tabular_font())
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        .child(words.year.element(theme, cx));
    let chevron_color =
        if pressing.chosen { theme.accent() } else { theme.color(GpuiThemeColor::TEXT_TERTIARY) };
    let chevron = div().w(CHEVRON).flex().justify_center().child(symbol(
        TextDirection::translated(strings).forward_symbol(),
        GpuiThemeIcon::SMALL.symbol_size(),
        chevron_color,
    ));
    let marks = columns
        .kinds
        .iter()
        .enumerate()
        .map(|(column, &(kind, _))| {
            let named = pressing.agreements.as_ref().is_some_and(|agrees| kind.names(agrees));
            named.then(|| {
                let dot =
                    div().size(DOT).rounded_full().bg(theme.color(GpuiThemeColor::TEXT_SECONDARY));
                labelled_image(("pressing-match", column), kind.title(strings).into(), dot, cx)
            })
        })
        .collect();
    let facts = PressingFacts {
        year: year.into_any_element(),
        label: body(GpuiThemeColor::TEXT_SECONDARY)
            .text_ellipsis()
            .overflow_hidden()
            .child(shot_text(words.label, cx))
            .into_any_element(),
        catalog: tertiary(words.catalog),
        country: tertiary(words.country),
        format: tertiary(words.format),
        details: details(pressing, strings, theme, cx),
        chevron: chevron.into_any_element(),
    };
    PressingCells::Pressing { facts, marks }
}

/// The details, each a word of its own, then the notes in italics, then *In library*.
fn details(pressing: &BridgePressing, strings: &Strings, theme: GpuiTheme, cx: &App) -> AnyElement {
    let direction = TextDirection::translated(strings);
    let cut = || div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis();
    let detail_words = (!pressing.details.is_empty()).then(|| {
        direction.row(div()).min_w_0().gap(ThemeSpace::RELATED).children(
            pressing.details.iter().map(|detail| cut().child(shot_text(detail.text(strings), cx))),
        )
    });
    let note = notes(pressing, strings).map(|notes| {
        let mut note = cut().child(notes.element(theme, cx));
        note.style().text.font_style = Some(FontStyle::Italic);
        note
    });
    let in_library = pressing.in_library.then(|| {
        let detail = GpuiThemeTextStyle::DETAIL;
        let check = StatusGlyph {
            tone: StatusTone::Success,
            icon: GpuiThemeIcon { size: detail.size, weight: detail.weight },
            muted: false,
            label: None,
        };
        direction
            .row(div())
            .flex_none()
            .items_center()
            .gap(ThemeSpace::INLINE)
            .children(check.element(theme, cx))
            .child(shot_text(text!(strings, Localizable, "In library").into_owned(), cx))
    });
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
        .child(
            direction
                .row(div())
                .min_w_0()
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .children(detail_words)
                .children(note)
                .children(in_library),
        )
        .into_any_element()
}
