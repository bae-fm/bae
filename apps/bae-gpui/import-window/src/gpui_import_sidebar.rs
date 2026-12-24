//! The column of the import screen's list: the tabs, the filter row, then the table or the state
//! that stands for it.

use std::{collections::BTreeSet, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    path_from_bytes,
    strings::Strings,
    theme::GpuiWindowTheme,
    BridgeConfig, BridgeError, BridgeNarrowedCount, BridgeTriageRow, BridgeTriageTab,
    BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_services::{ImageCore, ImportKeys};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiDivider, WindowAction};
use bae_gpui_services::{
    file_panels::{FilePanelError, FilePanelSession, FilePanels},
    held_requests::RequestListener,
    import_candidate_action_offer::ImportCandidateActionOffer,
    import_folder_entry::{self, ImportFolderEntry},
    import_list_slot::{ImportListSlot, ImportRows},
    import_selection::ImportSelection,
    import_store::ImportStore,
    importer::Importer,
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store::{show_error, ImportFilters, UiStore},
};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Div, Entity, IntoElement, ParentElement,
    Render, StyleRefinement, Styled, Window,
};

use crate::{
    import_list_pick::pick_answer, CandidateActionMenu, CandidateListMenuActions,
    CandidateListMenuState, GpuiImportEmptyState, GpuiImportFilterRow, GpuiImportTabs,
    ImportCandidateCommands, ImportCandidateListSwitch, ImportCandidateTable, ImportListContent,
    ImportListControls, ImportListControlsActions, ImportListControlsState, ImportListEntryActions,
    ImportListGesture, ImportListRowEnvironment, PerformOffer, ReportBug,
};

/// Hands the window's file panels and the open library's session to `open`, and does nothing
/// once the library has closed.
pub type ImportFilePanels =
    Rc<dyn Fn(&mut dyn FnMut(&mut FilePanels, &FilePanelSession, &App), &mut App)>;

/// The open library's stores the sidebar reads and writes.
pub struct ImportSidebarStores {
    import_store: Entity<ImportStore>,
    list: Entity<ImportListSlot>,
    rows: Entity<ImportRows>,
    selection: Entity<ImportSelection>,
    ui: Entity<UiStore>,
    config: Entity<BridgeConfig>,
    settings: Entity<SettingsNavigation>,
}

impl ImportSidebarStores {
    pub fn new(
        import_store: Entity<ImportStore>,
        list: Entity<ImportListSlot>,
        rows: Entity<ImportRows>,
        selection: Entity<ImportSelection>,
        ui: Entity<UiStore>,
        config: Entity<BridgeConfig>,
        settings: Entity<SettingsNavigation>,
    ) -> Self {
        Self { import_store, list, rows, selection, ui, config, settings }
    }
}

/// What the sidebar asks of the window around it.
pub struct ImportSidebarActions<I: Importer> {
    commands: Entity<ImportCandidateCommands<I>>,
    confirm: PerformOffer,
    folder_entry: Rc<ImportFolderEntry>,
    file_panels: ImportFilePanels,
    open_settings: WindowAction,
    report_bug: ReportBug,
}

impl<I: Importer> ImportSidebarActions<I> {
    /// `commands` are the candidate commands, which the pane beside the list runs too.
    /// `confirm` asks the person about an action that replaces what they may have chosen, and
    /// runs it on their yes.
    pub fn new(
        commands: Entity<ImportCandidateCommands<I>>,
        confirm: PerformOffer,
        folder_entry: Rc<ImportFolderEntry>,
        file_panels: ImportFilePanels,
        open_settings: WindowAction,
        report_bug: ReportBug,
    ) -> Self {
        Self { commands, confirm, folder_entry, file_panels, open_settings, report_bug }
    }
}

/// What the list's column has under the filter row.
#[derive(PartialEq)]
enum Content {
    Reading,
    Table,
    Empty,
    NoMatches,
    Failed(BridgeError),
}

/// What the sidebar draws itself; its filter row, its buttons and its table draw the rest.
#[derive(PartialEq)]
struct Shown {
    tab: BridgeTriageTab,
    counts: Option<BridgeTriageTabCounts>,
    content: Content,
}

/// The words in the filter field and the count core gives for them.
#[derive(PartialEq)]
struct Filtered {
    text: String,
    narrowed: Option<BridgeNarrowedCount>,
}

