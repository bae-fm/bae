//! A window that draws the import list's sidebar over a fake list and a fake importer, with the
//! pane for several folders beside it or the section tabs above it where a test asks for them.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use bae_gpui::GpuiSectionTabs;
use bae_gpui_app_host::{
    import_fixtures::request,
    list_parts::{self, ListParts},
    stage, FakeApp,
};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeConfig, BridgeError, BridgeImportListCount, BridgeImportListItem,
    BridgeImportListOpening, BridgeImportListRequest, BridgeImportListViewChange,
    BridgeInvalidCandidate, BridgeInvalidReason, BridgePendingFilter, BridgePendingFilterEntry,
    BridgeRecordedStorage, BridgeSelectionOffer, BridgeSelectionSummary, BridgeTriageTab,
    BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_views::{
    focus, shot_elements::Role, view_work_counter::WindowWork, Presentations,
};
use bae_gpui_fake_core::{
    fake_config, fake_seed, FakeBridgeHost, FakeImages, FakeImportList, FakeImportListFixtures,
    FakeImportListPage, FakeImporter,
};
use bae_gpui_import_window::{
    GpuiImportBulk, GpuiImportSidebar, ImportCandidateCommands, ImportFilePanels,
    ImportSidebarActions, ImportSidebarStores, PerformOffer,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    commit_fields::CommitFields,
    file_panels::{FilePanel, FilePanelSession, FilePanels},
    import_folder_entry::ImportFolderEntry,
    import_list_slot::{candidate_key, ImportListSlot, ImportRows},
    import_selection::ImportSelection,
    import_store::ImportStore,
    importer::ImporterWrites,
    settings_navigation::SettingsNavigation,
    ui_store::{MainSection, UiStore},
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, size, AnyView, AppContext, Bounds, Entity, InputEvent, IntoElement, Modifiers,
    MouseButton, MouseDownEvent, ParentElement, Pixels, StyleRefinement, Styled, VisualContext,
    WindowId,
};

use super::{
    import_rows::names,
    stage::entry,
    table_stage::{self, release_row},
};

/// A press whose `answers` each show on their own.
pub(super) fn answered(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "each answer that shows on its own draws once")
}

/// The candidate key of the release's row `Release {index}`.
pub(super) fn release_key(index: usize) -> Vec<u8> {
    release_row(index).candidate_key
}

/// Found's filter, each entry with how many rows it holds.
pub(super) fn entries(counts: [u32; 6]) -> Vec<BridgePendingFilterEntry> {
    let filters = [
        BridgePendingFilter::All,
        BridgePendingFilter::NeedsYou,
        BridgePendingFilter::InProgress,
        BridgePendingFilter::Identified,
        BridgePendingFilter::Unmatched,
        BridgePendingFilter::NotLookedUp,
    ];
    filters.into_iter().zip(counts).map(|(filter, count)| entry(filter, count)).collect()
}

/// The releases at `indices`, in the Found tab.
pub(super) fn releases(indices: &[usize]) -> Vec<BridgeImportListItem> {
    indices.iter().copied().map(table_stage::release).collect()
}

/// A Found tab of three releases, each selection of one or two of them answered, with empty
/// Imported and Skipped tabs.
pub(super) fn found_releases() -> FakeImportListFixtures {
    let mut fixtures = table_stage::fixtures(Vec::new());
    fixtures.pages = Default::default();
    fixtures.filters = Some(entries([3, 1, 0, 0, 0, 2]));
    fixtures.pages.set(request(), vec![Ok(page(releases(&[1, 2, 3]), (3, 0, 0)))]);
    for tab in [BridgeTriageTab::Done, BridgeTriageTab::Skipped] {
        fixtures.pages.set(on_tab(tab), vec![Ok(page(Vec::new(), (3, 0, 0)))]);
        changes(&mut fixtures, request(), on_tab(tab), Vec::new());
        changes(&mut fixtures, on_tab(tab), request(), Vec::new());
    }
    for index in 1..=3 {
        selects(&mut fixtures, vec![release_key(index)], Vec::new());
    }
    selects(&mut fixtures, vec![release_key(1), release_key(2)], Vec::new());
    fixtures
}

