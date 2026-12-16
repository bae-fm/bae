#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// What the selected import rows hold, which the test hands on once the app reads it.
        public final class FakeImportSelection: ImportSelectionSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeSelectionSummary>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "ImportSelectionSubscription"
                )
                super.init(noHandle: ImportSelectionSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeSelectionSummary {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }

            /// The app names the selected rows: the fake's answer stays as it is.
            public override func setSelected(selected: [Data]) throws {}
        }
    #endif
#endif
