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
            state.map { FakePlaylistAddTargetsRead(line: line, state: $0) }
                ?? SilentPlaylistAddTargets(line: line)
        }

        public override func subscribePlaylistCount(own: Bool)
            -> PlaylistCountSubscription
        {
            state.map { FakePlaylistCountRead(line: line, state: $0) }
                ?? SilentPlaylistCount(line: line)
        }

        public override func subscribeCanCreatePlaylist()
            -> CanCreatePlaylistSubscription
        {
            state.map { FakeCanCreatePlaylistRead(line: line, state: $0) }
                ?? SilentCanCreatePlaylist(line: line)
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
            return try await line.call(
                "createPlaylistOfPicked",
                "\(name), \(sharing), \(trackIds)"
            ) {
                let id = state.nextId()
                state.change {
                    $0.append(
                        .init(
                            id: id,
                            name: name,
                            sharing: sharing,
                            entries: state.entries(of: trackIds, in: id)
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
            try await line.call(
                "appendTracksToPlaylist",
                "\(playlist), \(trackIds)"
            ) {
                state.change { playlists in
                    guard
                        let at = playlists.firstIndex(where: {
                            $0.id == playlist
                        })
                    else { return }
                    playlists[at].entries += state.entries(
                        of: trackIds,
                        in: playlist
                    )
                }
            }
        }

        public override func editPlaylist(
            id: String,
            name: String,
            sharing: BridgeSharing
        ) async throws {
            let state = held("editPlaylist")
            try await line.call("editPlaylist", "\(id), \(name), \(sharing)") {
                state.change { playlists in
                    guard let at = playlists.firstIndex(where: { $0.id == id })
                    else { return }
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
            try await line.call(
                "playPlaylist",
                "\(playlistId), \(startPositionId ?? "none"), \(shuffle)"
            ) { .playing }
        }

        public override func deletePlaylist(id: String) async throws {
            let state = held("deletePlaylist")
            try await line.call("deletePlaylist", id) {
                state.change { $0.removeAll { $0.id == id } }
            }
        }

        public override func removePlaylistEntry(
            playlist: String,
            position: String
        ) async throws {
            let state = held("removePlaylistEntry")
            try await line.call(
                "removePlaylistEntry",
                "\(playlist), \(position)"
            ) {
                state.change { playlists in
                    guard
                        let at = playlists.firstIndex(where: {
                            $0.id == playlist
                        })
                    else { return }
                    playlists[at].entries
                        .removeAll { $0.positionId == position }
                }
            }
        }

        public override func movePlaylistEntry(
            playlist: String,
            position: String,
            place: BridgeEntryPlace
        ) async throws {
            let state = held("movePlaylistEntry")
            try await line.call(
                "movePlaylistEntry",
                "\(playlist), \(position), \(place)"
            ) {
                state.change { playlists in
                    guard
                        let at = playlists.firstIndex(where: {
                            $0.id == playlist
                        }),
                        let from = playlists[at].entries
                            .firstIndex(where: {
                                $0.positionId == position
                            })
                    else { return }
                    let entry = playlists[at].entries.remove(at: from)
                    var entries = playlists[at].entries
                    let to: Int
                    switch place {
                    case .up: to = max(from - 1, 0)
                    case .down: to = min(from + 1, entries.count)
                    case .beside(let beside):
                        switch beside {
                        case .after(let id):
                            to =
                                (entries.firstIndex { $0.positionId == id }
                                    ?? -1) + 1
                        case .before(let id):
                            to = entries.firstIndex { $0.positionId == id } ?? 0
                        }
                    }
                    entries.insert(entry, at: to)
                    playlists[at].entries = entries
                }
            }
        }
    }

    extension FakePlaylistState {
        /// New entries of `playlist` holding the tracks `ids` name.
        func entries(of ids: [String], in playlist: String) -> [Entry] {
            ids.compactMap { id in
                track(id)
                    .map {
                        Entry(
                            positionId:
                                "\(playlist)-\(id)-\(UUID().uuidString)",
                            track: $0
                        )
                    }
            }
        }
    }
#endif
