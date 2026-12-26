//! The main window over one open library: the title bar with the menu bar under it, the section
//! the person is in, the side pane and the playback bar, with what the window shows over them.

mod playback_messages;

use std::{rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_album_tracks::ChooseSaveFile;
use bae_gpui_bae_kit::{diagnostics::AppBug, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit::{strings::Strings, text_direction::TextDirection, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::{
    CastStart, ImageCore, LaunchProblems, LibraryCalls, PlaybackStore, PreviewAudio,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, PresentationId, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_document_viewer::GpuiDocumentViewer;
use bae_gpui_import_preview::GpuiPreviewOverlay;
use bae_gpui_import_window::ImportFilePanels;
use bae_gpui_now_playing::GpuiPlaybackCastPin;
use bae_gpui_picture_gallery::PictureDialog;
use bae_gpui_playlists::GpuiPlaylistSheets;
use bae_gpui_services::{
    artwork::PictureTextReader,
    desktop_services::DesktopServices,
    file_panels::{FilePanel, FilePanelResult, PathAnswer},
    import_folder_entry::{ImportFolderEntry, OpenTarget},
    load_error::LoadError,
    network_names::ReadNetworkNames,
    now_playing_navigation_action::NowPlayingNavigationAction,
    ui_store::{MainSection, OpenDocument, UiStore},
};
use bae_gpui_storage_manager::ChooseFolder;
use gpui::{
    div, AnyElement, AnyView, App, Context, Entity, ExternalPaths, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Render, Styled, Window,
};

use crate::{
    app_service::ImportSection,
    main_window_layout::{GpuiMainWindowLayout, MainWindowLayoutState, MainWindowSection},
    menu_bar::GpuiMenuBarContainer,
    menu_command::MenuCommand,
    menu_handlers::MenuHandlers,
    search_card::{GpuiSearchCard, SearchPick},
    title_bar::GpuiTitleBar,
};
use playback_messages::PlaybackMessages;

/// What the main window asks of the app around it.
pub(crate) struct MainWindowHost {
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
    pub presentations: Entity<Presentations>,
    /// The window root's focus, which takes the keys back from the search field.
    pub root_focus: FocusHandle,
    pub text_reader: Arc<dyn PictureTextReader>,
    pub launch: LaunchProblems,
    /// Why the last switch from the open library failed.
    pub load_error: Entity<Option<LoadError>>,
    pub read_names: ReadNetworkNames,
    pub open_settings: WindowAction,
    pub open_storage_manager: WindowAction,
    pub choose_file: ChooseSaveFile,
    pub choose_folder: ChooseFolder,
    pub choose_picture: PictureDialog,
    pub import_file_panels: ImportFilePanels,
    pub now: Rc<dyn Fn() -> SystemTime>,
}

/// Makes the side pane's views, for each time the pane opens.
pub(crate) type MakeSidePane = Box<dyn Fn(&mut Window, &mut App) -> AnyView>;

/// The open library's views and stores that the window puts together.
pub(crate) struct MainWindowViews<H: DesktopServices + LibraryCalls + ImageCore> {
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    stack: Entity<Presentations>,
    title_bar: GpuiTitleBar<H>,
    /// Library search's results, under the title bar's field.
    search: Entity<GpuiSearchCard<H>>,
    library: AnyView,
    playback_bar: AnyView,
    side_pane: MakeSidePane,
    preview: Entity<GpuiPreviewOverlay>,
    audio: Arc<H::PreviewAudio>,
    playback_store: Entity<PlaybackStore>,
    cast_start: Entity<CastStart>,
    playback: Arc<H::Playback>,
    unanswered: UnansweredCount,
    import_folder: Rc<ImportFolderEntry>,
    navigation: NowPlayingNavigationAction,
    /// Opens the folder panel.
    choose_folder: ChooseFolder,
    now: Rc<dyn Fn() -> SystemTime>,
    report_bug: Rc<dyn Fn(AppBug)>,
    /// The Import section, which the window draws while it is the active one.
    import: ImportSection,
    /// The sheets that follow their stores, which the window keeps.
    _sheets: (Entity<GpuiPlaybackCastPin>, Entity<GpuiPlaylistSheets<H>>),
}

impl<H: DesktopServices + LibraryCalls + ImageCore> MainWindowViews<H> {
    pub(crate) fn new(
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        stack: Entity<Presentations>,
        title_bar: GpuiTitleBar<H>,
        search: Entity<GpuiSearchCard<H>>,
        library: AnyView,
        playback_bar: AnyView,
        side_pane: MakeSidePane,
        preview: Entity<GpuiPreviewOverlay>,
        audio: Arc<H::PreviewAudio>,
        playback_store: Entity<PlaybackStore>,
        cast_start: Entity<CastStart>,
        playback: Arc<H::Playback>,
        unanswered: UnansweredCount,
        import_folder: Rc<ImportFolderEntry>,
        navigation: NowPlayingNavigationAction,
        choose_folder: ChooseFolder,
        now: Rc<dyn Fn() -> SystemTime>,
        report_bug: Rc<dyn Fn(AppBug)>,
        sheets: (Entity<GpuiPlaybackCastPin>, Entity<GpuiPlaylistSheets<H>>),
        import: ImportSection,
    ) -> Self {
        Self {
            ui,
            strings,
            theme,
            stack,
            title_bar,
            search,
            library,
            playback_bar,
            side_pane,
            preview,
            audio,
            playback_store,
            cast_start,
            playback,
            unanswered,
            import_folder,
            navigation,
            choose_folder,
            now,
            report_bug,
            import,
            _sheets: sheets,
        }
    }
}

/// The main window of one open library, which the app keeps as long as the library is open.
///
/// The section, the side pane and the lists whose rows are views of their own are embedded
/// uncached, so that each row renders when it changes.
pub(crate) struct GpuiMainWindow<H: DesktopServices + LibraryCalls + ImageCore> {
    views: MainWindowViews<H>,
    layout: std::rc::Rc<MainWindowLayoutState>,
    buttons: GpuiWindow,
    menu_bar: Option<Entity<GpuiMenuBarContainer<H>>>,
    /// The side pane's views while it shows.
    side_pane: Option<AnyView>,
    /// The document that the viewer shows, and the viewer.
    document: Option<(OpenDocument, PresentationId)>,
    /// The control that had the keys as the preview started.
    preview_invoker: Option<Option<FocusHandle>>,
    /// Whether the folder panel of *Import folder…* has yet to answer.
    choosing_import_folder: bool,
    messages: PlaybackMessages,
}

impl<H: DesktopServices + LibraryCalls + ImageCore> GpuiMainWindow<H> {
    pub(crate) fn new(
        views: MainWindowViews<H>,
        layout: MainWindowLayoutState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&views.ui, window, |main, _, window, cx| main.follow_ui(window, cx)).detach();
        cx.observe(&views.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&views.theme, |_, _, cx| cx.notify()).detach();
        // The title bar is faint in a window that is not the active one.
        cx.observe_window_activation(window, |_, _, cx| cx.notify()).detach();
        let preview = views.playback_store.read(cx).preview().clone();
        cx.observe_in(&preview, window, |main, _, window, cx| main.follow_preview(window, cx))
            .detach();
        cx.subscribe_in(&views.search, window, |main, _, pick, window, cx| {
            main.open_result(pick, window, cx)
        })
        .detach();
        let audio = views.audio.clone();
        cx.on_release(move |_, _| audio.preview_stop()).detach();
        let messages = PlaybackMessages::new(&views, window, cx);
        let mut main = Self {
            views,
            layout: std::rc::Rc::new(layout),
            buttons: GpuiWindow::new(cx),
            menu_bar: None,
            side_pane: None,
            document: None,
            preview_invoker: None,
            choosing_import_folder: false,
            messages,
        };
        main.follow_ui(window, cx);
        main.follow_preview(window, cx);
        main.follow_messages(window, cx);
        main
    }

    /// Show `bar` under the title bar.
    pub(crate) fn set_menu_bar(
        &mut self,
        bar: Entity<GpuiMenuBarContainer<H>>,
        cx: &mut Context<Self>,
    ) {
        let titles = bar.read(cx).titles();
        self.views.search.update(cx, |search, _| search.leave_menu_titles(titles));
        self.menu_bar = Some(bar);
    }

    /// What the menu bar does with a command that needs this window.
    pub(crate) fn menu_handlers(main: &Entity<Self>) -> MenuHandlers {
        let on = |command: MenuCommand,
                  handlers: MenuHandlers,
                  act: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let main = main.downgrade();
            handlers.on(command, move |window, cx| {
                // A released window has no library for the command.
                main.update_unless_released(cx, |main, cx| act(main, window, cx));
            })
        };
        let mut handlers = MenuHandlers::default();
        handlers = on(MenuCommand::Search, handlers, |main, window, cx| {
            main.views.title_bar.focus_search(window, cx);
        });
        handlers = on(MenuCommand::ImportFolder, handlers, |main, _, cx| {
            main.views.ui.update(cx, |ui, cx| ui.set_import_folder_picker_presented(true, cx));
        });
        handlers = on(MenuCommand::ShowLibrary, handlers, |main, _, cx| {
            main.views.ui.update(cx, |ui, cx| ui.switch_section(MainSection::Library, cx));
        });
        handlers = on(MenuCommand::ShowImport, handlers, |main, _, cx| {
            main.views.ui.update(cx, |ui, cx| ui.switch_section(MainSection::Importing, cx));
        });
        handlers = on(MenuCommand::GoToNowPlaying, handlers, |main, window, cx| {
            main.views.navigation.perform(window, cx);
        });
        handlers
    }

    fn follow_ui(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_document(window, cx);
        self.ask_for_import_folder(window, cx);
        cx.notify();
    }

    /// Show the document that the UI store opened, and withdraw the viewer as it is dismissed.
    fn follow_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let document = self.views.ui.read(cx).document().cloned();
        if document.as_ref() == self.document.as_ref().map(|(document, _)| document) {
            return;
        }
        if let Some((_, viewer)) = self.document.take() {
            self.views.stack.update(cx, |stack, cx| stack.withdraw(viewer, window, cx));
        }
        let Some(document) = document else { return };
        let ui = self.views.ui.clone();
        let done: WindowAction = Rc::new(move |_, cx| {
            ui.update(cx, |ui, cx| ui.dismiss_document(cx));
        });
        let viewer = GpuiDocumentViewer::present(
            &self.views.stack,
            document.name.clone().into(),
            document.text.clone().into(),
            done,
            self.views.strings.clone(),
            self.views.theme.clone(),
            window,
            cx,
        );
        self.document = Some((document, viewer));
    }

    /// Open the search result the person chose, with the search field emptied.
    fn open_result(&mut self, pick: &SearchPick, window: &mut Window, cx: &mut Context<Self>) {
        self.views.title_bar.clear_search(window, cx);
        pick.open(&self.views.ui, cx);
    }

    /// Open the folder panel that the UI store asks for.
    fn ask_for_import_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.choosing_import_folder
            || !self.views.ui.read(cx).is_import_folder_picker_presented()
        {
            return;
        }
        let main = cx.weak_entity();
        let answer: PathAnswer = Box::new(move |chosen, window, cx| {
            // A released window has no library to import into.
            main.update_unless_released(cx, |main, cx| main.took_import_folder(chosen, window, cx));
        });
        let panel = FilePanel::directory(None);
        match (self.views.choose_folder)(panel, answer, window, cx) {
            Some(Ok(())) => self.choosing_import_folder = true,
            Some(Err(error)) => self.took_import_folder(Err(error), window, cx),
            // A library that has closed imports nothing.
            None => {}
        }
    }

    fn took_import_folder(
        &mut self,
        chosen: FilePanelResult<std::path::PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.choosing_import_folder = false;
        let window_id = window.window_handle().window_id();
        match chosen {
            Ok(Some(folder)) => self.views.import_folder.take(window_id, &folder, cx),
            Ok(None) => {}
            Err(error) => {
                let strings = self.views.strings.read(cx);
                let line = error.message(strings).into_owned();
                let shown = bae_gpui_bae_kit::bridge_words::DisplayError::new(line);
                self.views.ui.update(cx, |ui, cx| ui.show_error(window_id, shown, None, cx));
            }
        }
        self.views.ui.update(cx, |ui, cx| ui.set_import_folder_picker_presented(false, cx));
    }

    /// Give the preview the keys as it starts, and give them back as it ends.
    fn follow_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let previews = !matches!(
            self.views.playback_store.read(cx).preview().read(cx),
            bae_gpui_bae_kit::BridgePreviewState::Idle
        );
        let stack = self.views.stack.clone();
        match (previews, self.preview_invoker.take()) {
            (true, None) => {
                let overlay = self.views.preview.focus_handle(cx);
                let had = stack.update(cx, |stack, cx| stack.give_keys(overlay, window, cx));
                self.preview_invoker = Some(had);
            }
            (true, invoker) => self.preview_invoker = invoker,
            (false, Some(Some(invoker))) => {
                stack.update(cx, |stack, cx| stack.give_keys(invoker, window, cx));
            }
            (false, Some(None) | None) => {}
        }
        cx.notify();
    }

    /// The side pane's views, which are made as the pane opens and released once it has closed.
    fn side_pane_element(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let open = self.views.ui.read(cx).side_pane().0;
        let motion = self.layout.side_pane();
        let now = cx.background_executor().now();
        // Before the layout turns to a closed pane, the pane's clock still says it is open.
        let shows = open || (!cx.reduce_motion() && (motion.is_open() || motion.is_moving(now)));
        if !shows {
            self.side_pane = None;
        } else if self.side_pane.is_none() {
            self.side_pane = Some((self.views.side_pane)(window, cx));
        }
        match &self.side_pane {
            Some(pane) => pane.clone().into_any_element(),
            None => div().into_any_element(),
        }
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> Render for GpuiMainWindow<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let side_pane = self.side_pane_element(window, cx);
        let ui = self.views.ui.read(cx);
        let section = match ui.active_section() {
            MainSection::Library => {
                MainWindowSection { view: self.views.library.clone(), moves_itself: true }
            }
            MainSection::Importing => {
                MainWindowSection { view: self.views.import.view.clone(), moves_itself: false }
            }
        };
        let side_pane_open = ui.side_pane().0;
        let frame = WindowFrame::for_window(window);
        let title_bar = div()
            .flex()
            .flex_col()
            .w_full()
            .child(self.views.title_bar.element(
                &self.buttons,
                frame,
                !window.is_window_active(),
                window,
                cx,
            ))
            .children(self.menu_bar.as_ref().map(GpuiMenuBarContainer::cached));
        let direction = TextDirection::translated(self.views.strings.read(cx));
        let layout = GpuiMainWindowLayout {
            state: self.layout.clone(),
            side_pane_open,
            title_bar: title_bar.into_any_element(),
            section,
            side_pane,
            playback_bar: self.views.playback_bar.clone().into_any_element(),
            direction,
            theme: self.views.theme.read(cx).theme(),
        };
        let main = cx.weak_entity();
        div()
            .size_full()
            .relative()
            .on_drop(move |paths: &ExternalPaths, window, cx| {
                let targets = paths.paths().iter().cloned().map(OpenTarget::Path).collect();
                let window_id = window.window_handle().window_id();
                main.update_unless_released(cx, |main, cx| {
                    main.views.import_folder.open(window_id, targets, cx)
                });
            })
            .child(layout)
            .child(self.views.search.clone())
            .child(self.views.preview.clone())
    }
}