pub struct GpuiImportSidebar<H> {
    stores: ImportSidebarStores,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    filter_row: Entity<GpuiImportFilterRow>,
    controls: Entity<ImportListControls>,
    table: Entity<ImportCandidateTable<H>>,
    shown: Shown,
    filtered: Filtered,
    /// Opens the folder picker, and takes in the folder the person chooses there.
    import_folder: WindowAction,
    add_discogs_key: WindowAction,
    _reveals: RequestListener<Vec<u8>>,
}

impl<H: ImageCore> GpuiImportSidebar<H> {
    pub fn new<I: Importer>(
        environment: ImportListRowEnvironment<H>,
        stores: ImportSidebarStores,
        actions: ImportSidebarActions<I>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (theme, strings) = (environment.theme.clone(), environment.strings.clone());
        let import_folder = import_folder_action(&actions, &stores.ui, &strings);
        let add_discogs_key: WindowAction = {
            let (settings, open) = (stores.settings.clone(), actions.open_settings.clone());
            Rc::new(move |window, cx| {
                settings.update(cx, |settings, cx| {
                    settings.select(SettingsPage::Import);
                    cx.notify();
                });
                open(window, cx);
            })
        };

        let controls_actions = controls_actions(&stores, &actions, &strings, import_folder.clone());
        let shown = shown(&stores, cx);
        let filtered = filtered(&stores, cx);
        let state = controls_state(&stores, cx);
        let controls = cx.new(|cx| {
            ImportListControls::new(
                state,
                controls_actions,
                theme.clone(),
                strings.clone(),
                environment.menus.clone(),
                cx,
            )
        });
        let list = stores.list.clone();
        let ui = stores.ui.clone();
        let filter_row = cx.new(|cx| {
            GpuiImportFilterRow::new(
                filtered.text.clone(),
                filtered.narrowed,
                AnyView::from(controls.clone()),
                theme.clone(),
                strings.clone(),
                Rc::new(move |text, _, cx| {
                    let filters = ImportFilters { text, ..ui.read(cx).import_filters().clone() };
                    list.update(cx, |list, cx| list.set_filters(filters, cx));
                }),
                window,
                cx,
            )
        });

        let entry_actions = entry_actions(&stores, &actions);
        let selected = selected_keys(&stores.selection, cx);
        let (slot, rows) = (stores.list.clone(), stores.rows.clone());
        let table = cx.new(|cx| {
            ImportCandidateTable::new(environment, entry_actions, slot, rows, selected, cx)
        });
        cx.subscribe(&table, |sidebar: &mut Self, _, gesture: &ImportListGesture, cx| {
            sidebar.take(*gesture, cx);
        })
        .detach();

        cx.observe_in(&stores.list, window, |sidebar, _, window, cx| sidebar.follow(window, cx))
            .detach();
        cx.observe_in(&stores.rows, window, |sidebar, _, window, cx| sidebar.follow(window, cx))
            .detach();
        cx.observe_in(&stores.import_store, window, |sidebar, _, window, cx| {
            sidebar.follow(window, cx)
        })
        .detach();
        cx.observe_in(&stores.ui, window, |sidebar, _, window, cx| sidebar.follow(window, cx))
            .detach();
        cx.observe(&stores.selection, |sidebar, selection, cx| {
            let selected = selected_keys(&selection, cx);
            sidebar.table.update(cx, |table, cx| table.show_selected(selected, cx));
        })
        .detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();

        let reveals = {
            let (list, strings) = (stores.list.clone(), strings.clone());
            let window = window.window_handle().window_id();
            stores.ui.update(cx, |ui, cx| {
                let shown_in = cx.entity();
                ui.import_candidate_reveals().listen(
                    move |key: &Vec<u8>, cx| {
                        let revealed =
                            list.update(cx, |list, cx| list.reveal_candidate(key.clone(), cx));
                        if let Err(error) = revealed {
                            show_error(&shown_in, &strings, window, &error, None, cx);
                        }
                    },
                    cx,
                )
            })
        };

        Self {
            stores,
            theme,
            strings,
            filter_row,
            controls,
            table,
            shown,
            filtered,
            import_folder,
            add_discogs_key,
            _reveals: reveals,
        }
    }

    /// What the window shows in place of the list and its pane while bae watches no folder.
    pub fn empty_state(&self, cx: &App) -> GpuiImportEmptyState {
        GpuiImportEmptyState {
            config: self.stores.config.clone(),
            theme: self.theme.read(cx).theme(),
            strings: self.strings.clone(),
            on_import_folder: self.import_folder.clone(),
            on_add_discogs_key: self.add_discogs_key.clone(),
        }
    }

