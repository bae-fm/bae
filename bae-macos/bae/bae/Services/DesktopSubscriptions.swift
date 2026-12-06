import BaeKit
import Foundation
import OSLog

private let logger = Logger.bae("DesktopSubscriptions")

/// How the reads behind the selected import candidate are opened: the head,
/// and one read for each part of the draft. Each opens a query whose key
/// changes as the selection changes.
struct ImportCandidateQueries {
    let head: () -> KeyedDetailQuery<BridgeImportCandidateHead, Data>
    let summary: () -> KeyedDetailQuery<BridgeCandidateDraftSummary, Data>
    let albumArtists: () -> KeyedDetailQuery<BridgeArtistField, Data>
    let tracks: () -> KeyedDetailQuery<BridgeCandidateTracks, Data>
    let files: () -> KeyedDetailQuery<BridgeCandidateUnplayedFiles, Data>
    let images: () -> KeyedDetailQuery<BridgeCandidateImages, Data>
    let filedAlbum: () -> KeyedDetailQuery<BridgeDraftAlbum, Data>
    let leftOut: () -> KeyedDetailQuery<BridgeLeftOutAudio, Data>

    /// The queries over `appHandle`'s subscriptions.
    init(appHandle: AppHandle) {
        head = Self.query(
            appHandle.subscribeImportCandidateHead,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        summary = Self.query(
            appHandle.subscribeImportCandidateSummary,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        albumArtists = Self.query(
            appHandle.subscribeImportCandidateAlbumArtists,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        tracks = Self.query(
            appHandle.subscribeImportCandidateTracks,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        files = Self.query(
            appHandle.subscribeImportCandidateFiles,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        images = Self.query(
            appHandle.subscribeImportCandidateImages,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        filedAlbum = Self.query(
            appHandle.subscribeImportCandidateFiledAlbum,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        leftOut = Self.query(
            appHandle.subscribeImportCandidateLeftOut,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
    }

    /// A query that opens `open`'s subscription when it runs, sets its key
    /// through `setId` and turns each value into a delivery.
    fileprivate static func query<Source: PulledSubscription, Part: Sendable>(
        _ open: @escaping () -> Source,
        setId: @escaping @Sendable (Source, Data) throws -> Void,
        delivery:
            @escaping @Sendable (Source.Value) -> KeyedDetailDelivery<
                Part, Data
            >
    ) -> () -> KeyedDetailQuery<Part, Data> {
        {
            let subscription = open()
            return KeyedDetailQuery(
                setId: { try setId(subscription, $0) },
                values: PulledValues(subscription, delivery)
            )
        }
    }

    init(
        head: @escaping () -> KeyedDetailQuery<BridgeImportCandidateHead, Data>,
        summary:
            @escaping () -> KeyedDetailQuery<BridgeCandidateDraftSummary, Data>,
        albumArtists:
            @escaping () -> KeyedDetailQuery<BridgeArtistField, Data>,
        tracks: @escaping () -> KeyedDetailQuery<BridgeCandidateTracks, Data>,
        files:
            @escaping () -> KeyedDetailQuery<BridgeCandidateUnplayedFiles, Data>,
        images: @escaping () -> KeyedDetailQuery<BridgeCandidateImages, Data>,
        filedAlbum: @escaping () -> KeyedDetailQuery<BridgeDraftAlbum, Data>,
        leftOut: @escaping () -> KeyedDetailQuery<BridgeLeftOutAudio, Data>
    ) {
        self.head = head
        self.summary = summary
        self.albumArtists = albumArtists
        self.tracks = tracks
        self.files = files
        self.images = images
        self.filedAlbum = filedAlbum
        self.leftOut = leftOut
    }
}

/// The reads behind the one selected import candidate, whose key changes on
/// the same live queries as the selection changes: where the candidate stands
/// (its head) and, for each thing the pane shows of what it files under, a
/// read of its own. Several selected candidates, or none, read nothing here:
/// the pane that shows when the person selects several candidates reads core's
/// selection summary instead.
///
/// The pane shows a newly selected candidate whole: the observation holds the
/// first value of each read until every one has returned a value for the key,
/// hands the store them together, and after that hands each read's values on
/// as they come.
@MainActor
final class ImportSelectionObservation {
    private let queries: ImportCandidateQueries
    private let importStore: ImportStore
    private let uiStore: UiStore
    private var readers: Readers?
    private var phase = Phase.nothing

    /// The readers of the candidate selected now, which show the same key
    /// together.
    @MainActor
    private struct Readers {
        let head: KeyedDetailReader<BridgeImportCandidateHead, Data>
        let summary: KeyedDetailReader<BridgeCandidateDraftSummary, Data>
        let albumArtists: KeyedDetailReader<BridgeArtistField, Data>
        let tracks: KeyedDetailReader<BridgeCandidateTracks, Data>
        let files: KeyedDetailReader<BridgeCandidateUnplayedFiles, Data>
        let images: KeyedDetailReader<BridgeCandidateImages, Data>
        let filedAlbum: KeyedDetailReader<BridgeDraftAlbum, Data>
        let leftOut: KeyedDetailReader<BridgeLeftOutAudio, Data>

        var id: Data? { head.id }

        func show(_ key: Data) {
            head.show(key)
            summary.show(key)
            albumArtists.show(key)
            tracks.show(key)
            files.show(key)
            images.show(key)
            filedAlbum.show(key)
            leftOut.show(key)
        }

        func close() {
            head.close()
            summary.close()
            albumArtists.close()
            tracks.close()
            files.close()
            images.close()
            filedAlbum.close()
            leftOut.close()
        }
    }

    /// The parts of a draft, each of which has a read.
    private enum Part: CaseIterable {
        case summary, albumArtists, tracks, files, images, filedAlbum, leftOut
    }

    /// What the reads of the selected key have returned so far: the head, and
    /// the draft with each part that has returned its first value, which a
    /// part the candidate holds none of answers with no value.
    private struct FirstValues {
        var head: BridgeImportCandidateHead?
        var draft = CandidateDraft()
        var returned: Set<Part> = []

        var isWhole: Bool {
            head != nil && returned.count == Part.allCases.count
        }
    }

    /// Where the selected candidate stands in reaching the store.
    private enum Phase {
        case nothing
        /// The key's reads have returned in part.
        case arriving(key: Data, first: FirstValues)
        /// The store shows the key's whole candidate.
        case shown(key: Data)
    }

    init(
        queries: ImportCandidateQueries,
        importStore: ImportStore,
        uiStore: UiStore
    ) {
        self.queries = queries
        self.importStore = importStore
        self.uiStore = uiStore
    }

    convenience init(
        appHandle: AppHandle,
        importStore: ImportStore,
        uiStore: UiStore
    ) {
        self.init(
            queries: ImportCandidateQueries(appHandle: appHandle),
            importStore: importStore,
            uiStore: uiStore
        )
    }

    /// Read `single`, the one selected candidate, or nothing.
    func selectionChanged(single: Data?) {
        guard single != readers?.id else { return }
        guard let single else {
            phase = .nothing
            importStore.clearShownCandidate()
            readers?.close()
            readers = nil
            return
        }
        if case .shown(let previous) = phase {
            importStore.setAsideCandidate(forKey: previous)
        }
        phase = .arriving(key: single, first: FirstValues())
        let readers = readers ?? makeReaders()
        self.readers = readers
        readers.show(single)
    }

    private func makeReaders() -> Readers {
        Readers(
            head: makeReader(open: queries.head) { [weak self] key, head in
                self?.deliver(head: head, key: key)
            },
            summary: makeReader(open: queries.summary) {
                [weak self] key, value in
                self?.deliver(.summary, \.summary, value: value, key: key)
            },
            albumArtists: makeReader(open: queries.albumArtists) {
                [weak self] key, value in
                self?
                    .deliver(
                        .albumArtists,
                        \.albumArtists,
                        value: value,
                        key: key
                    )
            },
            tracks: makeReader(open: queries.tracks) { [weak self] key, value in
                self?.deliver(.tracks, \.tracks, value: value, key: key)
            },
            files: makeReader(open: queries.files) { [weak self] key, value in
                self?.deliver(.files, \.files, value: value, key: key)
            },
            images: makeReader(open: queries.images) { [weak self] key, value in
                self?.deliver(.images, \.images, value: value, key: key)
            },
            filedAlbum: makeReader(open: queries.filedAlbum) {
                [weak self] key, value in
                self?.deliver(.filedAlbum, \.filedAlbum, value: value, key: key)
            },
            leftOut: makeReader(open: queries.leftOut) {
                [weak self] key, value in
                self?.deliver(.leftOut, \.leftOut, value: value, key: key)
            }
        )
    }

    private func makeReader<Value: Sendable>(
        open: @escaping () -> KeyedDetailQuery<Value, Data>,
        onValue: @escaping @MainActor (Data, Value?) -> Void
    ) -> KeyedDetailReader<Value, Data> {
        KeyedDetailReader(
            open: open,
            onValue: onValue,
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
        switch phase {
        case .shown(key):
            importStore.applyCandidateHead(key: key, head: head)
        case .arriving(key, var first):
            first.head = head
            phase = .arriving(key: key, first: first)
            showIfWhole(key: key)
        case .arriving, .shown, .nothing:
            break
        }
    }

    private func deliver<Value>(
        _ part: Part,
        _ path: WritableKeyPath<CandidateDraft, Value?>,
        value: Value?,
        key: Data
    ) {
        switch phase {
        case .shown(key):
            importStore.applyCandidateDraft(key: key, part: path, value: value)
        case .arriving(key, var first):
            first.draft[keyPath: path] = value
            first.returned.insert(part)
            phase = .arriving(key: key, first: first)
            showIfWhole(key: key)
        case .arriving, .shown, .nothing:
            break
        }
    }

    /// Hand the store the candidate once every read has returned a value for
    /// it; until then keep the first values that have come.
    private func showIfWhole(key: Data) {
        guard case .arriving(key, let first) = phase, first.isWhole,
            let head = first.head
        else { return }
        importStore.showCandidate(key: key, head: head, draft: first.draft)
        phase = .shown(key: key)
    }
}

/// How the reads behind the selected folder that failed validation are
/// opened: its head, its images and its other files. Each opens a query whose
/// key changes as the selection changes.
struct InvalidCandidateQueries {
    let head: () -> KeyedDetailQuery<BridgeInvalidCandidate, Data>
    let images: () -> KeyedDetailQuery<BridgeCandidateImages, Data>
    let files: () -> KeyedDetailQuery<BridgeInvalidCandidateFiles, Data>

    /// The queries over `appHandle`'s subscriptions.
    init(appHandle: AppHandle) {
        head = ImportCandidateQueries.query(
            appHandle.subscribeInvalidCandidateHead,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        images = ImportCandidateQueries.query(
            appHandle.subscribeInvalidCandidateImages,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
        files = ImportCandidateQueries.query(
            appHandle.subscribeInvalidCandidateFiles,
            setId: { try $0.setId(id: $1) },
            delivery: { KeyedDetailDelivery(id: $0.id, value: $0.value) }
        )
    }

    init(
        head: @escaping () -> KeyedDetailQuery<BridgeInvalidCandidate, Data>,
        images: @escaping () -> KeyedDetailQuery<BridgeCandidateImages, Data>,
        files:
            @escaping () -> KeyedDetailQuery<BridgeInvalidCandidateFiles, Data>
    ) {
        self.head = head
        self.images = images
        self.files = files
    }
}

/// The reads behind the one selected folder that failed validation, whose key
/// changes on the same live queries as the selection changes: the folder's
/// head, its images and its other files, a read of its own for each. Any
/// other selection reads nothing here.
///
/// The pane shows a newly selected folder whole: the observation holds the
/// first value of each read until all three have returned a value for the
/// key, hands the store them together, and after that hands each read's values
/// on as they come.
@MainActor
final class InvalidCandidateSelectionObservation {
    private let queries: InvalidCandidateQueries
    private let importStore: ImportStore
    private let uiStore: UiStore
    private let bugReporter: any BridgeBugReporter
    private var readers: Readers?
    private var phase = Phase.nothing

    /// The readers of the folder selected now, which show the same key
    /// together.
    @MainActor
    private struct Readers {
        let head: KeyedDetailReader<BridgeInvalidCandidate, Data>
        let images: KeyedDetailReader<BridgeCandidateImages, Data>
        let files: KeyedDetailReader<BridgeInvalidCandidateFiles, Data>

        var id: Data? { head.id }

        func show(_ key: Data) {
            head.show(key)
            images.show(key)
            files.show(key)
        }

        func close() {
            head.close()
            images.close()
            files.close()
        }
    }

    /// What a read of the selected key has returned so far: nothing yet, or
    /// its first answer, which is no value for a folder with none of what the
    /// read returns.
    private enum Arrival<Value> {
        case pending
        case returned(Value?)

        var value: Value? {
            if case .returned(let value) = self { return value }
            return nil
        }

        var hasReturned: Bool {
            if case .returned = self { return true }
            return false
        }
    }

    /// What the reads of the selected key have returned so far.
    private struct FirstValues {
        var head: BridgeInvalidCandidate?
        var images = Arrival<BridgeCandidateImages>.pending
        var files = Arrival<BridgeInvalidCandidateFiles>.pending

        var isWhole: Bool {
            head != nil && images.hasReturned && files.hasReturned
        }
    }

    /// Where the selected folder stands in reaching the store.
    private enum Phase {
        case nothing
        /// The key's reads have returned in part.
        case arriving(key: Data, first: FirstValues)
        /// The store shows the key's whole folder.
        case shown(key: Data)
    }

    init(
        queries: InvalidCandidateQueries,
        importStore: ImportStore,
        uiStore: UiStore,
        bugReporter: any BridgeBugReporter
    ) {
        self.queries = queries
        self.importStore = importStore
        self.uiStore = uiStore
        self.bugReporter = bugReporter
    }

    convenience init(
        appHandle: AppHandle,
        importStore: ImportStore,
        uiStore: UiStore,
        bugReporter: any BridgeBugReporter
    ) {
        self.init(
            queries: InvalidCandidateQueries(appHandle: appHandle),
            importStore: importStore,
            uiStore: uiStore,
            bugReporter: bugReporter
        )
    }

    /// Read `key`, the one selected folder that failed validation, or
    /// nothing.
    func selectionChanged(key: Data?) {
        guard key != readers?.id else { return }
        guard let key else {
            phase = .nothing
            importStore.clearShownInvalidCandidate()
            readers?.close()
            readers = nil
            return
        }
        if case .shown(let previous) = phase {
            importStore.setAsideInvalidCandidate(forKey: previous)
        }
        phase = .arriving(key: key, first: FirstValues())
        let readers = readers ?? makeReaders()
        self.readers = readers
        readers.show(key)
    }

    private func makeReaders() -> Readers {
        Readers(
            head: makeReader(open: queries.head) { [weak self] key, head in
                self?.deliverHead(head, key: key)
            },
            images: makeReader(open: queries.images) {
                [weak self] key, images in
                self?.deliverImages(images, key: key)
            },
            files: makeReader(open: queries.files) { [weak self] key, files in
                self?.deliverFiles(files, key: key)
            }
        )
    }

    private func makeReader<Value: Sendable>(
        open: @escaping () -> KeyedDetailQuery<Value, Data>,
        onValue: @escaping @MainActor (Data, Value?) -> Void
    ) -> KeyedDetailReader<Value, Data> {
        KeyedDetailReader(
            open: open,
            onValue: onValue,
            onError: { [weak self] _, error in
                self?.uiStore.showError(error)
            }
        )
    }

    /// A key whose folder no longer fails has no head; the selection then
    /// reads it as the candidate it became, and the pane draws nothing here.
    /// The folder shown stays as it was for when it fails again.
    private func deliverHead(_ head: BridgeInvalidCandidate?, key: Data) {
        guard let head else { return }
        switch phase {
        case .shown(key):
            if !importStore.applyInvalid(key: key, part: \.head, value: head) {
                reportNotShown("head", key: key)
            }
        case .arriving(key, var first):
            first.head = head
            phase = .arriving(key: key, first: first)
            showIfWhole(key: key)
        case .arriving, .shown, .nothing:
            break
        }
    }

    private func deliverImages(_ images: BridgeCandidateImages?, key: Data) {
        switch phase {
        case .shown(key):
            if !importStore.applyInvalid(
                key: key,
                part: \.imageRead,
                value: images
            ) {
                reportNotShown("images", key: key)
            }
        case .arriving(key, var first):
            first.images = .returned(images)
            phase = .arriving(key: key, first: first)
            showIfWhole(key: key)
        case .arriving, .shown, .nothing:
            break
        }
    }

    private func deliverFiles(_ files: BridgeInvalidCandidateFiles?, key: Data)
    {
        switch phase {
        case .shown(key):
            if !importStore.applyInvalid(
                key: key,
                part: \.fileRead,
                value: files
            ) {
                reportNotShown("files", key: key)
            }
        case .arriving(key, var first):
            first.files = .returned(files)
            phase = .arriving(key: key, first: first)
            showIfWhole(key: key)
        case .arriving, .shown, .nothing:
            break
        }
    }

    /// A value arrived for a folder this observation shows and the store does
    /// not: the observation's phase and the store disagree. Report it to the
    /// crash reporter as a bug and log it; the pane keeps drawing what it
    /// draws.
    private func reportNotShown(_ part: String, key: Data) {
        let detail =
            "The \(part) of the broken folder at \(key.count) key bytes arrived while the store shows no such folder"
        logger.error("\(detail)")
        bugReporter.report(
            operation: "InvalidCandidateSelectionObservation.deliver",
            detail: detail
        )
    }

    /// Hand the store the folder once all three reads have returned a value
    /// for it; until then keep the first values that have come.
    private func showIfWhole(key: Data) {
        guard case .arriving(key, let first) = phase, first.isWhole,
            let head = first.head
        else { return }
        importStore.showInvalidCandidate(
            key: key,
            folder: InvalidFolder(
                head: head,
                imageRead: first.images.value,
                fileRead: first.files.value
            )
        )
        phase = .shown(key: key)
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
            uiStore: uiStore,
            bugReporter: bugReporter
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
