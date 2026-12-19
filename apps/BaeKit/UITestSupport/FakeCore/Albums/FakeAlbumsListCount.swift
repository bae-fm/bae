#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The count of an album list: how many rows it has, owed once, then
    /// nothing.
    final class FakeAlbumsListCount: AlbumsListCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeAlbumsListCount>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<BridgeAlbumsListCount, any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "AlbumsListCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumsListCountSubscription.NoHandle())
            owe(result)
        }

        func owe(_ result: Result<BridgeAlbumsListCount, any Error>) {
            values.owe(result)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:result:)")
        }

        override func next() async throws -> BridgeAlbumsListCount {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
