#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import tab's list and the answers set by its test.
        public final class FakeImportList: ImportList, @unchecked Sendable {
            private let line: OwedAnswers

            public struct Fixture: Sendable {
                let summary: BridgeImportQueueSummary
                let entries: [BridgePendingFilterEntry]
                let list: @Sendable (BridgeImportListRequest) throws -> Answer
                let change:
                    @Sendable (
                        BridgeImportListRequest, BridgeImportListRequest, [Data]
                    ) throws -> BridgeImportListViewChange

                public init(
                    summary: BridgeImportQueueSummary,
                    entries: [BridgePendingFilterEntry],
                    list:
                        @escaping @Sendable (BridgeImportListRequest) throws ->
                        Answer,
                    change:
                        @escaping @Sendable (
                            BridgeImportListRequest, BridgeImportListRequest,
                            [Data]
                        ) throws -> BridgeImportListViewChange
                ) {
                    self.summary = summary
                    self.entries = entries
                    self.list = list
                    self.change = change
                }
            }

            public struct Answer: Sendable {
                let rows: [BridgeImportListItem]
                let count: BridgeImportListCount

                public init(
                    rows: [BridgeImportListItem],
                    count: BridgeImportListCount
                ) {
                    self.rows = rows
                    self.count = count
                }
            }

            public let fixture = Recorded<Fixture?>(nil)
            public let countRequests = CallLog<BridgeImportListRequest>()
            public let selectionWrites = CallLog<[Data]>()
            public let allKeys = Recorded<
                (@Sendable (BridgeImportListRequest) throws -> [Data])?
            >(nil)
            public let selectionSummary = Recorded<
                (@Sendable ([Data]) throws -> BridgeSelectionSummary)?
            >(nil)

            private func answer(_ request: BridgeImportListRequest) throws
                -> Answer
            {
                if let fixture = fixture.value {
                    return try fixture.list(request)
                }
                return Answer(
                    rows: [],
                    count: BridgeImportListCount(
                        rows: 0,
                        narrowed: nil,
                        tabs: BridgeTriageTabCounts(
                            pending: 0,
                            done: 0,
                            skipped: 0
                        )
                    )
                )
            }

            public init(line: OwedAnswers) {
                self.line = line
                super.init(noHandle: ImportList.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake area is made by init(line:)")
            }

            public override func subscribeListView(
                request: BridgeImportListRequest,
                first: UInt64,
                last: UInt64
            ) throws -> ImportListViewSubscription {
                line.record(
                    "importList.subscribeListView",
                    "\(request), \(first), \(last)"
                )
                let answer = try answer(request)
                let read = FakeImportListView(line: line)
                read.values.owe(
                    BridgeImportListWindow(start: 0, rows: answer.rows)
                )
                return read
            }

            public override func subscribeListCount(
                request: BridgeImportListRequest
            )
                throws -> ImportListCountSubscription
            {
                line.record("importList.subscribeListCount", "\(request)")
                countRequests.record(request)
                let answer = try answer(request)
                let read = FakeImportListCount(line: line)
                read.values.owe(answer.count)
                return read
            }

            public override func viewChange(
                before: BridgeImportListRequest,
                after: BridgeImportListRequest,
                selected: [Data]
            ) async throws -> BridgeImportListViewChange {
                try await line.call(
                    "importList.viewChange",
                    "\(before), \(after), \(selected)"
                ) {
                    guard let fixture = fixture.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake import list has no view change fixture."
                        )
                    }
                    return try fixture.change(before, after, selected)
                }
            }

            public override func candidatePosition(
                request: BridgeImportListRequest,
                candidateKey: Data
            ) async throws -> UInt64? {
                try await line.call(
                    "importList.candidatePosition",
                    "\(request), \(candidateKey)"
                ) {
                    let rows = try answer(request).rows
                    let position = rows.firstIndex { item in
                        guard case .candidate(_, let row, _) = item else {
                            return false
                        }
                        return row.candidateKey == candidateKey
                    }
                    return position.map(UInt64.init)
                }
            }

            public override func subscribeSummary() -> ImportSummarySubscription
            {
                let read = FakeImportSummary(line: line)
                read.values.owe(
                    fixture.value?.summary
                        ?? BridgeImportQueueSummary(
                            hasWatchedFolders: false,
                            hasGroups: false
                        )
                )
                return read
            }

            public override func subscribeFilterEntries()
                -> ImportFilterEntriesSubscription
            {
                line.record("importList.subscribeFilterEntries")
                let read = FakeImportFilterEntries(line: line)
                read.values.owe(fixture.value?.entries ?? [])
                return read
            }

            public override func subscribeSelection()
                -> ImportSelectionSubscription
            {
                let empty = BridgeSelectionSummary(
                    count: 0,
                    single: nil,
                    offers: []
                )
                let read = FakeImportSelection(line: line) { [self] selected in
                    selectionWrites.record(selected)
                    guard !selected.isEmpty else { return empty }
                    guard let answer = selectionSummary.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake import list has no selection summary."
                        )
                    }
                    return try answer(selected)
                }
                read.values.owe(empty)
                return read
            }

            public override func keys(request: BridgeImportListRequest)
                async throws -> [Data]
            {
                try await line.call("importList.keys", "\(request)") {
                    guard let answer = allKeys.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake import list has no answer for Select All."
                        )
                    }
                    return try answer(request)
                }
            }
        }
    #endif
#endif
