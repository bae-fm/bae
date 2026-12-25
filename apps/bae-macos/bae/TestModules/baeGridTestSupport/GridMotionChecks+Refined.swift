import Foundation
import SwiftUI

@testable import AlbumGrid

/// What a picture of the grid may show between the grid's samples
/// (`GridMotionChecks`).
extension GridMotionChecks {
    /// The recorded samples of a change, with samples between each two that
    /// stand at most `refinedStep` points apart (`refined`).
    struct RefinedSamples {
        let samples: [MotionRecording.Sample]
        /// Where each recorded sample stands in `samples`.
        let recorded: [Int]

        /// The samples a picture taken at `time` may show, as indices of
        /// `samples`: from the last at or before `time` to as far along the
        /// recorded sample two after its own: a sample reads what the window
        /// has committed at the display link's frame, and the compositor
        /// draws a picture on its own clock, up to two display frames after
        /// that. Nil when no sample came before `time`.
        func indices(around time: Double) -> ClosedRange<Int>? {
            guard let first = samples.lastIndex(where: { $0.time <= time }),
                let own = recorded.lastIndex(where: { $0 <= first })
            else { return nil }
            let shown = recorded.count - 1
            guard own + 3 <= shown else { return first...(samples.count - 1) }
            let share =
                Double(first - recorded[own])
                / Double(recorded[own + 1] - recorded[own])
            let later = recorded[own + 2]
            let span = Double(recorded[own + 3] - later)
            return first...(later + Int((share * span).rounded(.up)))
        }
    }

    /// How far apart, in points, `refined` puts two samples at most: a
    /// frame the compositor draws between two of them stands within half
    /// of this from one, and a picture's edge lands on a whole pixel, up to
    /// half a point further, so a picture stands within a point of the
    /// nearest sample.
    static let refinedStep = 1.0

    /// The most samples `refined` puts between two for what moves off the
    /// change's spring: two samples further apart than this many points show
    /// the rows of a change that the grid draws in one frame, not a motion.
    static let refinedStepsMost = 400

    /// How many times `refined` halves a sixty-fourth of the time between
    /// two samples at most: down to about ten microseconds of ten seconds,
    /// in which a card that crosses the window moves a tenth of a point.
    static let refinedHalvingsMost = 14

    /// The one spring a change's motion runs on, and when it began, on
    /// `CACurrentMediaTime`'s clock.
    struct ChangeSpring {
        let spring: Spring
        let begin: Double

        /// How far the spring has come at `time`: 0 until it begins, 1 at
        /// rest, past 1 where it overshoots.
        func share(at time: Double) -> Double {
            spring.value(target: 1.0, time: max(0, time - begin))
        }
    }

    /// How far each edge of a slot's frame moves, in points, over the
    /// spring's whole travel, from share 0 to share 1.
    private struct Travel {
        let minX: Double
        let minY: Double
        let maxX: Double
        let maxY: Double

        /// `rect` moved by `share` of the travel.
        func moving(_ rect: CGRect, by share: Double) -> CGRect {
            let x = rect.minX + minX * share
            let y = rect.minY + minY * share
            return CGRect(
                x: x,
                y: y,
                width: rect.maxX + maxX * share - x,
                height: max(0, rect.maxY + maxY * share - y)
            )
        }

        var longest: Double {
            max(abs(minX), abs(minY), abs(maxX), abs(maxY))
        }
    }

    /// How the slots of a change move on its spring: every slot stands at
    /// its place plus its travel times the spring's share, so each slot's
    /// travel follows from two samples at different shares.
    private struct SpringPath {
        let spring: ChangeSpring
        /// Each slot's travel, from the two samples after the spring's
        /// begin that hold the slot at the lowest and the highest share,
        /// when those differ by more than a twentieth.
        let travels: [String: Travel]
        /// The longest travel of an edge of any slot.
        let longest: Double

        init(_ samples: [MotionRecording.Sample], spring: ChangeSpring) {
            self.spring = spring
            var ends:
                [String: (low: (Double, CGRect), high: (Double, CGRect))] =
                    [:]
            for sample in samples where sample.time > spring.begin {
                let share = spring.share(at: sample.time)
                for (key, rect) in sample.slots {
                    guard let was = ends[key] else {
                        ends[key] = ((share, rect), (share, rect))
                        continue
                    }
                    ends[key] = (
                        share < was.low.0 ? (share, rect) : was.low,
                        share > was.high.0 ? (share, rect) : was.high
                    )
                }
            }
            travels = ends.compactMapValues { low, high in
                let span = high.0 - low.0
                guard span > 0.05 else { return nil }
                return Travel(
                    minX: (high.1.minX - low.1.minX) / span,
                    minY: (high.1.minY - low.1.minY) / span,
                    maxX: (high.1.maxX - low.1.maxX) / span,
                    maxY: (high.1.maxY - low.1.maxY) / span
                )
            }
            longest = travels.values.map(\.longest).max() ?? 0
        }