/// Have the change of view from `before` to `after` with `selected` open at the top, hiding
/// none of them.
pub(super) fn changes(
    fixtures: &mut FakeImportListFixtures,
    before: BridgeImportListRequest,
    after: BridgeImportListRequest,
    selected: Vec<Vec<u8>>,
) {
    let change =
        BridgeImportListViewChange { opening: BridgeImportListOpening::Top, left: Vec::new() };
    fixtures.change.set((before, after, selected), vec![Ok(change)]);
}

/// The candidate key of the broken folder `Folder {index}`.
pub(super) fn folder_key(index: usize) -> Vec<u8> {
    format!("/library/folder {index}").into_bytes()
}

/// The broken folder `Folder {index}`, which the Skipped tab lists.
pub(super) fn broken_folder(index: usize) -> BridgeImportListItem {
    BridgeImportListItem::Invalid {
        stable_key: format!("folder-{index}"),
        invalid_candidate: BridgeInvalidCandidate {
            candidate_key: folder_key(index),
            folder_path: folder_key(index),
            source_folder_name: format!("Folder {index}"),
            watched_folder_path: b"/library".to_vec(),
            separable: false,
            reason: BridgeInvalidReason::DamagedAudio { count: 1 },
            tags: None,
            cover: None,
        },
    }
}

/// A page of `rows` in a list whose tabs hold `tabs`.
pub(super) fn page(rows: Vec<BridgeImportListItem>, tabs: (u32, u32, u32)) -> FakeImportListPage {
    let (pending, done, skipped) = tabs;
    FakeImportListPage {
        count: BridgeImportListCount {
            rows: rows.len() as u64,
            narrowed: None,
            tabs: BridgeTriageTabCounts { pending, done, skipped },
        },
        rows,
    }
}

/// The request of the tab `tab`, otherwise as the list opens.
pub(super) fn on_tab(tab: BridgeTriageTab) -> BridgeImportListRequest {
    let mut request = request();
    request.view.tab = tab;
    request
}

pub(super) fn summary(count: u64, offers: Vec<BridgeSelectionOffer>) -> BridgeSelectionSummary {
    BridgeSelectionSummary { count, single: None, offers }
}

/// Have the selection of `keys` answer a summary of `keys` that offers `offers`.
pub(super) fn selects(
    fixtures: &mut FakeImportListFixtures,
    keys: Vec<Vec<u8>>,
    offers: Vec<BridgeSelectionOffer>,
) {
    let count = keys.len() as u64;
    fixtures.selection.set(keys, vec![Ok(summary(count, offers))]);
}

/// A list that opens on an empty Found tab, with three broken folders under Skipped, each
/// selection of the first folders answered, and the ranges that start at the first one.
pub(super) fn skipped_folders() -> FakeImportListFixtures {
    let mut fixtures = table_stage::fixtures(Vec::new());
    fixtures.pages = Default::default();
    fixtures.pages.set(request(), vec![Ok(page(Vec::new(), (0, 0, 3)))]);
    let skipped = on_tab(BridgeTriageTab::Skipped);
    let rows = (1..=3).map(broken_folder).collect();
    fixtures.pages.set(skipped.clone(), vec![Ok(page(rows, (0, 0, 3)))]);
    changes(&mut fixtures, request(), skipped.clone(), Vec::new());
    for first in 1..=3 {
        selects(&mut fixtures, vec![folder_key(first)], Vec::new());
        let range = (skipped.clone(), folder_key(1), folder_key(first));
        fixtures.range.set(range, vec![Ok((1..=first).map(folder_key).collect())]);
    }
    selects(&mut fixtures, vec![folder_key(1), folder_key(2)], Vec::new());
    selects(&mut fixtures, (1..=3).map(folder_key).collect(), Vec::new());
    fixtures
}

type Sidebar = Entity<GpuiImportSidebar<FakeImages>>;
type Pane = Entity<GpuiImportBulk>;
/// The section tabs, and the store that says which section they chose.
type Tabs = (Entity<GpuiSectionTabs>, Entity<UiStore>);

/// What the window draws with the sidebar.
#[derive(Clone, Copy, PartialEq)]
enum With {
    Nothing,
    /// The pane for several folders, beside the list.
    Pane,
    /// The window's section tabs, above the list, which shows while their section is Import.
    Tabs,
}

