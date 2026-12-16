#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Values a test's stand-in core records from any thread.
    public final class CallLog<Value>: Sendable {
        private let values = Recorded<[Value]>([])

        public init() {}

        public var all: [Value] { values.value }

        public func record(_ value: Value) {
            values.change { $0.append(value) }
        }

        func recordBeforeNotifying(_ value: Value) -> () -> Void {
            values.changeBeforeNotifying { $0.append(value) }.notify
        }
    }
#endif
