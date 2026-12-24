import BaeKit
import Foundation
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person closes an open detail in each way the app offers, in a window
/// of the running app, read from the app's own recording of its grid
/// (`MotionRecording`). However the detail closes, it closes as its row does:
/// the slot shows at more than one height on its way, on the detail's
/// spring.
///
/// Spec, §2.1, *How the album grid moves*: "Every way of opening or closing a
/// detail, such as a click on the card, the detail's close button, a menu
/// command, the side pane, or the open album leaving the list, runs on the
/// same spring." The suite closes the detail with its close button, and
/// counts the close's view work against its budget.
@MainActor
@Suite("Ways to close a detail")
struct LibraryClosePathsTests {
    @Test(
        "The close button closes on the spring",
        arguments: GridWindowSize.allCases
    )
    func theCloseButtonClosesOnTheSpring(size: GridWindowSize) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(
                card: title,
                then: .open
            )
            let before = try #require(run.recording.passes().last)
            let close = try run.middle(of: "Close")
            let (closed, over) = try await run.change(
                counting: .closeAlbumDetailByButton,
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                try run.click(at: close)
            }
            let found =
                bridgeAlbumGridDetailShrinks(
                    frames: closed.samples.frames,
                    full: try #require(before.detail).height
                )
                + bridgeAlbumGridRowsFollowDetail(
                    frames: closed.samples.frames
                )
                + bridgeAlbumGridScrollInsideContent(
                    frames: closed.samples.frames
                )
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
            #expect(try !run.lists("\(title) Track 1"))
            #expect(run.recording.card(title) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
