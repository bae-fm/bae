#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A subscription that answers `value` once and then waits until it is
    /// cancelled, for shots and tests, which run without the bridge.
    public final class FixedSubscription<Value: Sendable>: PulledSubscription,
        @unchecked Sendable
    {
        private let lock = NSLock()
        private var answered = false
        private let value: Value
        private var waiter: CheckedContinuation<Value, any Error>?

        public init(value: Value) { self.value = value }

        public func next() async throws -> Value {
            let first = lock.withLock {
                defer { answered = true }
                return !answered
            }
            if first { return value }
            return try await withCheckedThrowingContinuation { continuation in
                lock.withLock { waiter = continuation }
            }
        }

        public func cancel() async throws {
            let waiter = lock.withLock {
                defer { self.waiter = nil }
                return self.waiter
            }
            waiter?.resume(throwing: BridgeError.Cancelled)
        }
    }
#endif
