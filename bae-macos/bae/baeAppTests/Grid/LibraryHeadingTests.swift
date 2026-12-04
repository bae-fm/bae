import Foundation
import QuartzCore
import Testing

@testable import bae

/// The person scrolls the grid with the wheel, in a window of the running
/// app, read from the app's own recording of its grid (`MotionRecording`).
/// The library's heading collapses as the grid scrolls and nothing moves once
/// the scroll rests: after the pass that announced the scroll at rest, every
/// pass shows the heading and every card where that pass does, including a
/// scroll that rests with the heading half collapsed.
///
/// Spec, §2.1, *How the album grid moves*: "Once the person's scroll comes to
/// rest, the heading and the cards stay where they stand."
@MainActor
@Suite("The heading and the cards after a scroll")
struct LibraryHeadingTests {
    @Test(
        "Nothing moves after a scroll that rests half collapsed",
        arguments: GridWindowSize.allCases
    )
    func nothingMovesAfterAScrollThatRestsHalfCollapsed(size: GridWindowSize)
        async throws
    {
        try await scroll(by: 30, in: size)
    }

    @Test(
        "Nothing moves after a scroll past the collapse",
        arguments: GridWindowSize.allCases
    )
    func nothingMovesAfterAScrollPastTheCollapse(size: GridWindowSize)
        async throws
    {
        try await scroll(by: 300, in: size)
    }

    private func scroll(by delta: Double, in size: GridWindowSize) async throws
    {
        try await GridWindow.open(size) { run in
            let recording = run.recording
            let time = CACurrentMediaTime()
            let mark = recording.mark()
            try await run.scroll(by: delta)
            // The pass count when the app announced the rest: the passes
            // from there on are the scroll at rest.
            let rested = try #require(
                recording.recorder.events.dropFirst(mark)
                    .first { $0.event == .scrollRested }
            )
            // The window has drawn the last pass that moved anything.
            try await recording.picturesCatchUp()
            // From the pass before the scroll, which the first move differs
            // from.
            let all = recording.passes()
            let passes = Array(
                all.suffix(from: all.lastIndex { $0.time < time } ?? 0)
            )
            let lastMove = try #require(
                passes.indices.last {
                    $0 > 0 && passes[$0].offset != passes[$0 - 1].offset
                },
                "the grid did not scroll"
            )
            let late = Array(recording.passes().dropFirst(rested.passes))
            let rest = late.first ?? passes[lastMove]
            let found =
                late
                .compactMap { pass -> String? in
                    if let heading = pass.heading, let was = rest.heading,
                        GridMotionChecks.distance(heading, was) > 0.5
                    {
                        return
                            "\(GridMotionChecks.at(pass)): the heading moved from \(was) to \(heading) after the scroll rested"
                    }
                    let shifted = pass.slots.first { key, frame in
                        rest.slots[key]
                            .map {
                                GridMotionChecks.distance($0, frame) > 0.5
                            } ?? false
                    }
                    return shifted.map {
                        "\(GridMotionChecks.at(pass)): \($0.key) moved after the scroll rested"
                    }
                }
            #expect(
                found.isEmpty,
                "\(found.count) passes: \(found.prefix(6).joined(separator: " / "))"
            )
        }
    }
}
