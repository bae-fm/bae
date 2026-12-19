#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Where an album's card is in the album list, handed on once the app
    /// reads it.
    final class FakeAlbumPlaceRead: AlbumPlaceSubscription, @unchecked Sendable
    {
        private let values: PullQueue<BridgeAlbumPlace?>
        private let latest: Recorded<Result<BridgeAlbumPlace?, any Error>>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<BridgeAlbumPlace?, any Error>
        ) {
            latest = Recorded(result)
            values = PullQueue(
                line: line,
                name: "AlbumPlaceSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: AlbumPlaceSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:result:)")
        }

        func changed(to result: Result<BridgeAlbumPlace?, any Error>) {
            latest.change { previous in
                if case (.success(let old), .success(let new)) =
                    (previous, result), old == new
                {
                    return
                }
                previous = result
                values.owe(result)
            }
        }

        override func next() async throws -> BridgeAlbumPlace? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
