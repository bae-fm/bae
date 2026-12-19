#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `PlaylistAddTargetsSubscription` over the fake core's playlists: it owes the current
    /// value, and the new value after each change.
    final class FakePlaylistAddTargetsRead: PlaylistAddTargetsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgePlaylistCard]>

        init(line: OwedAnswers, state: FakePlaylistState) {
            let values = PullQueue<[BridgePlaylistCard]>(
                line: line,
                name: "PlaylistAddTargetsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            self.values = values
            values.owe(state.addTargets)
            state.observe { [state] in values.owe(state.addTargets) }
            super.init(noHandle: PlaylistAddTargetsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func next() async throws -> [BridgePlaylistCard] {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
