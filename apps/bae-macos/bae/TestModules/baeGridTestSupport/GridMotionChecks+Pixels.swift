import BaeKit
import Foundation
import Testing

@testable import MacComponents
@testable import baeAppHost

/// The rules the window's pictures keep through one change, read from the
/// colours of the fixture's covers: each cover is one flat colour, so a
/// picture shows where each cover is drawn, and the rules compare that with
/// the frames at which the grid's samples show the cards and the detail
/// (`GridMotionChecks`).
extension GridMotionChecks {
    /// Where a card of frame `card` has its cover: the card pads its cover
    /// by `ThemeSpace.compact` on each side and above, and the cover is as
    /// wide as the card's frame leaves it (`AlbumCardLayout`).
    static func coverRect(in card: CGRect) -> CGRect {
        let inset = Double(ThemeSpace.compact)
        let side = card.width - 2 * inset
        return CGRect(
            x: card.minX + inset,
            y: card.minY + inset,
            width: side,
            height: side
        )
    }

    /// How far a detail panel's shadow reaches past its slot, at most.
    static let panelShadowReach =
        ThemeShadow.panelBlur + ThemeShadow.panelOffset

    /// The album an album slot's name gives, as the slot names begin it.
    static func albumId(_ key: String) -> String {
        key.split(separator: "\"", omittingEmptySubsequences: false)
            .prefix(2).joined(separator: "\"")
    }

    /// The colour of the cover of the album the slot `key` of `facts`
    /// draws, by the titles the grid has drawn (`titles` gives each album's
    /// title by its id); nil for a slot that draws no album, or an album with
    /// no title drawn or another title.
    static func coverColour(
        of key: String,
        in facts: some GridFacts,
        titles: [String: String]
    ) -> [UInt8]? {
        guard let albumId = facts.albums[key], let title = titles[albumId]
        else { return nil }
        return fixtureColour(ofTitle: title)
    }

    /// The colour of the cover the fixture library gives the album titled
    /// `title` (for example, "Album 07"), or nil for a title outside the fixture.
    static func fixtureColour(ofTitle title: String) -> [UInt8]? {
        guard title.hasPrefix("Album "),
            let index = Int(title.dropFirst("Album ".count))
        else { return nil }
        return [
            UInt8(40 + index * 53 % 190),
            UInt8(60 + index * 97 % 170),
            UInt8(90 + index * 29 % 150),
        ]
    }

    /// Whether the picture `pixels` shows the cover of each card whose
    /// cover's middle `pass` places in view, in the colour its fixture album
    /// gives it (`titles` gives each album's title by its id), which a
    /// picture shows once it shows `pass`. An open detail can leave no card
    /// wholly in view.
    static func showsCovers(
        of pass: MotionRecording.Pass,
        titles: [String: String],
        in pixels: MotionRecording.Pixels
    ) -> Bool {
        let middles = cards(pass)
            .compactMap { key, card -> (key: String, middle: CGPoint)? in
                let cover = coverRect(in: card)
                let middle = CGPoint(x: cover.midX, y: cover.midY)
                return pass.visible.contains(middle) ? (key, middle) : nil
            }
        guard middles.count >= 2 else { return false }
        return middles.allSatisfy { key, middle in
            guard let colour = coverColour(of: key, in: pass, titles: titles)
            else {
                return false
            }
            return MotionRecording.Pixels.similar(
                pixels.colour(x: Int(middle.x), y: Int(middle.y)),
                colour
            )
        }
    }

    /// The problem of a picture check on a change that the test recorded
    /// without pictures.
    static let recordedWithoutPictures =
        "the test recorded the change without pictures: record it with pictures: true"

    /// The problem of a change that has no picture, with its passes and
    /// how many samples it has, when its samples show the screen change:
    /// the window gives a picture only of a screen that changed.
    private static func noPicture(_ change: RecordedChange) -> [String] {
        let shown = change.shownSamples
        guard
            shown.contains(where: {
                shown.first.map($0.looksDifferent(from:)) ?? false
            })
        else { return [] }
        let moving = change.samples.filter(\.motion).count
        return [
            "the change has no picture; its passes:\n\(timeline(change.passes))\nand \(change.samples.count) samples, \(moving) in motion"
        ]
    }

