#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `PlaylistEntriesSubscription` over the fake core's playlists: it shows nothing until
    /// `setId`, which owes the playlist's value, and then the new value after
    /// each change, a change of the current track that marks one of its
    /// entries anew included.
    final class FakePlaylistEntriesRead: PlaylistEntriesSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let feed: PlaylistIdFeed<BridgePlaylistEntriesSnapshot>

        init(line: OwedAnswers, state: FakePlaylistState) {
            self.line = line
            feed = PlaylistIdFeed(
                line: line,
                name: "PlaylistEntriesSubscription",
                state: state
            ) {
                BridgePlaylistEntriesSnapshot(id: $0, value: state.entries($0))
            }
            state.observeEntriesFailures { [feed] id, error in
                feed.fail(id, with: error)
            }
            state.observeCurrentTrack { [feed] old, new in
                feed.changed { id in
                    let ids = state.playlists.first { $0.id == id }?.entries
                        .map(\.track.trackId)
                    return old.changesAnyMark(to: new, of: ids ?? [])
                }
            }
            super.init(noHandle: PlaylistEntriesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func setId(id: String) throws {
            line.record("playlistEntries.setId", id)
            feed.setId(id)
        }

        override func next() async throws -> BridgePlaylistEntriesSnapshot {
            try await feed.next()
        }

        override func cancel() async throws { feed.cancel() }
    }
#endif
