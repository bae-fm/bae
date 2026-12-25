import BaeKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The main window while a track plays in its playback bar.
@MainActor
@Suite("The playback bar beside the grid", .serialized)
struct PlaybackBarTests {
    @Test("A new playback position draws the bar and no card of the grid")
    func aStillGridBesideAPlayingBarRendersNoTile() async throws {
        let track = BridgeNowPlayingTrack.fake(
            FakeAlbumPage.twelveDiscsFirstTrack
        )
        try await GridWindow.openFake(.landscape) { run in
            run.app.handle.deliverPlayback(.fakePlaying(track))
            run.app.handle.deliverTimeline(
                FakePlaybackState.timeline(of: track, positionMs: 60_000)
            )
            try await run.settled("the bar to show the position") {
                try run.lists("1:00")
            }
            let passes = run.recording.passes().count

            try await run.checkBudget(.changePlaybackPosition) {
                run.app.handle.deliverTimeline(
                    FakePlaybackState.timeline(of: track, positionMs: 120_000)
                )
                try await run.settled("the bar to show the new position") {
                    try run.lists("2:00")
                }
            }

            #expect(run.recording.passes().count == passes)
        }
    }
}
