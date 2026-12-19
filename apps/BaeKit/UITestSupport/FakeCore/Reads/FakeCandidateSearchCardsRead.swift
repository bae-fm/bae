#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The match cards of one candidate's typed search, which the test hands on once the app reads it.
    final class FakeCandidateSearchCardsRead: CandidateSearchCardsSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<BridgeSearchCards>

        init(line: OwedAnswers, key: Data) {
            values = PullQueue(
                line: line,
                name: "CandidateSearchCardsSubscription",
                arguments: .of(key.base64EncodedString()),
                owesFirstAnswer: true
            )
            super.init(noHandle: CandidateSearchCardsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:key:)")
        }

        override func next() async throws -> BridgeSearchCards {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
