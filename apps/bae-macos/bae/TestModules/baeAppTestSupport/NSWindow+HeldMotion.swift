import AppKit
import QuartzCore
import SwiftUI
import Testing

@testable import MacComponents

/// Motions of a window whose time the test sets.
extension NSWindow {
    /// The clock of the window's layers while the test holds it.
    @MainActor
    struct HeldClock {
        fileprivate let layer: CALayer
        /// The time of the window's layers as the test stopped the clock,
        /// at which a motion that starts while it stands begins.
        fileprivate let stopped: CFTimeInterval

        /// How fast the clock creeps: a motion of half a second then runs
        /// for about a minute. The speed is a power of two, whose inverse a
        /// `Float` has exactly, so that Core Animation's conversions between
        /// a layer's time and the media time undo each other. At a speed
        /// such as 0.01, a time converted out and back moves by an amount
        /// that grows with the Mac's uptime.
        private static let creep: Float = 1.0 / 128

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

        /// Slows the clock from its creep to all but a stop, and gives the
        /// time it shows: a motion that starts now begins then. A clock at a
        /// stop would not do here: it converts every media time to the one
        /// time it shows, so a spring that takes its begin time to another
        /// layer would begin again.
        ///
        /// Nor would a much slower clock: at this speed a spring that began
        /// 0.1 seconds ago on the clock began 205 seconds ago in media time,
        /// which counts from the Mac's start. Core Animation converts a media
        /// time before the Mac's start to 0, and such a spring begins again.
        func slow() -> CFTimeInterval {
            let now = layer.convertTime(CACurrentMediaTime(), from: nil)
            layer.speed = Self.creep / 16
            layer.timeOffset +=
                now - layer.convertTime(CACurrentMediaTime(), from: nil)
            return now
        }

        /// How far `spring` has carried a motion that began while the clock
        /// stood, at `time` on `CACurrentMediaTime`'s clock.
        func share(of spring: Spring, at time: CFTimeInterval) -> Double {
            share(of: spring, at: time, since: stopped)
        }

        /// How far `spring` has carried a motion that began at `begin`, which
        /// `slow` gave, at `time` on `CACurrentMediaTime`'s clock.
        func share(
            of spring: Spring,
            at time: CFTimeInterval,
            since begin: CFTimeInterval
        ) -> Double {
            ChangeSpring(spring: spring, begin: begin)
                .share(at: layer.convertTime(time, from: nil))
        }

        /// Moves each motion of the window on by `seconds`.
        func advance(by seconds: CFTimeInterval) {
            layer.timeOffset += seconds
        }

        /// Gives the window's layers their own clock back, so that the
        /// motions held so far end and a wait for the app to settle returns.
        func release() {
            layer.takeItsClockBack()
        }
    }

    /// Stops the clock of the window's layers while `body` runs, so that a
    /// motion that starts then moves only as `body` advances the clock.
    func holdingMotion(
        _ body: (HeldClock) async throws -> Void
    ) async throws {
        try await holdingLayerClock { layer in
            try await body(
                HeldClock(layer: layer, stopped: layer.timeOffset)
            )
        }
    }
}
