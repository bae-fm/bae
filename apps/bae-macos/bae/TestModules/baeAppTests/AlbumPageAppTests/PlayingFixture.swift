import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeGridTestSupport
@testable import baeTestSupport

/// Playback starts paused on the 38th track of the grid's first album. The
/// timeline gives the position within the track, past its pregap.
@MainActor
enum PlayingFixture {
    private static let album = playingAlbum()
    static let pregapTrack = listedTrack(index: 37, durationMs: 10_000)
    static let trackBefore = listedTrack(index: 36, durationMs: 3_000)

    static func open(
        _ body: (GridWindow, FakePlayback) async throws -> Void
    ) async throws {
        let albums = [album] + FakeAlbumPage.runLibrary().dropFirst()
        func seed(_ app: FakeApp) {
            let playback = app.handle.fakePlayback
            owe(pregapTrack, positionMs: 5_000, to: playback)
            playback.queueStatus.owe(.fake(hasContext: true, hasPrevious: true))
        }
        try await FakeApp.with(
            albums: albums,
            cover: FakeAlbumPage.runCover,
            prepare: seed
        ) { app in
            try await GridWindow.open(.landscape, on: app) { run in
                try await body(run, app.handle.fakePlayback)
            }
        }
    }

    static func owe(
        _ track: BridgeListedTrack,
        positionMs: Int64,
        to playback: FakePlayback
    ) {
        playback.owePlaybackValues(.fakePaused(.fake(track)))
        playback.timeline.owe(
            FakePlaybackState.timeline(
                of: .fake(track),
                positionMs: positionMs
            )
        )
    }

    private static func playingAlbum() -> FakeAlbumPage {
        let base = FakeAlbumPage.album(number: 39, tracks: 40)
        var groups = base.page.trackList.trackGroups
        groups[0].tracks[36].title = "Opening Track"
        groups[0].tracks[36].durationClock = .length(ms: 3_000)
        groups[0].tracks[37].title = "Pregap Track"
        groups[0].tracks[37].durationClock = .length(ms: 10_000)
        return FakeAlbumPage(
            album: base.album,
            release: base.release,
            trackGroups: groups
        )
    }

    private static func listedTrack(index: Int, durationMs: UInt64)
        -> BridgeListedTrack
    {
        album.listedTrack(album.page.tracks[index], durationMs: durationMs)
    }
}
