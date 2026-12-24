//! A window that draws the import list's sidebar over a fake list and a fake importer, with the
//! pane for several folders beside it where a test asks for one.

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

use bae_gpui_app_host::{import_fixtures::request, stage, test_strings::english, FakeApp};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeConfig, BridgeError, BridgeImportListCount, BridgeImportListItem,
    BridgeImportListOpening, BridgeImportListRequest, BridgeImportListViewChange,
    BridgeInvalidCandidate, BridgeInvalidReason, BridgePendingFilter, BridgePendingFilterEntry,
    BridgeRecordedStorage, BridgeSelectionOffer, BridgeSelectionSummary, BridgeTriageTab,
    BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_services::{ConfigStore, ImageStore};
use bae_gpui_bae_kit_store::{OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::{shot_elements::Role, view_work_counter::WindowWork, Presentations};
use bae_gpui_fake_core::{
    fake_config, fake_seed, FakeBridgeHost, FakeImages, FakeImportList, FakeImportListFixtures,
    FakeImportListPage, FakeImporter,
};
use bae_gpui_import_window::{
    GpuiImportBulk, GpuiImportSidebar, ImportCandidateCommands, ImportFilePanels,
    ImportListRowEnvironment, ImportSidebarActions, ImportSidebarStores, PerformOffer,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    file_panels::{FilePanelSession, FilePanels},
    import_folder_entry::ImportFolderEntry,
    import_list_slot::ImportListSlot,
    import_selection::ImportSelection,
    import_store::ImportStore,
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, AnyView, AppContext, Entity, IntoElement, Modifiers, ParentElement,
    StyleRefinement, Styled, WindowId,
};

use super::{
    import_rows::names,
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
    let entry = |(filter, count)| BridgePendingFilterEntry { filter, count, selectable: count > 0 };
    filters.into_iter().zip(counts).map(entry).collect()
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

pub(super) struct SidebarStage {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    pub(super) list: Rc<FakeImportList>,
    pub(super) store: Entity<ImportStore>,
    pub(super) ui: Entity<UiStore>,
    pub(super) selection: Entity<ImportSelection>,
    pub(super) settings: Entity<SettingsNavigation>,
    slot: Entity<ImportListSlot>,
    sidebar: Rc<RefCell<Option<Sidebar>>>,
    pane: Rc<RefCell<Option<Pane>>>,
    /// What the sidebar asked of the window around it, in order.
    pub(super) asked: Rc<RefCell<Vec<String>>>,
    reported: Rc<RefCell<Vec<BridgeError>>>,
    _directory: tempfile::TempDir,
}

impl SidebarStage {
    /// A settled window over the sidebar of a list of `fixtures`.
    pub(super) async fn open(fixtures: FakeImportListFixtures) -> Self {
        Self::open_with(fixtures, false).await
    }

    /// [`Self::open`], with the pane for several folders beside the list.
    pub(super) async fn beside_the_pane(fixtures: FakeImportListFixtures) -> Self {
        Self::open_with(fixtures, true).await
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the test supplies its own temporary device preferences"
    )]
    async fn open_with(fixtures: FakeImportListFixtures, with_pane: bool) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let list = FakeImportList::new(line.clone(), fixtures);
        let handle = Rc::new(list.handle());
        let count = UnansweredCount::default();
        let awaited = count.clone();
        app.also_await(move |_| awaited.value());

        let sidebar: Rc<RefCell<Option<Sidebar>>> = Rc::default();
        let pane: Rc<RefCell<Option<Pane>>> = Rc::default();
        let (drawn, drawn_pane) = (sidebar.clone(), pane.clone());
        let (mut window, menus) = stage::stacked(&app, move |_, _, _| {
            let list = div().w(px(420.)).h_full().children(drawn.borrow().clone());
            let pane = drawn_pane.borrow().clone();
            let pane = pane.map(|pane| {
                let pane = AnyView::from(pane).cached(StyleRefinement::default().size_full());
                div().flex_1().h_full().child(pane)
            });
            div().flex().size_full().child(list).children(pane).into_any_element()
        })
        .await;
        if with_pane {
            window.resize(size(px(1000.), px(600.)));
        }

        let directory = tempfile::tempdir().unwrap();
        let preferences = BrowseSortPreferences::new(directory.path());
        let images = ImageStore::new(Arc::new(FakeImages::new(line.clone())), app.cx.executor());
        let importer = FakeImporter::new(line);
        let reported: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
        let reports = reported.clone();
        let asked: Rc<RefCell<Vec<String>>> = Rc::default();
        let log = asked.clone();
        let panels: Rc<RefCell<Option<FilePanels>>> = Rc::default();
        let given = panels.clone();
        window.visual.update(|window, cx| {
            *given.borrow_mut() = Some(FilePanels::new(window, cx));
        });

        let (environment, stores, actions, held, pane_parts) = app.cx.update(|cx| {
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let selection = cx.new(|_| {
                ImportSelection::new(handle.clone(), count.clone(), Rc::new(|_, _| {}), |error| {
                    panic!("{error}")
                })
            });
            let store = cx.new(|_| ImportStore::default());
            let percents = store.read(cx).import_percents().clone();
            let (slot, rows) = ImportListSlot::new(
                handle,
                store.clone(),
                ui.clone(),
                selection.clone(),
                preferences.clone(),
                preferences.import_order().unwrap(),
                count.clone(),
                Rc::new(move |error, _| reports.borrow_mut().push(error)),
                |error| panic!("{error}"),
                cx,
            );
            let theme = GpuiWindowTheme::fixed(stage::theme(), cx);
            let strings = cx.new(|_| english());
            let environment = ImportListRowEnvironment::new(
                theme.clone(),
                strings.clone(),
                images,
                percents,
                cx.new(|_| OutboxStore::new(false)),
                menus.clone(),
            );
            let revealed = log.clone();
            let commands = cx.new(|_| {
                ImportCandidateCommands::new(
                    importer.clone(),
                    selection.clone(),
                    ui.clone(),
                    strings.clone(),
                    Rc::new(|_| gpui::Task::ready(Ok(()))),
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
            let settings = cx.new(|_| SettingsNavigation::default());
            let session = FilePanelSession::default();
            let (opened, bugs) = (log.clone(), log.clone());
            let folder_entry =
                Rc::new(ImportFolderEntry::new(importer.clone(), ui.clone(), strings.clone()));
            let file_panels: ImportFilePanels = Rc::new(move |open, cx| {
                let mut panels = panels.borrow_mut();
                open(panels.as_mut().expect("the window has panels"), &session, cx)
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
                rows,
                selection.clone(),
                ui.clone(),
                config,
                settings.clone(),
            );
            let held = (slot, store, ui, selection.clone(), settings);
            let pane_parts =
                with_pane.then_some((selection, commands, confirm, menus, strings, theme));
            (environment, stores, actions, held, pane_parts)
        });
        let (slot, store, ui, selection, settings) = held;
        slot.update(&mut app.cx, ImportListSlot::show);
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
            store,
            ui,
            selection,
            settings,
            slot,
            sidebar,
            pane,
            asked,
            reported,
            _directory: directory,
        };
        stage.redraw();
        stage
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
        self.app.settle().unwrap();
        self.app.take_work();
        action(self);
        self.app.settle().unwrap();
        let work = self.app.take_work();
        budget.check(&work).unwrap_or_else(|error| panic!("{error}"));
        work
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

    pub(super) fn sidebar(&self) -> Sidebar {
        self.sidebar.borrow().clone().expect("the sidebar is on screen")
    }

    /// Press the words `text`, which the window paints once, holding `modifiers`.
    pub(super) fn press(&mut self, text: &str, modifiers: Modifiers) {
        let painted = self.window.painted_texts();
        let shown: Vec<_> = painted.iter().filter(|(words, _)| words == text).collect();
        let [(_, bounds)] = shown[..] else { panic!("{text} is painted {} times", shown.len()) };
        self.window.visual.simulate_click(bounds.center(), modifiers);
        self.app.settle().unwrap();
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

    pub(super) fn keys(&mut self, keystrokes: &str) {
        self.window.visual.simulate_keystrokes(keystrokes);
        self.app.settle().unwrap();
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
        let calls = self.app.host.line.calls();
        calls.iter().filter(|call| call.name == name).map(|call| call.arguments.clone()).collect()
    }

    pub(super) fn finish(mut self) {
        assert_eq!(*self.reported.borrow(), []);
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
