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

        private struct DownloadReads {
            var counts: BridgeDownloadCounts?
            var rows: [BridgeDownloadOp]
            var countsReaders: [FakeDownloadCounts] = []
            var listCountReaders: [FakeTransfersListCount] = []
            var windowReaders: [FakeTransfersListView] = []
        }

        /// What queueing a pin fails with, when a test sets it.
        public let pinError = Recorded<BridgeError?>(nil)
        /// The releases core refuses to move to the cloud, and why, when a
        /// test sets it; the others move.
        public let uploadFailure = Recorded<BridgeUploadBatchFailure?>(nil)
        /// The streams the app last opened of the values of each file it
        /// uploads or downloads to keep, and of each release and file moving to
        /// this device, which a test feeds.
        public let uploadFileShares =
            Recorded<FakeTransfersFastValueStream?>(nil)
        public let pinFileShares = Recorded<FakeTransfersFastValueStream?>(nil)
        public let movingReleases = Recorded<FakeTransfersFastValueStream?>(nil)
        /// The streams the app last opened of each release's upload and of all
        /// the files being sent together, which a test feeds.
        public let outboxReleases = Recorded<FakeTransfersFastValueStream?>(nil)
        public let outboxTotal = Recorded<FakeTransfersFastValueStream?>(nil)
        public let movingFiles = Recorded<FakeTransfersFastValueStream?>(nil)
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
        #endif
        private let storageChanged: @Sendable (String) -> Void
        private let line: OwedAnswers
        private let releases:
            [BridgePhoneReleaseFilter: [BridgePhoneReleaseRow]]
        private let downloads: Recorded<DownloadReads>
        private let suggestedNames: [String: String]
        /// The desktop Storage Manager's reads.
        private let storage: FakeStorageManager

        public init(
            line: OwedAnswers,
            fixture: Fixture,
            storageChanged: @escaping @Sendable (String) -> Void
        ) {
            self.storageChanged = storageChanged
            self.line = line
            releases = fixture.releases
            suggestedNames = fixture.suggestedNames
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

        /// The queue's new rows, from the test, and the new list count if its size changed.
        public func oweDownloadRows(_ rows: [BridgeDownloadOp]) {
            downloads.change { state in
                let list = BridgeTransfersListRows.downloads(rows: rows)
                if rows.count != state.rows.count {
                    for read in state.listCountReaders {
                        read.owe(list.countValue)
                    }
                }
                state.rows = rows
                for read in state.windowReaders { read.oweRows(list) }
            }
        }

        public override func subscribeListView(
            list: BridgeTransfersList,
            first: UInt64,
            last: UInt64
        ) -> TransfersListViewSubscription {
            line.record(
                "transfers.subscribeListView",
                "\(list), \(first), \(last)"
            )
            switch list {
            case .downloads:
                return downloads.change { state in
                    let read = FakeTransfersListView(
                        line: line,
                        arguments: .of("\(list)"),
                        rows: .downloads(rows: state.rows),
                        first: first,
                        last: last
                    )
                    state.windowReaders.append(read)
                    return read
                }
            case .phoneReleases(let filter):
                return FakeTransfersListView(
                    line: line,
                    arguments: .of("\(list)"),
                    rows: releaseRows(filter),
                    first: first,
                    last: last
                )
            case .storage(let sort, let filter, let search):
                return storage.listView(
                    sort: sort,
                    filter: filter,
                    search: search,
                    first: first,
                    last: last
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
                return FakeTransfersListCount(
                    line: line,
                    arguments: .of("\(list)"),
                    answer: .success(releaseRows(filter).countValue)
                )
            case .storage(_, let filter, let search):
                return storage.listCount(filter: filter, search: search)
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
            return storage.selection(filter: filter, search: search)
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
            try await line.call("storageIds", "\(filter), \(search)") {
                storage.ids(filter: filter, search: search)
            }
        }

        public override func storageIdsBetween(
            sort: BridgeStorageSort,
            filter: BridgeStorageFilter,
            search: String,
            from: String,
            to: String
        ) async throws -> [String] {
            try await line.call(
                "storageIdsBetween",
                "\(sort), \(filter), \(search), \(from), \(to)"
            ) {
                try storage.ids(
                    sort: sort,
                    filter: filter,
                    search: search,
                    from: from,
                    to: to
                )
            }
        }

        #if os(macOS)
            public override func storageReleaseBeside(
                sort: BridgeStorageSort,
                filter: BridgeStorageFilter,
                search: String,
                releaseIds: [String],
                top: UInt64,
                upward: Bool
            ) async throws -> BridgeStorageListRelease? {
                try await line.call(
                    "storageReleaseBeside",
                    "\(sort), \(filter), \(search), \(releaseIds), \(top), \(upward)"
                ) {
                    storage.releaseBeside(
                        releaseIds,
                        in: storage.ids(
                            sort: sort,
                            filter: filter,
                            search: search
                        ),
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
                try await line.call(
                    "storageExtendBeside",
                    "\(sort), \(filter), \(search), \(releaseIds), \(anchor ?? "no anchor"), \(top), \(upward)"
                ) {
                    storage.extendBeside(
                        releaseIds,
                        in: storage.ids(
                            sort: sort,
                            filter: filter,
                            search: search
                        ),
                        anchor: anchor,
                        top: top,
                        upward: upward
                    )
                }
            }
        #endif

        private func releaseRows(_ filter: BridgePhoneReleaseFilter)
            -> BridgeTransfersListRows
        {
            guard let rows = releases[filter] else {
                preconditionFailure(
                    "the fake core has no phone release rows for \(filter)"
                )
            }
            return .phoneReleases(rows: rows)
        }

        public override func setDownloadsPaused(paused: Bool) async throws {
            try await line.write("setDownloadsPaused", String(paused)) {}
        }

        public override func retryDownloads() async throws {
            try await line.write("retryDownloads") {}
        }

        public override func retryDownload(releaseId: String) async throws {
            try await line.write("retryDownload", releaseId) {
                storageChanged(releaseId)
            }
        }

        public override func cancelDownload(releaseId: String) async throws {
            try await line.write("cancelDownload", releaseId) {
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
            try await line.write(
                "uploadReleases",
                String(reflecting: releaseIds)
            ) {
                let failure = uploadFailure.value
                let moved = releaseIds.filter {
                    failure?.releaseIds.contains($0) != true
                }
                for id in moved { storageChanged(id) }
                let receipt = BridgeUploadReceipt(releaseIds: moved)
                guard let failure else { return .complete(receipt: receipt) }
                return .partial(
                    receipt: moved.isEmpty ? nil : receipt,
                    failure: failure
                )
            }
        }

        public override func unpinReleases(releaseIds: [String]) async throws {
            try await line.write(
                "unpinReleases",
                String(reflecting: releaseIds)
            ) {
                for id in releaseIds { storageChanged(id) }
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
            .streams(
                releases: stream(into: movingReleases),
                files: stream(into: movingFiles)
            )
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

            /// Core's Storage inspector of the release `id` names changes to
            /// `inspector`.
            public func deliverStorageInspector(
                _ inspector: BridgeStorageInspector,
                of id: String
            ) {
                storage.deliverInspector(inspector, of: id)
            }

            /// Core's Storage upload queue changes to `queue`.
            public func deliverStorageUploadQueue(
                _ queue: BridgeUploadQueueRun?
            ) {
                storage.deliverUploadQueue(queue)
            }

            /// Core's Storage download queue changes to `queue`.
            public func deliverStorageDownloadQueue(
                _ queue: BridgeReleaseQueueRun?
            ) {
                storage.deliverDownloadQueue(queue)
            }

            /// Fails the Storage list's count reads with `failure`, or has
            /// them answer again where it is nil. An open read answers so only
            /// from the next `changeStorageList`.
            public func failStorageListCount(_ failure: BridgeError?) {
                storage.failListCount(failure)
            }

            /// A write to the library: each count read of the Storage list
            /// answers again.
            public func changeStorageList() {
                storage.changeList()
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

            public override func moveReleasesToThisDevice(
                releaseIds: [String],
                folder: Data
            ) async throws {
                let destination = URL(
                    filePathBytes: folder,
                    isDirectory: false
                )
                try await line.write(
                    "moveReleasesToThisDevice",
                    "\(releaseIds), \(destination.path)"
                ) {
                    for id in releaseIds { storageChanged(id) }
                }
            }

            public override func enqueueExport(
                releaseId: String,
                targetDir: Data
            ) async throws {
                let folder = URL(filePathBytes: targetDir, isDirectory: false)
                try await line.write(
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
                try await line.write(
                    "enqueueReleaseSave",
                    "\(releaseId), \(folder.path), \(presetId)"
                ) {
                    storageChanged(releaseId)
                }
            }

            public override func setOutputsPaused(paused: Bool) async throws {
                try await line.write("setOutputsPaused", "\(paused)") {}
            }

            public override func cancelOutput(releaseId: String) async throws {
                try await line.write("cancelOutput", releaseId) {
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
                try await line.call("saveTrackSuggestedName", trackId) {
                    if let error = suggestedNameError.value { throw error }
                    guard let name = suggestedNames[trackId] else {
                        throw line.fail(
                            "The test supplied no suggested name for \(trackId)."
                        )
                    }
                    return name
                }
            }
        #endif

        public override func feedOutboxTransfers() -> BridgeOutboxFeeds {
            .streams(
                releases: stream(into: outboxReleases),
                total: stream(into: outboxTotal)
            )
        }
    }
// swiftlint:enable type_body_length
#endif