    /// What the pictures of a change show wrong, by `problems`, which says
    /// what a picture shows wrong if it shows a sample, or nil for a sample
    /// it cannot judge. A picture shows the grid as one sample read it, and
    /// the picture can show a refined sample up to two display frames ahead
    /// of its time, but no sample before the one the previous picture showed
    /// (RefinedSamples.indices). Of those samples the picture must show one
    /// in whole (the earliest it shows), and a picture that shows none is a
    /// problem, reported with the problems of the sample it shows with the
    /// fewest, and the sample of the whole change it shows best. A picture
    /// that may show a sample `problems` cannot judge, and shows none of the
    /// samples it can judge in whole, is skipped: it may show the sample not
    /// judged. A picture that cannot be read, or that no sample came before,
    /// is a problem, and so is a change whose pictures are all skipped,
    /// whose pictures the test attaches. The test's output counts the
    /// pictures judged, and names each picture skipped with the sample it
    /// shows best. The window gives a picture only of a screen that
    /// changed, so a change with no picture is a problem only when its
    /// samples show the screen change. A change that the test recorded
    /// without pictures is a problem.
    static func pictureProblems(
        _ change: RecordedChange,
        _ problems: (MotionRecording.Sample, MotionRecording.Pixels) ->
            [String]?
    ) -> [String] {
        guard let frames = change.frames else {
            return [recordedWithoutPictures]
        }
        if frames.isEmpty { return noPicture(change) }
        var judged = 0
        var skipped: [SkippedPicture] = []
        let steps = refined(change.shownSamples, spring: change.spring)
        let samples = steps.samples
        let found = readPictures(frames, of: change, steps: steps) {
            frame,
            pixels,
            may in
            guard
                let best = shownSample(
                    among: samples,
                    in: may,
                    by: pixels,
                    problems
                )
            else {
                skipped.append(
                    SkippedPicture(frame: frame, pixels: pixels, may: may)
                )
                return nil
            }
            judged += 1
            if best.problems.isEmpty { return best }
            let description = closest(
                of: pixels,
                samples: samples,
                may: may,
                problems
            )
            return (best.index, [description] + best.problems)
        }
        return found
            + judgedProblems(
                judged,
                of: frames,
                skipped: skipped,
                samples: samples,
                problems
            )
    }

    /// The recorder and the display link run on different clocks. Keep
    /// the candidates in display order, including repeats of the last match.
    private static func readPictures(
        _ frames: [MotionRecording.Frame],
        of change: RecordedChange,
        steps: RefinedSamples,
        judge: (MotionRecording.Frame, MotionRecording.Pixels, ClosedRange<Int>)
            -> (index: Int, problems: [String])?
    ) -> [String] {
        var found: [String] = []
        var shown = 0
        for frame in frames {
            let time = String(format: "%.3f", frame.time)
            let pixels: MotionRecording.Pixels
            do {
                pixels = try frame.pixels()
            }
            catch {
                found.append(
                    "\(time): the test could not read the picture: \(error)"
                )
                continue
            }
            guard let around = steps.indices(around: frame.time) else {
                found.append("\(time): no sample of the grid came before it")
                continue
            }
            let may = min(shown, around.upperBound)...around.upperBound
            guard let best = judge(frame, pixels, may) else { continue }
            shown = best.index
            if !best.problems.isEmpty {
                change.attach(frame, of: frames, named: "picture with problems")
                found += best.problems.map { "\(time): \($0)" }
            }
        }
        return found
    }

    /// A picture `pictureProblems` skipped, and the samples it may show.
    private struct SkippedPicture {
        let frame: MotionRecording.Frame
        let pixels: MotionRecording.Pixels
        let may: ClosedRange<Int>
    }

    /// Prints how many of the change's pictures were judged, and each
    /// picture skipped with the sample it shows best; with none judged,
    /// attaches the pictures and returns that problem.
    private static func judgedProblems(
        _ judged: Int,
        of frames: [MotionRecording.Frame],
        skipped: [SkippedPicture],
        samples: [MotionRecording.Sample],
        _ problems: (MotionRecording.Sample, MotionRecording.Pixels) ->
            [String]?
    ) -> [String] {
        let named = skipped.map { picture in
            String(format: "%.3f", picture.frame.time) + " ("
                + closest(
                    of: picture.pixels,
                    samples: samples,
                    may: picture.may,
                    problems
                ) + ")"
        }
        print(
            "PICTURES: \(judged) of \(frames.count) judged; skipped, each showing a sample not judged or no judged sample in whole: \(named.isEmpty ? "none" : named.joined(separator: " / "))"
        )
        if judged > 0 { return [] }
        for picture in skipped {
            picture.frame.attach(named: "unjudged picture")
        }
        return [
            "none of the change's \(frames.count) pictures shows a sample the check can judge"
        ]
    }