    /// Edit the selection as the person picked in the table, which ends a reveal on its way.
    fn take(&mut self, gesture: ImportListGesture, cx: &mut Context<Self>) {
        self.stores.list.update(cx, ImportListSlot::cancel_reveal);
        match gesture {
            ImportListGesture::Pick { position, gesture } => {
                let selection = self.stores.selection.read(cx);
                let answer = pick_answer(
                    self.stores.rows.read(cx),
                    selection.keys(),
                    selection.anchor(),
                    position,
                    gesture,
                );
                self.stores.selection.update(cx, |selection, cx| selection.apply(answer, cx));
            }
            ImportListGesture::SelectAll => {
                self.stores.selection.update(cx, ImportSelection::select_all);
            }
        }
    }

    /// Show what the stores say now in each part that shows something else.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = controls_state(&self.stores, cx);
        self.controls.update(cx, |controls, cx| controls.show(state, window, cx));
        let filtered = filtered(&self.stores, cx);
        if self.filtered != filtered {
            let (text, narrowed) = (filtered.text.clone(), filtered.narrowed);
            self.filter_row.update(cx, |row, cx| row.show(text, narrowed, window, cx));
            self.filtered = filtered;
        }
        let shown = shown(&self.stores, cx);
        if self.shown != shown {
            self.shown = shown;
            cx.notify();
        }
    }

    fn content(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let content = match &self.shown.content {
            Content::Table => {
                return AnyView::from(self.table.clone())
                    .cached(StyleRefinement::default().size_full())
                    .into_any_element();
            }
            Content::Reading => ImportListContent::Reading,
            Content::Empty => ImportListContent::Empty,
            Content::NoMatches => ImportListContent::NoMatches,
            Content::Failed(error) => {
                match error.display_error(self.strings.read(cx)) {
                    Some(failure) => self.failed(failure),
                    // The list reports no failure that has no words.
                    None => ImportListContent::Reading,
                }
            }
        };
        ImportCandidateListSwitch { content, theme, strings: self.strings.clone() }
            .into_any_element()
    }

    fn failed(&self, failure: DisplayError) -> ImportListContent {
        let list = self.stores.list.clone();
        let (ui, shown) = (self.stores.ui.clone(), failure.clone());
        ImportListContent::Failed {
            failure,
            on_retry: Rc::new(move |_, cx| list.update(cx, ImportListSlot::retry)),
            on_details: Rc::new(move |window, cx| {
                let window = window.window_handle().window_id();
                ui.update(cx, |ui, cx| ui.show_error(window, shown.clone(), None, cx));
            }),
        }
    }
}

impl<H: ImageCore> Render for GpuiImportSidebar<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let tabs = {
            let (list, ui) = (self.stores.list.clone(), self.stores.ui.clone());
            GpuiImportTabs {
                tab: self.shown.tab,
                counts: self.shown.counts,
                theme,
                strings: self.strings.clone(),
                on_select: Rc::new(move |tab, _, cx| {
                    let filters = ImportFilters { tab, ..ui.read(cx).import_filters().clone() };
                    list.update(cx, |list, cx| list.set_filters(filters, cx));
                }),
            }
        };
        import_sidebar_column(tabs, self.filter_row.clone(), self.content(cx), window)
    }
}

/// The import list's column: the tabs, the filter row, and `content` in the height left.
pub fn import_sidebar_column(
    tabs: GpuiImportTabs,
    filter_row: impl IntoElement,
    content: impl IntoElement,
    window: &mut Window,
) -> Div {
    let theme = tabs.theme;
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(theme.surfaces().surface)
        .child(tabs)
        .child(GpuiDivider::horizontal().element(theme, window))
        .child(filter_row)
        .child(GpuiDivider::horizontal().element(theme, window))
        .child(div().flex_1().min_h_0().child(content))
}

fn selected_keys(selection: &Entity<ImportSelection>, cx: &App) -> ImportKeys {
    selection.read(cx).keys().iter().cloned().collect()
}

fn shown(stores: &ImportSidebarStores, cx: &App) -> Shown {
    let list = stores.list.read(cx);
    let rows = stores.rows.read(cx);
    let count = rows.count();
    let content = if let Some(error) = list.failure() {
        Content::Failed(error.clone())
    } else {
        match count {
            Some(count)
                if list.request().is_some() && stores.import_store.read(cx).summary().is_some() =>
            {
                if count.rows > 0 {
                    Content::Table
                } else if count.extra.narrowed.is_some() {
                    Content::NoMatches
                } else {
                    Content::Empty
                }
            }
            Some(_) | None => Content::Reading,
        }
    };
    Shown {
        tab: stores.ui.read(cx).import_filters().tab,
        counts: count.map(|count| count.extra.tabs),
        content,
    }
}

