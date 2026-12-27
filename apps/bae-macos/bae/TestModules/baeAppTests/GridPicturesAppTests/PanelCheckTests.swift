import Foundation
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The checks of a change's pictures (`GridMotionChecks`), on pictures and
/// samples made by hand: what a picture of the detail's panel may show
/// beside the samples of the grid, and the samples between two recorded
/// ones that a picture may show.
@MainActor
@Suite("The checks of a change's pictures")
struct PanelCheckTests {
    @Test(
        "The picture shows a corner before the panel collapses",
        arguments: [false, true]
    )
    func visibleCornerBeforeCollapse(square: Bool) throws {
        let found = try panelProblems(
            pictures: [square ? .square : .rounded],
            samples: [sample(1, 115), sample(2, 0)]
        )
        if square {
            #expect(
                found.count == 1 && found[0].contains("bottom right corner")
            )
        }
        else {
            #expect(found.isEmpty)
        }
    }

    @Test("The panel stays above the cards before its first sample")
    func openingBeforeFirstDetailSample() throws {
        let found = try panelProblems(
            pictures: [.rounded],
            samples: [sample(0, nil), sample(2, 160), sample(3, 180)]
        )
        #expect(found.isEmpty)
    }

    @Test("A good picture cannot hide a missing panel")
    func missingPanelAfterVisibleCorner() throws {
        let found = try panelProblems(
            pictures: [.rounded, .blank],
            samples: [sample(1, 115), sample(2, 115)]
        )
        #expect(
            found.count == 1 && found[0].contains("2.000: the picture lacks")
        )
    }

    @Test("A panel appears before the grid has a slot for it")
    func panelBeforeSlot() throws {
        let found = try panelProblems(
            pictures: [.rounded, .rounded],
            samples: [
                sample(1, nil), sample(1.25, nil), sample(1.5, nil),
                sample(2, 115),
            ]
        )
        #expect(
            found.count == 1
                && found[0].contains("1.000: the picture shows a panel")
        )
    }

    @Test("A faint picture can show a tall panel that fades out")
    func fadedTallPanel() throws {
        let found = try panelProblems(
            pictures: [.rounded, .faint],
            samples: [sample(1, 115), sample(2, 115, opacity: 0.05)]
        )
        #expect(found.isEmpty)
    }

    @Test("A blank picture can show the collapsed slot")
    func collapsedAfterVisibleCorner() throws {
        let found = try panelProblems(
            pictures: [.rounded, .blank],
            samples: [sample(1, 115), sample(2, 0)]
        )
        #expect(found.isEmpty)
    }

    @Test("A still change recorded without pictures fails the picture check")
    func pictureCheckWithoutPictures() {
        let still = change(frames: nil, samples: [sample(1, 115)])
        #expect(
            GridMotionChecks.pictureProblems(still) { _, _ in [] }
                == [GridMotionChecks.recordedWithoutPictures]
        )
    }

    @Test("A change recorded without pictures fails the panel check")
    func panelCheckWithoutPictures() {
        #expect(
            panelProblems(change(frames: nil, samples: [sample(1, 115)]))
                == [GridMotionChecks.recordedWithoutPictures]
        )
    }

    /// The spring begins long after the sample before it, as when a side
    /// pane closes after the test has read the pictures of its opening, and
    /// the next sample comes in the first frames or later in the motion. The
    /// longer travel is that of a card that crosses the window.
    @Test(
        "Refined samples stand a point apart after an idle wait",
        arguments: [
            (travel: 500.0, idle: 1.5, first: 0.02),
            (travel: 980.0, idle: 7.5, first: 0.08),
        ]
    )
    func refinedAfterIdleWait(travel: Double, idle: Double, first: Double)
        throws
    {
        let spring = ChangeSpring(
            spring: Spring(response: 0.3, dampingRatio: 0.85),
            begin: idle
        )
        let samples = [
            0, idle + first, idle + first + 0.02, idle + first + 0.2,
        ]
        .map { time in
            sample(time, travel * spring.share(at: time))
        }
        let heights = GridMotionChecks.refined(samples, spring: spring)
            .samples.compactMap(\.detail?.height)
        let apart = try #require(
            zip(heights, heights.dropFirst()).map { abs($0 - $1) }.max()
        )
        // A step lands within an eighth of a step of its share of the way.
        let most = GridMotionChecks.refinedStep * 9 / 8
        #expect(apart <= most, "two refined samples stand \(apart) apart")
    }

    private func sample(
        _ time: Double,
        _ height: CGFloat?,
        opacity: Double = 1
    ) -> MotionRecording.Sample {
        let card = CGRect(x: 16, y: 36 + (height ?? 0), width: 128, height: 100)
        var slots = ["album(1)": card]
        var opacities = ["album(1)": 1.0]
        if let height {
            slots["detail"] = CGRect(x: 16, y: 20, width: 128, height: height)
            opacities["detail"] = opacity
        }
        return MotionRecording.Sample(
            facts: MotionRecording.Facts(
                time: time,
                offset: 0,
                motion: true,
                visible: CGRect(x: 0, y: 0, width: 160, height: 160),
                content: 400,
                pinned: nil,
                slots: slots,
                opacities: opacities,
                stack: slots.keys.sorted(),
                albums: [:],
                openDetail: nil
            )
        )
    }

    /// A picture of the page with no panel, a rounded or square panel of
    /// fill 80, or a rounded panel of fill 4, the fill 80 at a twentieth
    /// opacity over the page.
    private enum Picture {
        case blank, rounded, square, faint
    }

    private static let slot = CGRect(x: 16, y: 20, width: 128, height: 115)

    private func panelProblems(
        pictures: [Picture],
        samples: [MotionRecording.Sample]
    ) throws -> [String] {
        let slot = Self.slot
        let frames = try pictures.enumerated()
            .map { index, picture in
                var bytes = Data(count: 160 * 160 * 4)
                if picture != .blank {
                    // The last row stops short of the right edge on a rounded panel.
                    for y in Int(slot.minY)..<Int(slot.maxY) {
                        let inset =
                            y == Int(slot.maxY) - 1 && picture != .square
                            ? 12 : 0
                        let start = (160 * y + Int(slot.minX)) * 4
                        let end = (160 * y + Int(slot.maxX) - inset) * 4
                        bytes[start..<end] = Data(
                            repeating: picture == .faint ? 4 : 80,
                            count: end - start
                        )
                    }
                }
                return try MotionRecording.Frame(
                    time: Double(index + 1),
                    width: 160,
                    height: 160,
                    stride: 640,
                    pixels: bytes as NSData
                )
            }
        return panelProblems(change(frames: frames, samples: samples))
    }

    private func change(
        frames: [MotionRecording.Frame]?,
        samples: [MotionRecording.Sample]
    ) -> RecordedChange {
        RecordedChange(
            input: 0,
            windowRoots: 0,
            before: nil,
            sampleBefore: nil,
            frames: frames,
            passes: [],
            samples: samples
        )
    }

    private func panelProblems(_ change: RecordedChange) -> [String] {
        GridMotionChecks.panelProblems(
            change,
            slot: Self.slot,
            rest: GridMotionChecks.PanelColours(
                fill: [80, 80, 80],
                page: [0, 0, 0]
            )
        )
    }
}
