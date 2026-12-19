#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import list's summary, which the test hands on once the app reads it.
        public final class FakeImportSummary: ImportSummarySubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeImportQueueSummary>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "ImportSummarySubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ImportSummarySubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeImportQueueSummary
            {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
