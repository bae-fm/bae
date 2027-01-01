//! The reads that last as long as the open library and the desktop app alone follows, and the
//! reads behind the one selected row of the import list.

use std::{collections::BTreeSet, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, diagnostics::BugReports, strings::Strings, BridgeArtistField,
    BridgeCandidateDraftSummary, BridgeCandidateImages, BridgeCandidateTracks,
    BridgeCandidateUnplayedFiles, BridgeDraftAlbum, BridgeError, BridgeFolderScanCount,
    BridgeFolderScans, BridgeImportCandidateHead, BridgeImportCounts, BridgeImportFastValueChange,
    BridgeImportListOrder, BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeKeptLibrary,
    BridgeLeftOutAudio, BridgeMoveToThisDeviceProgress, BridgeScanningFolder, BridgeSheetLineId,
    BridgeSheetLineOptions, BridgeSingleSelection, BridgeSubsonicView,
    BridgeTransfersFastValueChange, ShareChange,
};
use bae_gpui_bae_kit_services::{
    read, CancelError, ImportCandidateQueries, ImportErrorReporter, InvalidCandidateQueries,
    KeyedDetailQuery, KeyedDetailReader, ReadError,
};
use bae_gpui_bae_kit_store::{
    Delivery, DownloadStore, FastStream, LatestFeed, OutboxStore, PulledValues, ScreenSubscription,
    SubscriptionEnd, UnansweredCount,
};
use gpui::{App, AppContext, Context, Entity, EntityId, EventEmitter, Subscription};

use crate::{
    app_error_alert::ShowWordedError,
    candidate_pane_state::{CandidatePaneState, PaneMove},
    desktop_services::DesktopServices,
    import_list_slot::{ImportListSlot, ImportRows},
    import_selection::ImportSelection,
    import_store::ImportStore,
    kept_library_store::KeptLibraryStore,
    output_store::OutputStore,
    subsonic_store::SubsonicStore,
    ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};

type ReportError = dyn Fn(BridgeError, &mut App);

/// The head of the selected candidate's folder, as its read just answered; no audio when the
/// key names no scanned folder any more.
pub struct CandidateHeadArrived {
    pub key: Vec<u8>,
    pub audio: Option<String>,
}

impl EventEmitter<CandidateHeadArrived> for ImportSelectionObservation {}

/// A view's subscription to the head of the candidate it reads. A head that changes notifies its
/// own entity, not the observation that shows it.
#[derive(Default)]
pub struct HeadWatch(Option<(EntityId, Subscription)>);

impl HeadWatch {
    /// Watches `head` through `subscribe`, unless it is watched already.
    pub fn follow<T: 'static>(
        &mut self,
        head: Option<&Entity<T>>,
        subscribe: impl FnOnce(&Entity<T>) -> Subscription,
    ) {
        match head {
            None => self.0 = None,
            Some(head) => {
                if self.0.as_ref().is_none_or(|(watched, _)| *watched != head.entity_id()) {
                    self.0 = Some((head.entity_id(), subscribe(head)));
                }
            }
        }
    }
}

