import BaeKit
import Foundation
import Testing

@testable import bae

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

    /// The album an album slot's name gives, as the slot names begin it.
    static func albumId(_ key: String) -> String {
        key.split(separator: "\"", omittingEmptySubsequences: false)
            .prefix(2).joined(separator: "\"")
    }

    /// The colour of the cover of the album the slot `key` draws, by the
    /// titles the grid has drawn (`titles` gives each album's title by its
    /// id); nil for an album with no title drawn or another title.
    static func coverColour(of key: String, titles: [String: String])
        -> [UInt8]?
    {
        let parts = key.split(separator: "\"")
        guard parts.count > 1, let title = titles[String(parts[1])] else {
            return nil
        }
        return fixtureColour(ofTitle: title)
    }

    /// The colour of the cover the fixture library gives the album titled
    /// `title` ("Album 07": `bae-macos/test.sh` draws it), nil for another
    /// title.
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

    /// Whether the picture `pixels` shows the cover of each card `pass`
    /// places wholly in view in the colour its fixture album gives it
    /// (`titles` gives each album's title by its id), which a picture shows
    /// once it shows `pass`.
    static func showsCovers(
        of pass: MotionRecording.Pass,
        titles: [String: String],
        in pixels: MotionRecording.Pixels
    ) -> Bool {
        let cards = cards(pass).filter { pass.visible.contains($0.value) }
        guard cards.count >= 2 else { return false }
        return cards.allSatisfy { key, card in
            let middle = coverRect(in: card)
            guard let colour = coverColour(of: key, titles: titles) else {
                return false
            }
            return MotionRecording.Pixels.similar(
                pixels.colour(x: Int(middle.midX), y: Int(middle.midY)),
                colour
            )
        }
    }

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
    /// which sample that is the picture's time bounds: the last sample at or
    /// before the picture's time (the last before the change, for a picture
    /// the change has not yet moved) or the one after it
    /// (`RecordedChange.samples(around:)`), and no sample before the one the
    /// previous picture showed. Of those samples the picture must show one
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
    /// samples show the screen change.
    static func pictureProblems(
        _ change: RecordedChange,
        _ problems: (MotionRecording.Sample, MotionRecording.Pixels) ->
            [String]?
    ) -> [String] {
        if change.frames.isEmpty { return noPicture(change) }
        var found: [String] = []
        var shown = 0
        var judged = 0
        var skipped: [SkippedPicture] = []
        let samples = refined(change.shownSamples)
        for frame in change.frames {
            let time = String(format: "%.3f", frame.time)
            guard let pixels = frame.pixels() else {
                found.append("\(time): the picture cannot be read")
                continue
            }
            guard
                // The window draws a picture up to two display frames after
                // the sample that read its layers, ten of `refined`'s steps.
                let around = RecordedChange.indices(
                    around: frame.time,
                    in: samples,
                    after: 10
                )
            else {
                found.append("\(time): no sample of the grid came before it")
                continue
            }
            let may = min(shown, around.upperBound)...around.upperBound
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
                continue
            }
            judged += 1
            if !best.problems.isEmpty {
                change.attach(frame, named: "picture with problems")
                found.append(
                    "\(time): "
                        + closest(
                            of: pixels,
                            samples: samples,
                            may: may,
                            problems
                        )
                )
            }
            shown = best.index
            found += best.problems.map { "\(time): \($0)" }
        }
        return found
            + judgedProblems(
                judged,
                of: change,
                skipped: skipped,
                samples: samples,
                problems
            )
    }

    /// `samples` with `steps` more between each two, each as far along each
    /// card's curve through the samples as its time is. The compositor draws
    /// a moving card between two display frames, and a picture shows the
    /// frame it was drawn at, up to two frames after the sample that read
    /// the layers, so a picture matches one of these samples, with every
    /// card on its curve at one time, and a card drawn at another place than
    /// the others match no sample. A card's curve is a cubic through its two
    /// samples around the time, with the slopes the samples next to them
    /// give; a card that the earlier sample lacks, because the window had not
    /// committed it yet, continues backwards along the slope of its first
    /// two samples.
    static func refined(
        _ samples: [MotionRecording.Sample],
        between steps: Int = 4,
        everywhere: Bool = false
    ) -> [MotionRecording.Sample] {
        var all: [MotionRecording.Sample] = []
        for (index, sample) in samples.enumerated() {
            all.append(sample)
            guard index + 1 < samples.count else { continue }
            for step in 1...steps {
                all.append(
                    interpolated(
                        samples,
                        after: index,
                        Double(step) / Double(steps + 1),
                        everywhere: everywhere
                    )
                )
            }
        }
        return all
    }

    /// A card's frame at a time.
    private typealias Fix = (time: Double, rect: CGRect)

    private static func parts(_ rect: CGRect) -> [Double] {
        [rect.minX, rect.minY, rect.width, rect.height]
    }

    private static func rect(_ parts: [Double]) -> CGRect {
        CGRect(x: parts[0], y: parts[1], width: parts[2], height: parts[3])
    }

    /// The frame at `time` on the cubic through `from` and `to`, whose slopes
    /// at the two are those of the line through the fix before `from` and
    /// `to`, and through `from` and the fix beyond `to`; a missing fix gives
    /// the slope of the line from `from` to `to`.
    private static func hermite(
        before: Fix?,
        from: Fix,
        to: Fix,
        beyond: Fix?,
        at time: Double
    ) -> CGRect {
        let span = to.time - from.time
        let u = (time - from.time) / span
        let h00 = 2 * u * u * u - 3 * u * u + 1
        let h10 = u * u * u - 2 * u * u + u
        let h01 = -2 * u * u * u + 3 * u * u
        let h11 = u * u * u - u * u
        let start = parts(from.rect)
        let end = parts(to.rect)
        return rect(
            start.indices.map { part in
                let secant = (end[part] - start[part]) / span
                let entering =
                    before.map {
                        (end[part] - parts($0.rect)[part])
                            / (to.time - $0.time)
                    } ?? secant
                let leaving =
                    beyond.map {
                        (parts($0.rect)[part] - start[part])
                            / ($0.time - from.time)
                    } ?? secant
                return h00 * start[part] + h10 * span * entering
                    + h01 * end[part] + h11 * span * leaving
            }
        )
    }

    /// The frame at `time`, before `to`, of a card that continues along the
    /// line from `to` to `next`, backwards.
    private static func backwards(to: Fix, next: Fix?, at time: Double)
        -> CGRect
    {
        guard let next else { return to.rect }
        let from = parts(to.rect)
        let onward = parts(next.rect)
        let back = (to.time - time) / (next.time - to.time)
        return rect(
            from.indices.map { from[$0] - (onward[$0] - from[$0]) * back }
        )
    }

    /// The frame at `time`, after `from`, of a card that continues along the
    /// line from `before` to `from`; where it stands at `from` when it has
    /// no `before`.
    private static func forwards(from: Fix, before: Fix?, at time: Double)
        -> CGRect
    {
        guard let before else { return from.rect }
        let end = parts(from.rect)
        let start = parts(before.rect)
        let ahead = (time - from.time) / (from.time - before.time)
        return rect(end.indices.map { end[$0] + (end[$0] - start[$0]) * ahead })
    }

    /// The sample `share` of the way from `samples[index]` to the next.
    private static func interpolated(
        _ samples: [MotionRecording.Sample],
        after index: Int,
        _ share: Double,
        everywhere: Bool
    ) -> MotionRecording.Sample {
        let a = samples[index]
        let b = samples[index + 1]
        let before = index > 0 ? samples[index - 1] : nil
        let beyond = index + 2 < samples.count ? samples[index + 2] : nil
        let time = a.time + (b.time - a.time) * share
        func line(_ x: Double, _ y: Double) -> Double { x + (y - x) * share }
        func straight(_ x: CGRect, _ y: CGRect) -> CGRect {
            CGRect(
                x: line(x.minX, y.minX),
                y: line(x.minY, y.minY),
                width: line(x.width, y.width),
                height: line(x.height, y.height)
            )
        }
        func fix(_ sample: MotionRecording.Sample?, _ key: String) -> Fix? {
            sample.flatMap { sample in
                sample.slots[key].map { (sample.time, $0) }
            }
        }
        func curve(_ key: String) -> CGRect? {
            switch (fix(a, key), fix(b, key)) {
            case (let from?, let to?):
                return hermite(
                    before: fix(before, key),
                    from: from,
                    to: to,
                    beyond: fix(beyond, key),
                    at: time
                )
            case (nil, let to?) where everywhere || share >= 0.5:
                return backwards(to: to, next: fix(beyond, key), at: time)
            case (let from?, nil) where everywhere || share < 0.5:
                return forwards(
                    from: from,
                    before: fix(before, key),
                    at: time
                )
            default:
                return nil
            }
        }
        let near = share < 0.5 ? a : b
        var slots: [String: CGRect] = [:]
        for key in Set(a.slots.keys).union(b.slots.keys) {
            slots[key] = curve(key)
        }
        return MotionRecording.Sample(
            time: time,
            offset: line(a.offset, b.offset),
            motion: a.motion || b.motion,
            visible: straight(a.visible, b.visible),
            content: line(a.content, b.content),
            heading: a.heading.flatMap { x in
                b.heading.map { straight(x, $0) }
            },
            slots: slots,
            opacities: near.opacities,
            stack: near.stack
        )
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
        of change: RecordedChange,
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
            "PICTURES: \(judged) of \(change.frames.count) judged; skipped, each showing a sample not judged or no judged sample in whole: \(named.isEmpty ? "none" : named.joined(separator: " / "))"
        )
        if judged > 0 { return [] }
        for picture in skipped {
            picture.frame.attach(named: "unjudged picture")
        }
        return [
            "none of the change's \(change.frames.count) pictures shows a sample the check can judge"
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
        let counts = samples.map { problems($0, pixels)?.count }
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
    ///   card overlaps.
    ///
    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank."
    static func coverProblems(
        _ change: RecordedChange,
        titles: [String: String],
        sizes: Bool
    ) -> [String] {
        // A cover moves up to 10 points between two of `refined`'s steps, so
        // the places a card may stand at come from a finer line of steps.
        let trail = refined(
            change.shownSamples,
            between: 19,
            everywhere: true
        )
        return pictureProblems(change) { sample, pixels in
            coverProblems(
                of: sample,
                in: pixels,
                titles: titles,
                sizes: sizes,
                trail: trail
            )
        }
    }

    /// What the picture `pixels` shows wrong of the covers if it shows
    /// `sample`.
    private static func coverProblems(
        of sample: MotionRecording.Sample,
        in pixels: MotionRecording.Pixels,
        titles: [String: String],
        sizes: Bool,
        trail: [MotionRecording.Sample]
    ) -> [String] {
        var found: [String] = []
        let all = cards(sample)
        for (key, card) in all where sample.visible.contains(card) {
            guard let colour = coverColour(of: key, titles: titles) else {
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
            // The window draws each card as its own layer commits, so one
            // picture shows two cards up to two display frames apart: a
            // card is where the samples near this one put it, and no
            // sample puts it anywhere else.
            let stands = places(of: key, near: sample, in: trail)
            let shown = stands.filter {
                let seen = pixels.colour(x: Int($0.midX), y: Int($0.midY))
                let page = pixels.colour(x: 8, y: Int($0.midY))
                return MotionRecording.Pixels.similar(seen, colour)
                    || fades(seen, from: page, to: colour)
            }
            guard !shown.isEmpty else {
                let seen = pixels.colour(x: Int(place.midX), y: Int(place.midY))
                found.append(
                    "the cover of \(key) shows \(seen), not its colour \(colour), at \(place)"
                )
                continue
            }
            guard sizes,
                !others.contains(where: { $0.intersects(card) })
            else { continue }
            // Every place that shows the cover's colour at its middle lies
            // in the cover the picture draws.
            guard
                let drawn = drawnCover(in: pixels, at: shown[0], colour: colour)
            else { continue }
            guard
                let closest = stands.min(by: {
                    misfit(drawn, $0) < misfit(drawn, $1)
                })
            else { continue }
            let off = misfit(drawn, closest)
            // The drawn cover's top and left edges stand up to a point and
            // a half inside the frame (an edge pixel that blends with the
            // page counts as page), and the frame's fraction and the extent
            // count add up to a point more, so a cover on its frame has
            // measured up to 2.3 points off.
            if off > 2.5 {
                found.append(
                    "the cover of \(key) is drawn at \(drawn), its card's frame gives \(closest), off \(off), at the nearest of the \(stands.count) places within two display frames of this sample"
                )
            }
        }
        return found
    }

    /// The covers' places of the card `key` in the samples within two
    /// display frames of `sample`, `sample`'s own included.
    private static func places(
        of key: String,
        near sample: MotionRecording.Sample,
        in trail: [MotionRecording.Sample]
    ) -> [CGRect] {
        // `trail` stands in time order: find where the window begins.
        var low = 0
        var high = trail.count
        while low < high {
            let middle = (low + high) / 2
            if trail[middle].time < sample.time - 0.035 {
                low = middle + 1
            }
            else {
                high = middle
            }
        }
        var found = [sample.slots[key].map(coverRect(in:))].compactMap { $0 }
        for other in trail[low...] {
            if other.time > sample.time + 0.035 { break }
            if let card = other.slots[key] { found.append(coverRect(in: card)) }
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
    /// by `refined`, whose curves between two samples follow a spring's.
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

    /// Every picture that shows the detail's panel with its bottom edge in
    /// view shows the panel's bottom right corner rounded: the pixel 3 points
    /// in from the slot's right edge, on the last row of the panel's colour
    /// down column `x`, is not the panel's colour. The radius is
    /// `ThemeRadius.panel`, which leaves that pixel outside the corner's
    /// arc. Spec: "On every frame of a detail's opening and closing, the
    /// panel shows as the board draws it, a rounded rectangle with its
    /// border and shadow, at the height the motion gives it".
    static func panelCorners(_ change: RecordedChange, x: Int) -> [String] {
        var judged = 0
        var found: [String] = []
        for frame in change.frames {
            guard let pixels = frame.pixels() else { continue }
            // The newest sample the picture may show: the panel's right
            // edge stands still as it opens and closes.
            guard
                let sample = change.samples(around: frame.time).last,
                let slot = sample.detail, slot.height > 100
            else { continue }
            let row = Int(max(slot.minY, sample.visible.minY)) + 20
            guard Double(row) < sample.visible.maxY else { continue }
            let own = pixels.colour(x: x, y: row)
            let page = pixels.colour(x: 8, y: row)
            if MotionRecording.Pixels.similar(own, page) { continue }
            guard
                let run = pixels.run(x: x, containing: row, colour: own),
                Double(run.upperBound) < sample.visible.maxY - 8
            else { continue }
            judged += 1
            let corner = pixels.colour(
                x: Int(slot.maxX) - 3,
                y: run.upperBound
            )
            if MotionRecording.Pixels.similar(corner, own) {
                frame.attach(named: "square panel corner")
                found.append(
                    "t=\(String(format: "%.3f", frame.time)): the panel's bottom right corner at (\(Int(slot.maxX) - 3), \(run.upperBound)) shows the panel's colour, not a rounded corner"
                )
            }
        }
        if judged == 0 {
            found.append("no picture shows the panel's bottom edge")
        }
        return found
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
                    guard let colour = coverColour(of: key, titles: titles)
                    else { return "the grid drew no known title for \(key)" }
                    let over = overlap(of: card, in: sample)
                    let cover = coverRect(in: card)
                    let part = over ?? cover
                    let at = CGPoint(x: part.midX, y: part.midY)
                    // A cover clear of the panel and its shadow tells which
                    // sample the picture shows.
                    let reach =
                        ThemeShadow.panelBlur + ThemeShadow.panelOffset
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
    /// change's last pass (`AlbumGridMotion.between`), every slot at the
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
            guard let pixels = frame.pixels() else {
                return "\(time): the picture cannot be read"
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

    /// No picture of the detail's panel reaches below its slot or over the
    /// first row of cards below it, in the sample the picture shows
    /// (`pictureProblems`): the panel's colour, found down the column `x`
    /// from 20 points below the slot's visible top, ends at the slot's bottom
    /// or above it, and above the top of the first row below the slot. The
    /// panel's colour is the picture's own at that row, which shows a panel
    /// that is still fading in. A sample whose slot is 100 points tall or
    /// less, whose row is out of view, or whose picture shows nothing but the
    /// page at the row is not judged, and a change whose pictures show no
    /// panel in a sample judged is a problem. Spec: "Every frame draws the
    /// open detail only inside its row."
    static func panelEnds(
        _ change: RecordedChange,
        x: Int
    ) -> [String] {
        pictureProblems(change) { sample, pixels in
            guard let slot = sample.detail, slot.height > 100 else {
                return nil
            }
            let row = Int(max(slot.minY, sample.visible.minY)) + 20
            // Below the grid's visible area the window draws no panel.
            guard Double(row) < sample.visible.maxY else { return nil }
            let own = pixels.colour(x: x, y: row)
            guard
                !MotionRecording.Pixels.similar(
                    own,
                    pixels.colour(x: 8, y: row)
                ),
                let run = pixels.run(x: x, containing: row, colour: own)
            else { return nil }
            let ends = Double(run.upperBound)
            if ends > slot.maxY + 2 {
                return [
                    "the panel is drawn to \(run.upperBound), below its slot's bottom at \(Int(slot.maxY))"
                ]
            }
            // The first row below the slot: the cards that stand at or below
            // the slot's top.
            let below = cards(sample).values.map { Double($0.minY) }
                .filter { $0 >= Double(slot.minY) - 1 }.min()
            if let below, ends > below + 2 {
                return [
                    "the panel is drawn to \(run.upperBound), over the first row of cards below it, which starts at \(Int(below))"
                ]
            }
            return []
        }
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
