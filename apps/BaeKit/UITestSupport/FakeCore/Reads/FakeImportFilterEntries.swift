#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// Found's filter entries, which the test hands on once the app reads them.
        public final class FakeImportFilterEntries:
            ImportFilterEntriesSubscription, @unchecked Sendable
        {
            let values: PullQueue<[BridgePendingFilterEntry]>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "ImportFilterEntriesSubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ImportFilterEntriesSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws
                -> [BridgePendingFilterEntry]
            {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
