import Foundation
import Testing

@testable import bae

/// Every motion of the album grid draws on every display frame, in a window of
/// the running app, read from the app's own recording of its layout passes
/// (`MotionRecording`): between two passes of a motion lies at most one and a
/// half display frames, and no pass takes longer than a display frame. The
/// test prints each motion's numbers.
@MainActor
@Suite("Frame times of every motion")
struct LibraryFrameTimeTests {
    @Test(
        "Every motion draws on every display frame",
        arguments: GridWindowSize.allCases
    )
    func everyMotionDrawsOnEveryDisplayFrame(size: GridWindowSize) async throws
    {
        try await GridWindow.open(size) { run in
            let found =
                try await Self.detailHitches(run)
                + Self.listHitches(run)
            #expect(
                found.isEmpty,
                "\(found.count) slow frames: \(found.prefix(10).joined(separator: " / "))"
            )
        }
    }

    /// The slow frames of a detail that opens, switches in its row and
    /// closes.
    private static func detailHitches(_ run: GridWindow) async throws
        -> [String]
    {
        let cards = try #require(run.recording.cardRows().first)
        var found: [String] = []
        for (step, change) in [
            (
                "open",
                try await run.click(
                    card: cards[0].title,
                    expecting: .detailOpened(cards[0].title)
                )
            ),
            (
                "switch in the row",
                try await run.click(
                    card: cards[1].title,
                    expecting: .detailSwitched(cards[1].title)
                )
            ),
            (
                "close",
                try await run.click(
                    card: cards[1].title,
                    expecting: .detailClosed(cards[1].title)
                )
            ),
        ] {
            found += GridMotionChecks.hitches(
                step,
                change.passes,
                ticks: run.recording.ticks()
            )
        }
        return found
    }

    /// The slow frames of the side pane that opens and closes, and of the
    /// list that groups. The pane mounts its content in its first frames.
    private static func listHitches(_ run: GridWindow) async throws
        -> [String]
    {
        var found: [String] = []
        for (step, opening) in [
            ("side pane opens", true), ("side pane closes", false),
        ] {
            found += GridMotionChecks.hitches(
                step,
                try await run.toggleSidePane(opening: opening).passes,
                ticks: run.recording.ticks(),
                startGaps: 4
            )
        }
        let before = try #require(run.recording.passes().last)
        let grouped = try await run.change(
            until: { abs($0.content - before.content) > 1 },
            perform: { try run.press("Group by artist", as: .checkBox) }
        )
        return found
            + GridMotionChecks.hitches(
                "group",
                grouped.passes,
                ticks: run.recording.ticks()
            )
    }
}
