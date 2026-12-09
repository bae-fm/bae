import AppKit
import QuartzCore
import Testing

@testable import bae

/// The person toggles the side pane in a window of the running app. The
/// window lays out once and plays the pane's motion as a Core Animation
/// spring, and the grid's cards, heading and scroll view add their springs
/// on the same begin time; a toggle while the pane moves turns every part
/// from where it stands.
///
/// Spec, §2.1, *The side pane's slide*: "the pane's motion is a spring that
/// begins at one time for the pane and for every part of the content area that
/// moves with it on the compositor".
@MainActor
@Suite("The side pane's springs")
struct LibrarySidePaneSpringTests {
    @Test("A toggle begins the pane's and the grid's springs together")
    func oneBeginTime() async throws {
        try await GridWindow.open(.landscape) { run in
            let recording = run.recording
            let mark = recording.mark()
            let change = try await run.change(
                settling: "the side pane to open"
            ) {
                try run.press("Queue")
            }
            try await recording.waitFor(.sidePaneMoved, since: mark)
            let pane = try #require(run.recorder.paneBegins.last)
            let grid = try #require(
                change.passes.compactMap(\.spring).first,
                "the grid's pass started no spring"
            )
            #expect(
                grid.start == pane,
                "the grid's springs begin at \(grid.start), the pane's at \(pane)"
            )
            #expect(
                recording.ticks().isEmpty,
                "the window ticked a clock while the pane moved"
            )
        }
    }

    @Test(
        "A toggle while the pane moves turns every card from where it stands",
        arguments: GridWindowSize.allCases
    )
    func turnsFromWhereItStands(size: GridWindowSize) async throws {
        try await GridWindow.open(size) { run in
            let recording = run.recording
            let mark = recording.mark()
            try run.press("Queue")
            try await recording.waitFor(.sidePaneMoved, since: mark)
            let begin = try #require(run.recorder.paneBegins.last)
            // Partway: the spring has run for a fifth of its time, which the
            // grid's samples show.
            try await Wait.until("a sample partway through the spring") {
                recording.samples().contains { $0.time > begin + 0.05 }
            }
            let change = try await run.change(
                settling: "the side pane to close"
            ) {
                try run.press("Queue")
            }
            #expect(
                Self.jumps(change.shownSamples).isEmpty,
                "\(Self.jumps(change.shownSamples).prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// The cards that moved faster between two samples than the springs
    /// move them: a card that changes rows crosses up to the window's width in the
    /// spring's 240 ms, 9,000 points a second at most as the samples show,
    /// and a jump to a final place is a few hundred points in one frame.
    private static func jumps(_ samples: [MotionRecording.Sample]) -> [String] {
        zip(samples, samples.dropFirst())
            .flatMap { before, after in
                let seconds = max(after.time - before.time, 0.001)
                return GridMotionChecks.cards(after)
                    .compactMap { key, frame -> String? in
                        guard let was = before.slots[key],
                            before.visible.intersects(was)
                        else { return nil }
                        let moved = GridMotionChecks.distance(was, frame)
                        return moved / seconds > 15_000 && moved > 8
                            ? "\(key) moved \(Int(moved)) points in \(Int(seconds * 1000)) ms"
                            : nil
                    }
            }
    }
}