macro_rules! candidate_pane {
    (
        $pane:ident, $candidate:ident, $first:ident, $selection:ident, $reads:ident;
        keeps { $($kept:ident: $kept_type:ty),* };
        folder keeps { $($of_folder:ident: $of_folder_type:ty),* };
        head: $head_read:ident => $head_value:ty;
        $($part:ident: $read:ident => $value:ty),+ $(,)?
    ) => {
        #[derive(Clone)]
        pub struct $candidate {
            pub key: Vec<u8>,
            pub head: Entity<Option<$head_value>>,
            $(pub $part: Entity<Option<$value>>,)+
            $(
                /// What only the screen has of the folder, which its reads leave as it is.
                pub $of_folder: Entity<$of_folder_type>,
            )*
        }

        #[derive(Default)]
        struct $first {
            head: Option<Option<$head_value>>,
            $($part: Option<Option<$value>>,)+
        }

        /// What the pane has while a folder is selected.
        struct $selection {
            /// The selected folder's key.
            key: Vec<u8>,
            /// What the folder's reads have answered, until each one has.
            first: Option<$first>,
            /// The rows of the folder once each of its reads has answered, and the previous
            /// folder's until then.
            shown: Option<$candidate>,
        }

        pub struct $pane {
            queries: Arc<dyn $reads>,
            selected: Option<$selection>,
            $($kept: $kept_type,)*
            count: UnansweredCount,
            report: Rc<ReportError>,
            on_cancel_error: Rc<dyn Fn(BridgeError)>,
            head: KeyedDetailReader<Vec<u8>, $head_value>,
            $($part: KeyedDetailReader<Vec<u8>, $value>,)+
        }

        impl $pane {
            pub fn new(
                queries: Arc<dyn $reads>,
                count: UnansweredCount,
                report: impl Fn(BridgeError, &mut App) + 'static,
                on_cancel_error: impl Fn(BridgeError) + 'static,
            ) -> Self {
                Self {
                    queries,
                    selected: None,
                    $($kept: Default::default(),)*
                    count,
                    report: Rc::new(report),
                    on_cancel_error: Rc::new(on_cancel_error),
                    head: KeyedDetailReader::default(),
                    $($part: KeyedDetailReader::default(),)+
                }
            }

            pub fn shown(&self, cx: &App) -> Option<&$candidate> {
                let shown = self.selected.as_ref()?.shown.as_ref();
                shown.filter(|shown| shown.head.read(cx).is_some())
            }

            fn selected_key(&self) -> Option<&[u8]> {
                self.selected.as_ref().map(|selected| selected.key.as_slice())
            }

            pub fn selection_changed(
                &mut self,
                key: Option<Vec<u8>>,
                cx: &mut Context<Self>,
            ) {
                if self.selected_key() == key.as_deref() {
                    return;
                }
                if let Some(key) = key {
                    self.follow(key, cx);
                } else {
                    drop(self.close());
                    self.selected = None;
                }
                cx.notify();
            }

            pub fn retry(&mut self, cx: &mut Context<Self>) {
                if let Some(key) = self.selected_key().map(<[u8]>::to_vec) {
                    drop(self.close());
                    self.follow(key, cx);
                }
            }

            /// Cancel the reads of the selected folder. The ends are what closing the library
            /// waits for.
            fn close(&mut self) -> Vec<SubscriptionEnd> {
                vec![self.head.close(), $(self.$part.close()),+]
            }

            fn follow(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
                let first = Some($first::default());
                match &mut self.selected {
                    Some(selected) => {
                        selected.key = key.clone();
                        selected.first = first;
                    }
                    None => {
                        self.selected = Some($selection { key: key.clone(), first, shown: None });
                    }
                }
                candidate_pane!(@follow self, key, cx, head, $head_read);
                $(candidate_pane!(@follow self, key, cx, $part, $read);)+
            }

            fn publish_first(&mut self, key: Vec<u8>, cx: &mut Context<Self>) -> Delivery {
                let selected =
                    self.selected.as_mut().expect("A read answers while its folder is selected");
                if !matches!(&selected.first, Some($first { head: Some(_), $($part: Some(_),)+ })) {
                    return Delivery::Unchanged;
                }
                let first = selected.first.take().expect("The candidate's reads have answered");
                selected.shown = Some($candidate {
                    // A folder the selection left and came back to before another's rows
                    // showed keeps what the screen has of it.
                    $($of_folder: selected
                        .shown
                        .as_ref()
                        .filter(|shown| shown.key == key)
                        .map(|shown| shown.$of_folder.clone())
                        .unwrap_or_else(|| cx.new(|_| <$of_folder_type>::default())),)*
                    key,
                    head: cx.new(|_| first.head.flatten()),
                    $($part: cx.new(|_| first.$part.flatten()),)+
                });
                Delivery::Changed
            }
        }
    };
    (@follow $self:ident, $key:ident, $cx:ident, $part:ident, $read:ident) => {
        let on_cancel_error = $self.on_cancel_error.clone();
        let opened = $self.$part.show_with_context(
            $key.clone(),
            |key| $self.queries.$read(key.clone()),
            &$self.count,
            $cx,
            |pane, key, answer, cx| match answer {
                Ok(value) => {
                    candidate_pane!(@heard $part, pane, key, value, cx);
                    let selected =
                        pane.selected.as_mut().expect("A read answers while its folder is selected");
                    if let Some(first) = selected.first.as_mut() {
                        first.$part = Some(value);
                        pane.publish_first(key, cx)
                    } else {
                        let shown =
                            selected.shown.as_ref().expect("The pane has published its reads");
                        let changed = candidate_pane!(@visibility $part, shown, value, cx);
                        shown.$part.update(cx, |part, cx| {
                            *part = value;
                            cx.notify();
                        });
                        changed
                    }
                }
                Err(error) => {
                    (pane.report)(error, cx);
                    Delivery::Unchanged
                }
            },
            move |error| on_cancel_error(error),
        );
        if let Err(error) = opened {
            ($self.report)(error, $cx);
        }
    };
    (@heard head, $pane:ident, $key:ident, $value:ident, $cx:ident) => {
        $pane.head_arrived(&$key, $value.as_ref(), $cx)
    };
    (@heard $part:ident, $pane:ident, $key:ident, $value:ident, $cx:ident) => {};
    (@visibility head, $shown:ident, $value:ident, $cx:ident) => {
        if $shown.head.read($cx).is_some() == $value.is_some() {
            Delivery::Unchanged
        } else {
            Delivery::Changed
        }
    };
    (@visibility $part:ident, $shown:ident, $value:ident, $cx:ident) => {
        Delivery::Unchanged
    };
}

