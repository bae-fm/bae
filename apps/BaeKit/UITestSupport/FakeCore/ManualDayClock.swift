#if DEBUG
    import BaeKit
    import BaeKitViews
    import Foundation

    /// A day clock a test moves by hand, with a notification center of its
    /// own. It starts at noon of `day` in the device's calendar.
    @MainActor
    public final class ManualDayClock {
        public private(set) var now: Date
        private let center = NotificationCenter()

        /// What a screen under test reads as its `dayClock`.
        public var clock: DayClock {
            DayClock(now: { self.now }, center: center)
        }

        public init(noonOf day: BridgeDay) {
            now = day.date(hour: 12, minute: 0)
        }

        /// Moves the moment to a minute past the next midnight and posts the
        /// change of day.
        public func passMidnight() {
            let calendar = Calendar.current
            guard
                let tomorrow = calendar.date(
                    byAdding: .day,
                    value: 1,
                    to: now
                ),
                let past = calendar.date(
                    byAdding: .minute,
                    value: 1,
                    to: calendar.startOfDay(for: tomorrow)
                )
            else {
                preconditionFailure("no calendar holds the day after \(now)")
            }
            now = past
            center.post(name: .NSCalendarDayChanged, object: nil)
        }
    }
#endif
