import BaeKit

/// Reads, calls or fixture answers that are still outstanding in a debug
/// build.
public final class UnansweredCount: Sendable {
    #if DEBUG
        private static let total = Recorded(0)
        private let count = Recorded(0)
        private let includesInProcessTotal: Bool
    #endif

    /// A fake counts its reads separately from the rest of the app.
    public init(includesInProcessTotal: Bool = true) {
        #if DEBUG
            self.includesInProcessTotal = includesInProcessTotal
        #endif
    }

    #if DEBUG
        /// The things asked for and not yet handed back.
        public var value: Int { count.value }

        // periphery:ignore - the apps' test `Settled` reads it, which the
        // app scan does not see.
        /// Outstanding reads, images, library creates and fixture answers outside
        /// the fakes.
        public static var unanswered: Int { total.value }

        public func change(by delta: Int) {
            guard delta != 0 else { return }
            count.change { $0 += delta }
            if includesInProcessTotal { Self.total.change { $0 += delta } }
        }
    #endif
}
