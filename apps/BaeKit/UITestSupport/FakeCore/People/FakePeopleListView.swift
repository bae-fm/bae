#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The rows of a people list, or their read's failure, owed once.
    final class FakePeopleListView: PeopleListViewSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgePeopleListView>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            answer: Result<BridgePeopleListView, any Error>
        ) {
            self.line = line
            values = PullQueue(
                line: line,
                name: "PeopleListViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(answer)
            super.init(noHandle: PeopleListViewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func next() async throws -> BridgePeopleListView {
            try await values.next()
        }

        /// The window follows the rows on screen; the fake owes the whole list
        /// in its first value, so a move owes nothing.
        override func setVisible(first: UInt64, last: UInt64) {
            line.record("peopleList.setVisible", "\(first), \(last)")
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
