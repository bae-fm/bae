#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import list's window, which the test hands on once the app reads it.
        public final class FakeImportListView: ImportListViewSubscription,
            @unchecked Sendable
        {
            let values: PullQueue<BridgeImportListWindow>

            public init(line: OwedAnswers, arguments: ReadArguments) {
                values = PullQueue(
                    line: line,
                    name: "ImportListViewSubscription",
                    arguments: arguments,
                    owesFirstAnswer: true
                )
                super.init(noHandle: ImportListViewSubscription.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake core read is made by init(line:)")
            }

            public override func next() async throws -> BridgeImportListWindow {
                try await values.next()
            }

            public override func cancel() async throws { values.cancel() }

            /// The screen shows other rows: the fake's window stays as it is.
            public override func setVisible(first: UInt64, last: UInt64) {}
        }
    #endif
#endif
