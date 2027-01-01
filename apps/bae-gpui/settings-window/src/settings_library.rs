//! The Library pane: the library's name and folder, its sync and its people, and how it rates, with
//! the pages the pane opens over itself.

use std::{path::PathBuf, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{
        BridgeErrorDetails, DisplayError, FactList, LocalizedFailure, StatusTone, StatusWords,
    },
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeAdminChangePlace,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, Library, LibraryCalls, MembershipStore, RestoreCodeReveal, SyncStatusStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, FailedReadNotice, GpuiButton, GpuiRow, GpuiSection, RowPress, RowPressKind,
    RowText, RowValue, WindowAction,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_services::{
    desktop_services::DesktopServices,
    file_manager::OpenFolder,
    kept_library_store::KeptLibraryStore,
    library_name_store::{LibraryNameCalls, LibraryNameFollower, LibraryNameStore},
    rating_systems_store::RatingSystemsStore,
    ui_store::UiStore,
};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StyleRefinement, Styled, Subscription, Task,
    Window,
};

use crate::{
    admin_changes_section::AdminChangesSection,
    library_rename::LibraryRename,
    membership_read_failure::membership_read_failure,
    pane_column::pane_column,
    rating_systems_section::{follow_rating_systems, rating_systems_section},
    settings_pane_parts::SettingsPaneParts,
    GpuiPageHeading, LibraryBack, PageBack,
};

/// Makes the view of the Sync page, which shows the pane's restore code and whose *Set up
/// sync…* runs the action it is given.
pub type MakeSyncPage =
    Rc<dyn Fn(Entity<RestoreCodeReveal>, WindowAction, &mut Window, &mut App) -> AnyView>;

/// Opens the sheet that sets up a cloud home, whose last step shows the restore code it is given,
/// and runs the action once the person is done with the setup.
pub type SetUpCloudHome =
    Rc<dyn Fn(Entity<RestoreCodeReveal>, WindowAction, &mut Window, &mut App)>;

/// Makes the view of People and devices, which draws its own heading over its pages, with the
/// way back to the pane.
pub type MakePeoplePage = Rc<dyn Fn(LibraryBack, &mut Window, &mut App) -> AnyView>;

/// Opens the folders a window asks for, and shows in the window why one did not open. Whoever
/// makes it keeps it, so selecting another pane of the Settings window ends no opening.
pub struct FolderOpener {
    open: OpenFolder,
    /// The last folder asked for, until the system answers.
    opening: Task<()>,
}

impl FolderOpener {
    pub fn new(open: OpenFolder) -> Self {
        Self { open, opening: Task::ready(()) }
    }

    /// Opens `path`, and says in `window` why it did not open.
    pub fn open(
        &mut self,
        path: PathBuf,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let opened = (self.open)(path, window, cx);
        let window = window.window_handle().window_id();
        self.opening = cx.spawn(async move |_, cx| {
            let Err(failure) = opened.await else { return };
            cx.update(|cx| {
                let error = DisplayError::new(failure.message(strings.read(cx)).into_owned());
                ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
            });
        });
    }
}

/// What the pane's caller does for it: the pages and the sheet its rows lead to, and opening a
/// folder.
#[derive(Clone)]
pub struct LibraryPaneCaller {
    /// The page behind *Sync*.
    pub sync_page: MakeSyncPage,
    /// Opens the sheet of *Set up sync…*.
    pub set_up_cloud_home: SetUpCloudHome,
    /// The page behind *People and devices*.
    pub people_page: MakePeoplePage,
    pub folders: Entity<FolderOpener>,
}

/// The stores of the open library that the desktop app adds, which the Library pane reads.
pub struct LibrarySettingsStores<H: DesktopServices> {
    name: Entity<LibraryNameStore<H::LibraryName>>,
    ratings: Entity<RatingSystemsStore>,
    rating_calls: Arc<H::RatingSystems>,
    /// Whether this computer keeps the library, and how it serves it, which the Sync page shows.
    pub(crate) kept: Entity<KeptLibraryStore>,
}

