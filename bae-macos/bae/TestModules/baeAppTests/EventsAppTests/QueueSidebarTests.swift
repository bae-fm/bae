import AppKit
import Testing

@testable import baeGridTestSupport
@testable import ShotsHarness
@testable import baeAppTestSupport

/// Opening and closing the queue sidebar narrows and widens the album grid,
/// which re-lays its rows at another column count; the grid keeps the album
/// that was on top on top, and goes on answering.
@MainActor
@Suite("The queue sidebar beside the grid")
struct QueueSidebarTests {
    @Test("Toggling the queue keeps the grid's top album")
    func togglingTheQueueKeepsTheGridsTopAlbum() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.focus()
            let recording = run.recording
            @MainActor
            func titles() -> [[String]] {
                recording.cardRows().map { $0.map(\.title) }
            }
            try await run.scroll(to: .middle)
            let before = titles()
            try #require(before.count >= 2, "\(before)")
            let scrolled = GridMotionChecks.timeline(
                Array(recording.passes().suffix(1))
            )

            let opening = try await run.toggleSidePane(opening: true)
            // The narrower grid has fewer columns, so its top row is
            // shorter.
            try await Wait.until("the grid to narrow: \(before)") {
                titles().first.map { $0.count < before[0].count } ?? false
            }
            let opened = titles()
            // The album on top before is on top now.
            let held = Set(opened[0])
            #expect(
                !held.isDisjoint(with: before[0] + before[1]),
                """
                \(before) then \(opened)
                scrollers: \(Self.scrollers())
                scrolled: \(scrolled)
                opening:
                \(GridMotionChecks.timeline(opening.passes))
                """
            )

            let closing = try await run.toggleSidePane(opening: false)
            try await Wait.until("the grid to widen: \(opened)") {
                titles().first?.count == before[0].count
            }
            let closed = titles()
            // Back at the column count it scrolled at, the top row is one it
            // showed then, and holds the album the narrow grid had on top.
            #expect(
                closed[0] == before[0] || closed[0] == before[1],
                "\(before) then \(closed)"
            )
            #expect(
                !held.isDisjoint(with: closed[0]),
                """
                \(opened) then \(closed)
                closing:
                \(GridMotionChecks.timeline(closing.passes))
                """
            )

            // Still answering: a card opens its album's detail.
            _ = try await run.click(
                card: closed[0][0],
                then: .open
            )
        }
    }

    /// The style of the scrollers the system shows, and how wide a vertical
    /// one is: a legacy scroller takes its width from the grid's visible
    /// area.
    private static func scrollers() -> String {
        let style = NSScroller.preferredScrollerStyle
        let width = NSScroller.scrollerWidth(
            for: .regular,
            scrollerStyle: style
        )
        return "\(style == .legacy ? "legacy" : "overlay"), \(width) wide"
    }
}
