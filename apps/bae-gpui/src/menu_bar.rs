//! The menu bar, which the app draws in the window under the caption.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, Title},
    diagnostics::report_bug,
    restore_preference::GpuiRestorePreference,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace,
    },
    BridgeRepeatMode, BugReporter,
};
use bae_gpui_bae_kit_services::{LibraryCalls, LibraryListing, LibrarySessionHandle};
use bae_gpui_bae_kit_views::{
    control::ControlElement,
    focus::CloseWindow,
    shot_elements::{self, shown_text, Semantics},
    AnchorBounds, ButtonSize, GpuiMenuItem, MenuEntry, MenuKind, MenuPlacement, MenuRequest,
    MenuSubmenu, PresentationId, Presentations,
};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::LibraryBrowserMode};
use gpui::{
    div, prelude::FluentBuilder, AccessibleAction, AnyElement, AnyView, App, AppContext, Context,
    Div, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Render,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Subscription, Window,
};

use crate::{
    library_commands::LibraryCommands,
    menu_command::{
        bind_keys, key_words, EditCommand, MenuCommand, OpenMenuBar, RunMenuCommand,
        ToggleFullScreen,
    },
    menu_handlers::MenuHandlers,
    open_library_menu::OpenLibraryMenu,
    restore_choice::choose_restore,
    window_frame,
    window_titles::window_title,
};

/// The bar's menus, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Menu {
    Bae,
    File,
    Edit,
    View,
    Playback,
    Window,
    Help,
}

impl Menu {
    const ALL: [Self; 7] =
        [Self::Bae, Self::File, Self::Edit, Self::View, Self::Playback, Self::Window, Self::Help];

    fn title(self, strings: &Strings) -> SharedString {
        let words = match self {
            Self::Bae => text!(strings, Localizable, "bae"),
            Self::File => text!(strings, Localizable, "File"),
            Self::Edit => text!(strings, Localizable, "Edit"),
            Self::View => text!(strings, Localizable, "View"),
            Self::Playback => text!(strings, Localizable, "Playback"),
            Self::Window => text!(strings, Localizable, "Window"),
            Self::Help => text!(strings, Localizable, "Help"),
        };
        words.into_owned().into()
    }

    fn place(self) -> usize {
        Self::ALL.iter().position(|menu| *menu == self).expect("the bar lists each menu")
    }

    /// The next menu in the reading direction, or the one before, wrapping at the ends.
    fn beside(self, forward: bool) -> Self {
        let step = if forward { 1 } else { Self::ALL.len() - 1 };
        Self::ALL[(self.place() + step) % Self::ALL.len()]
    }
}

/// One part of a menu: a command's line, a divider or lines that the bar lists as the menu opens.
enum Part {
    Line(MenuCommand),
    Divider,
    OpenLibrary,
    Repeat,
    OpenWindows,
}

/// What a command's line and buttons show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandState {
    pub title: SharedString,
    pub enabled: bool,
    pub checked: bool,
}

/// A window's menu bar over the library that was open when it was made, and the commands it and
/// their keys run.
pub struct GpuiMenuBarContainer<H: LibrarySessionHandle + LibraryCalls> {
    parts: MenuBarParts<H>,
    anchors: [AnchorBounds; Menu::ALL.len()],
    /// The menu that the bar opened last, which the person may have closed since.
    opened: Option<(Menu, PresentationId)>,
    _changes: [Subscription; 4],
}

/// What a menu bar is made over.
pub(crate) struct MenuBarParts<H: LibrarySessionHandle + LibraryCalls> {
    library: Option<LibraryCommands<H>>,
    handlers: MenuHandlers,
    libraries: OpenLibraryMenu,
    /// This computer's Restore on launch choice, which the app keeps with no library open.
    restore: Entity<GpuiRestorePreference>,
    /// Shows a choice that was not saved.
    alert: Entity<AppErrorAlert>,
    /// Reads the listing of libraries again.
    refresh_libraries: Rc<dyn Fn(&mut App)>,
    presentations: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    bugs: Arc<dyn BugReporter>,
}

