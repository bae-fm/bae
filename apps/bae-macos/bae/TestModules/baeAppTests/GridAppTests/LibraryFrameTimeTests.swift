import BaeKit
import Foundation
import Testing

@testable import MacComponents
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// Every motion of the album grid draws on every display frame, in a window of
/// the running app, read from the app's own recording of its layout passes and
/// of its clock's ticks (`MotionRecording`). A detail that opens, switches and
/// closes, the side pane that opens and closes, and Full-Width Library that
/// gives the cards more columns lay the grid out once, and
/// Core Animation plays their motion: no pass moves a slot and no tick of the
/// window's clock runs until it rests (`GridMotionChecks.laysOutOnce`). A
/// toggle of the side pane gives the window's hosting views no new roots, and
/// the pane that opens mounts its content only on a display frame after the
/// slide's first. The test prints each motion's numbers, with how long after
/// the click its first frame showed (`GridMotionChecks.printFirstFrame`). A
/// regroup lands in one pass with no motion, so its passes give the check
/// nothing to judge.
///
/// Spec, §2.1, *How the album grid moves*: "A change of the grid's own then
/// runs with no layout of the grid on any frame" and "The side pane's motion
/// lays the grid out once, where the pane ends, and runs with no layout of the
/// grid on any frame"; *The side pane's slide*: "A pane that opens from closed
/// builds its content once the window has sent the slide's first frame to the
/// screen".
@MainActor
@Suite("Frame times of every motion")
struct LibraryFrameTimeTests {
    @Test(
        "Every motion draws on every display frame",
        arguments: GridWindowSize.allCases
    )
    func everyMotionDrawsOnEveryDisplayFrame(size: GridWindowSize) async throws
    {
        try await GridWindow.openFake(size) { run in
            let found =
                try await Self.detailLayouts(run)
                + Self.listMissedFrames(run)
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(10).joined(separator: " / "))"
            )
        }
    }

    /// Only the landscape window is wider than the Library's column, so only
    /// there does Full-Width Library give the cards more columns.
    @Test("The columns cross inside the window")
    func theColumnsCrossInsideTheWindow() async throws {
        try await GridWindow.openFake(.landscape) { run in
            run.handle.fakeSettings.startWith(.fake())
            try await run.withKeyFocus {
                let before = try #require(run.recording.passes().last)
                let columns = GridMotionChecks.topRow(before).count
                let (change, over) = try await run.change(
                    counting: .libraryGrid(.fullWidthFromViewMenu),
                    settling: "the cards to take more columns",
                    until: {
                        guard let pass = run.recording.passes().last else {
                            return false
                        }
                        return !pass.motion
                            && GridMotionChecks.topRow(pass).count > columns
                    }
                ) {
                    try run.choose("Full-Width Library", in: "View")
                }
                #expect(run.calls("setLibraryFullWidth") == ["true"])
                let after = try #require(change.passes.last)
                let found =
                    GridMotionChecks.laysOutOnce(
                        "full width",
                        change.passes,
                        before: change.before,
                        ticks: run.recording.ticks()
                    )
                    + bridgeMotionItemsFollowPath(
                        frames: change.samples.frames.map(\.view),
                        before: before.frame.view,
                        after: after.frame.view,
                        shares: try change.springShares
                    )
                #expect(
                    found.isEmpty,
                    "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// What a detail that opens, switches in its row and closes lays out
    /// in its motions.
    private static func detailLayouts(_ run: GridWindow) async throws
        -> [String]
    {
        let cards = try #require(run.recording.cardRows().first)
        var found: [String] = []
        for (step, change) in [
            (
                "open",
                try await run.click(
                    card: cards[0].title,
                    then: .open
                )
            ),
            (
                "switch in the row",
                try await run.click(
                    card: cards[1].title,
                    then: .open
                )
            ),
            (
                "close",
                try await run.click(
                    card: cards[1].title,
                    then: .closed
                )
            ),
        ] {
            found += GridMotionChecks.laysOutOnce(
                step,
                change.passes,
                before: change.before,
                ticks: run.recording.ticks()
            )
            GridMotionChecks.printFirstFrame(step, change)
        }
        return found
    }

    /// What the side pane that opens and closes lays out in its motions, and
    /// the missed frames of the list that groups.
    private static func listMissedFrames(_ run: GridWindow) async throws
        -> [String]
    {
        var found: [String] = []
        for (step, opening) in [
            ("side pane opens", true), ("side pane closes", false),
        ] {
            let steps = run.recorder.paneSteps.count
            let change = try await run.toggleSidePane(opening: opening)
            found += GridMotionChecks.laysOutOnce(
                step,
                change.passes,
                before: change.before,
                ticks: run.recording.ticks()
            )
            GridMotionChecks.printFirstFrame(step, change)
            // The toggle reaches the window's layout alone, and no part of
            // the window is built again.
            if change.windowRoots > 0 {
                found.append(
                    "\(step): the window gave its hosting views new roots \(change.windowRoots) times"
                )
            }
            // The pane that opens mounts its content once the slide's first
            // frame has gone to the screen.
            let paneSteps = Array(run.recorder.paneSteps.dropFirst(steps))
            let expected: [MotionRecorder.PaneStep] =
                opening ? [.slideShown, .contentMounted] : []
            if paneSteps != expected {
                found.append(
                    "\(step): the pane's steps were \(paneSteps), not \(expected)"
                )
            }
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
