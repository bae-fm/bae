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
                name: "PlaylistsSubscription"
            )
            self.values = values
            values.owe(state.listRows)
            state.observe { [state] in values.owe(state.listRows) }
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

    /// The read `PlaylistAddTargetsSubscription` over the fake core's playlists: it owes the current
    /// value, and the new value after each change.
    final class FakePlaylistAddTargetsRead: PlaylistAddTargetsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgePlaylistCard]>

        init(line: OwedAnswers, state: FakePlaylistState) {
            let values = PullQueue<[BridgePlaylistCard]>(
                line: line,
                name: "PlaylistAddTargetsSubscription"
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

    /// The read `PlaylistCountSubscription` over the fake core's playlists: it owes the current
    /// value, and the new value after each change.
    final class FakePlaylistCountRead: PlaylistCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<UInt64>

        init(line: OwedAnswers, state: FakePlaylistState) {
            let values = PullQueue<UInt64>(
                line: line,
                name: "PlaylistCountSubscription"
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

    /// The read `CanCreatePlaylistSubscription` over the fake core's playlists: it owes the current
    /// value, and the new value after each change.
    final class FakeCanCreatePlaylistRead: CanCreatePlaylistSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeCanCreatePlaylist>

        init(line: OwedAnswers, state: FakePlaylistState) {
            let values = PullQueue<BridgeCanCreatePlaylist>(
                line: line,
                name: "CanCreatePlaylistSubscription"
            )
            self.values = values
            values.owe(BridgeCanCreatePlaylist(canCreate: state.canCreate))
            state.observe { [state] in
                values.owe(BridgeCanCreatePlaylist(canCreate: state.canCreate))
            }
            super.init(noHandle: CanCreatePlaylistSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func next() async throws -> BridgeCanCreatePlaylist {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    /// The read `PlaylistHeadSubscription` over the fake core's playlists: it shows nothing until
    /// `setId`, which owes the playlist's value, and then the new value after
    /// each change.
    final class FakePlaylistHeadRead: PlaylistHeadSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let state: FakePlaylistState
        private let values: PullQueue<BridgePlaylistHeadSnapshot>
        private let current: Current

        private final class Current: @unchecked Sendable {
            let lock = NSLock()
            var id: String?
        }

        init(line: OwedAnswers, state: FakePlaylistState) {
            self.line = line
            self.state = state
            let values = PullQueue<BridgePlaylistHeadSnapshot>(
                line: line,
                name: "PlaylistHeadSubscription"
            )
            self.values = values
            let current = Current()
            self.current = current
            state.observe { [state] in
                guard let id = current.lock.withLock({ current.id }) else {
                    return
                }
                values.owe(
                    BridgePlaylistHeadSnapshot(id: id, value: state.head(id))
                )
            }
            super.init(noHandle: PlaylistHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func setId(id: String) throws {
            line.record("playlistHead.setId", id)
            current.lock.withLock { current.id = id }
            values.owe(
                BridgePlaylistHeadSnapshot(id: id, value: state.head(id))
            )
        }

        override func next() async throws -> BridgePlaylistHeadSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    /// The read `PlaylistEntriesSubscription` over the fake core's playlists: it shows nothing until
    /// `setId`, which owes the playlist's value, and then the new value after
    /// each change.
    final class FakePlaylistEntriesRead: PlaylistEntriesSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let state: FakePlaylistState
        private let values: PullQueue<BridgePlaylistEntriesSnapshot>
        private let current: Current

        private final class Current: @unchecked Sendable {
            let lock = NSLock()
            var id: String?
        }

        init(line: OwedAnswers, state: FakePlaylistState) {
            self.line = line
            self.state = state
            let values = PullQueue<BridgePlaylistEntriesSnapshot>(
                line: line,
                name: "PlaylistEntriesSubscription"
            )
            self.values = values
            let current = Current()
            self.current = current
            state.observe { [state] in
                guard let id = current.lock.withLock({ current.id }) else {
                    return
                }
                values.owe(
                    BridgePlaylistEntriesSnapshot(
                        id: id,
                        value: state.entries(id)
                    )
                )
            }
            super.init(noHandle: PlaylistEntriesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:state:)")
        }

        override func setId(id: String) throws {
            line.record("playlistEntries.setId", id)
            current.lock.withLock { current.id = id }
            values.owe(
                BridgePlaylistEntriesSnapshot(id: id, value: state.entries(id))
            )
        }

        override func next() async throws -> BridgePlaylistEntriesSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
