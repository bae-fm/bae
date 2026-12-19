#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The pictures the linked sources give one person, owed once.
    final class FakePersonSourcePicturesRead: PersonSourcePicturesSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonSourcePictures>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            value: BridgePersonSourcePictures
        ) {
            values = PullQueue(
                line: line,
                name: "PersonSourcePicturesSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PersonSourcePicturesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgePersonSourcePictures {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
