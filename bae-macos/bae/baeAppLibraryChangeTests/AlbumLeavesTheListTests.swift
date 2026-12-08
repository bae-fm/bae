import Foundation
import Testing

@testable import bae

/// The open album leaves the library with the album's own write, in a window
/// of the running app, read from the app's own recording of its grid
/// (`MotionRecording`). It runs in a bae of its own: the other tests share the
/// library this deletes from.
///
/// Spec, §2.1, *How the album grid moves*: when the open album leaves the
/// list, for any reason, its detail closes on the detail's spring and nothing
/// stays selected.
@MainActor
@Suite("An album leaves the list")
struct AlbumLeavesTheListTests {
    @Test(
        "The open album's detail closes on the spring",
        arguments: GridWindowSize.allCases
    )
    func theOpenAlbumsDetailClosesOnTheSpring(
        size: GridWindowSize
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
            // The write another device's delete makes here: the library's
            // album write, with none of the close the delete command of this
            // Mac's views makes after it.
            let albumWrites = run.target.library.albumWrites
            let closed = try await run.change(
                expecting: .detailClosed(albumId: albumId)
            ) {
                Task {
                    do {
                        try await albumWrites.deleteAlbum(albumId)
                    }
                    catch {
                        Issue.record(error, "the album was not deleted")
                    }
                }
            }
            let found =
                GridMotionChecks.shrinks(closed.samples, before: before)
                + GridMotionChecks.scroll(closed.samples)
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
            #expect(run.target.uiStore.selectedAlbumId == nil)
        }
    }
}
