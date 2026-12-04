import Foundation
import Testing

@testable import bae

/// The person closes an open detail in each way the app offers, in a window
/// of the running app, read from the app's own recording of its grid
/// (`MotionRecording`). However the detail closes, it closes as its row does:
/// the slot shrinks on more than one pass, on the detail's spring.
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

    private func close(
        in size: GridWindowSize,
        _ way: @escaping (GridWindow) throws -> Void
    ) async throws {
        try await GridWindow.open(size) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(
                card: title,
                expecting: UiTestEvent.detailOpened
            )
            let before = try #require(run.recording.passes().last)
            let closed = try await run.change(
                expecting: .detailClosed(albumId: try run.albumId(of: title))
            ) {
                try way(run)
            }
            let found =
                GridMotionChecks.shrinks(closed.passes, before: before)
                + GridMotionChecks.scroll(closed.passes)
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
        }
    }
}