impl<H: DesktopServices> LibrarySettingsStores<H> {
    pub fn new(
        name: Entity<LibraryNameStore<H::LibraryName>>,
        ratings: Entity<RatingSystemsStore>,
        rating_calls: Arc<H::RatingSystems>,
        kept: Entity<KeptLibraryStore>,
    ) -> Self {
        Self { name, ratings, rating_calls, kept }
    }
}

impl<H: DesktopServices> Clone for LibrarySettingsStores<H> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            ratings: self.ratings.clone(),
            rating_calls: self.rating_calls.clone(),
            kept: self.kept.clone(),
        }
    }
}

/// The stores the pane reads.
pub struct LibraryPaneStores<H: DesktopServices> {
    desktop: LibrarySettingsStores<H>,
    membership: Entity<MembershipStore<H::MembershipReads>>,
    sync_status: SyncStatusStore,
    config: ConfigStore,
}

impl<H: DesktopServices> LibraryPaneStores<H> {
    pub fn new(
        desktop: LibrarySettingsStores<H>,
        membership: Entity<MembershipStore<H::MembershipReads>>,
        sync_status: SyncStatusStore,
        config: ConfigStore,
    ) -> Self {
        Self { desktop, membership, sync_status, config }
    }
}

impl<H: DesktopServices> Clone for LibraryPaneStores<H> {
    fn clone(&self) -> Self {
        Self {
            desktop: self.desktop.clone(),
            membership: self.membership.clone(),
            sync_status: self.sync_status.clone(),
            config: self.config.clone(),
        }
    }
}

/// A page the pane opens over itself.
#[derive(Clone, Copy)]
enum LibraryPage {
    Sync,
    People,
}

/// Follows the library's name for the pane.
fn follow_name<C: LibraryNameCalls>(
    name: &mut LibraryNameStore<C>,
    unanswered: &UnansweredCount,
    cx: &mut Context<LibraryNameStore<C>>,
) -> LibraryNameFollower {
    name.follow(unanswered, |error| error.log_failure("Stop reading the library name"), cx)
}

/// The focus of each control of the pane's own rows, and of the Back button of its pages.
struct Focuses {
    rename: FocusHandle,
    folder: FocusHandle,
    sync: FocusHandle,
    set_up: FocusHandle,
    people: FocusHandle,
    back: FocusHandle,
}

pub struct GpuiSettingsLibrary<H: DesktopServices> {
    parts: SettingsPaneParts,
    stores: LibraryPaneStores<H>,
    library: Rc<Library<H>>,
    caller: LibraryPaneCaller,
    admin_changes: Entity<AdminChangesSection<H>>,
    /// The library's restore code, which the Sync page and the setup sheet show, kept until the
    /// person leaves the Sync page or Library, or the library loses its storage.
    restore_code: Entity<RestoreCodeReveal>,
    /// The page open over the pane, and its view.
    open: Option<(LibraryPage, AnyView)>,
    name_follower: Option<LibraryNameFollower>,
    /// The name read of the last press of Rename…, until its sheet opens.
    opening_rename: Task<()>,
    focuses: Focuses,
    _subscriptions: [Subscription; 13],
}

