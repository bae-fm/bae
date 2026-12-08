import Foundation
import Testing

@testable import bae

/// The person closes an open detail in each way the app offers, in a window
/// of the running app, read from the app's own recording of its grid
/// (`MotionRecording`). However the detail closes, it closes as its row does:
/// the slot shows at more than one height on its way, on the detail's
/// spring.
///
/// Spec, §2.1, *How the album grid moves*: "Every way of opening or closing a
/// detail, such as a click on the card, the detail's close button, a menu
/// command, the side pane, or the open album leaving the list, runs on the
/// same spring." The suite closes the detail with its close button.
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
                GridMotionChecks.shrinks(closed.samples, before: before)
                + GridMotionChecks.scroll(closed.samples)
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
        }
    }
}
