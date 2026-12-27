import Foundation
import Testing

@testable import MacComponents

/// The rules the window's pictures keep of the open detail's panel: where
/// the panel is, how its corners are drawn, and that its shadow never shows
/// without it.
extension GridMotionChecks {
    /// No picture shows a panel's shadow with nothing drawn over it. The
    /// shadow draws only outside the panel (`AlbumGridShadowView`), so a
    /// shadow alone shows as a band darker than the page just beside the
    /// slot's right edge, at rows where the panel's column `x` shows the
    /// page. A row counts when the band, 4 points right of `slot`, is darker
    /// than the page at the window's left margin and column `x` matches the
    /// page there. A run of 80 such rows is a lone shadow: the gap between a
    /// panel's bottom and the next row of cards, where a shown panel's
    /// shadow also falls, is shorter. No picture at all is a problem. Spec: "A detail's panel and its shadow
    /// appear in the same frame."
    static func loneShadow(
        _ frames: [MotionRecording.Frame],
        x: Int,
        slot: CGRect,
        visible: CGRect
    ) -> [String] {
        if frames.isEmpty { return ["there is no picture"] }
        func light(_ colour: [UInt8]) -> Int {
            colour.reduce(0) { $0 + Int($1) }
        }
        let edge = Int(slot.maxX) + 4
        return frames.compactMap { frame in
            let time = String(format: "%.3f", frame.time)
            let pixels: MotionRecording.Pixels
            do {
                pixels = try frame.pixels()
            }
            catch {
                return "\(time): the picture cannot be read: \(error)"
            }
            var run = 0
            for y in Int(visible.minY)..<min(Int(visible.maxY), pixels.height) {
                let page = pixels.colour(x: 8, y: y)
                let shadowed =
                    light(pixels.colour(x: edge, y: y)) < light(page) - 12
                let empty = MotionRecording.Pixels.similar(
                    pixels.colour(x: x, y: y),
                    page
                )
                run = shadowed && empty ? run + 1 : 0
                if run == 80 {
                    frame.attach(named: "lone panel shadow")
                    return "\(time): a shadow with no panel down to row \(y)"
                }
            }
            return nil
        }
    }

    /// Why a picture shows no panel in the slot a check reads.
    struct NoPanel: Error, CustomStringConvertible {
        let description: String
    }

    /// The panel opens and closes at a fixed top and width. Its fill
    /// changes colour as it fades. A cover in the row below can cross the
    /// probe row, but its colour does not extend up to the panel's top.
    private struct Panel {
        let bottom: Int
        let colours: PanelColours

        /// The row at which the panel of `slot` shows its fill, clear of
        /// its border and its contents.
        static func probeRow(of slot: CGRect) -> Int { Int(slot.minY) + 20 }

        init(in pixels: MotionRecording.Pixels, slot: CGRect) throws(NoPanel) {
            let x = Int(slot.maxX) - 70
            let row = Self.probeRow(of: slot)
            guard row >= 0, row < pixels.height, x >= 0,
                Int(slot.maxX) <= pixels.width
            else {
                throw NoPanel(
                    description:
                        "the picture of \(pixels.width) by \(pixels.height) lacks the panel's fill at (\(x), \(row))"
                )
            }
            let fill = pixels.colour(x: x, y: row)
            let page = pixels.colour(x: 8, y: row)
            guard !MotionRecording.Pixels.similar(fill, page),
                let run = pixels.run(x: x, containing: row, colour: fill)
            else {
                throw NoPanel(
                    description:
                        "the picture shows \(fill) at (\(x), \(row)), as the page beside it does, \(page)"
                )
            }
            guard abs(Double(run.lowerBound) - slot.minY) <= 3 else {
                throw NoPanel(
                    description:
                        "the picture shows \(fill) from row \(run.lowerBound) to \(run.upperBound), not from the slot's top at \(slot.minY)"
                )
            }
            bottom = run.upperBound
            colours = PanelColours(fill: fill, page: page)
        }

        /// The row below the panel's border, which follows its last row of
        /// fill.
        var end: Double { Double(bottom + 2) }