pub(super) struct SidebarStage {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    pub(super) list: Rc<FakeImportList>,
    pub(super) importer: std::sync::Arc<FakeImporter>,
    pub(super) store: Entity<ImportStore>,
    pub(super) ui: Entity<UiStore>,
    pub(super) selection: Entity<ImportSelection>,
    pub(super) settings: Entity<SettingsNavigation>,
    slot: Entity<ImportListSlot>,
    rows: Entity<ImportRows>,
    sidebar: Rc<RefCell<Option<Sidebar>>>,
    pane: Rc<RefCell<Option<Pane>>>,
    /// Whether the window draws the sidebar's empty state in the list's place.
    empty: Rc<Cell<bool>>,
    /// What the sidebar asked of the window around it, in order.
    pub(super) asked: Rc<RefCell<Vec<String>>>,
    /// Whether another file picker is open when the sidebar asks for one.
    pub(super) picker_busy: Rc<Cell<bool>>,
    alert: Entity<AppErrorAlert>,
    reported: Rc<RefCell<Vec<BridgeError>>>,
    _directory: tempfile::TempDir,
}

impl SidebarStage {
    /// A settled window over the sidebar of a list of `fixtures`.
    pub(super) async fn open(fixtures: FakeImportListFixtures) -> Self {
        Self::open_with(fixtures, With::Nothing).await
    }

    /// [`Self::open`], with the pane for several folders beside the list.
    pub(super) async fn beside_the_pane(fixtures: FakeImportListFixtures) -> Self {
        Self::open_with(fixtures, With::Pane).await
    }

    /// [`Self::open`], in a window that opens on the Library section, under the section tabs.
    pub(super) async fn under_the_section_tabs(fixtures: FakeImportListFixtures) -> Self {
        Self::open_with(fixtures, With::Tabs).await
    }

    async fn open_with(fixtures: FakeImportListFixtures, with: With) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let sidebar: Rc<RefCell<Option<Sidebar>>> = Rc::default();
        let pane: Rc<RefCell<Option<Pane>>> = Rc::default();
        let tabs: Rc<RefCell<Option<Tabs>>> = Rc::default();
        let (drawn, drawn_pane, drawn_tabs) = (sidebar.clone(), pane.clone(), tabs.clone());
        let empty: Rc<Cell<bool>> = Rc::default();
        let drawn_empty = empty.clone();
        let (mut window, menus) = stage::stacked(&app, move |_, _, cx| {
            let tabs = drawn_tabs.borrow().clone();
            let section_shows = tabs
                .as_ref()
                .is_none_or(|(_, ui)| ui.read(cx).active_section() == MainSection::Importing);
            let list = div().w(px(420.)).h_full();
            let list = match drawn.borrow().clone().filter(|_| section_shows) {
                Some(sidebar) if drawn_empty.get() => list.child(sidebar.read(cx).empty_state(cx)),
                sidebar => list.children(sidebar),
            };
            let pane = drawn_pane.borrow().clone();
            let pane = pane.map(|pane| {
                let pane = AnyView::from(pane).cached(StyleRefinement::default().size_full());
                div().flex_1().h_full().child(pane)
            });
            let row = div().flex().size_full().child(list).children(pane);
            match tabs {
                Some((tabs, _)) => {
                    let row = div().flex_1().min_h_0().child(row);
                    div().flex().flex_col().size_full().child(tabs).child(row).into_any_element()
                }
                None => row.into_any_element(),
            }
        })
        .await;
        if with == With::Pane {
            window.resize(size(px(1000.), px(600.)));
        }

        let parts = ListParts::new(&mut app, menus.clone(), fixtures);
        let ListParts {
            list,
            slot,
            rows,
            store,
            ui,
            alert,
            selection,
            environment,
            theme,
            strings,
            count,
            reported,
            directory,
            ..
        } = parts;
        let importer = FakeImporter::new(app.host.line.clone());
        let kept = importer.clone();
        let asked: Rc<RefCell<Vec<String>>> = Rc::default();
        let log = asked.clone();
        let panels: Rc<RefCell<Option<FilePanels>>> = Rc::default();
        let given = panels.clone();
        window.visual.update(|window, cx| {
            *given.borrow_mut() = Some(FilePanels::new(window, cx));
        });