candidate_pane! {
    ImportSelectionObservation, Candidate, FirstCandidate, SelectedCandidate, ImportCandidateQueries;
    keeps { selected_keys: BTreeSet<Vec<u8>> };
    folder keeps { state: CandidatePaneState };
    head: subscribe_import_candidate_head => BridgeImportCandidateHead;
    summary: subscribe_import_candidate_summary => BridgeCandidateDraftSummary,
    album_artists: subscribe_import_candidate_album_artists => BridgeArtistField,
    tracks: subscribe_import_candidate_tracks => BridgeCandidateTracks,
    files: subscribe_import_candidate_files => BridgeCandidateUnplayedFiles,
    images: subscribe_import_candidate_images => BridgeCandidateImages,
    filed_album: subscribe_import_candidate_filed_album => BridgeDraftAlbum,
    left_out: subscribe_import_candidate_left_out => BridgeLeftOutAudio,
}

candidate_pane! {
    InvalidCandidateSelectionObservation,
    InvalidFolder,
    FirstInvalidFolder,
    SelectedInvalidFolder,
    InvalidCandidateQueries;
    keeps {};
    folder keeps {};
    head: subscribe_invalid_candidate_head => BridgeInvalidCandidate;
    files: subscribe_invalid_candidate_files => BridgeInvalidCandidateFiles,
    images: subscribe_invalid_candidate_images => BridgeCandidateImages,
}

impl ImportSelectionObservation {
    /// Opens the live read of the audio files that a FILE line of a CUE sheet can play from.
    pub fn sheet_line_choices(
        &self,
        id: BridgeSheetLineId,
    ) -> Result<KeyedDetailQuery<BridgeSheetLineId, BridgeSheetLineOptions>, BridgeError> {
        self.queries.sheet_line_choices(id)
    }

    /// What takes the failure to cancel a read that this pane opened.
    pub fn cancel_failed(&self) -> Rc<dyn Fn(BridgeError)> {
        self.on_cancel_error.clone()
    }

    /// Whether the pane's controls act on the candidate at `key`: the pane reads it, and the
    /// person still has it selected.
    pub fn is_selected(&self, key: &[u8]) -> bool {
        self.selected_key() == Some(key) && self.selected_keys.contains(key)
    }

