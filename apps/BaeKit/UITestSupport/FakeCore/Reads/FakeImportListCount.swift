#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import list's count, which the test hands on once the app reads it.
        public final class FakeImportListCount: ImportListCountSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeImportListCount>

            public init(line: OwedAnswers, arguments: ReadArguments) {
                values = PullQueue(
                    line: line,
                    name: "ImportListCountSubscription",
                    arguments: arguments,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ImportListCountSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeImportListCount {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }
        }
    #endif
#endif