    /// Of the samples in `range`, the earliest that the picture `pixels`
    /// shows in whole, by `problems`, else the one it shows with the fewest
    /// problems; nil when `problems` judges none of them, or when the
    /// picture shows none of the judged ones in whole and may show one not
    /// judged. The earliest sample the picture can show leaves the later
    /// pictures the most samples to show.
    private static func shownSample(
        among samples: [MotionRecording.Sample],
        in range: ClosedRange<Int>,
        by pixels: MotionRecording.Pixels,
        _ problems: (MotionRecording.Sample, MotionRecording.Pixels) ->
            [String]?
    ) -> (index: Int, problems: [String])? {
        var best: (index: Int, problems: [String])?
        var unjudged = false
        for index in range {
            guard let wrong = problems(samples[index], pixels) else {
                unjudged = true
                continue
            }
            if wrong.count < (best?.problems.count ?? .max) {
                best = (index, wrong)
            }
            if wrong.isEmpty { break }
        }
        guard let best, best.problems.isEmpty || !unjudged else { return nil }
        return best
    }

    /// Which sample of the whole change the picture `pixels` shows with the
    /// fewest problems, beside the samples it may show (`may`): whether the
    /// picture shows a sample before or after those, which a failure prints.
    private static func closest(
        of pixels: MotionRecording.Pixels,
        samples: [MotionRecording.Sample],
        may: ClosedRange<Int>,
        _ problems: (MotionRecording.Sample, MotionRecording.Pixels) ->
            [String]?
    ) -> String {
        // Only the samples near those the picture may show: all of them
        // is a pass over the whole recording for each picture.
        let near =
            max(
                0,
                may.lowerBound - 8
            )...min(samples.count - 1, may.upperBound + 8)
        let counts = samples.indices.map {
            near.contains($0) ? problems(samples[$0], pixels)?.count : nil
        }
        let times = { (index: Int) in
            String(format: "%.3f", samples[index].time)
        }
        let mays = counts[may].map { $0.map(String.init) ?? "-" }
            .joined(separator: " ")
        let judged = counts.enumerated()
            .compactMap { index, count in
                count.map { (index: index, count: $0) }
            }
        guard let best = judged.min(by: { $0.count < $1.count }) else {
            return "no sample of the change can be judged"
        }
        return
            "the picture shows sample \(best.index) of \(samples.count) (at \(times(best.index))) best, with \(best.count) problems; it may show samples \(may.lowerBound) to \(may.upperBound) (at \(times(may.lowerBound)) to \(times(may.upperBound))), with \(mays)"
    }

    /// What the pictures of a change show of the covers, by the grid's
    /// samples, read as `pictureProblems` reads them: a picture that shows
    /// none of the samples it may show, such as a cover drawn at a size or a
    /// place that no sample read, is a problem. In the sample it shows:
    /// - no card in view is blank: the middle of each card's cover that the
    ///   sample places wholly in view shows the cover's colour, or the colour
    ///   fading over the page, unless another card is drawn over that place;
    /// - with `sizes`, each cover is as large as its card's frame gives it:
    ///   its left, top, right and bottom edges stand within 1 point of the
    ///   cover's place in the card's frame, for each card that no other
    ///   card overlaps, and a change none of whose pictures measures a cover
    ///   is a problem. The test's output names each card never measured.
    ///
    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank."
    static func coverProblems(
        _ change: RecordedChange,
        titles: [String: String],
        sizes: Bool
    ) -> [String] {
        var covers = CoverSizes()
        let found = pictureProblems(change) { sample, pixels in
            coverProblems(
                of: sample,
                in: pixels,
                titles: titles,
                sizes: sizes,
                recording: &covers
            )
        }
        guard sizes, let frames = change.frames, !frames.isEmpty else {
            return found
        }
        let never = covers.unmeasured.subtracting(covers.measured).sorted()
        print(
            "COVER SIZES: \(covers.measured.count) cards measured; never measured: \(never.isEmpty ? "none" : never.joined(separator: " "))"
        )
        return covers.measured.isEmpty
            ? found + ["no picture of the change measured a cover's size"]
            : found
    }

    /// The cards whose cover's size the pictures of a change could and could
    /// not measure.
    private struct CoverSizes {
        var measured: Set<String> = []
        var unmeasured: Set<String> = []
    }

