import BaeKit

#if DEBUG
    /// How many things a fixture or a store was asked for and has not yet
    /// handed back, for a test or a screenshot that waits, under observation
    /// tracking, until none are left.
    public final class UnansweredCount: Sendable {
        /// What every count of the process has been asked for and has not
        /// yet handed back: screen reads waiting for their first value
        /// (`ScreenReads`), images, and fixtures' answers. A test waits for
        /// it to reach zero before it reads what an interaction did.
        private static let total = Recorded(0)

        private let count = Recorded(0)

        public init() {}

        /// The things asked for and not yet handed back.
        public var value: Int { count.value }

        // periphery:ignore - the iPhone app's `Settled` reads it, which the
        // Mac scan does not see.
        /// The things every count of the process was asked for and has not
        /// yet handed back.
        public static var unanswered: Int { total.value }

        public func change(by delta: Int) {
            guard delta != 0 else { return }
            count.change { $0 += delta }
            Self.total.change { $0 += delta }
        }
    }
#endif
