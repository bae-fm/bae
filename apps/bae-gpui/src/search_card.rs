//! Library search's results, in a card under the title bar's search field: the Mac's
//! `MacSearchCard`, with when it shows, where it stands and what dismisses it.

mod face;
mod placement;
mod results;
mod track_row;

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{bridge_words::DisplayError, text};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, LibraryCalls, LibraryProjectionStore};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, AnchorBounds, WindowAction};
use bae_gpui_components::{GpuiSearchField, SearchEvent, SearchFieldPlace};
use bae_gpui_library_kit::ListedTrackActions;
use bae_gpui_services::{desktop_services::DesktopServices, ui_store::UiStore};
use gpui::{
    div, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, Subscription, WeakEntity,
    Window,
};

pub use face::{search_card_face, search_card_no_matches, search_card_results};
use placement::{Outside, UnderSearchField};
use results::SearchResultsCard;

/// What the card reads of the open library and of the title bar it hangs under.
pub(crate) struct SearchCardParts<H: DesktopServices + LibraryCalls + ImageCore> {
    projections: Entity<LibraryProjectionStore>,
    actions: ListedTrackActions<H, H::Outputs, H::Export>,
    images: ImageStore<H>,
    field: Entity<GpuiSearchField>,
    /// Where the title bar last drew `field`.
    field_place: Rc<Cell<Option<SearchFieldPlace>>>,
    /// The window root's focus, which takes the keys back from the card and the field.
    root_focus: FocusHandle,
}

impl<H: DesktopServices + LibraryCalls + ImageCore> SearchCardParts<H> {
    pub(crate) fn new(
        projections: Entity<LibraryProjectionStore>,
        actions: ListedTrackActions<H, H::Outputs, H::Export>,
        images: ImageStore<H>,
        field: Entity<GpuiSearchField>,
        field_place: Rc<Cell<Option<SearchFieldPlace>>>,
        root_focus: FocusHandle,
    ) -> Self {
        Self { projections, actions, images, field, field_place, root_focus }
    }

    /// The focus that types into the search field.
    fn field_focus(&self, cx: &App) -> FocusHandle {
        self.field.read(cx).editor().focus_handle(cx)
    }
}

/// The result the person chose, which the window opens.
#[derive(Clone)]
pub(crate) enum SearchPick {
    Album(String),
    Track { album: String, release: String, track: String },
    Person(String),
    Work(String),
}

impl SearchPick {
    /// Open the result in the Library.
    pub(crate) fn open(&self, ui: &Entity<UiStore>, cx: &mut App) {
        ui.update(cx, |ui, cx| match self.clone() {
            Self::Album(album) => ui.navigate_to_album(album, None, None, cx),
            Self::Track { album, release, track } => {
                ui.navigate_to_album(album, Some(track), Some(release), cx)
            }
            Self::Person(person) => ui.open_person(person, cx),
            Self::Work(work) => ui.open_work(work, cx),
        });
    }
}

/// What pressing a result of `card` does.
fn pressing<H: DesktopServices + LibraryCalls + ImageCore>(
    card: WeakEntity<GpuiSearchCard<H>>,
    pick: impl Fn() -> SearchPick + 'static,
) -> WindowAction {
    Rc::new(move |window, cx| {
        // A released card has no result to open.
        drop(card.update(cx, |card, cx| card.pick(pick(), window, cx)));
    })
}

/// The card, which shows as the search answers for the text in the field, until the person
/// dismisses it, chooses a result or empties the field. As the text changes, the card keeps
/// the last results until the new ones arrive.
pub(crate) struct GpuiSearchCard<H: DesktopServices + LibraryCalls + ImageCore> {
    parts: Rc<SearchCardParts<H>>,
    /// The results, while the card shows.
    shown: Option<Entity<SearchResultsCard<H>>>,
    /// Where the menu bar's titles are painted, which count as inside the card: the Mac's
    /// menu bar is outside its window, and a press there leaves the card and the field.
    menu_titles: Vec<AnchorBounds>,
    /// The query of the answer that the search has to show.
    answered: Option<String>,
    /// Whether the search's results answer the field's text.
    answers_text: bool,
    /// The failure of the search that the window's alert last said.
    failure: Option<DisplayError>,
    _subscriptions: [Subscription; 3],
}

impl<H: DesktopServices + LibraryCalls + ImageCore> EventEmitter<SearchPick> for GpuiSearchCard<H> {}

