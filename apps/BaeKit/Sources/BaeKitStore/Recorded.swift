import BaeKit

#if DEBUG
    import Foundation
    import Observation

    /// What a fixture or a test's fake records, changed from any thread, for
    /// a test or a screenshot that waits for it under observation tracking.
    /// A wait whose condition read the value reads the condition again after
    /// the next change.
    ///
    /// The value changes on whichever thread records it, and the waits read
    /// it on the main thread, so each change is told there, once it is made.
    /// Observation tracking starts watching what a condition read only once
    /// the whole condition has run, and tells of a change before the change
    /// is made: a change told on another thread can land between a wait's
    /// read and its tracking, or after the wait has read again, and the wait
    /// never wakes.
    public final class Recorded<Value>: Observable, @unchecked Sendable {
        private let registrar = ObservationRegistrar()
        private let lock = NSLock()
        private var stored: Value

        public init(_ value: Value) {
            stored = value
        }

        public var value: Value {
            registrar.access(self, keyPath: \.value)
            return lock.withLock { stored }
        }

        /// Changes the value under the lock, then tells of the change.
        @discardableResult
        public func change<Result>(
            _ change: (inout Value) throws -> Result
        ) rethrows -> Result {
            let (result, notify) = try changeBeforeNotifying(change)
            notify()
            return result
        }

        /// Makes the change now and returns its notification so a caller can
        /// release its own lock before observers run.
        public func changeBeforeNotifying<Result>(
            _ change: (inout Value) throws -> Result
        ) rethrows -> (Result, notify: () -> Void) {
            let result = try lock.withLock { try change(&stored) }
            return (
                result,
                {
                    if Thread.isMainThread {
                        self.tell()
                    }
                    else {
                        DispatchQueue.main.async { self.tell() }
                    }
                }
            )
        }

        /// Tell every tracked read of the value that it changed.
        private func tell() {
            registrar.withMutation(of: self, keyPath: \.value) {}
        }
    }
#endif
