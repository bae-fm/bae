import Foundation
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person opens an album whose detail is taller than the grid's visible
/// area, and closes it, in a window of the running app, with events sent to
/// the window. The app records its own window (`MotionRecording`); on every
/// picture that shows the detail's panel, the panel's top edge stands at its
/// slot's top, so the panel opens and closes with its row and is never drawn
/// above it. The test holds the close at three moments, since macOS can give
/// no picture of a window for longer than a closing panel shows.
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
            // The oldest album has the tracks. The list sorts oldest first,
            // so that the album comes first and its detail opens in view
            // below the first row: at the end of the list, the detail would
            // open below the view, which keeps the row on top where it
            // stands.
            let albums = run.session.albums
            try GridWindow.setUpSort(GridLibraryFixture.oldestFirst, of: albums)
            let title = "Album 00"
            try await run.settled("\(title) to come first") {
                run.recording.cardRows().first?.first?.title == title
            }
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
            let y = Int(slot.minY) + 20
            try #require(
                rest.visible.contains(CGPoint(x: x, y: y)),
                "the open detail's panel stands out of view at (\(x), \(y)): the slot is \(slot), the visible area \(rest.visible)"
            )
            let panel = try PanelColumn(
                x: x,
                row: y,
                slot: slot,
                atRestIn: #require(opened.frames?.last).pixels()
            )
            let found = GridMotionChecks.pictureProblems(
                opened,
                panel.offTop
            )
            #expect(
                found.isEmpty,
                "\(found.count) frames of the opening draw the panel off its slot's top: \(found.prefix(10).joined(separator: " / "))"
            )

            try await closeStaysAtTheTopOfItsRow(
                of: title,
                detail: #require(rest.detailSlot).name,
                panel: panel,
                in: run
            )
        }
    }

    /// Clicks the open card `title` again, which closes its `detail`, and
    /// checks at three moments of the close that `panel` stands at its slot's
    /// top.
    private func closeStaysAtTheTopOfItsRow(
        of title: String,
        detail: String,
        panel: PanelColumn,
        in run: GridWindow
    ) async throws {
        try await run.window.holdingMotion { clock in
            try await run.click(card: title)
            try await Wait.until("the detail to start closing") {
                run.recording.passes().last?.motion == true
            }
            try await clock.startMotions()
            // The panel shows apart from the page for the first tenth
            // of a second of its close.
            for _ in 1...3 {
                clock.advance(by: 0.03)
                _ = try await run.opacity(of: detail, "the closing detail")
                var found = ["the window has no picture"]
                try await Wait.until(
                    "a picture of the closing panel at its slot's top: \(found)"
                ) {
                    guard let sample = run.recording.samples().last,
                        let frame = run.recording.frames().last
                    else { return false }
                    found = panel.heldOffTop(sample, try frame.pixels())
                    return found.isEmpty
                }
            }
        }
    }
}

/// The column of the window's pictures down which the test finds the open
/// detail's panel by its colour. The detail fades in as it opens and out as
/// it closes, on a layer inside its slot, so a picture shows the panel's
/// colour drawn over the page's at an opacity that the picture gives.
private struct PanelColumn {
    let x: Int
    /// The panel's colour at rest, and the page's beside it, over which the
    /// panel fades.
    let colours: GridMotionChecks.PanelColours
    /// How far below its slot's top the panel's drawn top stands at rest,
    /// which every frame keeps.
    let inset: Int

    /// Reads the colours at `row` of a picture that shows the panel at rest
    /// in `slot`.
    init(
        x: Int,
        row: Int,
        slot: CGRect,
        atRestIn pixels: MotionRecording.Pixels
    )
        throws
    {
        self.x = x
        colours = GridMotionChecks.PanelColours(
            fill: pixels.colour(x: x, y: row),
            page: pixels.colour(x: 8, y: row)
        )
        inset =
            try #require(pixels.run(x: x, colour: colours.fill)).lowerBound
            - Int(slot.minY)
    }

