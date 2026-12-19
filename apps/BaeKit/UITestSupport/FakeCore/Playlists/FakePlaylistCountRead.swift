#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `PlaylistCountSubscription` over the fake core's playlists: it owes the current
    /// value, and the new value after each change.
    final class FakePlaylistCountRead: PlaylistCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<UInt64>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            state: FakePlaylistState
        ) {
            let values = PullQueue<UInt64>(
                line: line,
                name: "PlaylistCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            self.values = values
            values.owe(UInt64(state.listRows.count))
            state.observe { [state] in values.owe(UInt64(state.listRows.count))
            }
            super.init(noHandle: PlaylistCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func next() async throws -> UInt64 {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
