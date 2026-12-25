#if DEBUG
    import BaeKitViews
    import Observation
    import SwiftUI

    /// The moment a test gives the views it hosts as their `clockNow`, which
    /// the test moves to count a countdown down.
    @MainActor
    @Observable
    public final class ShownClock {
        /// Nil leaves the views on the system clock.
        public var now: Date?

        public init(_ now: Date? = nil) {
            self.now = now
        }
    }

    extension View {
        /// Hands the view `clock`'s moment from a body of its own, so that a
        /// new moment runs no body but those of the views that read the clock.
        public func shownClock(_ clock: ShownClock) -> some View {
            modifier(ShownClockModifier(clock: clock))
        }
    }

    private struct ShownClockModifier: ViewModifier {
        let clock: ShownClock

        func body(content: Content) -> some View {
            content.environment(\.clockNow, clock.now)
        }
    }
#endif
