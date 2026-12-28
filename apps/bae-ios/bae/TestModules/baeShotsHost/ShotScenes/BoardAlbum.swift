import BaeKit
import Foundation

/// The album the library boards open, Low Tide Hours by Mara Quill, and
/// its fourth track, which plays in the bar of every library board.
enum BoardAlbum {
    /// The tracks of Low Tide Hours, with their lengths in seconds, as the
    /// album boards list them.
    private static let lowTideHoursTracks: [(String, UInt64)] = [
        ("Harbor Lights", 272), ("The Long Way Home", 312),
        ("Second Floor", 225), ("Low Tide Hours", 303),
        ("Tin Roof", 341), ("Margins", 295),
        ("Weather Report Card", 276), ("Old Dog", 177),
        ("Night Ferry", 276), ("Slow Morning", 622),
    ]

    /// The id of the track the bar plays, Low Tide Hours' fourth.
    static let playingTrackId = trackId(4)

    /// Low Tide Hours by Mara Quill, a 1992 CD on Harbor Records, its ten
    /// tracks under no heading.
    static let lowTideHours = albumDetail(
        media: .worded(label: .verbatim(text: "CD")),
        groups: [trackGroup(nil, numbers: 1...10, positions: 1...10)]
    )

    /// The album the long-name boards draw: Low Tide Hours' tracks under a
    /// title too long for the bar.
    static let longName = albumDetail(
        title: "Songs for the Long Way Round the Harbor",
        media: .worded(label: .verbatim(text: "CD")),
        groups: [trackGroup(nil, numbers: 1...10, positions: 1...10)]
    )

    /// Low Tide Hours on vinyl: its tracks under Side A and Side B, five
    /// each.
    static let lowTideHoursOnVinyl = albumDetail(
        media: .worded(label: .localized(key: "core.pressing.medium.vinyl")),
        groups: [
            trackGroup(.sided(sideLetter: "A"), numbers: 1...5, positions: 1...5),
            trackGroup(.sided(sideLetter: "B"), numbers: 6...10, positions: 1...5),
        ]
    )

    /// A track the boards play in the bar: its id, the album whose title it
    /// shares, its artist (Mara Quill unless the board names another), and its
    /// length.
    struct Playing {
        let trackId: String
        let album: String
        let durationMs: UInt64
        var artist = "Mara Quill"
        /// The track's title where it differs from its album's.
        var title: String?

        /// Low Tide Hours, 5:03, which most boards play.
        static let lowTideHours = Playing(
            trackId: playingTrackId,
            album: "Low Tide Hours",
            durationMs: 303_000
        )
        /// Glass Weather by Juno Vale, 4:41, which the person boards play.
        static let glassWeather = Playing(
            trackId: BoardLibrary.id("Glass Weather track"),
            album: "Glass Weather",
            durationMs: 281_000,
            artist: "Juno Vale"
        )
        /// Low Tide Hours' fourth track on the long-name album, 5:03.
        static let onLongNameAlbum = Playing(
            trackId: playingTrackId,
            album: "Songs for the Long Way Round the Harbor",
            durationMs: 303_000,
            title: "Low Tide Hours"
        )
        /// Window Seat on Quiet Rooms by Pia Lund, 4:10, which the boards
        /// play under the playlist whose tracks have no cover.
        static let windowSeat = Playing(
            trackId: BoardLibrary.id("Window Seat track"),
            album: "Quiet Rooms",
            durationMs: 250_000,
            artist: "Pia Lund",
            title: "Window Seat"
        )
        /// Northbound, 4:51, which the boards play while Low Tide Hours is
        /// not on this iPhone.
        static let northbound = Playing(
            trackId: BoardLibrary.id("Northbound track"),
            album: "Northbound",
            durationMs: 291_000
        )
    }