        let picker_busy: Rc<Cell<bool>> = Rc::default();
        app.cx.update(focus::bind_keys);
        let settings = app.cx.update(|cx| cx.new(|_| SettingsNavigation::default()));
        let (stores, actions, pane_parts) = app.cx.update(|cx| {
            let revealed = log.clone();
            let commit: CommitFields = Rc::new(|_| gpui::Task::ready(Ok(())));
            let commands = cx.new(|_| {
                ImportCandidateCommands::new(
                    importer.clone(),
                    selection.clone(),
                    ui.clone(),
                    strings.clone(),
                    commit,
                    ImporterWrites::default(),
                    Rc::new(move |folder, _| {
                        revealed.borrow_mut().push(format!("reveal {}", folder.display()));
                    }),
                    count.clone(),
                )
            });
            let confirmed = log.clone();
            let confirm: PerformOffer = Rc::new(move |offer, _, _| {
                confirmed.borrow_mut().push(format!("confirm {:?}", offer.action));
            });
            let (opened, bugs, picked) = (log.clone(), log.clone(), log.clone());
            let (busy, words) = (picker_busy.clone(), strings.clone());
            let folder_entry =
                Rc::new(ImportFolderEntry::new(importer.clone(), ui.clone(), strings.clone()));
            let file_panels: ImportFilePanels = Rc::new(move |open, cx| {
                picked.borrow_mut().push("file panel".into());
                let mut panels = panels.borrow_mut();
                let panels = panels.as_mut().expect("the window has panels");
                // The session ends with this call, so a picker it opens answers as a
                // cancelled one and reaches no desktop portal.
                let session = FilePanelSession::default();
                if busy.get() {
                    let other = FilePanel::directory(None);
                    let opened = panels.open(&session, other, words.read(cx), |_, _, _| {});
                    opened.expect("no picker is open yet");
                }
                open(panels, &session, cx)
            });
            let actions = ImportSidebarActions::new(
                commands.clone(),
                confirm.clone(),
                folder_entry,
                file_panels,
                Rc::new(move |_, _| opened.borrow_mut().push("settings".into())),
                Rc::new(move |words| bugs.borrow_mut().push(format!("bug {words}"))),
            );
            let config = cx.new(|_| fake_config("library-1"));
            let stores = ImportSidebarStores::new(
                store.clone(),
                slot.clone(),
                rows.clone(),
                selection.clone(),
                ui.clone(),
                config,
                settings.clone(),
            );
            if with == With::Tabs {
                let (section, theme, words) = (ui.clone(), theme.clone(), strings.clone());
                let drawn = cx.new(|cx| GpuiSectionTabs::new(section, theme, words, cx));
                *tabs.borrow_mut() = Some((drawn, ui.clone()));
            }
            let pane_parts = (with == With::Pane).then_some((
                selection.clone(),
                commands,
                confirm,
                menus,
                strings,
                theme,
            ));
            (stores, actions, pane_parts)
        });
        slot.update(&mut app.cx, ImportListSlot::show);
        // The window has an alert, so an error it reports waits for it.
        let id = window.visual.update(|window, _| window.window_handle().window_id());
        alert.update(&mut app.cx, |alert, cx| alert.place_pending(id, cx));
        app.settle().unwrap();

