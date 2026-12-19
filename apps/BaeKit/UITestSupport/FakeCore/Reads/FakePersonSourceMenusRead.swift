#if DEBUG
    import BaeKit
    import BaeKitStore

    final class FakePersonSourceMenusRead: PersonSourceMenusSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonSourceMenus>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            value: BridgePersonSourceMenus
        ) {
            values = PullQueue(
                line: line,
                name: "PersonSourceMenusSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PersonSourceMenusSubscription.NoHandle())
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
