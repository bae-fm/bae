import Foundation

@testable import bae

/// The rules the window's pictures keep through one change, read from the
/// colours of the fixture's covers: each cover is one flat colour, so a
/// picture shows where each cover is drawn, and the rules compare that with
/// the frames the grid's passes gave the cards and the detail
/// (`GridMotionChecks`).
extension GridMotionChecks {
    /// How far a cover stands inside its card's frame.
    struct Covers {
        let insetX: Double
        let insetTop: Double

        /// Where a card of frame `card` has its cover.
        func rect(in card: CGRect) -> CGRect {
            let side = card.width - 2 * insetX
            return CGRect(
                x: card.minX + insetX,
                y: card.minY + insetTop,
                width: side,
                height: side
            )
        }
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

    /// The covers of the cards `pass` places wholly in view, with the colour
    /// each fixture album gives its cover (`titles` gives each album's title
    /// by its id), measured in the picture `pixels`; nil until the picture
    /// shows each card's cover in its colour, that is, until it shows `pass`.
    static func covers(
        of pass: MotionRecording.Pass,
        titles: [String: String],
        in pixels: MotionRecording.Pixels
    ) -> Covers? {
        let cards = cards(pass).filter { pass.visible.contains($0.value) }
        guard let first = cards.first, cards.count >= 2 else { return nil }
        // A point well inside a cover, whatever the card's size.
        func probe(_ card: CGRect) -> (x: Int, y: Int) {
            (Int(card.midX), Int(card.minY) + 40)
        }
        for (key, card) in cards {
            let at = probe(card)
            guard let colour = coverColour(of: key, titles: titles),
                MotionRecording.Pixels.similar(
                    pixels.colour(x: at.x, y: at.y),
                    colour
                )
            else { return nil }
        }
        let at = probe(first.value)
        guard let own = coverColour(of: first.key, titles: titles),
            let across = pixels.run(y: at.y, containing: at.x, colour: own),
            let down = pixels.run(x: at.x, containing: at.y, colour: own)
        else { return nil }
        return Covers(
            insetX: Double(across.lowerBound) - first.value.minX,
            insetTop: Double(down.lowerBound) - first.value.minY
        )
    }

    /// What the pictures of a change show of the covers, by the passes of
    /// the grid's layout. A picture shows the grid as one pass left it, and
    /// which pass that is the picture's time bounds from above: the last pass
    /// before the picture's time (the last before the change, for a picture
    /// the change has not yet moved), and no pass before the one the previous
    /// picture showed. Of those passes the picture must show one in whole
    /// (the earliest it shows),
    /// and a picture that shows none, such as a cover drawn at a size or a
    /// place that no pass gave it, is a problem. In the pass it shows:
    /// - no card in view is blank: the middle of each card's cover that the
    ///   pass places wholly in view shows the cover's colour, or the colour
    ///   fading over the page, unless another card is drawn over that place;
    /// - with `sizes`, each cover is as large as its card's frame gives it:
    ///   its left, top, right and bottom edges stand within 4 points of the
    ///   cover's place in the card's frame, for each card that no other
    ///   card overlaps.
    ///
    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank."
    static func coverProblems(
        _ change: RecordedChange,
        covers: Covers,
        titles: [String: String],
        sizes: Bool
    ) -> [String] {
        if change.frames.isEmpty { return ["the change has no picture"] }
        var found: [String] = []
        var shown = 0
        let passes = (change.before.map { [$0] } ?? []) + change.passes
        for frame in change.frames {
            let time = String(format: "%.3f", frame.time)
            guard let pixels = frame.pixels() else {
                found.append("\(time): the picture cannot be read")
                continue
            }
            guard let last = passes.lastIndex(where: { $0.time <= frame.time })
            else {
                found.append("\(time): no pass of the grid came before it")
                continue
            }
            shown = min(shown, last)
            var best: (index: Int, problems: [String])?
            // The earliest pass the picture can show leaves the later
            // pictures the most passes to show.
            for index in shown...last {
                let problems = coverProblems(
                    of: passes[index],
                    in: pixels,
                    covers: covers,
                    titles: titles,
                    sizes: sizes
                )
                if problems.count < (best?.problems.count ?? .max) {
                    best = (index, problems)
                }
                if problems.isEmpty { break }
            }
            guard let best else { continue }
            shown = best.index
            found += best.problems.map { "\(time): \($0)" }
        }
        return found
    }

