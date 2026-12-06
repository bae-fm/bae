import BaeKit
import Foundation

/// The two reads behind the one selected import candidate, whose key changes
/// on the same live queries as the selection changes: where the candidate
/// stands (its head) and what it files under (its draft). Several selected
/// candidates, or none, read nothing here: the pane that shows when the person
/// selects several candidates reads core's selection summary instead.
///
/// The pane shows a newly selected candidate whole: the observation holds the
/// first value of each read until both have returned one for the key, hands
/// the store the two together, and after that hands each read's values on as
/// they come.
@MainActor
final class ImportSelectionObservation {
    private let openHead:
        () -> KeyedDetailQuery<BridgeImportCandidateHead, Data>
    private let openDraft:
        () -> KeyedDetailQuery<BridgeCandidateDraftPane, Data>
    private let importStore: ImportStore
    private let uiStore: UiStore
    private var headReader: KeyedDetailReader<BridgeImportCandidateHead, Data>?
    private var draftReader: KeyedDetailReader<BridgeCandidateDraftPane, Data>?
    /// The key the store shows a whole candidate for, once both reads of it
    /// have returned.
    private var shown: Data?
    /// The first values of the candidate selected now, while a read of it has
    /// yet to return.
    private var arriving = FirstValues()

    /// The first value each read returned for the key selected now.
    private struct FirstValues {
        var head: BridgeImportCandidateHead?
        var draft: BridgeCandidateDraftPane?
        /// Whether the draft read has returned, which a candidate with no
        /// draft answers with no value.
        var draftReturned = false
    }

    init(
        openHead:
            @escaping () -> KeyedDetailQuery<BridgeImportCandidateHead, Data>,
        openDraft:
            @escaping () -> KeyedDetailQuery<BridgeCandidateDraftPane, Data>,
        importStore: ImportStore,
        uiStore: UiStore
    ) {
        self.openHead = openHead
        self.openDraft = openDraft
        self.importStore = importStore
        self.uiStore = uiStore
    }

    convenience init(
        appHandle: AppHandle,
        importStore: ImportStore,
        uiStore: UiStore
    ) {
        self.init(
            openHead: {
                let subscription = appHandle.subscribeImportCandidateHead()
                return KeyedDetailQuery(
                    setId: { try subscription.setId(id: $0) },
                    values: PulledValues(subscription) {
                        KeyedDetailDelivery(id: $0.id, value: $0.value)
                    }
                )
            },
            openDraft: {
                let subscription = appHandle.subscribeImportCandidateDraft()
                return KeyedDetailQuery(
                    setId: { try subscription.setId(id: $0) },
                    values: PulledValues(subscription) {
                        KeyedDetailDelivery(id: $0.id, value: $0.value)
                    }
                )
            },
            importStore: importStore,
            uiStore: uiStore
        )
    }

    /// Read `single`, the one selected candidate, or nothing.
    func selectionChanged(single: Data?) {
        guard single != headReader?.id else { return }
        shown = nil
        arriving = FirstValues()
        guard let single else {
            importStore.selectedCandidates.removeAll()
            headReader?.close()
            draftReader?.close()
            headReader = nil
            draftReader = nil
            return
        }
        let head = headReader ?? makeHeadReader()
        let draft = draftReader ?? makeDraftReader()
        headReader = head
        draftReader = draft
        head.show(single)
        draft.show(single)
    }

    private func makeHeadReader() -> KeyedDetailReader<
        BridgeImportCandidateHead, Data
    > {
        KeyedDetailReader(
            open: openHead,
            onValue: { [weak self] key, head in
                self?.deliver(head: head, key: key)
            },
            onError: { [weak self] _, error in
                self?.uiStore.showError(error)
            }
        )
    }

    private func makeDraftReader() -> KeyedDetailReader<
        BridgeCandidateDraftPane, Data
    > {
        KeyedDetailReader(
            open: openDraft,
            onValue: { [weak self] key, draft in
                self?.deliver(draft: draft, key: key)
            },
            onError: { [weak self] _, error in
                self?.uiStore.showError(error)
            }
        )
    }

    private func deliver(head: BridgeImportCandidateHead?, key: Data) {
        guard let head else {
            // The key names no scanned folder any more: a pick made on it has
            // nothing left to claim, and core took it out of the selection in
            // the write that removed it.
            importStore.cancelMetadataApplication(forKey: key)
            return
        }
        if shown == key {
            importStore.applyCandidateHead(key: key, head: head)
        }
        else {
            arriving.head = head
            showIfWhole(key: key)
        }
    }

