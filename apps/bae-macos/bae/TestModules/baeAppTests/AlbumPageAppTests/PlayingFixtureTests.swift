import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeGridTestSupport

/// The now-playing bar shows the paused track and the clock the fake sends.
@MainActor
@Suite("The playing album")
struct PlayingFixtureTests {
    @Test("The app opens paused on the playing track, and Previous steps back")
    func opensPausedAndPreviousStepsBack() async throws {
        try await PlayingFixture.open { run, playback in
            let current = PlayingFixture.pregapTrack
            let previous = PlayingFixture.trackBefore
            #expect(try run.isPlaying(current.display.title))
            #expect(try run.element(named: "Play", as: .button) != nil)
            #expect(try run.lists("0:05"))

            let line = try #require(run.fake).line
            let before = line.calls.all.count
            try run.press("Previous")
            try await run.settled("core to receive Previous") {
                line.calls.all.dropFirst(before)
                    .contains(RecordedCall("previousTrack"))
            }
            playback.timeline.owe(
                FakePlaybackState.timeline(
                    of: .fake(current),
                    positionMs: 0
                )
            )
            try await run.settled()
            #expect(try run.lists("0:00"))
            #expect(try run.isPlaying(current.display.title))
            #expect(try run.element(named: "Play", as: .button) != nil)

            let afterRestart = line.calls.all.count
            try run.press("Previous")
            try await run.settled("core to receive Previous again") {
                line.calls.all.dropFirst(afterRestart)
                    .contains(RecordedCall("previousTrack"))
            }
            PlayingFixture.owe(previous, positionMs: 0, to: playback)
            try await run.settled()
            #expect(try run.isPlaying(previous.display.title))
            #expect(
                line.calls.all.dropFirst(before)
                    .filter { $0.name == "previousTrack" }.count == 2
            )
        }
    }
}