fn filtered(stores: &ImportSidebarStores, cx: &App) -> Filtered {
    let filters = stores.ui.read(cx).import_filters();
    Filtered {
        text: filters.text.clone(),
        narrowed: stores.list.read(cx).narrowed_count(filters, cx),
    }
}

fn controls_state(stores: &ImportSidebarStores, cx: &App) -> ImportListControlsState {
    let store = stores.import_store.read(cx);
    let ui = stores.ui.read(cx);
    let filters = ui.import_filters();
    let folder_scans = store.folder_scans().cloned();
    // The menu shows once bae knows whether it watches any folder.
    let menu = store.summary().map(|summary| CandidateListMenuState {
        refreshing_folders: folder_scans
            .iter()
            .flat_map(|scans| &scans.statuses)
            .map(|status| &status.folder.path)
            .filter(|path| ui.is_watched_folder_refreshing(path))
            .cloned()
            .collect::<BTreeSet<_>>(),
        has_groups: summary.has_groups,
        sort_order: stores.list.read(cx).order(),
        pending_filter: filters.pending,
        pending_filter_entries: store.pending_filter_entries().unwrap_or_default().to_vec(),
        pending_filter_applies: filters.tab == BridgeTriageTab::Pending,
    });
    ImportListControlsState {
        counts: store.counts().cloned(),
        folder_scans,
        scanning_folders: store.scanning_folders().to_vec(),
        menu,
    }
}

/// Opens the folder picker, and takes in the folder the person chooses there.
fn import_folder_action<I: Importer>(
    actions: &ImportSidebarActions<I>,
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
) -> WindowAction {
    let (entry, panels) = (actions.folder_entry.clone(), actions.file_panels.clone());
    let (ui, strings) = (ui.clone(), strings.clone());
    Rc::new(move |window, cx| {
        let id = window.window_handle().window_id();
        let show = {
            let (ui, strings) = (ui.clone(), strings.clone());
            move |error: &FilePanelError, cx: &mut App| {
                let line = error.message(strings.read(cx)).into_owned();
                ui.update(cx, |ui, cx| ui.show_error(id, DisplayError::new(line), None, cx));
            }
        };
        let mut opened = Ok(());
        panels(
            &mut |panels, session, cx| {
                let (entry, show) = (entry.clone(), show.clone());
                let take = move |chosen: Result<Vec<u8>, FilePanelError>,
                                 window: &mut Window,
                                 cx: &mut App| {
                    let window = window.window_handle().window_id();
                    let folder = chosen.and_then(|bytes| {
                        path_from_bytes(bytes)
                            .map_err(|error| FilePanelError::ReadPath(error.to_string()))
                    });
                    match folder {
                        Ok(folder) => entry.take(window, &folder, cx),
                        Err(error) => show(&error, cx),
                    }
                };
                let strings = strings.read(cx);
                opened = import_folder_entry::choose(panels, session, None, strings, take);
            },
            cx,
        );
        if let Err(error) = opened {
            show(&error, cx);
        }
    })
}

/// Shows the failure of a reveal the list could not start.
fn reveal_failure(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    revealed: Result<(), BridgeError>,
    window: &Window,
    cx: &mut App,
) {
    if let Err(error) = revealed {
        show_error(ui, strings, window.window_handle().window_id(), &error, None, cx);
    }
}