        let mounted = window.visual.update(|window, cx| {
            cx.new(|cx| GpuiImportSidebar::new(environment, stores, actions, window, cx))
        });
        *sidebar.borrow_mut() = Some(mounted);
        if let Some(parts) = pane_parts {
            let (selection, commands, confirm, menus, strings, theme) = parts;
            *pane.borrow_mut() = Some(window.visual.update(|_, cx| {
                bulk_pane(selection, commands, confirm, menus, strings, theme, cx)
            }));
        }
        let mut stage = Self {
            app,
            window,
            list,
            importer: kept,
            store,
            ui,
            selection,
            settings,
            slot,
            rows,
            sidebar,
            pane,
            empty,
            asked,
            picker_busy,
            alert,
            reported,
            _directory: directory,
        };
        stage.redraw();
        stage
    }

    /// Takes the sidebar out of the window, as leaving Import does.
    pub(super) fn leave(&mut self) {
        *self.sidebar.borrow_mut() = None;
        self.redraw();
    }

    pub(super) fn redraw(&mut self) {
        self.window.visual.update(|window, _| window.refresh());
        self.app.settle().unwrap();
    }

    /// Run `action` within `budget`, and answer what the window drew.
    pub(super) fn counted(
        &mut self,
        budget: WorkBudget,
        action: impl FnOnce(&mut Self),
    ) -> HashMap<WindowId, WindowWork> {
        list_parts::counted(self, |stage| &mut stage.app, budget, action)
    }

    /// Press the control of id `id`.
    pub(super) fn click_control(&mut self, id: &'static str) {
        self.window.click(id);
        self.app.settle().unwrap();
    }

    /// Open the menu of sorting, filtering and watched folders.
    pub(super) fn open_menu(&mut self) {
        self.click_control("import-list-menu");
    }

    /// The names of the accessibility nodes of `role`, with accessibility active.
    pub(super) fn names(&mut self, role: &str) -> Vec<String> {
        self.window.activate_accessibility();
        self.redraw();
        names(&mut self.window, role)
    }

    /// The line of the error the window's alert shows, if it shows one.
    pub(super) fn error(&mut self) -> Option<String> {
        let window = self.window.visual.update(|window, _| window.window_handle().window_id());
        let shown = self.alert.read_with(&self.app.cx, |alert, _| {
            alert.shown_error(window).map(|error| error.line.clone())
        });
        shown
    }

    /// Draw the sidebar's empty state in the list's place, as the window does while bae watches
    /// no folder.
    pub(super) fn show_empty_state(&mut self) {
        self.empty.set(true);
        self.redraw();
    }

    /// The names of the rows the screen shows as selected, each up to its first comma, with
    /// accessibility active.
    pub(super) fn highlighted(&mut self) -> Vec<String> {
        self.window.activate_accessibility();
        self.redraw();
        let nodes = self.window.read_in_order();
        let selected = nodes
            .iter()
            .filter(|node| node["aria"]["role"] == "ListItem" && node["aria"]["selected"] == true);
        selected
            .map(|node| {
                let label = node["aria"]["label"].as_str().expect("a row has a name");
                label.split(',').next().expect("a name has a part").to_owned()
            })
            .collect()
    }

    /// Right-click the words `text`, which the window paints in one place: a header pinned over
    /// its own row paints its name there twice.
    pub(super) fn right_click(&mut self, text: &str) {
        let painted = self.window.painted_texts();
        let mut places: Vec<_> =
            painted.iter().filter(|(words, _)| words == text).map(|(_, at)| *at).collect();
        places.dedup();
        let [place] = places[..] else { panic!("{text} is painted at {places:?}") };
        let at = place.center();
        self.window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        self.window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        self.app.settle().unwrap();
    }

    /// Press the words `text`, which the window paints once, holding `modifiers`.
    pub(super) fn press(&mut self, text: &str, modifiers: Modifiers) {
        let at = self.painted(text).center();
        self.window.visual.simulate_click(at, modifiers);
        self.app.settle().unwrap();
    }

    /// Deliver `page`, which puts another release on top, and send `event` once the list's rows
    /// have that release there, before the window draws it.
    pub(super) fn press_before_drawing(&mut self, page: FakeImportListPage, event: MouseDownEvent) {
        let top = page.rows.first().and_then(candidate_key).map(<[u8]>::to_vec);
        let window = self.window.visual.window_handle();
        let sent: Rc<Cell<bool>> = Rc::default();
        let seen = sent.clone();
        let observing = self.app.cx.update(|cx| {
            cx.observe(&self.rows, move |rows, cx| {
                if seen.get() || rows.read(cx).row(0).and_then(candidate_key) != top.as_deref() {
                    return;
                }
                seen.set(true);
                let event = event.clone().to_platform_input();
                window
                    .update(cx, |_, window, cx| window.dispatch_event(event, cx))
                    .expect("the window is open");
            })
        });
        self.list.deliver(&request(), page);
        self.app.settle().unwrap();
        assert!(sent.get(), "the rows never had the delivered release on top");
        drop(observing);
    }

    /// Where the window paints the words `text`, which it paints once.
    pub(super) fn painted(&mut self, text: &str) -> Bounds<Pixels> {
        let painted = self.window.painted_texts();
        let shown: Vec<_> = painted.iter().filter(|(words, _)| words == text).collect();
        let [(_, bounds)] = shown[..] else { panic!("{text} is painted {} times", shown.len()) };
        *bounds
    }

    pub(super) fn click(&mut self, text: &str) {
        self.press(text, Modifiers::none());
    }

    /// Press the control or field named `name`, which the window paints in one place.
    pub(super) fn click_named(&mut self, name: &str) {
        let painted = self.window.painted_elements();
        let mut boxes: Vec<_> = painted
            .iter()
            .filter(|(role, label, _)| *role != Role::Text && label == name)
            .map(|(.., at)| *at)
            .collect();
        boxes.dedup();
        let [bounds] = boxes[..] else { panic!("{name} is painted at {boxes:?}") };
        self.window.visual.simulate_click(bounds.center(), Modifiers::none());
        self.app.settle().unwrap();
    }

    /// Scroll the list `by` further down, a turn of the wheel at a time, the pointer over its
    /// rows.
    pub(super) fn scroll(&mut self, by: Pixels) {
        list_parts::scroll(&mut self.window, &mut self.app, point(px(210.), px(300.)), by);
    }

    pub(super) fn keys(&mut self, keystrokes: &str) {
        self.window.visual.simulate_keystrokes(keystrokes);
        self.app.settle().unwrap();
    }

    /// Assert that the list's last read of rows is of `request`.
    pub(super) fn assert_reads_rows(&self, request: &BridgeImportListRequest) {
        let reads = self.calls("subscribe_list_view");
        let last = reads.last().expect("the list reads rows");
        assert!(last.starts_with(&format!("{request:?}, ")), "{last}");
    }

    /// Whether the window paints `text`.
    pub(super) fn lists(&mut self, text: &str) -> bool {
        self.window.painted_texts().iter().any(|(words, _)| words == text)
    }

    /// The selected keys, as text.
    pub(super) fn selected(&self) -> Vec<String> {
        let keys = self.selection.read_with(&self.app.cx, |selection, _| selection.keys().clone());
        keys.into_iter().map(|key| String::from_utf8(key).unwrap()).collect()
    }

    /// The arguments of each call of the fake's `name` so far.
    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        list_parts::calls(&self.app, name)
    }

    pub(super) fn finish(mut self) {
        assert_eq!(*self.reported.borrow(), []);
        self.empty.set(false);
        *self.sidebar.borrow_mut() = None;
        *self.pane.borrow_mut() = None;
        self.redraw();
        self.window.visual.update(|window, _| window.remove_window());
        let ends = self.slot.update(&mut self.app.cx, |slot, cx| slot.suspend(cx));
        drop(ends);
        self.app.settle().unwrap();
        self.app.finish();
    }
}

fn bulk_pane(
    selection: Entity<ImportSelection>,
    commands: Entity<ImportCandidateCommands<FakeImporter>>,
    confirm: PerformOffer,
    menus: Entity<Presentations>,
    strings: Entity<bae_gpui_bae_kit::strings::Strings>,
    theme: Entity<GpuiWindowTheme>,
    cx: &mut gpui::App,
) -> Pane {
    let seed = fake_seed();
    let recorded = BridgeRecordedStorage { location: None, access: None };
    let config: BridgeConfig = fake_config("library-1");
    let config = ConfigStore::new(config, seed.saving, recorded, cx);
    let perform: PerformOffer = Rc::new(move |offer, window, cx| {
        let asks = commands.update(cx, |commands, cx| commands.request(offer, window, cx));
        if let Some(offer) = asks {
            confirm(offer, window, cx);
        }
    });
    cx.new(|cx| {
        GpuiImportBulk::new(
            selection,
            config,
            menus,
            strings,
            theme,
            Rc::new(|_, _, _| {}),
            perform,
            cx,
        )
    })
}
