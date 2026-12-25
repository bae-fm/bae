import QuartzCore
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport

/// Motions of the window whose time the test sets.
extension GridWindow {
    /// The clock of the window's layers while the test holds it.
    @MainActor
    struct HeldClock {
        fileprivate let layer: CALayer

        /// Moves each motion of the window on by `seconds`.
        func advance(by seconds: CFTimeInterval) {
            layer.timeOffset += seconds
        }
    }

    /// Stops the clock of the window's layers while `body` runs, so that a
    /// motion that starts then moves only as `body` advances the clock: a
    /// closing detail stays on screen for as long as the test reads it. The
    /// clock stops at `time`, in the media time, or now. Core Animation does
    /// not tell that a motion has started while the clock stands, and the
    /// grid takes no sample until it does, so a test that reads samples
    /// stops the clock at the begin of a motion that has started.
    func holdingMotion(
        at time: CFTimeInterval = CACurrentMediaTime(),
        _ body: (HeldClock) async throws -> Void
    ) async throws {
        let layer = try #require(window.contentView?.layer)
        layer.timeOffset = layer.convertTime(time, from: nil)
        layer.speed = 0
        defer {
            layer.speed = 1
            layer.timeOffset = 0
        }
        try await body(HeldClock(layer: layer))
    }
}