        /// Whether the panel ends at row `maxY`.
        func ends(at maxY: CGFloat) -> Bool { abs(end - maxY) <= 2 }

        /// Match the bottom before inspecting the corner. A later sample
        /// can already show a collapsed slot while the picture still shows
        /// a tall panel. The last fill pixel can precede the border.
        func match(in samples: ArraySlice<MotionRecording.Sample>)
            -> (index: Int, slot: CGRect)?
        {
            var best: (index: Int, slot: CGRect)?
            var distance = CGFloat.infinity
            for index in samples.indices {
                let sample = samples[index]
                guard let slot = sample.detail, slot.height > 0,
                    sample.visible.minY <= slot.minY,
                    slot.minY + 20 < sample.visible.maxY
                else { continue }
                let gap = abs(slot.maxY - CGFloat(bottom))
                if gap < distance {
                    distance = gap
                    best = (index, slot)
                }
                if gap <= 2 { break }
            }
            return best
        }

        func panelEnds(in sample: MotionRecording.Sample, slot: CGRect)
            -> [String]
        {
            if Double(bottom) > slot.maxY + 2 {
                return [
                    "the panel reaches row \(bottom) below its slot at \(Int(slot.maxY))"
                ]
            }
            let below = cards(sample).values.map(\.minY)
                .filter { $0 >= slot.minY - 1 }.min()
            if let below, Double(bottom) > below + 2 {
                return [
                    "the panel reaches row \(bottom) over the cards at \(Int(below))"
                ]
            }
            return []
        }

        /// Three points inside the right edge, the last row of a rounded
        /// panel shows the page through the arc.
        func panelCorners(in pixels: MotionRecording.Pixels, slot: CGRect)
            -> [String]
        {
            let x = Int(slot.maxX) - 3
            let corner = pixels.colour(x: x, y: bottom)
            if MotionRecording.Pixels.nearer(
                corner,
                to: colours.fill,
                than: colours.page
            ) {
                return [
                    "the panel shows a square bottom right corner at (\(x), \(bottom))"
                ]
            }
            return []
        }
    }

    /// The panel's fill and the page beside it at the panel's probe row of
    /// one picture. Read from a picture of the panel at rest, they give
    /// what a picture of the panel at opacity `o` shows: the page plus `o`
    /// times the difference.
    struct PanelColours {
        let fill: [UInt8]
        let page: [UInt8]

        init(fill: [UInt8], page: [UInt8]) {
            self.fill = fill
            self.page = page
        }

        /// Throws unless the picture shows the panel at rest in `slot`: from
        /// the slot's top to its bottom.
        init(atRestIn pixels: MotionRecording.Pixels, slot: CGRect)
            throws(NoPanel)
        {
            let panel = try Panel(in: pixels, slot: slot)
            guard panel.ends(at: slot.maxY) else {
                throw NoPanel(
                    description:
                        "the picture shows the panel to row \(panel.end), not to the slot's bottom at \(slot.maxY)"
                )
            }
            self = panel.colours
        }

        /// Whether a picture of `sample` can show no panel fill at the probe
        /// row of `slot`, given the colours of the panel at rest: the
        /// sample has no detail, its panel ends at or above that row, or it
        /// draws the panel so faint that the fill matches the page there.
        func showsNoFill(_ sample: MotionRecording.Sample, slot: CGRect)
            -> Bool
        {
            guard let detail = sample.detailSlot else { return true }
            // The panel's last row is its border.
            guard detail.frame.maxY - 1 > Double(Panel.probeRow(of: slot))
            else { return true }
            let opacity = sample.opacity(ofSlot: detail.name)
            let seen = zip(fill, page)
                .map { fill, page in
                    UInt8(
                        (Double(page) + opacity * (Double(fill) - Double(page)))
                        .rounded()
                    )
                }
            return MotionRecording.Pixels.similar(seen, page)
        }
    }

    /// How many pictures of a change showed the panel and its bottom edge.
    /// macOS can draw no window for 200 ms while a capture of another window
    /// starts, longer than a closing panel shows, so a change with no picture
    /// of its panel is no problem: `heldPanelProblems` checks a panel that the
    /// test holds still.
    private struct PanelCoverage {
        var panels = 0
        var corners = 0
        var skipped: [String] = []

