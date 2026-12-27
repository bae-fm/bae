import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
enum PlaybackInteractionWindow {
    /// Opens the playback panes alone (`PlaybackPanesScreen`) over a fake
    /// core that plays `current`, with the side pane on `pane` when one is
    /// given, and runs `body` once the window has settled. Without
    /// `owesQueueStatus`, the fake owes no queue status, so the app has not
    /// read one until the test owes it. `reducesMotion` turns Reduce Motion on
    /// or off for the panes, and nil keeps the Mac's setting.
    static func open(
        playing: Bool = false,
        positionMs: Int64 = 5_000,
        muted: Bool = false,
        repeatMode: BridgeRepeatMode = .off,
        shuffled: Bool = false,
        castEnabled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        upcoming: [BridgeQueueEntry] = [],
        owesQueueStatus: Bool = true,
        pane: SidePaneTab? = nil,
        history: FakeHistory? = nil,
        reducesMotion: Bool? = nil,
        _ body: (FakePlayback, HarnessWindow, OwedAnswers) async throws -> Void
    ) async throws {
        try await withPlayback(
            albums: library,
            playing: playing,
            positionMs: positionMs,
            muted: muted,
            repeatMode: repeatMode,
            shuffled: shuffled,
            castEnabled: castEnabled,
            upNext: upNext,
            upcoming: upcoming,
            owesQueueStatus: owesQueueStatus,
            history: history
        ) { app in
            try await HarnessWindow.open(on: app) {
                PlaybackPanesScreen().reducingMotion(reducesMotion)
            } _: { run in
                try await show(pane, in: run)
                try await body(app.handle.fakePlayback, run, app.line)
            }
        }
    }

    /// Opens the main window over a fake core, for a test of how the grid
    /// gives way to the side pane, with more albums than the window shows
    /// when `scrollsGrid`, and runs `body` as `open` does.
    static func openWithGrid(
        pane: SidePaneTab? = nil,
        scrollsGrid: Bool = false,
        castEnabled: Bool = false,
        playlists: FakePlaylistState = FakePlaylistState(),
        albumTrackIds: [String]? = nil,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (GridWindow, OwedAnswers) async throws -> Void
    ) async throws {
        try await withPlayback(
            albums: scrollsGrid ? scrollingLibrary : library,
            castEnabled: castEnabled,
            playlists: playlists,
            albumTrackIds: albumTrackIds
        ) { app in
            try await GridWindow.open(
                .landscape,
                on: app,
                debounceClock: debounceClock
            ) { run in
                try await show(pane, in: run)
                try await body(run, app.line)
            }
        }
    }

    /// Opens the main window with the side pane on the list of `playlists`,
    /// whose fake core names `albumTrackIds` as the tracks of a drop, and
    /// runs `body` as `open` does.
    static func openPlaylists(
        _ playlists: FakePlaylistState = .household(),
        albumTrackIds: [String]? = nil,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (GridWindow, OwedAnswers) async throws -> Void
    ) async throws {
        try await openWithGrid(
            pane: .playlists,
            playlists: playlists,
            albumTrackIds: albumTrackIds,
            debounceClock: debounceClock,
            body
        )
    }

    /// The same window with the page of the playlist `name` open.
    static func openPlaylistPage(
        _ name: String = "Night Drive",
        of playlists: FakePlaylistState = .household(),
        albumTrackIds: [String]? = nil,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (GridWindow, OwedAnswers) async throws -> Void
    ) async throws {
        try await openPlaylists(
            playlists,
            albumTrackIds: albumTrackIds,
            debounceClock: debounceClock
        ) {
            run,
            line in
            try await run.openPlaylistPage(name)
            try await body(run, line)
        }
    }

    /// Runs `body` with a fake core paused or playing on `current`, whose
    /// queue holds `upNext` and `upcoming`.
    private static func withPlayback(
        albums: [FakeAlbumPage],
        playing: Bool = false,
        positionMs: Int64 = 5_000,
        muted: Bool = false,
        repeatMode: BridgeRepeatMode = .off,
        shuffled: Bool = false,
        castEnabled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        upcoming: [BridgeQueueEntry] = [],
        owesQueueStatus: Bool = true,
        history: FakeHistory? = nil,
        playlists: FakePlaylistState = FakePlaylistState(),
        albumTrackIds: [String]? = nil,
        _ body: (FakeApp) async throws -> Void
    ) async throws {
        func seedReceivers(in app: FakeApp) {
            if castEnabled { app.handle.fakePlayback.seedCastReceivers([]) }
        }

        try await FakeApp.with(
            albums: albums,
            history: history,
            config: .fake(castEnabled: castEnabled),
            playlists: playlists,
            albumTrackIds: albumTrackIds,
            prepare: seedReceivers
        ) { app in
            let playback = app.handle.fakePlayback
            playback.oweNowPlaying(
                current,
                playing: playing,
                volume: 0.25,
                muted: muted
            )
            playback.timeline.owe(line(for: current, at: positionMs))
            if owesQueueStatus {
                playback.queueStatus.owe(
                    status(
                        repeatMode: repeatMode,
                        shuffled: shuffled,
                        upNext: upNext,
                        hasContext: !upcoming.isEmpty
                    )
                )
            }
            playback.upNext.owe(upNext)
            playback.upcoming = shuffled ? Array(upcoming.reversed()) : upcoming
            try await body(app)
        }
    }