    /// Takes the selection as it is now: the keys the person has selected, and the one folder
    /// that core has answered they are, which the pane reads. The keys change at the person's
    /// press, and the folder once core answers.
    pub fn take_selection(
        &mut self,
        keys: &BTreeSet<Vec<u8>>,
        folder: Option<Vec<u8>>,
        cx: &mut Context<Self>,
    ) {
        self.selection_changed(folder, cx);
        // The pane draws whether the folder it reads is selected, and no other part of the keys.
        let reads_selected =
            |pane: &Self| pane.selected_key().is_some_and(|key| pane.is_selected(key));
        let drawn = reads_selected(self);
        self.selected_keys = keys.clone();
        if reads_selected(self) != drawn {
            cx.notify();
        }
    }

    /// What the pane holds of the candidate it shows: where the person moved it and what they
    /// typed. None while it shows none.
    pub fn state(&self) -> Option<&Entity<CandidatePaneState>> {
        self.selected.as_ref()?.shown.as_ref().map(|shown| &shown.state)
    }

    pub(crate) fn state_of(&self, key: &[u8]) -> Option<Entity<CandidatePaneState>> {
        let shown = self.selected.as_ref()?.shown.as_ref();
        shown.filter(|shown| shown.key == key).map(|shown| shown.state.clone())
    }

    /// Whether the pane shows the candidate at `key` on Find online.
    pub(crate) fn searching(&self, key: &[u8], cx: &App) -> bool {
        let Some(shown) = self.shown(cx).filter(|shown| shown.key == key) else { return false };
        let head = shown.head.read(cx).as_ref();
        let state = self.state_of(key);
        head.zip(state).is_some_and(|(head, state)| state.read(cx).searching(&head.stage))
    }

    /// The identity of the audio of the candidate at `key`, while the pane shows it.
    pub fn audio_of(&self, key: &[u8], cx: &App) -> Option<String> {
        let shown = self.shown(cx).filter(|shown| shown.key == key)?;
        let head = shown.head.read(cx).as_ref()?;
        Some(head.candidate.file_metadata_identity.clone())
    }

    fn head_arrived(
        &mut self,
        key: &[u8],
        head: Option<&BridgeImportCandidateHead>,
        cx: &mut Context<Self>,
    ) {
        let audio = head.map(|head| head.candidate.file_metadata_identity.clone());
        cx.emit(CandidateHeadArrived { key: key.to_vec(), audio });
    }
}

impl InvalidCandidateSelectionObservation {
    fn head_arrived(
        &mut self,
        _key: &[u8],
        _head: Option<&BridgeInvalidCandidate>,
        _cx: &mut Context<Self>,
    ) {
    }
}

/// Moves the pane of the candidate at `key` as `pane_move` says, while `pane` shows it.
pub fn move_pane_of(
    pane: &Entity<ImportSelectionObservation>,
    key: &[u8],
    pane_move: PaneMove,
    cx: &mut App,
) {
    match pane.read(cx).state_of(key) {
        Some(state) => state.update(cx, |state, cx| state.move_pane(pane_move, cx)),
        None => tracing::debug!("The pane no longer shows the candidate a command moves"),
    }
}

/// What [`DesktopSubscriptions`] reads of the open library, beside the import list's reads,
/// which the list's slot opens, and the selected row's, which the observations open.
pub struct DesktopSources<
    T: FastStream<Change = BridgeTransfersFastValueChange>,
    I: FastStream<Change = BridgeImportFastValueChange>,
    S: FastStream<Change = ShareChange>,
> {
    pub folder_scans: Arc<PulledValues<BridgeFolderScans>>,
    pub scanning_folders: Arc<PulledValues<Vec<BridgeScanningFolder>>>,
    pub import_counts: Arc<PulledValues<BridgeImportCounts>>,
    pub subsonic: Arc<PulledValues<BridgeSubsonicView>>,
    pub kept_library: Arc<PulledValues<BridgeKeptLibrary>>,
    pub import_percents: Arc<I>,
    pub scan_shares: Arc<I>,
    pub scan_counts: Arc<I>,
    pub export_percents: Arc<T>,
    pub track_save_shares: Arc<S>,
    pub upload_file_shares: Arc<T>,
    pub pin_file_shares: Arc<T>,
    /// The releases moving to this device, and the files of theirs.
    pub move_releases: Arc<T>,
    pub move_file_shares: Arc<T>,
}

