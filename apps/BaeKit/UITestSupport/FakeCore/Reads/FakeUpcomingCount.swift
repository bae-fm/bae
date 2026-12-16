#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The count of the queue's upcoming tracks.
    final class FakeUpcomingCount: UpcomingCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<UInt64>

        init(line: OwedAnswers, count: UInt64) {
            values = PullQueue(line: line, name: "UpcomingCountSubscription")
            values.owe(count)
            super.init(noHandle: UpcomingCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:count:)")
        }

        /// The count now: the read's next pull answers it.
        func deliver(count: UInt64) { values.deliver(count) }

        override func next() async throws -> UInt64 {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
