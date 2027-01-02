@testable import BaeKitServices
@testable import BaeKitStore
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// The library screen's boards (`ios.library.`, `ios.playback.bar.`,
    /// `ios.errors.alert.`, `ios.activity.`): its views, the bar's states,
    /// and the alerts over it, each with the board's albums, artists or
    /// composers and the board's track in the bar.
    static let libraryScenes: [ShotScene] = [
        ShotScene(id: "ios.library.albums") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.library.albums.empty") {
            albumsScreen(albumsLibrary([], playing: false))
        },
        ShotScene(id: "ios.library.albums.failed") {
            let shot = ShotLibrary()
            let albums: BridgeListQueries<BridgeAlbumAppearance> = shot.awaited(
                .failing(
                    BridgeError.Diagnostic(
                        category: .databaseDamaged,
                        detail: "database disk image is malformed"
                    ),
                    answers: shot.answers
                )
            )
            shot.library = Library(albumList: { _, _ in .unmarked(albums) })
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.library.albums.no-covers") {
            let rows = BoardLibrary.albums.map { row in
                let missing = ["Paper Lanterns", "Glass Harbor", "Field Recordings"]
                guard missing.contains(row.album.title) else { return row }
                var row = row
                row.album.cover = nil
                return row
            }
            return albumsScreen(albumsLibrary(rows))
        },
        ShotScene(id: "ios.library.albums.not-on-this-device") {
            var rows = BoardLibrary.albums
            rows[0].primaryReleaseUnplayable = true
            // The board plays Northbound, 1:28 in, since Low Tide Hours is
            // not on this iPhone.
            return albumsScreen(albumsLibrary(rows, track: .northbound, elapsed: 88))
        },
        // The grid scrolled one row of 239 points, tile, title and spacing,
        // and the 93 points the scroll view reports as its top inset, so the
        // second row sits under the bar as the board draws it.
        ShotScene(id: "ios.library.albums.scrolled") {
            albumsScreen(albumsLibrary(BoardLibrary.albums), scrolledBy: 332)
        },
        ShotScene(id: "ios.library.albums.grouped") {
            albumsScreen(
                albumsLibrary(
                    [
                        BoardLibrary.groupedAlbum("Paper Lanterns", "The Cold Assassins", 1971),
                        BoardLibrary.groupedAlbum("Long Weekend", "The Cold Assassins", 1976),
                        BoardLibrary.groupedAlbum("Late Arrivals", "The Cold Assassins", 1974),
                        BoardLibrary.groupedAlbum("Small Hours", "Tomas Brell", 1965),
                    ],
                    groups: [
                        BoardLibrary.group("The Cold Assassins", first: 0, albums: 3),
                        BoardLibrary.group("Tomas Brell", first: 3, albums: 1),
                    ]
                ),
                grouped: true
            )
        },
        // The grouped grid scrolled until its first row of tiles has gone 18
        // points under the heading's bottom edge, where the grid pins the
        // heading. The board draws the tiles 24 points below the pinned
        // strip, which the grid never shows: it pins the heading only once
        // the tiles are under it, so this is 18 points past the board's 89.
        ShotScene(id: "ios.library.albums.grouped-scrolled") {
            albumsScreen(
                albumsLibrary(
                    [
                        BoardLibrary.groupedAlbum("Low Tide Hours", "Mara Quill", 1992),
                        BoardLibrary.groupedAlbum("Field Recordings", "Mara Quill", 1979),
                        BoardLibrary.groupedAlbum("Northbound", "Mara Quill", 1974),
                        BoardLibrary.groupedAlbum("Driftwood", "Mara Quill", 1972),
                        BoardLibrary.groupedAlbum("Copper Sky", "Odile Fen", 1972),
                        BoardLibrary.groupedAlbum("Winter Kitchen", "Odile Fen", 1971),
                        BoardLibrary.groupedAlbum("Quiet Rooms", "Odile Fen", 1969),
                    ],
                    groups: [
                        BoardLibrary.group("Mara Quill", first: 0, albums: 4),
                        BoardLibrary.group("Odile Fen", first: 4, albums: 3),
                    ]
                ),
                grouped: true,
                scrolledBy: 97
            )
        },
        ShotScene(id: "ios.library.artists") {
            artistsScreen(BoardLibrary.artists)
        },
        ShotScene(id: "ios.library.artists.empty") {
            artistsScreen([])
        },
        ShotScene(id: "ios.library.composers") {
            composersScreen(BoardComposers.composers)
        },
        ShotScene(id: "ios.library.composers.empty") {
            composersScreen([])
        },
        ShotScene(id: "ios.playback.bar.nothing-played") {
            albumsScreen(albumsLibrary(BoardLibrary.albums, playing: false))
        },
        ShotScene(id: "ios.playback.bar.track-removed") {
            let shot = albumsLibrary(BoardLibrary.albums, playing: false)
            shot.playbackStore.apply(
                .playing(
                    track: BridgeNowPlayingTrack(
                        track: BoardAlbum.playingTrack().track,
                        display: .removed
                    )
                )
            )
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.playback.bar.values-failed") {
            let shot = albumsLibrary(BoardLibrary.albums, playing: false)
            shot.playbackStore.failValuesRead(
                BridgeError.Diagnostic(category: .database, detail: "playback values closed")
            )
            return albumsScreen(shot)
        },
        // The track 0:05 in, waiting on storage for the rest.
        ShotScene(id: "ios.playback.bar.waiting-on-cloud") {
            let shot = albumsLibrary(BoardLibrary.albums, playing: false, elapsed: 5)
            shot.playbackStore.apply(
                .loading(
                    track: .prepared(track: BoardAlbum.playingTrack()),
                    waitsOnStorage: true
                )
            )
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.errors.alert.retry") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.messages.perform("reach the cloud") {
                throw BridgeError.Diagnostic(
                    category: .network,
                    detail: "The request timed out."
                )
            }
            return albumsScreen(shot) { shot.messages.shown != nil }
        },
        ShotScene(id: "ios.errors.alert.bug") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.messages.show(
                BridgeError.Diagnostic(
                    category: .internal,
                    detail: "Could not read the album list.\nno such column: albums.sort_title"
                )
            )
            return albumsScreen(shot)
        },
        // The bug's causes go on past the foot of the alert.
        ShotScene(id: "ios.errors.alert.long-causes") {
            let shot = albumsLibrary(BoardLibrary.albums)
            let causes =
                ["Could not read the album list."]
                + Array(repeating: "no such column: albums.sort_title", count: 30)
            shot.messages.show(
                BridgeError.Diagnostic(
                    category: .internal,
                    detail: causes.joined(separator: "\n")
                )
            )
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.errors.alert.play-failed") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.playbackStore.failure = .syncDisconnected
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.errors.alert.play-no-answer") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.playbackStore.failure = .computerNotReached(computer: BoardSync.computer)
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.errors.alert.play-original-missing") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.playbackStore.failure = .originalUnavailable(
                track: "Harbor Lights",
                computer: BoardSync.computer,
                problem: .missing
            )
            return albumsScreen(shot)
        },
        // The problem the Activity sheet listed, opened from the sheet as an
        // alert with its causes.
        ShotScene(id: "ios.activity.sheet.problem-open") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.launchProblems = LaunchProblems(
                signInSettings: DisplayError(
                    line: "The sign-in settings file is missing.",
                    detail: "OAuthConfig: missing client id"
                )
            )
            guard let problem = shot.launchProblems.problems.first else {
                preconditionFailure("a sign-in settings failure is a launch problem")
            }
            shot.messages.show(problem)
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.library.view-menu", touches: "Albums") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.library.avatar-menu", touches: "Your menu") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.library.more-menu", touches: "More") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.activity.sheet.moving", touches: "Activity") {
            activitySheet(
                ActivityShot(
                    ring: .fills(line: .uploading),
                    held: false,
                    failure: nil,
                    syncing: true,
                    uploads: BridgeUploadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 2),
                        wait: nil,
                        paused: false
                    ),
                    pins: BridgeDownloadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 3),
                        wait: nil,
                        paused: false
                    ),
                    movingToThisDevice: nil,
                    metadata: BridgeMetadataActivity(
                        batch: BridgeTransferBatch(done: 3, total: 12),
                        share: 0.25,
                        wait: nil
                    )
                ),
                bars: [.uploads: 0.43, .pins: 0.3]
            )
        },
        ShotScene(id: "ios.activity.sheet.launch-problem", touches: "Activity") {
            activitySheet(
                waitingUploads(failure: nil),
                bars: [.uploads: 0],
                launchProblems: LaunchProblems(
                    signInSettings: DisplayError(
                        line: "The sign-in settings file is missing.",
                        detail: "OAuthConfig: missing client id"
                    )
                )
            )
        },
        ShotScene(id: "ios.activity.sheet.needs-attention", touches: "Activity") {
            activitySheet(
                waitingUploads(
                    failure: BridgeError.Diagnostic(
                        category: .signedOut(provider: .dropbox),
                        detail: "Dropbox refused the refreshed token"
                    )
                ),
                bars: [.uploads: 0]
            )
        },
        ShotScene(id: "ios.activity.sheet.paused", touches: "Activity") {
            activitySheet(
                ActivityShot(
                    ring: nil,
                    held: true,
                    failure: nil,
                    syncing: false,
                    uploads: nil,
                    pins: BridgeDownloadQueueActivity(
                        batch: BridgeTransferBatch(done: 0, total: 2),
                        wait: .transfer(wait: .paused),
                        paused: true
                    ),
                    movingToThisDevice: nil
                ),
                bars: [.pins: 0]
            )
        },
        ShotScene(id: "ios.activity.sheet.status-failed", touches: "Activity") {
            activitySheet(
                nil,
                statusFailure: BridgeError.Diagnostic(
                    category: .database,
                    detail: "no such table: sync_activity"
                )
            )
        },
    ]

    /// The library screen on Albums with sync doing `activity`, each
    /// transfer line's batch `bars` done, launch's `launchProblems`, and the
    /// read of what sync does failing with `statusFailure`; the scene taps
    /// the Activity button to open its sheet.
    private static func activitySheet(
        _ activity: ActivityShot?,
        bars: [BridgeActivityLine: Double] = [:],
        launchProblems: LaunchProblems = .none,
        statusFailure: BridgeError? = nil
    ) -> ShotStage {
        let shot = albumsLibrary(BoardLibrary.albums)
        shot.syncActivity = SyncActivityStore(
            indicator: activity?.indicator,
            syncing: activity?.syncing ?? false,
            uploads: activity?.uploads,
            pins: activity?.pins,
            movingToThisDevice: activity?.movingToThisDevice,
            metadata: activity?.metadata,
            bars: .activityBars(holding: bars)
        )
        if let statusFailure { shot.syncActivity.fail(statusFailure, in: .indicator) }
        shot.launchProblems = launchProblems
        return albumsScreen(shot)
    }

    /// Three releases waiting to upload, none of them sent, while sync
    /// fails with `failure`.
    private static func waitingUploads(failure: BridgeError?) -> ActivityShot {
        ActivityShot(
            ring: nil,
            held: false,
            failure: failure,
            syncing: false,
            uploads: BridgeUploadQueueActivity(
                batch: BridgeTransferBatch(done: 0, total: 3),
                wait: nil,
                paused: false
            ),
            pins: nil,
            movingToThisDevice: nil
        )
    }

    /// A library whose Albums view reads `rows`, grouped under `groups`
    /// when it has any, with `track` playing `elapsed` seconds in when
    /// `playing`.
    static func albumsLibrary(
        _ rows: [BridgeAlbumAppearance],
        groups: [BridgeLibraryBrowseSection] = [],
        playing: Bool = true,
        track: BoardAlbum.Playing = .lowTideHours,
        elapsed: Int64 = 102,
        readsPlaylists: Bool = false
    ) -> ShotLibrary {
        let shot = ShotLibrary(elapsed: elapsed, track: track)
        let albums = shot.awaited(
            BridgeListQueries.fixed(
                rows,
                answers: shot.answers,
                sections: groups,
                extra: .albums(
                    .albumGrid(
                        canShuffle: true,
                        grouped: !groups.isEmpty,
                        everyCardShowsArtistLine: groups.isEmpty
                    )
                )
            )
        )
        if readsPlaylists {
            // A screen with track rows reads the person's playlists for the
            // track menu's Add to playlist….
            let canCreate = shot.awaited(PulledValues.fixed(true))
            shot.library = Library(
                albumList: { _, _ in .unmarked(albums) },
                playlistReads: PlaylistReads(canCreatePlaylist: { canCreate })
            )
        }
        else {
            shot.library = Library(albumList: { _, _ in .unmarked(albums) })
        }
        if playing { shot.playing() }
        return shot
    }

    /// The library screen on Albums, grouped by artist when `grouped`, and
    /// scrolled `scrolledBy` points from its top.
    private static func albumsScreen(
        _ shot: ShotLibrary,
        grouped: Bool = false,
        scrolledBy offset: CGFloat = 0,
        isReady: @escaping @MainActor () -> Bool = { true }
    ) -> ShotStage {
        let browse = LibraryBrowse()
        browse.groupByArtist = grouped
        return shot.stage(
            IosLibraryScreenContainer(browse: browse),
            isReady: isReady,
            isDrawn: { offset == 0 || $0.hasScrolled(to: offset) }
        )
    }

    /// The library screen on Artists, listing `artists`.
    private static func artistsScreen(_ artists: [BridgeArtistSummary]) -> ShotStage {
        let shot = ShotLibrary()
        let list = shot.awaited(BridgeListQueries.fixed(artists, answers: shot.answers))
        shot.library = Library(artistList: { _ in list })
        shot.playing()
        let browse = LibraryBrowse()
        browse.view = .artists
        return shot.stage(IosLibraryScreenContainer(browse: browse))
    }

    /// The library screen on Composers, listing `composers`.
    private static func composersScreen(_ composers: [BridgeComposerSummary]) -> ShotStage {
        let shot = ShotLibrary()
        let list = shot.awaited(BridgeListQueries.fixed(composers, answers: shot.answers))
        shot.library = Library(composerList: { _ in list })
        shot.playing()
        let browse = LibraryBrowse()
        browse.view = .composers
        return shot.stage(IosLibraryScreenContainer(browse: browse))
    }
}

/// What the Activity sheet and button read in a shot, as the store's reads
/// hold it: the indicator's values and each transfer line.
struct ActivityShot {
    let ring: BridgeActivityRing?
    let held: Bool
    let failure: BridgeError?
    let syncing: Bool
    let uploads: BridgeUploadQueueActivity?
    let pins: BridgeDownloadQueueActivity?
    let movingToThisDevice: BridgeDownloadQueueActivity?
    var metadata: BridgeMetadataActivity?

    var indicator: BridgeSyncIndicator {
        BridgeSyncIndicator(
            ring: ring,
            held: held,
            metadataWaiting: metadata?.wait != nil,
            failure: failure,
            fullDisk: nil
        )
    }
}
