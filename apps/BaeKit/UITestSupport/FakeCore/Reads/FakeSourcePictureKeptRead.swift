#if DEBUG
    import BaeKit
    import BaeKitStore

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