impl<H: DesktopServices + LibraryCalls + ImageCore> GpuiSearchCard<H> {
    pub(crate) fn new(
        parts: SearchCardParts<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field_focus = parts.field_focus(cx);
        let subscriptions = [
            cx.observe_in(&parts.projections, window, |card, _, window, cx| {
                card.follow_search(window, cx)
            }),
            cx.subscribe_in(&parts.field, window, |card, _, event, _, cx| {
                if matches!(event, SearchEvent::Escaped) {
                    card.hide(cx);
                }
            }),
            cx.on_focus(&field_focus, window, |card, _, cx| {
                if card.answered.is_some() {
                    card.show(cx);
                }
            }),
        ];
        Self {
            parts: Rc::new(parts),
            shown: None,
            menu_titles: Vec::new(),
            answered: None,
            answers_text: false,
            failure: None,
            _subscriptions: subscriptions,
        }
    }

    /// Take the menu bar's titles as part of what the card leaves be.
    pub(crate) fn leave_menu_titles(&mut self, titles: Vec<AnchorBounds>) {
        self.menu_titles = titles;
    }

    /// Show a hidden card as the results come to answer the field's text while the field has
    /// the keys, give a card that is up each new answer, hide the card as the answer goes, and
    /// say a failure.
    fn follow_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let projections = self.parts.projections.read(cx);
        let answers_text = projections.search_answers_text();
        let search = projections.search();
        let failure = search.and_then(|search| search.error()).cloned();
        let answered = search
            .filter(|search| search.error().is_none())
            .and_then(|search| search.answer().flatten())
            .map(|answer| answer.query.clone());
        if failure != self.failure {
            if let Some(error) = &failure {
                self.report_failure(error.clone(), window, cx);
            }
            self.failure = failure;
        }
        if answered.is_none() {
            self.hide(cx);
        } else if answered != self.answered {
            // Each query's answer is a list of its own, with its own picks and place. A card
            // that is up takes it wherever the keys are, as on one of its results.
            if self.shown.take().is_some() {
                self.show(cx);
            }
        } else if let Some(results) = &self.shown {
            results.update(cx, |results, cx| results.follow_answer(cx));
        }
        // A late answer leaves a dismissed card hidden until the field takes the keys back.
        if answers_text && !self.answers_text && self.parts.field_focus(cx).is_focused(window) {
            self.show(cx);
        }
        self.answered = answered;
        self.answers_text = answers_text;
    }

    fn report_failure(&self, error: DisplayError, window: &Window, cx: &mut Context<Self>) {
        let actions = &self.parts.actions;
        let strings = actions.strings().read(cx);
        let error = error
            .rewording(|line| text!(strings, Localizable, "Search failed: %@", line).into_owned());
        let window_id = window.window_handle().window_id();
        actions.ui().clone().update(cx, |ui, cx| {
            ui.show_error(window_id, error, None, cx);
        });
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        if self.shown.is_none() {
            let card = cx.weak_entity();
            let parts = self.parts.clone();
            self.shown = Some(cx.new(|cx| SearchResultsCard::new(card, parts, cx)));
            cx.notify();
        }
    }

    fn hide(&mut self, cx: &mut Context<Self>) {
        if self.shown.take().is_some() {
            cx.notify();
        }
    }

    /// A press or a turn of the wheel outside the card and the field. While a menu, popover,
    /// sheet or alert is open over the window, the press or the turn is that one's.
    fn outside(&mut self, outside: Outside, window: &mut Window, cx: &mut Context<Self>) {
        if self.parts.actions.stack().read(cx).is_presenting() {
            return;
        }
        if outside == Outside::Press && self.parts.field_focus(cx).is_focused(window) {
            window.focus(&self.parts.root_focus, cx);
        }
        self.hide(cx);
    }

    /// The person chose a result.
    fn pick(&mut self, pick: SearchPick, window: &mut Window, cx: &mut Context<Self>) {
        self.hide(cx);
        window.focus(&self.parts.root_focus, cx);
        cx.emit(pick);
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> Render for GpuiSearchCard<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(results) = &self.shown else { return div().into_any_element() };
        let card = div()
            .occlude()
            .on_key_down(cx.listener(|card, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    card.hide(cx);
                    window.focus(&card.parts.root_focus, cx);
                    cx.stop_propagation();
                }
            }))
            .child(results.clone());
        let this = cx.weak_entity();
        UnderSearchField {
            card: card.into_any_element(),
            field: self.parts.field_place.clone(),
            menu_titles: self.menu_titles.clone(),
            outside: Rc::new(move |outside, window, cx| {
                // A released card has nothing to dismiss.
                drop(this.update(cx, |card, cx| card.outside(outside, window, cx)));
            }),
        }
        .into_any_element()
    }
}
