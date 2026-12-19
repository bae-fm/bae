#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// How far identifications and imports have got, which the test hands on once the app reads it.
        public final class FakeImportCounts: ImportCountsSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeImportCounts>

            public init(line: OwedAnswers) {
                values = PullQueue(
                    line: line,
                    name: "ImportCountsSubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ImportCountsSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeImportCounts {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
