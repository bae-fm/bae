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
    /// closing detail stays on screen for as long as the test reads it.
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
}
