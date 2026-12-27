#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `PlaylistsSubscription` over the fake core's playlists: it owes the current
    /// value, and the new value after each change.
    final class FakePlaylistsRead: PlaylistsSubscription, @unchecked Sendable {
        private let values: PullQueue<[BridgePlaylistListRow]>

        init(line: OwedAnswers, state: FakePlaylistState) {
            let values = PullQueue<[BridgePlaylistListRow]>(
                line: line,
                name: "PlaylistsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            self.values = values
            values.owe(state.listRows)
            state.observe { [state] in values.owe(state.listRows) }
            state.observeListFailures { failed, error in
                guard failed == .rows else { return }
                values.owe(failure: error)
            }
            super.init(noHandle: PlaylistsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func next() async throws -> [BridgePlaylistListRow] {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