    /// What the picture `pixels` shows wrong of the covers if it shows
    /// `pass`.
    private static func coverProblems(
        of pass: MotionRecording.Pass,
        in pixels: MotionRecording.Pixels,
        covers: Covers,
        titles: [String: String],
        sizes: Bool
    ) -> [String] {
        var found: [String] = []
        let all = cards(pass)
        for (key, card) in all where pass.visible.contains(card) {
            guard let colour = coverColour(of: key, titles: titles) else {
                found.append("the grid drew no known title for \(key)")
                continue
            }
            let place = covers.rect(in: card)
            // A card that moves over its neighbours covers part of them, as
            // a card does that is drawn over another: the middle of a cover
            // under another card, and the size of a cover that another card
            // overlaps, show that card.
            let others = all.filter { $0.key != key }.map(\.value)
            let middle = CGPoint(x: place.midX, y: place.midY)
            if others.contains(where: { $0.contains(middle) }) { continue }
            let seen = pixels.colour(x: Int(middle.x), y: Int(middle.y))
            let page = pixels.colour(x: 8, y: Int(middle.y))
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
            guard
                let across = pixels.run(
                    y: Int(place.midY),
                    containing: Int(place.midX),
                    colour: colour
                ),
                let down = pixels.run(
                    x: Int(place.midX),
                    containing: Int(place.midY),
                    colour: colour
                )
            else { continue }
            let drawn = CGRect(
                x: across.lowerBound,
                y: down.lowerBound,
                width: across.count,
                height: down.count
            )
            if distance(drawn, place) > 4 {
                found.append(
                    "the cover of \(key) is drawn at \(drawn), its card's frame gives \(place)"
                )
            }
        }
        return found
    }

    /// No picture of the detail's panel reaches below its slot or over the
    /// first row of cards below it: the panel's colour, found down the column
    /// `x` from inside the panel, ends at the slot's bottom or above it, and
    /// above the top of the first row below the slot. A change whose pictures
    /// show no panel at all is a problem. Spec: "Every frame draws the open
    /// detail only inside its row."
    static func panelEnds(
        _ change: RecordedChange,
        x: Int
    ) -> [String] {
        let sights = change.panelSights(x: x, below: 20)
        // A picture that shows nothing drawn at the row is not judged; but a
        // change whose pictures show no panel at all is a problem.
        if !sights.contains(where: { $0.run != nil }) {
            return ["no picture shows the detail's panel at column \(x)"]
        }
        return sights.compactMap { sight in
            guard let run = sight.run else { return nil }
            // The pass before the picture's may be the one the picture shows.
            let before = change.passes.last { $0.time < sight.pass.time }
            let bottom = max(
                sight.slot.maxY,
                before?.detail?.maxY ?? sight.slot.maxY
            )
            let ends = Double(run.upperBound)
            if ends > bottom + 2 {
                return
                    "\(sight.at): the panel is drawn to \(run.upperBound), below its slot's bottom at \(Int(bottom))"
            }
            // The first row below the slot: the cards that stand at or below
            // the slot's top, in the picture's pass or the one before.
            func rowBelow(_ pass: MotionRecording.Pass?) -> Double? {
                guard let pass, let slot = pass.detail else { return nil }
                let tops: [Double] = cards(pass).values.map { Double($0.minY) }
                return tops.filter { $0 >= Double(slot.minY) - 1 }.min()
            }
            if let row = [rowBelow(sight.pass), rowBelow(before)]
                .compactMap({
                    $0
                })
                .max(), ends > row + 2
            {
                return
                    "\(sight.at): the panel is drawn to \(run.upperBound), over the first row of cards below it, which starts at \(Int(row))"
            }
            return nil
        }
    }

    /// Whether `seen` is `colour` drawn over `page` at some opacity above a
    /// tenth: a card fades in and out as it enters or leaves the view, and
    /// one that shows nothing of its cover shows the page.
    private static func fades(
        _ seen: [UInt8],
        from page: [UInt8],
        to colour: [UInt8]
    ) -> Bool {
        var opacities: [Double] = []
        for channel in 0..<3 {
            let span = Double(colour[channel]) - Double(page[channel])
            guard abs(span) > 20 else { continue }
            opacities.append(
                (Double(seen[channel]) - Double(page[channel])) / span
            )
        }
        guard let low = opacities.min(), let high = opacities.max() else {
            return false
        }
        return low >= 0.1 && high <= 1.05 && high - low <= 0.08
    }

}

extension MotionRecording.Pixels {
    /// The columns of the run along row `y` that holds `column`, whose
    /// colour is within 6 of `colour` in each channel; nil when `column` has
    /// another colour.
    func run(
        y: Int,
        containing column: Int,
        colour: [UInt8]
    ) -> ClosedRange<Int>? {
        func matches(_ x: Int) -> Bool {
            x >= 0 && x < width
                && Self.similar(self.colour(x: x, y: y), colour)
        }
        guard matches(column) else { return nil }
        var left = column
        while matches(left - 1) { left -= 1 }
        var right = column
        while matches(right + 1) { right += 1 }
        return left...right
    }
}
