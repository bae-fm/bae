import BaeKit
import Foundation

/// The playlists the playlists boards show, Ana's, and Late night's page.
enum BoardPlaylists {
    /// The owner whose initial the playlist boards show.
    private static let ana = BridgeMemberRef(
        member: "Ana",
        name: "Ana",
        initials: "A",
        avatarVersion: nil
    )

    /// Late night's page: its twelve tracks, in the order the board lists
    /// them.
    static let lateNightEntries: [BridgePlaylistEntryRow] = {
        let entries = [
            Entry(
                title: "Harbor Lights",
                artist: "Mara Quill",
                album: "Low Tide Hours",
                minutes: 4,
                seconds: 32
            ),
            Entry(
                title: "Copper Sky",
                artist: "Odile Fen",
                album: "Copper Sky",
                minutes: 3,
                seconds: 58
            ),
            Entry(
                title: "Night Ferry",
                artist: "Mara Quill",
                album: "Low Tide Hours",
                minutes: 4,
                seconds: 36
            ),
            Entry(
                title: "Small Hours",
                artist: "Tomas Brell",
                album: "Small Hours",
                minutes: 6,
                seconds: 10
            ),
            Entry(
                title: "Paper Lanterns",
                artist: "The Cold Assassins",
                album: "Paper Lanterns",
                minutes: 5,
                seconds: 1
            ),
            Entry(
                title: "Slow Morning",
                artist: "Mara Quill",
                album: "Low Tide Hours",
                minutes: 10,
                seconds: 22
            ),
            Entry(
                title: "Harbor Wall",
                artist: "Ines Varga Trio",
                album: "Glass Harbor",
                minutes: 3,
                seconds: 12
            ),
            Entry(
                title: "Lantern Walk",
                artist: "The Cold Assassins",
                album: "Paper Lanterns",
                minutes: 2,
                seconds: 58
            ),
            Entry(
                title: "Copper Wire",
                artist: "Odile Fen",
                album: "Copper Sky",
                minutes: 3,
                seconds: 40
            ),
            Entry(
                title: "Last Ferry Home",
                artist: "Tomas Brell",
                album: "Small Hours",
                minutes: 3,
                seconds: 5
            ),
            Entry(
                title: "Salt Glass",
                artist: "Ines Varga Trio",
                album: "Glass Harbor",
                minutes: 3,
                seconds: 31
            ),
            Entry(
                title: "Tin Roof",
                artist: "Mara Quill",
                album: "Low Tide Hours",
                minutes: 5,
                seconds: 41
            ),
        ]
        return entries.enumerated()
            .map { index, entry in
                BridgePlaylistEntryRow.board(
                    BoardLibrary.id("Late night entry \(index + 1)"),
                    at: index,
                    of: entries.count,
                    track: BridgeListedTrack(
                        trackId: BoardLibrary.id("\(entry.album) \(entry.title)"),
                        display: BridgeTrackDisplay(
                            title: entry.title,
                            artistLine: .named(entry.artist),
                            albumId: BoardLibrary.id(entry.album),
                            releaseId: BoardLibrary.id("\(entry.album) release"),
                            albumTitle: entry.album,
                            coverImage: BoardArtwork.ref(entry.album)
                        ),
                        durationClock: BoardLibrary.clock(entry.minutes, entry.seconds),
                        durationMs: (UInt64(entry.minutes) * 60 + UInt64(entry.seconds))
                            * 1_000,
                        rating: .hidden
                    )
                )
            }
    }()

    /// Late night's head: its page's playlist, holding entries.
    static let lateNightHead = BridgePlaylistHead(summary: lateNight, empty: false)

    /// The head of the playlist the long-name boards draw: Late night's
    /// tracks and picture under a name too long for the bar.
    static let longNameHead = BridgePlaylistHead(
        summary: playlist(
            "Songs for a Long Night Drive Home",
            tracks: 12,
            minutes: 57,
            sharing: .household,
            covers: ["Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns"]
        ),
        empty: false
    )

    /// The head of Rainy Sunday, a playlist whose tracks have no cover and
    /// so has no picture.
    static let rainySundayHead = BridgePlaylistHead(
        summary: BridgePlaylistSummary(
            card: BridgePlaylistCard(
                id: BoardLibrary.id("Rainy Sunday"),
                name: "Rainy Sunday",
                sharing: .household,
                trackCount: BridgeCountLabel(key: "core.library.track_count", count: 12),
                cover: .single(cover: nil)
            ),
            owner: ana,
            yours: true,
            headerSharing: .household,
            totalDuration: .minutesOnly(minutes: 50)
        ),
        empty: false
    )

