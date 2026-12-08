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
            try run.press("Queue")
            try await Self.until("the pane's spring and the grid's") {
                !Self.springs(in: run.window, named: "side pane")
                    .isEmpty
                    && !Self.springs(in: run.window, named: "grid motion")
                        .isEmpty
            }
            let pane = Self.springs(in: run.window, named: "side pane")
            let grid = Self.springs(in: run.window, named: "grid motion")
            let begin = try #require(pane.first).beginTime
            let apart = (pane + grid)
                .filter { abs($0.beginTime - begin) > 1e-6 }
            #expect(
                apart.isEmpty,
                "\(apart.count) of \(pane.count + grid.count) springs begin at another time than the pane's"
            )
            #expect(
                run.recording.ticks().isEmpty,
                "the window ticked a clock while the pane moved"
            )
            try await Self.until("the pane to rest") {
                Self.springs(in: run.window, named: "side pane").isEmpty
            }
        }
    }

    @Test(
        "A toggle while the pane moves turns every card from where it stands",
        arguments: GridWindowSize.allCases
    )
    func turnsFromWhereItStands(size: GridWindowSize) async throws {
        try await GridWindow.open(size) { run in
            try run.press("Queue")
            try await Self.until("the pane's spring") {
                !Self.springs(in: run.window, named: "side pane").isEmpty
            }
            let begin = try #require(
                Self.springs(in: run.window, named: "side pane").first
            )
            .beginTime
            // Partway: the spring has run for a fifth of its time.
            try await Self.until("the pane to be partway") {
                CACurrentMediaTime() > begin + 0.05
            }
            let change = try await run.change(expecting: .sidePaneClosed) {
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

    /// The animations of the layers of the views under `window`'s content
    /// whose key starts with `name`.
    private static func springs(in window: NSWindow, named name: String)
        -> [CAAnimation]
    {
        func animations(under view: NSView) -> [CAAnimation] {
            let own = (view.layer?.animationKeys() ?? [])
                .filter { $0.hasPrefix(name) }
                .compactMap { view.layer?.animation(forKey: $0) }
            return own + view.subviews.flatMap { animations(under: $0) }
        }
        return window.contentView.map { animations(under: $0) } ?? []
    }

    /// Returns once `condition` holds, read on every turn of the run loop:
    /// the compositor's animations post no notice that a wait could listen
    /// for. Throws when `seconds` pass first.
    private static func until(
        _ what: String,
        within seconds: Double = 5,
        _ condition: @MainActor () -> Bool
    ) async throws {
        let deadline = ContinuousClock.now.advanced(by: .seconds(seconds))
        while !condition() {
            if ContinuousClock.now >= deadline {
                throw Wait.Overdue(what: what, seconds: seconds)
            }
            try await Task.sleep(for: .milliseconds(2))
        }
    }
}
