#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the album page's reads, `releaseDetails`: it shows nothing until `setId`,
    /// which owes the value the test gave for that release, and then each value
    /// its test owes it.
    final class FakeReleaseDetailsRead: ReleaseDetailsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeReleaseDetailsSnapshot>
        private let answer: @Sendable (String) -> BridgeReleaseDetails?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeReleaseDetails?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "ReleaseDetailsSubscription")
            super.init(noHandle: ReleaseDetailsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("releaseDetails.setId", id)
            values.owe(BridgeReleaseDetailsSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeReleaseDetailsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
