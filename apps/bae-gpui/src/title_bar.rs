//! The main window's title bar.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_services::{
    ImageCore, Library, LibraryCalls, LibraryProjectionStore, LibrarySessionHandle,
};
use bae_gpui_bae_kit_views::leaf;
use bae_gpui_components::{
    GpuiSearchField, GpuiWindow, SearchEvent, SearchFieldKind, SearchFieldPlace, WindowFrame,
    WindowToolbar,
};
use bae_gpui_form_fields::{EditorOptions, InputKind};
use bae_gpui_services::ui_store::UiStore;
use bae_gpui_storage_manager::QueuePauses;
use gpui::{
    div, size, App, AppContext, Div, Entity, FocusHandle, Focusable, IntoElement, ParentElement,
    SharedString, Styled, Subscription, Window,
};

use crate::{
    activity::ActivityParts, activity_button::GpuiActivityButton, avatar_button::GpuiAvatarButton,
    section_tabs::GpuiSectionTabs, PersonParts,
};

/// What the title bar reads of the open library, and where its actions go.
pub struct TitleBarParts<H: LibrarySessionHandle, I: ImageCore> {
    ui: Entity<UiStore>,
    projections: Entity<LibraryProjectionStore>,
    library: Rc<Library<H>>,
    window_focus: FocusHandle,
    activity: ActivityParts,
    pauses: QueuePauses,
    person: PersonParts<I>,
}

impl<H: LibrarySessionHandle, I: ImageCore> TitleBarParts<H, I> {
    /// `window_focus` is the window's own focus, which takes the keyboard back from the search
    /// field. The whole bar draws in the theme and strings of `activity`.
    pub fn new(
        ui: Entity<UiStore>,
        projections: Entity<LibraryProjectionStore>,
        library: Rc<Library<H>>,
        window_focus: FocusHandle,
        activity: ActivityParts,
        pauses: QueuePauses,
        person: PersonParts<I>,
    ) -> Self {
        Self { ui, projections, library, window_focus, activity, pauses, person }
    }
}

/// The main window's title bar: the section tabs, the search field, the Activity button and
/// the person's avatar. The window keeps it, and draws it beside its buttons.
pub struct GpuiTitleBar<I: ImageCore> {
    tabs: Entity<GpuiSectionTabs>,
    search: Entity<GpuiSearchField>,
    /// The reads that the field's search runs in.
    projections: Entity<LibraryProjectionStore>,
    activity: Entity<GpuiActivityButton>,
    avatar: Entity<GpuiAvatarButton<I>>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    search_place: Rc<Cell<Option<SearchFieldPlace>>>,
    _search_events: Subscription,
    _search_words: Subscription,
}

fn search_words(strings: &Strings) -> (SharedString, TextDirection) {
    (text!(strings, Localizable, "Search").into(), TextDirection::translated(strings))
}

impl<I: ImageCore> GpuiTitleBar<I> {
    pub fn new<H: LibrarySessionHandle + LibraryCalls>(
        parts: TitleBarParts<H, I>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let TitleBarParts { ui, projections, library, window_focus, activity, pauses, person } =
            parts;
        let theme = activity.look.theme.clone();
        let strings = activity.look.strings.clone();
        let stack = activity.stack.clone();
        let (words, direction) = search_words(strings.read(cx));
        let options = EditorOptions {
            id: "title-bar-search".into(),
            label: words.clone(),
            placeholder: words,
            input: InputKind::Text,
        };
        let search = cx.new(|cx| {
            let theme = theme.clone();
            let kind = SearchFieldKind::Search;
            GpuiSearchField::new(kind, options, String::new(), theme, direction, window, cx)
        });
        let typed = projections.clone();
        let cleared = projections.clone();
        let search_events =
            window.subscribe(&search, cx, move |_, event, window, cx| match event {
                SearchEvent::Edited(text) => {
                    typed.update(cx, |projections, cx| {
                        projections.activate_search(text, &library, cx)
                    });
                }
                SearchEvent::Escaped => window.focus(&window_focus, cx),
            });
        let field = search.clone();
        let search_words = window.observe(&strings, cx, move |strings, _, cx| {
            let (words, direction) = search_words(strings.read(cx));
            field.update(cx, |field, cx| field.set_words(words, direction, cx));
        });
        // A field that goes takes its search with it.
        cx.observe_release(&search, move |_, cx| {
            projections.update(cx, |projections, cx| drop(projections.deactivate_search(cx)));
        })
        .detach();
        let tabs =
            cx.new(|cx| GpuiSectionTabs::new(ui.clone(), theme.clone(), strings.clone(), cx));
        let avatar = cx
            .new(|cx| GpuiAvatarButton::new(person, ui, stack, theme.clone(), strings.clone(), cx));
        let activity = cx.new(|cx| GpuiActivityButton::new(activity, pauses, window, cx));
        Self {
            tabs,
            search,
            projections: cleared,
            activity,
            avatar,
            theme,
            strings,
            search_place: Rc::default(),
            _search_events: search_events,
            _search_words: search_words,
        }
    }

    /// Puts the keyboard in the search field.
    pub fn focus_search(&self, window: &mut Window, cx: &mut App) {
        let focus = self.search.read(cx).editor().focus_handle(cx);
        window.focus(&focus, cx);
    }

    /// Empties the search field and ends its search.
    pub fn clear_search(&self, window: &mut Window, cx: &mut App) {
        let editor = self.search.read(cx).editor().clone();
        editor.update(cx, |editor, cx| editor.set_text(String::new(), window, cx));
        self.projections.update(cx, |projections, cx| drop(projections.deactivate_search(cx)));
    }

    /// The search field, whose Escape and focus the search's results follow.
    pub(crate) fn search_field(&self) -> &Entity<GpuiSearchField> {
        &self.search
    }

    /// Where the bar last drew its search field, which the search's results stand under.
    pub fn search_place(&self) -> Rc<Cell<Option<SearchFieldPlace>>> {
        self.search_place.clone()
    }

    /// The bar beside `buttons`, in a window that is `frame` and, where `inactive`, not the
    /// active one.
    pub fn element(
        &self,
        buttons: &GpuiWindow,
        frame: WindowFrame,
        inactive: bool,
        window: &Window,
        cx: &App,
    ) -> Div {
        let avatar_room = size(ThemeSize::HIT_TARGET, ThemeSize::HIT_TARGET);
        // The Activity button brings the gap after it, so that a hidden one leaves none.
        let controls = div()
            .flex()
            .items_center()
            .child(GpuiActivityButton::cached(&self.activity, cx))
            .child(leaf(self.avatar.clone(), avatar_room));
        let toolbar = WindowToolbar {
            tabs: GpuiSectionTabs::cached(&self.tabs, window, cx),
            search: self.search.clone().into(),
            controls: controls.into_any_element(),
            controls_room: GpuiActivityButton::widest() + ThemeSpace::GROUP + ThemeSize::HIT_TARGET,
            search_place: self.search_place.clone(),
        };
        let theme = self.theme.read(cx).theme();
        buttons.title_bar(frame, inactive, toolbar, theme, self.strings.read(cx), window, cx)
    }
}
