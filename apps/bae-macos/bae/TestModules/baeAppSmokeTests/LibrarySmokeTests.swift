import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The started bae on the real core and the bundle's fixture library: what
/// the screen shows of core's reads, of a write and of playback. Each test
/// waits for its result to appear on the screen and counts no work.
///
/// Spec, §11.9: the Mac's four smoke tests run the real core.
@MainActor
@Suite("Smoke tests on the real core", .serialized)
struct LibrarySmokeTests {
    /// The newest albums of the bundle's library, which the grid lists first
    /// (apps/bae-macos/app-tests-library.py).
    static let played = "Album 05"
    static let rated = "Album 04"

    @Test("The grid shows the albums of the library that core reads")
    func theGridShowsTheLibrarysAlbums() async throws {
        try await GridWindow.openSmoke { run in
            try await run.settled("the grid to show the albums' cards") {
                run.recording.card(Self.played) != nil
                    && run.recording.card(Self.rated) != nil
            }
        }
    }

    @Test("A rating chosen on an album's page shows there from core's read")
    func aRatingShowsOnThePage() async throws {
        try await GridWindow.openSmoke { run in
            try await run.openPage(of: Self.rated)
            try await run.withKeyFocus {
                try run.click(centerOf: try run.pageControl("Album options"))
                try await run.chooseInMenu("Rate")
                try await run.chooseInMenu("4 of 5 stars")
                try await run.settled("the page to show the rating") {
                    try run.pageWords().contains("4 of 5 stars")
                }
            }
        }
    }

    @Test("Play on an album's page starts it and the bar names its track")
    func playStartsThePlayingTrack() async throws {
        try await GridWindow.openSmoke { run in
            try await run.stoppingPlayback {
                try await run.openPage(of: Self.played)
                try run.click(centerOf: try run.pageControl("Play"))
                let first = "\(Self.played) Track 1"
                // The bar names the track while it loads. A wait for the app
                // to settle would also wait for the Mac's audio device to
                // open, which can take seconds.
                try await Wait.untilIdle(by: .now.advanced(by: .seconds(5))) {
                    try run.isPlaying(first)
                }
            }
        }
    }
}

extension GridWindow {
    /// Runs `body`, which starts playback, then stops playback and waits for
    /// core to finish, whether `body` returned or threw, so that no load runs
    /// into the next case. A failure to stop records an issue of its own when
    /// `body` threw.
    fileprivate func stoppingPlayback(
        _ body: @MainActor () async throws -> Void
    ) async throws {
        do {
            try await body()
        }
        catch {
            do { try await stopPlayback() }
            catch let stopping { Issue.record(stopping) }
            throw error
        }
        try await stopPlayback()
    }

    /// The playback thread takes the stop once the audio device has opened.
    /// The app also settles while a track plays, so the bar says whether
    /// playback stopped.
    private func stopPlayback() async throws {
        try await GridHost.core().stopPlayback()
        try await settled("playback to stop", within: 30) {
            try playingTitle() == nil
        }
    }
}