    /// `playing`'s place in the bar, with its album's cover or without.
    static func playingTrack(
        _ playing: Playing = .lowTideHours,
        cover: Bool = true
    ) -> BridgeNowPlayingTrack {
        BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: playing.trackId,
                durationMs: playing.durationMs
            ),
            display: .library(
                track: BridgeListedTrack(
                    trackId: playing.trackId,
                    display: BridgeTrackDisplay(
                        title: playing.title ?? playing.album,
                        artistLine: .named(playing.artist),
                        albumId: BoardLibrary.id(playing.album),
                        releaseId: BoardLibrary.id("\(playing.album) release"),
                        albumTitle: playing.album,
                        coverImage: cover ? BoardArtwork.ref(playing.album) : nil
                    ),
                    durationClock: BridgeDurationClock(
                        negative: false,
                        hours: nil,
                        minutes: 0,
                        seconds: 0
                    ),
                    durationMs: 0,
                    rating: .hidden
                )
            )
        )
    }

    private static func trackId(_ number: Int) -> String {
        BoardLibrary.id("Low Tide Hours track \(number)")
    }

    /// The tracks numbered `numbers` of Low Tide Hours, each showing its
    /// place in `positions`, under `side`.
    private static func trackGroup(
        _ heading: BridgeSideHeading?,
        numbers: ClosedRange<Int>,
        positions: ClosedRange<Int>
    ) -> BridgeTrackGroup {
        let tracks = zip(numbers, positions)
            .map { number, position in
                let (title, seconds) = lowTideHoursTracks[number - 1]
                return BridgeTrack(
                    id: trackId(number),
                    title: title,
                    durationClock: BridgeDurationClock(
                        negative: false,
                        hours: nil,
                        minutes: UInt32(seconds / 60),
                        seconds: UInt32(seconds % 60)
                    ),
                    displayArtist: nil,
                    positionText: String(position),
                    rating: .stars(mine: nil),
                    current: nil
                )
            }
        return BridgeTrackGroup(
            heading: heading,
            tracks: tracks,
            totalDuration: nil,
            secondColumnStart: nil
        )
    }

    /// Low Tide Hours, or the album `title` names with Low Tide Hours'
    /// cover, on Harbor Records, catalog number HR-1042, released in the US,
    /// on `media`, its tracks in `groups`.
    private static func albumDetail(
        title: String = "Low Tide Hours",
        media: BridgeFactTerm,
        groups: [BridgeTrackGroup]
    ) -> BoardAlbumDetail {
        let album = BoardLibrary.bridgeAlbum(title, "Mara Quill", 1992, cover: true)
        let release = BridgeRelease(
            id: album.primaryReleaseId,
            albumId: album.id,
            name: .named(name: "Low Tide Hours"),
            editionTerms: [
                .labels(
                    labels: [
                        BridgeEditionLabel(name: "Harbor Records", catalogNumbers: ["HR-1042"])
                    ]
                ),
                .worded(label: .localized(key: "core.pressing.country.us")),
            ],
            mediaTerms: [media],
            pressingDetails: [],
            galleryItemCount: 0,
            playability: .playable,
            offersPlayback: true,
            totalDuration: .minutesOnly(minutes: 52),
            cover: album.cover,
            discogsPage: nil
        )
        return BoardAlbumDetail(
            album: album,
            releases: [release],
            shownRelease: release,
            shownReleaseIndex: 0,
            shownReleaseCanBecomePrimary: false,
            showsReleaseChoices: false,
            rating: .stars(mine: nil, raters: nil),
            trackGroups: groups,
            storage: BridgeReleaseStorageBand(
                storageState: .onOneDevice,
                storageActions: [],
                change: nil,
                transitioning: false,
                unplayableLine: nil,
                showsTransferLines: false,
                downloadStatus: nil,
                moveToThisDeviceError: nil,
                moveFailure: nil
            )
        )
    }
}

/// A board album as its page's four reads return it together: the album, its
/// releases, the release the page shows and that release's tracks by side.
struct BoardAlbumDetail {
    var album: BridgeAlbum
    var releases: [BridgeRelease]
    var shownRelease: BridgeRelease
    var shownReleaseIndex: UInt32
    var shownReleaseCanBecomePrimary: Bool
    var showsReleaseChoices: Bool
    var rating: BridgeAlbumRating
    var trackGroups: [BridgeTrackGroup]
    /// What the shown release's storage read returns.
    var storage: BridgeReleaseStorageBand

    /// What the head read returns.
    var head: BridgeAlbumHead {
        BridgeAlbumHead(album: album, rating: rating)
    }

    /// What the release choices read returns.
    var choices: BridgeAlbumReleaseChoices {
        BridgeAlbumReleaseChoices(
            releases: releases.map {
                BridgeReleaseChoice(id: $0.id, name: $0.name, holdsCurrentTrack: false)
            },
            shownReleaseIndex: shownReleaseIndex,
            shownReleaseCanBecomePrimary: shownReleaseCanBecomePrimary,
            showsReleaseChoices: showsReleaseChoices
        )
    }

    /// What the track list read returns while `playingTrackId` plays: that
    /// track's row marked playing, as core's read marks it.
    func trackList(playing playingTrackId: String) -> BridgeAlbumTrackList {
        let groups = trackGroups.map { group in
            var group = group
            group.tracks = group.tracks.map { track in
                var track = track
                track.current = track.id == playingTrackId ? .playing : nil
                return track
            }
            return group
        }
        return BridgeAlbumTrackList(
            trackGroups: groups,
            revealedPlace: nil
        )
    }
}
