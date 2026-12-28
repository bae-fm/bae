#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The pictures the linked sources give one person, and the answers that a
    /// test changes them to.
    final class FakePersonSourcePicturesRead: PersonSourcePicturesSubscription,
        @unchecked Sendable
    {
        /// The person the read is of.
        let personId: String
        private let values: PullQueue<BridgePersonSourcePictures>

        init(
            line: OwedAnswers,
            personId: String,
            arguments: ReadArguments,
            value: BridgePersonSourcePictures
        ) {
            self.personId = personId
            values = PullQueue(
                line: line,
                name: "PersonSourcePicturesSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PersonSourcePicturesSubscription.NoHandle())
        }

        /// The next pull answers `value`, once the test hands it on.
        func owe(_ value: BridgePersonSourcePictures) {
            values.owe(value)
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
