import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport

/// An album picked from the search results while the import section shows
/// opens the library on the album, with its detail open where the grid
/// shows it.
@MainActor
@Suite("Picking a search album from Import")
struct SearchAlbumPickTests {
    /// The newest album, on top of the grid, and one of the grid's top row.
    private static let newest = "Album 39"
    private static let picked = "Album 38"

    @Test("A picked album opens in the library from Import")
    func pickedAlbumOpensInTheLibraryFromImport() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.focus()
            let recording = run.recording
            try await Wait.until("the grid to open on its newest album") {
                recording.card(Self.newest) != nil
            }

            try await run.showImport()
            try await run.search(for: Self.picked)
            try await run.pickAlbumResult(Self.picked)
            // The album's title is in view, on its card or atop its detail, and
            // the detail is open.
            try await run.settled(
                "the picked album to be in view, open; the grid stands at \(String(describing: recording.passes().last?.offset)), its detail \(String(describing: recording.passes().last?.detail)), in view \(String(describing: recording.passes().last?.visible))"
            ) {
                try run.gridShows(Self.picked)
                    && (recording.passes().last?.detail?.height ?? 0) > 40
            }
            let library = try #require(
                try run.element(named: "Library", as: .tab)
            )
            #expect(library.selected == true)
            #expect(
                recording.card(Self.newest) != nil,
                "the grid stays at its top"
            )
        }
    }
}
