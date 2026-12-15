import XCTest

@testable import baeAppTestSupport

final class SearchTests: XCTestCase {
    /// Opens Search from the library screen's field.
    @MainActor
    private func openSearch(_ screen: HostedScreen) async throws {
        try await screen.tap(.any(containing: "Search albums, tracks, composers, and works"))
        _ = try await screen.element(.field("Search"))
    }

    @MainActor
    func testAnAlbumsTitleFindsItAndOpensItsPage() async throws {
        let screen = try await HostedScreen.library(for: self)
        _ = try await screen.element(.button("Low Tide Hours, Mara Quill"))
        try await openSearch(screen)
        try await screen.type("Paper Lant", into: .field("Search"))
        _ = try await screen.element(.text("Albums"))
        let result = HostedQuery.button(starting: "Paper Lanterns")
        _ = try await screen.element(result)
        XCTAssertNil(screen.find(.button("Low Tide Hours, Mara Quill")))
        try await screen.tap(result)
        _ = try await screen.element(.button(containing: "Lantern Song"))
    }

    @MainActor
    func testTextThatMatchesNothingSaysSoAndCancelReturnsToTheGrid() async throws {
        let screen = try await HostedScreen.library(for: self)
        let tile = HostedQuery.button("Low Tide Hours, Mara Quill")
        _ = try await screen.element(tile)
        try await openSearch(screen)
        try await screen.type("zzqx", into: .field("Search"))
        _ = try await screen.element(.text("No results for zzqx"))
        try await screen.tap(.button("Cancel"))
        _ = try await screen.element(tile)
        XCTAssertNil(screen.find(.field("Search")))
    }
}
