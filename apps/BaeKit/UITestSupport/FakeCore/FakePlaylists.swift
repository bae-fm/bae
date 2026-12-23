#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The playlists area of a `FakeAppHandle`. Given the playlists its test
    /// holds (`FakePlaylistState`), its reads answer them and each write
    /// changes them, as a suspending call that waits for its turn; without
    /// them its reads answer nothing, for the screens that only list the
    /// playlists' count.
    public final class FakePlaylists: BridgePlaylists, @unchecked Sendable {
        private let line: OwedAnswers
        private let state: FakePlaylistState?

        public init(line: OwedAnswers, state: FakePlaylistState? = nil) {
            self.line = line
            self.state = state
            super.init(noHandle: BridgePlaylists.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:state:)")
        }

        private func held(_ call: String) -> FakePlaylistState {
            guard let state else {
                preconditionFailure(
                    "a fake core reached \(call), which its test gave no playlists"
                )
            }
            return state
        }

        // MARK: Reads

        public override func subscribePlaylists() -> PlaylistsSubscription {
            state.map { FakePlaylistsRead(line: line, state: $0) }
                ?? SilentPlaylists(line: line)
        }

        public override func subscribePlaylistAddTargets()
            -> PlaylistAddTargetsSubscription
        {
            line.record("subscribePlaylistAddTargets")
            return state.map {
                FakePlaylistAddTargetsRead(line: line, state: $0)
            }
                ?? FakePlaylistAddTargets(line: line)
        }

        public override func subscribePlaylistCount(own: Bool)
            -> PlaylistCountSubscription
        {
            return state.map {
                FakePlaylistCountRead(
                    line: line,
                    arguments: .of("\(own)"),
                    state: $0
                )
            }
                ?? SilentPlaylistCount(line: line, arguments: .of("\(own)"))
        }

        public override func subscribeCanCreatePlaylist()
            -> CanCreatePlaylistSubscription
        {
            state == nil
                ? SilentCanCreatePlaylist(line: line)
                : FakeCanCreatePlaylistRead(line: line)
        }

        public override func subscribePlaylistHead() -> PlaylistHeadSubscription
        {
            FakePlaylistHeadRead(line: line, state: held("playlistHead"))
        }

        public override func subscribePlaylistEntries()
            -> PlaylistEntriesSubscription
        {
            FakePlaylistEntriesRead(line: line, state: held("playlistEntries"))
        }

        // MARK: Writes

        public override func createPlaylistOfPicked(
            list: BridgeTrackList,
            name: String,
            sharing: BridgeSharing,
            trackIds: [String]
        ) async throws -> String {
            let state = held("createPlaylistOfPicked")
            return try await line.cancellableWrite(
                "createPlaylistOfPicked",
                "\(name), \(sharing), \(trackIds)"
            ) {
                let id = state.nextId()
                let entries = try state.entries(of: trackIds, in: id)
                state.change {
                    $0.append(
                        .init(
                            id: id,
                            name: name,
                            sharing: sharing,
                            entries: entries
                        )
                    )
                }
                return id
            }
        }

        public override func appendTracksToPlaylist(
            playlist: String,
            trackIds: [String]
        ) async throws {
            let state = held("appendTracksToPlaylist")
            try await line.write(
                "appendTracksToPlaylist",
                "\(playlist), \(trackIds)"
            ) {
                try state.append(trackIds, to: playlist)
            }
        }

        public override func appendPickedToPlaylist(
            playlist: String,
            list: BridgeTrackList,
            trackIds: [String]
        ) async throws {
            let state = held("appendPickedToPlaylist")
            try await line.write(
                "appendPickedToPlaylist",
                "\(playlist), \(list), \(trackIds.sorted())"
            ) {
                guard case .release = list else {
                    preconditionFailure(
                        "the fake core has no picked tracks for \(list)"
                    )
                }
                try state.append(trackIds, to: playlist, inReleaseOrder: true)
            }
        }

        public override func editPlaylist(
            id: String,
            name: String,
            sharing: BridgeSharing
        ) async throws {
            let state = held("editPlaylist")
            try await line.cancellableWrite(
                "editPlaylist",
                "\(id), \(name), \(sharing)"
            ) {
                if let error = state.refusal(of: .edit) { throw error }
                try state.change { playlists in
                    let at = try FakePlaylistState.index(of: id, in: playlists)
                    playlists[at].name = name
                    playlists[at].sharing = sharing
                }
            }
        }

        public override func playPlaylist(
            playlistId: String,
            startPositionId: String?,
            shuffle: Bool
        ) async throws -> BridgePlayOutcome {
            try await line.write(
                "playPlaylist",
                "\(playlistId), \(startPositionId ?? "none"), \(shuffle)"
            ) { .playing }
        }

        public override func deletePlaylist(id: String) async throws {
            let state = held("deletePlaylist")
            try await line.write("deletePlaylist", id) {
                if let error = state.refusal(of: .delete) { throw error }
                state.change { $0.removeAll { $0.id == id } }
            }
        }

        public override func removePlaylistEntry(
            playlist: String,
            position: String
        ) async throws {
            let state = held("removePlaylistEntry")
            try await line.write(
                "removePlaylistEntry",
                "\(playlist), \(position)"
            ) {
                try state.change { playlists in
                    let at = try FakePlaylistState.index(
                        of: playlist,
                        in: playlists
                    )
                    let entry = try FakePlaylistState.index(
                        of: position,
                        in: playlists[at].entries
                    )
                    playlists[at].entries.remove(at: entry)
                }
            }
        }

        public override func movePlaylistEntry(
            playlist: String,
            position: String,
            place: BridgeEntryPlace
        ) async throws {
            let state = held("movePlaylistEntry")
            try await line.write(
                "movePlaylistEntry",
                "\(playlist), \(position), \(place)"
            ) {
                if let error = state.refusal(of: .moveEntry) { throw error }
                try state.change { playlists in
                    let at = try FakePlaylistState.index(
                        of: playlist,
                        in: playlists
                    )
                    var entries = playlists[at].entries
                    let from = try FakePlaylistState.index(
                        of: position,
                        in: entries
                    )
                    let entry = entries.remove(at: from)
                    let to: Int
                    switch place {
                    case .up: to = max(from - 1, 0)
                    case .down: to = min(from + 1, entries.count)
                    case .beside(.after(let id)):
                        to =
                            try FakePlaylistState.index(of: id, in: entries) + 1
                    case .beside(.before(let id)):
                        to = try FakePlaylistState.index(of: id, in: entries)
                    }
                    entries.insert(entry, at: to)
                    playlists[at].entries = entries
                }
            }
        }
    }
#endif
