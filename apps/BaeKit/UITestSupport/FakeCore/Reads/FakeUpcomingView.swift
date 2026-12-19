#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The window of the queue's upcoming tracks, which owes the whole list in
    /// its first value.
    final class FakeUpcomingView: UpcomingViewSubscription, @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeUpcomingView>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            rows: [BridgeQueueEntry]
        ) {
            self.line = line
            values = PullQueue(
                line: line,
                name: "UpcomingViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: UpcomingViewSubscription.NoHandle())
            owe(rows: rows)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        /// The next pull answers the updated rows when the test hands them on.
        func owe(rows: [BridgeQueueEntry]) {
            values.owe(BridgeUpcomingView(start: 0, rows: rows))
        }

        override func setVisible(first: UInt64, last: UInt64) {
            line.record("upcomingView.setVisible", "\(first), \(last)")
        }

        override func next() async throws -> BridgeUpcomingView {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