    /// What the picture `pixels` shows wrong if it shows `sample`: the panel
    /// has its top anywhere but at its slot's top. Nil when the picture shows
    /// no panel that stands apart from the page, at an opacity of a third or
    /// more, or the sample has none in view. Spec: "Every frame draws the
    /// open detail only inside its row."
    func offTop(
        _ sample: MotionRecording.Sample,
        _ pixels: MotionRecording.Pixels
    ) -> [String]? {
        guard let slot = sample.detail, slot.height > 100,
            let shown = shown(in: pixels, slot: slot, sample: sample),
            shown.opacities.lowerBound >= 0.33
        else { return nil }
        return offTop(shown.top, slot: slot, sample: sample)
    }

    /// What the picture `pixels` shows wrong while the test holds the
    /// window's motion at `sample`: no panel at the opacity of the sample's
    /// detail, as in a picture from before the hold, or a panel with its top
    /// anywhere but at its slot's top.
    func heldOffTop(
        _ sample: MotionRecording.Sample,
        _ pixels: MotionRecording.Pixels
    ) -> [String] {
        guard let detail = sample.detailSlot else {
            return ["the grid shows no detail"]
        }
        let opacity = sample.opacity(ofSlot: detail.name)
        guard
            let shown = shown(in: pixels, slot: detail.frame, sample: sample)
        else {
            return ["the picture shows no panel; its opacity is \(opacity)"]
        }
        let middle =
            (shown.opacities.lowerBound + shown.opacities.upperBound) / 2
        // Two holds stand more than twice this far apart, and a picture at
        // rest stands further than this from the first.
        guard abs(middle - opacity) <= 0.1 else {
            return [
                "the picture shows the panel at opacity \(middle), not \(opacity)"
            ]
        }
        return offTop(shown.top, slot: detail.frame, sample: sample)
    }

    private func offTop(
        _ top: Int,
        slot: CGRect,
        sample: MotionRecording.Sample
    ) -> [String] {
        // The panel draws only inside the visible area.
        let top = max(Double(top), sample.visible.minY)
        let slotTop = max(slot.minY, sample.visible.minY) + Double(inset)
        return abs(top - slotTop) <= 2
            ? []
            : [
                "the panel's top is at \(Int(top)), its slot's at \(Int(slotTop))"
            ]
    }

    /// The first row of the panel in a picture of `sample`, and the opacities
    /// that its colour gives in each channel; nil when the sample's `slot` is
    /// out of view or the picture shows another colour there. Below the
    /// visible area, the window draws other views.
    private func shown(
        in pixels: MotionRecording.Pixels,
        slot: CGRect,
        sample: MotionRecording.Sample
    ) -> (top: Int, opacities: ClosedRange<Double>)? {
        let row = Int(max(slot.minY, sample.visible.minY)) + inset + 12
        guard Double(row) < sample.visible.maxY else { return nil }
        let seen = pixels.colour(x: x, y: row)
        guard let opacities = opacities(of: seen),
            let run = pixels.run(x: x, containing: row, colour: seen)
        else { return nil }
        return (run.lowerBound, opacities)
    }

    /// The opacities, by channel, at which `seen` is the panel's colour drawn
    /// over the page's; nil when they stand more than 0.15 apart or pass 1.1,
    /// so that `seen` is another colour.
    private func opacities(of seen: [UInt8]) -> ClosedRange<Double>? {
        let shares = zip(seen, zip(colours.fill, colours.page))
            .compactMap { seen, rest -> Double? in
                let span = Double(rest.0) - Double(rest.1)
                guard abs(span) >= 8 else { return nil }
                return (Double(seen) - Double(rest.1)) / span
            }
        guard let low = shares.min(), let high = shares.max(),
            high - low <= 0.15, high <= 1.1
        else { return nil }
        return low...high
    }
}
