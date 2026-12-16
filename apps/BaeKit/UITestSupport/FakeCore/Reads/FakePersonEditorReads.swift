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

    final class FakePersonSourceMenusRead: PersonSourceMenusSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonSourceMenus>

        init(line: OwedAnswers, value: BridgePersonSourceMenus) {
            values = PullQueue(
                line: line,
                name: "PersonSourceMenusSubscription"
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

    final class FakeSourcePictureKeptRead: SourcePictureKeptSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        init(line: OwedAnswers, value: Bool) {
            values = PullQueue(
                line: line,
                name: "SourcePictureKeptSubscription"
            )
            super.init(noHandle: SourcePictureKeptSubscription.NoHandle())
            owe(value)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> Bool { try await values.next() }

        func owe(_ kept: Bool) { values.owe(kept) }

        override func cancel() async throws { values.cancel() }
    }

#endif