impl<H: LibrarySessionHandle + LibraryCalls> MenuBarParts<H> {
    pub(crate) fn new(
        library: Option<LibraryCommands<H>>,
        handlers: MenuHandlers,
        libraries: OpenLibraryMenu,
        restore: Entity<GpuiRestorePreference>,
        alert: Entity<AppErrorAlert>,
        refresh_libraries: Rc<dyn Fn(&mut App)>,
        presentations: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        bugs: Arc<dyn BugReporter>,
    ) -> Self {
        Self {
            library,
            handlers,
            libraries,
            restore,
            alert,
            refresh_libraries,
            presentations,
            strings,
            theme,
            bugs,
        }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls> GpuiMenuBarContainer<H> {
    /// `bar` as a view that renders again only when what it shows changes.
    pub(crate) fn cached(bar: &Entity<Self>) -> AnyElement {
        let style = StyleRefinement::default().flex_none().w_full().h(GpuiMenuBar::height());
        AnyView::from(bar.clone()).cached(style).into_any_element()
    }

    pub(crate) fn new(parts: MenuBarParts<H>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        bind_keys(cx);
        let refresh = parts.refresh_libraries.clone();
        cx.new(|cx| {
            let changes = [
                cx.observe(&parts.presentations, |_, _, cx| cx.notify()),
                cx.observe(&parts.strings, |_, _, cx| cx.notify()),
                cx.observe(&parts.theme, |_, _, cx| cx.notify()),
                // Another program or computer can add, rename or remove a library.
                cx.observe_window_activation(window, move |_, window, cx| {
                    if window.is_window_active() {
                        refresh(cx);
                    }
                }),
            ];
            Self { parts, anchors: Default::default(), opened: None, _changes: changes }
        })
    }

    /// Answer the commands' keys that reach `element`, the window's root, with `bar`.
    pub fn listen(bar: &Entity<Self>, element: Div, window: &Window) -> Div {
        element
            .on_action(window.listener_for(bar, |bar, run: &RunMenuCommand, window, cx| {
                // A key whose command is off goes on to what else takes it.
                if !bar.run(run.0.clone(), window, cx) {
                    cx.propagate();
                }
            }))
            .on_action(window.listener_for(bar, |bar, _: &ToggleFullScreen, window, cx| {
                bar.run(MenuCommand::FullScreen(!window.is_fullscreen()), window, cx);
            }))
            .on_action(window.listener_for(bar, |bar, _: &OpenMenuBar, window, cx| {
                bar.open(Menu::Bae, true, window, cx);
            }))
    }

    /// What `command`'s line and buttons show now. A library's line takes its words and its check
    /// mark from the library's row instead.
    pub fn command_state(&self, command: &MenuCommand, window: &Window, cx: &App) -> CommandState {
        let checked = match command {
            MenuCommand::RestoreOnLaunch(_) => self.parts.restore.read(cx).on(),
            command => {
                self.parts.library.as_ref().is_some_and(|library| library.checked(command, cx))
            }
        };
        CommandState {
            title: command.title(self.parts.strings.read(cx)),
            enabled: self.enabled(command, window, cx),
            checked,
        }
    }

    /// Whether `command` can be used now.
    fn enabled(&self, command: &MenuCommand, window: &Window, cx: &App) -> bool {
        let handled = || self.parts.handlers.of(command, cx).is_some();
        let library = || self.parts.library.as_ref();
        let opens = || self.parts.handlers.opens_libraries().is_some();
        match command {
            MenuCommand::CheckForUpdates
            | MenuCommand::Settings
            | MenuCommand::Quit
            | MenuCommand::About
            | MenuCommand::NewLibrary
            | MenuCommand::ScanCode
            | MenuCommand::EnterCode => handled(),
            MenuCommand::ImportFolder
            | MenuCommand::ShowLibrary
            | MenuCommand::ShowImport
            | MenuCommand::StorageManager
            | MenuCommand::Search
            | MenuCommand::CloseLibrary
            | MenuCommand::OpenLibraryFolder => library().is_some() && handled(),
            MenuCommand::RenameLibrary | MenuCommand::GoToNowPlaying => {
                library().is_some_and(|library| library.enabled(command, cx)) && handled()
            }
            MenuCommand::OpenLibrary(_) | MenuCommand::OpenListed(_) => opens(),
            MenuCommand::PreviousLibrary | MenuCommand::NextLibrary => {
                opens() && library().is_some() && self.parts.libraries.neighbors(cx).is_some()
            }
            MenuCommand::Edit(edit) => {
                let pastes = matches!(edit, EditCommand::Paste | EditCommand::PasteAndMatchStyle);
                window.is_action_available(&*edit.action(), cx)
                    && (!pastes || cx.read_from_clipboard().and_then(|item| item.text()).is_some())
            }
            MenuCommand::Close
            | MenuCommand::Minimize
            | MenuCommand::Zoom(_)
            | MenuCommand::FullScreen(_)
            | MenuCommand::RestoreOnLaunch(_) => true,
            command => library().is_some_and(|library| library.enabled(command, cx)),
        }
    }

    /// Run `command` if it can still be used, and answer whether it ran. The command carries what
    /// the person asked for, such as the check mark to set.
    fn run(&mut self, command: MenuCommand, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // An *Edit* command goes to the field that has the keys as the menu closes.
        if let MenuCommand::Edit(edit) = command {
            window.dispatch_action(edit.action(), cx);
            return true;
        }
        if !self.enabled(&command, window, cx) {
            tracing::debug!("the menu command {command:?} is off, so it did not run");
            return false;
        }
        match &command {
            MenuCommand::Close => window.dispatch_action(Box::new(CloseWindow), cx),
            MenuCommand::Minimize => window.minimize_window(),
            MenuCommand::Zoom(maximized) => {
                if window.is_maximized() != *maximized {
                    window_frame::toggle_maximize(window);
                }
            }
            MenuCommand::FullScreen(full_screen) => {
                if window.is_fullscreen() != *full_screen {
                    window.toggle_fullscreen();
                }
            }
            MenuCommand::RestoreOnLaunch(restore) => {
                let parts = &self.parts;
                choose_restore(*restore, &parts.restore, &parts.alert, &parts.strings, window, cx)
            }
            MenuCommand::OpenLibrary(id) => self.open_library(id.clone(), window, cx),
            MenuCommand::OpenListed(place) => {
                let row = self.parts.libraries.libraries(cx).get(*place);
                let Some(id) = row.map(|library| library.id.clone()) else {
                    tracing::debug!(
                        "no library is listed at place {place}, so its key opened none"
                    );
                    return false;
                };
                self.open_library(id, window, cx);
            }
            MenuCommand::PreviousLibrary | MenuCommand::NextLibrary => {
                let neighbors = self.parts.libraries.neighbors(cx).expect("the command is on");
                let id = if command == MenuCommand::NextLibrary {
                    neighbors.next_id.clone()
                } else {
                    neighbors.previous_id.clone()
                };
                self.open_library(id, window, cx);
            }
            MenuCommand::CheckForUpdates
            | MenuCommand::Settings
            | MenuCommand::Quit
            | MenuCommand::About
            | MenuCommand::NewLibrary
            | MenuCommand::ScanCode
            | MenuCommand::EnterCode
            | MenuCommand::ImportFolder
            | MenuCommand::ShowLibrary
            | MenuCommand::ShowImport
            | MenuCommand::StorageManager
            | MenuCommand::Search
            | MenuCommand::CloseLibrary
            | MenuCommand::OpenLibraryFolder
            | MenuCommand::RenameLibrary
            | MenuCommand::GoToNowPlaying => {
                let handler = self.parts.handlers.of(&command, cx).expect("the command is on");
                let handler = handler.clone();
                handler(window, cx);
            }
            command => {
                self.parts.library.as_ref().expect("the command is on").run(command, window, cx);
            }
        }
        true
    }

    fn open_library(&self, id: String, window: &mut Window, cx: &mut App) {
        let open = self.parts.handlers.opens_libraries().expect("the command is on");
        open.clone()(id, window, cx);
    }

    /// Where each menu's title is painted. A press on one leaves the keys where they are.
    pub(crate) fn titles(&self) -> Vec<AnchorBounds> {
        self.anchors.to_vec()
    }

    /// A title's press: opens its menu in place of the one that is open, or closes its menu
    /// while it is open. An open menu takes each pointer press and key, so only a screen reader
    /// presses a title then.
    fn press_title(&mut self, menu: Menu, window: &mut Window, cx: &mut Context<Self>) {
        let opened = self.opened;
        let closed = self
            .parts
            .presentations
            .update(cx, |stack, cx| stack.close_if_open(opened.map(|(_, id)| id), window, cx));
        if !(closed && opened.is_some_and(|(open, _)| open == menu)) {
            self.open(menu, false, window, cx);
        }
    }

    /// Open `menu` under its title, with the highlight on its first line when a key opened it.
    fn open(&mut self, menu: Menu, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let entries = self.entries(menu, window, cx);
        let highlighted =
            by_key.then(|| entries.iter().position(MenuEntry::is_choosable)).flatten();
        let request = MenuRequest {
            entries,
            kind: MenuKind::Menu,
            placement: MenuPlacement::Below(self.anchors[menu.place()].get()),
            highlighted,
        };
        let bar = cx.weak_entity();
        let beside = Rc::new(move |forward, window: &mut Window, cx: &mut App| {
            let opened = bar.update(cx, |bar, cx| {
                bar.open(menu.beside(forward), true, window, cx);
            });
            if let Err(error) = opened {
                tracing::debug!("the menu bar left the window while its menu was open: {error}");
            }
        });
        let id = self
            .parts
            .presentations
            .update(cx, |stack, cx| stack.open_bar_menu(request, beside, window, cx));
        self.opened = id.map(|id| (menu, id));
        cx.notify();
    }

    /// What `menu` lists, in order.
    fn menu_parts(&self, menu: Menu, window: &Window, cx: &App) -> Vec<Part> {
        use EditCommand::*;
        use MenuCommand as Command;
        use Part::{Divider, Line};
        // A line with a check mark asks for the opposite of the mark it shows.
        let unchecked = |command: Command| !self.command_state(&command, window, cx).checked;
        match menu {
            Menu::Bae => vec![
                Line(Command::CheckForUpdates),
                Divider,
                Line(Command::Settings),
                Divider,
                Line(Command::Quit),
            ],
            Menu::File => vec![
                Line(Command::NewLibrary),
                Line(Command::ScanCode),
                Line(Command::EnterCode),
                Part::OpenLibrary,
                Divider,
                Line(Command::ImportFolder),
                Divider,
                Line(Command::RenameLibrary),
                Line(Command::SyncNow),
                Line(Command::OpenLibraryFolder),
                Line(Command::CopyLibraryId),
                Divider,
                Line(Command::CloseLibrary),
                Line(Command::Close),
            ],
            Menu::Edit => vec![
                Line(Command::Edit(Undo)),
                Line(Command::Edit(Redo)),
                Divider,
                Line(Command::Edit(Cut)),
                Line(Command::Edit(Copy)),
                Line(Command::Edit(Paste)),
                Line(Command::Edit(PasteAndMatchStyle)),
                Line(Command::Edit(Delete)),
                Line(Command::Edit(SelectAll)),
            ],
            Menu::View => vec![
                Line(Command::ShowLibrary),
                Line(Command::ShowImport),
                Line(Command::StorageManager),
                Divider,
                Line(Command::Browse(LibraryBrowserMode::Albums)),
                Line(Command::Browse(LibraryBrowserMode::Artists)),
                Line(Command::Browse(LibraryBrowserMode::Composers)),
                Divider,
                Line(Command::FullWidth(unchecked(Command::FullWidth(true)))),
                Divider,
                Line(Command::Search),
                Divider,
                Line(Command::GoToNowPlaying),
                Line(Command::ToggleQueue),
                Divider,
                Line(Command::FullScreen(!window.is_fullscreen())),
            ],
            Menu::Playback => vec![
                Line(Command::PlayPause),
                Line(Command::NextTrack),
                Line(Command::PreviousTrack),
                Line(Command::Mute),
                Divider,
                Line(Command::CycleRepeat),
                Part::Repeat,
                Divider,
                Line(Command::PauseBetweenSides(unchecked(Command::PauseBetweenSides(true)))),
                Line(Command::RestoreOnLaunch(unchecked(Command::RestoreOnLaunch(true)))),
                Divider,
                Line(Command::ShuffleLibrary),
            ],
            Menu::Window => {
                let zoom = Command::Zoom(!window.is_maximized());
                vec![Line(Command::Minimize), Line(zoom), Divider, Part::OpenWindows]
            }
            Menu::Help => vec![Line(Command::About)],
        }
    }

    fn entries(&self, menu: Menu, window: &mut Window, cx: &mut Context<Self>) -> Vec<MenuEntry> {
        let mut entries = Vec::new();
        for part in self.menu_parts(menu, window, cx) {
            match part {
                Part::Line(command) => entries.push(self.line(command, window, cx)),
                Part::Divider => entries.push(MenuEntry::Divider),
                Part::OpenLibrary => entries.push(self.open_library_submenu(window, cx)),
                Part::Repeat => entries.push(self.repeat_submenu(window, cx)),
                Part::OpenWindows => entries.extend(open_windows(window, &*self.parts.bugs, cx)),
            }
        }
        entries
    }

    fn repeat_submenu(&self, window: &mut Window, cx: &mut Context<Self>) -> MenuEntry {
        let title = text!(self.parts.strings.read(cx), Localizable, "Repeat").into_owned();
        let entries: Vec<_> =
            [BridgeRepeatMode::Off, BridgeRepeatMode::Context, BridgeRepeatMode::Track]
                .into_iter()
                .map(|mode| self.line(MenuCommand::Repeat(mode), window, cx))
                .collect();
        MenuEntry::Submenu(MenuSubmenu {
            id: "repeat".into(),
            title: title.into(),
            entries: entries.into(),
            accessory: None,
        })
    }

    /// `command`'s line, which runs it when picked.
    fn line(&self, command: MenuCommand, window: &mut Window, cx: &mut Context<Self>) -> MenuEntry {
        let state = self.command_state(&command, window, cx);
        MenuEntry::Item(self.item(command, state, window, cx))
    }

    fn item(
        &self,
        command: MenuCommand,
        state: CommandState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiMenuItem {
        let shortcut = command.keys().map(|keys| key_words(keys, self.parts.strings.read(cx)));
        let choose = window.handler_for(&cx.entity(), move |bar, window, cx| {
            bar.run(command.clone(), window, cx);
        });
        GpuiMenuItem::new(state.title, choose)
            .enabled(state.enabled)
            .checked(state.checked)
            .shortcut(shortcut)
    }

    /// *Open Library*: each library by its name, then the neighbours of the open one.
    fn open_library_submenu(&self, window: &mut Window, cx: &mut Context<Self>) -> MenuEntry {
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Core, "ui.gpui.menu.open_library").into_owned();
        let mut entries = self.listed_libraries(window, cx);
        entries.push(MenuEntry::Divider);
        entries.push(self.line(MenuCommand::PreviousLibrary, window, cx));
        entries.push(self.line(MenuCommand::NextLibrary, window, cx));
        MenuEntry::Submenu(MenuSubmenu {
            id: "open-library".into(),
            title: title.into(),
            entries: entries.into(),
            accessory: None,
        })
    }

    /// A line for each library, or one that says why there is none.
    fn listed_libraries(&self, window: &mut Window, cx: &mut Context<Self>) -> Vec<MenuEntry> {
        let strings = self.parts.strings.read(cx);
        let listed: Vec<_> = match self.parts.libraries.listing(cx) {
            LibraryListing::Loading => return vec![MenuEntry::Waiting],
            LibraryListing::Failed(error) => {
                let line = error.display_error(strings).expect("a failed read has words");
                return vec![MenuEntry::Note(line.line.into())];
            }
            LibraryListing::Listed(answer) if !answer.listing.has_libraries => {
                let none = text!(strings, Core, "ui.gpui.menu.no_libraries").into_owned();
                return vec![MenuEntry::Item(GpuiMenuItem::new(none, |_, _| {}).enabled(false))];
            }
            LibraryListing::Listed(answer) => answer
                .listing
                .libraries
                .iter()
                .map(|library| {
                    let title = library.title(strings).into_owned();
                    (library.id.clone(), title, library.is_active)
                })
                .collect(),
        };
        listed
            .into_iter()
            .enumerate()
            .map(|(place, (id, name, is_active))| {
                let command = MenuCommand::OpenLibrary(id);
                let state = CommandState {
                    title: name.into(),
                    enabled: self.enabled(&command, window, cx),
                    checked: is_active,
                };
                let keys = MenuCommand::OpenListed(place)
                    .keys()
                    .map(|keys| key_words(keys, self.parts.strings.read(cx)));
                MenuEntry::Item(self.item(command, state, window, cx).shortcut(keys))
            })
            .collect()
    }
}

/// The app's open windows, `window` checked, each of which its line brings forward.
fn open_windows(window: &Window, bugs: &dyn BugReporter, cx: &App) -> Vec<MenuEntry> {
    let current = window.window_handle();
    cx.windows()
        .into_iter()
        .filter_map(|handle| {
            let Some(title) = window_title(handle.window_id(), cx) else {
                report_bug(
                    bugs,
                    "List the app's windows",
                    format_args!("window {:?} has no title", handle.window_id()),
                    "An open window has no title, so the Window menu leaves it out",
                );
                return None;
            };
            let item = GpuiMenuItem::new(title, move |window, cx| {
                if handle == window.window_handle() {
                    window.activate_window();
                } else {
                    let raised = handle.update(cx, |_, window, _| window.activate_window());
                    if let Err(error) = raised {
                        tracing::debug!("a window closed while the menu was open: {error}");
                    }
                }
            });
            Some(MenuEntry::Item(item.checked(handle == current)))
        })
        .collect()
}

impl<H: LibrarySessionHandle + LibraryCalls> Render for GpuiMenuBarContainer<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let strings = self.parts.strings.read(cx);
        let open = self
            .opened
            .filter(|(_, id)| self.parts.presentations.read(cx).is_open(*id))
            .map(|(menu, _)| menu.place());
        let titles = Menu::ALL.map(|menu| menu.title(strings)).into();
        let direction = TextDirection::translated(strings);
        let press = window.listener_for(&cx.entity(), |bar, place: &usize, window, cx| {
            bar.press_title(Menu::ALL[*place], window, cx);
        });
        GpuiMenuBar {
            titles,
            open,
            anchors: self.anchors.to_vec(),
            press: Rc::new(press),
            direction,
            theme: self.parts.theme.read(cx).theme(),
        }
    }
}

