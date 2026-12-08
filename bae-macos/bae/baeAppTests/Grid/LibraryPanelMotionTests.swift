import Foundation
import Testing

@testable import bae

/// The person opens an album whose detail is taller than the grid's visible
/// area, and closes it, in a window of the running app, with events sent to
/// the window. The app records its own window (`MotionRecording`); on every
/// picture that shows the detail's panel, the panel's top edge stands at its
/// slot's top, so the panel opens and closes with its row and is never drawn
/// above it.
///
/// Spec, §2.1, *How the album grid moves*: "The detail opens once it has read
/// what it shows, and shows as much of itself as its row has opened on the
/// detail's spring."
@MainActor
@Suite("The panel's top as a detail opens and closes")
struct LibraryPanelMotionTests {
    @Test(
        "The panel stays at the top of its row as it opens and closes",
        arguments: GridWindowSize.allCases
    )
    func panelStaysAtTheTopOfItsRowAsItOpensAndCloses(size: GridWindowSize)
        async throws
    {
        try await GridWindow.open(size) { run in
            // The oldest album, at the end of the list, has the tracks.
            try await run.scroll(to: .end)
            let title = "Album 00"
            let opened = try await run.click(
                card: title,
                expecting: UiTestEvent.detailOpened,
                pictures: true
            )
            let rest = try #require(opened.passes.last)
            let slot = try #require(rest.detail)
            // The album has tracks enough to stand taller than the visible
            // area.
            #expect(
                slot.height > rest.visible.height,
                "the detail is \(Int(slot.height)) high, not taller than the visible \(Int(rest.visible.height))"
            )
            // Well inside the panel: clear of its rounded corner and its close
            // button.
            let x = Int(slot.maxX) - 70
            let last = try #require(opened.frames.last?.pixels())
            let panel = last.colour(x: x, y: Int(slot.minY) + 20)
            // The panel's drawn top stands a fixed distance below its slot's
            // top at rest, which every frame keeps.
            let inset =
                try #require(last.run(x: x, colour: panel)).lowerBound
                - Int(slot.minY)
            var found = opened.offTop("open", panel: panel, x: x, inset: inset)

            // The open card, clicked again, closes the detail.
            let closed = try await run.click(
                card: title,
                expecting: UiTestEvent.detailClosed,
                pictures: true
            )
            found += closed.offTop("close", panel: panel, x: x, inset: inset)
            #expect(
                found.isEmpty,
                "\(found.count) frames draw the panel off its slot's top: \(found.prefix(10).joined(separator: " / "))"
            )
        }
    }
}

extension RecordedChange {
    /// The pictures whose panel, found by its colour down column `x`, has its
    /// top anywhere but at its slot's top in each sample the picture may
    /// show (`samples(around:)`). Spec: "Every frame draws the open detail
    /// only inside its row."
    func offTop(_ step: String, panel: [UInt8], x: Int, inset: Int)
        -> [String]
    {
        let first = frames.first?.time ?? 0
        return frames.compactMap { frame in
            let may = samples(around: frame.time)
            guard
                let newest = may.last, let slot = newest.detail,
                slot.height > 100,
                let pixels = frame.pixels(),
                let run = pixels.run(
                    x: x,
                    containing: Int(max(slot.minY, newest.visible.minY))
                        + inset + 12,
                    colour: panel
                )
            else { return nil }
            // The panel draws only inside the visible area.
            let top = max(Double(run.lowerBound), newest.visible.minY)
            let slotTops = may.compactMap { sample in
                sample.detail.map {
                    max($0.minY, sample.visible.minY) + Double(inset)
                }
            }
            guard !slotTops.contains(where: { abs(top - $0) <= 2 }) else {
                return nil
            }
            return
                "\(step) t=\(Int((frame.time - first) * 1000))ms: the panel's top is at \(Int(top)), its slot's at \(slotTops.map { String(Int($0)) }.joined(separator: " or "))"
        }
    }
}
