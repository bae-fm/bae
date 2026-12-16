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
    static func open(
        playing: Bool = false,
        positionMs: Int64 = 5_000,
        muted: Bool = false,
        repeatMode: BridgeRepeatMode = .off,
        shuffled: Bool = false,
        castEnabled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        upcoming: [BridgeQueueEntry] = [],
        pane: SidePaneTab? = nil,
        scrollsGrid: Bool = false,
        history: FakeHistory? = nil,
        _ body: (FakePlayback, GridWindow, OwedAnswers) async throws -> Void
    ) async throws {
        func seedReceivers(in app: FakeApp) {
            if castEnabled { app.handle.fakePlayback.seedCastReceivers([]) }
        }

        try await FakeApp.with(
            albums: scrollsGrid ? scrollingLibrary : library,
            history: history,
            config: .fake(castEnabled: castEnabled),
            playlists: FakePlaylistState(),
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
            playback.queueStatus.owe(
                status(
                    repeatMode: repeatMode,
                    shuffled: shuffled,
                    upNext: upNext,
                    hasContext: !upcoming.isEmpty,
                    hasPrevious: !upcoming.isEmpty
                )
            )
            playback.upNext.owe(upNext)
            playback.upcoming = shuffled ? Array(upcoming.reversed()) : upcoming
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.focus()
                if let pane {
                    run.target.uiStore.openSidePane(pane)
                }
                try await run.settled()
                try await body(playback, run, app.line)
            }
        }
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

    static var revealCall: RecordedCall {
        let id = BridgeAlbumDetailRequest(
            albumId: current.display.albumId,
            chosenReleaseId: current.display.releaseId,
            trackId: nil
        )
        return RecordedCall("albumTrackList.setId", "\(id)")
    }

    static func status(
        repeatMode: BridgeRepeatMode = .off,
        shuffled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        hasContext: Bool = false,
        hasPrevious: Bool = false
    ) -> BridgeQueueStatus {
        .fake(
            upNextCount: UInt32(upNext.count),
            hasContext: hasContext,
            repeatMode: repeatMode,
            shuffled: shuffled,
            sourceTitle: album.album.title,
            hasPrevious: hasPrevious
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
        let track = BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: listed.trackId,
                durationMs: listed.durationMs
            ),
            display: .library(track: listed)
        )
        owePlaybackValues(
            BridgePlaybackValues(
                state: playing
                    ? .playing(track: track)
                    : .paused(track: track, reason: .manual),
                volume: volume,
                isMuted: muted,
                remote: .local,
                failure: nil
            )
        )
    }
}

extension GridWindow {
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
            let observed = line.calls.all.dropFirst(mark)
                .filter { $0.name == expected.name }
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
