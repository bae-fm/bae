#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `CanCreatePlaylistSubscription`: it owes that the person can
    /// make a playlist.
    final class FakeCanCreatePlaylistRead: CanCreatePlaylistSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeCanCreatePlaylist>

        init(line: OwedAnswers) {
            let values = PullQueue<BridgeCanCreatePlaylist>(
                line: line,
                name: "CanCreatePlaylistSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            self.values = values
            values.owe(BridgeCanCreatePlaylist(canCreate: true))
            super.init(noHandle: CanCreatePlaylistSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        override func next() async throws -> BridgeCanCreatePlaylist {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
