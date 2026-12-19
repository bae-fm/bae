#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The album page's details read, which answers when the page selects a release.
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
            values = PullQueue(
                line: line,
                name: "ReleaseDetailsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: ReleaseDetailsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("releaseDetails.setId", id)
            values.reads(id)
            values.owe(BridgeReleaseDetailsSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeReleaseDetailsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
