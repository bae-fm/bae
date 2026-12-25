import Foundation
import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport

/// Motions of the window whose time the test sets.
extension GridWindow {
    /// The clock of the window's layers while the test holds it.
    @MainActor
    struct HeldClock {
        fileprivate let layer: CALayer

        /// How fast the clock creeps: a motion of half a second then runs
        /// for close to a minute.
        private static let creep: Float = 0.01

        /// Lets the clock creep on from where it stands, so that Core
        /// Animation starts the motions that wait and tells it, which it does
        /// not while the clock stands.
        ///
        /// The clock starts once Core Animation has settled the commits made
        /// before this call. A fence of the window server can hold back the
        /// commit that added the motions. Core Animation then judges whether
        /// they have started by the clock's speed at that commit, which was 0.
        /// A clock that starts before the fence resolves leaves them
        /// unreported until a later commit, and a test that waits for a sample
        /// makes none.
        func startMotions() async throws {
            CATransaction.flush()
            // This `SpringBegin` puts its marker in the held layer's
            // superlayer, whose clock runs, so Core Animation starts the
            // marker once the commits up to the marker's own have settled.
            let settled = SpringBegin(
                in: try #require(
                    layer.superlayer,
                    "the window's content layer has no superlayer"
                )
            )
            CATransaction.flush()
            await settled.known()
            let stands = layer.convertTime(CACurrentMediaTime(), from: nil)
            layer.speed = Self.creep
            layer.timeOffset +=
                stands - layer.convertTime(CACurrentMediaTime(), from: nil)
        }

        /// Moves each motion of the window on by `seconds`.
        func advance(by seconds: CFTimeInterval) {
            layer.timeOffset += seconds
        }
    }

    /// Stops the clock of the window's layers while `body` runs, so that a
    /// motion that starts then moves only as `body` advances the clock: a
    /// closing detail stays on screen for as long as the test reads it. The
    /// grid takes no sample of a motion that Core Animation has not started,
    /// so a test that reads samples calls `startMotions` first, which starts
    /// the clock once Core Animation has settled the commit that added the
    /// motion.
    func holdingMotion(
        _ body: (HeldClock) async throws -> Void
    ) async throws {
        let layer = try #require(window.contentView?.layer)
        layer.timeOffset = layer.convertTime(CACurrentMediaTime(), from: nil)
        layer.speed = 0
        defer {
            layer.speed = 1
            layer.timeOffset = 0
        }
        try await body(HeldClock(layer: layer))
    }

    /// Waits for a sample that shows a motion, taken after `advanced`, when
    /// the test moved the held clock on in the close that runs on `spring`.
    /// When the wait runs out, its failure says why no such sample came.
    func sampleOfClose(
        _ what: String,
        on spring: MotionRecorder.PassSpring,
        after advanced: CFTimeInterval,
        within seconds: Double = 5
    ) async throws {
        try await Wait.until(
            "\(what) (\(whyNoSample(on: spring, after: advanced)))",
            within: seconds
        ) {
            guard let sample = recording.samples().last else { return false }
            return sample.motion && sample.time > advanced
        }
    }

    /// What the grid's recording knows now about the samples of the close
    /// that runs on `spring`, against the time `advanced` of the clock's step.
    private func whyNoSample(
        on spring: MotionRecorder.PassSpring,
        after advanced: CFTimeInterval
    ) -> String {
        func fromAdvance(_ time: CFTimeInterval) -> String {
            let side = time > advanced ? "after" : "before"
            let milliseconds = String(
                format: "%.1f",
                abs(time - advanced) * 1000
            )
            return "\(milliseconds) ms \(side) the advance"
        }

        let begin = spring.begin.time == nil ? "unknown" : "known"

        let call: String
        if let last = recorder.lastSampleCall {
            let read =
                last.missing.map { "read no sample, because \(reason($0))" }
                ?? "read a sample"
            call = "last called \(fromAdvance(last.time)) and \(read)"
        }
        else {
            call = "has never called"
        }

        let sample: String
        if let last = recording.samples().last {
            let motion = last.motion ? "a motion" : "no motion"
            sample =
                "the last sample was taken \(fromAdvance(last.time)) and shows \(motion)"
        }
        else {
            sample = "no sample was ever taken"
        }

        let failure =
            recorder.failure.map { "the recorder failed: \($0)" }
            ?? "the recorder has no failure"

        return [
            "the closing spring's begin time is \(begin)",
            "the grid's display link \(call)",
            sample,
            failure,
        ]
        .joined(separator: "; ")
    }

    private func reason(_ missing: MotionRecorder.NoSample) -> String {
        switch missing {
        case .springBeginUnknown: "a spring's begin time was unknown"
        case .notDisplayed:
            "the window had not displayed the scroll view or the document"
        case .clockNotCommitted:
            "the window had not committed the sample clock"
        case .unreadable: "a place on screen could not be read"
        }
    }
}

extension SpringBegin {
    /// Returns once the time is known.
    @MainActor
    func known() async {
        await withCheckedContinuation { continuation in
            whenKnown { _ in continuation.resume() }
        }
    }
}