    /// Opens the side pane on `pane`, when one is given, and returns once the
    /// window has settled.
    private static func show(_ pane: SidePaneTab?, in run: HarnessWindow)
        async throws
    {
        if let pane {
            run.target.uiStore.openSidePane(pane)
        }
        try await run.settled()
    }

    private static let album = FakeAlbumPage.album(
        number: 40,
        tracks: 3,
        hasCover: false
    )
    private static let library =
        (1...12)
        .map {
            FakeAlbumPage.album(number: $0, tracks: 1, hasCover: false)
        } + [album]
    private static let scrollingLibrary =
        library
        + (13...36)
        .map {
            FakeAlbumPage.album(number: $0, tracks: 1, hasCover: false)
        }

    static let previous = listed(on: album, at: 0)
    static let current = listed(on: album, at: 1)
    static let next = listed(on: album, at: 2)

    static func queueTrack(_ index: Int) -> BridgeListedTrack {
        listed(on: library[index], at: 0)
    }

    private static func listed(on page: FakeAlbumPage, at index: Int)
        -> BridgeListedTrack
    {
        let row = page.page.trackList.trackGroups[0].tracks[index]
        return BridgeListedTrack(
            trackId: row.id,
            display: BridgeTrackDisplay(
                title: row.title,
                artistLine: row.displayArtist ?? page.album.artistLine,
                albumId: page.album.id,
                releaseId: page.release.id,
                albumTitle: page.album.title,
                coverImage: page.album.cover
            ),
            durationClock: row.durationClock,
            durationMs: FakeAlbumPage.runTrackDurationMs,
            rating: row.rating
        )
    }

    /// The request Go to Now Playing sends: the playing track's album, at
    /// the track.
    static let reveal = AlbumReveal(
        albumId: current.display.albumId,
        trackId: current.trackId
    )

    /// Expects the window to have asked for the playing track's album, on
    /// the track's release, once.
    static func expectRevealed(
        by reveals: RecordedReveals,
        in run: HarnessWindow
    ) async throws {
        try await reveals.expect(reveal)
        let uiStore = run.target.uiStore
        #expect(uiStore.selectedAlbumId == current.display.albumId)
        #expect(
            uiStore.selectedReleaseIdByAlbum[current.display.albumId]
                == current.display.releaseId
        )
    }

    static func status(
        repeatMode: BridgeRepeatMode = .off,
        shuffled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        hasContext: Bool = false
    ) -> BridgeQueueStatus {
        .fake(
            hasUpNext: !upNext.isEmpty,
            hasContext: hasContext,
            repeatMode: repeatMode,
            shuffled: shuffled,
            sourceTitle: album.album.title,
            hasPrevious: hasContext
        )
    }

    static func line(
        for track: BridgeListedTrack,
        at position: Int64,
        seeks: UInt64 = 0
    ) -> BridgePlaybackTimeline {
        FakePlaybackState.timeline(
            trackId: track.trackId,
            durationMs: track.durationMs,
            positionMs: position,
            seeks: seeks
        )
    }
}

extension FakePlayback {
    func oweNowPlaying(
        _ listed: BridgeListedTrack,
        playing: Bool,
        volume: Float,
        muted: Bool
    ) {
        let track = BridgeNowPlayingTrack.fake(listed)
        oweState(
            playing
                ? .playing(track: track)
                : .paused(track: track, reason: .manual),
            volume: volume,
            muted: muted
        )
    }

    /// Owes a playback value of `state` on this device.
    func oweState(
        _ state: BridgePlaybackValueState,
        volume: Float = 0.25,
        muted: Bool = false
    ) {
        owePlaybackValues(
            BridgePlaybackValues(
                state: state,
                volume: volume,
                isMuted: muted,
                remote: .local,
                failure: nil
            )
        )
    }
}

extension HarnessWindow {
    func checkPlaybackInteraction(
        _ interaction: Interaction,
        on line: OwedAnswers,
        call expected: RecordedCall? = nil,
        answer: (() async throws -> Void)? = nil,
        perform: () async throws -> Void,
        shows: () async throws -> Void
    ) async throws {
        let mark = line.calls.all.count
        let over = try await overBudget(
            interaction,
            performing: {
                try await perform()
                if answer != nil, let expected {
                    try await Wait.until("core to receive \(expected)") {
                        line.calls.all.dropFirst(mark).contains(expected)
                    }
                }
                if let answer {
                    try await settled()
                    try await answer()
                }
            }
        )
        #expect(
            over.isEmpty,
            "\(interaction):\n\(over.joined(separator: "\n"))"
        )
        if let expected {
            // Any playback command but the expected one fails; reads come and
            // go.
            let observed = line.calls.all.dropFirst(mark)
                .filter {
                    $0.name == expected.name
                        || FakePlayback.commandNames.contains($0.name)
                }
            #expect(observed == [expected])
        }
        try await shows()
    }

    /// Delivers press and release as separate events so the pressed appearance
    /// settles before the control handles release.
    func pressAndRelease(at point: CGPoint) async throws {
        let location = inWindow(point)
        try HostedInput.sendPointer(.leftMouseDown, at: location, in: window)
        do {
            try await settled()
        }
        catch {
            try HostedInput.sendPointer(.leftMouseUp, at: location, in: window)
            throw error
        }
        try HostedInput.sendPointer(.leftMouseUp, at: location, in: window)
    }
}