/// The fast streams' feeds, which stop with the subscriptions.
struct Feeds {
    _import_percents: LatestFeed<u32>,
    _scan_shares: LatestFeed<f64>,
    _scan_counts: LatestFeed<BridgeFolderScanCount>,
    _export_percents: LatestFeed<u8>,
    _track_save_shares: LatestFeed<f64>,
    _upload_file_shares: LatestFeed<f64>,
    _pin_file_shares: LatestFeed<f64>,
    _move_releases: LatestFeed<BridgeMoveToThisDeviceProgress>,
    _move_file_shares: LatestFeed<f64>,
}

/// Keeps the observations on the one row `selection`'s read says is selected, and tells the
/// candidate's which keys are selected, until the subscription drops.
pub fn follow_selected_row(
    selection: &Entity<ImportSelection>,
    candidate: Entity<ImportSelectionObservation>,
    invalid: Entity<InvalidCandidateSelectionObservation>,
    cx: &mut App,
) -> Subscription {
    cx.observe(selection, move |selection, cx| {
        let single = selection.read(cx).summary().and_then(|summary| summary.single.clone());
        let (folder, failed) = match single {
            Some(BridgeSingleSelection::Candidate { key }) => (Some(key), None),
            Some(BridgeSingleSelection::InvalidCandidate { key }) => (None, Some(key)),
            None => (None, None),
        };
        let keys = selection.read(cx).keys().clone();
        candidate.update(cx, |observation, cx| observation.take_selection(&keys, folder, cx));
        invalid.update(cx, |observation, cx| observation.selection_changed(failed, cx));
    })
}

/// The desktop reads that last as long as the open library, which write into its stores, and the
/// import list and its selection.
pub struct DesktopSubscriptions<H: DesktopServices> {
    handle: Arc<H>,
    unanswered: UnansweredCount,
    import_store: Entity<ImportStore>,
    output_store: Entity<OutputStore>,
    outbox_store: Entity<OutboxStore>,
    download_store: Entity<DownloadStore>,
    subsonic_store: Entity<SubsonicStore>,
    kept_library_store: Entity<KeptLibraryStore>,
    bug_reporter: BugReports,
    report: Rc<ReadError>,
    log: Rc<CancelError>,
    import_list: Entity<ImportListSlot>,
    import_rows: Entity<ImportRows>,
    import_selection: Entity<ImportSelection>,
    import_selection_observation: Entity<ImportSelectionObservation>,
    invalid_selection_observation: Entity<InvalidCandidateSelectionObservation>,
    /// Ties the observations to the selection until the reads stop.
    selected: Option<Subscription>,
    started: bool,
    reads: Vec<ScreenSubscription>,
    feeds: Option<Feeds>,
}

