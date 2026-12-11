import XCTest

/// The library screen over the run's fixture: its grid, its view menu, its
/// More menu and the screens they open.
final class LibraryScreenTests: XCTestCase {
    private static let tile = HostedQuery.button("Low Tide Hours, Mara Quill")

    @MainActor
    func testAnAlbumOpensItsPageAndBackReturnsToTheGrid() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(Self.tile)
        _ = try await screen.element(.button(containing: "Harbor Lights"))
        XCTAssertNotNil(screen.find(.button("Play")))
        try await screen.tap(.button("Albums"))
        _ = try await screen.element(Self.tile)
    }

    /// A swipe from the leading edge that ends most of the way across goes
    /// back to the grid.
    @MainActor
    func testASwipeFromTheEdgeClosesAnAlbum() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(Self.tile)
        let track = HostedQuery.button(containing: "Harbor Lights")
        _ = try await screen.element(track)
        try await screen.swipeBack(screen.window.bounds.width * 0.9)
        _ = try await screen.element(Self.tile)
        try await screen.gone(track)
    }

    @MainActor
    func testTheViewMenuOpensAnArtistsPage() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Albums"))
        try await screen.tap(.button("Artists"))
        try await screen.tap(.button(starting: "The Cold Assassins"))
        _ = try await screen.element(.button(starting: "Paper Lanterns"))
    }

    @MainActor
    func testComposersSaysTheLibraryHasNone() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Albums"))
        try await screen.tap(.button("Composers"))
        _ = try await screen.element(.text("No composers"))
    }

    /// Grouped by artist, the grid heads each artist's albums, and a heading
    /// opens the artist's page.
    @MainActor
    func testGroupByArtistHeadsEachArtistsAlbums() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Group by artist"))
        // The artists come in name order, so Ivo Dane's heading is first.
        try await screen.tap(.button(starting: "Ivo Dane"))
        _ = try await screen.element(.button(starting: "Album 1"))
    }

    @MainActor
    func testLibrariesListsTheOpenLibrary() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Libraries"))
        _ = try await screen.element(.text("Libraries"))
        // The fixture's library has no cloud home.
        _ = try await screen.element(.button(ending: "Local only"))
        try await screen.tap(.button("Albums"))
        _ = try await screen.element(.button("More"))
    }
}
