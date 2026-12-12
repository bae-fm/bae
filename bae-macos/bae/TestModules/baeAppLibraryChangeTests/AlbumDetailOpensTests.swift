import AppKit
import Testing

@testable import bae
@testable import baeAppTestSupport

/// The person opens an album's detail with a click on its card in the grid,
/// in a window of the running app: the album of twelve discs and 147 tracks,
/// which this bundle's library holds (bae-macos/test.sh). The detail shows
/// the album's tracks, and every view the window counts (`ViewWorkCounter`)
/// does no more SwiftUI work than its budget (`WorkBudgets`) from the click
/// until the app has settled.
///
/// Spec, §2.1: the detail opens once it has read what it shows; §2.4, *A
/// release's tracks*: the page lists the release's tracks in a group for each
/// disc; §11.6: each view's work in an interaction stays within its budget.
@MainActor
@Suite("Opening an album's detail")
struct AlbumDetailOpensTests {
    private static let album = "Album 40"

    @Test("The detail shows the album's tracks within the work budget")
    func showsItsTracksWithinTheBudget() async throws {
        try await GridWindow.open(.landscape) { run in
            // The album is the library's oldest, last in the grid.
            try await run.scroll(to: .end)
            try await run.settled("the card of \(Self.album) to be drawn") {
                run.recording.card(Self.album) != nil
            }
            // The person's click lands in the window they work in, in the
            // active app, both drawn as such: the views that show whether
            // the app is active draw again when it becomes so.
            try await run.focus()
            try await run.settled("the app to be active") { NSApp.isActive }
            let counter = run.recorder.viewWork
            counter.startInteraction()
            _ = try await run.click(card: Self.album, then: .open)
            // The counts are read before the test reads the window's
            // accessibility tree, whose reads make views of their own.
            let over = WorkBudgets.overBudget(
                .openAlbumDetail,
                counter: counter
            )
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
