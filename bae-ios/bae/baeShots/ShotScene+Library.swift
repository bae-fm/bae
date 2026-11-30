import SwiftUI

@testable import BaeKit
@testable import baeViews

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
            shot.library = Library(albumList: { _, _ in albums })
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
        // The grid scrolled to its foot, so its title sits in the bar.
        ShotScene(id: "ios.library.albums.scrolled") {
            albumsScreen(albumsLibrary(BoardLibrary.albums), scrolled: true)
        },
        ShotScene(id: "ios.library.albums.grouped") {
            albumsScreen(
                albumsLibrary(
                    [
                        BoardLibrary.groupedAlbum("Paper Lanterns", "The Slow Orchards", 1971),
                        BoardLibrary.groupedAlbum("Salt and Cedar", "The Slow Orchards", 1976),
                        BoardLibrary.groupedAlbum("Late Arrivals", "The Slow Orchards", 1974),
                        BoardLibrary.groupedAlbum("Small Hours", "Tomas Brell", 1965),
                    ],
                    groups: [
                        BoardLibrary.group("The Slow Orchards", first: 0, albums: 3),
                        BoardLibrary.group("Tomas Brell", first: 3, albums: 1),
                    ]
                ),
                grouped: true
            )
        },
        // The grouped grid scrolled to its foot, its artist's heading
        // pinned under the bar.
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
                scrolled: true
            )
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
                    detail: "connection to the storage endpoint timed out"
                )
            }
            return albumsScreen(shot) { shot.messages.shown != nil }
        },
        ShotScene(id: "ios.errors.alert.bug") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.messages.show(
                BridgeError.Diagnostic(
                    category: .internal,
                    detail: "no such column: albums.sort_title"
                )
            )
            return albumsScreen(shot)
        },
        ShotScene(id: "ios.errors.alert.play-failed") {
            let shot = albumsLibrary(BoardLibrary.albums)
            shot.playbackStore.failure = .syncDisconnected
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
        ShotScene(id: "ios.library.view-menu", taps: "Albums") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.library.avatar-menu", taps: "Your menu") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.settings.add-device", taps: ["Your menu", "Add device"]) {
            addDeviceScreen(.waiting(request: nil))
        },
        ShotScene(id: "ios.settings.add-device.request", taps: ["Your menu", "Add device"]) {
            addDeviceScreen(
                .waiting(
                    request: PreviewAddDeviceRequest(
                        BridgeAddDeviceRequestInfo(
                            deviceName: "Tablet",
                            confirmation: "412 778"
                        )
                    )
                )
            )
        },
        ShotScene(id: "ios.settings.add-device.added", taps: ["Your menu", "Add device"]) {
            addDeviceScreen(.ended(end: .added(name: "Tablet")))
        },
        ShotScene(id: "ios.settings.add-device.ended", taps: ["Your menu", "Add device"]) {
            addDeviceScreen(.ended(end: .expired))
        },
        ShotScene(id: "ios.library.more-menu", taps: "More") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.library.avatar-menu", taps: "Your menu") {
            albumsScreen(albumsLibrary(BoardLibrary.albums))
        },
        ShotScene(id: "ios.activity.sheet.moving", taps: "Activity") {
            activitySheet(
                BridgeSyncActivity(
                    moving: true,
                    held: false,
                    failure: nil,
                    syncing: true,
                    uploads: BridgeUploadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 2),
                        wait: nil
                    ),
                    pins: BridgeDownloadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 3),
                        wait: nil,
                        paused: false
                    ),
                    movingToThisDevice: nil
                ),
                bars: [.uploads: 0.43, .pins: 0.3]
            )
        },
        ShotScene(id: "ios.activity.sheet.launch-problem", taps: "Activity") {
            activitySheet(
                waitingUploads(failure: nil),
                launchProblems: LaunchProblems(
                    signInSettings: DisplayError(
                        line: "The sign-in settings file is missing.",
                        detail: "OAuthConfig: missing client id"
                    )
                )
            )
        },
        ShotScene(id: "ios.activity.sheet.needs-attention", taps: "Activity") {
            activitySheet(
                waitingUploads(
                    failure: BridgeError.Diagnostic(
                        category: .signedOut(provider: .dropbox),
                        detail: "Dropbox refused the refreshed token"
                    )
                )
            )
        },
        ShotScene(id: "ios.activity.sheet.paused", taps: "Activity") {
            activitySheet(
                BridgeSyncActivity(
                    moving: false,
                    held: true,
                    failure: nil,
                    syncing: false,
                    uploads: nil,
                    pins: BridgeDownloadQueueActivity(
                        batch: BridgeTransferBatch(done: 0, total: 2),
                        wait: .paused,
                        paused: true
                    ),
                    movingToThisDevice: nil
                ),
                bars: [.pins: 0]
            )
        },
        ShotScene(id: "ios.activity.sheet.status-failed", taps: "Activity") {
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
        _ activity: BridgeSyncActivity?,
        bars: [BridgeActivityLine: Double] = [:],
        launchProblems: LaunchProblems = .none,
        statusFailure: BridgeError? = nil
    ) -> ShotStage {
        let shot = albumsLibrary(BoardLibrary.albums)
        shot.syncActivity = SyncActivityStore(
            activity: activity,
            bars: .activityBars(
                holding: Dictionary(
                    uniqueKeysWithValues: bars.map { (String($0.key.rawValue), $0.value) }
                )
            )
        )
        if let statusFailure { shot.syncActivity.fail(statusFailure) }
        shot.launchProblems = launchProblems
        return albumsScreen(shot)
    }

    /// Three releases waiting to upload, none of them sent, while sync
    /// fails with `failure`.
    private static func waitingUploads(failure: BridgeError?) -> BridgeSyncActivity {
        BridgeSyncActivity(
            moving: false,
            held: false,
            failure: failure,
            syncing: false,
            uploads: BridgeUploadQueueActivity(
                batch: BridgeTransferBatch(done: 0, total: 3),
                wait: nil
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
        elapsed: Int64 = 102
    ) -> ShotLibrary {
        let shot = ShotLibrary(elapsed: elapsed, track: track)
        let albums = shot.awaited(
            BridgeListQueries.fixed(
                rows,
                answers: shot.answers,
                sections: groups,
                extra: .albumGrid(
                    canShuffle: true,
                    grouped: !groups.isEmpty,
                    everyCardShowsArtistLine: groups.isEmpty
                )
            )
        )
        shot.library = Library(albumList: { _, _ in albums })
        if playing { shot.playing() }
        return shot
    }

    /// The library screen on Albums, grouped by artist when `grouped`, and
    /// scrolled to the grid's foot when `scrolled`.
    private static func albumsScreen(
        _ shot: ShotLibrary,
        grouped: Bool = false,
        scrolled: Bool = false,
        isReady: @escaping @MainActor () -> Bool = { true }
    ) -> ShotStage {
        let browse = LibraryBrowse()
        browse.groupByArtist = grouped
        return shot.stage(
            IosLibraryScreenContainer(browse: browse)
                .defaultScrollAnchor(scrolled ? .bottom : nil),
            isReady: isReady
        )
    }

    /// The library screen with Add device open from the person's menu, over
    /// a pairing whose status is `status`: its code until a request comes.
    private static func addDeviceScreen(_ status: BridgeAddDeviceStatus) -> ShotStage {
        let shot = albumsLibrary(BoardLibrary.albums)
        shot.membership = MembershipStore.stub(
            people: BoardLibrary.ana,
            selfIsAdmin: true,
            addDeviceStatus: status
        )
        let code = "CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
        shot.sync = Sync(
            addDevice: AddDeviceCalls(
                start: { BridgeAddDevice(id: "pairing", code: code, qrText: code) }
            )
        )
        return albumsScreen(shot)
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