    private func deliver(draft: BridgeCandidateDraftPane?, key: Data) {
        if shown == key {
            importStore.applyCandidateDraft(key: key, draft: draft)
        }
        else {
            arriving.draft = draft
            arriving.draftReturned = true
            showIfWhole(key: key)
        }
    }

    /// Hand the store the candidate once both reads have returned a value
    /// for it.
    private func showIfWhole(key: Data) {
        guard let head = arriving.head, arriving.draftReturned else { return }
        importStore.showCandidate(key: key, head: head, draft: arriving.draft)
        shown = key
        arriving = FirstValues()
    }
}

/// The read behind the one selected folder that failed validation, whose key
/// changes on the same live query as the selection changes. Any other selection
/// reads nothing here.
@MainActor
final class InvalidCandidateSelectionObservation {
    private let open: () -> KeyedDetailQuery<BridgeInvalidCandidateDetail, Data>
    private let importStore: ImportStore
    private let uiStore: UiStore
    private var reader: KeyedDetailReader<BridgeInvalidCandidateDetail, Data>?

    init(
        open:
            @escaping () -> KeyedDetailQuery<BridgeInvalidCandidateDetail, Data>,
        importStore: ImportStore,
        uiStore: UiStore
    ) {
        self.open = open
        self.importStore = importStore
        self.uiStore = uiStore
    }

    convenience init(
        appHandle: AppHandle,
        importStore: ImportStore,
        uiStore: UiStore
    ) {
        self.init(
            open: {
                let subscription = appHandle.subscribeInvalidCandidate()
                return KeyedDetailQuery(
                    setId: { try subscription.setId(id: $0) },
                    values: PulledValues(subscription) {
                        KeyedDetailDelivery(id: $0.id, value: $0.value)
                    }
                )
            },
            importStore: importStore,
            uiStore: uiStore
        )
    }

    /// Read `key`, the one selected folder that failed validation, or
    /// nothing.
    func selectionChanged(key: Data?) {
        guard key != reader?.id else { return }
        if let previous = reader?.id {
            importStore.selectedInvalidCandidates.removeValue(forKey: previous)
        }
        guard let key else {
            reader?.close()
            reader = nil
            return
        }
        let reader =
            reader
            ?? KeyedDetailReader(
                open: open,
                onValue: { [weak self] key, detail in
                    // A key whose folder no longer fails reads nothing; the
                    // selection then reads it as the candidate it became.
                    self?.importStore.selectedInvalidCandidates[key] = detail
                },
                onError: { [weak self] _, error in
                    self?.uiStore.showError(error)
                }
            )
        self.reader = reader
        reader.show(key)
    }
}

@MainActor
final class DesktopSubscriptions {
    /// The import sidebar's paged list, installed in the view environment.
    let importList: ImportListSlot

    private let appHandle: AppHandle
    private let importStore: ImportStore
    private let outputStore: OutputStore
    private let outboxStore: OutboxStore
    private let downloadStore: DownloadStore
    private let subsonicStore: SubsonicStore
    private let uiStore: UiStore
    private let bugReporter: any BridgeBugReporter
    /// The import list's selection, installed in the view environment.
    let importSelection: ImportSelection
    /// The import counts' pulls, which stop when this is dropped.
    private var importCounts: ScreenSubscription<ImportCountsSubscription>?
    private var folderScans: ScreenSubscription<FolderScansSubscription>?
    private var scanningFolders:
        ScreenSubscription<ScanningFoldersSubscription>?
    private var subsonic: ScreenSubscription<SubsonicSubscription>?
    /// The fast streams' feeds, which stop with these subscriptions.
    private var feeds: [LatestFeed] = []

