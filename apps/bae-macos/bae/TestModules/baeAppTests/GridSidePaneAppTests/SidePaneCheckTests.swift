import Foundation
import Testing

@testable import MacComponents
@testable import baeGridTestSupport

/// The check that the cards follow the side pane
/// (`GridMotionChecks.followsPane`), on samples made by hand of three
/// cards that move right and grow as the pane closes.
@MainActor
@Suite("The check of the side pane's motion")
struct SidePaneCheckTests {
    /// The pane's spring, which begins 10 ms after the click at time 0.
    private static let pane = GridMotionChecks.ChangeSpring(
        spring: QueuePanelMotion.spring,
        begin: 0.01
    )
    /// The display frames from the click until the spring rests.
    private static let frames = (0...24).map { Double($0) / 60 }

    @Test("Cards that move with the pane pass")
    func movesWithThePane() {
        let found = problems(Self.frames) { Self.pane.share(at: $0) }
        #expect(found.isEmpty, "\(found)")
    }

    @Test("A pane and cards that jump to their end fail")
    func jumpsToTheEnd() {
        let found = problems(Self.frames) { $0 < Self.pane.begin ? 0 : 1 }
        #expect(
            found.count == 1
                && found[0]
                    .hasPrefix("0 readings of a moving card show the pane"),
            "\(found)"
        )
    }

    /// The grid shows the cards until the pane starts to move, and none of
    /// them after.
    @Test("Cards that the grid loses during the slide fail")
    func losesTheCards() {
        let found = problems(
            Self.frames,
            shown: { Self.pane.share(at: $0) },
            showsCards: { $0 == 0 }
        )
        #expect(
            !found.isEmpty
                && found.allSatisfy { $0.contains("has no slot") },
            "\(found)"
        )
    }

    /// The main thread takes its first sample after the click once the pane
    /// has come to its end.
    @Test("A stall from the click through the slide gives no verdict")
    func stallsThroughTheSlide() {
        let found = problems(Self.frames.filter { $0 > 0.2 }) {
            Self.pane.share(at: $0)
        }
        #expect(found.isEmpty, "\(found)")
    }

    /// What the check finds in samples at `times` that show the pane and the
    /// cards as far along as `shown` says. A sample has the cards' slots
    /// when `showsCards` holds for how far along it shows the pane.
    private func problems(
        _ times: [Double],
        shown: (Double) -> Double,
        showsCards: (Double) -> Bool = { _ in true }
    ) -> [String] {
        GridMotionChecks.followsPane(
            "close",
            times.map { time in
                let share = shown(time)
                return MotionRecording.Sample(
                    time: time,
                    offset: 0,
                    motion: true,
                    visible: visible(share),
                    content: 900,
                    pinned: nil,
                    slots: showsCards(share) ? slots(share) : [:],
                    opacities: [:],
                    stack: []
                )
            },
            slide: GridMotionChecks.PaneSlide(
                before: pass(0),
                after: pass(1),
                spring: Self.pane
            )
        )
    }

    private func pass(_ share: Double) -> MotionRecording.Pass {
        MotionRecording.Pass(
            time: 0,
            offset: 0,
            motion: false,
            spring: nil,
            visible: visible(share),
            anchor: "",
            content: 900,
            pinned: nil,
            slots: slots(share),
            opacities: [:],
            contentHeights: [:],
            stack: []
        )
    }

    /// The grid's visible area with the pane `share` of its way closed.
    private func visible(_ share: Double) -> CGRect {
        CGRect(x: 0, y: 0, width: 600 + 300 * share, height: 900)
    }

    /// Three cards in a row, with the pane `share` of its way closed.
    private func slots(_ share: Double) -> [String: CGRect] {
        let width = 180 + 100 * share
        return Dictionary(
            uniqueKeysWithValues: (0..<3)
                .map { column in
                    (
                        "album(\(column))",
                        CGRect(
                            x: 15 + Double(column) * (width + 15),
                            y: 20,
                            width: width,
                            height: width + 40
                        )
                    )
                }
        )
    }
}