fn controls_actions<I: Importer>(
    stores: &ImportSidebarStores,
    actions: &ImportSidebarActions<I>,
    strings: &Entity<Strings>,
    import_folder: WindowAction,
) -> ImportListControlsActions {
    let (list, ui, words) = (stores.list.clone(), stores.ui.clone(), strings.clone());
    let commands = actions.commands.clone();
    let on_go_to_unidentified: WindowAction = Rc::new(move |window, cx| {
        let revealed = list.update(cx, ImportListSlot::reveal_first_identifying);
        reveal_failure(&ui, &words, revealed, window, cx);
    });
    let on_cancel_identification: WindowAction = {
        let commands = commands.clone();
        Rc::new(move |window, cx| {
            commands.update(cx, |commands, cx| commands.cancel_all_identification(window, cx));
        })
    };
    let on_cancel_imports: WindowAction = {
        let commands = commands.clone();
        Rc::new(move |_, cx| commands.read(cx).cancel_all_imports())
    };

    let list = &stores.list;
    let sort = list.clone();
    let filter = (list.clone(), stores.ui.clone());
    let groups = list.clone();
    let (refresh, reveal, remove) = (commands.clone(), commands.clone(), commands);
    let menu = CandidateListMenuActions {
        on_set_sort_order: Box::new(move |order, _, cx| {
            sort.update(cx, |list, cx| list.set_order(order, cx));
        }),
        on_set_pending_filter: Box::new(move |pending, _, cx| {
            let (list, ui) = &filter;
            let filters = ImportFilters { pending, ..ui.read(cx).import_filters().clone() };
            list.update(cx, |list, cx| list.set_filters(filters, cx));
        }),
        on_add_folder: Box::new(move |(), window, cx| import_folder(window, cx)),
        on_set_all_groups_expanded: Box::new(move |expanded, _, cx| {
            groups.update(cx, |list, cx| list.set_all_groups_expanded(expanded, cx));
        }),
        on_refresh_folder: Box::new(move |status, window, cx| {
            refresh.update(cx, |commands, cx| {
                commands.refresh_watched_folder(status.folder, window, cx)
            });
        }),
        on_reveal_folder: Box::new(move |path, window, cx| {
            reveal.update(cx, |commands, cx| commands.show_folder(&path, window, cx));
        }),
        on_remove_folder: Box::new(move |path, window, cx| {
            remove.update(cx, |commands, cx| commands.remove_watched_folder(path, window, cx));
        }),
    };
    ImportListControlsActions {
        on_go_to_unidentified,
        on_cancel_identification,
        on_cancel_imports,
        menu: Rc::new(menu),
        report_bug: actions.report_bug.clone(),
    }
}

fn entry_actions<I: Importer>(
    stores: &ImportSidebarStores,
    actions: &ImportSidebarActions<I>,
) -> ImportListEntryActions {
    let commands = &actions.commands;
    let list = stores.list.clone();
    let (combine, separate, show, perform) =
        (commands.clone(), commands.clone(), commands.clone(), commands.clone());
    let confirm = actions.confirm.clone();
    let ui = stores.ui.clone();
    let selection = stores.selection.clone();
    ImportListEntryActions {
        set_group_expanded: Rc::new(move |group, expanded, _, cx| {
            list.update(cx, |list, cx| list.set_group_expanded(group.key.clone(), expanded, cx));
        }),
        combine_folder: Rc::new(move |key, window, cx| {
            combine.update(cx, |commands, cx| commands.combine_folder(key.clone(), window, cx));
        }),
        separate: Rc::new(move |key, window, cx| {
            separate
                .update(cx, |commands, cx| commands.separate_candidate(key.to_vec(), window, cx));
        }),
        show_in_library: Rc::new(move |release, _, cx| {
            ui.update(cx, |ui, cx| {
                let album = release.album_id.clone();
                ui.navigate_to_album(album, None, Some(release.release_id.clone()), cx);
            });
        }),
        show_folder: Rc::new(move |path, window, cx| {
            show.update(cx, |commands, cx| commands.show_folder(path, window, cx));
        }),
        perform: Rc::new(move |offer, window, cx| {
            let asks = perform.update(cx, |commands, cx| commands.request(offer, window, cx));
            if let Some(offer) = asks {
                confirm(offer, window, cx);
            }
        }),
        menu_offers: Rc::new(move |row, cx| menu_offers(&selection, row, cx)),
    }
}

/// What a row's menu offers: the selection's actions when the row is one of several selected,
/// and the row's own otherwise.
fn menu_offers(
    selection: &Entity<ImportSelection>,
    row: &BridgeTriageRow,
    cx: &App,
) -> CandidateActionMenu {
    let selection = selection.read(cx);
    match selection.summary() {
        Some(summary) if summary.count > 1 && selection.keys().contains(&row.candidate_key) => {
            CandidateActionMenu {
                offers: ImportCandidateActionOffer::selection(summary),
                is_selection: true,
            }
        }
        Some(_) | None => CandidateActionMenu {
            offers: row
                .live
                .offers
                .iter()
                .map(|offer| {
                    ImportCandidateActionOffer::new(offer, Some(row.candidate_key.clone()))
                })
                .collect(),
            is_selection: false,
        },
    }
}
