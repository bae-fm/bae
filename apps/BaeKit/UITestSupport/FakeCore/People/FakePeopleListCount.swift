#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// How many rows a people list has, owed once.
    final class FakePeopleListCount: PeopleListCountSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgePeopleListCount>

        init(line: OwedAnswers, value: BridgePeopleListCount) {
            self.line = line
            values = PullQueue(line: line, name: "PeopleListCountSubscription")
            values.owe(value)
            super.init(noHandle: PeopleListCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgePeopleListCount {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
