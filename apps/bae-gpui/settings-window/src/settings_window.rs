//! The Settings window: the panes down the side, the chosen one beside them.

use std::{rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    restore_preference::GpuiRestorePreference,
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_services::{
    AppService, ConfigStore, DeviceStorageStore, DeviceTimeZone, ImageCore, ImageStore, Library,
    LibraryCalls, SyncStatusStore,
};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::{
    focus, shot_elements, view_work_counter::ViewWorkCounter, Presentations, WindowAction,
};
use bae_gpui_components::{ErrorAlert, GpuiWindow, WindowFrame};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    desktop_services::DesktopServices,
    file_manager::OpenFolder,
    kept_library_store::KeptLibraryStore,
    network_names::ReadNetworkNames,
    outputs::Outputs,
    settings_navigation::{SettingsNavigation, SettingsPage},
    subsonic_store::SubsonicStore,
    ui_store::UiStore,
    windows_security::OpenWindowsSecurity,
};
use gpui::{
    div, px, size, AnyElement, AnyView, App, AppContext, Context, Div, Entity, FocusHandle,
    IntoElement, ParentElement, Pixels, Render, Size, StyleRefinement, Styled, Subscription,
    Window,
};

use crate::{
    cloud_home_setup::{cloud_home_setup, restore_code_printer},
    gpui_kept_here::KeptHereCalls,
    gpui_settings_sync::{GpuiSettingsSync, SyncPageParts},
    gpui_settings_sync_setup::PrintRestoreCode,
    save_preset_editor::SavePresetEditors,
    settings_about::{BuildStamp, GpuiSettingsAbout},
    settings_appearance::GpuiSettingsAppearance,
    settings_automation::GpuiSettingsAutomation,
    settings_import::{GpuiSettingsImport, ImportPaneCalls},
    settings_library::{
        FolderOpener, GpuiSettingsLibrary, LibraryPaneCaller, LibraryPaneStores,
        LibrarySettingsStores, MakePeoplePage, MakeSyncPage, SetUpCloudHome,
    },
    settings_pane_parts::SettingsPaneParts,
    settings_playback::{GpuiSettingsPlayback, PlaybackPaneStores},
    settings_save_as::GpuiSettingsSaveAs,
    settings_sidebar::page_title,
    settings_sidebar_view::SettingsSidebarView,
    settings_storage::GpuiSettingsStorage,
    settings_subsonic::GpuiSettingsSubsonic,
    settings_transfers::GpuiSettingsTransfers,
    sync_fix_button::SyncFixActions,
    ChoosePicture, GpuiPageHeading, GpuiSettingsPeople, GpuiSettingsSidebar, PeoplePageStores,
};

/// What the panes of bae's two servers call and read.
pub struct ServerPaneStores<H: DesktopServices> {
    automation: Arc<H::Automation>,
    subsonic: Arc<H::SubsonicServer>,
    /// What the Subsonic server is doing, which the pane list shows too.
    subsonic_store: Entity<SubsonicStore>,
    network_names: ReadNetworkNames,
    /// Hears a retry of a read that has stopped.
    reporter: BugReports,
}

impl<H: DesktopServices> ServerPaneStores<H> {
    pub fn new(
        automation: Arc<H::Automation>,
        subsonic: Arc<H::SubsonicServer>,
        subsonic_store: Entity<SubsonicStore>,
        network_names: ReadNetworkNames,
        reporter: BugReports,
    ) -> Self {
        Self { automation, subsonic, subsonic_store, network_names, reporter }
    }
}

/// What the Sync page takes from the app: the fixes the app carries out, the time that *Last
/// synced* and a countdown are told from, and the system's own pages.
pub struct SyncPageApp {
    pub actions: SyncFixActions,
    pub now: Rc<dyn Fn() -> SystemTime>,
    pub open_windows_security: OpenWindowsSecurity,
}

/// What each Sync page is made of.
struct SyncPageSources<H: DesktopServices + LibraryCalls> {
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    cloud: Arc<H::CloudSyncSetup>,
    status: SyncStatusStore,
    config: ConfigStore,
    kept: Entity<KeptLibraryStore>,
    keeping: KeptHereCalls<H::LibraryKeeping>,
    print: PrintRestoreCode,
    reporter: BugReports,
    zone: Entity<DeviceTimeZone>,
    sync_page: SyncPageApp,
}

fn sync_page_maker<H: DesktopServices + LibraryCalls>(from: SyncPageSources<H>) -> MakeSyncPage {
    Rc::new(move |reveal, set_up, window, cx| {
        let of = SyncPageParts::new(
            from.parts.clone(),
            from.library.sync(),
            from.cloud.clone(),
            from.status.clone(),
            from.config.clone(),
            from.kept.clone(),
            from.keeping.clone(),
            reveal,
            from.print.clone(),
            from.reporter.clone(),
            from.zone.clone(),
            from.sync_page.now.clone(),
            from.sync_page.actions.clone(),
            set_up,
        );
        cx.new(|cx| GpuiSettingsSync::new(of, window, cx)).into()
    })
}

