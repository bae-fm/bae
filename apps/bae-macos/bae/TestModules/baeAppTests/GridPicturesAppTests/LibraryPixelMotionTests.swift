import Foundation
import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The window's pictures of the grid through a change, read from the colours
/// of the fixture's flat covers, in a window of the running app with events
/// sent to it (`GridMotionChecks`). Next to the rules on the grid's passes,
/// these hold what the person sees:
/// - no picture shows a card blank;
/// - as a detail opens and closes, its rounded panel stays inside its slot
///   and above the next row of cards.
///
/// Spec, §2.1, *How the album grid moves*: "Every frame draws each card in
/// view at the size and place that frame's layout gives it, never blank."
/// and "Every frame draws the open detail only inside its row."
@MainActor
@Suite("The pictures of the grid through a change")
struct LibraryPixelMotionTests {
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

    @Test("A blank picture can show the collapsed slot")
    func collapsedAfterVisibleCorner() throws {
        let found = try panelProblems(
            pictures: [.rounded, .blank],
            samples: [sample(1, 115), sample(2, 0)]
        )
        #expect(found.isEmpty)
    }

    private func sample(_ time: Double, _ height: CGFloat?)
        -> MotionRecording.Sample
    {
        let card = CGRect(x: 16, y: 36 + (height ?? 0), width: 128, height: 100)
        var slots = ["album(1)": card]
        if let height {
            slots["detail"] = CGRect(x: 16, y: 20, width: 128, height: height)
        }
        return MotionRecording.Sample(
            time: time,
            offset: 0,
            motion: true,
            visible: CGRect(x: 0, y: 0, width: 160, height: 160),
            content: 400,
            pinned: nil,
            slots: slots,
            opacities: slots.mapValues { _ in 1 },
            stack: slots.keys.sorted()
        )
    }

    private enum Picture {
        case blank, rounded, square
    }

    private func panelProblems(
        pictures: [Picture],
        samples: [MotionRecording.Sample]
    ) throws -> [String] {
        let slot = CGRect(x: 16, y: 20, width: 128, height: 115)
        let frames = try pictures.enumerated()
            .map { index, picture in
                var bytes = Data(count: 160 * 160 * 4)
                if picture != .blank {
                    // The last row stops short of the right edge on a rounded panel.
                    for y in Int(slot.minY)..<Int(slot.maxY) {
                        let inset =
                            y == Int(slot.maxY) - 1 && picture == .rounded
                            ? 12 : 0
                        let start = (160 * y + Int(slot.minX)) * 4
                        let end = (160 * y + Int(slot.maxX) - inset) * 4
                        bytes[start..<end] = Data(
                            repeating: 80,
                            count: end - start
                        )
                    }
                }
                let file = FileManager.default.temporaryDirectory
                    .appendingPathComponent(UUID().uuidString)
                try (bytes as NSData).compressed(using: .lz4).write(to: file)
                return MotionRecording.Frame(
                    time: Double(index + 1),
                    file: file,
                    width: 160,
                    height: 160,
                    stride: 640
                )
            }
        let change = RecordedChange(
            input: 0,
            windowRoots: 0,
            before: nil,
            sampleBefore: nil,
            frames: frames,
            passes: [],
            samples: samples
        )
        let found = GridMotionChecks.panelProblems(change, slot: slot)
        for frame in frames {
            try FileManager.default.removeItem(at: frame.file)
        }
        return found
    }

    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank." and "Every frame draws the open
    /// detail only inside its row."
    @Test(
        "A detail opens and closes with no blank card and no panel below its slot",
        arguments: GridWindowSize.allCases
    )
    func detail(size: GridWindowSize) async throws {
        try await GridWindow.openFake(
            size,
            hosting: .library,
            pictures: true
        ) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            // Leave room for the bottom edge at rest in the wide window.
            let card = try #require(recording.cardRows().first?.first)
            let visible = try #require(recording.passes().last).visible
            let inset = card.frame.minY - visible.minY
            if inset >= 9 {
                try await run.scroll(by: inset - 8)
            }
            try await run.waitForCovers()
            let title = card.title
            let opened = try await run.click(
                card: title,
                then: .open,
                pictures: true
            )
            let rest = try #require(opened.passes.last)
            let slot = try #require(rest.detail)
            try #require(
                slot.maxY < rest.visible.maxY - 8,
                "The panel needs eight points below its bottom at \(slot.maxY). The grid ends at \(rest.visible.maxY)."
            )
            var found =
                (GridMotionChecks.coverProblems(
                    opened,
                    titles: run.recorder.titles,
                    sizes: false
                )
                + GridMotionChecks.panelProblems(opened, slot: slot)
                + GridMotionChecks.contentLaysOutOnce(opened))
                .map { "open \($0)" }
            let closed = try await run.click(
                card: title,
                then: .closed,
                pictures: true
            )
            found +=
                (GridMotionChecks.coverProblems(
                    closed,
                    titles: run.recorder.titles,
                    sizes: false
                )
                + GridMotionChecks.panelProblems(closed, slot: slot)
                + GridMotionChecks.contentLaysOutOnce(closed))
                .map { "close \($0)" }
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Spec: "A detail's panel and its shadow appear in the same frame."
    @Test("Scrolling back to an open detail never shows its shadow alone")
    func shadowComesWithThePanel() async throws {
        try await GridWindow.openFake(.landscape, pictures: true) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            let title = try #require(recording.cardRows().first?.first).title
            let opened = try await run.click(
                card: title,
                then: .open,
                pictures: true
            )
            let rest = try #require(opened.passes.last)
            let slot = try #require(rest.detail)
            // A point of the panel clear of its contents.
            let x = Int(slot.maxX) - 70
            let y = Int(slot.minY) + 150
            let panel = try #require(recording.frames().last).pixels()
                .colour(x: x, y: y)

            try await run.scroll(by: -rest.offset)
            try await recording.picturesCatchUp()
            let away = try #require(recording.passes().last)
            #expect(away.detail == nil, "the scroll away kept the detail")

            let time = CACurrentMediaTime()
            try await run.scroll(by: rest.offset)
            try await Wait.until("the panel to show again") {
                // A picture taken since the scroll back began.
                guard let last = recording.frames().last, last.time >= time
                else { return false }
                let pixels = try last.pixels()
                return MotionRecording.Pixels.similar(
                    pixels.colour(x: x, y: y),
                    panel
                )
            }
            let found = GridMotionChecks.loneShadow(
                recording.frames().filter { $0.time >= time },
                x: x,
                slot: slot,
                visible: rest.visible
            )
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }
}
