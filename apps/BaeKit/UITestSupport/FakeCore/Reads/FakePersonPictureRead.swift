#if DEBUG
    import BaeKit
    import BaeKitStore

    final class FakePersonPictureRead: PersonPictureSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonPicture?>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<BridgePersonPicture?, any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "PersonPictureSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: PersonPictureSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:result:)")
        }

        override func next() async throws -> BridgePersonPicture? {
            try await values.next()
        }

        func owe(_ picture: BridgePersonPicture?) { values.owe(picture) }

        override func cancel() async throws { values.cancel() }
    }
#endif
