#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The pictures kept for one person, owed once.
    final class FakePersonPicturesRead: PersonPicturesSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonPictures>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<BridgePersonPictures, any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "PersonPicturesSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: PersonPicturesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:result:)")
        }

        override func next() async throws -> BridgePersonPictures {
            try await values.next()
        }

        func owe(_ pictures: BridgePersonPictures) { values.owe(pictures) }

        override func cancel() async throws { values.cancel() }
    }
#endif