        /// How far the spring's share at `time` stands from the straight
        /// line between its shares at `from` and `to`: what the spring adds
        /// to the line between two samples, as where it overshoots its end
        /// between them.
        func bend(at time: Double, from: Double, to: Double) -> Double {
            let line = (time - from) / (to - from)
            let start = spring.share(at: from)
            return spring.share(at: time)
                - (start + (spring.share(at: to) - start) * line)
        }
    }

    /// A moment between two samples at which `refined` adds one: the share
    /// of the time from the one to the other, and the spring's bend there.
    private struct Step {
        let line: Double
        let bend: Double
    }

    /// The moments at which `refined` adds samples between the samples `a`
    /// and `b`, so that no slot moves more than `refinedStep` from one to the
    /// next: evenly in time on a straight line, and on the change's spring,
    /// `path`, where the spring moves the slots, and none while it stands
    /// still. Two samples of one moment, which two reads of one evaluation of
    /// the presentations give, have no time between them for the spring to
    /// bend, and their steps follow the straight line.
    private static func steps(
        from a: MotionRecording.Sample,
        to b: MotionRecording.Sample,
        path: SpringPath?
    ) -> [Step] {
        let (from, to) = (a.time, b.time)
        precondition(
            to >= from,
            "a sample at \(to) follows a sample at \(from)"
        )
        guard let path, path.longest > 0, to > from else {
            let count = Int(
                (distance(a, b, along: nil) / refinedStep).rounded(.up)
            )
            guard count > 1 else { return [] }
            return (1..<count)
                .map { Step(line: Double($0) / Double(count), bend: 0) }
        }
        func step(at line: Double) -> Step {
            Step(
                line: line,
                bend: path.bend(
                    at: from + (to - from) * line,
                    from: from,
                    to: to
                )
            )
        }
        let whole = path.spring.share(at: to) - path.spring.share(at: from)
        let offSpring = distance(a, b, along: (path, whole))
        /// How far the slots move from moment `a` to moment `b` at most: the
        /// longest travel by what the spring comes on between them, which is
        /// the line's part of `whole` and the bend, and what moves off the
        /// spring on the line.
        func distanceMoved(_ a: Step, _ b: Step) -> Double {
            let line = b.line - a.line
            return offSpring * line
                + path.longest * abs(whole * line + b.bend - a.bend)
        }
        /// The moments after `a` up to `b`, with each span between two
        /// halved until it moves the slots at most an eighth of a step, so
        /// that each step lands within that of its share of the way. A
        /// spring that begins late in a long interval, as after a wait with
        /// no motion, moves the slots most of their way in a few hundredths
        /// of the interval.
        func moments(_ a: Step, _ b: Step, halvings: Int) -> [Step] {
            guard halvings < refinedHalvingsMost,
                distanceMoved(a, b) > refinedStep / 8
            else { return [b] }
            let middle = step(at: (a.line + b.line) / 2)
            return moments(a, middle, halvings: halvings + 1)
                + moments(middle, b, halvings: halvings + 1)
        }
        let coarse = (0...64).map { step(at: Double($0) / 64) }
        var grid = [coarse[0]]
        for (a, b) in zip(coarse, coarse.dropFirst()) {
            grid += moments(a, b, halvings: 0)
        }
        let moved = zip(grid, grid.dropFirst()).map { distanceMoved($0, $1) }
        let total = moved.reduce(0, +)
        let count = Int((total / refinedStep).rounded(.up))
        guard count > 1 else { return [] }
        let each = total / Double(count)
        var steps: [Step] = []
        var come = 0.0
        for (index, span) in moved.dropLast().enumerated() {
            come += span
            if come >= each * Double(steps.count + 1) {
                steps.append(grid[index + 1])
            }
        }
        return steps
    }

    /// `samples` with samples between each two, enough that no card stands
    /// further than `refinedStep` points from its place in the next.
    ///
    /// The cards of one change move on one spring, each from its place to
    /// its end by the share of the way the spring has come, so every frame
    /// of the change stands on the line through any two of its samples, at
    /// the share the spring gives at its time. Between two samples a frame
    /// can stand beyond both: a spring with bounce overshoots its end and
    /// comes back, and a main thread that draws no frame for a while leaves
    /// two samples far apart in time, with pictures of the overshoot between
    /// them. With the change's `spring`, the samples between two follow it:
    /// the straight line from the one to the other, evenly in time, plus
    /// each card's travel times what the spring adds to that line. With no
    /// spring, they follow the straight line. The compositor draws a moving
    /// card between two display frames, and a picture shows the frame it was
    /// drawn at, so a picture matches one of these samples, with every card
    /// on its line at one share, and a card drawn at another place than the
    /// others match no sample. A card that the earlier sample lacks, because
    /// the window had not committed it yet, continues backwards along the
    /// line of its first two samples.
    static func refined(
        _ samples: [MotionRecording.Sample],
        spring: ChangeSpring?
    ) -> RefinedSamples {
        let path = spring.map { SpringPath(samples, spring: $0) }
        var all: [MotionRecording.Sample] = []
        var recorded: [Int] = []
        for (index, sample) in samples.enumerated() {
            recorded.append(all.count)
            all.append(sample)
            guard index + 1 < samples.count else { continue }
            let next = samples[index + 1]
            for step in steps(from: sample, to: next, path: path) {
                all.append(
                    interpolated(
                        samples,
                        after: index,
                        step,
                        travels: path?.travels ?? [:]
                    )
                )
            }
        }
        return RefinedSamples(samples: all, recorded: recorded)
    }