    /// What the picture `pixels` shows wrong of the covers if it shows
    /// `sample`; with `sizes`, records each cover it measures or cannot.
    private static func coverProblems(
        of sample: MotionRecording.Sample,
        in pixels: MotionRecording.Pixels,
        titles: [String: String],
        sizes: Bool,
        recording covers: inout CoverSizes
    ) -> [String] {
        var found: [String] = []
        let all = cards(sample)
        for (key, card) in all where sample.visible.contains(card) {
            guard
                let colour = coverColour(of: key, in: sample, titles: titles)
            else {
                found.append("the grid drew no known title for \(key)")
                continue
            }
            let place = coverRect(in: card)
            // A card that moves over its neighbours covers part of them, as
            // a card does that is drawn over another: the middle of a cover
            // under another card, and the size of a cover that another card
            // overlaps, show that card.
            let others = all.filter { $0.key != key }.map(\.value)
            if others.contains(where: {
                $0.contains(CGPoint(x: place.midX, y: place.midY))
            }) {
                continue
            }
            let seen = pixels.colour(x: Int(place.midX), y: Int(place.midY))
            let page = pixels.colour(x: 8, y: Int(place.midY))
            guard
                MotionRecording.Pixels.similar(seen, colour)
                    || fades(seen, from: page, to: colour)
            else {
                found.append(
                    "the cover of \(key) shows \(seen), not its colour \(colour), at \(place)"
                )
                continue
            }
            guard sizes,
                !others.contains(where: { $0.intersects(card) })
            else { continue }
            // A cover that fades over the page shows no edge to measure.
            guard let drawn = drawnCover(in: pixels, at: place, colour: colour)
            else {
                covers.unmeasured.insert(key)
                continue
            }
            covers.measured.insert(key)
            let off = misfit(drawn, place)
            if off > 2 {
                found.append(
                    "the cover of \(key) is drawn at \(drawn), its card's frame gives \(place)"
                )
            }
        }
        return found
    }

    /// How far the cover drawn at `drawn` stands from `place`, in points,
    /// edge by edge. The pictures have one pixel for each point, so an edge
    /// lands on a whole pixel, up to half a point from the card's frame, and
    /// the extent counts the pixels at least half covered. A cover that
    /// another card overlaps is drawn narrower or lower than its place, and
    /// keeps the edges the other card leaves: along each axis the two edges
    /// of a full cover must stand in place, and the nearer edge of a cover
    /// that is cut short. The samples between which a picture falls are drawn
    /// by `refined`, which puts a sample at most a point from the next.
    private static func misfit(_ drawn: CGRect, _ place: CGRect) -> Double {
        func off(
            _ low: Double,
            _ high: Double,
            _ placeLow: Double,
            _ placeHigh: Double
        ) -> Double {
            let first = abs(low - placeLow)
            let last = abs(high - placeHigh)
            return (high - low) < (placeHigh - placeLow) - 2
                ? min(first, last) : max(first, last)
        }
        return max(
            off(drawn.minX, drawn.maxX, place.minX, place.maxX),
            off(drawn.minY, drawn.maxY, place.minY, place.maxY)
        )
    }

    /// Where the picture draws the cover of colour `colour` that stands in
    /// `place`: the pixels of that colour around its middle, in a row and a
    /// column; nil when the picture shows no such run.
    private static func drawnCover(
        in pixels: MotionRecording.Pixels,
        at place: CGRect,
        colour: [UInt8]
    ) -> CGRect? {
        let at = (x: Int(place.midX), y: Int(place.midY))
        guard
            let across = coverExtent(
                pixels,
                x: at.x,
                y: at.y,
                alongRow: true,
                colour: colour
            ),
            let down = coverExtent(
                pixels,
                x: at.x,
                y: at.y,
                alongRow: false,
                colour: colour
            )
        else { return nil }
        return CGRect(
            x: across.lowerBound,
            y: down.lowerBound,
            width: across.count,
            height: down.count
        )
    }

    /// The detail's content lays out at one height through the change: the
    /// slot's own frame moves, and the content stays as tall as the panel
    /// ends or began.
    static func contentLaysOutOnce(_ change: RecordedChange) -> [String] {
        let heights = Set(
            change.passes.flatMap { $0.contentHeights.values }
                .filter { $0 > 0 }
                .map { ($0 * 2).rounded() / 2 }
        )
        return heights.count <= 1
            ? []
            : [
                "the detail's content laid out at \(heights.count) heights: \(heights.sorted().map { String(Int($0)) }.joined(separator: " "))"
            ]
    }