        func attach(
            on frames: [MotionRecording.Frame],
            of change: RecordedChange
        ) {
            let summary =
                "Of \(frames.count) pictures, the test checked panel bounds in \(panels) and corners in \(corners)."
            let report = ([summary] + skipped).joined(separator: "\n")
            Attachment.record(
                Data(report.utf8),
                named:
                    "Panel checks \(panels), corner checks \(corners) at \(change.input).txt"
            )
        }
    }

    /// What the pictures of `change` show wrong of the detail's panel in
    /// `slot`, which `rest` shows at rest: a panel below its slot or over
    /// the cards, a square corner, a panel that no sample has a slot for,
    /// and a picture with no panel fill where every sample it may show
    /// draws the fill apart from the page. A change that the test recorded
    /// without pictures is a problem.
    static func panelProblems(
        _ change: RecordedChange,
        slot: CGRect,
        rest: PanelColours
    ) -> [String] {
        guard let frames = change.frames else {
            return [recordedWithoutPictures]
        }
        let steps = refined(change.shownSamples, spring: change.spring)
        var coverage = PanelCoverage()
        let found = readPictures(frames, of: change, steps: steps) {
            frame,
            pixels,
            may in
            let candidates = steps.samples[may]
            let time = String(format: "%.3f", frame.time)
            let panel: Panel
            do { panel = try Panel(in: pixels, slot: slot) }
            catch {
                // Keep the earliest sample that explains the missing fill,
                // so that the next picture may show any sample from there.
                guard
                    let index = candidates.firstIndex(where: {
                        rest.showsNoFill($0, slot: slot)
                    })
                else {
                    return (
                        may.lowerBound,
                        [
                            "the picture lacks the panel at row \(Int(slot.minY)) that samples \(may) show"
                        ]
                    )
                }
                let sample = candidates[index]
                let detail =
                    sample.detailSlot.map { drawn in
                        "height \(drawn.frame.height), opacity \(sample.opacities[drawn.name].map { String(format: "%.2f", $0) } ?? "not recorded")"
                    } ?? "no detail"
                coverage.skipped.append(
                    "The picture at \(time) shows no panel fill at row \(Int(slot.minY)). Sample \(index) has \(detail)."
                )
                return (index, [])
            }
            guard let match = panel.match(in: candidates) else {
                return (
                    may.lowerBound,
                    [
                        "the picture shows a panel to row \(panel.bottom) but samples \(may) have no visible slot for it"
                    ]
                )
            }
            let sample = steps.samples[match.index]
            coverage.panels += 1
            var problems = panel.panelEnds(in: sample, slot: match.slot)
            if Double(panel.bottom) < sample.visible.maxY - 8 {
                coverage.corners += 1
                problems += panel.panelCorners(in: pixels, slot: slot)
            }
            else {
                coverage.skipped.append(
                    "The picture at \(time) shows the panel to row \(panel.bottom). The viewport ends at \(sample.visible.maxY) in sample \(match.index)."
                )
            }
            return (match.index, problems)
        }
        coverage.attach(on: frames, of: change)
        return found
    }

    /// What the picture `frame` shows wrong of the detail's panel while the
    /// test holds the window's motion at `sample`, whose detail has the frame
    /// `drawn`: no panel at the top of `slot`, where it stood at rest, a panel
    /// that ends off `drawn` or over the cards, or a square corner.
    static func heldPanelProblems(
        _ frame: MotionRecording.Frame,
        at sample: MotionRecording.Sample,
        drawn: CGRect,
        slot: CGRect
    ) throws -> [String] {
        let pixels = try frame.pixels()
        let panel: Panel
        do { panel = try Panel(in: pixels, slot: slot) }
        catch { return [error.description] }
        guard panel.ends(at: drawn.maxY) else {
            return ["the panel ends at row \(panel.end), not at \(drawn.maxY)"]
        }
        return panel.panelEnds(in: sample, slot: drawn)
            + panel.panelCorners(in: pixels, slot: slot)
    }
}
