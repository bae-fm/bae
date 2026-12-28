#if DEBUG
    import BaeKit
    import BaeKitStore

    /// Whether a link of a person waits on a busy MusicBrainz, which starts
    /// not waiting, and the answers a test changes it to.
    final class FakePersonRecordLinkWaitRead: PersonRecordLinkWaitSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "PersonRecordLinkWaitSubscription",
                arguments: .of(""),
                owesFirstAnswer: true
            )
            values.owe(false)
            super.init(noHandle: PersonRecordLinkWaitSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        /// The next pull answers `waiting`, once the test hands it on.
        func owe(_ waiting: Bool) {
            values.owe(waiting)
        }

        override func next() async throws -> Bool {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    /// A link the fake's writes take, which names no link of core's.
    final class FakePersonRecordLink: BridgePersonRecordLink,
        @unchecked Sendable
    {
        init() {
            super.init(noHandle: BridgePersonRecordLink.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake link is made by init()")
        }
    }
#endif