    /// Where a card's cover and the detail's slot overlap, the picture shows
    /// the panel over the cover: the middle of the overlap is not the cover's
    /// colour. The overlap leaves out the panel's rounded corners. A machine
    /// that draws few frames may show no overlap; a test tells that the
    /// change crosses covers under the panel from their paths
    /// (`coversCrossingPanel`).
    /// Spec: "Cards and artist headings draw over each other as they
    /// slide, and under the open detail's panel and its shadow."
    static func panelOverCards(
        _ change: RecordedChange,
        titles: [String: String]
    ) -> [String] {
        /// The part of a card's cover that stands over the panel in `sample`.
        func overlap(of card: CGRect, in sample: MotionRecording.Sample)
            -> CGRect?
        {
            guard let detail = sample.detail else { return nil }
            let part = coverRect(in: card)
                .intersection(
                    detail.insetBy(
                        dx: ThemeRadius.panel,
                        dy: ThemeRadius.panel
                    )
                )
                .intersection(sample.visible)
            return !part.isNull && part.width > 4 && part.height > 4
                ? part : nil
        }
        return pictureProblems(change) { sample, pixels in
            guard let detail = sample.detail else { return [] }
            return cards(sample)
                .compactMap { key, card -> String? in
                    guard
                        let colour = coverColour(
                            of: key,
                            in: sample,
                            titles: titles
                        )
                    else { return "the grid drew no known title for \(key)" }
                    let over = overlap(of: card, in: sample)
                    let cover = coverRect(in: card)
                    let part = over ?? cover
                    let at = CGPoint(x: part.midX, y: part.midY)
                    // A cover clear of the panel and its shadow tells which
                    // sample the picture shows.
                    let reach = panelShadowReach
                    let clear =
                        sample.visible.contains(at)
                        && !detail.insetBy(dx: -reach, dy: -reach).contains(at)
                        // Another card may be drawn over this one.
                        && !cards(sample)
                            .contains { $0.key != key && $0.value.contains(at) }
                    guard over != nil || clear else { return nil }
                    let shows = MotionRecording.Pixels.similar(
                        pixels.colour(x: Int(at.x), y: Int(at.y)),
                        colour
                    )
                    if over != nil {
                        return shows
                            ? "the cover of \(key) shows over the panel at \(at)"
                            : nil
                    }
                    return shows ? nil : "the cover of \(key) is not at \(at)"
                }
        }
    }

    /// How many covers the change moves under the detail's panel, whatever
    /// frames a machine draws of it: the grid's motion moves each slot from
    /// its place in the last pass before the change to its place in the
    /// change's last pass (`between`), every slot at the
    /// same share of its way, and a cover counts when at some share more
    /// than 4 points of it stand inside the panel, clear of its rounded
    /// corners, and in view.
    static func coversCrossingPanel(_ change: RecordedChange) -> Int {
        guard let before = change.before, let after = change.passes.last,
            let from = before.detail, let to = after.detail
        else { return 0 }
        let at = Self.between
        return cards(after)
            .count { key, end in
                guard let start = before.slots[key] else { return false }
                return stride(from: CGFloat(0), through: 1, by: 0.02)
                    .contains { share in
                        let part = coverRect(in: at(start, end, share))
                            .intersection(
                                at(from, to, share)
                                    .insetBy(
                                        dx: ThemeRadius.panel,
                                        dy: ThemeRadius.panel
                                    )
                            )
                            .intersection(
                                at(before.visible, after.visible, share)
                            )
                        return !part.isNull && part.width > 4
                            && part.height > 4
                    }
            }
    }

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

    /// The panel opens and closes at a fixed top and width. Its fill
    /// changes colour as it fades. A cover in the row below can cross the
    /// probe row, but its colour does not extend up to the panel's top.
    private struct Panel {
        let bottom: Int
        let colours: PanelColours

        /// The row at which the panel of `slot` shows its fill, clear of
        /// its border and its contents.
        static func probeRow(of slot: CGRect) -> Int { Int(slot.minY) + 20 }

