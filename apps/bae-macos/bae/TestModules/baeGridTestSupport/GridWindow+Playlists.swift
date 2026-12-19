import AppKit
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The side pane's Playlists tab and a playlist's page: what a test reads
/// there and sends to them.
extension GridWindow {
    /// The list's row of the playlist `name`, named by it before its facts.
    func playlistRow(_ name: String) throws -> AccessibilityTree.Node {
        try #require(
            try element(startingWith: "\(name),", as: .button),
            "the pane lists no playlist \(name): \(buttonNames())"
        )
    }

    /// Opens the side pane on the playlist `name`'s page.
    func openPlaylistPage(_ name: String) async throws {
        target.uiStore.openSidePane(.playlists)
        try await settled(
            "the playlists to list \(name): \(buttonNames())"
        ) {
            try element(startingWith: "\(name),", as: .button) != nil
        }
        try click(centerOf: try playlistRow(name))
        try await settled("the page of \(name) to show")
        afterwards { [uiStore = target.uiStore] in uiStore.closePlaylist() }
    }

    /// Presses the button titled `title` of the question bae asks over the
    /// window, once it shows.
    func pressInQuestion(_ title: String) async throws {
        try await settled("the question to show") { questionPanel != nil }
        let panel = try #require(questionPanel)
        HostedInput.press(try button(title, of: panel))
    }
}
