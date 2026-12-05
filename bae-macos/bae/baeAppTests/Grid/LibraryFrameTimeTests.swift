import Foundation
import Testing

@testable import bae

/// Every motion of the album grid draws on every display frame, in a window of
/// the running app, read from the app's own recording of its layout passes and
/// of its clock's ticks (`MotionRecording`): past the motion's first ticks,
/// which build what it moves, each tick of the display link lays out a pass of
/// the motion (`GridMotionChecks.missedFrames`). The test prints each motion's
/// numbers, the slowest tick among them. A regroup lands in one pass with no motion, so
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
                try await Self.detailMissedFrames(run)
                + Self.listMissedFrames(run)
            #expect(
                found.isEmpty,
                "\(found.count) missed frames: \(found.prefix(10).joined(separator: " / "))"
            )
        }
    }

    /// The missed frames of a detail that opens, switches in its row and
    /// closes.
    private static func detailMissedFrames(_ run: GridWindow) async throws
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
            found += GridMotionChecks.missedFrames(
                step,
                change.passes,
                ticks: run.recording.ticks()
            )
        }
        return found
    }

    /// The missed frames of the side pane that opens and closes, and of the
    /// list that groups. The pane mounts its content in its first frames.
    private static func listMissedFrames(_ run: GridWindow) async throws
        -> [String]
    {
        var found: [String] = []
        for (step, opening) in [
            ("side pane opens", true), ("side pane closes", false),
        ] {
            found += GridMotionChecks.missedFrames(
                step,
                try await run.toggleSidePane(opening: opening).passes,
                ticks: run.recording.ticks(),
                startTicks: 4
            )
        }
        let before = try #require(run.recording.passes().last)
        let grouped = try await run.change(
            until: { abs($0.content - before.content) > 1 },
            perform: { try run.press("Group by artist", as: .checkBox) }
        )
        return found
            + GridMotionChecks.missedFrames(
                "group",
                grouped.passes,
                ticks: run.recording.ticks()
            )
    }
}
