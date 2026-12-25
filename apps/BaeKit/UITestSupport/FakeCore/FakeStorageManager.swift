#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What core answers the desktop Storage Manager: the releases its list
    /// shows, what its inspector shows for each release and what its upload
    /// queue holds. Its export queue holds no file.
    public struct FakeStorageFixture: Sendable {
        let rows: [BridgeStorageRow]
        /// The upload queue's value; `nil` while the queue holds no file.
        public var uploadQueue: BridgeUploadQueueRun?

        #if os(macOS)
            /// The inspector's value for a release, by release id.
            let inspectors: [String: BridgeStorageInspector]
            /// The details of a file, by file id; the file details know no
            /// other file.
            let files: [String: BridgeFile]

            public init(
                rows: [BridgeStorageRow] = [],
                inspectors: [String: BridgeStorageInspector] = [:],
                files: [String: BridgeFile] = [:]
            ) {
                self.rows = rows
                self.inspectors = inspectors
                self.files = files
            }
        #else
            public init(rows: [BridgeStorageRow] = []) {
                self.rows = rows
            }
        #endif
    }

    /// The desktop Storage Manager's reads over a fixture, whose inspector
    /// values a test can change (`deliverInspector`). The list filters as core's does: Local keeps the
    /// releases not yet in the cloud, Cloud the others, and the filter text
    /// keeps the releases whose album title or artist contains it, ignoring
    /// case. The list sorts by album title, file count, size and when it was
    /// added; a sort by another column fails the test.
    public final class FakeStorageManager: Sendable {
        private let line: OwedAnswers
        private let fixture: FakeStorageFixture
        private let uploadQueueReads = CallLog<FakeStorageUploadQueueRead>()
        /// The releases the library holds now.
        private let currentRows: Recorded<[BridgeStorageRow]>
        private let listReads = CallLog<ListRead>()
        private let selectionReads = CallLog<FakeStorageSelectionRead>()
        /// The upload queue's value now.
        private let currentUploadQueue: Recorded<BridgeUploadQueueRun?>
        private let downloadQueueReads = CallLog<FakeStorageDownloadQueueRead>()
        /// The download queue's value now.
        private let currentDownloadQueue = Recorded<BridgeReleaseQueueRun?>(
            nil
        )
        /// Each count read of the list, with what it counts.
        private let countReads = CallLog<CountRead>()
        /// What the list's count reads fail with, when a test sets it.
        private let countFailure = Recorded<BridgeError?>(nil)
        #if os(macOS)
            private let inspectorReads = CallLog<FakeStorageInspectorRead>()
            /// The inspector values that have changed since the fixture.
            private let changedInspectors =
                Recorded<[String: BridgeStorageInspector]>([:])
        #endif

        init(line: OwedAnswers, fixture: FakeStorageFixture) {
            self.line = line
            self.fixture = fixture
            currentRows = Recorded(fixture.rows)
            currentUploadQueue = Recorded(fixture.uploadQueue)
        }

        // MARK: The list

        /// A window of the list the app opened, with what it reads.
        private struct ListRead: Sendable {
            let sort: BridgeStorageSort
            let filter: BridgeStorageFilter
            let search: String
            let view: FakeTransfersListView
        }

        #if os(macOS)
            /// The library's releases change to `rows`: each open read of the
            /// list owes its new answer.
            public func deliverRows(_ rows: [BridgeStorageRow]) {
                currentRows.change { $0 = rows }
                for read in listReads.all {
                    read.view.oweRows(
                        .storage(
                            rows: shown(read.sort, read.filter, read.search)
                        )
                    )
                }
                changeList()
                for read in selectionReads.all { read.listChanged() }
            }
        #endif

        func listView(
            sort: BridgeStorageSort,
            filter: BridgeStorageFilter,
            search: String,
            first: UInt64,
            last: UInt64
        ) -> FakeTransfersListView {
            let view = FakeTransfersListView(
                line: line,
                arguments: .of("storage \(sort) \(filter) \(search)"),
                rows: .storage(rows: shown(sort, filter, search)),
                first: first,
                last: last
            )
            listReads.record(
                ListRead(
                    sort: sort,
                    filter: filter,
                    search: search,
                    view: view
                )
            )
            return view
        }

        func listCount(
            filter: BridgeStorageFilter,
            search: String
        ) -> FakeTransfersListCount {
            let read = FakeTransfersListCount(
                line: line,
                arguments: .of("storage \(filter) \(search)"),
                answer: countAnswer(filter, search)
            )
            countReads.record(
                CountRead(read: read, filter: filter, search: search)
            )
            return read
        }

        /// The list's count reads fail with `failure`, or answer the count
        /// again where it is nil. An open read answers so only from the next
        /// `changeList`.
        public func failListCount(_ failure: BridgeError?) {
            countFailure.change { $0 = failure }
        }

        /// A write to the library: each count read of the list answers again.
        public func changeList() {
            for counted in countReads.all {
                counted.read.owe(countAnswer(counted.filter, counted.search))
            }
        }

        private func countAnswer(
            _ filter: BridgeStorageFilter,
            _ search: String
        ) -> Result<BridgeTransfersListCount, any Error> {
            if let failure = countFailure.value { return .failure(failure) }
            return .success(countValue(filter, search))
        }

        private func countValue(
            _ filter: BridgeStorageFilter,
            _ search: String
        ) -> BridgeTransfersListCount {
            let rows = shown(Self.byTitle, filter, search)
            return BridgeTransfersListCount(
                rows: UInt64(rows.count),
                items: UInt64(rows.count),
                extra: .storage(
                    totalSize: rows.reduce(0) { $0 + $1.release.totalSize },
                    searching: !search.isEmpty
                )
            )
        }

        private static let byTitle = BridgeStorageSort(
            field: .albumTitle,
            direction: .ascending
        )

        private func shown(
            _ sort: BridgeStorageSort,
            _ filter: BridgeStorageFilter,
            _ search: String
        ) -> [BridgeStorageRow] {
            let needle = search.lowercased()
            return currentRows.value
                .filter { row in
                    Self.admits(filter, row)
                        && (needle.isEmpty
                            || Self.words(of: row).contains(needle))
                }
                .sorted { Self.precedes($0, $1, sort) }
        }

        func ids(filter: BridgeStorageFilter, search: String) -> [String] {
            shown(Self.byTitle, filter, search).map(\.id)
        }

        func ids(
            sort: BridgeStorageSort,
            filter: BridgeStorageFilter,
            search: String,
            from: String,
            to: String
        ) throws -> [String] {
            let ids = ids(sort: sort, filter: filter, search: search)
            guard let start = ids.firstIndex(of: from),
                let end = ids.firstIndex(of: to)
            else {
                throw line.fail(
                    "The Storage Manager list holds no range from \(from) to \(to)."
                )
            }
            return Array(ids[min(start, end)...max(start, end)])
        }

        func ids(
            sort: BridgeStorageSort,
            filter: BridgeStorageFilter,
            search: String
        ) -> [String] {
            shown(sort, filter, search).map(\.id)
        }

        #if os(macOS)
            /// The release `releaseBeside` picks, with the releases of `ids` from
            /// `anchor` to it, and the one of `releaseIds` outside them.
            func extendBeside(
                _ releaseIds: [String],
                in ids: [String],
                anchor: String?,
                top: UInt64,
                upward: Bool
            ) -> BridgeStorageListExtension? {
                guard
                    let release = releaseBeside(
                        releaseIds,
                        in: ids,
                        top: top,
                        upward: upward
                    )
                else { return nil }
                let reached = Int(release.position)
                let held = anchor.flatMap { ids.firstIndex(of: $0) }
                let start = held ?? reached
                let range = Array(
                    ids[min(start, reached)...max(start, reached)]
                )
                let cursor =
                    releaseIds.count == 1 && held != nil
                    ? releaseIds.first { ids.contains($0) } : nil
                return BridgeStorageListExtension(
                    release: release,
                    range: range,
                    left: cursor.flatMap { range.contains($0) ? nil : $0 }
                )
            }

            /// The release of `ids` past the last of `releaseIds`, or before the
            /// first of them going up, and that one when `ids` end there; the
            /// release at `top` when `ids` hold none of them.
            func releaseBeside(
                _ releaseIds: [String],
                in ids: [String],
                top: UInt64,
                upward: Bool
            ) -> BridgeStorageListRelease? {
                let held = releaseIds.compactMap { ids.firstIndex(of: $0) }
                let position: Int?
                if let first = held.min(), let last = held.max() {
                    position =
                        upward
                        ? max(first - 1, 0) : min(last + 1, ids.count - 1)
                }
                else {
                    position = Int(top) < ids.count ? Int(top) : nil
                }
                return position.map {
                    BridgeStorageListRelease(
                        releaseId: ids[$0],
                        position: UInt64($0)
                    )
                }
            }
        #endif

        // MARK: The selection

        func selection(
            filter: BridgeStorageFilter,
            search: String
        ) -> FakeStorageSelectionRead {
            let read = FakeStorageSelectionRead(line: line) { asked in
                self.answer(for: asked, filter, search)
            }
            selectionReads.record(read)
            return read
        }

        /// Core's answer for `asked`: the releases the list holds among
        /// them, and the actions every one of them allows.
        private func answer(
            for asked: [String],
            _ filter: BridgeStorageFilter,
            _ search: String
        ) -> BridgeStorageSelection {
            let held = shown(Self.byTitle, filter, search)
                .filter { asked.contains($0.id) }
                .sorted { $0.id < $1.id }
            guard let first = held.first else {
                return BridgeStorageSelection(asked: asked, held: nil)
            }
            let actions = first.release.storageActions.filter { action in
                held.allSatisfy { $0.release.storageActions.contains(action) }
            }
            return BridgeStorageSelection(
                asked: asked,
                held: BridgeHeldStorageSelection(
                    releaseIds: held.map(\.id),
                    releaseCount: Int64(held.count),
                    sole: held.count == 1
                        ? BridgeStorageSoleRelease(
                            releaseId: first.id,
                            albumTitle: first.album.title
                        ) : nil,
                    actions: actions,
                    cancelOnly: held.contains { $0.cancelOnly }
                )
            )
        }

    }

    extension FakeStorageManager {
        // MARK: The queues

        func uploadQueue() -> FakeStorageUploadQueueRead {
            let read = FakeStorageUploadQueueRead(
                line: line,
                value: currentUploadQueue.value
            )
            uploadQueueReads.record(read)
            return read
        }

        #if os(macOS)
            /// Core's upload queue changes to `queue`.
            public func deliverUploadQueue(_ queue: BridgeUploadQueueRun?) {
                currentUploadQueue.change { $0 = queue }
                for read in uploadQueueReads.all { read.changed(to: queue) }
            }
        #endif

        func downloadQueue() -> FakeStorageDownloadQueueRead {
            let read = FakeStorageDownloadQueueRead(
                line: line,
                value: currentDownloadQueue.value
            )
            downloadQueueReads.record(read)
            return read
        }

        #if os(macOS)
            /// Core's download queue changes to `queue`.
            public func deliverDownloadQueue(_ queue: BridgeReleaseQueueRun?) {
                currentDownloadQueue.change { $0 = queue }
                for read in downloadQueueReads.all { read.changed(to: queue) }
            }
        #endif

        func outputQueue() -> FakeStorageOutputQueueRead {
            FakeStorageOutputQueueRead(line: line)
        }

        // MARK: The inspector

        #if os(macOS)
            func inspector() -> FakeStorageInspectorRead {
                let read = FakeStorageInspectorRead(line: line) { id in
                    self.changedInspectors.value[id]
                        ?? self.fixture.inspectors[id]
                }
                inspectorReads.record(read)
                return read
            }

            /// Core's inspector of the release `id` names changes to
            /// `inspector`.
            public func deliverInspector(
                _ inspector: BridgeStorageInspector,
                of id: String
            ) {
                changedInspectors.change { $0[id] = inspector }
                for read in inspectorReads.all { read.changed(id: id) }
            }

            func file() -> FakeStorageFileRead {
                FakeStorageFileRead(line: line, files: fixture.files)
            }
        #endif
    }

    /// A count read of the list, with the filter and search text it counts.
    private struct CountRead: Sendable {
        let read: FakeTransfersListCount
        let filter: BridgeStorageFilter
        let search: String
    }

    extension FakeStorageManager {
        /// Whether `filter` keeps `row`: a release that is not in the cloud
        /// yet (on one device, uploading or failing to move there) is
        /// local, any other is in the cloud.
        fileprivate static func admits(
            _ filter: BridgeStorageFilter,
            _ row: BridgeStorageRow
        ) -> Bool {
            let local: Bool
            switch row.status {
            case .onOneDevice, .uploading, .moveFailed: local = true
            case .downloadFailed, .moveToThisDeviceFailed, .pinning,
                .movingToThisDevice, .pinned, .inStorage:
                local = false
            }
            switch filter {
            case .all: return true
            case .local: return local
            case .remote: return !local
            }
        }

        fileprivate static func words(of row: BridgeStorageRow) -> String {
            "\(row.album.title) \(artistName(of: row))".lowercased()
        }

        fileprivate static func artistName(of row: BridgeStorageRow) -> String {
            row.album.artistLine.names.map(\.name).joined(separator: " ")
        }

        fileprivate static func precedes(
            _ first: BridgeStorageRow,
            _ second: BridgeStorageRow,
            _ sort: BridgeStorageSort
        ) -> Bool {
            let primary: Int
            switch sort.field {
            case .albumTitle:
                primary = order(
                    first.album.title.lowercased(),
                    second.album.title.lowercased()
                )
            case .fileCount:
                primary = order(
                    first.release.fileCount,
                    second.release.fileCount
                )
            case .totalSize:
                primary = order(
                    first.release.totalSize,
                    second.release.totalSize
                )
            case .dateAdded:
                primary = order(first.dateAdded, second.dateAdded)
            case .artistNames, .media, .storage:
                preconditionFailure(
                    "the fake core does not sort the Storage Manager by \(sort.field)"
                )
            }
            if primary != 0 {
                return sort.direction == .ascending ? primary < 0 : primary > 0
            }
            let ties = [
                order(
                    first.album.title.lowercased(),
                    second.album.title.lowercased()
                ),
                order(first.dateAdded, second.dateAdded),
                order(first.id, second.id),
            ]
            return (ties.first { $0 != 0 } ?? 0) < 0
        }

        fileprivate static func order<Value: Comparable>(
            _ first: Value,
            _ second: Value
        ) -> Int {
            first < second ? -1 : (first > second ? 1 : 0)
        }
    }

    /// The releases of the selection the list holds, from now on: it answers
    /// each selection `setSelected` names. A read pulled before any is named
    /// answers the empty selection first, and one named before the first pull
    /// is the first it answers, as core's live query does.
    final class FakeStorageSelectionRead: StorageSelectionSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeStorageSelection>
        private let answer: @Sendable ([String]) -> BridgeStorageSelection
        /// The selection the read answers for; nil before the app named one or
        /// pulled.
        private let asked = Recorded<[String]?>(nil)

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable ([String]) -> BridgeStorageSelection
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "StorageSelectionSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: StorageSelectionSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setSelected(selected: [String]) throws {
            line.record(
                "storageSelection.setSelected",
                String(reflecting: selected.sorted())
            )
            asked.change { asked in
                asked = selected
                values.owe(answer(selected))
            }
        }

        /// The list's releases changed: the read answers for the selection
        /// it was last asked about.
        func listChanged() {
            asked.change { asked in
                if let asked { values.owe(answer(asked)) }
            }
        }

        override func next() async throws -> BridgeStorageSelection {
            asked.change { asked in
                if asked == nil {
                    asked = []
                    values.owe(answer([]))
                }
            }
            return try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    final class FakeStorageUploadQueueRead: StorageUploadQueueSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeUploadQueueRun?>

        /// Answers `value`, the queue while it holds a file, and then each
        /// value the queue changes to.
        init(line: OwedAnswers, value: BridgeUploadQueueRun?) {
            values = PullQueue(
                line: line,
                name: "StorageUploadQueueSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: StorageUploadQueueSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        func changed(to value: BridgeUploadQueueRun?) {
            values.owe(value)
        }

        override func next() async throws -> BridgeUploadQueueRun? {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    final class FakeStorageDownloadQueueRead: StorageDownloadQueueSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeReleaseQueueRun?>

        /// Answers `value`, the queue while it holds a file, and then each
        /// value the queue changes to.
        init(line: OwedAnswers, value: BridgeReleaseQueueRun?) {
            values = PullQueue(
                line: line,
                name: "StorageDownloadQueueSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: StorageDownloadQueueSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        func changed(to value: BridgeReleaseQueueRun?) {
            values.owe(value)
        }

        override func next() async throws -> BridgeReleaseQueueRun? {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    final class FakeStorageOutputQueueRead: StorageOutputQueueSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeReleaseQueueRun?>

        /// Answers that the queue holds no file.
        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "StorageOutputQueueSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(nil)
            super.init(noHandle: StorageOutputQueueSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        override func next() async throws -> BridgeReleaseQueueRun? {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    #if os(macOS)
        /// The inspector's read of one release: nothing until `setId`, then
        /// the value the fixture gives that release.
        final class FakeStorageInspectorRead: StorageInspectorSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<String, BridgeStorageInspectorSnapshot>

            init(
                line: OwedAnswers,
                answer: @escaping @Sendable (String) -> BridgeStorageInspector?
            ) {
                read = SelectedRead(
                    line: line,
                    name: "StorageInspectorSubscription",
                    setIdCall: "storageInspector.setId"
                ) { id in
                    BridgeStorageInspectorSnapshot(id: id, value: answer(id))
                }
                super.init(noHandle: StorageInspectorSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(line:answer:)")
            }

            override func setId(id: String) throws { read.setId(id) }

            func changed(id: String) { read.changed(id: id) }

            override func next() async throws -> BridgeStorageInspectorSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The file details' read of one file of `files`.
        final class FakeStorageFileRead: StorageFileSubscription,
            @unchecked Sendable
        {
            private let read: SelectedRead<String, BridgeStorageFileSnapshot>

            init(line: OwedAnswers, files: [String: BridgeFile]) {
                read = SelectedRead(
                    line: line,
                    name: "StorageFileSubscription",
                    setIdCall: "storageFile.setId"
                ) { id in
                    BridgeStorageFileSnapshot(id: id, value: files[id])
                }
                super.init(noHandle: StorageFileSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(line:)")
            }

            override func setId(id: String) throws { read.setId(id) }

            override func next() async throws -> BridgeStorageFileSnapshot {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }
    #endif
#endif