impl<H: DesktopServices> DesktopSubscriptions<H> {
    /// `report` shows a failed read and `log` hears a failed cancellation, both with what was
    /// being read. `alert` shows the rows an action over the import list failed on.
    pub fn new(
        handle: Arc<H>,
        unanswered: UnansweredCount,
        import_store: Entity<ImportStore>,
        output_store: Entity<OutputStore>,
        outbox_store: Entity<OutboxStore>,
        download_store: Entity<DownloadStore>,
        subsonic_store: Entity<SubsonicStore>,
        kept_library_store: Entity<KeptLibraryStore>,
        sort_preferences: BrowseSortPreferences,
        ui_store: Entity<UiStore>,
        strings: Entity<Strings>,
        bug_reporter: BugReports,
        report: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        log: impl Fn(&'static str, &BridgeError) + 'static,
        alert: impl Fn(DisplayError, &mut App) + 'static,
        cx: &mut App,
    ) -> Entity<Self> {
        let report: Rc<ReadError> = Rc::new(report);
        let log: Rc<CancelError> = Rc::new(log);
        let reporting = |operation: &'static str| -> ImportErrorReporter {
            let report = report.clone();
            Rc::new(move |error, cx| report(operation, &error, cx))
        };
        let logging = |operation: &'static str| {
            let log = log.clone();
            move |error: BridgeError| log(operation, &error)
        };
        let alert: ShowWordedError = Rc::new(alert);
        let order = sort_preferences.import_order().unwrap_or_else(|error| {
            let error = BridgeError::config(error.to_string());
            report("Read the import sort", &error, cx);
            BridgeImportListOrder::NewestFirst
        });
        let list = handle.import_list();
        let selection_bugs = bug_reporter.clone();
        let import_selection = cx.new(|_| {
            ImportSelection::new(
                list.clone(),
                unanswered.clone(),
                reporting("Read the import selection"),
                strings,
                alert,
                logging("Cancel an import selection read"),
                selection_bugs,
            )
        });
        let (import_list, import_rows) = ImportListSlot::new(
            list,
            import_store.clone(),
            ui_store,
            import_selection.clone(),
            sort_preferences,
            order,
            unanswered.clone(),
            reporting("Read the import list"),
            logging("Cancel an import list read"),
            cx,
        );
        let queries = handle.candidate_queries();
        let candidate_report = reporting("Read the selected folder");
        let import_selection_observation = cx.new(|_| {
            ImportSelectionObservation::new(
                queries,
                unanswered.clone(),
                move |error, cx| candidate_report(error, cx),
                logging("Cancel a selected folder read"),
            )
        });
        let queries = handle.invalid_candidate_queries();
        let invalid_report = reporting("Read the selected folder");
        let invalid_selection_observation = cx.new(|_| {
            InvalidCandidateSelectionObservation::new(
                queries,
                unanswered.clone(),
                move |error, cx| invalid_report(error, cx),
                logging("Cancel a selected folder read"),
            )
        });
        cx.new(|cx| {
            let selected = follow_selected_row(
                &import_selection,
                import_selection_observation.clone(),
                invalid_selection_observation.clone(),
                cx,
            );
            Self {
                handle,
                unanswered,
                import_store,
                output_store,
                outbox_store,
                download_store,
                subsonic_store,
                kept_library_store,
                bug_reporter,
                report,
                log,
                import_list,
                import_rows,
                import_selection,
                import_selection_observation,
                invalid_selection_observation,
                selected: Some(selected),
                started: false,
                reads: Vec::new(),
                feeds: None,
            }
        })
    }

    /// The import sidebar's paged list, and the rows it shows.
    pub fn import_list(&self) -> (&Entity<ImportListSlot>, &Entity<ImportRows>) {
        (&self.import_list, &self.import_rows)
    }

    /// The exports and saves on their way.
    pub fn output_store(&self) -> &Entity<OutputStore> {
        &self.output_store
    }

    /// The Subsonic server's settings and status.
    pub fn subsonic_store(&self) -> &Entity<SubsonicStore> {
        &self.subsonic_store
    }

    /// Whether this computer keeps the library, and how it serves it.
    pub fn kept_library_store(&self) -> &Entity<KeptLibraryStore> {
        &self.kept_library_store
    }

    pub fn import_store(&self) -> &Entity<ImportStore> {
        &self.import_store
    }

    /// The import list's selection.
    pub fn import_selection(&self) -> &Entity<ImportSelection> {
        &self.import_selection
    }

    pub fn import_selection_observation(&self) -> &Entity<ImportSelectionObservation> {
        &self.import_selection_observation
    }

    pub fn invalid_selection_observation(&self) -> &Entity<InvalidCandidateSelectionObservation> {
        &self.invalid_selection_observation
    }

    /// Start each read and feed, and load the import list.
    pub fn start(&mut self, cx: &mut Context<Self>) {
        assert!(!self.started, "The desktop subscriptions start once");
        self.started = true;
        let sources = self.handle.desktop_sources();
        self.feeds = Some(self.start_feeds(&sources, cx));
        let failures = (self.report.clone(), self.log.clone());
        let unanswered = &self.unanswered;
        self.reads = vec![
            read(
                sources.folder_scans,
                unanswered,
                "Read folder scans",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(scans) = answer {
                        this.import_store
                            .update(cx, |store, cx| store.apply_folder_scans(scans, cx));
                    }
                },
            ),
            read(
                sources.scanning_folders,
                unanswered,
                "Read scanning folders",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(folders) = answer {
                        this.import_store
                            .update(cx, |store, cx| store.apply_scanning_folders(folders, cx));
                    }
                },
            ),
            read(
                sources.subsonic,
                unanswered,
                "Follow Subsonic status",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(view) = answer {
                        this.subsonic_store.update(cx, |store, cx| store.apply(view, cx));
                    }
                },
            ),
            read(
                sources.kept_library,
                unanswered,
                "Follow the library that this computer keeps",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(kept) = answer {
                        this.kept_library_store.update(cx, |store, cx| store.apply(kept, cx));
                    }
                },
            ),
            read(
                sources.import_counts,
                unanswered,
                "Read import counts",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(counts) = answer {
                        this.import_store
                            .update(cx, |store, cx| store.apply_import_counts(counts, cx));
                    }
                },
            ),
        ];
        self.import_list.update(cx, ImportListSlot::show);
    }

    /// The fast streams core writes.
    fn start_feeds(
        &self,
        sources: &DesktopSources<H::Transfers, H::ImportPercents, H::TrackSaveShares>,
        cx: &App,
    ) -> Feeds {
        let reporting = |operation: &'static str| {
            let report = self.report.clone();
            move |error: BridgeError, cx: &mut App| report(operation, &error, cx)
        };
        let reporter = &self.bug_reporter;
        let import = self.import_store.read(cx);
        let output = self.output_store.read(cx);
        let outbox = self.outbox_store.read(cx);
        let download = self.download_store.read(cx);
        Feeds {
            _import_percents: import.import_percents().fed(
                sources.import_percents.clone(),
                reporter.clone(),
                reporting("Read import progress"),
                cx,
            ),
            _scan_shares: import.scan_shares().fed_folder_scans(
                sources.scan_shares.clone(),
                reporter.clone(),
                reporting("Read folder scan progress"),
                cx,
            ),
            _scan_counts: import.scan_counts().fed(
                sources.scan_counts.clone(),
                reporter.clone(),
                reporting("Read folder scan counts"),
                cx,
            ),
            _export_percents: output.percents().fed(
                sources.export_percents.clone(),
                reporter.clone(),
                reporting("Read export progress"),
                cx,
            ),
            _track_save_shares: output.track_saves().fed_shares(
                sources.track_save_shares.clone(),
                reporting("Read save progress"),
                cx,
            ),
            _upload_file_shares: outbox.file_shares().fed(
                sources.upload_file_shares.clone(),
                reporter.clone(),
                reporting("Read upload progress"),
                cx,
            ),
            _pin_file_shares: download.file_shares().fed(
                sources.pin_file_shares.clone(),
                reporter.clone(),
                reporting("Read download progress"),
                cx,
            ),
            _move_releases: download.move_to_this_device_transfers().fed(
                sources.move_releases.clone(),
                reporter.clone(),
                reporting("Read move progress"),
                cx,
            ),
            _move_file_shares: download.move_file_shares().fed(
                sources.move_file_shares.clone(),
                reporter.clone(),
                reporting("Read move progress"),
                cx,
            ),
        }
    }

    /// Stop each read and feed. The ends are of the reads, which closing the library waits for.
    pub fn stop(&mut self, cx: &mut Context<Self>) -> Vec<SubscriptionEnd> {
        drop(self.feeds.take());
        drop(self.selected.take());
        let mut ends: Vec<SubscriptionEnd> =
            self.reads.iter_mut().map(ScreenSubscription::stop).collect();
        ends.extend(self.import_list.update(cx, ImportListSlot::suspend));
        ends.extend(
            self.import_selection_observation.update(cx, |observation, _| observation.close()),
        );
        ends.extend(
            self.invalid_selection_observation.update(cx, |observation, _| observation.close()),
        );
        ends
    }
}