    /// A detail opens from zero height and closes to zero height. Give
    /// it that endpoint so it moves with the cards in the next row even
    /// when the display link misses the start or end of the spring.
    private static func endpoints(
        of key: String,
        from a: MotionRecording.Sample,
        to b: MotionRecording.Sample
    ) -> (CGRect?, CGRect?) {
        let from = a.slots[key]
        let to = b.slots[key]
        if key.hasPrefix("detail") {
            if let to, from == nil {
                return (closed(to), to)
            }
            if let from, to == nil {
                return (from, closed(from))
            }
        }
        return (from, to)
    }

    /// A detail's slot at no height, at its top.
    private static func closed(_ frame: CGRect) -> CGRect {
        CGRect(x: frame.minX, y: frame.minY, width: frame.width, height: 0)
    }

    /// How far the furthest edge of a slot, of the visible area or of the
    /// pinned strip moves from sample `a` to sample `b`, in points, at most
    /// `refinedStepsMost`; with `spring`, how far it moves beyond its travel
    /// on the spring's path, which comes on by the share `come` between them.
    private static func distance(
        _ a: MotionRecording.Sample,
        _ b: MotionRecording.Sample,
        along spring: (path: SpringPath, come: Double)?
    ) -> Double {
        var furthest = distance(a.visible, b.visible)
        if let from = a.pinned, let to = b.pinned {
            furthest = max(furthest, distance(from, to))
        }
        for key in Set(a.slots.keys).union(b.slots.keys) {
            if case (let from?, let to?) = endpoints(of: key, from: a, to: b) {
                let moved = spring.flatMap { spring in
                    spring.path.travels[key]?.moving(from, by: spring.come)
                }
                furthest = max(furthest, distance(moved ?? from, to))
            }
        }
        return min(furthest, refinedStep * Double(refinedStepsMost))
    }

    /// A card's frame at a time.
    private typealias Fix = (time: Double, rect: CGRect)

    /// The frame at `time` on the line through the frames `first` and
    /// `second`, whether before or after them.
    private static func along(_ first: Fix, _ second: Fix, at time: Double)
        -> CGRect
    {
        between(
            first.rect,
            second.rect,
            (time - first.time) / (second.time - first.time)
        )
    }

    /// The sample at `step` between `samples[index]` and the next: each slot
    /// the two hold stands `step.line` of the way from the one to the other,
    /// moved by its travel (`travels`) times the spring's bend there.
    private static func interpolated(
        _ samples: [MotionRecording.Sample],
        after index: Int,
        _ step: Step,
        travels: [String: Travel]
    ) -> MotionRecording.Sample {
        let a = samples[index]
        let b = samples[index + 1]
        let before = index > 0 ? samples[index - 1] : nil
        let beyond = index + 2 < samples.count ? samples[index + 2] : nil
        let share = step.line
        let time = a.time + (b.time - a.time) * share
        func line(_ x: Double, _ y: Double) -> Double { x + (y - x) * share }
        func fix(_ sample: MotionRecording.Sample?, _ key: String) -> Fix? {
            sample.flatMap { sample in
                sample.slots[key].map { (sample.time, $0) }
            }
        }
        func place(_ key: String) -> CGRect? {
            switch endpoints(of: key, from: a, to: b) {
            case (let from?, let to?):
                let straight = between(from, to, share)
                return travels[key]?.moving(straight, by: step.bend)
                    ?? straight
            case (nil, let to?) where share >= 0.5:
                // Backwards along the line of its first two samples.
                return fix(beyond, key)
                    .map { along((b.time, to), $0, at: time) } ?? to
            case (let from?, nil) where share < 0.5:
                return fix(before, key)
                    .map { along($0, (a.time, from), at: time) } ?? from
            default:
                return nil
            }
        }
        let near = share < 0.5 ? a : b
        var slots: [String: CGRect] = [:]
        for key in Set(a.slots.keys).union(b.slots.keys) {
            slots[key] = place(key)
        }
        return MotionRecording.Sample(
            facts: MotionRecording.Facts(
                time: time,
                offset: line(a.offset, b.offset),
                motion: a.motion || b.motion,
                visible: between(a.visible, b.visible, share),
                content: line(a.content, b.content),
                heading: a.heading.flatMap { x in
                    b.heading.map { between(x, $0, share) }
                },
                pinned: a.pinned.flatMap { x in
                    b.pinned.map { between(x, $0, share) }
                },
                slots: slots,
                // A detail that only the farther sample has begins to open or
                // ends its close here, and paints nothing yet.
                opacities: Dictionary(
                    uniqueKeysWithValues: slots.keys.map {
                        ($0, near.opacities[$0] ?? 0)
                    }
                ),
                stack: near.stack,
                albums: a.albums.merging(b.albums) { album, _ in album },
                openDetail: near.openDetail
            )
        )
    }
}