    /// Rainy Sunday's page: its twelve tracks, none with a cover.
    static let rainySundayEntries: [BridgePlaylistEntryRow] = {
        let tracks = [
            ("Window Seat", "Pia Lund", "Quiet Rooms", 4, 10),
            ("Kettle Song", "Pia Lund", "Quiet Rooms", 3, 20),
            ("Rain Study No. 1", "Oskar Hale", "Rain Study", 5, 45),
            ("Rain Study No. 2", "Oskar Hale", "Rain Study", 4, 50),
            ("Field Note", "Dena Roe", "Field Notes", 2, 55),
            ("Long Corridor", "Pia Lund", "Quiet Rooms", 6, 5),
            ("Wet Pavement", "Oskar Hale", "Rain Study", 3, 35),
            ("Lamp Room", "Dena Roe", "Field Notes", 4, 25),
            ("Sunday Radio", "Dena Roe", "Field Notes", 3, 15),
            ("Cold Tea", "Pia Lund", "Quiet Rooms", 3, 40),
            ("Grey Light", "Oskar Hale", "Rain Study", 4, 0),
            ("Last Bus", "Dena Roe", "Field Notes", 3, 50),
        ]
        return tracks.enumerated()
            .map { index, track in
                BridgePlaylistEntryRow.board(
                    BoardLibrary.id("Rainy Sunday entry \(index + 1)"),
                    at: index,
                    of: tracks.count,
                    track: BridgeListedTrack(
                        trackId: BoardLibrary.id("\(track.2) \(track.0)"),
                        display: BridgeTrackDisplay(
                            title: track.0,
                            artistLine: .named(track.1),
                            albumId: BoardLibrary.id(track.2),
                            releaseId: BoardLibrary.id("\(track.2) release"),
                            albumTitle: track.2,
                            coverImage: nil
                        ),
                        durationClock: BoardLibrary.clock(UInt32(track.3), UInt32(track.4)),
                        durationMs: (UInt64(track.3) * 60 + UInt64(track.4)) * 1_000,
                        rating: .hidden
                    )
                )
            }
    }()

    private static let lateNight = playlist(
        "Late night",
        tracks: 12,
        minutes: 57,
        sharing: .household,
        covers: ["Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns"]
    )
    private static let kitchenRadio = playlist(
        "Kitchen radio",
        tracks: 40,
        minutes: 164,
        sharing: .household,
        covers: ["Copper Sky", "Winter Kitchen", "Glass Harbor", "Field Recordings"]
    )
    private static let running = playlist(
        "Running",
        tracks: 18,
        minutes: 71,
        sharing: .private,
        covers: ["Small Hours", "Northbound"]
    )
    private static let forAna = playlist(
        "For Ana",
        tracks: 9,
        minutes: 38,
        sharing: .private,
        covers: ["Glass Harbor", "Long Weekend"]
    )

    /// Ana's playlist `name` on the releases of `covers`, as core makes its
    /// picture: four covers in a grid, and the first one alone under four.
    private static func playlist(
        _ name: String,
        tracks: Int,
        minutes: UInt64,
        sharing: BridgeSharing,
        covers: [String]
    ) -> BridgePlaylistSummary {
        BridgePlaylistSummary(
            card: BridgePlaylistCard(
                id: BoardLibrary.id(name),
                name: name,
                sharing: sharing,
                trackCount: BridgeCountLabel(
                    key: "core.library.track_count",
                    count: UInt64(tracks)
                ),
                cover: covers.count < 4
                    ? .single(cover: BoardArtwork.ref(covers[0]))
                    : .grid(covers: covers.map { BoardArtwork.ref($0) })
            ),
            owner: ana,
            yours: true,
            headerSharing: sharing,
            totalDuration: .minutesOnly(minutes: minutes)
        )
    }

    /// One track of a playlist's page: its title, artist and album, and its
    /// length.
    private struct Entry {
        let title: String
        let artist: String
        let album: String
        let minutes: UInt32
        let seconds: UInt32
    }
}

extension BoardPlaylists {
    /// Late night, Kitchen radio, Running and For Ana, all the person's own.
    static let addTargets = [lateNight, kitchenRadio, running, forAna].map(\.card)

    static let playlists = addTargets.map { BridgePlaylistListRow(playlist: $0, yours: true) }
}

extension BridgePlaylistEntryRow {
    /// The entry at `index` of a playlist of `count` entries, which holds
    /// `track` and marks no current track.
    fileprivate static func board(
        _ positionId: String,
        at index: Int,
        of count: Int,
        track: BridgeListedTrack
    ) -> BridgePlaylistEntryRow {
        BridgePlaylistEntryRow(
            positionId: positionId,
            trackRow: BridgeTrackRow(track: track, current: nil),
            number: UInt64(index + 1),
            canMoveUp: index > 0,
            canMoveDown: index < count - 1
        )
    }
}
