#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What core answers the desktop Storage Manager: the releases its list
    /// shows, what its inspector shows for each release and file, and the
    /// three transfer queues.
    public struct FakeStorageFixture: Sendable {
        public var rows: [BridgeStorageRow]
        /// The inspector's value for a release, by release id.
        public var inspectors: [String: BridgeStorageInspector]
        /// The file details' value for a file, by file id.
        public var files: [String: BridgeFile]
        /// The upload queue's value while it holds a file.
        public var uploadQueue: BridgeUploadQueueRun?
        public var downloadQueue: BridgeReleaseQueueRun?
        public var outputQueue: BridgeReleaseQueueRun?

        public init(
            rows: [BridgeStorageRow] = [],
            inspectors: [String: BridgeStorageInspector] = [:],
            files: [String: BridgeFile] = [:],
            uploadQueue: BridgeUploadQueueRun? = nil,
            downloadQueue: BridgeReleaseQueueRun? = nil,
            outputQueue: BridgeReleaseQueueRun? = nil
        ) {
            self.rows = rows
            self.inspectors = inspectors
            self.files = files
            self.uploadQueue = uploadQueue
            self.downloadQueue = downloadQueue
            self.outputQueue = outputQueue
        }
    }

    /// The desktop Storage Manager's reads over a fixture the test changes
    /// with `change`, which owes each open read its new answer. The list
    /// filters as core's does: Local keeps the releases not yet in the
    /// cloud, Cloud the others, and the filter text keeps the releases whose
    /// album title or artist contains it, ignoring case. The list sorts by
    /// album title, file count, size and when it was added; a sort by
    /// another column fails the test.
    public final class FakeStorageManager: @unchecked Sendable {
        private let line: OwedAnswers
        private let lock = NSLock()
        private var fixture: FakeStorageFixture
        private var followers: [@Sendable () -> Void] = []

        init(line: OwedAnswers, fixture: FakeStorageFixture) {
            self.line = line
            self.fixture = fixture
        }

        /// Changes what core answers, and owes each open read its answer.
        public func change(_ update: (inout FakeStorageFixture) -> Void) {
            let followers = lock.withLock {
                update(&fixture)
                return self.followers
            }
            for follower in followers { follower() }
        }

        private var current: FakeStorageFixture {
            lock.withLock { fixture }
        }

        private func follow(_ follower: @escaping @Sendable () -> Void) {
            lock.withLock { followers.append(follower) }
        }

        // MARK: The list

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
                rows: listRows(sort, filter, search),
                first: first,
                last: last
            )
            follow { [weak view, weak self] in
                guard let view, let self else { return }
                view.oweRows(self.listRows(sort, filter, search))
            }
            return view
        }

        func listCount(
            sort: BridgeStorageSort,
            filter: BridgeStorageFilter,
            search: String
        ) -> FakeTransfersListCount {
            let count = FakeTransfersListCount(
                line: line,
                arguments: .of("storage \(filter) \(search)"),
                count: countValue(filter, search)
            )
            follow { [weak count, weak self] in
                guard let count, let self else { return }
                count.owe(self.countValue(filter, search))
            }
            return count
        }

        private func listRows(
            _ sort: BridgeStorageSort,
            _ filter: BridgeStorageFilter,
            _ search: String
        ) -> BridgeTransfersListRows {
            .storage(rows: shown(sort, filter, search))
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
            return current.rows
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
            let ids = shown(sort, filter, search).map(\.id)
            guard let start = ids.firstIndex(of: from),
                let end = ids.firstIndex(of: to)
            else {
                throw line.fail(
                    "The Storage Manager list holds no range from \(from) to \(to)."
                )
            }
            return Array(ids[min(start, end)...max(start, end)])
        }

        // MARK: The selection

        func selection(
            filter: BridgeStorageFilter,
            search: String
        ) -> FakeStorageSelectionRead {
            let read = FakeStorageSelectionRead(line: line) {
                [weak self] asked in
                self?.answer(for: asked, filter, search)
                    ?? BridgeStorageSelection(asked: asked, held: nil)
            }
            follow { [weak read] in read?.refresh() }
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

        // MARK: The queues

        func uploadQueue() -> FakeStorageUploadQueueRead {
            let read = FakeStorageUploadQueueRead(
                line: line,
                value: current.uploadQueue
            )
            follow { [weak read, weak self] in
                guard let read, let self else { return }
                read.values.owe(self.current.uploadQueue)
            }
            return read
        }

        func downloadQueue() -> FakeStorageDownloadQueueRead {
            let read = FakeStorageDownloadQueueRead(
                line: line,
                value: current.downloadQueue
            )
            follow { [weak read, weak self] in
                guard let read, let self else { return }
                read.values.owe(self.current.downloadQueue)
            }
            return read
        }

        func outputQueue() -> FakeStorageOutputQueueRead {
            let read = FakeStorageOutputQueueRead(
                line: line,
                value: current.outputQueue
            )
            follow { [weak read, weak self] in
                guard let read, let self else { return }
                read.values.owe(self.current.outputQueue)
            }
            return read
        }

        // MARK: The inspector

        #if os(macOS)
            func inspector() -> FakeStorageInspectorRead {
                let read = FakeStorageInspectorRead(line: line) {
                    [weak self] id in self?.current.inspectors[id]
                }
                follow { [weak read] in read?.changed() }
                return read
            }

            func file() -> FakeStorageFileRead {
                let read = FakeStorageFileRead(line: line) {
                    [weak self] id in self?.current.files[id]
                }
                follow { [weak read] in read?.changed() }
                return read
            }
        #endif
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
    /// the empty selection at first, and each selection `setSelected` names.
    final class FakeStorageSelectionRead: StorageSelectionSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeStorageSelection>
        private let answer: @Sendable ([String]) -> BridgeStorageSelection
        private let asked = Recorded<[String]>([])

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
            values.owe(answer([]))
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
            asked.change { $0 = selected }
            values.owe(answer(selected))
        }

        func refresh() {
            values.owe(answer(asked.value))
        }

        override func next() async throws -> BridgeStorageSelection {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    final class FakeStorageUploadQueueRead: StorageUploadQueueSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<BridgeUploadQueueRun?>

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
            preconditionFailure("a fake read is made by init(line:value:)")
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
        let values: PullQueue<BridgeReleaseQueueRun?>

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
        let values: PullQueue<BridgeReleaseQueueRun?>

        init(line: OwedAnswers, value: BridgeReleaseQueueRun?) {
            values = PullQueue(
                line: line,
                name: "StorageOutputQueueSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: StorageOutputQueueSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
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

            func changed() { read.changed(where: { _ in true }) }

            override func next() async throws -> BridgeStorageInspectorSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The file details' read of one file.
        final class FakeStorageFileRead: StorageFileSubscription,
            @unchecked Sendable
        {
            private let read: SelectedRead<String, BridgeStorageFileSnapshot>

            init(
                line: OwedAnswers,
                answer: @escaping @Sendable (String) -> BridgeFile?
            ) {
                read = SelectedRead(
                    line: line,
                    name: "StorageFileSubscription",
                    setIdCall: "storageFile.setId"
                ) { id in
                    BridgeStorageFileSnapshot(id: id, value: answer(id))
                }
                super.init(noHandle: StorageFileSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(line:answer:)")
            }

            override func setId(id: String) throws { read.setId(id) }

            func changed() { read.changed(where: { _ in true }) }

            override func next() async throws -> BridgeStorageFileSnapshot {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }
    #endif
#endif
