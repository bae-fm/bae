#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The pictures one person's lightbox shows, and the answers that a test
    /// changes them to.
    final class FakePersonGalleryRead: PersonGallerySubscription,
        @unchecked Sendable
    {
        /// The person the read is of.
        let personId: String
        private let values: PullQueue<BridgePersonGallery>
        private let ended = Recorded(false)

        init(
            line: OwedAnswers,
            personId: String,
            value: BridgePersonGallery
        ) {
            self.personId = personId
            values = PullQueue(
                line: line,
                name: "PersonGallerySubscription",
                arguments: .of("\(personId)"),
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PersonGallerySubscription.NoHandle())
        }

        /// Whether the app ended the read.
        var isEnded: Bool { ended.value }

        /// The next pull answers `value`, once the test hands it on.
        func owe(_ value: BridgePersonGallery) {
            values.owe(value)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        override func next() async throws -> BridgePersonGallery {
            try await values.next()
        }

        override func cancel() async throws {
            ended.change { $0 = true }
            values.cancel()
        }
    }
#endif
