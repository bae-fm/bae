#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The count of the queue's upcoming tracks.
    final class FakeUpcomingCount: UpcomingCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<UInt64>

        init(line: OwedAnswers, arguments: ReadArguments, count: UInt64) {
            values = PullQueue(
                line: line,
                name: "UpcomingCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(count)
            super.init(noHandle: UpcomingCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:count:)")
        }

        /// The next pull answers the updated count when the test hands it on.
        func owe(count: UInt64) { values.owe(count) }

        override func next() async throws -> UInt64 {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
