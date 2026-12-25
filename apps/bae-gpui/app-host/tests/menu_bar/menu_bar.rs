//! The menu bar over the fake core, in a window of its own with a field and the window's
//! sheets and menus, as the main window has it.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use bae_gpui::{set_window_title, CommandState, GpuiMenuBarContainer, MenuCommand, MenuHandlers};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiWindowTheme};
use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeRepeatMode,
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus,
    view_work_counter::ViewWorkCounter,
    PresentationId, Presentations, SheetRequest,
};
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::{fake_album_page, FakeAlbumBrowse, FakeAppHandle, FakeLibrary};
use bae_gpui_form_fields::{EditorOptions, InputKind, TextEditor};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, Role, Styled, Window, WindowHandle,
};

use crate::{test_strings::english, FakeApp};

#[path = "menu_bar/library_menu_commands_tests.rs"]
mod library_menu_commands_tests;

#[path = "menu_bar/main_menu_items_tests.rs"]
mod main_menu_items_tests;

#[path = "menu_bar/menu_bar_interaction_tests.rs"]
mod menu_bar_interaction_tests;

#[path = "menu_bar/open_library_menu_tests.rs"]
mod open_library_menu_tests;

#[path = "menu_bar/store_command_tests.rs"]
mod store_command_tests;

#[path = "menu_bar/window_list_tests.rs"]
mod window_list_tests;

/// A library with one album, which the queue repeats one track of, shown full width and paused
/// between sides.
pub(crate) fn library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.repeat_mode = BridgeRepeatMode::Track;
    let config = library.config.as_mut().expect("the fixture has a config");
    config.library_full_width = true;
    config.pause_between_sides = true;
    library.browse = FakeAlbumBrowse::new(
        Default::default(),
        |list| match list {
            BridgeAlbumsList::AlbumGrid { .. } => BridgeAlbumsListRows::Albums {
                rows: vec![BridgeAlbumAppearance {
                    album: fake_album_page("album-1", "release-1").head.album,
                    primary_release_unplayable: false,
                    display_artist_line: None,
                }],
            },
            BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
            BridgeAlbumsList::Composers { .. } => {
                BridgeAlbumsListRows::Composers { rows: Vec::new() }
            }
        },
        Vec::new(),
    );
    library
}

/// The window the menu bar stands in.
pub(crate) struct MenuStage {
    bar: Entity<GpuiMenuBarContainer<FakeAppHandle>>,
    focus: FocusHandle,
    editor: Entity<TextEditor>,
    presentations: Entity<Presentations>,
    _error_alert: Entity<ErrorAlert>,
    button: FocusHandle,
    presses: Rc<Cell<usize>>,
    theme: GpuiTheme,
}

impl Render for MenuStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let presses = self.presses.clone();
        let control = Control::new("stage-button", "Press", &self.button);
        let button = control.action(
            control.element(div().child("Press"), Role::Button, self.theme),
            OnReturn::PassOn,
            move |_, _| presses.set(presses.get() + 1),
        );
        let body = div()
            .size_full()
            .child(self.bar.clone())
            .child(self.editor.clone())
            .child(button)
            .child(self.presentations.clone());
        let root = focus::window_root(body, &self.focus);
        ViewWorkCounter::root(GpuiMenuBarContainer::listen(&self.bar, root, window), cx)
    }
}

/// The commands and calls that the app's handlers were run with, in order.
pub(crate) type Handled = Rc<RefCell<Vec<String>>>;

/// A handler for each command that has one, which records it in `handled`.
pub(crate) fn handlers(handled: &Handled) -> MenuHandlers {
    let mut handlers = MenuHandlers::default();
    for command in [
        MenuCommand::Settings,
        MenuCommand::Quit,
        MenuCommand::About,
        MenuCommand::NewLibrary,
        MenuCommand::ScanCode,
        MenuCommand::EnterCode,
        MenuCommand::ImportFolder,
        MenuCommand::ShowLibrary,
        MenuCommand::ShowImport,
        MenuCommand::StorageManager,
        MenuCommand::RenameLibrary,
        MenuCommand::OpenLibraryFolder,
        MenuCommand::CloseLibrary,
        MenuCommand::Search,
        MenuCommand::GoToNowPlaying,
    ] {
        let handled = handled.clone();
        let name = format!("{command:?}");
        handlers = handlers.on(command, move |_, _| handled.borrow_mut().push(name.clone()));
    }
    let opened = handled.clone();
    handlers.open_library(move |id, _, _| opened.borrow_mut().push(format!("open {id}")))
}

/// An open [`MenuStage`] and the input that goes to it.
pub(crate) struct MenuWindow {
    handle: WindowHandle<MenuStage>,
    pub(crate) input: HarnessWindow,
}

/// Opens a window with the app's menu bar, the window's root holding the keys.
pub(crate) async fn open_menu_bar(app: &mut FakeApp, handlers: MenuHandlers) -> MenuWindow {
    let window = open_menu_bar_unsettled(app, handlers).await;
    app.settle().expect("the menu window opens settled");
    window
}

