import SwiftUI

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
