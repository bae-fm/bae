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

        /// A write of the fake core that a test can have refused.
        public enum Write: Sendable {
            case create
            case delete
            case edit
            case moveEntry
        }

        private let lock = NSLock()
        private var held: [Playlist]
        private var observers: [@Sendable () -> Void] = []
        private var current: FakeCurrentTrack?
        private var currentObservers:
            [@Sendable (FakeCurrentTrack?, FakeCurrentTrack?) -> Void] = []
        private var made = 0
        private var positions = 0
        private var refusals: [Write: BridgeError] = [:]
        private var pageFailureObservers:
            [@Sendable (PageRead, String, BridgeError) -> Void] = []
        private var listFailureObservers:
            [@Sendable (ListRead, BridgeError) -> Void] = []
        private var addTargetsFailure: BridgeError?
        /// The tracks the fake core knows, by id, for a call that adds one.
        private let trackOrder: [String]
        private let tracks: [String: BridgeListedTrack]
        /// Whether the person has a profile, which core asks of a person who
        /// makes a playlist.
        let canCreate: Bool

        public init(
            playlists: [Playlist] = [],
            tracks: [BridgeListedTrack] = [],
            canCreate: Bool = true
        ) {
            self.canCreate = canCreate
            held = playlists
            trackOrder = tracks.map(\.trackId)
            self.tracks = Dictionary(
                uniqueKeysWithValues: tracks.map { ($0.trackId, $0) }
            )
        }

        public var playlists: [Playlist] { lock.withLock { held } }

        func observe(_ observer: @escaping @Sendable () -> Void) {
            lock.withLock { observers.append(observer) }
        }

        /// Changes the playlists and owes each open read its new value; a
        /// body that throws changes nothing and owes nothing.
        func change<Result>(
            _ body: (inout [Playlist]) throws -> Result
        ) rethrows -> Result {
            let (result, notify) = try lock.withLock {
                var changed = held
                let result = try body(&changed)
                held = changed
                return (result, observers)
            }
            for observer in notify { observer() }
            return result
        }

        /// Give each entry of the track `trackId` the rating, as core's
        /// entries read does after a rating write.
        public func rated(trackId: String, _ rating: BridgeTrackRating) {
            let listed = playlists.contains {
                $0.entries.contains { $0.track.trackId == trackId }
            }
            guard listed else { return }
            change { playlists in
                for playlist in playlists.indices {
                    for entry in playlists[playlist].entries.indices
                    where playlists[playlist].entries[entry].track.trackId
                        == trackId
                    {
                        playlists[playlist].entries[entry].track.rating = rating
                    }
                }
            }
        }

        /// Takes the playlist `id` from the library, as a delete does on any
        /// device.
        public func remove(_ id: String) {
            change { $0.removeAll { $0.id == id } }
        }

        /// Names the playlist `id` anew, as an edit does on any device.
        public func rename(_ id: String, to name: String) throws {
            try change { playlists in
                let at = try Self.index(of: id, in: playlists)
                playlists[at].name = name
            }
        }

        /// Makes the playlist `id` another person's, as core's reads then
        /// say.
        public func disown(_ id: String) throws {
            try change { playlists in
                let at = try Self.index(of: id, in: playlists)
                playlists[at].yours = false
            }
        }

        /// Takes the entry `entry` out of the playlist `playlist`, as a
        /// removal does on any device.
        public func removeEntry(_ entry: String, from playlist: String) throws {
            try change { playlists in
                let at = try Self.index(of: playlist, in: playlists)
                let index = try Self.index(
                    of: entry,
                    in: playlists[at].entries
                )
                playlists[at].entries.remove(at: index)
            }
        }

        /// Call `observer` with the old and new current track each time the
        /// playback values the test gives name another track or state.
        func observeCurrentTrack(
            _ observer:
                @escaping @Sendable (
                    FakeCurrentTrack?, FakeCurrentTrack?
                ) -> Void
        ) {
            lock.withLock { currentObservers.append(observer) }
        }

        /// Mark the row of the track `values` name in each playlist's
        /// entries, as core's read does when playback names it.
        func playbackChanged(_ values: BridgePlaybackValues) {
            let new = FakeCurrentTrack(values)
            let (old, notify) = lock.withLock {
                defer { current = new }
                return (current, currentObservers)
            }
            guard old != new else { return }
            for observer in notify { observer(old, new) }
        }

        /// Refuses each later `write` with `error`, as core refuses a write it
        /// cannot make.
        public func refuse(_ write: Write, with error: BridgeError) {
            lock.withLock { refusals[write] = error }
        }

        /// Fails each later read of the playlists a track can be added to with
        /// `error` as its first answer, as core fails a read it cannot make.
        public func failAddTargetsReads(with error: BridgeError) {
            lock.withLock { addTargetsFailure = error }
        }

        /// The error a test gave to fail those reads with, if it gave one.
        var addTargetsReadFailure: BridgeError? {
            lock.withLock { addTargetsFailure }
        }

        /// The error a test gave to refuse `write` with, if it gave one.
        func refusal(of write: Write) -> BridgeError? {
            lock.withLock { refusals[write] }
        }

        func nextId() -> String {
            lock.withLock {
                made += 1
                return "made-playlist-\(made)"
            }
        }

        /// New entries of `playlist` holding the tracks `ids` name; throws
        /// for a track the fake core does not know, as core fails a write
        /// of a track the library lacks.
        func entries(of ids: [String], in playlist: String) throws -> [Entry] {
            try ids.map { id in
                guard let track = tracks[id] else {
                    throw FakePlaylistState.missing("track \(id)")
                }
                return Entry(
                    positionId: "\(playlist)-\(id)-\(nextPosition())",
                    track: track
                )
            }
        }

        func append(_ ids: [String], to playlist: String) throws {
            let entries = try entries(of: ids, in: playlist)
            try change { playlists in
                let index = try Self.index(of: playlist, in: playlists)
                playlists[index].entries += entries
            }
        }

        /// Puts new entries of the tracks `ids` name into `playlist` at
        /// `place`.
        func insert(
            _ ids: [String],
            into playlist: String,
            at place: BridgeInsertPlace
        ) throws {
            let entries = try entries(of: ids, in: playlist)
            try change { playlists in
                let index = try Self.index(of: playlist, in: playlists)
                let existing = playlists[index].entries
                let at: Int
                switch place {
                case .start: at = 0
                case .beside(let beside):
                    at = try Self.index(for: beside, in: existing)
                }
                playlists[index].entries.insert(contentsOf: entries, at: at)
            }
        }

        private func nextPosition() -> Int {
            lock.withLock {
                positions += 1
                return positions
            }
        }

        /// The error of a write that names a playlist, an entry or a track
        /// the fake core does not hold.
        static func missing(_ what: String) -> BridgeError {
            BridgeError.Diagnostic(
                category: .internal,
                detail: "the fake core holds no \(what)"
            )
        }

        /// The index of the playlist `id`, or the error of a write that names
        /// a playlist the fake core does not hold.
        static func index(of id: String, in playlists: [Playlist]) throws -> Int
        {
            guard let at = playlists.firstIndex(where: { $0.id == id }) else {
                throw missing("playlist \(id)")
            }
            return at
        }

        static func index(of id: String, in entries: [Entry]) throws -> Int {
            guard let at = entries.firstIndex(where: { $0.positionId == id })
            else { throw missing("entry \(id)") }
            return at
        }

        /// The index in `entries` of an entry put at `place`, beside one of
        /// them.
        static func index(
            for place: BridgeBesideEntry,
            in entries: [Entry]
        ) throws -> Int {
            switch place {
            case .before(let id): try index(of: id, in: entries)
            case .after(let id): try index(of: id, in: entries) + 1
            }
        }
    }

    // MARK: Reads a test fails

    extension FakePlaylistState {
        /// A read of a playlist's page that a test can have fail.
        public enum PageRead: Sendable {
            case head
            case entries
        }

        /// A read of the list of playlists that a test can have fail.
        public enum ListRead: Sendable {
            /// The list's rows.
            case rows
            /// Whether the library has no playlist.
            case empty
        }

        /// Call `observer` with each read of a playlist's page that a test
        /// fails.
        func observePageFailures(
            _ observer:
                @escaping @Sendable (PageRead, String, BridgeError) -> Void
        ) {
            lock.withLock { pageFailureObservers.append(observer) }
        }

        /// Fails the open `read` of the playlist `id` with `error` as its next
        /// answer, as core's live read fails.
        public func fail(
            _ read: PageRead,
            of id: String,
            with error: BridgeError
        ) {
            let observers = lock.withLock { pageFailureObservers }
            for observer in observers { observer(read, id, error) }
        }

        /// Call `observer` with each read of the list that a test fails.
        func observeListFailures(
            _ observer: @escaping @Sendable (ListRead, BridgeError) -> Void
        ) {
            lock.withLock { listFailureObservers.append(observer) }
        }

        /// Fails the open `read` of the list with `error` as its next
        /// answer, as core's live read fails.
        public func fail(_ read: ListRead, with error: BridgeError) {
            let observers = lock.withLock { listFailureObservers }
            for observer in observers { observer(read, error) }
        }
    }

    // MARK: Picked tracks

    extension FakePlaylistState {
        /// Appends the picked tracks `ids` of `list`, a release or a
        /// playlist, to `playlist`, each once, in the order `list` shows them.
        func appendPicked(
            _ ids: [String],
            of list: BridgeTrackList,
            to playlist: String
        ) throws {
            let shown: [String]
            switch list {
            case .release: shown = trackOrder
            case .playlist(let source):
                let listed = playlists
                shown = listed[try Self.index(of: source, in: listed)].entries
                    .map(\.track.trackId)
            default:
                preconditionFailure(
                    "the fake core has no picked tracks for \(list)"
                )
            }
            var left = Set(ids)
            let picked = shown.filter { left.remove($0) != nil }
            if let absent = left.sorted().first {
                throw Self.missing("track \(absent) in \(list)")
            }
            try append(picked, to: playlist)
        }
    }

    // MARK: What the reads answer

    extension FakePlaylistState {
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
            let current = lock.withLock { self.current }
            return playlist.entries.enumerated()
                .map { index, entry in
                    BridgePlaylistEntryRow(
                        positionId: entry.positionId,
                        trackRow: BridgeTrackRow(
                            track: entry.track,
                            current: current.mark(of: entry.track.trackId)
                        ),
                        number: UInt64(index + 1),
                        canMoveUp: index > 0,
                        canMoveDown: index < count - 1
                    )
                }
        }
    }
#endif
