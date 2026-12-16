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

        init(line: OwedAnswers, rows: [BridgeQueueEntry]) {
            self.line = line
            values = PullQueue(line: line, name: "UpcomingViewSubscription")
            values.owe(BridgeUpcomingView(start: 0, rows: rows))
            super.init(noHandle: UpcomingViewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        override func setVisible(first: UInt64, last: UInt64) {
            line.record("upcomingView.setVisible", "\(first), \(last)")
        }

        override func next() async throws -> BridgeUpcomingView {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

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

        override func next() async throws -> UInt64 {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
