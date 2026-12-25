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

        /// How fast the clock creeps: a motion of half a second then runs
        /// for close to a minute.
        private static let creep: Float = 0.01

        /// Lets the clock creep on from where it stands, so that Core
        /// Animation starts the motions that wait and tells it, which it does
        /// not while the clock stands.
        func startMotions() {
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
    /// so a test that reads samples calls `startMotions` first.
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