/// Logs a failed call and shows it in the window's alert.
pub type ReportFailure = Rc<dyn Fn(&'static str, &BridgeError, &mut App)>;

/// The view of one page's pane.
enum Pane {
    /// The window draws the page's heading over it.
    Titled(AnyView),
    /// A [`Self::Titled`] pane with a logo that floats in it: a view of its own,
    /// which the window draws over the pane.
    UnderLogo(AnyView, AnyView),
    /// The pane draws its own heading, which names the page open inside it.
    Headed(AnyView),
}

/// Makes the view of a page's pane.
type MakePane = Box<dyn Fn(SettingsPage, &mut Window, &mut App) -> Option<Pane>>;

/// Makes each pane with the stores it reads. A page whose pane is not built
/// shows its heading alone.
#[expect(clippy::too_many_arguments, reason = "each is one thing a pane reads")]
fn pane_maker<H: DesktopServices + LibraryCalls + ImageCore>(
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    library_stores: LibraryPaneStores<H>,
    people_stores: PeoplePageStores<H>,
    playback_stores: PlaybackPaneStores,
    folders: Entity<FolderOpener>,
    sync_page: MakeSyncPage,
    set_up_cloud_home: SetUpCloudHome,
    outbox: Entity<OutboxStore>,
    downloads: Entity<DownloadStore>,
    storage: Entity<DeviceStorageStore>,
    build: BuildStamp,
    check_for_updates: Option<WindowAction>,
    servers: ServerPaneStores<H>,
    config: ConfigStore,
    import: ImportPaneCalls<H>,
    outputs: Entity<Outputs<H::Outputs>>,
    editors: SavePresetEditors<H::Outputs>,
) -> MakePane {
    let (people_parts, people_library) = (parts.clone(), library.clone());
    let people_page: MakePeoplePage = Rc::new(move |back, window, cx| {
        let (parts, library) = (people_parts.clone(), people_library.clone());
        let stores = people_stores.clone();
        cx.new(|cx| GpuiSettingsPeople::new(parts, stores, library, back, window, cx)).into()
    });
    let caller = LibraryPaneCaller { sync_page, set_up_cloud_home, people_page, folders };
    Box::new(move |page, window, cx| match page {
        SettingsPage::Appearance => {
            let pane = cx.new(|cx| GpuiSettingsAppearance::new(parts.clone(), library.clone(), cx));
            Some(Pane::Titled(pane.into()))
        }
        SettingsPage::Library => {
            let pane = cx.new(|cx| {
                GpuiSettingsLibrary::new(
                    parts.clone(),
                    library_stores.clone(),
                    library.clone(),
                    caller.clone(),
                    cx,
                )
            });
            Some(Pane::Headed(pane.into()))
        }
        SettingsPage::Playback => {
            let pane = cx.new(|cx| {
                GpuiSettingsPlayback::new(
                    parts.clone(),
                    playback_stores.clone(),
                    library.clone(),
                    cx,
                )
            });
            Some(Pane::Titled(pane.into()))
        }
        SettingsPage::Automation => {
            let pane = cx.new(|cx| {
                GpuiSettingsAutomation::new(
                    parts.clone(),
                    servers.automation.clone(),
                    servers.reporter.clone(),
                    window,
                    cx,
                )
            });
            Some(Pane::Titled(pane.into()))
        }
        SettingsPage::Subsonic => {
            let pane = cx.new(|cx| {
                GpuiSettingsSubsonic::new(
                    parts.clone(),
                    servers.subsonic.clone(),
                    servers.subsonic_store.clone(),
                    servers.network_names.clone(),
                    window,
                    cx,
                )
            });
            Some(Pane::Titled(pane.into()))
        }
        SettingsPage::Transfers => {
            let pane = cx.new(|cx| {
                GpuiSettingsTransfers::new(
                    parts.clone(),
                    library.clone(),
                    outbox.clone(),
                    downloads.clone(),
                    cx,
                )
            });
            Some(Pane::Titled(pane.into()))
        }
        SettingsPage::Storage => {
            let pane = cx.new(|cx| {
                let home = config.home().clone();
                GpuiSettingsStorage::new(parts.clone(), library.clone(), storage.clone(), home, cx)
            });
            Some(Pane::Titled(pane.into()))
        }
        SettingsPage::SaveAs => {
            let pane = cx.new(|cx| {
                let formats = (outputs.clone(), editors.clone());
                GpuiSettingsSaveAs::new(parts.clone(), config.clone(), formats, window, cx)
            });
            Some(Pane::Titled(pane.into()))
        }
        SettingsPage::About => {
            let check = check_for_updates.clone();
            let pane = cx.new(|cx| GpuiSettingsAbout::new(parts.clone(), build, check, cx));
            let logo = pane.read(cx).logo();
            Some(Pane::UnderLogo(pane.into(), logo.into()))
        }
        SettingsPage::Import => {
            let pane = cx.new(|cx| {
                GpuiSettingsImport::new(parts.clone(), config.clone(), import.clone(), window, cx)
            });
            Some(Pane::Titled(pane.into()))
        }
    })
}

/// What the Settings window shows under its caption buttons: the pane list
/// beside the chosen pane, which is under its heading.
pub struct GpuiSettingsLayout {
    /// The [`GpuiSettingsSidebar`], or a view of it.
    pub sidebar: AnyElement,
    /// None over a pane that draws its own.
    pub heading: Option<GpuiPageHeading>,
    pub pane: Option<AnyElement>,
}

impl GpuiSettingsLayout {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Div {
        let direction = TextDirection::translated(strings);
        let main = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .px(ThemeSpace::EDGE + ThemeSpace::INLINE)
            .py(ThemeSpace::EDGE + ThemeSpace::LINE)
            .children(self.heading.map(|heading| heading.element(theme, strings, cx)))
            .children(self.pane);
        let sidebar = direction.pad(
            div().flex_none().h_full().flex().py(ThemeSpace::RELATED).child(self.sidebar),
            ThemeSpace::RELATED,
            px(0.),
        );
        div().flex().flex_1().min_h_0().child(sidebar).child(main)
    }
}

/// Goes to Library from a page that the library stops having, as Transfers does once this computer
/// keeps it: Library says why.
fn keep_to_listed_pages(
    navigation: &Entity<SettingsNavigation>,
    config: &ConfigStore,
    cx: &mut App,
) {
    let listed =
        SettingsPage::pages(config.home().read(cx)).contains(&navigation.read(cx).selected_page());
    if !listed {
        navigation.update(cx, |navigation, cx| {
            navigation.select(SettingsPage::Library);
            cx.notify();
        });
    }
}

pub struct GpuiSettingsWindow {
    focus: FocusHandle,
    frame: GpuiWindow,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    presentations: Entity<Presentations>,
    navigation: Entity<SettingsNavigation>,
    sidebar: Entity<SettingsSidebarView>,
    make_pane: MakePane,
    /// The page whose pane the window shows.
    page: SettingsPage,
    /// The view of `page`'s pane, made as the page is selected and dropped as
    /// another one is.
    pane: Option<Pane>,
    _error_alert: Entity<ErrorAlert>,
    _subscriptions: [Subscription; 4],
}

impl GpuiSettingsWindow {
    /// The size of the panes and their sidebar, under the caption buttons.
    pub fn content_size() -> Size<Pixels> {
        size(px(690.), px(600.))
    }

    /// The window over the open `library` and its `stores`, with what the
    /// desktop app adds to them. `theme` is this window's, `ui` shows its errors and
    /// `report` logs a failed call and shows it.
    #[expect(clippy::too_many_arguments, reason = "each is one dependency of the window")]
    pub fn new<H: DesktopServices + LibraryCalls + ImageCore>(
        stores: &AppService<H>,
        library_stores: LibrarySettingsStores<H>,
        device_storage: Entity<DeviceStorageStore>,
        import: ImportPaneCalls<H>,
        outputs: Entity<Outputs<H::Outputs>>,
        editors: SavePresetEditors<H::Outputs>,
        images: ImageStore<H>,
        choose_picture: ChoosePicture,
        open_folder: OpenFolder,
        library: Rc<Library<H>>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        bundled_fonts: bool,
        alert: Entity<AppErrorAlert>,
        ui: Entity<UiStore>,
        report: ReportFailure,
        unanswered: UnansweredCount,
        navigation: Entity<SettingsNavigation>,
        restore: Entity<GpuiRestorePreference>,
        sync_page: SyncPageApp,
        build: BuildStamp,
        servers: ServerPaneStores<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let presentations = cx.new(|cx| {
            Presentations::new(
                focus.clone(),
                theme.clone(),
                strings.clone(),
                bundled_fonts,
                window,
                cx,
            )
        });
        let error_alert =
            cx.new(|cx| ErrorAlert::new(alert, presentations.clone(), strings.clone(), window, cx));
        let sidebar = cx.new(|cx| {
            SettingsSidebarView::new(
                stores,
                strings.clone(),
                theme.clone(),
                navigation.clone(),
                servers.subsonic_store.clone(),
                cx,
            )
        });
        let parts = SettingsPaneParts::new(
            strings.clone(),
            theme.clone(),
            presentations.clone(),
            stores.config_store().config().clone(),
            unanswered,
            ui,
            report,
        );
        let kept = library_stores.kept.clone();
        let library_stores = LibraryPaneStores::new(
            library_stores,
            stores.membership_store().clone(),
            stores.sync_status_store().clone(),
            stores.config_store().clone(),
        );
        let people_stores = PeoplePageStores::new(
            stores.membership_store().clone(),
            stores.sync_status_store().clone(),
            stores.device_time_zone().clone(),
            stores.config_store().clone(),
            images,
            choose_picture,
        );
        let playback_stores = PlaybackPaneStores::new(
            restore,
            stores.cast_store().clone(),
            stores.cast_start().clone(),
        );
        let folders = cx.new(|_| FolderOpener::new(open_folder));
        let print = restore_code_printer(
            parts.strings.clone(),
            servers.reporter.clone(),
            stores.device_time_zone().clone(),
        );
        let set_up_cloud_home = cloud_home_setup(
            parts.clone(),
            library.clone(),
            stores.handle().cloud_sync_setup(),
            servers.reporter.clone(),
            print.clone(),
        );
        let keeping = KeptHereCalls {
            keeping: stores.handle().library_keeping(),
            network_names: servers.network_names.clone(),
            open_windows_security: sync_page.open_windows_security.clone(),
        };
        let check_for_updates = sync_page.actions.check_for_updates.clone();
        let sync_page = sync_page_maker(SyncPageSources {
            parts: parts.clone(),
            library: library.clone(),
            cloud: stores.handle().cloud_sync_setup(),
            status: stores.sync_status_store().clone(),
            config: stores.config_store().clone(),
            kept,
            keeping,
            print,
            reporter: servers.reporter.clone(),
            zone: stores.device_time_zone().clone(),
            sync_page,
        });
        let make_pane = pane_maker(
            parts,
            library,
            library_stores,
            people_stores,
            playback_stores,
            folders,
            sync_page,
            set_up_cloud_home,
            stores.outbox_store().clone(),
            stores.download_store().clone(),
            device_storage,
            build,
            check_for_updates,
            servers,
            stores.config_store().clone(),
            import,
            outputs,
            editors,
        );
        let home = stores.config_store().clone();
        keep_to_listed_pages(&navigation, &home, cx);
        let recorded = home.recorded().clone();
        let page = navigation.read(cx).selected_page();
        // The window takes the keys before the pane is made, so that a pane can take them.
        window.focus(&focus, cx);
        let pane = make_pane(page, window, cx);
        let subscriptions = [
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.observe_in(&navigation, window, |settings, _, window, cx| {
                settings.show_selected_page(window, cx)
            }),
            cx.observe(&recorded, move |settings, _, cx| {
                keep_to_listed_pages(&settings.navigation, &home, cx)
            }),
        ];
        Self {
            focus,
            frame: GpuiWindow::after_content(cx),
            strings,
            theme,
            presentations,
            navigation,
            sidebar,
            make_pane,
            page,
            pane,
            _error_alert: error_alert,
            _subscriptions: subscriptions,
        }
    }

    /// The stack that shows the window's sheets, menus and alerts.
    pub fn presentations(&self) -> &Entity<Presentations> {
        &self.presentations
    }

    /// Makes the pane of a newly selected page and drops the one before it,
    /// which ends its reads.
    fn show_selected_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.navigation.read(cx).selected_page();
        if page != self.page {
            self.page = page;
            self.pane = (self.make_pane)(page, window, cx);
        }
        cx.notify();
    }
}

