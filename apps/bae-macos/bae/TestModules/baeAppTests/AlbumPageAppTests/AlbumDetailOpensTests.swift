import AppKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person opens an album's detail with a click on its card in the grid,
/// in a window of the test's own, over a fake core: the album of twelve discs
/// and 147 tracks, which the run library holds (`FakeAlbumPage.runLibrary`). The
/// detail shows the album's tracks, and every view the window counts
/// (`ViewWorkCounter`) does no more SwiftUI work than its budget
/// (`WorkBudgets`) from the click until the app has settled. The fake hands on
/// each answer it owes when the app has settled with the one before
/// (`Wait.untilSettled(fake:)`), so the count is the same on every run.
///
/// Spec, §2.1: the detail opens once it has read what it shows; §2.4, *A
/// release's tracks*: the page lists the release's tracks in a group for each
/// disc; §11.6: each view's work in an interaction stays within its budget.
@MainActor
@Suite("Opening an album's detail")
struct AlbumDetailOpensTests {
    private static let album = FakeAlbumPage.twelveDiscAlbum

    @Test("The detail shows the album's tracks within the work budget")
    func showsItsTracksWithinTheBudget() async throws {
        try await FakeApp.with(
            albums: FakeAlbumPage.runLibrary(),
            cover: FakeAlbumPage.runCover
        ) { app in
            try await GridWindow.open(.landscape, hosting: .library, on: app) {
                run in
                // The album is the library's oldest, last in the grid.
                try await run.scroll(to: .end)
                try await run.settled("the card of \(Self.album) to be drawn") {
                    run.recording.card(Self.album) != nil
                }
                // The person's click lands in the window they work in, in the
                // active app, both drawn as such: the views that show whether
                // the app is active draw again when it becomes so.
                try await run.withKeyFocus {
                    try await run.settled("the app to be active") {
                        NSApp.isActive
                    }
                    let counter = run.recorder.viewWork
                    let before = run.recording.passes().count
                    try await run.counting(
                        "opening \(Self.album)'s detail",
                        counter: counter
                    ) {
                        try await run.clickAndSettle(
                            card: Self.album,
                            then: .open
                        )
                    }
                    // The interaction ends when the app settles. Reading the
                    // accessibility tree starts SwiftUI transactions of its own.
                    let over = WorkBudgets.overBudget(
                        .openAlbumDetail,
                        counter: counter
                    )
                    let heights = run.recording.passes().dropFirst(before)
                        .compactMap { $0.detail?.height }
                    let firstHeight = try #require(heights.first)
                    #expect(firstHeight > 0)
                    #expect(heights.allSatisfy { $0 == firstHeight })
                    #expect(counter.work(of: "AlbumDetailView")?.bodies == 1)
                    for track in ["Track 1-01", "Track 12-13"] {
                        #expect(
                            try run.lists("\(Self.album) \(track)"),
                            "the detail lists no \(Self.album) \(track)"
                        )
                    }
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                }
            }
        }
    }
}
