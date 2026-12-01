import BaeKit
import Foundation

/// The playlists the playlists boards show, Ana's, and Late night's page.
enum BoardPlaylists {
    /// Ana, who owns every playlist the boards show.
    private static let ana = BridgePersonRef(
        person: "Ana",
        name: "Ana",
        initials: "A",
        avatarVersion: "1"
    )

    /// Late night, Kitchen radio, Running and For Ana, all the person's own,
    /// which they can add tracks to and can add to.
    static let listing: BridgePlaylistListing = {
        let playlists = [lateNight, kitchenRadio, running, forAna]
        return BridgePlaylistListing(
            listed: playlists,
            addTargets: playlists,
            total: UInt64(playlists.count),
            addTargetCount: UInt64(playlists.count),
            canCreate: true
        )
    }()

    /// Late night's page: its twelve tracks, in the order the board lists
    /// them.
    static let lateNightDetail: BridgePlaylistDetail = {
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
        return BridgePlaylistDetail(
            summary: lateNight,
            entries: entries.enumerated()
                .map { index, entry in
                    BridgePlaylistEntryRow(
                        positionId: BoardLibrary.id("Late night entry \(index + 1)"),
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
                            rating: .hidden
                        ),
                        number: UInt64(index + 1),
                        canMoveUp: index > 0,
                        canMoveDown: index < entries.count - 1
                    )
                },
            empty: false
        )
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

    /// Ana's playlist `name`, with `covers` in its picture: one cover alone,
    /// else up to four in a grid.
    private static func playlist(
        _ name: String,
        tracks: Int,
        minutes: UInt64,
        sharing: BridgeSharing,
        covers: [String]
    ) -> BridgePlaylistSummary {
        BridgePlaylistSummary(
            id: BoardLibrary.id(name),
            name: name,
            sharing: sharing,
            owner: ana,
            yours: true,
            headerSharing: sharing,
            trackCount: BridgeCountLabel(key: "core.library.track_count", count: UInt64(tracks)),
            totalDuration: .minutesOnly(minutes: minutes),
            cover: covers.count == 1
                ? .single(cover: BoardArtwork.ref(covers[0]))
                : .grid(covers: covers.map { BoardArtwork.ref($0) })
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
