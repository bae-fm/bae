#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `PlaylistHeadSubscription` over the fake core's playlists: it shows nothing until
    /// `setId`, which owes the playlist's value, and then the new value after
    /// each change.
    final class FakePlaylistHeadRead: PlaylistHeadSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let feed: PlaylistIdFeed<BridgePlaylistHeadSnapshot>

        init(line: OwedAnswers, state: FakePlaylistState) {
            self.line = line
            feed = PlaylistIdFeed(
                line: line,
                name: "PlaylistHeadSubscription",
                read: .head,
                state: state
            ) { BridgePlaylistHeadSnapshot(id: $0, value: state.head($0)) }
            super.init(noHandle: PlaylistHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func setId(id: String) throws {
            line.record("playlistHead.setId", id)
            feed.setId(id)
        }

        override func next() async throws -> BridgePlaylistHeadSnapshot {
            try await feed.next()
        }

        override func cancel() async throws { feed.cancel() }
    }
#endif
