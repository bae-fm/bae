import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The running app opens on the album its library is playing: a CUE image's
/// track with a pregap, paused where the library says, which the seek bar
/// shows and Previous steps back from.
@MainActor
@Suite("The playing album")
struct PlayingFixtureTests {
    /// Past the first seconds of a track, Previous goes to the track's start,
    /// past its pregap; pressed again there, it goes to the track before.
    @Test("The app opens paused on the playing track, and Previous steps back")
    func opensPausedAndPreviousStepsBack() async throws {
        try await GridWindow.open(.landscape) { run in
            // The now-playing bar names the track, paused: it offers Play.
            try await run.settled(
                "the bar to name the playing track; the window's buttons: \(run.buttonNames())"
            ) {
                try run.isPlaying(PlayingFixture.pregapTrack)
            }
            #expect(try run.element(named: "Play", as: .button) != nil)
            // Five seconds into the track, after its two of pregap.
            try await run.settled("the seek bar to read 0:05") {
                try run.lists("0:05")
            }

            try run.press("Previous")
            try await run.settled("the track to start over") {
                try run.lists("0:00")
            }
            #expect(try run.isPlaying(PlayingFixture.pregapTrack))
            // Paused as it was, so the track stays at its start.
            #expect(try run.element(named: "Play", as: .button) != nil)

            try run.press("Previous")
            try await run.settled("the track before to play") {
                try run.isPlaying(PlayingFixture.trackBefore)
            }
            #expect(try !run.isPlaying(PlayingFixture.pregapTrack))
        }
    }
}
