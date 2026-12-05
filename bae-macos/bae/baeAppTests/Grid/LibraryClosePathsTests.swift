import Foundation
import Testing

@testable import bae

/// The person closes an open detail in each way the app offers, in a window
/// of the running app, read from the app's own recording of its grid
/// (`MotionRecording`). However the detail closes, it closes as its row does:
/// the slot shrinks on more than one pass, on the detail's spring.
///
/// Spec, §2.1, *How the album grid moves*: "Every way of opening or closing a
/// detail, such as a click on the card, the detail's close button, a menu
/// command, the side pane, or the open album leaving the list, runs on the
/// same spring." The suite closes the detail with its close button, and by
/// removing the open album from the library with the album's own write.
@MainActor
@Suite("Ways to close a detail")
struct LibraryClosePathsTests {
    @Test(
        "The close button closes on the spring",
        arguments: GridWindowSize.allCases
    )
    func theCloseButtonClosesOnTheSpring(size: GridWindowSize) async throws {
        try await close(in: size) { run in try run.press("Close") }
    }

    @Test(
        "The open album leaving the list closes on the spring",
        arguments: GridWindowSize.allCases
    )
    func theOpenAlbumLeavingTheListClosesOnTheSpring(
        size: GridWindowSize
    ) async throws {
        try await close(in: size, deselects: true) { run, albumId in
            // The write another device's delete makes here: the library's
            // album write, with none of the close the delete command of this
            // Mac's views makes after it.
            let albumWrites = run.target.library.albumWrites
            Task {
                do {
                    try await albumWrites.deleteAlbum(albumId)
                }
                catch {
                    Issue.record(error, "the album was not deleted")
                }
            }
        }
    }

    private func close(
        in size: GridWindowSize,
        _ way: @escaping (GridWindow) throws -> Void
    ) async throws {
        try await close(in: size, deselects: false) { run, _ in
            try way(run)
        }
    }

    private func close(
        in size: GridWindowSize,
        deselects: Bool,
        _ way: @escaping (GridWindow, String) throws -> Void
    ) async throws {
        try await GridWindow.open(size) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(
                card: title,
                expecting: UiTestEvent.detailOpened
            )
            let before = try #require(run.recording.passes().last)
            let albumId = try run.albumId(of: title)
            let closed = try await run.change(
                expecting: .detailClosed(albumId: albumId)
            ) {
                try way(run, albumId)
            }
            let found =
                GridMotionChecks.shrinks(closed.passes, before: before)
                + GridMotionChecks.scroll(closed.passes)
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
            if deselects {
                #expect(run.target.uiStore.selectedAlbumId == nil)
            }
        }
    }
}
