import Foundation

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

    /// The most samples `refined` puts between two: two samples further
    /// apart than this many points show the rows of a change that the grid
    /// draws in one frame, not a motion.
    static let refinedStepsMost = 400

    /// `samples` with samples between each two, each a share of the way
    /// from the one to the other for every card, enough that no card stands
    /// further than `refinedStep` points from its place in the next.
    ///
    /// The cards of one change move on one spring, each from its place to
    /// its end by the share of the way the spring has come, so every frame
    /// of the change stands on the line between any two of its samples. The
    /// compositor draws a moving card between two display frames, and a
    /// picture shows the frame it was drawn at, so a picture matches one of
    /// these samples, with every card on its line at one share, and a card
    /// drawn at another place than the others match no sample. A card that
    /// the earlier sample lacks, because the window had not committed it
    /// yet, continues backwards along the line of its first two samples.
    static func refined(_ samples: [MotionRecording.Sample]) -> RefinedSamples {
        var all: [MotionRecording.Sample] = []
        var recorded: [Int] = []
        for (index, sample) in samples.enumerated() {
            recorded.append(all.count)
            all.append(sample)
            guard index + 1 < samples.count else { continue }
            let next = samples[index + 1]
            let steps = min(
                Int((distance(sample, next) / refinedStep).rounded(.up)),
                refinedStepsMost
            )
            guard steps > 1 else { continue }
            for step in 1..<steps {
                all.append(
                    interpolated(
                        samples,
                        after: index,
                        Double(step) / Double(steps)
                    )
                )
            }
        }
        return RefinedSamples(samples: all, recorded: recorded)
    }

    /// How far the furthest edge of a slot, of the visible area or of the
    /// pinned strip moves from sample `a` to sample `b`, in points.
    private static func distance(
        _ a: MotionRecording.Sample,
        _ b: MotionRecording.Sample
    ) -> Double {
        func edges(_ from: CGRect, _ to: CGRect) -> Double {
            max(
                abs(from.minX - to.minX),
                abs(from.minY - to.minY),
                abs(from.maxX - to.maxX),
                abs(from.maxY - to.maxY)
            )
        }
        var furthest = edges(a.visible, b.visible)
        if let from = a.pinned, let to = b.pinned {
            furthest = max(furthest, edges(from, to))
        }
        for (key, from) in a.slots {
            if let to = b.slots[key] {
                furthest = max(furthest, edges(from, to))
            }
        }
        return furthest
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

    /// The sample `share` of the way from `samples[index]` to the next.
    private static func interpolated(
        _ samples: [MotionRecording.Sample],
        after index: Int,
        _ share: Double
    ) -> MotionRecording.Sample {
        let a = samples[index]
        let b = samples[index + 1]
        let before = index > 0 ? samples[index - 1] : nil
        let beyond = index + 2 < samples.count ? samples[index + 2] : nil
        let time = a.time + (b.time - a.time) * share
        func line(_ x: Double, _ y: Double) -> Double { x + (y - x) * share }
        func fix(_ sample: MotionRecording.Sample?, _ key: String) -> Fix? {
            sample.flatMap { sample in
                sample.slots[key].map { (sample.time, $0) }
            }
        }
        func place(_ key: String) -> CGRect? {
            switch (a.slots[key], b.slots[key]) {
            case (let from?, let to?):
                return between(from, to, share)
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
            opacities: near.opacities,
            stack: near.stack
        )
    }
}
