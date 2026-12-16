#if DEBUG
    import BaeKit
    import Foundation

    /// The playlists the fake core holds, which the playlist reads answer and
    /// the playlist calls change. Each change owes the open reads their new
    /// values.
    public final class FakePlaylistState: @unchecked Sendable {
        /// A playlist of the fake core.
        public struct Playlist: Sendable {
            public var id: String
            public var name: String
            public var sharing: BridgeSharing
            public var yours: Bool
            public var entries: [Entry]

            public init(
                id: String,
                name: String,
                sharing: BridgeSharing = .private,
                yours: Bool = true,
                entries: [Entry] = []
            ) {
                self.id = id
                self.name = name
                self.sharing = sharing
                self.yours = yours
                self.entries = entries
            }
        }

        /// An entry of a playlist: the track it holds.
        public struct Entry: Sendable {
            public var positionId: String
            public var track: BridgeListedTrack

            public init(positionId: String, track: BridgeListedTrack) {
                self.positionId = positionId
                self.track = track
            }
        }

        private let lock = NSLock()
        private var held: [Playlist]
        private var observers: [@Sendable () -> Void] = []
        private var made = 0
        /// Whether the person can make a playlist.
        public let canCreate: Bool
        /// The tracks the fake core knows, by id, for a call that adds one.
        private let tracks: [String: BridgeListedTrack]

        public init(
            playlists: [Playlist] = [],
            tracks: [BridgeListedTrack] = [],
            canCreate: Bool = true
        ) {
            held = playlists
            self.canCreate = canCreate
            self.tracks = Dictionary(
                uniqueKeysWithValues: tracks.map { ($0.trackId, $0) }
            )
        }

        public var playlists: [Playlist] { lock.withLock { held } }

        func observe(_ observer: @escaping @Sendable () -> Void) {
            lock.withLock { observers.append(observer) }
        }

        /// Changes the playlists and owes each open read its new value.
        func change<Result>(_ body: (inout [Playlist]) -> Result) -> Result {
            let (result, notify) = lock.withLock {
                let result = body(&held)
                return (result, observers)
            }
            for observer in notify { observer() }
            return result
        }

        func nextId() -> String {
            lock.withLock {
                made += 1
                return "made-playlist-\(made)"
            }
        }

        func track(_ id: String) -> BridgeListedTrack? { tracks[id] }

        // MARK: What the reads answer

        func card(_ playlist: Playlist) -> BridgePlaylistCard {
            BridgePlaylistCard(
                id: playlist.id,
                name: playlist.name,
                sharing: playlist.sharing,
                trackCount: BridgeCountLabel(
                    key: "core.library.track_count",
                    count: UInt64(playlist.entries.count)
                ),
                cover: .single(cover: nil)
            )
        }

        var listRows: [BridgePlaylistListRow] {
            playlists.map {
                BridgePlaylistListRow(playlist: card($0), yours: $0.yours)
            }
        }

        var addTargets: [BridgePlaylistCard] {
            playlists.filter(\.yours).map(card)
        }

        func head(_ id: String) -> BridgePlaylistHead? {
            guard let playlist = playlists.first(where: { $0.id == id })
            else { return nil }
            return BridgePlaylistHead(
                summary: BridgePlaylistSummary(
                    card: card(playlist),
                    owner: BridgeMemberRef(
                        member: "fake-member",
                        name: "Test Person",
                        initials: "TP",
                        avatarVersion: nil
                    ),
                    yours: playlist.yours,
                    headerSharing: playlist.yours ? playlist.sharing : nil,
                    totalDuration: nil
                ),
                empty: playlist.entries.isEmpty
            )
        }

        func entries(_ id: String) -> [BridgePlaylistEntryRow]? {
            guard let playlist = playlists.first(where: { $0.id == id })
            else { return nil }
            let count = playlist.entries.count
            return playlist.entries.enumerated()
                .map { index, entry in
                    BridgePlaylistEntryRow(
                        positionId: entry.positionId,
                        track: entry.track,
                        number: UInt64(index + 1),
                        canMoveUp: index > 0,
                        canMoveDown: index < count - 1
                    )
                }
        }
    }
#endif