        init?(in pixels: MotionRecording.Pixels, slot: CGRect) {
            let x = Int(slot.maxX) - 70
            let row = Self.probeRow(of: slot)
            guard row >= 0, row < pixels.height, x >= 0,
                Int(slot.maxX) <= pixels.width
            else { return nil }
            let fill = pixels.colour(x: x, y: row)
            let page = pixels.colour(x: 8, y: row)
            guard !MotionRecording.Pixels.similar(fill, page),
                let run = pixels.run(x: x, containing: row, colour: fill),
                abs(Double(run.lowerBound) - slot.minY) <= 3
            else { return nil }
            bottom = run.upperBound
            colours = PanelColours(fill: fill, page: page)
        }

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

        /// Nil when the picture shows no panel in `slot`.
        init?(in pixels: MotionRecording.Pixels, slot: CGRect) {
            guard let panel = Panel(in: pixels, slot: slot) else { return nil }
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
            guard let panel = Panel(in: pixels, slot: slot) else {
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
        guard let panel = Panel(in: pixels, slot: slot) else {
            return ["the picture shows no panel at row \(Int(slot.minY))"]
        }
        // The row after the last fill row is the panel's border.
        let end = Double(panel.bottom + 2)
        guard abs(end - drawn.maxY) <= 2 else {
            return ["the panel ends at row \(end), not at \(drawn.maxY)"]
        }
        return panel.panelEnds(in: sample, slot: drawn)
            + panel.panelCorners(in: pixels, slot: slot)
    }

    /// The opacity at which `colour` is drawn over `page` to give `seen`:
    /// each channel that `colour` and `page` tell apart gives it, and nil
    /// when the channels disagree or none tells them apart. A card fades in
    /// and out as it enters or leaves the view, and the resampled edge of a
    /// cover blends with the page and overshoots its colour.
    private static func opacity(
        of seen: [UInt8],
        over page: [UInt8],
        drawing colour: [UInt8]
    ) -> Double? {
        var opacities: [Double] = []
        for channel in 0..<3 {
            let span = Double(colour[channel]) - Double(page[channel])
            guard abs(span) > 20 else { continue }
            opacities.append(
                (Double(seen[channel]) - Double(page[channel])) / span
            )
        }
        guard let low = opacities.min(), let high = opacities.max(),
            high - low <= 0.08
        else { return nil }
        return (low + high) / 2
    }

    /// Whether `seen` is `colour` drawn over `page` at an opacity above a
    /// tenth and not past full.
    private static func fades(
        _ seen: [UInt8],
        from page: [UInt8],
        to colour: [UInt8]
    ) -> Bool {
        guard let shown = opacity(of: seen, over: page, drawing: colour)
        else { return false }
        return shown >= 0.1 && shown <= 1.05
    }

    /// Whether the pixel (`x`, `y`) is the cover of colour `colour`, or at
    /// least half of it is. The cover's edge pixels blend with what lies
    /// behind them, which is the page and, below and beside the cover, its
    /// shadow, so a pixel counts as half covered when its colour is no
    /// farther from the cover's than from its neighbour's one pixel further
    /// from the cover (`outward`, a step along the row or the column).
    static func isCover(
        _ pixels: MotionRecording.Pixels,
        x: Int,
        y: Int,
        outward: (x: Int, y: Int),
        colour: [UInt8]
    ) -> Bool {
        func inside(_ x: Int, _ y: Int) -> Bool {
            x >= 0 && x < pixels.width && y >= 0 && y < pixels.height
        }
        guard inside(x, y) else { return false }
        let seen = pixels.colour(x: x, y: y)
        if MotionRecording.Pixels.similar(seen, colour) { return true }
        guard inside(x + outward.x, y + outward.y) else { return false }
        let behind = pixels.colour(x: x + outward.x, y: y + outward.y)
        func away(_ other: [UInt8]) -> Int {
            zip(seen, other).map { abs(Int($0) - Int($1)) }.reduce(0, +)
        }
        return away(colour) <= away(behind)
    }

    /// The extent of the cover of colour `colour` along row `y` or column
    /// `x` through the pixel (`x`, `y`); nil when that pixel is no cover.
    static func coverExtent(
        _ pixels: MotionRecording.Pixels,
        x: Int,
        y: Int,
        alongRow: Bool,
        colour: [UInt8]
    ) -> ClosedRange<Int>? {
        let start = alongRow ? x : y
        return pixels.run(from: start) { at in
            let step = at < start ? -1 : 1
            return isCover(
                pixels,
                x: alongRow ? at : x,
                y: alongRow ? y : at,
                outward: alongRow ? (step, 0) : (0, step),
                colour: colour
            )
        }
    }
}
