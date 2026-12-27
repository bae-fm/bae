import FakeCore
import Testing

@testable import MacServices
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
                    .albumDetail(.openAlbumDetail),
                    counter: counter
                )
                let heights = run.recording.passes().dropFirst(before)
                    .compactMap { $0.detail?.height }
                let firstHeight = try #require(heights.first)
                #expect(firstHeight > 0)
                #expect(heights.allSatisfy { $0 == firstHeight })
                #expect(counter.work(of: "AlbumDetailView")?.bodies == 1)
                // The detail opens below the window and builds none of its
                // rows. Scrolled to the end, it builds the rows in view and
                // leaves the first discs' rows unbuilt. Each column builds
                // its rows in its own AppKit layout, so the scroll runs no
                // column's body.
                #expect(
                    try !run.lists("\(Self.album) Track 12-13"),
                    "the detail lists \(Self.album) Track 12-13, below its window"
                )
                let columnBodies = try counter.bodies(of: "VisibleTrackColumn")
                try await run.scroll(to: .end)
                try await run.settled(
                    "the detail's last rows to be built"
                ) {
                    try run.lists("\(Self.album) Track 12-13")
                }
                let scrolled =
                    try counter.bodies(of: "VisibleTrackColumn") - columnBodies
                #expect(
                    scrolled == 0,
                    "the track columns ran their bodies \(scrolled) times while the grid scrolled"
                )
                #expect(
                    try !run.lists("\(Self.album) Track 1-01"),
                    "the detail lists \(Self.album) Track 1-01, above its window"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "A reveal builds the open detail's unbuilt row and scrolls it into view"
    )
    func revealBuildsTheOpenDetailsUnbuiltRow() async throws {
        // The last track of the last disc, whose column lies below the window
        // while the album's card stands at the top.
        let title = "\(Self.album) Track 12-13"
        try await FakeApp.with(
            albums: FakeAlbumPage.runLibrary(),
            cover: FakeAlbumPage.runCover
        ) { app in
            try await GridWindow.open(.landscape, hosting: .library, on: app) {
                run in
                let uiStore = run.target.uiStore
                try await run.scroll(to: .end)
                try await run.settled("the card of \(Self.album) to be drawn") {
                    run.recording.card(Self.album) != nil
                }
                try await run.clickAndSettle(card: Self.album, then: .open)
                uiStore.navigateToAlbum("album-40")
                try await run.settled("the detail's first rows to show") {
                    try run.gridShows("\(Self.album) Track 1-01")
                }
                #expect(
                    try !run.lists(title),
                    "the detail lists \(title), below its window"
                )

                // Go to Now Playing reveals a track this way: the detail stays
                // open and built, and only the reveal changes.
                let mark = run.recording.mark()
                uiStore.navigateToAlbum("album-40", trackId: "track-40-12-13")
                try await run.settled("the revealed track's row to show") {
                    run.recording.has(.trackRevealed, since: mark)
                }
                #expect(try run.gridShows(title))
            }
        }
    }
}