    init(
        appHandle: AppHandle,
        importStore: ImportStore,
        outputStore: OutputStore,
        outboxStore: OutboxStore,
        downloadStore: DownloadStore,
        subsonicStore: SubsonicStore,
        uiStore: UiStore,
        bugReporter: any BridgeBugReporter
    ) {
        self.appHandle = appHandle
        self.importStore = importStore
        self.outputStore = outputStore
        self.outboxStore = outboxStore
        self.downloadStore = downloadStore
        self.subsonicStore = subsonicStore
        self.uiStore = uiStore
        self.bugReporter = bugReporter
        // The list's selection sink is the observations' one owner: it lives
        // as long as the list slot that calls it.
        let selectionObservation = ImportSelectionObservation(
            appHandle: appHandle,
            importStore: importStore,
            uiStore: uiStore
        )
        let invalidSelectionObservation = InvalidCandidateSelectionObservation(
            appHandle: appHandle,
            importStore: importStore,
            uiStore: uiStore
        )
        let list = appHandle.importList()
        let importSelection = ImportSelection(
            operations: .live(list: list, bugReporter: bugReporter)
        )
        self.importSelection = importSelection
        let applySelection = Self.selectionSink(
            importSelection: importSelection,
            observations: (selectionObservation, invalidSelectionObservation)
        )
        // A watched folder that could not be read. Wired before anything can
        // deliver the folder scans, and fed from their live query rather than
        // a transient event, so a scan that failed while the app was still
        // starting up is raised on the first delivery instead of being
        // published to nobody.
        importStore.onScanFailure = Self.scanFailureAlert(on: uiStore)
        importList = ImportListSlot(
            importStore: importStore,
            uiStore: uiStore,
            selection: importSelection,
            onSelection: applySelection,
            makeHandle: { ImportListHandle(list: list) }
        )
    }

    /// Where the list's selection goes with each of its values: the
    /// selection the panes read, and the read behind the one selected row.
    private static func selectionSink(
        importSelection: ImportSelection,
        observations: (
            ImportSelectionObservation, InvalidCandidateSelectionObservation
        )
    ) -> @MainActor @Sendable (BridgeSelectionSummary) -> Void {
        { summary in
            importSelection.apply(summary)
            observations.0.selectionChanged(
                single: summary.single?.candidateKey
            )
            observations.1.selectionChanged(
                key: summary.single?.invalidCandidateKey
            )
        }
    }

    /// Raise a watched folder that could not be read, or that is not watched
    /// for changes, on the app's alert, with the untranslated fault, or the
    /// words for why the folder is not watched, as its detail.
    private static func scanFailureAlert(
        on uiStore: UiStore
    ) -> (BridgeFolderScanAlert) -> Void {
        { [uiStore] alert in
            let name = alert.folder.name
            let error: DisplayError =
                switch alert.problem {
                case .failed(let error):
                    DisplayError(
                        line: localizedCoreString(
                            "ui.import.folder.scan_failed",
                            name
                        ),
                        detail: error
                    )
                case .notWatched(let reason):
                    DisplayError(
                        line: localizedCoreString(
                            "ui.import.folder.not_watched",
                            name
                        ),
                        detail: reason.words(folder: name)
                    )
                }
            uiStore.showError(error)
        }
    }

    /// The fast streams core writes.
    private func startFeeds() {
        feeds =
            [
                outputStore.percents.feed(
                    from: appHandle,
                    bugReporter: bugReporter
                ),
                outboxStore.fileShares.feedUploads(
                    from: appHandle,
                    bugReporter: bugReporter
                ),
                downloadStore.fileShares.feedPins(
                    from: appHandle,
                    bugReporter: bugReporter
                ),
                importStore.previewPosition.feed(
                    from: appHandle,
                    bugReporter: bugReporter
                ),
                importStore.importPercents.feed(
                    from: appHandle,
                    bugReporter: bugReporter
                ),
            ]
            + downloadStore.feedMovesToThisDevice(
                from: appHandle,
                bugReporter: bugReporter
            )
    }

    func start() {
        precondition(folderScans == nil)
        startFeeds()
        let scans = appHandle.subscribeFolderScans()
        importStore.setRaisedScanAlerts = { raised in
            try scans.setRaised(raised: raised)
        }
        folderScans = ScreenSubscription(
            scans,
            onValue: { [importStore] scans in
                importStore.applyFolderScans(scans)
            },
            onError: { [uiStore] error in uiStore.showError(error) }
        )
        scanningFolders = ScreenSubscription(
            appHandle.subscribeScanningFolders(),
            onValue: { [importStore] folders in
                importStore.applyScanningFolders(folders)
            },
            onError: { [uiStore] error in uiStore.showError(error) }
        )
        subsonic = ScreenSubscription(
            appHandle.subscribeSubsonic(),
            onValue: { [subsonicStore] view in
                subsonicStore.apply(view)
            },
            onError: { [uiStore] error in uiStore.showError(error) }
        )
        importCounts = ScreenSubscription(
            appHandle.subscribeImportCounts(),
            onValue: { [importStore] counts in
                importStore.applyImportCounts(counts)
            },
            onError: { [uiStore] error in uiStore.showError(error) }
        )
        importList.startLoad()
    }
}
