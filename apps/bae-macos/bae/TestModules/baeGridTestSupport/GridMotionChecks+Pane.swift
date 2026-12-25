import BaeKit
import BaeKitViews
import Foundation
import OSLog
import SwiftUI

private let paneCheckLogger = Logger.bae("SidePaneCheck")

/// The rules the grid's samples and the window's pictures keep while the
/// side pane opens or closes (`GridMotionChecks`).
extension GridMotionChecks {
    /// One slide of the side pane: the grid at rest before and after it, and
    /// the pane's spring.
    struct PaneSlide {
        let before: MotionRecording.Pass
        let after: MotionRecording.Pass
        let spring: ChangeSpring

        /// How much wider the slide leaves the grid's visible area.
        var widthChange: Double {
            after.visible.width - before.visible.width
        }

        /// How many cards have a slot before and after the slide and the
        /// slide moves more than 2 points.
        var movingCardCount: Int {
            cards(before)
                .filter { key, start in
                    after.slots[key].map { distance(start, $0) > 2 } == true
                }
                .count
        }

        /// How far along its way `sample` shows the pane: as far as the
        /// grid's visible width has come.
        func share(in sample: MotionRecording.Sample) -> Double {
            (sample.visible.width - before.visible.width) / widthChange
        }

        /// Each sample of the motion: its time after the spring began, how
        /// far along it shows the pane, and how far the spring has come.
        func timeline(_ samples: [MotionRecording.Sample]) -> String {
            samples.filter(\.motion)
                .map { sample in
                    String(
                        format: "%+.0f ms %.0f%% (spring %.0f%%)",
                        (sample.time - spring.begin) * 1000,
                        share(in: sample) * 100,
                        spring.share(at: sample.time) * 100
                    )
                }
                .joined(separator: ", ")
        }
    }

    /// The samples show the pane on its way, not only at its ends, which
    /// the path check needs: it judges each card against how far the pane
    /// shows it has come, so cards and a pane that jump together pass it.
    /// The compositor plays the slide whether or not the main thread takes
    /// samples, so a main thread that stalls through the slide leaves no
    /// sample that tells a card that moves with the pane from one that jumps
    /// to its end. The pane's spring says which samples were taken while the
    /// pane slid. The check judges the slide with at least `readingsNeeded`
    /// readings of the moving cards at those times, and fails when fewer
    /// than that show the pane on its way. Without them, it logs that it did
    /// not judge the slide. Spec: "Every card moves and resizes to its final
    /// place on the pane's own animation".
    static func showsSlide(
        _ step: String,
        _ samples: [MotionRecording.Sample],
        slide: PaneSlide
    ) -> [String] {
        guard abs(slide.widthChange) > 1 else {
            return ["the grid's width did not change with the side pane"]
        }
        let moving = slide.movingCardCount
        guard moving > 0 else {
            return [
                "the side pane moved no card that has a slot before and after"
            ]
        }
        func readings(
            where holds: (MotionRecording.Sample) -> Bool
        ) -> Int {
            samples.filter(holds).count * moving
        }
        // The spring's range is the narrower, so that a pane on its spring
        // shows on its way in each reading that the spring's range counts.
        let due = readings {
            (0.1...0.9).contains(slide.spring.share(at: $0.time))
        }
        guard due >= readingsNeeded else {
            paneCheckLogger.warning(
                "\(step): not judged, \(due) readings of a moving card while the pane's spring moved; samples of the motion: \(slide.timeline(samples))"
            )
            return []
        }
        let onWay = readings { (0.05...0.95).contains(slide.share(in: $0)) }
        return onWay >= readingsNeeded
            ? []
            : [
                "\(onWay) readings of a moving card show the pane on its way, of \(due) taken while its spring moved; samples of the motion: \(slide.timeline(samples))"
            ]
    }

    /// The fewest readings of a moving card, one card in one sample each,
    /// that tell a card that moves with the pane from one that jumps.
    private static let readingsNeeded = 3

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

    /// The heading's leading edge stands where the cards' of the first
    /// column do on every frame (`bridgeAlbumGridHeadingFollowsCard`), judged
    /// by a card that stands in the first column before and after the toggle,
    /// in a window that reads in `direction`.
    /// Spec: "While the pane moves, the library's heading above the grid
    /// keeps its left edge in line with the cards of the first column on
    /// every frame."
    static func headingFollowsCards(
        _ samples: [MotionRecording.Sample],
        before: MotionRecording.Pass,
        after: MotionRecording.Pass,
        direction: LayoutDirection
    ) -> [String] {
        func firstColumn(_ pass: MotionRecording.Pass) -> Set<String> {
            let cards = cards(pass).filter { pass.visible.contains($0.value) }
                .mapValues { direction.placed($0, inWidth: 0) }
            guard let leading = cards.values.map(\.minX).min() else {
                return []
            }
            return Set(cards.filter { $0.value.minX < leading + 1 }.keys)
        }
        guard
            let key = firstColumn(before).intersection(firstColumn(after))
                .sorted().first
        else { return [] }
        // The check compares left edges, so from right to left it reads each
        // frame mirrored.
        func mirrored(_ rect: BridgeAlbumGridRect) -> BridgeAlbumGridRect {
            var rect = rect
            if direction == .rightToLeft {
                rect.left = -(rect.left + rect.width)
            }
            return rect
        }
        func mirrored(_ frame: BridgeAlbumGridFrame) -> BridgeAlbumGridFrame {
            var frame = frame
            frame.heading = frame.heading.map(mirrored)
            frame.cards = frame.cards.mapValues { card in
                var card = card
                card.rect = mirrored(card.rect)
                return card
            }
            return frame
        }
        return bridgeAlbumGridHeadingFollowsCard(
            frames: samples.frames.map(mirrored),
            card: after.cardName(ofSlot: key),
            after: mirrored(after.frame)
        )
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