impl<H: DesktopServices + LibraryCalls> GpuiSettingsLibrary<H> {
    /// The pane, which reads what it shows until it is dropped.
    pub fn new(
        parts: SettingsPaneParts,
        stores: LibraryPaneStores<H>,
        library: Rc<Library<H>>,
        caller: LibraryPaneCaller,
        cx: &mut Context<Self>,
    ) -> Self {
        let unanswered = parts.unanswered().clone();
        let name_follower =
            stores.desktop.name.update(cx, |name, cx| follow_name(name, &unanswered, cx));
        follow_rating_systems(&stores.desktop.ratings, &stores.desktop.rating_calls, &parts, cx);
        let admin_changes = cx.new(|cx| {
            AdminChangesSection::new(
                parts.clone(),
                library.clone(),
                stores.membership.clone(),
                BridgeAdminChangePlace::Library,
                cx,
            )
        });
        let membership = stores.membership.read(cx);
        let (people, people_error, self_is_admin, self_is_admin_error) = (
            membership.people().clone(),
            membership.people_error().clone(),
            membership.self_is_admin().clone(),
            membership.self_is_admin_error().clone(),
        );
        // The people and the invites are read while this pane shows, which includes the pages
        // it opens.
        stores.membership.update(cx, |membership, cx| membership.show(cx));
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&parts.config, |_, _, cx| cx.notify()),
            cx.observe(stores.config.recorded(), |pane, _, cx| pane.storage_changed(cx)),
            cx.observe(&stores.desktop.name, |_, _, cx| cx.notify()),
            cx.observe(&stores.desktop.ratings, |_, _, cx| cx.notify()),
            cx.observe(&people, |_, _, cx| cx.notify()),
            cx.observe(&people_error, |_, _, cx| cx.notify()),
            cx.observe(&self_is_admin, |_, _, cx| cx.notify()),
            cx.observe(&self_is_admin_error, |_, _, cx| cx.notify()),
            cx.observe(stores.sync_status.snapshot(), |_, _, cx| cx.notify()),
            cx.observe(stores.sync_status.read_error(), |_, _, cx| cx.notify()),
            cx.observe(&admin_changes, |_, _, cx| cx.notify()),
        ];
        cx.on_release(|pane, cx| {
            if let Some(follower) = pane.name_follower.take() {
                pane.stores.desktop.name.update(cx, |name, cx| drop(name.suspend(follower, cx)));
            }
            pane.stores.desktop.ratings.update(cx, |ratings, cx| drop(ratings.suspend(cx)));
            pane.stores.membership.update(cx, |membership, cx| membership.hide(cx));
        })
        .detach();
        Self {
            parts,
            stores,
            library,
            caller,
            admin_changes,
            restore_code: cx.new(|_| RestoreCodeReveal::default()),
            open: None,
            name_follower: Some(name_follower),
            opening_rename: Task::ready(()),
            focuses: Focuses {
                rename: cx.focus_handle(),
                folder: cx.focus_handle(),
                sync: cx.focus_handle(),
                set_up: cx.focus_handle(),
                people: cx.focus_handle(),
                back: cx.focus_handle(),
            },
            _subscriptions: subscriptions,
        }
    }

    /// Drops the restore code of a library with no storage.
    fn storage_changed(&mut self, cx: &mut Context<Self>) {
        if !self.stores.config.syncs(cx) {
            self.restore_code.update(cx, |code, cx| code.close(cx));
        }
        cx.notify();
    }

    /// Opens the sheet of *Set up sync…*, which `done` hears the end of.
    fn set_up(&mut self, done: WindowAction, window: &mut Window, cx: &mut Context<Self>) {
        (self.caller.set_up_cloud_home)(self.restore_code.clone(), done, window, cx);
    }

    /// Opens the Sync page, unless it is the open one.
    fn show_sync_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.open, Some((LibraryPage::Sync, _))) {
            self.open_page(LibraryPage::Sync, window, cx);
        }
    }

    fn open_page(&mut self, page: LibraryPage, window: &mut Window, cx: &mut Context<Self>) {
        let view = match page {
            LibraryPage::Sync => {
                let pane = cx.weak_entity();
                let set_up: WindowAction = Rc::new(move |window, cx| {
                    // A released pane has closed. The page is open as the setup ends.
                    pane.update_unless_released(cx, |pane, cx| {
                        pane.set_up(Rc::new(|_, _| ()), window, cx)
                    });
                });
                (self.caller.sync_page)(self.restore_code.clone(), set_up, window, cx)
            }
            LibraryPage::People => {
                let back = LibraryBack {
                    focus: self.focuses.back.clone(),
                    back: Rc::new(self.action(Self::close_page, cx)),
                };
                (self.caller.people_page)(back, window, cx)
            }
        };
        self.open = Some((page, view));
        window.focus(&self.focuses.back, cx);
        cx.notify();
    }

    /// Goes back to the pane, with the keys on the row that opened the page.
    fn close_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((page, _)) = self.open.take() else { return };
        let row = match page {
            LibraryPage::Sync => {
                self.restore_code.update(cx, |code, cx| code.close(cx));
                &self.focuses.sync
            }
            LibraryPage::People => &self.focuses.people,
        };
        window.focus(row, cx);
        cx.notify();
    }

    fn rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rename = LibraryRename::new(
            self.stores.desktop.name.clone(),
            self.library.clone(),
            self.parts.clone(),
        );
        self.opening_rename = rename.open(window, cx);
    }

    fn open_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let path = PathBuf::from(&self.parts.config.read(cx).library_path);
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        self.caller.folders.update(cx, |folders, cx| folders.open(path, ui, strings, window, cx));
    }

    /// A button of one of the rows, which runs `press` on the pane.
    fn button(
        &self,
        id: &'static str,
        label: SharedString,
        focus: &FocusHandle,
        press: fn(&mut Self, &mut Window, &mut Context<Self>),
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> AnyElement {
        GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited).element(
            Control::new(id, label, focus),
            theme,
            ButtonAction::Press,
            self.action(press, cx),
            cx,
        )
    }

    /// What a press of one of the pane's controls runs.
    fn action(
        &self,
        press: fn(&mut Self, &mut Window, &mut Context<Self>),
        cx: &Context<Self>,
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let pane = cx.weak_entity();
        move |window, cx| {
            // A released pane has closed.
            pane.update_unless_released(cx, |pane, cx| press(pane, window, cx));
        }
    }

    /// The name, with Rename… for someone who can change it, and the folder.
    fn library_section(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        // A library with no storage has only the person who made it, who is its admin.
        let membership = self.stores.membership.read(cx);
        let can_rename = *membership.self_is_admin().read(cx);
        let role_error = membership.self_is_admin_error().read(cx).clone();
        let strings = self.parts.strings.read(cx);
        let rename_label: SharedString = text!(strings, Localizable, "Rename…").into_owned().into();
        let folder_label: SharedString =
            text!(strings, Localizable, "Open folder").into_owned().into();
        let name_row: SharedString = text!(strings, Localizable, "Name").into_owned().into();
        let folder_row: SharedString =
            text!(strings, Localizable, "Library folder").into_owned().into();
        let names = self.stores.desktop.name.read(cx);
        let value = names.name().map(|name| RowValue::from(name.to_owned()));
        let failure = names.read_error().cloned().and_then(|error| error.display_error(strings));
        let role_failure = role_error.and_then(|error| error.display_error(strings));

        let mut name = GpuiRow::new(name_row);
        name.value = value;
        if can_rename {
            name.controls.push(self.button(
                "library-rename",
                rename_label,
                &self.focuses.rename,
                Self::rename,
                theme,
                cx,
            ));
        }
        let mut folder = GpuiRow::new(folder_row);
        folder.controls.push(self.button(
            "library-open-folder",
            folder_label,
            &self.focuses.folder,
            Self::open_folder,
            theme,
            cx,
        ));

        let mut rows = vec![BoxRow::Row(Box::new(name))];
        if let Some(error) = failure {
            let pane = cx.weak_entity();
            rows.push(BoxRow::Notice(
                FailedReadNotice {
                    id: "library-name-failed",
                    error,
                    retry: Rc::new(move |_, cx| {
                        // A released pane has closed.
                        pane.update_unless_released(cx, |pane, cx| pane.read_name_again(cx));
                    }),
                }
                .element(
                    &self.parts.presentations,
                    &self.parts.strings,
                    theme,
                    window,
                    cx,
                ),
            ));
        }
        if let Some(error) = role_failure {
            rows.push(self.membership_failure("library-role-failed", error, theme, window, cx));
        }
        rows.push(BoxRow::Row(Box::new(folder)));
        self.section(rows, theme, window, cx)
    }

    /// Ends the name read and starts it again, after it failed.
    fn read_name_again(&mut self, cx: &mut Context<Self>) {
        let unanswered = self.parts.unanswered().clone();
        let follower = self.name_follower.take();
        self.name_follower = self.stores.desktop.name.update(cx, |name, cx| {
            if let Some(follower) = follower {
                drop(name.suspend(follower, cx));
            }
            Some(follow_name(name, &unanswered, cx))
        });
    }

    /// The sync, and the people of a library that syncs.
    fn sync_section(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let syncs = self.stores.config.syncs(cx);
        // A setup that bae finishes on its own, such as one it was stopped partway through.
        let setting_up = self
            .stores
            .sync_status
            .snapshot()
            .read(cx)
            .as_ref()
            .is_some_and(|snapshot| snapshot.setup_running);
        let sync = if syncs || setting_up { self.sync_row(cx) } else { self.not_synced_row(cx) };
        let mut rows = vec![BoxRow::Row(Box::new(sync))];
        if syncs {
            let membership = self.stores.membership.read(cx);
            let people = membership.people().read(cx).as_ref();
            let count = |count: u64| i64::try_from(count).expect("core counts fit in i64");
            let counts = people.map(|people| (count(people.members), count(people.devices)));
            let read_error = membership.people_error().read(cx).clone();
            let strings = self.parts.strings.read(cx);
            let label: SharedString =
                text!(strings, Localizable, "People and devices").into_owned().into();
            let failure = read_error.and_then(|error| error.display_error(strings));
            let mut row = GpuiRow::new(label);
            row.value = counts.map(|(members, devices)| {
                let members = text!(strings, Localizable, "%lld people", members);
                let devices = text!(strings, Localizable, "%lld devices", devices);
                RowValue::from(FactList::joined([Some(members), Some(devices)], strings))
            });
            row.press = Some(RowPress {
                kind: RowPressKind::OpensPage,
                id: "library-people".into(),
                focus: self.focuses.people.clone(),
                perform: Rc::new(self.action(
                    |pane, window, cx| pane.open_page(LibraryPage::People, window, cx),
                    cx,
                )),
            });
            rows.push(BoxRow::Row(Box::new(row)));
            if let Some(error) = failure {
                rows.push(self.membership_failure(
                    "library-people-failed",
                    error,
                    theme,
                    window,
                    cx,
                ));
            }
        }
        self.section(rows, theme, window, cx)
    }

    /// The press of the Sync row, which opens its page.
    fn sync_press(&self, kind: RowPressKind, cx: &Context<Self>) -> RowPress {
        RowPress {
            kind,
            id: "library-sync".into(),
            focus: self.focuses.sync.clone(),
            perform: Rc::new(
                self.action(|pane, window, cx| pane.open_page(LibraryPage::Sync, window, cx), cx),
            ),
        }
    }

    /// The state of the sync, or why it could not be read.
    fn sync_row(&self, cx: &Context<Self>) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let label: SharedString = text!(strings, Localizable, "Sync").into_owned().into();
        let status = &self.stores.sync_status;
        let failure = status.read_error().read(cx).as_ref();
        let value = match failure.and_then(|error| error.localized_line(strings)) {
            Some(line) => Some(RowValue::Wrapping(RowText {
                text: line.into(),
                tone: Some(StatusTone::Danger),
            })),
            None => status.shown(cx).map(|shown| {
                RowValue::Line(RowText {
                    text: shown.status_line(strings).into_owned().into(),
                    tone: Some(shown.status_tone()),
                })
            }),
        };
        let mut row = GpuiRow::new(label);
        row.value = value;
        row.press = Some(self.sync_press(RowPressKind::OpensPage, cx));
        row
    }

    /// The Sync row of a library with no storage, with Set up sync….
    fn not_synced_row(&self, cx: &Context<Self>) -> GpuiRow {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let label: SharedString = text!(strings, Localizable, "Sync").into_owned().into();
        let value = text!(strings, Localizable, "Not synced").into_owned();
        let note = text!(strings, Core, "ui.gpui.settings.library.stays_on_computer").into_owned();
        let set_up = text!(strings, Localizable, "Set up sync…").into_owned().into();
        let mut row = GpuiRow::new(label);
        row.value = Some(value.into());
        row.note = Some(note.into());
        row.controls.push(self.button(
            "library-set-up-cloud-home",
            set_up,
            &self.focuses.set_up,
            |pane, window, cx| {
                let done = Rc::new(pane.action(Self::show_sync_page, cx));
                pane.set_up(done, window, cx)
            },
            theme,
            cx,
        ));
        row.press = Some(self.sync_press(RowPressKind::Label { shows_chevron: true }, cx));
        row
    }

    /// The notice of a failed read of the library's members, whose Retry reads them again.
    fn membership_failure(
        &self,
        id: &'static str,
        error: DisplayError,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> BoxRow {
        let notice = membership_read_failure(&self.stores.membership, id, error);
        BoxRow::Notice(notice.element(
            &self.parts.presentations,
            &self.parts.strings,
            theme,
            window,
            cx,
        ))
    }

    /// A section of one box of rows, with no heading.
    fn section(
        &self,
        rows: Vec<BoxRow>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        GpuiSection { eyebrow: None, title: None, content, footer: None }
    }

    /// The pane's heading: its own name, or the open page's name with the way back. None over
    /// People and devices, which draws its own.
    fn heading(&self, strings: &Strings, cx: &Context<Self>) -> Option<GpuiPageHeading> {
        let library: SharedString = text!(strings, Localizable, "Library").into_owned().into();
        let title = match &self.open {
            None => return Some(GpuiPageHeading { title: library, back: None }),
            Some((LibraryPage::Sync, _)) => text!(strings, Localizable, "Sync"),
            Some((LibraryPage::People, _)) => return None,
        };
        let back = PageBack {
            destination: library,
            focus: self.focuses.back.clone(),
            back: Rc::new(self.action(Self::close_page, cx)),
        };
        Some(GpuiPageHeading { title: title.into_owned().into(), back: Some(back) })
    }
}

impl<H: DesktopServices + LibraryCalls> Render for GpuiSettingsLibrary<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let body = match &self.open {
            // The page fills the body and renders only for its own changes, not the pane's.
            Some((_, page)) => {
                page.clone().cached(StyleRefinement::default().size_full()).into_any_element()
            }
            None => {
                let library = self.library_section(window, cx);
                let changes = AdminChangesSection::section(&self.admin_changes, theme, window, cx);
                let sync = self.sync_section(window, cx);
                let ratings = rating_systems_section(
                    &self.stores.desktop.ratings,
                    &self.stores.desktop.rating_calls,
                    &self.parts,
                    theme,
                    window,
                    cx,
                );
                let sections =
                    [Some(library), changes, Some(sync), ratings].into_iter().flatten().collect();
                pane_column("settings-pane-library", sections, theme, cx)
            }
        };
        let strings = self.parts.strings.read(cx);
        let heading = self.heading(strings, cx).map(|heading| heading.element(theme, strings, cx));
        div()
            .id("settings-library")
            .size_full()
            .flex()
            .flex_col()
            .children(heading)
            .child(div().flex_1().min_h_0().child(body))
    }
}
