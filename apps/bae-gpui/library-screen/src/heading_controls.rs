//! The controls of the library's heading: the view's menu, *Group by artist* and the sort row.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayName, strings::Strings, text, text_direction::TextDirection,
    theme::GpuiTheme, BridgeError,
};
use bae_gpui_bae_kit_views::{
    control::Control, GpuiCheckbox, GpuiMenuItem, MenuEntry, MenuKind, MenuOpener, MenuPlacement,
    MenuRequest, Presentations,
};
use bae_gpui_library_kit::LibraryBrowseSession;
use bae_gpui_services::{
    browse_list_slot::BrowseListSlot,
    sort_criterion_choices::SortCriterionChoices,
    sort_criterion_representable::{SortCriteria, SortCriterionField},
    ui_store::{self, LibraryBrowserMode, UiStore},
};
use bae_gpui_sort_pills::GpuiSortCriteria;
use gpui::{AnyElement, App, ElementId, Entity, FocusHandle, Window, WindowId};

/// Where an edit of a sort shows why it failed.
#[derive(Clone)]
pub(crate) struct SortFailures {
    pub(crate) ui: Entity<UiStore>,
    pub(crate) strings: Entity<Strings>,
}

impl SortFailures {
    fn show(&self, window: WindowId, error: &BridgeError, cx: &mut App) {
        ui_store::show_error(&self.ui, &self.strings, window, error, None, cx);
    }
}

/// The name of the view, and the menu of the views that pressing it opens.
pub(crate) fn view_title(
    mode: LibraryBrowserMode,
    focus: &FocusHandle,
    ui: &Entity<UiStore>,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> bae_gpui_album_grid::GpuiLibraryViewTitle {
    let id = ElementId::from("library-view");
    let opener = MenuOpener::of(&id, stack, window, cx);
    let words = strings.read(cx);
    let modes =
        [LibraryBrowserMode::Albums, LibraryBrowserMode::Artists, LibraryBrowserMode::Composers];
    let entries: Vec<MenuEntry> = modes
        .into_iter()
        .map(|choice| {
            let ui = ui.clone();
            let item = GpuiMenuItem::new(choice.display_name(words).into_owned(), move |_, cx| {
                ui.update(cx, |ui, cx| ui.set_library_browser_mode(choice, cx));
            });
            MenuEntry::Item(item.checked(choice == mode))
        })
        .collect();
    let entries: Rc<[MenuEntry]> = entries.into();
    let anchor = opener.anchor().clone();
    let menu_open = opener.is_open(cx);
    bae_gpui_album_grid::GpuiLibraryViewTitle {
        control: Control::new(id, mode.display_name(words).into_owned(), focus),
        anchor,
        menu_open,
        open_menu: Box::new(move |window, cx| {
            opener.open(
                |button, _| MenuRequest {
                    entries: entries.to_vec(),
                    kind: MenuKind::Menu,
                    placement: MenuPlacement::Below(button),
                    highlighted: None,
                },
                window,
                cx,
            );
        }),
    }
}

/// The *Group by artist* checkbox.
pub(crate) fn group_by_artist(
    session: &Entity<LibraryBrowseSession>,
    focus: &FocusHandle,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    let words = strings.read(cx);
    let rtl = TextDirection::translated(words) == TextDirection::RightToLeft;
    let label = text!(words, Localizable, "Group by artist").into_owned();
    let checkbox = GpuiCheckbox {
        control: Control::new("group-by-artist", label, focus),
        checked: session.read(cx).albums_grouped_by_artist(),
        alert: false,
        rtl,
        theme,
    };
    let session = session.clone();
    checkbox.on_change(
        move |grouped, _, cx| {
            let grouped = *grouped;
            session.update(cx, |session, cx| session.set_group_albums_by_artist(grouped, cx));
        },
        cx,
    )
}

/// The sort row of the view whose list `slot` keeps.
pub(crate) fn sort_row<F, Row, Extra, Sections>(
    slot: &Entity<BrowseListSlot<F, Row, Extra, Sections>>,
    failures: SortFailures,
    stack: &Entity<Presentations>,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement
where
    F: SortCriterionField + DisplayName + Send,
    Row: 'static,
    Extra: 'static,
    Sections: 'static,
{
    let choices = SortCriterionChoices::new(slot.read(cx).sort());
    let strings = failures.strings.clone();
    let (add, replace, direction, remove) =
        (slot.clone(), slot.clone(), slot.clone(), slot.clone());
    let (add_failures, replace_failures, direction_failures, remove_failures) =
        (failures.clone(), failures.clone(), failures.clone(), failures);
    GpuiSortCriteria {
        choices,
        on_add: Rc::new(move |field, window, cx| {
            edit(&add, &add_failures, window, cx, |sort| {
                sort.add(field);
                Ok(())
            });
        }),
        on_replace: Rc::new(move |field, with, window, cx| {
            edit(&replace, &replace_failures, window, cx, |sort| sort.replace(field, with));
        }),
        on_set_direction: Rc::new(move |field, to, window, cx| {
            edit(&direction, &direction_failures, window, cx, |sort| sort.set_direction(field, to));
        }),
        on_remove: Rc::new(move |field, window, cx| {
            edit(&remove, &remove_failures, window, cx, |sort| {
                sort.remove(field);
                Ok(())
            });
        }),
        stack: stack.clone(),
        theme,
    }
    .element(&strings, window, cx)
}

/// Apply `change` to the view's sort, and save it.
fn edit<F, Row, Extra, Sections>(
    slot: &Entity<BrowseListSlot<F, Row, Extra, Sections>>,
    failures: &SortFailures,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut SortCriteria<F>) -> Result<(), BridgeError>,
) where
    F: SortCriterionField + Send,
    Row: 'static,
    Extra: 'static,
    Sections: 'static,
{
    let window = window.window_handle().window_id();
    let mut sort = slot.read(cx).sort().clone();
    if let Err(error) = change(&mut sort) {
        return failures.show(window, &error, cx);
    }
    let failures = failures.clone();
    slot.update(cx, |slot, cx| {
        slot.set_sort(
            sort,
            move |error, cx| {
                failures.show(window, &BridgeError::internal(error.to_string()), cx);
            },
            cx,
        );
    });
}