/// [`open_menu_bar`] in an app that does not settle, as while a call of its core is held.
pub(crate) async fn open_menu_bar_unsettled(
    app: &mut FakeApp,
    handlers: MenuHandlers,
) -> MenuWindow {
    let root = app.root.entity(&app.cx).expect("the test window is open");
    let opening = app.cx.update(|cx| {
        cx.open_window(Default::default(), move |window, cx| {
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), window.appearance()),
                cx,
            );
            let strings = english().into_entity(cx);
            let focus = cx.focus_handle();
            let presentations = cx.new(|cx| {
                Presentations::new(focus.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            let (bar, alert) = root.update(cx, |root, cx| {
                let bar = root.menu_bar(handlers, presentations.clone(), window, cx);
                (bar.expect("the library host has started"), root.error_alert())
            });
            let field_strings = strings.clone();
            let error_alert =
                cx.new(|cx| ErrorAlert::new(alert, presentations.clone(), strings, window, cx));
            let editor = cx.new(|cx| {
                TextEditor::new(
                    EditorOptions {
                        id: "field".into(),
                        label: "Field".into(),
                        placeholder: "".into(),
                        input: InputKind::Text,
                    },
                    String::new(),
                    field_strings,
                    theme.clone(),
                    window,
                    cx,
                )
            });
            window.focus(&focus, cx);
            set_window_title(window, "Menu", cx);
            // The test closes the window as the app's last step.
            window.on_window_should_close(cx, |_, _| true);
            let button = cx.focus_handle();
            let presses = Rc::default();
            let theme = theme.read(cx).theme();
            cx.new(|_| MenuStage {
                bar,
                focus,
                editor,
                presentations,
                _error_alert: error_alert,
                button,
                presses,
                theme,
            })
        })
    });
    app.cx.run_until_parked();
    let handle = opening.await.expect("the menu window opened");
    let mut input = HarnessWindow::new(handle.into(), &app.cx);
    input.set_viewport();
    input.visual.update(|window, _| window.activate_window());
    MenuWindow { handle, input }
}

impl MenuWindow {
    /// Open the menu at the title `title` of the bar and choose the line whose words start with
    /// `words`.
    pub(crate) fn choose(&mut self, app: &mut FakeApp, title: &'static str, words: &str) {
        let budget = WorkBudget::discrete("Choose a command in a menu");
        self.choose_within(app, title, words, budget);
    }

    /// [`Self::choose`] for a command whose choice stays within `budget`.
    pub(crate) fn choose_within(
        &mut self,
        app: &mut FakeApp,
        title: &'static str,
        words: &str,
        budget: WorkBudget,
    ) {
        app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| self.input.click(title));
        self.input.type_text(words);
        app.settle().unwrap();
        app.counted(budget, |_| self.input.shortcut("enter"));
    }

    pub(crate) fn state(&self, app: &mut FakeApp, command: MenuCommand) -> CommandState {
        self.handle
            .update(&mut app.cx, |stage, window, cx| {
                stage.bar.read(cx).command_state(&command, window, cx)
            })
            .expect("the menu window is open")
    }

    /// Give the keys to the field.
    pub(crate) fn focus_field(&self, app: &mut FakeApp) {
        self.handle
            .update(&mut app.cx, |stage, window, cx| {
                let focus = stage.editor.focus_handle(cx);
                window.focus(&focus, cx);
            })
            .expect("the menu window is open");
    }

    /// Give the keys to the button.
    pub(crate) fn focus_button(&self, app: &mut FakeApp) {
        self.handle
            .update(&mut app.cx, |stage, window, cx| {
                let focus = stage.button.clone();
                window.focus(&focus, cx);
            })
            .expect("the menu window is open");
    }

    /// How often the button was pressed.
    pub(crate) fn presses(&self, app: &mut FakeApp) -> usize {
        self.handle
            .update(&mut app.cx, |stage, _, _| stage.presses.get())
            .expect("the menu window is open")
    }

    /// What the field holds.
    pub(crate) fn field_text(&self, app: &mut FakeApp) -> String {
        self.handle
            .update(&mut app.cx, |stage, _, cx| stage.editor.read(cx).text().to_owned())
            .expect("the menu window is open")
    }

    /// Open a sheet over the window, which takes the keys.
    pub(crate) fn open_sheet(&self, app: &mut FakeApp) -> PresentationId {
        self.handle
            .update(&mut app.cx, |stage, window, cx| {
                let focus = cx.focus_handle();
                let keys = focus.clone();
                let request = SheetRequest {
                    face: Rc::new(move |_, _, _| {
                        div().size_full().track_focus(&keys).into_any_element()
                    }),
                    focus,
                    cancel: None,
                    scrim: true,
                    independent: false,
                };
                stage.presentations.update(cx, |stack, cx| stack.open_sheet(request, window, cx))
            })
            .expect("the menu window is open")
    }
}
