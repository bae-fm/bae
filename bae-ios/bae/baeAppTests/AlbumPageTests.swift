import BaeKit
import XCTest

/// An album's page, opened from the grid of the run's fixture.
final class AlbumPageTests: XCTestCase {
    /// Opens the album `title` by `artist` from the grid.
    @MainActor
    private func openAlbum(_ title: String, by artist: String) async throws -> HostedScreen {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("\(title), \(artist)"))
        _ = try await screen.element(.button("Album options"))
        return screen
    }

    /// Opening an album's page counts the SwiftUI work of each of its track
    /// rows (`AlbumTrackRow`): how many times they ran their bodies, and how
    /// many times SwiftUI asked them for their size or placed them. The
    /// fixture's Low Tide Hours has two tracks, and no other screen of the
    /// run shows a track row.
    @MainActor
    func testOpeningAnAlbumCountsTheWorkOfEachOfItsTrackRows() async throws {
        let screen = try await openAlbum("Low Tide Hours", by: "Mara Quill")
        _ = try await screen.element(.button(containing: "Second Floor"))
        _ = try await screen.settledBodies(of: "AlbumTrackRow")
        let work = try XCTUnwrap(
            screen.work.work(of: "AlbumTrackRow"),
            "no track row ran its body"
        )
        XCTAssertGreaterThanOrEqual(work.bodies, 2, "\(work)")
        XCTAssertGreaterThanOrEqual(work.sizes, 2, "\(work)")
        XCTAssertGreaterThanOrEqual(work.placements, 2, "\(work)")
    }

    @MainActor
    func testMoreRatesTheAlbumAndTheHeaderShowsTheStars() async throws {
        let screen = try await openAlbum("Low Tide Hours", by: "Mara Quill")
        try await screen.tap(.button("Album options"))
        for item in ["Shuffle", "Play next", "Add to queue", "Rate", "Delete album…"] {
            _ = try await screen.element(.button(item))
        }
        try await screen.tap(.button("Rate"))
        // A menu row may read its VoiceOver label or its stars.
        let four = HostedQuery(kind: .button, label: .exactly("4 of 5 stars"))
        let drawn = HostedQuery(kind: .button, label: .exactly("★★★★☆"))
        try await screen.wait(for: "the 4-star row") {
            screen.find(four) != nil || screen.find(drawn) != nil
        }
        try await screen.tap(screen.find(four) != nil ? four : drawn)
        _ = try await screen.element(.image("4 of 5 stars"))
    }

    @MainActor
    func testVoiceOverReadsTheBackButtonBeforeAlbumOptions() async throws {
        let screen = try await openAlbum("Low Tide Hours", by: "Mara Quill")
        // The elements come in VoiceOver's reading order.
        let labels = screen.all(HostedQuery(kind: .button, label: .starting(""))).map { $0.label }
        let back = try XCTUnwrap(labels.firstIndex(of: "Albums"), "\(labels)")
        let options = try XCTUnwrap(labels.firstIndex(of: "Album options"), "\(labels)")
        XCTAssertLessThan(back, options, "\(labels)")
    }

    /// Delete album asks first, then deletes the album and goes back to the
    /// grid. The album is the fixture's one that no other test reads.
    @MainActor
    func testDeleteAlbumAsksThenReturnsToTheGridWithoutIt() async throws {
        let screen = try await openAlbum("Album To Delete", by: "Third Artist")
        try await screen.tap(.button("Album options"))
        try await screen.tap(.button("Delete album…"))
        _ = try await screen.element(.text("Delete this album?"))
        try await screen.tap(.button("Delete"))
        _ = try await screen.element(.button("Low Tide Hours, Mara Quill"))
        try await screen.gone(.button("Album To Delete, Third Artist"))
    }

    @MainActor
    func testATracksMenuOpensItsCreditsSheet() async throws {
        let screen = try await openAlbum("Low Tide Hours", by: "Mara Quill")
        try await screen.openMenu(ofRow: .button(containing: "Second Floor"))
        try await screen.tap(.button("Credits"))
        _ = try await screen.element(.text("Track 2"))
        try await screen.tap(.button("Done"))
        _ = try await screen.element(.button("Play"))
    }
}
