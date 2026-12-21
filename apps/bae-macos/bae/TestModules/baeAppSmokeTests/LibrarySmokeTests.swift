import Testing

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
        try await GridWindow.openSmoke(.landscape, over: AppHost.delegate) {
            run in
            try await run.settled("the grid to show the albums' cards") {
                run.recording.card(Self.played) != nil
                    && run.recording.card(Self.rated) != nil
            }
        }
    }

    @Test("A rating chosen on an album's page shows there from core's read")
    func aRatingShowsOnThePage() async throws {
        try await GridWindow.openSmoke(.landscape, over: AppHost.delegate) {
            run in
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
        try await GridWindow.openSmoke(.landscape, over: AppHost.delegate) {
            run in
            try await run.openPage(of: Self.played)
            try run.click(centerOf: try run.pageControl("Play"))
            let first = "\(Self.played) Track 1"
            try await run.settled("the now-playing bar to name \(first)") {
                try run.isPlaying(first)
            }
        }
    }
}
