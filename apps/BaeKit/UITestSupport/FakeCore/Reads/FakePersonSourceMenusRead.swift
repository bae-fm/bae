#if DEBUG
    import BaeKit
    import BaeKitStore

    final class FakePersonSourceMenusRead: PersonSourceMenusSubscription,
        @unchecked Sendable
    {
        /// The person the read is of.
        let personId: String
        private let values: PullQueue<BridgePersonSourceMenus>

        init(
            line: OwedAnswers,
            personId: String,
            arguments: ReadArguments,
            value: BridgePersonSourceMenus
        ) {
            self.personId = personId
            values = PullQueue(
                line: line,
                name: "PersonSourceMenusSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PersonSourceMenusSubscription.NoHandle())
        }

        /// The next pull answers `value`, once the test hands it on.
        func owe(_ value: BridgePersonSourceMenus) {
            values.owe(value)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgePersonSourceMenus {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
