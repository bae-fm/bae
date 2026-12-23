import BaeKitStore
import Foundation

#if DEBUG
    extension PulledValues {
        /// A read that answers `value` once and then waits, for previews and
        /// tests of a live read with nothing more to say.
        public static func fixed(_ value: Value) -> PulledValues<Value> {
            let answered = FixedAnswer()
            return PulledValues(read: {
                if answered.take() { return value }
                try await Task.sleep(for: .seconds(3600))
                throw CancellationError()
            })
        }
    }

    extension PulledValues {
        /// A read that answers `value` once and then waits until it is
        /// cancelled; it counts in `answers` from its first ask until the
        /// reader asks again or cancels.
        public static func fixed(_ value: Value, answers: UnansweredCount)
            -> PulledValues<Value>
        {
            let requests = FixedRequests<Void>(answers: answers)
            requests.request(())
            return PulledValues(
                read: {
                    try await requests.take()
                    return value
                },
                cancel: { requests.close() }
            )
        }
    }

    final class FixedAnswer: @unchecked Sendable {
        private let lock = NSLock()
        private var answered = false

        /// True the first time it is asked.
        func take() -> Bool {
            lock.withLock {
                defer { answered = true }
                return !answered
            }
        }
    }
#endif
