#if DEBUG
    import BaeKit
    import BaeKitStore

    final class FakePersonPictureRead: PersonPictureSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonPicture?>

        init(line: OwedAnswers, value: BridgePersonPicture?) {
            values = PullQueue(line: line, name: "PersonPictureSubscription")
            values.owe(value)
            super.init(noHandle: PersonPictureSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgePersonPicture? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
