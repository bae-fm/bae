#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import tab's list with nothing in it.
        public final class FakeImportList: ImportList, @unchecked Sendable {
            private let line: OwedAnswers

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
                let read = FakeImportListView(line: line)
                read.values.owe(BridgeImportListWindow(start: 0, rows: []))
                return read
            }

            public override func subscribeListCount(
                request: BridgeImportListRequest
            )
                throws -> ImportListCountSubscription
            {
                let read = FakeImportListCount(line: line)
                read.values.owe(
                    BridgeImportListCount(
                        rows: 0,
                        narrowed: nil,
                        tabs: BridgeTriageTabCounts(
                            pending: 0,
                            done: 0,
                            skipped: 0
                        )
                    )
                )
                return read
            }

            public override func subscribeSummary() -> ImportSummarySubscription
            {
                let read = FakeImportSummary(line: line)
                read.values.owe(
                    BridgeImportQueueSummary(
                        hasWatchedFolders: false,
                        hasGroups: false
                    )
                )
                return read
            }

            public override func subscribeFilterEntries()
                -> ImportFilterEntriesSubscription
            {
                let read = FakeImportFilterEntries(line: line)
                read.values.owe([])
                return read
            }

            public override func subscribeSelection()
                -> ImportSelectionSubscription
            {
                let read = FakeImportSelection(line: line)
                read.values.owe(
                    BridgeSelectionSummary(count: 0, single: nil, offers: [])
                )
                return read
            }
        }
    #endif
#endif
