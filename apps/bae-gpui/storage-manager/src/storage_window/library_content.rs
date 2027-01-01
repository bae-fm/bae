//! What the Storage Manager window shows of an open library.

use std::{collections::BTreeSet, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgeSortDirection, BridgeStorageFilter, BridgeStorageSort,
    BridgeStorageSortField, BridgeTransfersListCountExtra, LibraryHome,
};
use bae_gpui_bae_kit::{diagnostics::AppBug, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_services::{
    Downloads, ImageCore, ImageStore, ReleaseEditor, StorageInspector, StorageListRequest,
    StorageManagerStore, Sync,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{FailureNotice, NoticeLook, Presentations, WindowAction};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_services::{
    outputs::OutputCalls,
    ui_store::{show_error, UiStore},
};
use bae_gpui_storage_cells::{StorageCellParts, StorageChipParts, StorageTableLayoutFile};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement,
    ParentElement, SharedString, StyleRefinement, Styled, Subscription, Window,
};

use super::{GpuiStorageWindow, StorageWindowLibrary};
use crate::{
    GpuiStorageFooter, GpuiStorageInspector, GpuiTable, OutputFolderFile, QueuePauses, QueueStores,
    StorageActionRunner, StorageBarLook, StorageInspectorCommands, StorageInspectorServices,
    StorageSummary, StorageToolbarState, TableHandlers, TableParts,
};

/// What the window draws the library's views with.
pub(super) struct WindowParts {
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
    pub report_bug: Rc<dyn Fn(AppBug)>,
    pub presentations: Entity<Presentations>,
}

/// What the list's pane shows.
#[derive(PartialEq)]
enum Listing {
    Rows,
    /// The filter holds no releases.
    Empty,
    NoMatches,
    /// The list's first read failed.
    Failed(DisplayError),
}

type ReportError = Rc<dyn Fn(BridgeError, &mut App)>;
type MarkSort = Box<dyn Fn(BridgeStorageSort, &mut App)>;
type MakeInspector = Box<dyn Fn(&mut Window, &mut App) -> Entity<GpuiStorageInspector>>;

pub(super) struct LibraryContent {
    manager: Entity<StorageManagerStore>,
    table: AnyView,
    mark_sort: MarkSort,
    footer: Entity<GpuiStorageFooter>,
    make_inspector: MakeInspector,
    /// None while the inspector is closed.
    inspector: Option<Entity<GpuiStorageInspector>>,
    request: StorageListRequest,
    listing: Listing,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    presentations: Entity<Presentations>,
    report_bug: Rc<dyn Fn(AppBug)>,
    retry: FocusHandle,
    details: FocusHandle,
    home: Entity<LibraryHome>,
    _home: Subscription,
    _list: Option<Subscription>,
}

impl LibraryContent {
    pub(super) fn new<E, S, D, C, H>(
        manager: Entity<StorageManagerStore>,
        images: ImageStore<H>,
        unanswered: UnansweredCount,
        library: StorageWindowLibrary<E, S, D, C>,
        parts: WindowParts,
        window: &mut Window,
        cx: &mut Context<GpuiStorageWindow>,
    ) -> Self
    where
        E: ReleaseEditor,
        S: Sync,
        D: Downloads,
        C: OutputCalls,
        H: ImageCore,
    {
        let StorageWindowLibrary {
            inspector_reads,
            release_editor,
            sync,
            downloads,
            outputs,
            home,
            config,
            last_save_preset,
            time_zone,
            outbox,
            download_store,
            output_store,
            ui,
            settings,
            open_settings,
            choose_folder,
            show_in_file_manager,
            preferences,
            clock,
        } = library;
        let WindowParts { strings, theme, report_bug, presentations } = parts;
        let request = StorageListRequest {
            filter: BridgeStorageFilter::All,
            sort: BridgeStorageSort {
                field: BridgeStorageSortField::AlbumTitle,
                direction: BridgeSortDirection::Ascending,
            },
            search: String::new(),
        };
        manager.update(cx, |manager, cx| {
            // The store outlives the window, and a window starts with nothing selected.
            manager.select(BTreeSet::new(), cx);
            manager.update(request.clone(), cx);
        });

        let window_id = window.window_handle().window_id();
        let report: ReportError = {
            let (ui, strings) = (ui.clone(), strings.clone());
            Rc::new(move |error, cx| show_error(&ui, &strings, window_id, &error, None, cx))
        };
        let runner = StorageActionRunner::new(
            release_editor,
            sync.clone(),
            downloads.clone(),
            outputs.clone(),
            home.clone(),
            config,
            last_save_preset,
            OutputFolderFile::new(&preferences),
            choose_folder,
            show_in_file_manager,
            settings,
            open_settings,
            presentations.clone(),
            ui.clone(),
            unanswered.clone(),
            theme.clone(),
            strings.clone(),
        );
        let show_original = runner.original_shower();
        let chips = StorageChipParts {
            outbox: outbox.clone(),
            downloads: download_store.clone(),
            home: home.clone(),
            strings: strings.clone(),
            theme: theme.clone(),
        };
        let cells = StorageCellParts::new(images, chips, time_zone.clone());
        let table_parts = TableParts {
            home: home.clone(),
            strings: strings.clone(),
            theme: theme.clone(),
            stack: presentations.clone(),
            actions: Rc::new(runner),
            layout_file: StorageTableLayoutFile::new(&preferences),
        };
        let handlers = table_handlers(report.clone(), cx);
        let sort = request.sort;
        let table = cx.new(|cx| {
            GpuiTable::new(manager.clone(), cells, table_parts, handlers, sort, window, cx)
        });
        let shown = table.clone();
        let mark_sort = Box::new(move |sort, cx: &mut App| {
            shown.update(cx, |table, cx| table.show_sort(sort, cx))
        });

        let refused = report.clone();
        let pauses = QueuePauses::new(
            sync.clone(),
            downloads.clone(),
            outputs.clone(),
            unanswered.clone(),
            move |error, cx| refused(error, cx),
        );
        let look = StorageBarLook {
            strings: strings.clone(),
            theme: theme.clone(),
            report_bug: report_bug.clone(),
        };
        let queue_stores = QueueStores {
            outbox: outbox.clone(),
            downloads: download_store.clone(),
            outputs: output_store.clone(),
        };
        let store = manager.read(cx);
        let queues = store.queues().expect("the list's request opens the queues").clone();
        let summary = summary(store, &report_bug, cx);
        let footer = cx.new(|cx| {
            GpuiStorageFooter::new(summary, queues, queue_stores, pauses, look, time_zone, cx)
        });

        let services = StorageInspectorServices::new(
            home.clone(),
            theme,
            strings.clone(),
            presentations.clone(),
            ui.clone(),
            unanswered.clone(),
            StorageInspectorCommands::new(sync, downloads, outputs),
            show_original,
            outbox,
            download_store,
            output_store,
            clock,
            report_bug.clone(),
        );
        let inspected = manager.clone();
        let make_inspector: MakeInspector = Box::new(move |window, cx| {
            let (reads, count) = (inspector_reads(), unanswered.clone());
            let report = report.clone();
            let inspector = cx.new(|cx| {
                let failed = cx.to_async();
                let on_cancel_error = move |error| {
                    let report = report.clone();
                    // The reader hands on its failure while it is being updated.
                    failed.spawn(async move |cx| cx.update(|cx| report(error, cx))).detach();
                };
                StorageInspector::new(&inspected, reads, count, on_cancel_error, cx)
            });
            let services = services.clone();
            cx.new(|cx| GpuiStorageInspector::new(inspector, services, window, cx))
        });

        let list = StorageManagerStore::observe_list(&manager, GpuiStorageWindow::list_changed, cx);
        let home_changes =
            cx.observe_in(&home, window, |view, _, window, cx| view.home_changed(window, cx));
        let mut content = Self {
            manager,
            table: table.into(),
            mark_sort,
            footer,
            make_inspector,
            inspector: None,
            request,
            listing: Listing::Rows,
            ui,
            strings,
            presentations,
            report_bug,
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
            home,
            _home: home_changes,
            _list: list,
        };
        content.list_changed(cx);
        content
    }

    /// Whether this computer keeps the library.
    pub(super) fn is_kept_here(&self, cx: &App) -> bool {
        *self.home.read(cx) == LibraryHome::ThisComputer
    }

    pub(super) fn toolbar_state(&self, cx: &App) -> StorageToolbarState {
        StorageToolbarState::Active {
            home: self.home.read(cx).clone(),
            filter: self.request.filter,
            search: self.request.search.clone(),
            inspector: self.inspector.is_some(),
        }
    }

    pub(super) fn inspector(&self) -> Option<AnyElement> {
        let inspector = self.inspector.clone()?;
        Some(
            AnyView::from(inspector)
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
        )
    }

    /// End the store's reads, as the window closes.
    pub(super) fn close(&self, cx: &mut App) {
        self.manager.update(cx, |manager, cx| manager.suspend(cx));
    }

    /// Show another storage's releases. The selection is of the releases shown before, so it
    /// clears.
    pub(super) fn choose_filter(&mut self, filter: BridgeStorageFilter, cx: &mut App) {
        if self.request.filter != filter {
            self.request.filter = filter;
            self.manager.update(cx, |manager, cx| manager.select(BTreeSet::new(), cx));
            self.read_list(cx);
        }
    }

    pub(super) fn search(&mut self, search: String, cx: &mut App) {
        if self.request.search != search {
            self.request.search = search;
            self.read_list(cx);
        }
    }

    fn sort(&mut self, sort: BridgeStorageSort, cx: &mut App) {
        if self.request.sort != sort {
            self.request.sort = sort;
            self.read_list(cx);
            (self.mark_sort)(sort, cx);
        }
    }

    fn read_list(&mut self, cx: &mut App) {
        let request = self.request.clone();
        self.manager.update(cx, |manager, cx| manager.update(request, cx));
    }

    pub(super) fn show_inspector(&mut self, shown: bool, window: &mut Window, cx: &mut App) {
        if shown != self.inspector.is_some() {
            self.inspector = shown.then(|| (self.make_inspector)(window, cx));
        }
    }

    /// Select `release` alone, and show or hide the inspector.
    fn inspect(&mut self, release: String, shown: bool, window: &mut Window, cx: &mut App) {
        self.manager.update(cx, |manager, cx| manager.select(BTreeSet::from([release]), cx));
        self.show_inspector(shown, window, cx);
    }

    /// Whether the inspector is open for `release`: core's answer shows it, or the selection is
    /// the release alone, which the answer will show.
    fn inspects(&self, release: &str, cx: &App) -> bool {
        let manager = self.manager.read(cx);
        let selected = manager.selected();
        let sole = manager.held_selection().and_then(|held| held.sole.as_ref());
        self.inspector.is_some()
            && (sole.is_some_and(|sole| sole.release_id == release)
                || (selected.len() == 1 && selected.contains(release)))
    }

    /// Give the footer the list's count, and say whether the pane shows something else now.
    pub(super) fn list_changed(&mut self, cx: &mut Context<GpuiStorageWindow>) -> bool {
        let store = self.manager.read(cx);
        let summary = summary(store, &self.report_bug, cx);
        let listing = match (store.initial_list_error(cx), store.count(cx)) {
            (Some(error), _) => match error.display_error(self.strings.read(cx)) {
                Some(error) => Listing::Failed(error),
                None => Listing::Rows,
            },
            (None, Some(count)) if count.rows == 0 => match is_searching(&count.extra) {
                true => Listing::NoMatches,
                false => Listing::Empty,
            },
            _ => Listing::Rows,
        };
        self.footer.update(cx, |footer, cx| footer.show_summary(summary, cx));
        let changed = self.listing != listing;
        self.listing = listing;
        changed
    }

    pub(super) fn show_error(&self, error: &BridgeError, window: &Window, cx: &mut App) {
        let window = window.window_handle().window_id();
        show_error(&self.ui, &self.strings, window, error, None, cx);
    }

    /// The pane's table and footer, or what shows in their place.
    pub(super) fn list(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Vec<AnyElement> {
        if let Listing::Failed(error) = &self.listing {
            return vec![self.failure(error, theme, cx)];
        }
        let title = match self.listing {
            Listing::NoMatches => Some(text!(strings, Localizable, "No matches")),
            Listing::Empty => Some(text!(strings, Localizable, "No releases")),
            Listing::Rows | Listing::Failed(_) => None,
        };
        let sentence = title.map(|title| {
            let title: SharedString = title.into_owned().into();
            let words = GpuiContentUnavailable { title, description: None, actions: Vec::new() };
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(words.element(theme, cx))
        });
        let table = div()
            .relative()
            .flex_1()
            .min_h_0()
            // The table's rows and headings are this far in from the pane's edges.
            .px(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(self.table.clone().cached(StyleRefinement::default().size_full()))
            .children(sentence);
        vec![table.into_any_element(), self.footer.clone().into_any_element()]
    }

    fn failure(&self, error: &DisplayError, theme: GpuiTheme, cx: &App) -> AnyElement {
        let manager = self.manager.clone();
        let retry: WindowAction =
            Rc::new(move |_, cx| manager.update(cx, |manager, cx| manager.retry_list(cx)));
        FailureNotice {
            id: "storage-list-failure",
            title: None,
            error,
            look: NoticeLook::Centered(Default::default()),
            retry: Some((retry, &self.retry)),
            details_focus: self.details.clone(),
        }
        .element(self.presentations.downgrade(), &self.strings, theme, cx)
    }
}

/// The count and size of the list's releases, none until its count answers.
fn summary(
    store: &StorageManagerStore,
    report_bug: &Rc<dyn Fn(AppBug)>,
    cx: &App,
) -> Option<Result<StorageSummary, BridgeError>> {
    let count = store.count(cx)?;
    let BridgeTransfersListCountExtra::Storage { total_size, .. } = count.extra else {
        report_bug("The storage list's count has no total size".into());
        let detail = "The storage list's count has no total size".to_owned();
        return Some(Err(BridgeError::diagnostic(BridgeErrorCategory::Internal, detail)));
    };
    Some(Ok(StorageSummary { releases: count.rows, total_size }))
}

fn is_searching(extra: &BridgeTransfersListCountExtra) -> bool {
    matches!(extra, BridgeTransfersListCountExtra::Storage { searching: true, .. })
}

/// What the table asks of the window.
fn table_handlers(report: ReportError, cx: &mut Context<GpuiStorageWindow>) -> TableHandlers {
    let view = cx.weak_entity();
    let (sorts, double_clicks, inspects) = (view.clone(), view.clone(), view);
    TableHandlers {
        sort: Box::new(move |sort, _, cx| {
            sorts.update_unless_released(cx, |view, cx| {
                if let Some(library) = &mut view.library {
                    library.sort(sort, cx);
                }
            });
        }),
        double_click: Box::new(move |release, window, cx| {
            double_clicks.update_unless_released(cx, |view, cx| {
                let Some(library) = &mut view.library else { return };
                let shown = !library.inspects(&release, cx);
                library.inspect(release, shown, window, cx);
                view.show_toolbar(window, cx);
                cx.notify();
            });
        }),
        inspect: Box::new(move |release, window, cx| {
            inspects.update_unless_released(cx, |view, cx| {
                let Some(library) = &mut view.library else { return };
                library.inspect(release, true, window, cx);
                view.show_toolbar(window, cx);
                cx.notify();
            });
        }),
        layout_failed: Box::new(move |error, _, cx| report(error, cx)),
    }
}