/// Opens the menu at a place of the bar.
type PressTitle = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// The row of the menus' titles.
#[derive(IntoElement)]
pub struct GpuiMenuBar {
    pub titles: Vec<SharedString>,
    /// The place of the title whose menu is open.
    pub open: Option<usize>,
    /// Where each title is painted, for its menu to open under.
    pub anchors: Vec<AnchorBounds>,
    pub press: PressTitle,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl GpuiMenuBar {
    /// The height of the row of titles.
    fn height() -> Pixels {
        ButtonSize::Regular.height() + ThemeSpace::INLINE * 2.
    }
}

impl RenderOnce for GpuiMenuBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let open = self.open;
        let titles: Vec<AnyElement> = self
            .titles
            .into_iter()
            .zip(self.anchors)
            .enumerate()
            .map(|(place, (title, anchor))| {
                let expanded = open == Some(place);
                let (press, reader) = (self.press.clone(), self.press.clone());
                let view = div()
                    .relative()
                    .id(("menu-title", place))
                    .debug_selector(move || format!("menu-title-{place}"))
                    .role(Role::MenuItem)
                    .aria_label(title.clone())
                    .aria_expanded(expanded)
                    .px(ThemeSpace::RELATED)
                    .py(ThemeSpace::INLINE)
                    .rounded(ThemeRadius::ARTWORK)
                    .when(expanded, |view| view.bg(theme.color(GpuiThemeColor::HOVER)))
                    .hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)))
                    // The press leaves the keys where they are, so an *Edit* command reaches the
                    // field that had them.
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(move |_, window, cx| press(&place, window, cx))
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        reader(&place, window, cx)
                    })
                    .child(shown_text(title, cx))
                    .child(anchor.record());
                let semantics = Semantics::new(shot_elements::Role::Other, "menuitem");
                ControlElement::state(view, true).menu(true).observed(semantics, cx)
            })
            .collect();
        self.direction
            .row(GpuiThemeTextStyle::BODY.styled_div(true))
            .id("menu-bar")
            .role(Role::MenuBar)
            .flex_none()
            .w_full()
            .h(Self::height())
            .items_center()
            .px(ThemeSpace::INLINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(titles)
    }
}

#[cfg(test)]
#[path = "menu_bar_tests.rs"]
mod menu_bar_tests;
