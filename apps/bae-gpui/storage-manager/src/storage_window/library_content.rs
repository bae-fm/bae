//! What the Storage Manager window shows of an open library.

use std::{collections::BTreeSet, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgeSortDirection, BridgeStorageFilter, BridgeStorageSort,
    BridgeStorageSortField, BridgeTransfersListCountExtra,
};
use bae_gpui_bae_kit_services::{
    Downloads, ImageCore, ImageStore, ReleaseEditor, StorageInspector, StorageListRequest,
    StorageManagerStore, Sync,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    error_details_alert, GpuiErrorDetailsText, GpuiNotice, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening, Presentations,
};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_services::{
    outputs::{OutputCalls, Outputs},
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
    pub report_bug: Rc<dyn Fn(&str)>,
    pub presentations: Entity<Presentations>,
}

/// What the list's pane shows.
#[derive(PartialEq)]
enum Listing {
    Rows,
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
    report_bug: Rc<dyn Fn(&str)>,
    retry: FocusHandle,
    details: FocusHandle,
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
            outputs: output_calls,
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
        manager.update(cx, |manager, cx| manager.update(request.clone(), cx));

        let window_id = window.window_handle().window_id();
        let report: ReportError = {
            let (ui, strings) = (ui.clone(), strings.clone());
            Rc::new(move |error, cx| show_error(&ui, &strings, window_id, &error, None, cx))
        };
        let outputs = cx.new(|_| Outputs::new(output_calls.clone()));
        let runner = StorageActionRunner::new(
            release_editor,
            sync.clone(),
            downloads.clone(),
            outputs.clone(),
            config,
            last_save_preset,
            OutputFolderFile::new(&preferences),
            choose_folder,
            settings,
            open_settings,
            presentations.clone(),
            ui.clone(),
            unanswered.clone(),
            theme.clone(),
            strings.clone(),
        );
        let chips = StorageChipParts {
            outbox: outbox.clone(),
            downloads: download_store.clone(),
            strings: strings.clone(),
            theme: theme.clone(),
        };
        let cells = StorageCellParts::new(images, chips, time_zone.clone());
        let table_parts = TableParts {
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
            outputs,
            unanswered.clone(),
            move |error, cx| refused(error, cx),
        );
        let look = StorageBarLook {
            strings: strings.clone(),
            theme: theme.clone(),
            time_zone,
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
        let footer =
            cx.new(|cx| GpuiStorageFooter::new(summary, queues, queue_stores, pauses, look, cx));

        let services = StorageInspectorServices::new(
            theme,
            strings.clone(),
            presentations.clone(),
            ui.clone(),
            unanswered.clone(),
            StorageInspectorCommands::new(sync, downloads, output_calls),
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
                let on_error = move |error| {
                    let report = report.clone();
                    // The reader hands on its failure while it is being updated.
                    failed.spawn(async move |cx| cx.update(|cx| report(error, cx))).detach();
                };
                StorageInspector::new(&inspected, reads, count, on_error, cx)
            });
            let services = services.clone();
            cx.new(|cx| GpuiStorageInspector::new(inspector, services, window, cx))
        });

        let list = StorageManagerStore::observe_list(&manager, GpuiStorageWindow::list_changed, cx);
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
            _list: list,
        };
        content.list_changed(cx);
        content
    }

    pub(super) fn toolbar_state(&self) -> StorageToolbarState {
        StorageToolbarState::Active {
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
        self.inspector.is_some()
            && (manager.sole_release() == Some(release)
                || (selected.len() == 1 && selected.contains(release)))
    }

    /// Give the footer the list's count, and say whether the pane shows something else now.
    pub(super) fn list_changed(&mut self, cx: &mut Context<GpuiStorageWindow>) -> bool {
        let store = self.manager.read(cx);
        let summary = summary(store, &self.report_bug, cx);
        let listing = match (store.count(cx), store.list_error(cx)) {
            (None, Some(error)) => match error.display_error(self.strings.read(cx)) {
                Some(error) => Listing::Failed(error),
                None => Listing::Rows,
            },
            (Some(count), _) if count.rows == 0 && is_searching(&count.extra) => Listing::NoMatches,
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
            return vec![self.failure(error, theme, strings, cx)];
        }
        let no_matches = (self.listing == Listing::NoMatches).then(|| {
            let title: SharedString = text!(strings, Localizable, "No matches").into_owned().into();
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
            .children(no_matches);
        vec![table.into_any_element(), self.footer.clone().into_any_element()]
    }

    fn failure(
        &self,
        error: &DisplayError,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let line: SharedString = error.line.clone().into();
        let mut notice = GpuiNotice::new(
            "storage-list-failure",
            NoticeHeading::Line(line.clone()),
            StatusTone::Danger,
            NoticeLook::Centered(Default::default()),
        );
        let manager = self.manager.clone();
        notice.action =
            NoticeAction::retry(error, "storage-list-retry", &self.retry, strings, move |_, cx| {
                manager.update(cx, |manager, cx| manager.retry_list(cx))
            });
        notice.details = GpuiErrorDetailsText::from_failure(error, &line).map(|causes| {
            let (stack, strings) = (self.presentations.clone(), self.strings.clone());
            NoticeDetails {
                opening: NoticeOpening::Button,
                focus: self.details.clone(),
                tab_stop: true,
                open: Rc::new(move |window, cx| {
                    let strings = strings.read(cx);
                    let alert = error_details_alert(causes.clone(), line.clone(), None, strings);
                    stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
                }),
            }
        });
        notice.element(theme, strings, cx)
    }
}

/// The count and size of the list's releases, none until its count answers.
fn summary(
    store: &StorageManagerStore,
    report_bug: &Rc<dyn Fn(&str)>,
    cx: &App,
) -> Option<Result<StorageSummary, BridgeError>> {
    let count = store.count(cx)?;
    let BridgeTransfersListCountExtra::Storage { total_size, .. } = count.extra else {
        report_bug("The storage list's count has no total size");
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
            drop(sorts.update(cx, |view, cx| {
                if let Some(library) = &mut view.library {
                    library.sort(sort, cx);
                }
            }));
        }),
        double_click: Box::new(move |release, window, cx| {
            drop(double_clicks.update(cx, |view, cx| {
                let Some(library) = &mut view.library else { return };
                let shown = !library.inspects(&release, cx);
                library.inspect(release, shown, window, cx);
                view.show_toolbar(window, cx);
                cx.notify();
            }));
        }),
        inspect: Box::new(move |release, window, cx| {
            drop(inspects.update(cx, |view, cx| {
                let Some(library) = &mut view.library else { return };
                library.inspect(release, true, window, cx);
                view.show_toolbar(window, cx);
                cx.notify();
            }));
        }),
        layout_failed: Box::new(move |error, _, cx| report(error, cx)),
    }
}
