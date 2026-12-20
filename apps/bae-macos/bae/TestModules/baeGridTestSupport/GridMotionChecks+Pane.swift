import Foundation

/// The rules the grid's samples and the window's pictures keep while the
/// side pane opens or closes (`GridMotionChecks`).
extension GridMotionChecks {
    /// Every card in view before and after the side pane's toggle stands,
    /// on every frame, on the straight path from its place before to its
    /// place after, as far along it as the pane has come: as far as the
    /// grid's visible width has come from its width before to its width
    /// after. Spec: "Every card moves and resizes to its final place on the
    /// pane's own animation".
    static func followsPane(
        _ samples: [MotionRecording.Sample],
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
            for sample in samples {
                guard let seen = sample.slots[key] else { continue }
                let share =
                    (sample.visible.width - before.visible.width) / widthChange
                if share > 0.05, share < 0.95 { judged += 1 }
                let expected = Self.between(start, end, share)
                let missed = distance(seen, expected)
                if missed > 3 {
                    found.append(
                        "\(at(sample)): \(key) stands \(Int(missed)) off its place with the pane at \(Int(share * 100))%"
                    )
                }
            }
        }
        // A motion drawn on few frames, which a loaded machine makes, has too
        // few readings to tell a card that moves with the pane from one that
        // jumps. The window's compositor plays the slide whether or not the
        // main thread draws frames, so a stretch of the main thread with no
        // sample, from a sample before the slide to one after it, shows
        // nothing of the slide.
        let drawn = samples.filter(\.motion).count
        let stalled = zip(samples, samples.dropFirst())
            .contains { a, b in
                let from =
                    (a.visible.width - before.visible.width) / widthChange
                let to = (b.visible.width - before.visible.width) / widthChange
                return from <= 0.05 && to >= 0.95
                    && b.time - a.time > Self.stalledSampling
            }
        if judged < 3, drawn >= 8, !stalled {
            found.append(
                "only \(judged) samples of a moving card fell while the pane moved, of \(drawn) samples of the motion"
            )
        }
        return found
    }

    /// The time between two samples that no frame of a moving pane could
    /// fall in without the main thread having stalled: six frames at 60 Hz.
    static let stalledSampling: TimeInterval = 0.1

    /// The frame `share` of the way from `from` to `to`.
    static func between(_ from: CGRect, _ to: CGRect, _ share: CGFloat)
        -> CGRect
    {
        CGRect(
            x: from.minX + (to.minX - from.minX) * share,
            y: from.minY + (to.minY - from.minY) * share,
            width: from.width + (to.width - from.width) * share,
            height: max(0, from.height + (to.height - from.height) * share)
        )
    }

    /// The heading's left edge stands where the cards' of the first column
    /// do on every frame: the cards that stand in the first column before
    /// and after the toggle show how far the heading stands from them.
    /// Spec: "While the pane moves, the library's heading above the grid
    /// keeps its left edge in line with the cards of the first column on
    /// every frame."
    static func headingFollowsCards(
        _ samples: [MotionRecording.Sample],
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
        return samples.compactMap { sample in
            guard let heading = sample.heading, let card = sample.slots[key]
            else { return nil }
            let inset = heading.minX - card.minX
            return abs(inset - rest) > 1
                ? "\(at(sample)): the heading is \(Int(inset)) right of its card's left edge, not \(Int(rest))"
                : nil
        }
    }

    /// No picture of the window shows a card as blank: each card that the
    /// sample the picture shows places in view has something drawn in its
    /// frame besides the page's background, which the picture shows in the
    /// gap between the first two cards of the sample's top row, else beside
    /// or below its first card where no slot and no heading stands. The
    /// pictures are read against the samples as `pictureProblems` reads
    /// them; a sample that leaves no such place in view is not judged.
    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank."
    static func blankCards(_ change: RecordedChange) -> [String] {
        pictureProblems(change, blankCards(of:in:))
    }

    /// The cards that `sample` places in view and that the picture `pixels`
    /// shows blank, if it shows `sample`; nil when the sample leaves no
    /// place in view where the picture shows the page.
    private static func blankCards(
        of sample: MotionRecording.Sample,
        in pixels: MotionRecording.Pixels
    ) -> [String]? {
        let cards = cards(sample).filter { sample.visible.contains($0.value) }
            .sorted {
                ($0.value.minY, $0.value.minX)
                    < ($1.value.minY, $1.value.minX)
            }
        guard let page = pagePoint(of: sample, cards: cards) else {
            return nil
        }
        let background = pixels.colour(x: Int(page.x), y: Int(page.y))
        return cards.compactMap { key, card in
            drawnShare(of: card, in: pixels, over: background) < 0.02
                ? "\(key) is blank in the picture; its frame is \(card)" : nil
        }
    }

    /// A point where `sample` draws only the page, outside every detail's
    /// shadow: the middle of the gap between the first two of `cards`, the
    /// cards in view from the top row on, when they stand side by side; else
    /// the first point in view right of, then below, the first card that no
    /// slot or heading of the sample covers. Cards move across rows while the
    /// side pane opens or closes, and a narrow grid shows one card a row.
    private static func pagePoint(
        of sample: MotionRecording.Sample,
        cards: [(key: String, value: CGRect)]
    ) -> CGPoint? {
        guard let first = cards.first?.value else { return nil }
        let shadows = sample.slots.filter { $0.key.hasPrefix("detail") }.values
            .map { $0.insetBy(dx: -panelShadowReach, dy: -panelShadowReach) }
        func unshadowed(_ point: CGPoint) -> Bool {
            !shadows.contains { $0.contains(point) }
        }
        if cards.count >= 2, cards[1].value.minY == first.minY {
            let gap = CGPoint(
                x: (first.maxX + cards[1].value.minX) / 2,
                y: first.midY
            )
            if unshadowed(gap) { return gap }
        }
        let covers =
            Array(sample.slots.values) + [sample.heading].compactMap { $0 }
        let beside = stride(from: 4.0, through: 40, by: 2)
            .map {
                CGPoint(x: first.maxX + $0, y: first.midY)
            }
        let below = stride(from: 4.0, through: 40, by: 2)
            .map {
                CGPoint(x: first.midX, y: first.maxY + $0)
            }
        return (beside + below)
            .first { point in
                sample.visible.contains(point) && unshadowed(point)
                    && !covers.contains {
                        $0.insetBy(dx: -2, dy: -2).contains(point)
                    }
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
                if !MotionRecording.Pixels.similar(
                    pixels.colour(x: x, y: y),
                    background,
                    tolerance: 3
                ) {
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
