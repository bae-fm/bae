import Foundation

@testable import bae

/// What a picture of the grid may show between the grid's samples
/// (`GridMotionChecks`).
extension GridMotionChecks {
    /// How many samples `refined` puts between each two: a cover moves up to
    /// 3.3 points a millisecond, so a step of half a millisecond (39 steps
    /// between two display frames) leaves a cover under 2 points from the
    /// nearest step.
    static let refinedSteps = 39

    /// `samples` with `refinedSteps` more between each two, each as far along each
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
    static func refined(_ samples: [MotionRecording.Sample])
        -> [MotionRecording.Sample]
    {
        var all: [MotionRecording.Sample] = []
        for (index, sample) in samples.enumerated() {
            all.append(sample)
            guard index + 1 < samples.count else { continue }
            for step in 1...refinedSteps {
                all.append(
                    interpolated(
                        samples,
                        after: index,
                        Double(step) / Double(refinedSteps + 1)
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
            case (nil, let to?) where share >= 0.5:
                // Backwards along the line of its first two samples.
                return fix(beyond, key).map { along(to, $0, at: time) }
                    ?? to.rect
            case (let from?, nil) where share < 0.5:
                return fix(before, key).map { along($0, from, at: time) }
                    ?? from.rect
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
