import Foundation

@testable import bae

/// The rules the grid's passes and the window's pictures keep while the side
/// pane opens or closes (`GridMotionChecks`).
extension GridMotionChecks {
    /// Every card in view before and after the side pane's toggle stands,
    /// on every pass, on the straight path from its place before to its
    /// place after, as far along it as the pane has come: as far as the
    /// grid's visible width has come from its width before to its width
    /// after. Spec: "Every card moves and resizes to its final place on the
    /// pane's own animation".
    static func followsPane(
        _ passes: [MotionRecording.Pass],
        before: MotionRecording.Pass,
        after: MotionRecording.Pass
    ) -> [String] {
        let widthChange = after.visible.width - before.visible.width
        guard abs(widthChange) > 1 else {
            return ["the grid's width did not change with the side pane"]
        }
        var found: [String] = []
        var judged = 0
        for (key, start) in cards(before) {
            guard let end = after.slots[key],
                distance(start, end) > 2
            else { continue }
            for pass in passes {
                guard let seen = pass.slots[key] else { continue }
                let share =
                    (pass.visible.width - before.visible.width) / widthChange
                if share > 0.05, share < 0.95 { judged += 1 }
                let expected = CGRect(
                    x: start.minX + (end.minX - start.minX) * share,
                    y: start.minY + (end.minY - start.minY) * share,
                    width: start.width + (end.width - start.width) * share,
                    height: start.height + (end.height - start.height) * share
                )
                let missed = distance(seen, expected)
                if missed > 3 {
                    found.append(
                        "\(at(pass)): \(key) stands \(Int(missed)) off its place with the pane at \(Int(share * 100))%"
                    )
                }
            }
        }
        // A motion drawn on few frames, which a loaded machine makes, has too
        // few readings to tell a card that moves with the pane from one that
        // jumps.
        let drawn = passes.filter(\.motion).count
        if judged < 3, drawn >= 8 {
            found.append(
                "only \(judged) passes of a moving card fell while the pane moved, of \(drawn) passes of the motion"
            )
        }
        return found
    }

    /// The heading's left edge stands where the cards' of the first column
    /// do on every pass: the cards that stand in the first column before
    /// and after the toggle show how far the heading stands from them.
    /// Spec: "While the pane moves, the library's heading above the grid
    /// keeps its left edge in line with the cards of the first column on
    /// every frame."
    static func headingFollowsCards(
        _ passes: [MotionRecording.Pass],
        before: MotionRecording.Pass,
        after: MotionRecording.Pass
    ) -> [String] {
        func firstColumn(_ pass: MotionRecording.Pass) -> Set<String> {
            let cards = cards(pass).filter { pass.visible.contains($0.value) }
            guard let left = cards.values.map(\.minX).min() else { return [] }
            return Set(cards.filter { $0.value.minX < left + 1 }.keys)
        }
        guard
            let key = firstColumn(before).intersection(firstColumn(after))
                .sorted().first,
            let rest = after.heading.flatMap({ heading in
                after.slots[key].map { heading.minX - $0.minX }
            })
        else { return [] }
        return passes.compactMap { pass in
            guard let heading = pass.heading, let card = pass.slots[key]
            else { return nil }
            let inset = heading.minX - card.minX
            return abs(inset - rest) > 1
                ? "\(at(pass)): the heading is \(Int(inset)) right of its card's left edge, not \(Int(rest))"
                : nil
        }
    }

    /// No picture of the window shows a card as blank: each card that the
    /// pass the picture shows places in view has something drawn in its
    /// frame besides the page's background, which the picture shows in the
    /// gap between the first two cards of the pass's top row. Which pass a
    /// picture shows its time bounds from above, as for the covers
    /// (`coverProblems`): the last pass before the picture's time (the last
    /// before the change, for a picture the change has not yet moved), and
    /// no pass before the one the previous picture showed. The picture shows
    /// the earliest of those with no card blank, and a picture that shows
    /// none is a problem.
    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank."
    static func blankCards(_ change: RecordedChange) -> [String] {
        var found: [String] = []
        var shown = 0
        let passes = (change.before.map { [$0] } ?? []) + change.passes
        for frame in change.frames {
            guard let last = passes.lastIndex(where: { $0.time <= frame.time }),
                let pixels = frame.pixels()
            else { continue }
            shown = min(shown, last)
            var best: (index: Int, blank: [String])?
            for index in shown...last {
                let blank = blankCards(of: passes[index], in: pixels)
                if blank.count < (best?.blank.count ?? .max) {
                    best = (index, blank)
                }
                if blank.isEmpty { break }
            }
            guard let best else { continue }
            shown = best.index
            found += best.blank.map {
                "\(String(format: "%.3f", frame.time)): \($0)"
            }
        }
        return found
    }

    /// The cards that `pass` places in view and that the picture `pixels`
    /// shows blank, if it shows `pass`.
    private static func blankCards(
        of pass: MotionRecording.Pass,
        in pixels: MotionRecording.Pixels
    ) -> [String] {
        let cards = cards(pass).filter { pass.visible.contains($0.value) }
            .sorted {
                ($0.value.minY, $0.value.minX)
                    < ($1.value.minY, $1.value.minX)
            }
        guard cards.count >= 2, cards[0].value.minY == cards[1].value.minY
        else { return [] }
        let gap = Int((cards[0].value.maxX + cards[1].value.minX) / 2)
        let background = pixels.colour(
            x: gap,
            y: Int(cards[0].value.midY)
        )
        return cards.compactMap { key, card in
            drawnShare(of: card, in: pixels, over: background) < 0.02
                ? "\(key) is blank in the picture; its frame is \(card)" : nil
        }
    }

    /// The share of the pixels inside `rect` that differ from `background`.
    fileprivate static func drawnShare(
        of rect: CGRect,
        in pixels: MotionRecording.Pixels,
        over background: [UInt8]
    ) -> Double {
        var total = 0
        var drawn = 0
        for y in stride(from: Int(rect.minY) + 2, to: Int(rect.maxY) - 2, by: 3)
        {
            for x in stride(
                from: Int(rect.minX) + 2,
                to: Int(rect.maxX) - 2,
                by: 3
            ) {
                guard x >= 0, y >= 0, x < pixels.width, y < pixels.height
                else { continue }
                total += 1
                let colour = pixels.colour(x: x, y: y)
                if zip(colour, background)
                    .contains(where: { abs(Int($0) - Int($1)) > 3 })
                {
                    drawn += 1
                }
            }
        }
        return total == 0 ? 1 : Double(drawn) / Double(total)
    }

    /// Every card in view in `before` stands where it stood. Spec: "so that
    /// after the pane opens and closes, the grid shows the same albums in
    /// the same places as before."
    static func cardsBack(
        _ rest: MotionRecording.Pass,
        to before: MotionRecording.Pass
    ) -> [String] {
        cards(before).filter { before.visible.contains($0.value) }
            .compactMap { key, frame in
                guard let back = rest.slots[key] else {
                    return "\(key) out of view after the close"
                }
                return distance(back, frame) > 1
                    ? "\(key) at \(back) after the close, not \(frame); offset \(Int(rest.offset)) of \(Int(rest.content - rest.visible.height)), not \(Int(before.offset)) of \(Int(before.content - before.visible.height))"
                    : nil
            }
    }
}