impl Render for GpuiSettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let title = || GpuiPageHeading { title: page_title(self.page, strings), back: None };
        let (heading, pane, logo) = match &self.pane {
            None => (Some(title()), None, None),
            Some(Pane::Titled(pane)) => (Some(title()), Some(pane), None),
            Some(Pane::UnderLogo(pane, logo)) => (Some(title()), Some(pane), Some(logo.clone())),
            Some(Pane::Headed(pane)) => (None, Some(pane), None),
        };
        let pane = pane.map(|pane| {
            let style = StyleRefinement::default().w_full().flex_1().min_h_0();
            pane.clone().cached(style).into_any_element()
        });
        let sidebar = AnyView::from(self.sidebar.clone())
            .cached(StyleRefinement::default().flex_none().w(GpuiSettingsSidebar::width()).h_full())
            .into_any_element();
        let body = GpuiSettingsLayout { sidebar, heading, pane }.element(theme, strings, cx);
        let frame = self.frame.frame(WindowFrame::for_window(window), body, theme, strings, cx);
        // Drawn last, so that a menu or an alert covers the window.
        let frame = frame.children(logo).child(self.presentations.clone());
        let root = focus::window_root(frame, &self.focus);
        let root = ViewWorkCounter::root(root, cx);
        shot_elements::shot_root(root, cx)
    }
}
