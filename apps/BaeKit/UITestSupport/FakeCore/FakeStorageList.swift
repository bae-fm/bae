#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The Storage Manager's list over the releases the library holds, which
    /// a test can change (`deliverRows`). It filters as core's does: Local
    /// keeps the releases not yet in the cloud, Cloud the others, and the
    /// filter text keeps the releases whose album title or artist contains it,
    /// ignoring case. It sorts by album title, file count, size and when a
    /// release was added; a sort by another column fails the test.
    public final class FakeStorageList: Sendable {
        private let line: OwedAnswers
        /// The releases the library holds now.
        private let currentRows: Recorded<[BridgeStorageRow]>
        private let listReads = CallLog<ListRead>()
        /// Each count read of the list, with what it counts.
        private let countReads = CallLog<CountRead>()
        private let selectionReads = CallLog<FakeStorageSelectionRead>()
        #if os(macOS)
            /// What else answers again when the library's releases change.
            private let followers = CallLog<@Sendable () -> Void>()
        #endif
        /// What the list's count reads fail with, when a test sets it.
        private let countFailure = Recorded<BridgeError?>(nil)

        init(line: OwedAnswers, rows: [BridgeStorageRow]) {
            self.line = line
            currentRows = Recorded(rows)
        }

        /// A window of the list the app opened, with what it reads.
        private struct ListRead: Sendable {
            let sort: BridgeStorageSort
            let filter: BridgeStorageFilter
            let search: String
            let view: FakeTransfersListView
        }

        /// A count read of the list, with the filter and search text it counts.
        private struct CountRead: Sendable {
            let read: FakeTransfersListCount
            let filter: BridgeStorageFilter
            let search: String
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
                for changed in followers.all { changed() }
            }

            /// Call `changed` whenever the library's releases change.
            func follow(_ changed: @escaping @Sendable () -> Void) {
                followers.record(changed)
            }
        #endif

        func listView(
            sort: BridgeStorageSort,
            filter: BridgeStorageFilter,
            search: String,
            rows: BridgeRowsOnScreen
        ) -> FakeTransfersListView {
            let view = FakeTransfersListView(
                line: line,
                arguments: .of("storage \(sort) \(filter) \(search)"),
                rows: .storage(rows: shown(sort, filter, search)),
                shown: rows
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
        func answer(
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

    extension FakeStorageList {
        /// Whether `filter` keeps `row`: a release that is not in the cloud
        /// (on one device, this computer's or another's, uploading or failing
        /// to move there) is local, any other is in the cloud. A shot of a filtered list takes
        /// its rows from this too.
        public static func admits(
            _ filter: BridgeStorageFilter,
            _ row: BridgeStorageRow
        ) -> Bool {
            let local: Bool
            switch row.status {
            case .onOneDevice, .onThisComputer, .onOtherDevice, .uploading,
                .moveFailed:
                local = true
            case .downloadFailed, .moveToThisDeviceFailed, .pinning,
                .waitingToPin,
                .movingToThisDevice, .pinned, .inStorage:
                local = false
            }
            switch filter {
            case .all: return true
            case .local: return local
            case .remote: return !local
            }
        }
    }

    extension FakeStorageList {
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
        private let read: SelectedRead<[String], BridgeStorageSelection>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable ([String]) -> BridgeStorageSelection
        ) {
            read = SelectedRead(
                line: line,
                name: "StorageSelectionSubscription",
                setIdCall: "storageSelection.setSelected",
                awaitsFirstAnswer: false,
                describeId: { String(reflecting: $0.sorted()) },
                snapshot: answer
            )
            super.init(noHandle: StorageSelectionSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setSelected(selected: [String]) throws {
            read.setId(selected)
        }

        /// The list's releases changed: the read answers for the selection
        /// it was last asked about.
        func listChanged() { read.changed { _ in true } }

        override func next() async throws -> BridgeStorageSelection {
            read.selectIfNone([])
            return try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
