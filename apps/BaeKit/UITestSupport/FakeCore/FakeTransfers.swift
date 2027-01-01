#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    // One override for each call of the bridge's transfers object.
    // swiftlint:disable type_body_length
    /// The test's transfer lists and counts, with writes recorded in the line.
    public final class FakeTransfers: BridgeTransfers, @unchecked Sendable {
        public struct Fixture: Sendable {
            let downloads: [BridgeDownloadOp]
            let downloadCounts: BridgeDownloadCounts?
            let releases: [BridgePhoneReleaseFilter: [BridgePhoneReleaseRow]]
            /// The filename stem a track's Save as… suggests, by track id.
            let suggestedNames: [String: String]
            /// What the desktop Storage Manager shows.
            let storage: FakeStorageFixture

            public init(
                downloads: [BridgeDownloadOp] = [],
                downloadCounts: BridgeDownloadCounts? = nil,
                releases: [BridgePhoneReleaseFilter: [BridgePhoneReleaseRow]] =
                    [:],
                suggestedNames: [String: String] = [:],
                storage: FakeStorageFixture = .init()
            ) {
                self.downloads = downloads
                self.downloadCounts = downloadCounts
                self.releases = releases
                self.suggestedNames = suggestedNames
                self.storage = storage
            }
        }

        /// The two streams of one `feedOutboxTransfers`: each release's
        /// upload, and all the files being sent together.
        public struct OutboxStreams: Sendable {
            public let releases: FakeTransfersFastValueStream
            public let total: FakeTransfersFastValueStream
        }

        /// The two streams of one `feedMoveToThisDeviceTransfers`: each
        /// release and each file moving to this device.
        public struct MoveToThisDeviceStreams: Sendable {
            public let releases: FakeTransfersFastValueStream
            public let files: FakeTransfersFastValueStream
        }

        private struct DownloadReads {
            var counts: BridgeDownloadCounts?
            var rows: [BridgeDownloadOp]
            var countsReaders: [FakeDownloadCounts] = []
            var listCountReaders: [FakeTransfersListCount] = []
            var windowReaders: [FakeTransfersListView] = []
        }

        private struct ReleaseReads {
            var rows: [BridgePhoneReleaseFilter: [BridgePhoneReleaseRow]]
            var listCountReaders:
                [(BridgePhoneReleaseFilter, FakeTransfersListCount)] = []
            var windowReaders:
                [(BridgePhoneReleaseFilter, FakeTransfersListView)] = []

            func list(_ filter: BridgePhoneReleaseFilter)
                -> BridgeTransfersListRows
            {
                guard let rows = rows[filter] else {
                    preconditionFailure(
                        "the fake core has no phone release rows for \(filter)"
                    )
                }
                return .phoneReleases(rows: rows)
            }
        }

        /// What queueing a pin fails with, when a test sets it.
        public let pinError = Recorded<BridgeError?>(nil)
        #if os(macOS)
            /// What `originalPlace` answers.
            private let shownPlace = Recorded<Data?>(nil)
        #endif
        /// The releases core refuses to move to the cloud, and why, when a
        /// test sets it; the others move.
        public let uploadRefusals = Recorded<[BridgeRefusedUpload]>([])
        /// Whether each release a command names stopped offering its action
        /// before core's write, so the command runs on none, when a test sets
        /// it.
        public let storageActionsRunOnNothing = Recorded(false)
        /// The streams the app last opened of the values of each file it
        /// uploads or downloads to keep, and of what moves to this device,
        /// which a test feeds.
        public let uploadFileShares =
            Recorded<FakeTransfersFastValueStream?>(nil)
        public let pinFileShares = Recorded<FakeTransfersFastValueStream?>(nil)
        public let movingToThisDevice =
            Recorded<MoveToThisDeviceStreams?>(nil)
        /// The streams the app last opened of the uploads, which a test feeds.
        public let outbox = Recorded<OutboxStreams?>(nil)
        #if os(macOS)
            /// What saving a track fails with, when a test sets it.
            public let saveTrackError = Recorded<BridgeError?>(nil)
            /// What reading a track's suggested name fails with, when a test
            /// sets it.
            public let suggestedNameError = Recorded<BridgeError?>(nil)
            /// The stream the app last opened of each export's percent, which a
            /// test feeds.
            public let exportPercents =
                Recorded<FakeTransfersFastValueStream?>(nil)
            /// The stream the app last opened of each running track save's
            /// share, which a test feeds.
            public let trackSaveShares = Recorded<FakeShareStream?>(nil)
        #endif
        private let storageChanged: @Sendable (String) -> Void
        private let line: OwedAnswers
        private let releases: Recorded<ReleaseReads>
        private let downloads: Recorded<DownloadReads>
        /// The file name core suggests for each track, by id.
        public let suggestedNames: Recorded<[String: String]>
        /// The desktop Storage Manager's reads, whose values a test changes.
        public let storage: FakeStorageManager

        public init(
            line: OwedAnswers,
            fixture: Fixture,
            storageChanged: @escaping @Sendable (String) -> Void
        ) {
            self.storageChanged = storageChanged
            self.line = line
            releases = Recorded(ReleaseReads(rows: fixture.releases))
            suggestedNames = Recorded(fixture.suggestedNames)
            storage = FakeStorageManager(line: line, fixture: fixture.storage)
            downloads = Recorded(
                DownloadReads(
                    counts: fixture.downloadCounts,
                    rows: fixture.downloads
                )
            )
            super.init(noHandle: BridgeTransfers.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        public override func feedDownloadTransfers() -> TransfersFastValueStream
        {
            FakeTransfersFastValueStream(line: line)
        }

        public override func subscribeDownloadCounts()
            -> DownloadCountsSubscription
        {
            line.record("subscribeDownloadCounts")
            let read = FakeDownloadCounts(line: line)
            downloads.change { state in
                if let counts = state.counts { read.values.owe(counts) }
                state.countsReaders.append(read)
            }
            return read
        }

        /// A fresh result of the queue counts query, for both current and later reads.
        public func oweDownloadCounts(_ value: BridgeDownloadCounts) {
            downloads.change { state in
                state.counts = value
                for read in state.countsReaders { read.values.owe(value) }
            }
        }

        /// Hands each open read of the queue counts `value`, once it asks.
        public func deliverDownloadCounts(_ value: BridgeDownloadCounts) {
            downloads.change { state in
                state.counts = value
                for read in state.countsReaders { read.values.deliver(value) }
            }
        }

        /// The queue's new rows, from the test, and the new list count if its size changed.
        public func oweDownloadRows(_ rows: [BridgeDownloadOp]) {
            downloads.change { state in
                let sizeChanged = rows.count != state.rows.count
                state.rows = rows
                Self.owe(
                    .downloads(rows: rows),
                    counts: sizeChanged ? state.listCountReaders : [],
                    windows: state.windowReaders
                )
            }
        }

        /// The new rows of the releases under `filter`, from the test, and the
        /// new list count if their size changed.
        public func owePhoneReleaseRows(
            _ rows: [BridgePhoneReleaseRow],
            filter: BridgePhoneReleaseFilter
        ) {
            releases.change { state in
                let sizeChanged = rows.count != state.rows[filter]?.count
                state.rows[filter] = rows
                Self.owe(
                    state.list(filter),
                    counts: sizeChanged
                        ? state.listCountReaders.filter { $0.0 == filter }
                            .map(\.1)
                        : [],
                    windows: state.windowReaders.filter { $0.0 == filter }
                        .map(\.1)
                )
            }
        }

        /// Owes the new rows of `list` to the reads of its window, and its
        /// count to the reads in `counts`.
        private static func owe(
            _ list: BridgeTransfersListRows,
            counts: [FakeTransfersListCount],
            windows: [FakeTransfersListView]
        ) {
            for read in counts { read.owe(list.countValue) }
            for read in windows { read.oweRows(list) }
        }

        public override func subscribeListView(
            list: BridgeTransfersList,
            rows: BridgeRowsOnScreen
        ) -> TransfersListViewSubscription {
            line.record(
                "transfers.subscribeListView",
                "\(list), \(rows.recorded)"
            )
            switch list {
            case .downloads:
                return downloads.change { state in
                    let read = FakeTransfersListView(
                        line: line,
                        arguments: .of("\(list)"),
                        rows: .downloads(rows: state.rows),
                        shown: rows
                    )
                    state.windowReaders.append(read)
                    return read
                }
            case .phoneReleases(let filter):
                return releases.change { state in
                    let read = FakeTransfersListView(
                        line: line,
                        arguments: .of("\(list)"),
                        rows: state.list(filter),
                        shown: rows
                    )
                    state.windowReaders.append((filter, read))
                    return read
                }
            case .storage(let sort, let filter, let search):
                return storage.list.listView(
                    sort: sort,
                    filter: filter,
                    search: search,
                    rows: rows
                )
            }
        }

        public override func subscribeListCount(list: BridgeTransfersList)
            -> TransfersListCountSubscription
        {
            line.record("transfers.subscribeListCount", "\(list)")
            switch list {
            case .downloads:
                return downloads.change { state in
                    let rows = BridgeTransfersListRows.downloads(
                        rows: state.rows
                    )
                    let read = FakeTransfersListCount(
                        line: line,
                        arguments: .of("\(list)"),
                        answer: .success(rows.countValue)
                    )
                    state.listCountReaders.append(read)
                    return read
                }
            case .phoneReleases(let filter):
                return releases.change { state in
                    let read = FakeTransfersListCount(
                        line: line,
                        arguments: .of("\(list)"),
                        answer: .success(state.list(filter).countValue)
                    )
                    state.listCountReaders.append((filter, read))
                    return read
                }
            case .storage(_, let filter, let search):
                return storage.list.listCount(filter: filter, search: search)
            }
        }

        public override func subscribeStorageSelection(
            filter: BridgeStorageFilter,
            search: String
        ) -> StorageSelectionSubscription {
            line.record(
                "transfers.subscribeStorageSelection",
                "\(filter), \(search)"
            )
            return storage.list.selection(filter: filter, search: search)
        }

        public override func subscribeStorageUploadQueue()
            -> StorageUploadQueueSubscription
        {
            line.record("transfers.subscribeStorageUploadQueue")
            return storage.uploadQueue()
        }

        public override func subscribeStorageDownloadQueue()
            -> StorageDownloadQueueSubscription
        {
            line.record("transfers.subscribeStorageDownloadQueue")
            return storage.downloadQueue()
        }

        public override func subscribeStorageOutputQueue()
            -> StorageOutputQueueSubscription
        {
            line.record("transfers.subscribeStorageOutputQueue")
            return storage.outputQueue()
        }

        public override func storageIds(
            filter: BridgeStorageFilter,
            search: String
        ) async throws -> [String] {
            try await line.cancellableCall("storageIds", "\(filter), \(search)")
            {
                storage.list.ids(filter: filter, search: search)
            }
        }

        public override func storageIdsBetween(
            sort: BridgeStorageSort,
            filter: BridgeStorageFilter,
            search: String,
            from: String,
            to: String
        ) async throws -> [String] {
            try await line.cancellableCall(
                "storageIdsBetween",
                "\(sort), \(filter), \(search), \(from), \(to)"
            ) {
                try storage.list.ids(
                    sort: sort,
                    filter: filter,
                    search: search,
                    from: from,
                    to: to
                )
            }
        }

        #if os(macOS)
            /// What `originalPlace` answers.
            public func setOriginalPlace(_ place: Data?) {
                shownPlace.change { $0 = place }
            }

            public override func originalPlace(
                releaseId: String,
                fileName: String
            ) async throws -> Data? {
                try await line.cancellableCall(
                    "originalPlace",
                    "\(releaseId) \(fileName)"
                ) { shownPlace.value }
            }

            public override func storageReleaseBeside(
                sort: BridgeStorageSort,
                filter: BridgeStorageFilter,
                search: String,
                releaseIds: [String],
                top: UInt64,
                upward: Bool
            ) async throws -> BridgeStorageListRelease? {
                let ids = storage.list.ids(
                    sort: sort,
                    filter: filter,
                    search: search
                )
                return try await line.cancellableCall(
                    "storageReleaseBeside",
                    "\(sort), \(filter), \(search), \(releaseIds), \(top), \(upward)"
                ) {
                    storage.list.releaseBeside(
                        releaseIds,
                        in: ids,
                        top: top,
                        upward: upward
                    )
                }
            }

            public override func storageExtendBeside(
                sort: BridgeStorageSort,
                filter: BridgeStorageFilter,
                search: String,
                releaseIds: [String],
                anchor: String?,
                top: UInt64,
                upward: Bool
            ) async throws -> BridgeStorageListExtension? {
                let ids = storage.list.ids(
                    sort: sort,
                    filter: filter,
                    search: search
                )
                return try await line.cancellableCall(
                    "storageExtendBeside",
                    "\(sort), \(filter), \(search), \(releaseIds), \(anchor ?? "no anchor"), \(top), \(upward)"
                ) {
                    storage.list.extendBeside(
                        releaseIds,
                        in: ids,
                        anchor: anchor,
                        top: top,
                        upward: upward
                    )
                }
            }
        #endif

        public override func setDownloadsPaused(paused: Bool) async throws {
            try await line.cancellableWrite(
                "setDownloadsPaused",
                String(paused)
            ) {}
        }

        public override func retryDownloads() async throws {
            try await line.cancellableWrite("retryDownloads") {}
        }

        public override func retryDownload(releaseId: String) async throws {
            try await line.cancellableWrite("retryDownload", releaseId) {
                storageChanged(releaseId)
            }
        }

        public override func cancelDownload(releaseId: String) async throws {
            try await line.cancellableWrite("cancelDownload", releaseId) {
                storageChanged(releaseId)
            }
        }

        public override func queuePinReleases(releaseIds: [String]) async throws
        {
            try await line.cancellableWrite(
                "queuePinReleases",
                String(reflecting: releaseIds)
            ) {
                if let error = pinError.value { throw error }
                for id in releaseIds { storageChanged(id) }
            }
        }

        public override func uploadReleases(releaseIds: [String]) async throws
            -> BridgeUploadReleasesOutcome
        {
            try await line.cancellableWrite(
                "uploadReleases",
                String(reflecting: releaseIds)
            ) {
                if storageActionsRunOnNothing.value {
                    return BridgeUploadReleasesOutcome(
                        releaseIds: [],
                        refusals: []
                    )
                }
                let refusals = uploadRefusals.value
                let refused = Set(refusals.map(\.releaseId))
                let moved = releaseIds.filter { !refused.contains($0) }
                for id in moved { storageChanged(id) }
                return BridgeUploadReleasesOutcome(
                    releaseIds: moved,
                    refusals: refusals
                )
            }
        }

        public override func unpinReleases(releaseIds: [String]) async throws
            -> [String]
        {
            try await line.cancellableWrite(
                "unpinReleases",
                String(reflecting: releaseIds)
            ) {
                if storageActionsRunOnNothing.value { return [] }
                for id in releaseIds { storageChanged(id) }
                return releaseIds
            }
        }

        public override func feedUploadFileShares() -> TransfersFastValueStream
        {
            stream(into: uploadFileShares)
        }

        public override func feedPinFileShares() -> TransfersFastValueStream {
            stream(into: pinFileShares)
        }

        public override func feedMoveToThisDeviceTransfers()
            -> BridgeMoveToThisDeviceFeeds
        {
            let streams = MoveToThisDeviceStreams(
                releases: FakeTransfersFastValueStream(line: line),
                files: FakeTransfersFastValueStream(line: line)
            )
            movingToThisDevice.change { $0 = streams }
            return .streams(releases: streams.releases, files: streams.files)
        }

        private func stream(
            into opened: Recorded<FakeTransfersFastValueStream?>
        ) -> FakeTransfersFastValueStream {
            let stream = FakeTransfersFastValueStream(line: line)
            opened.change { $0 = stream }
            return stream
        }

        #if os(macOS)
            public override func subscribeStorageInspector()
                -> StorageInspectorSubscription
            {
                line.record("transfers.subscribeStorageInspector")
                return storage.inspector()
            }

            public override func subscribeStorageFile()
                -> StorageFileSubscription
            {
                line.record("transfers.subscribeStorageFile")
                return storage.file()
            }

            public override func feedExportPercents()
                -> TransfersFastValueStream
            {
                stream(into: exportPercents)
            }

            public override func feedTrackSaveShares() -> ShareStream {
                let stream = FakeShareStream(line: line)
                trackSaveShares.change { $0 = stream }
                return stream
            }

            public override func moveReleasesToThisDevice(
                releaseIds: [String],
                folder: Data
            ) async throws -> [String] {
                let destination = URL(
                    filePathBytes: folder,
                    isDirectory: false
                )
                return try await line.cancellableWrite(
                    "moveReleasesToThisDevice",
                    "\(releaseIds), \(destination.path)"
                ) {
                    if storageActionsRunOnNothing.value { return [] }
                    for id in releaseIds { storageChanged(id) }
                    return releaseIds
                }
            }

            public override func enqueueExport(
                releaseId: String,
                targetDir: Data
            ) async throws {
                let folder = URL(filePathBytes: targetDir, isDirectory: false)
                try await line.cancellableWrite(
                    "enqueueExport",
                    "\(releaseId), \(folder.path)"
                ) {
                    storageChanged(releaseId)
                }
            }

            public override func enqueueReleaseSave(
                releaseId: String,
                targetDir: Data,
                presetId: String
            ) async throws {
                let folder = URL(filePathBytes: targetDir, isDirectory: false)
                try await line.cancellableWrite(
                    "enqueueReleaseSave",
                    "\(releaseId), \(folder.path), \(presetId)"
                ) {
                    storageChanged(releaseId)
                }
            }

            public override func setOutputsPaused(paused: Bool) async throws {
                try await line.cancellableWrite("setOutputsPaused", "\(paused)")
                {}
            }

            public override func cancelOutput(releaseId: String) async throws {
                try await line.cancellableWrite("cancelOutput", releaseId) {
                    storageChanged(releaseId)
                }
            }

            public override func saveTrack(
                trackId: String,
                outputPath: Data,
                presetId: String
            ) async throws {
                try await line.cancellableWrite("saveTrack", trackId) {
                    if let error = saveTrackError.value { throw error }
                }
            }

            public override func saveTrackSuggestedName(trackId: String)
                async throws -> String
            {
                try await line.cancellableCall(
                    "saveTrackSuggestedName",
                    trackId
                ) {
                    if let error = suggestedNameError.value { throw error }
                    guard let name = suggestedNames.value[trackId] else {
                        throw line.fail(
                            "The test supplied no suggested name for \(trackId)."
                        )
                    }
                    return name
                }
            }
        #endif

        public override func feedOutboxTransfers() -> BridgeOutboxFeeds {
            let streams = OutboxStreams(
                releases: FakeTransfersFastValueStream(line: line),
                total: FakeTransfersFastValueStream(line: line)
            )
            outbox.change { $0 = streams }
            return .streams(releases: streams.releases, total: streams.total)
        }
    }
// swiftlint:enable type_body_length
#endif
