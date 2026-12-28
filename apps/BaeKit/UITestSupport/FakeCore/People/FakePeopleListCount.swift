#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// How many rows a people list has, owed once and then again each time a
    /// test changes it. `List` names the list: a `BridgePeopleList`, or the
    /// section of a person's page whose list the catalogs add to.
    final class FakePeopleListCount<List: Sendable>:
        PeopleListCountSubscription,
        @unchecked Sendable
    {
        /// The list whose rows the read counts.
        let list: List
        private let values: PullQueue<BridgePeopleListCount>

        init(
            line: OwedAnswers,
            list: List,
            value: BridgePeopleListCount
        ) {
            self.list = list
            values = PullQueue(
                line: line,
                name: "PeopleListCountSubscription",
                arguments: .of("\(list)"),
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PeopleListCountSubscription.NoHandle())
        }

        /// The next pull answers `count`, once the test hands it on.
        func owe(_ count: BridgePeopleListCount) {
            values.owe(count)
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
