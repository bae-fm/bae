#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What the playlist page's reads share: nothing is owed until `setId`,
    /// which owes the value of the playlist it names, and then the playlist's
    /// new value after each change of the fake core's playlists.
    final class PlaylistIdFeed<Snapshot: Sendable>: @unchecked Sendable {
        private let values: PullQueue<Snapshot>
        private let lock = NSLock()
        private var id: String?
        private let snapshot: @Sendable (String) -> Snapshot

        init(
            line: OwedAnswers,
            name: String,
            read: FakePlaylistState.PageRead,
            state: FakePlaylistState,
            snapshot: @escaping @Sendable (String) -> Snapshot
        ) {
            values = PullQueue<Snapshot>(
                line: line,
                name: name,
                arguments: .nothing,
                owesFirstAnswer: true
            )
            self.snapshot = snapshot
            state.observe { [self] in
                guard let id = lock.withLock({ self.id }) else { return }
                values.owe(snapshot(id))
            }
            state.observePageFailures { [self] failed, playlist, error in
                guard failed == read,
                    lock.withLock({ id }) == playlist
                else { return }
                values.owe(failure: error)
            }
        }

        /// Owe the value of the playlist the feed reads again when
        /// `touches` says the change reaches it.
        func changed(touches: (String) -> Bool) {
            guard let id = lock.withLock({ self.id }), touches(id) else {
                return
            }
            values.owe(snapshot(id))
        }

        func setId(_ id: String) {
            lock.withLock { self.id = id }
            values.reads(id)
            values.owe(snapshot(id))
        }

        func next() async throws -> Snapshot { try await values.next() }

        func cancel() { values.cancel() }
    }
#endif
