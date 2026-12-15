import XCTest

@testable import baeAppTestSupport

/// The person's playlists: the fixture's Night Drive and Playlist To Edit,
/// each of which one test changes, and a playlist a test makes.
final class PlaylistTests: XCTestCase {
    /// Opens Playlists from the person's menu.
    @MainActor
    private func openPlaylists(_ screen: HostedScreen) async throws {
        try await screen.tap(.button("Your menu"))
        try await screen.tap(.button("Playlists"))
    }

    /// Opens the playlist `name`'s page through the person's menu.
    @MainActor
    private func openPlaylist(_ screen: HostedScreen, named name: String) async throws {
        try await openPlaylists(screen)
        try await screen.tap(.button(starting: name))
        _ = try await screen.element(.button("Playlist options"))
    }

    /// New playlist makes a playlist and opens its page, and a track's
    /// menu on an album's page adds the track to it.
    @MainActor
    func testNewPlaylistOpensItsPageAndATrackGoesIntoIt() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await openPlaylists(screen)
        try await screen.tap(.button("New playlist"))
        let done = try await screen.element(.button("Done"))
        XCTAssertFalse(done.isEnabled)
        try await screen.type("Made Playlist", into: .field("Name"))
        try await screen.wait(for: "Done to turn on") {
            screen.find(.button("Done"))?.isEnabled == true
        }
        try await screen.tap(.button("Done"))
        _ = try await screen.element(.button("Playlist options"))
        _ = try await screen.element(.text("Made Playlist"))

        try await screen.tap(.button("Playlists"))
        try await screen.tap(.button("Albums"))
        try await screen.tap(.button("Low Tide Hours, Mara Quill"))
        try await screen.openMenu(ofRow: .button(containing: "Harbor Lights"))
        try await screen.tap(.button("Add to playlist…"))
        try await screen.tap(.button(starting: "Made Playlist"))
        try await screen.gone(.text("Add to playlist"))
        try await screen.tap(.button("Albums"))
        try await openPlaylist(screen, named: "Made Playlist")
        _ = try await screen.element(.button(starting: "Harbor Lights"))
    }

    /// Edit renames the playlist, and Delete asks, deletes it and goes back
    /// to Playlists, which lists it no more.
    @MainActor
    func testEditRenamesThePlaylistAndDeleteReturnsToPlaylists() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await openPlaylist(screen, named: "Playlist To Edit")

        try await screen.tap(.button("Playlist options"))
        try await screen.tap(.button("Edit playlist…"))
        try await screen.replaceText(in: .field("Name"), with: "Long Road")
        try await screen.tap(.button("Done"))
        _ = try await screen.element(.text("Long Road"))

        try await screen.tap(.button("Playlist options"))
        try await screen.tap(.button("Delete playlist…"))
        _ = try await screen.element(.text("Delete Long Road?"))
        try await screen.tap(.button("Delete"))
        _ = try await screen.element(.button(starting: "Night Drive"))
        try await screen.gone(.button(starting: "Long Road"))
    }

    /// A lifted entry moves to another entry's place.
    @MainActor
    func testALongPressAndADragMovesAnEntry() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await openPlaylist(screen, named: "Night Drive")

        let first = HostedQuery.button(starting: "Harbor Lights")
        let second = HostedQuery.button(starting: "Second Floor")
        let firstFrame = try await screen.element(first).frame
        let secondFrame = try await screen.element(second).frame
        XCTAssertLessThan(firstFrame.minY, secondFrame.minY)
        try await screen.moveRow(first, to: second)
        try await screen.wait(for: "Harbor Lights to move below Second Floor") {
            guard let moved = screen.find(first), let other = screen.find(second) else {
                return false
            }
            return moved.frame.minY > other.frame.minY
        }
    }
}
