import Foundation
import Testing

@testable import bae

/// Every motion of the album grid draws on every display frame, in a window of
/// the running app, read from the app's own recording of its layout passes
/// (`MotionRecording`): past the motion's first gaps, which build what it
/// moves, no two passes of a motion lie more than two display frames apart
/// (`GridMotionChecks.hitches`). The test prints each motion's numbers, the
/// slowest pass among them. A regroup lands in one pass with no motion, so
/// its passes give the check nothing to judge.
///
/// Spec, §2.1, *How the album grid moves*: "A motion's spring starts at the
/// frame after the motion's first layout, which builds the views the motion
/// moves, so a slow first frame skips no part of the spring. From then on the
/// grid draws the motion on every frame the display shows."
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
                    expecting: UiTestEvent.detailOpened
                )
            ),
            (
                "switch in the row",
                try await run.click(
                    card: cards[1].title,
                    expecting: UiTestEvent.detailSwitched
                )
            ),
            (
                "close",
                try await run.click(
                    card: cards[1].title,
                    expecting: UiTestEvent.detailClosed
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
