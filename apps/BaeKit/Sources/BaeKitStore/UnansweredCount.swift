import BaeKit

/// Reads or fixture answers that are still outstanding in a debug build.
public final class UnansweredCount: Sendable {
    #if DEBUG
        private let count = Recorded(0)
    #endif

    public init() {}

    #if DEBUG
        /// The things asked for and not yet handed back.
        public var value: Int { count.value }

        public func change(by delta: Int) {
            guard delta != 0 else { return }
            count.change { $0 += delta }
        }
    #endif
}
