import Foundation
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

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
        try await GridWindow.openFake(
            size,
            hosting: .library,
            pictures: true
        ) { run in
            // The oldest album has the tracks. The list sorts up, so that
            // the album comes first and its detail opens in view below the
            // first row: at the end of the list, the detail would open below
            // the view, which keeps the row on top where it stands. The list
            // keeps the sort in the user defaults of whoever runs the test.
            run.restoreSort(of: run.session.albums)
            let top = GridMotionChecks.topRow(
                try #require(run.recording.passes().last)
            )
            _ = try await run.change(
                until: { GridMotionChecks.topRow($0) != top },
                perform: { try run.press("Descending") }
            )
            let title = "Album 00"
            let opened = try await run.click(
                card: title,
                then: .open,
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
            let y = Int(slot.minY) + 20
            try #require(
                rest.visible.contains(CGPoint(x: x, y: y)),
                "the open detail's panel stands out of view at (\(x), \(y)): the slot is \(slot), the visible area \(rest.visible)"
            )
            let panel = last.colour(x: x, y: y)
            // The page beside the panel, over which the panel fades.
            let page = last.colour(x: 8, y: y)
            // The panel's drawn top stands a fixed distance below its slot's
            // top at rest, which every frame keeps.
            let inset =
                try #require(last.run(x: x, colour: panel)).lowerBound
                - Int(slot.minY)
            var found = opened.offTop(
                "open",
                panel: (panel, over: page),
                x: x,
                inset: inset
            )

            // The open card, clicked again, closes the detail.
            let closed = try await run.click(
                card: title,
                then: .closed,
                pictures: true
            )
            found += closed.offTop(
                "close",
                panel: (panel, over: page),
                x: x,
                inset: inset
            )
            #expect(
                found.isEmpty,
                "\(found.count) frames draw the panel off its slot's top: \(found.prefix(10).joined(separator: " / "))"
            )
        }
    }
}

extension RecordedChange {
    /// The pictures whose panel, found by its colour down column `x`, has its
    /// top anywhere but at its slot's top in the sample the picture shows
    /// (`GridMotionChecks.pictureProblems`). Spec: "Every frame draws the
    /// open detail only inside its row." The detail fades in as it opens and
    /// out as it closes, on a layer inside its slot, so a picture shows the
    /// panel's colour drawn over the page's at an opacity that the picture
    /// gives.
    func offTop(
        _ step: String,
        panel: (colour: [UInt8], over: [UInt8]),
        x: Int,
        inset: Int
    ) -> [String] {
        GridMotionChecks.pictureProblems(self) { sample, pixels in
            guard let slot = sample.detail, slot.height > 100 else {
                return nil
            }
            // A picture judges the panel only where it stands in view: below
            // the visible area, the window draws other views.
            let row = Int(max(slot.minY, sample.visible.minY)) + inset + 12
            guard Double(row) < sample.visible.maxY else { return nil }
            let seen = pixels.colour(x: x, y: row)
            guard Self.fadedPanel(seen, panel: panel),
                let run = pixels.run(x: x, containing: row, colour: seen)
            else { return nil }
            // The panel draws only inside the visible area.
            let top = max(Double(run.lowerBound), sample.visible.minY)
            let slotTop = max(slot.minY, sample.visible.minY) + Double(inset)
            return abs(top - slotTop) <= 2
                ? []
                : [
                    "\(step): the panel's top is at \(Int(top)), its slot's at \(Int(slotTop))"
                ]
        }
    }

    /// Whether `seen` is the panel's colour drawn over the page's at one
    /// opacity in each channel, with a tenth of a channel's span to spare,
    /// and that opacity at least a third, so that the panel stands apart
    /// from the page.
    private static func fadedPanel(
        _ seen: [UInt8],
        panel: (colour: [UInt8], over: [UInt8])
    ) -> Bool {
        let shares = zip(seen, zip(panel.colour, panel.over))
            .compactMap { seen, colours -> Double? in
                let span = Double(colours.0) - Double(colours.1)
                guard abs(span) >= 8 else { return nil }
                return (Double(seen) - Double(colours.1)) / span
            }
        guard let low = shares.min(), let high = shares.max() else {
            return false
        }
        return high - low <= 0.15 && low >= 0.33 && high <= 1.1
    }
}
