import XCTest

/// The rules the grid's passes keep through one change, each returning what
/// breaks it. A pass is one layout pass of the grid: the frames the person
/// sees are drawn from these.
enum GridMotionChecks {
    static func at(_ pass: MotionRecording.Pass) -> String {
        String(format: "%.3f", pass.time)
    }

    /// The album cards of a pass, by slot name.
    static func cards(_ pass: MotionRecording.Pass) -> [String: CGRect] {
        pass.slots.filter { $0.key.hasPrefix("album(") }
    }

    /// The frame of the slot `key` names in `pass`: an album's card is the
    /// same card whichever section it stands in.
    static func slot(_ key: String, in pass: MotionRecording.Pass) -> CGRect? {
        if let exact = pass.slots[key] { return exact }
        let id = key.split(separator: "\"", omittingEmptySubsequences: false)
            .prefix(2).joined(separator: "\"")
        guard key.hasPrefix("album(") else { return nil }
        return pass.slots.first { $0.key.hasPrefix(id + "\"") }?.value
    }

    /// The scroll stays inside the content on every pass.
    static func scroll(_ passes: [MotionRecording.Pass]) -> [String] {
        passes.compactMap { pass in
            let end = max(0, pass.content - pass.visible.height)
            return pass.offset < -0.5 || pass.offset > end + 0.5
                ? "\(at(pass)): offset \(Int(pass.offset)) outside 0...\(Int(end))"
                : nil
        }
    }

    /// No pass draws two cards over each other.
    static func ownRows(_ passes: [MotionRecording.Pass]) -> [String] {
        passes.compactMap { pass in
            let cards = cards(pass).sorted { $0.key < $1.key }
            for (index, card) in cards.enumerated() {
                for other in cards[(index + 1)...]
                where card.value.insetBy(dx: 1, dy: 1)
                    .intersects(other.value.insetBy(dx: 1, dy: 1))
                {
                    return
                        "\(at(pass)): \(other.key) at \(other.value) over \(card.key) at \(card.value), offset \(Int(pass.offset))"
                }
            }
            return nil
        }
    }

    /// The card `key`, in view before and after the change, stands on
    /// every pass between its top before and its top after, and in view.
    static func steady(
        _ key: String,
        _ passes: [MotionRecording.Pass],
        before: MotionRecording.Pass,
        after: MotionRecording.Pass
    ) -> [String] {
        guard let start = slot(key, in: before)?.minY,
            let end = slot(key, in: after)?.minY
        else { return [] }
        let low = min(start, end) - 1
        let high = max(start, end) + 1
        return passes.compactMap { pass in
            guard let card = slot(key, in: pass) else {
                return
                    "\(at(pass)): \(key) out of view, offset \(Int(pass.offset))"
            }
            return card.minY >= low && card.minY <= high
                ? nil
                : "\(at(pass)): \(key) at \(Int(card.minY)), outside \(Int(start))...\(Int(end)), offset \(Int(pass.offset))"
        }
    }

    /// Each card below the opened card that moves more than 20 points and
    /// stays in view shows on more than one pass on its way: a card that
    /// lands in one pass does not move on the detail's spring.
    static func onTheirWay(
        _ passes: [MotionRecording.Pass],
        before: MotionRecording.Pass,
        after: MotionRecording.Pass,
        opened: String
    ) -> [String] {
        guard let card = before.slots[opened] else { return [] }
        return cards(before).filter { $0.value.minY > card.maxY }
            .compactMap { below in
                guard let last = after.slots[below.key]?.minY,
                    abs(last - below.value.minY) > 20
                else { return nil }
                let between = passes.compactMap { $0.slots[below.key]?.minY }
                    .filter {
                        abs($0 - below.value.minY) > 2 && abs($0 - last) > 2
                    }
                return between.count > 1
                    ? nil
                    : "\(below.key) moves from \(Int(below.value.minY)) to \(Int(last)) with \(between.count) passes on its way"
            }
    }

    /// The detail's slot grows to the height it ends at on more than one
    /// pass: its row opens on the spring, not in one pass.
    static func grows(
        _ passes: [MotionRecording.Pass],
        end: MotionRecording.Pass
    ) -> [String] {
        guard let full = end.detail?.height, full > 40 else { return [] }
        let heights = passes.compactMap { $0.detail?.height }
        let between = heights.filter { $0 > 2 && $0 < full - 2 }
        return between.count > 1
            ? []
            : [
                "the detail's slot grows to \(Int(full)) with \(between.count) passes between; heights: \(heights.map { String(Int($0)) }.joined(separator: " "))"
            ]
    }

    /// Every pass shows the detail where `before` shows it.
    static func keepsDetail(
        _ passes: [MotionRecording.Pass],
        before: MotionRecording.Pass
    ) -> [String] {
        guard let start = before.detail else { return [] }
        return passes.compactMap { pass in
            guard let detail = pass.detail else {
                return "\(at(pass)): no detail"
            }
            return abs(detail.minY - start.minY) > 1
                ? "\(at(pass)): the detail at \(Int(detail.minY)), not at \(Int(start.minY))"
                : nil
        }
    }

    /// Every card in view before and after the side pane's toggle stands,
    /// on every pass, on the straight path from its place before to its
    /// place after, as far along it as the pane has come: as far as the
    /// grid's visible width has come from its width before to its width
    /// after.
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
        if judged < 3 {
            found.append(
                "only \(judged) passes of a moving card fell while the pane moved"
            )
        }
        return found
    }

    /// The heading's left edge stands where the cards' do on every pass,
    /// and the heading's last place is its place at rest.
    static func headingFollowsCards(
        _ passes: [MotionRecording.Pass]
    ) -> [String] {
        passes.compactMap { pass in
            guard let heading = pass.heading,
                let left = cards(pass).values.map(\.minX).min(),
                // A card's own padding stands between its frame and its art.
                left <= pass.visible.maxX
            else { return nil }
            let inset = heading.minX - left
            return abs(inset - restInset(passes)) > 2
                ? "\(at(pass)): the heading is \(Int(inset)) right of the cards' left edge, not \(Int(restInset(passes)))"
                : nil
        }
    }

    /// How far right of the cards' left edge the heading stands on the
    /// last pass.
    private static func restInset(_ passes: [MotionRecording.Pass]) -> Double {
        guard let last = passes.last, let heading = last.heading,
            let left = cards(last).values.map(\.minX).min()
        else { return 0 }
        return heading.minX - left
    }

    /// Every card in view in `before` stands where it stood.
    static func cardsBack(
        _ rest: MotionRecording.Pass,
        to before: MotionRecording.Pass
    ) -> [String] {
        cards(before)
            .compactMap { key, frame in
                guard let back = rest.slots[key] else {
                    return "\(key) out of view after the close"
                }
                return distance(back, frame) > 1
                    ? "\(key) at \(back) after the close, not \(frame)"
                    : nil
            }
    }

    static func distance(_ a: CGRect, _ b: CGRect) -> Double {
        max(
            abs(a.minX - b.minX),
            abs(a.minY - b.minY),
            abs(a.maxX - b.maxX),
            abs(a.maxY - b.maxY)
        )
    }
}
