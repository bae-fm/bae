#if DEBUG
    import BaeKit
    import BaeKitStore

    final class FakeSourcePictureKeptRead: SourcePictureKeptSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<Bool, any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "SourcePictureKeptSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: SourcePictureKeptSubscription.NoHandle())
            values.owe(result)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:result:)")
        }

        override func next() async throws -> Bool { try await values.next() }

        func owe(_ kept: Bool) { values.owe(kept) }

        override func cancel() async throws { values.cancel() }
    }
#endif
